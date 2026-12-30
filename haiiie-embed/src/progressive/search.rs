//! Exact coarse selection: q = 16*h + l, 0 <= l <= 15.
//! The upper bound is 16*dot(h,w) + 15*sum(max(w,0)). The best discarded
//! coarse row witnesses EVERY discarded row. Only a STRICT bound below kth
//! certifies; equality must refine for the external-ID tie. Otherwise scan all.
use super::*;
use haiiie_core::{
    search::FilterCursor,
    store::{Lanes, PrefixBatches},
};
use std::sync::{
    Mutex,
    atomic::{AtomicI64, Ordering},
};
// Batch16/M800/top100 on the two million-row EN/JA studies established bounded
// pending64 as the existing cooperative prototype policy; not a speed claim.
const PENDING: usize = 64;
pub(super) struct View<'a> {
    inner: &'a dyn SetSnapshot,
    lanes: bool,
}
impl SetSnapshot for View<'_> {
    fn version(&self) -> u64 {
        self.inner.version()
    }
    fn load(&self, k: u64) -> haiiie_core::Result<Vec<u64>> {
        self.inner.load(k)
    }
    fn key_range(&self, a: u64, b: u64) -> haiiie_core::Result<Vec<u64>> {
        self.inner.key_range(a, b)
    }
    fn cardinality(&self, k: u64) -> haiiie_core::Result<u64> {
        self.inner.cardinality(k)
    }
    fn contains(&self, k: u64, o: u64) -> haiiie_core::Result<bool> {
        self.inner.contains(k, o)
    }
    fn max(&self, k: u64) -> haiiie_core::Result<Option<u64>> {
        self.inner.max(k)
    }
    fn load_block(&self, k: u64, p: u64, out: &mut BlockMask) -> haiiie_core::Result<bool> {
        self.inner.load_block(k, p, out)
    }
    fn open_lanes(&self, k: &[u64]) -> haiiie_core::Result<Option<Box<dyn Lanes>>> {
        if self.lanes {
            self.inner.open_lanes(k)
        } else {
            Ok(None)
        }
    }
    fn supports_bounded_lanes(&self) -> bool {
        self.lanes && self.inner.supports_bounded_lanes()
    }
    fn open_lanes_prefix_range(
        &self,
        k: &[u64],
        a: u64,
        b: u64,
    ) -> haiiie_core::Result<Option<Box<dyn Lanes>>> {
        if self.lanes {
            self.inner.open_lanes_prefix_range(k, a, b)
        } else {
            Ok(None)
        }
    }
    fn open_prefix_batches(
        &self,
        k: &[u64],
        a: u64,
        b: u64,
    ) -> haiiie_core::Result<Option<Box<dyn PrefixBatches>>> {
        if self.lanes {
            self.inner.open_prefix_batches(k, a, b)
        } else {
            Ok(None)
        }
    }
}
pub(super) struct Data<'a> {
    snap: &'a dyn SetSnapshot,
    key: u64,
    lanes: Option<Box<dyn Lanes>>,
}
impl<'a> Data<'a> {
    pub fn new(
        snap: &'a impl SetSnapshot,
        key: u64,
        lo: u64,
        hi: u64,
    ) -> haiiie_core::Result<Self> {
        Ok(Self {
            snap,
            key,
            lanes: snap.open_lanes_prefix_range(&[key], lo, hi)?,
        })
    }
    pub fn visit(&mut self, p: u64, f: &mut dyn FnMut(&BlockMask)) -> haiiie_core::Result<()> {
        if let Some(l) = &mut self.lanes {
            l.with_block(0, p, f)
        } else {
            let mut mask = [0; BLOCK_WORDS];
            self.snap.load_block(self.key, p, &mut mask)?;
            f(&mask);
            Ok(())
        }
    }
}
struct Masks<'a> {
    snap: &'a View<'a>,
    cursor: FilterCursor,
    at: Option<u64>,
    mask: BlockMask,
}
impl<'a> Masks<'a> {
    fn new(snap: &'a View<'a>, keys: KeySpace, filter: &Filter) -> haiiie_core::Result<Self> {
        Ok(Self {
            snap,
            cursor: FilterCursor::new(snap, keys, filter)?,
            at: None,
            mask: [0; BLOCK_WORDS],
        })
    }
    fn has(&mut self, id: u64) -> haiiie_core::Result<bool> {
        let block = id / 65536;
        if self.at != Some(block) {
            self.cursor.read(self.snap, block, &mut self.mask)?;
            self.at = Some(block);
        }
        Ok(self.mask[(id % 65536 / 64) as usize] >> (id % 64) & 1 != 0)
    }
}
struct Frontier {
    heaps: Vec<Mutex<Heap>>,
    floors: Vec<AtomicI64>,
    keep: usize,
}
impl Frontier {
    fn new(q: usize, keep: usize) -> Self {
        Self {
            heaps: (0..q)
                .map(|_| Mutex::new(Heap::with_capacity(keep + 1)))
                .collect(),
            floors: (0..q).map(|_| AtomicI64::new(i64::MIN)).collect(),
            keep,
        }
    }
    fn submit(&self, q: usize, rows: &mut Vec<(Reverse<i64>, DocId)>) {
        let mut heap = self.heaps[q].lock().expect("query frontier poisoned");
        for (s, id) in rows.drain(..) {
            add(&mut heap, id, s.0, self.keep);
        }
        if heap.len() == self.keep {
            self.floors[q].fetch_max(heap.peek().unwrap().0.0, Ordering::Relaxed);
        }
    }
}
struct Kernel {
    weights: Vec<[i64; MAX_QUERIES]>,
    kernel: Scaled8TileKernel,
    extra: [i64; MAX_QUERIES],
    lanes: usize,
}
impl Kernel {
    fn new(queries: &[Scaled12Query]) -> Self {
        let weights: Vec<_> = (0..D)
            .map(|d| std::array::from_fn(|q| queries.get(q).map_or(0, |x| x.weights()[d])))
            .collect();
        let extra = std::array::from_fn(|q| {
            queries.get(q).map_or(0, |x| {
                15 * x.weights().iter().filter(|&&w| w > 0).sum::<i64>()
            })
        });
        let kernel = if queries.len() == 1 {
            Scaled8TileKernel::prepare_single(&weights)
        } else {
            Scaled8TileKernel::prepare(&weights)
        };
        Self {
            weights,
            kernel,
            extra,
            lanes: queries.len(),
        }
    }
    fn high(&self, row: &[u64], scores: &mut [i64; MAX_QUERIES]) {
        self.kernel.score(row, &self.weights, scores, self.lanes);
        for s in scores {
            *s *= 16;
        }
    }
    pub(super) fn low(&self, row: &[u64], q: usize) -> i64 {
        self.weights
            .iter()
            .enumerate()
            .map(|(d, w)| ((row[d / 16] >> (d % 16 * 4)) & 15) as i64 * w[q])
            .sum()
    }
}
pub(super) fn run<S: SetStore>(
    query: &ProgressiveSearch<'_, S>,
    snap: &impl SetSnapshot,
) -> haiiie_core::Result<(Vec<Vec<RowHit>>, ProgressiveStats)> {
    let mut output = Vec::with_capacity(query.queries.len());
    let mut stats = ProgressiveStats::default();
    if query.k == 0 || query.queries.is_empty() {
        return Ok((vec![Vec::new(); query.queries.len()], stats));
    }
    let Some(last) = snap.max(query.index.keys.live())? else {
        return Ok((vec![Vec::new(); query.queries.len()], stats));
    };
    if last > query.index.max_doc_id() {
        return Err(invalid("unaddressable progressive live ID"));
    }
    let live_count = usize::try_from(snap.cardinality(query.index.keys.live())?)
        .map_err(|_| invalid("live cardinality exceeds the address space"))?;
    let k = query.k.min(live_count);
    if k == 0 {
        return Ok((vec![Vec::new(); query.queries.len()], stats));
    }
    let n = last + 1;
    let groups = n.div_ceil(LOW_ROWS);
    let mut workers = query.threads.min(groups as usize).max(1);
    let reservation = if let Some(cap) = snap.lane_capacity() {
        workers = workers.min(cap.max(1));
        snap.reserve_lanes(
            &[
                query.index.keys.forward_high(),
                query.index.keys.forward_low(),
            ],
            workers.max(2),
        )?
    } else {
        None
    };
    let view = View {
        inner: reservation.as_deref().unwrap_or(snap),
        lanes: snap.lane_capacity().is_none() || reservation.is_some(),
    };
    for tile in query.queries.chunks(MAX_QUERIES) {
        let kernel = Kernel::new(tile);
        let budget = (k * query.factor).min(live_count);
        let mut heaps: Vec<_> = (0..tile.len())
            .map(|_| Heap::with_capacity(k + 1))
            .collect();
        let mut failed = vec![true; tile.len()];
        if !query.exhaustive {
            let frontier = Frontier::new(tile.len(), budget + 1);
            let width = groups.div_ceil(workers as u64);
            let parts = std::thread::scope(|scope| {
                let jobs: Vec<_> = (0..workers)
                    .filter_map(|w| {
                        let lo = w as u64 * width;
                        let hi = (lo + width).min(groups);
                        let kernel = &kernel;
                        let frontier = &frontier;
                        let view = &view;
                        (lo < hi).then(|| {
                            scope.spawn(move || {
                                coarse(
                                    view,
                                    query.index.keys,
                                    &query.filter,
                                    kernel,
                                    frontier,
                                    lo,
                                    hi,
                                    n,
                                )
                            })
                        })
                    })
                    .collect();
                // Collect joins before propagating the first store error.
                jobs.into_iter()
                    .map(|h| h.join().expect("progressive worker panicked"))
                    .collect::<Vec<_>>()
            });
            for count in parts {
                stats.coarse_rows += count?;
            }
            let ranked: Vec<Vec<_>> = frontier
                .heaps
                .into_iter()
                .map(|h| {
                    let mut v: Vec<_> = h.into_inner().unwrap().into_iter().collect();
                    v.sort_unstable();
                    v
                })
                .collect();
            let cached = cache::Rows::gather(
                &view,
                query.index.keys.forward_low(),
                &ranked,
                budget,
                &mut stats,
            )?;
            for (q, rows) in ranked.iter().enumerate() {
                for (rank, &(s, id)) in rows.iter().take(budget).enumerate() {
                    if heaps[q].len() == k && s.0 + kernel.extra[q] < heaps[q].peek().unwrap().0.0 {
                        continue;
                    }
                    add(
                        &mut heaps[q],
                        id,
                        s.0 + kernel.low(cached.row(q, rank), q),
                        k,
                    );
                    stats.fine_scores += 1;
                }
                failed[q] = !certified(
                    rows.get(budget).map(|r| r.0.0),
                    &heaps[q],
                    kernel.extra[q],
                    k,
                );
            }
        }
        stats.fallback_queries += failed.iter().filter(|&&v| v).count();
        if failed.iter().any(|&v| v) {
            full(
                &view,
                query.index.keys,
                &query.filter,
                &kernel,
                &mut heaps,
                &failed,
                k,
                n,
                &mut stats,
            )?;
        }
        for heap in heaps {
            let mut rows: Vec<_> = heap.into_iter().collect();
            rows.sort_unstable();
            output.push(
                rows.into_iter()
                    .map(|(s, id)| RowHit { id, score: s.0 })
                    .collect(),
            );
        }
    }
    Ok((output, stats))
}
fn certified(discarded: Option<i64>, heap: &Heap, extra: i64, k: usize) -> bool {
    discarded.is_none()
        || (heap.len() == k && discarded.unwrap() + extra < heap.peek().unwrap().0.0)
}
#[allow(clippy::too_many_arguments)] // Disjoint native row windows share one snapshot/frontier.
fn coarse(
    snap: &View<'_>,
    keys: KeySpace,
    filter: &Filter,
    kernel: &Kernel,
    frontier: &Frontier,
    lo: u64,
    hi: u64,
    n: u64,
) -> haiiie_core::Result<u64> {
    let mut data = Data::new(snap, keys.forward_high(), lo * 2, hi * 2)?;
    let mut masks = Masks::new(snap, keys, filter)?;
    let mut pending: Vec<_> = (0..frontier.heaps.len())
        .map(|_| Vec::with_capacity(PENDING + 21))
        .collect();
    let mut count = 0;
    for p in lo * 2..(hi * 2).min(n.div_ceil(21)) {
        let start = p * 21;
        let mut selected = [false; 21];
        for id in start..(start + 21).min(n) {
            selected[(id - start) as usize] = masks.has(id)?;
        }
        if !selected.iter().any(|&v| v) {
            continue;
        }
        let cuts: [i64; MAX_QUERIES] = std::array::from_fn(|q| {
            frontier
                .floors
                .get(q)
                .map_or(i64::MIN, |x| x.load(Ordering::Relaxed))
        });
        data.visit(p, &mut |words| {
            for (slot, &present) in selected.iter().enumerate() {
                if !present {
                    continue;
                }
                count += 1;
                let mut scores = [0; MAX_QUERIES];
                kernel.high(
                    &words[slot * HIGH_WORDS..(slot + 1) * HIGH_WORDS],
                    &mut scores,
                );
                for (q, rows) in pending.iter_mut().enumerate() {
                    if scores[q] >= cuts[q] {
                        rows.push((Reverse(scores[q]), DocId(start + slot as u64)));
                    }
                }
            }
        })?;
        for (q, rows) in pending.iter_mut().enumerate() {
            if rows.len() >= PENDING {
                frontier.submit(q, rows);
            }
        }
    }
    for (q, rows) in pending.iter_mut().enumerate() {
        frontier.submit(q, rows);
    }
    Ok(count)
}
#[allow(clippy::too_many_arguments)] // Full split-row oracle and fallback share admission and kernels.
fn full(
    snap: &View<'_>,
    keys: KeySpace,
    filter: &Filter,
    kernel: &Kernel,
    heaps: &mut [Heap],
    failed: &[bool],
    k: usize,
    n: u64,
    stats: &mut ProgressiveStats,
) -> haiiie_core::Result<()> {
    let mut high = Data::new(snap, keys.forward_high(), 0, n.div_ceil(21))?;
    let mut low = Data::new(snap, keys.forward_low(), 0, n.div_ceil(42))?;
    let mut masks = Masks::new(snap, keys, filter)?;
    let seeds: Vec<Vec<DocId>> = heaps
        .iter()
        .map(|h| {
            let mut ids: Vec<_> = h.iter().map(|r| r.1).collect();
            ids.sort_unstable();
            ids
        })
        .collect();
    for group in 0..n.div_ceil(42) {
        let first = group * 42;
        let end = (first + 42).min(n);
        let mut selected = [false; 42];
        for id in first..end {
            selected[(id - first) as usize] = masks.has(id)?;
        }
        if !selected.iter().any(|&v| v) {
            continue;
        }
        let mut scores = [[0; MAX_QUERIES]; 42];
        for half in 0..2 {
            if first + half * 21 >= end {
                break;
            }
            high.visit(group * 2 + half, &mut |words| {
                for slot in 0..21 {
                    let pos = half as usize * 21 + slot;
                    if selected[pos] {
                        kernel.high(
                            &words[slot * HIGH_WORDS..(slot + 1) * HIGH_WORDS],
                            &mut scores[pos],
                        );
                    }
                }
            })?;
        }
        stats.low_prefixes += 1;
        low.visit(group, &mut |words| {
            for (pos, &present) in selected.iter().enumerate() {
                if !present {
                    continue;
                }
                let id = DocId(first + pos as u64);
                for (q, heap) in heaps.iter_mut().enumerate() {
                    if !failed[q] || seeds[q].binary_search(&id).is_ok() {
                        continue;
                    }
                    if heap.len() == k
                        && scores[pos][q] + kernel.extra[q] < heap.peek().unwrap().0.0
                    {
                        continue;
                    }
                    let exact = scores[pos][q]
                        + kernel.low(&words[pos * LOW_WORDS..(pos + 1) * LOW_WORDS], q);
                    add(heap, id, exact, k);
                    stats.fine_scores += 1;
                }
            }
        })?;
    }
    Ok(())
}

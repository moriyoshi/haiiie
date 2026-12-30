//! Caller allocation growth with an allocation-free in-memory provider.
//! Real native ownership/peer frame allocations are outside this guard's frame.
//! Both addressed reads and prepared prefix batches invoke the production scorer.
//!
//! Calibration at D384,16 queries,k4,192 -> 1536 prefixes (allocation calls):
//!   coarse workers1: certified73 -> 73; forced full29 -> 29
//!   coarse workers8: certified249 -> 249; forced full29 -> 29
//! The full fallback is intentionally serial. The budget permits ZERO growth.
//! Extended active-group controls (2026-10-20), same dimensions/k/prefix pair:
//!   queries1 workers1: certified28 -> 28; full14 -> 14
//!   queries1 workers8: certified99 -> 99; full14 -> 14
//!   queries8 workers1: certified49 -> 49; full21 -> 21
//!   queries8 workers8: certified169 -> 169; full21 -> 21
//! All original sixteen-query controls still have the values above. The added
//! query widths use the SAME zero-growth inequality; no budget was raised.
//! A private copy adding one black_box(Vec<1024 words>) in each data visit
//! preserves the complete hit oracle, then fails at265 -> 1609 (+1344).
//! Reverting only the injected allocation restores all four healthy cells.
use haiiie_core::{
    Batch, BlockMask, DocId, SetSnapshot, SetStore,
    store::{Lanes, PrefixBatches},
};
use haiiie_embed::{ProgressiveScaled12, Scaled12};
use haiiie_testkit::{
    counting_alloc::{self, Counting},
    memstore::{MemSnapshot, MemStore},
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
#[global_allocator]
static ALLOC: Counting = Counting;
#[derive(Default)]
struct Store {
    inner: MemStore,
    reads: Arc<AtomicUsize>,
}
struct Snap {
    inner: Arc<MemSnapshot>,
    reads: Arc<AtomicUsize>,
}
impl SetStore for Store {
    type Snap = Snap;
    fn snapshot(&self) -> haiiie_core::Result<Snap> {
        Ok(Snap {
            inner: Arc::new(self.inner.snapshot()?),
            reads: self.reads.clone(),
        })
    }
    fn write(&self, b: &Batch) -> haiiie_core::Result<u64> {
        self.inner.write(b)
    }
}
impl SetSnapshot for Snap {
    fn version(&self) -> u64 {
        self.inner.version()
    }
    fn load(&self, k: u64) -> haiiie_core::Result<Vec<u64>> {
        self.inner.load(k)
    }
    fn key_range(&self, l: u64, h: u64) -> haiiie_core::Result<Vec<u64>> {
        self.inner.key_range(l, h)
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
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.inner.load_block(k, p, out)
    }
    fn open_lanes(&self, k: &[u64]) -> haiiie_core::Result<Option<Box<dyn Lanes>>> {
        Ok(Some(Box::new(Cursor {
            snap: self.inner.clone(),
            keys: k.to_vec(),
            reads: self.reads.clone(),
        })))
    }
    fn open_prefix_batches(
        &self,
        k: &[u64],
        lo: u64,
        hi: u64,
    ) -> haiiie_core::Result<Option<Box<dyn PrefixBatches>>> {
        assert_eq!(k.len(), 1);
        Ok(Some(Box::new(Targets {
            cursor: Cursor {
                snap: self.inner.clone(),
                keys: k.to_vec(),
                reads: self.reads.clone(),
            },
            lo,
            hi,
            prepared: [0; 64],
            len: 0,
        })))
    }
}
struct Cursor {
    snap: Arc<MemSnapshot>,
    keys: Vec<u64>,
    reads: Arc<AtomicUsize>,
}
impl Lanes for Cursor {
    fn read(&mut self, l: usize, p: u64, out: &mut BlockMask) -> haiiie_core::Result<bool> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.snap.load_block(self.keys[l], p, out)
    }
}
struct Targets {
    cursor: Cursor,
    lo: u64,
    hi: u64,
    prepared: [u64; 64],
    len: usize,
}
impl PrefixBatches for Targets {
    fn prefix_batch_limit(&self) -> usize {
        64
    }
    fn prepare_prefix_batch(&mut self, p: &[u64]) -> haiiie_core::Result<()> {
        assert!(
            p.len() <= 64
                && p.windows(2).all(|w| w[0] < w[1])
                && p.iter().all(|x| (self.lo..self.hi).contains(x))
        );
        self.prepared[..p.len()].copy_from_slice(p);
        self.len = p.len();
        Ok(())
    }
    fn with_prefix_block(
        &mut self,
        l: usize,
        p: u64,
        visit: &mut dyn FnMut(&BlockMask),
    ) -> haiiie_core::Result<()> {
        assert!(self.prepared[..self.len].contains(&p));
        let mut mask = [0; 1024];
        self.cursor.read(l, p, &mut mask)?;
        visit(&mask);
        Ok(())
    }
}
type Fixture = (
    ProgressiveScaled12<Store>,
    Vec<haiiie_embed::Scaled12Query>,
    Vec<Vec<(u64, i64)>>,
);
fn fixture(prefixes: usize) -> Fixture {
    let model = Scaled12::fit(
        384,
        [vec![-1.; 384], vec![1.; 384]].iter().map(Vec::as_slice),
    )
    .unwrap();
    let mut queries = Vec::new();
    for q in 0..16 {
        let mut v = vec![0.; 384];
        v[q] = 1.;
        queries.push(model.prepare_query(&v).unwrap());
    }
    let index = ProgressiveScaled12::create(Store::default(), 1, model).unwrap();
    let mut writer = index.writer();
    let mut truth = vec![Vec::new(); 16];
    for p in 0..prefixes {
        let mut words = vec![0; 72];
        for (q, out) in truth.iter_mut().enumerate() {
            let code = ((p * 31 + q * 7) % 128) as u64 * 16;
            let bit = q * 12;
            words[bit / 64] |= code << (bit % 64);
            if bit % 64 > 52 {
                words[bit / 64 + 1] |= code >> (64 - bit % 64);
            }
            out.push(((p * 42) as u64, code as i64 * queries[q].weights()[q]));
        }
        writer.put(DocId((p * 42) as u64), &words).unwrap();
    }
    writer.commit().unwrap();
    for q in &mut truth {
        q.sort_by_key(|&(id, s)| (std::cmp::Reverse(s), id));
        q.truncate(4);
    }
    (index, queries, truth)
}
#[test]
fn prepared_cache_and_full_fallback_do_not_allocate_per_prefix() {
    let _serial = counting_alloc::lock();
    for active in [1, 8, 16] {
        for workers in [1, 8] {
            for full in [false, true] {
                let mut counts = Vec::new();
                for n in [192, 1536] {
                    let (index, queries, truth) = fixture(n);
                    let snap = index.store().snapshot().unwrap();
                    index.store().reads.store(0, Ordering::SeqCst);
                    let query = index.search(&queries[..active]).k(4).threads(workers);
                    let query = if full { query.exhaustive() } else { query };
                    let (result, allocs) =
                        counting_alloc::count(|| query.execute_on_snapshot(&snap).unwrap());
                    let got: Vec<Vec<_>> = result
                        .hits
                        .into_iter()
                        .map(|r| r.into_iter().map(|h| (h.id.0, h.score)).collect())
                        .collect();
                    assert_eq!(got, truth[..active]);
                    assert_eq!(result.stats.fallback_queries, if full { active } else { 0 });
                    assert!(index.store().reads.load(Ordering::SeqCst) >= n);
                    counts.push(allocs);
                }
                eprintln!(
                    "progressive allocations queries={active} workers={workers} exhaustive={full}: {} -> {}",
                    counts[0], counts[1]
                );
                assert!(
                    counts[1] <= counts[0],
                    "caller allocations grew per prefix: {counts:?}"
                );
            }
        }
    }
}

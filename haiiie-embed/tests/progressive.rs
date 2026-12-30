//! Reopened production format versus independently packed signed-coordinate dots.
//! Fixtures include high-only/low-only winners, equal bounds, both row seams,
//! missing/deleted rows, signed extremes and a document-axis block crossing.
use haiiie_core::{DocId, Filter, Index, KeySpace, SetSnapshot, SetStore, YesnoStore};
use haiiie_embed::{ProgressiveScaled12, Scaled12, Scaled12Query};
const D: usize = 384;
fn model() -> Scaled12 {
    Scaled12::fit(D, [vec![-1.; D], vec![1.; D]].iter().map(Vec::as_slice)).unwrap()
}
fn pack(row: &[i16]) -> Vec<u64> {
    let mut w = vec![0; 72];
    for (d, &x) in row.iter().enumerate() {
        let x = (i64::from(x) & 4095) as u64;
        let bit = d * 12;
        w[bit / 64] |= x << (bit % 64);
        if bit % 64 > 52 {
            w[bit / 64 + 1] |= x >> (64 - bit % 64);
        }
    }
    w
}
fn rows() -> Vec<(u64, Vec<i16>)> {
    (0..600)
        .map(|id| {
            let mut row = vec![0; D];
            if id < 512 && id % 64 == 0 {
                row[0] = 16;
            }
            if id == 504 || id == 511 {
                row.fill(15);
            }
            (id, row)
        })
        .collect()
}
fn queries(m: &Scaled12) -> Vec<Scaled12Query> {
    let mut one = vec![0.; D];
    one[0] = 1.;
    vec![
        m.prepare_query(&vec![1.; D]).unwrap(),
        m.prepare_query(&one).unwrap(),
    ]
}
fn oracle(
    rows: &[(u64, Vec<i16>)],
    qs: &[Scaled12Query],
    k: usize,
    accept: impl Fn(u64) -> bool,
) -> Vec<Vec<(u64, i64)>> {
    qs.iter()
        .map(|q| {
            let mut r: Vec<_> = rows
                .iter()
                .filter(|(id, _)| accept(*id))
                .map(|(id, x)| {
                    (
                        *id,
                        x.iter()
                            .zip(q.weights())
                            .map(|(&x, &w)| i64::from(x) * w)
                            .sum::<i64>(),
                    )
                })
                .collect();
            r.sort_by_key(|&(id, s)| (std::cmp::Reverse(s), id));
            r.truncate(k);
            r
        })
        .collect()
}
#[test]
fn reopened_progressive_matches_independent_dots_and_forced_full_scan() {
    let dir = tempfile::tempdir().unwrap();
    let m = model();
    let mut rows = rows();
    for id in [65535, 65536, 65537] {
        rows.push((
            id,
            (0..D)
                .map(|d| ((d * 137 + id as usize) % 4096) as i16 - 2048)
                .collect(),
        ));
    }
    {
        let index =
            ProgressiveScaled12::create(YesnoStore::open(dir.path()).unwrap(), 7, m.clone())
                .unwrap();
        let mut w = index.writer();
        for (id, row) in &rows {
            w.put(DocId(*id), &pack(row)).unwrap();
            if id % 8 == 0 {
                w.attr(DocId(*id), 5).unwrap();
            }
        }
        w.commit().unwrap();
        index.store().flush().unwrap();
    }
    let index =
        ProgressiveScaled12::open(YesnoStore::open(dir.path()).unwrap(), 7, m.clone()).unwrap();
    let qs = queries(&m);
    let filters = vec![
        (Filter::All, 0),
        (Filter::Term(5), 1),
        (Filter::Not(Box::new(Filter::Term(5))), 2),
        (
            Filter::And(vec![Filter::Term(5), Filter::IdRange(42, 65537)]),
            3,
        ),
        (Filter::Or(vec![]), 4),
        (Filter::And(vec![]), 0),
        (
            Filter::Ids(vec![DocId(0), DocId(511), DocId(65536), DocId(999999)]),
            5,
        ),
    ];
    for (filter, kind) in filters {
        for k in [0, 1, 10, 1000] {
            let truth = oracle(&rows, &qs, k, |id| match kind {
                0 => true,
                1 => id % 8 == 0,
                2 => id % 8 != 0,
                3 => id % 8 == 0 && (42..65537).contains(&id),
                4 => false,
                _ => [0, 511, 65536].contains(&id),
            });
            for workers in [1, 8] {
                for full in [false, true] {
                    let mut q = index
                        .search(&qs)
                        .filter(filter.clone())
                        .k(k)
                        .threads(workers);
                    if full {
                        q = q.exhaustive();
                    }
                    let found = q.execute().unwrap();
                    let got: Vec<Vec<_>> = found
                        .hits
                        .into_iter()
                        .map(|q| q.into_iter().map(|h| (h.id.0, h.score)).collect())
                        .collect();
                    assert_eq!(
                        got, truth,
                        "k={k},workers={workers},full={full},filter={filter:?}"
                    );
                }
            }
        }
    }
    let snap = index.store().snapshot().unwrap();
    assert_eq!(snap.max(index.keys().forward()).unwrap(), None);
    assert!(Index::open(index.store().clone(), 7).is_err());
    assert!(
        index
            .search(&qs)
            .filter(Filter::Term(1 << 20))
            .k(0)
            .execute()
            .is_err()
    );
}
#[test]
fn ordered_mutations_old_snapshots_reopen_and_mixed_certification() {
    let dir = tempfile::tempdir().unwrap();
    let m = model();
    let data = rows();
    let index =
        ProgressiveScaled12::create(YesnoStore::open(dir.path()).unwrap(), 1, m.clone()).unwrap();
    let mut w = index.writer();
    for (id, row) in &data {
        w.put(DocId(*id), &pack(row)).unwrap();
    }
    w.commit().unwrap();
    let qs = queries(&m);
    let old = index.store().snapshot().unwrap();
    let first = index
        .search(&qs)
        .k(1)
        .threads(8)
        .execute_on_snapshot(&old)
        .unwrap();
    assert_eq!(first.stats.fallback_queries, 1);
    assert_eq!(first.hits[0][0].id, DocId(504));
    assert_eq!(first.hits[1][0].id, DocId(0));
    let mut w = index.writer();
    w.put(DocId(0), &pack(&vec![-2048; D])).unwrap();
    w.put(DocId(65536), &pack(&vec![2047; D])).unwrap();
    w.delete(DocId(0)).unwrap();
    w.put(DocId(0), &pack(&vec![-1; D])).unwrap();
    w.delete(DocId(504)).unwrap();
    w.delete(DocId(504)).unwrap();
    w.attr(DocId(65536), 7).unwrap();
    w.commit().unwrap();
    assert_eq!(
        index
            .search(&qs)
            .k(1)
            .execute_on_snapshot(&old)
            .unwrap()
            .hits,
        first.hits
    );
    let mut current = data.clone();
    current.retain(|(id, _)| *id != 504);
    current.iter_mut().find(|r| r.0 == 0).unwrap().1.fill(-1);
    current.push((65536, vec![2047; D]));
    let truth = oracle(&current, &qs, 100, |_| true);
    drop(old);
    index.store().flush().unwrap();
    drop(index);
    let index = ProgressiveScaled12::open(YesnoStore::open(dir.path()).unwrap(), 1, m).unwrap();
    for n in [1, 8] {
        let found = index
            .search(&qs)
            .k(100)
            .threads(n)
            .frontier_factor(1)
            .execute()
            .unwrap();
        let got: Vec<Vec<_>> = found
            .hits
            .into_iter()
            .map(|q| q.into_iter().map(|h| (h.id.0, h.score)).collect())
            .collect();
        assert_eq!(got, truth);
    }
    assert_eq!(index.len().unwrap(), 600);
}
#[test]
fn batch_tails_and_format_refusals() {
    let dir = tempfile::tempdir().unwrap();
    let m = model();
    let index =
        ProgressiveScaled12::create(YesnoStore::open(dir.path()).unwrap(), 3, m.clone()).unwrap();
    let data: Vec<_> = (0..43)
        .map(|id| {
            (
                id,
                (0..D)
                    .map(|d| ((id as usize * 193 + d * 47) % 4096) as i16 - 2048)
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let mut w = index.writer();
    for (id, row) in &data {
        w.put(DocId(*id), &pack(row)).unwrap();
    }
    w.commit().unwrap();
    index.store().flush().unwrap();
    drop(index);
    let index =
        ProgressiveScaled12::open(YesnoStore::open(dir.path()).unwrap(), 3, m.clone()).unwrap();
    let q: Vec<_> = (0..33)
        .map(|i| {
            let mut v = vec![-1.; D];
            v[i] = 2.;
            m.prepare_query(&v).unwrap()
        })
        .collect();
    let truth = oracle(&data, &q, 7, |_| true);
    // Empty inputs, every short physical group, and every second-tile tail.
    // In particular, 5/9/13 must round UP; all scores come from independent
    // signed-coordinate dots after a real close/reopen, at both worker counts.
    for count in 0..=q.len() {
        for workers in [1, 8] {
            let result = index
                .search(&q[..count])
                .k(7)
                .threads(workers)
                .execute()
                .unwrap();
            let got: Vec<Vec<_>> = result
                .hits
                .into_iter()
                .map(|q| q.into_iter().map(|h| (h.id.0, h.score)).collect())
                .collect();
            assert_eq!(got, truth[..count], "queries={count}, workers={workers}");
        }
    }
    let bad = Scaled12::fit(D, [vec![0.5; D], vec![-2.; D]].iter().map(Vec::as_slice)).unwrap();
    // Normalization may make a uniform fit identical; change coordinate ranges.
    let mut fit = vec![1.; D];
    fit[0] = 10.;
    let bad = Scaled12::fit(D, [fit.as_slice()]).unwrap_or(bad);
    assert!(ProgressiveScaled12::open(index.store().clone(), 3, bad).is_err());
    assert!(index.search(&q).frontier_factor(0).execute().is_err());
    assert!(
        index
            .writer()
            .put(DocId(u64::MAX), &pack(&vec![0; D]))
            .is_err()
    );
    let foreign_dir = tempfile::tempdir().unwrap();
    let foreign = YesnoStore::open(foreign_dir.path()).unwrap();
    let mut b = haiiie_core::Batch::new();
    b.insert(KeySpace::new(9).forward_high(), 0);
    foreign.write(&b).unwrap();
    assert!(Index::create(foreign.clone(), 9, 64).is_err());
    assert!(ProgressiveScaled12::create(foreign, 9, m).is_err());
    assert!(index.writer().put(DocId(1), &[0]).is_err());
}

#[derive(Clone)]
struct FaultStore {
    inner: YesnoStore,
    state: std::sync::Arc<FaultState>,
}
struct FaultState {
    mode: std::sync::atomic::AtomicUsize,
    snapshots: std::sync::atomic::AtomicUsize,
    live: u64,
}
struct FaultSnap {
    inner: haiiie_core::YesnoSnapshot,
    store: FaultStore,
}
struct FaultPrefixes {
    inner: Box<dyn haiiie_core::store::PrefixBatches>,
    store: FaultStore,
    calls: usize,
    version: u64,
}
impl SetStore for FaultStore {
    type Snap = FaultSnap;
    fn snapshot(&self) -> haiiie_core::Result<Self::Snap> {
        let count = self
            .state
            .snapshots
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if count > 0 {
            assert_eq!(
                self.inner.db().live_readers(),
                0,
                "old query/snapshot survived retry"
            );
        }
        Ok(FaultSnap {
            inner: self.inner.snapshot()?,
            store: self.clone(),
        })
    }
    fn write(&self, b: &haiiie_core::Batch) -> haiiie_core::Result<u64> {
        self.inner.write(b)
    }
    fn supports_chunk_patch(&self) -> bool {
        true
    }
}
impl SetSnapshot for FaultSnap {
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
    fn load_block(
        &self,
        k: u64,
        b: u64,
        out: &mut haiiie_core::BlockMask,
    ) -> haiiie_core::Result<bool> {
        self.inner.load_block(k, b, out)
    }
    fn open_lanes(
        &self,
        k: &[u64],
    ) -> haiiie_core::Result<Option<Box<dyn haiiie_core::store::Lanes>>> {
        self.inner.open_lanes(k)
    }
    fn supports_bounded_lanes(&self) -> bool {
        true
    }
    fn open_lanes_prefix_range(
        &self,
        k: &[u64],
        l: u64,
        h: u64,
    ) -> haiiie_core::Result<Option<Box<dyn haiiie_core::store::Lanes>>> {
        self.inner.open_lanes_prefix_range(k, l, h)
    }
    fn open_prefix_batches(
        &self,
        k: &[u64],
        l: u64,
        h: u64,
    ) -> haiiie_core::Result<Option<Box<dyn haiiie_core::store::PrefixBatches>>> {
        Ok(self.inner.open_prefix_batches(k, l, h)?.map(|inner| {
            Box::new(FaultPrefixes {
                inner,
                store: self.store.clone(),
                calls: 0,
                version: self.version(),
            }) as Box<dyn haiiie_core::store::PrefixBatches>
        }))
    }
}
impl haiiie_core::store::PrefixBatches for FaultPrefixes {
    fn prefix_batch_limit(&self) -> usize {
        self.inner.prefix_batch_limit()
    }
    fn prepare_prefix_batch(&mut self, p: &[u64]) -> haiiie_core::Result<()> {
        self.inner.prepare_prefix_batch(p)
    }
    fn with_prefix_block(
        &mut self,
        l: usize,
        p: u64,
        f: &mut dyn FnMut(&haiiie_core::BlockMask),
    ) -> haiiie_core::Result<()> {
        self.calls += 1;
        if self.calls == 2 {
            let mode = self
                .store
                .state
                .mode
                .swap(0, std::sync::atomic::Ordering::SeqCst);
            if mode == 1 {
                let mut b = haiiie_core::Batch::new();
                b.remove(self.store.state.live, 504);
                self.store.inner.write(&b)?;
                return Err(haiiie_core::Error::SnapshotExpired {
                    version: self.version,
                });
            } else if mode == 2 {
                return Err(haiiie_core::Error::Io(std::io::Error::other(
                    "permanent LOW read failure",
                )));
            }
        }
        self.inner.with_prefix_block(l, p, f)
    }
}
#[test]
fn expiry_discards_partial_cache_and_restarts_only_after_the_old_version_drains() {
    for mode in [1, 2] {
        let dir = tempfile::tempdir().unwrap();
        let m = model();
        let state = std::sync::Arc::new(FaultState {
            mode: std::sync::atomic::AtomicUsize::new(0),
            snapshots: std::sync::atomic::AtomicUsize::new(0),
            live: KeySpace::new(1).live(),
        });
        let store = FaultStore {
            inner: YesnoStore::open(dir.path()).unwrap(),
            state: state.clone(),
        };
        let index = ProgressiveScaled12::create(store, 1, m.clone()).unwrap();
        let mut w = index.writer();
        for (id, row) in rows() {
            w.put(DocId(id), &pack(&row)).unwrap();
        }
        w.commit().unwrap();
        let previous_version = index.store().inner.snapshot().unwrap().version();
        state
            .snapshots
            .store(0, std::sync::atomic::Ordering::SeqCst);
        state.mode.store(mode, std::sync::atomic::Ordering::SeqCst);
        let qs = queries(&m);
        let found = index.search(&qs).k(1).threads(8).retries(1).execute();
        assert_eq!(
            state.mode.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "fault never reached the second LOW prefix"
        );
        if mode == 1 {
            let found = found.unwrap();
            assert_eq!(found.retries, 1);
            assert_eq!(found.hits[0][0].id, DocId(511));
            assert_eq!(found.hits[1][0].id, DocId(0));
            assert_eq!(found.version, previous_version + 1);
            assert_eq!(state.snapshots.load(std::sync::atomic::Ordering::SeqCst), 2);
        } else {
            assert!(matches!(
                found,
                Err(haiiie_embed::ScaledBatchError::Store(
                    haiiie_core::Error::Io(_)
                ))
            ));
            assert_eq!(state.snapshots.load(std::sync::atomic::Ordering::SeqCst), 1);
        }
        assert_eq!(index.store().inner.db().live_readers(), 0);
    }
}

#[test]
fn equality_of_the_discarded_bound_requires_refinement_for_a_smaller_id() {
    let dir = tempfile::tempdir().unwrap();
    let m = model();
    let index =
        ProgressiveScaled12::create(YesnoStore::open(dir.path()).unwrap(), 1, m.clone()).unwrap();
    let mut retained = vec![0; 384];
    retained[0] = 16;
    retained[1] = 1;
    let mut discarded = vec![0; 384];
    discarded[0] = 15;
    let mut w = index.writer();
    w.put(DocId(100), &pack(&retained)).unwrap();
    w.put(DocId(0), &pack(&discarded)).unwrap();
    w.commit().unwrap();
    index.store().flush().unwrap();
    let mut v = vec![0.; 384];
    v[0] = 1.;
    v[1] = -1.;
    let queries = [m.prepare_query(&v).unwrap()];
    assert_eq!(queries[0].weights()[0], -queries[0].weights()[1]);
    for workers in [1, 8] {
        let found = index
            .search(&queries)
            .k(1)
            .frontier_factor(1)
            .threads(workers)
            .execute()
            .unwrap();
        assert_eq!(found.stats.fallback_queries, 1);
        assert_eq!(found.hits[0][0].id, DocId(0));
        assert_eq!(found.hits[0][0].score, 15 * queries[0].weights()[0]);
    }
}

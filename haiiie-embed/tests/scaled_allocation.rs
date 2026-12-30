//! Allocation growth beyond the real store's per-container ownership cost.
//!
//! A reopened YesnoStore currently allocates on every persisted container read:
//! the extent guard, Arrow buffer wrapper and header/trailer reads are not free.
//! The original whole-path +8 hypothesis failed at 109 -> 377 allocations for
//! Scaled8 and 112 -> 380 for Scaled12 over 8 -> 96 sparse forward prefixes.
//! This guard instead compares against a matched held-lane read of those same
//! prefixes. It defends the scorer's reused scratch, not upstream ownership.
//!
//! Sparse point-written fixtures contain Array/Run chunks; dense packed fixtures
//! must contain Bitmap chunks. The census is dropped before counting, since
//! retaining its Containers would pin extent guards and undercount normal reads.
//! Dimensions, query tile, k and workers stay fixed within each growth pair.
//! Complete independent signed-field top-ks, including a unique late winner,
//! prevent skipping prefixes from disguising an allocation regression.

use haiiie_core::{
    BLOCK_ORDINALS, BLOCK_WORDS, CodeRef, DocId, Index, RowHit, SetSnapshot, SetStore,
    YesnoSnapshot, YesnoStore,
};
use haiiie_embed::{Scaled8, Scaled12};
use haiiie_testkit::counting_alloc::{self, Counting};

#[global_allocator]
static ALLOC: Counting = Counting;

const DIMS: usize = 17;
const QUERIES: usize = 16;
const K: usize = 4;

// Two complete healthy passes, one counted measurement/cell/pass, reopened
// fixtures at dims17/querytile16/k4:
//                      sparse (batch/read)            dense (batch/read)
// Scaled8 workers1:     93/57 -> 361/325               95/59 -> 363/327
// Scaled12 workers1:    97/58 -> 371/332               98/59 -> 366/327
// Four-worker scheduling changed individual counts slightly; the scorer's
// growth beyond read-control growth was -4..7 across the two complete passes.
// 24 separates that range from one extra allocation at each visited prefix
// (growth +88). A private copy injects one black_box(vec![0u64; BLOCK_WORDS]) allocation
// in each codec's prefix loop; the complete result oracle still passes, then
// this budget fails in every cell below. Numbers are batch/read at 8 -> 96:
// Scaled8 sparse/w1: 101/57 -> 457/325; dense/w1: 103/59 -> 459/327
// Scaled12 sparse/w1:105/58 -> 467/332; dense/w1: 106/59 -> 462/327
// Scaled8 sparse/w4: 252/125 -> 616/399; dense/w4:257/130 -> 618/398
// Scaled12 sparse/w4:256/122 -> 624/408; dense/w4:260/130 -> 620/399
// Excess growth is 82..93, strictly beyond the 24 bound in every configuration.
// Independently truncating each worker's prefix range by one fails the ordered
// hit oracle for both codecs, both densities and both worker counts. A pristine
// copied crate runs the unchanged guards successfully; no main source is patched.
const PREFIX_SLACK: u64 = 24;

fn vectors() -> Vec<Vec<f32>> {
    (0..QUERIES)
        .map(|id| {
            (0..DIMS)
                .map(|coordinate| ((id * 13 + coordinate * 7) % 61) as f32 - 30.0)
                .collect()
        })
        .collect()
}

fn integer_dot(row: &[u64], weights: &[i64], bits: usize) -> i64 {
    let mask = (1u64 << bits) - 1;
    weights
        .iter()
        .enumerate()
        .map(|(coordinate, &weight)| {
            let bit = coordinate * bits;
            let mut field = row[bit / 64] >> (bit % 64);
            if bit % 64 + bits > 64 {
                field |= row[bit / 64 + 1] << (64 - bit % 64);
            }
            let field = field & mask;
            let signed = if field & (1 << (bits - 1)) == 0 {
                field as i64
            } else {
                field as i64 - (1 << bits)
            };
            signed * weight
        })
        .sum()
}

fn read_control(index: &Index<YesnoStore>, snap: &YesnoSnapshot, workers: usize) -> u64 {
    let rows_per = u64::from(index.meta().rows_per_block);
    let n = snap.max(index.keys().live()).expect("max").expect("rows") + 1;
    let prefixes = n.div_ceil(rows_per);
    let width = prefixes.div_ceil(workers as u64);
    // Both fixture sizes fit in one LIVE block. Therefore the fused scan and
    // this control each read LIVE once per worker, without a crossing mask.
    assert!(n < BLOCK_ORDINALS);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|worker| {
                scope.spawn(move || {
                    let lo = worker as u64 * width;
                    let hi = (lo + width).min(prefixes);
                    let mut lanes = snap
                        .open_lanes_prefix_range(&[index.keys().forward()], lo, hi)
                        .expect("control lanes")
                        .expect("YesnoStore lanes");
                    let mut live = [0; BLOCK_WORDS];
                    let mut live_block = u64::MAX;
                    let mut visited = 0;
                    for prefix in lo..hi {
                        let block = prefix * rows_per / BLOCK_ORDINALS;
                        if block != live_block {
                            snap.load_block(index.keys().live(), block, &mut live)
                                .expect("live");
                            live_block = block;
                        }
                        lanes
                            .with_block(0, prefix, &mut |mask| {
                                std::hint::black_box(mask);
                                visited += 1;
                            })
                            .expect("forward");
                    }
                    visited
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("control worker"))
            .sum()
    })
}

struct Fixture<'a> {
    bits: usize,
    model_id: [u8; 32],
    code_bits: u32,
    codes: &'a [Vec<u64>],
    weights: &'a [Vec<i64>],
}

fn measure(
    fixture: &Fixture<'_>,
    prefixes: u64,
    workers: usize,
    dense: bool,
    search: impl Fn(&Index<YesnoStore>, &YesnoSnapshot, usize) -> Vec<Vec<RowHit>>,
) -> (u64, u64) {
    let dir = tempfile::tempdir().expect("store directory");
    let index = Index::create_with_model_id(
        YesnoStore::open(dir.path()).expect("open"),
        7,
        fixture.code_bits,
        fixture.model_id,
    )
    .expect("create");
    let rows_per = u64::from(index.meta().rows_per_block);
    let last = prefixes * rows_per - 1;
    let mut rows = Vec::new();
    for prefix in 0..prefixes {
        for slot in 0..rows_per {
            if dense || slot == 0 || slot == rows_per - 1 {
                let id = DocId(prefix * rows_per + slot);
                let code = if id.get() == last {
                    QUERIES - 1
                } else {
                    (id.get() as usize) % (QUERIES - 1)
                };
                rows.push((id, fixture.codes[code].clone()));
            }
        }
    }
    let mut writer = index.writer();
    if dense {
        assert!(writer.try_put_model_tile(&rows).expect("packed rows"));
    } else {
        for (id, code) in &rows {
            writer.put(*id, CodeRef::Dense(code)).expect("point row");
        }
    }
    writer.commit().expect("commit");
    index.store().flush().expect("checkpoint");
    drop(index);
    let index =
        Index::open(YesnoStore::open(dir.path()).expect("reopen store"), 7).expect("reopen index");
    {
        let native = index.store().db().snapshot().expect("native snapshot");
        let forward = native
            .load(index.keys().forward())
            .expect("container census");
        assert_eq!(forward.chunks().count(), prefixes as usize);
        for (_, container) in forward.chunks() {
            let kind = format!("{:?}", container.kind());
            if dense {
                assert_eq!(kind, "Bitmap", "packed dense FWD fixture");
            } else {
                assert!(kind == "Array" || kind == "Run", "sparse FWD kind: {kind}");
            }
        }
    } // Drop every census Container before warming and counting ownership.
    let snap = index.store().snapshot().expect("snapshot");
    search(&index, &snap, workers);
    let (visited, read_count) = counting_alloc::count(|| read_control(&index, &snap, workers));
    assert_eq!(visited, prefixes, "control visits every FWD prefix");
    let (hits, batch_count) = counting_alloc::count(|| search(&index, &snap, workers));
    let expected: Vec<_> = fixture
        .weights
        .iter()
        .map(|query| {
            let mut hits: Vec<_> = rows
                .iter()
                .map(|(id, row)| RowHit {
                    id: *id,
                    score: integer_dot(row, query, fixture.bits),
                })
                .collect();
            hits.sort_by_key(|hit| (std::cmp::Reverse(hit.score), hit.id));
            hits.truncate(K);
            hits
        })
        .collect();
    assert_eq!(
        expected[QUERIES - 1][0].id,
        DocId(last),
        "unique late-prefix winner"
    );
    assert_eq!(
        hits, expected,
        "{}-bit/{prefixes} prefixes/{workers} workers/dense={dense}",
        fixture.bits
    );
    (batch_count, read_count)
}

macro_rules! guard {
    ($model:ident, $bits:expr) => {{
        let _serial = counting_alloc::lock();
        let documents = vectors();
        let model = $model::fit(DIMS, documents.iter().map(Vec::as_slice)).expect("fit");
        let codes: Vec<_> = documents.iter().map(|doc| model.encode_document(doc).expect("encode")).collect();
        let queries: Vec<_> = documents.iter().map(|doc| model.prepare_query(doc).expect("prepare")).collect();
        let weights: Vec<_> = queries.iter().map(|query| query.weights().to_vec()).collect();
        let fixture = Fixture { bits: $bits, model_id: model.model_id(), code_bits: model.code_bits(), codes: &codes, weights: &weights };
        for dense in [false, true] {
            for workers in [1, 4] {
                let run = |prefixes| measure(&fixture, prefixes, workers, dense,
                    |index, snap, workers| model.search_batch_on_snapshot(index, snap, &queries, K, workers).expect("batch"));
                let (small, small_read) = run(8);
                let (large, large_read) = run(96);
                eprintln!("{} workers={workers} dense={dense}: batch {small}->{large}; read {small_read}->{large_read}", stringify!($model));
                assert!(small > small_read && large > large_read, "allocation counter control must see tile/heaps/output work");
                let batch_growth = i128::from(large) - i128::from(small);
                let read_growth = i128::from(large_read) - i128::from(small_read);
                assert!(batch_growth <= read_growth + i128::from(PREFIX_SLACK),
                    "{} fused batch allocated {small}->{large} over 8 -> 96 prefixes (held-lane read {small_read}->{large_read}), workers={workers}, dense={dense}; per-prefix scorer scratch exceeds measured container ownership", stringify!($model));
            }
        }
    }};
}

#[test]
fn scaled8_fused_overhead_does_not_grow_per_forward_prefix() {
    guard!(Scaled8, 8);
}
#[test]
fn scaled12_fused_overhead_does_not_grow_per_forward_prefix() {
    guard!(Scaled12, 12);
}

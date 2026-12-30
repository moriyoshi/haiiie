# Parallel Cursors and Published Reads

## Summary

Parallel scan behavior depends on both upstream shared read state and the
range each worker plans. Removing one mutex can expose a second shared cost;
published views must also preserve the calibrated allocation budget.

## Key Facts

- FWD's single key resides on one yesno shard, so a per-chunk shard-store
  mutex serialized row workers even over disjoint document ranges.
- Publishing immutable reader metadata removes that lock while a snapshot's
  reader slot pins the referenced storage.
- Copying published class/segment maps per stream introduced one then two
  allocations per added lane. Shared Arc views removed them without a raised
  budget.
- A worker's FWD cursor must be bounded by its assigned ID range; parallel
  arithmetic alone does not reduce full-key planning.
- The eight-worker cap and single-key format were not changed by these fixes.

## Details

### Open contention is a distinct frame

The matched open-only probe on 1,048,576 D=256 rows used twenty saved
queries, three rounds and 129-156 DIM/Z keys. Serial open, existing threads
signalled serially, concurrent shared-snapshot open and separate-snapshot
open measured 0.319/0.331/0.618/0.599 ms median. Thus the concurrent penalty
was about 1.9x, not the 3x obtained by comparing unrelated stage probes.
tcmalloc improved serial open without removing the concurrent floor.

Counterbalanced DIM rotation later reduced the open-only stage by 6.5%,
but the production-descent full-scan prototype did not reproduce a query
gain. Rotation and changed block scheduling were therefore not adopted.
These investigations are in `.agents-workspace/tmp/invprofile-current/`,
`.agents-workspace/tmp/tiled-worker-profile/`
and lane-rotation scratch frames of JOURNAL, not a current planner rule.

### Published views and their allocation constraint

yesno's initial published-chunk path removed the outer shard-store mutex
but retained shared verification/segment/pinned-buffer state. Its next
segment striping helped upstream's one-key benchmark but still failed
haiiie's real-store width guard. With otherwise identical haiiie code:

| Embedded yesno revision/shape | Narrow / wide allocations | Width delta |
|---|---:|---:|
| Clean old `52ab729` | 216 / 2,461 | 2,245 |
| Clean `30aa4fc`, copied class map | 235 / 2,728 | 2,493 |
| Further dirty segment-list copy | 254 / 2,995 | 2,741 |

The fixture is the D=512, 2,000-row, eight/256-query-bit tiled width test.
Each added 248 allocations corresponds to the 248 added query lanes.
Source inspection linked the growth to class-map and segment-list copies;
the shape, not a precisely sampled allocation stack, supplied the attribution.

At `9ed609ffa7931712a4631bf723d6406f6cb65da8`, both maps are shared behind
Arc and published open consists of refcount clones rather than vector copies.
The unchanged +2,300 guard passes and the clean integration gate passes.
The upstream size-class ladder changed at the same revision; prior shard
fixtures are refused and must be rebuilt, not compared with mixed formats.

### Bounded worker plans close the local gap

The matched `scaled-9ed609f/REPORT.md` study rebuilt 1,002,235-row D=384
MIRACL EN e5 fixtures under old `bc8f31b` and new `9ed609f`. All 64 cells
passed CPU/disk edges; 704 split/production and 352 old/new full top-100
comparisons matched. Eight-worker manually split Scaled12 fell 94.1 to
27.9 ms; zero-scoring traversal fell 88.9 to 20.9 ms, and voluntary switches
fell from about 5,700 to 25 per worker. One-worker real scoring was unchanged.
Production still took 53.6 ms because each worker planned the entire FWD key.

Bounding production's cursor by its existing worker range changed no
admissions, scores, snapshot or merge. The paired follow-up used the same
rebuilt fixture, first 22 queries with two warm-ups, eight fast cores,
ABBA order and both-edge host qualification. Before medians were
44.251/46.115 ms versus 27.383/27.748 after, with all 88 complete
serial/parallel top-100 checks matching. Source hashes and gates are in
`.agents-workspace/tmp/row-prod-gap/REPORT.md`. The nearby 27.9 split result
is a different experiment, not a measured equality with production.

## Files

- `haiiie-core/src/search.rs`: range partitioning and bounded worker lanes.
- `haiiie-core/src/yesno_store.rs`: range-stream adaptation.
- `haiiie-testkit/tests/m6_parallel.rs`: complete result determinism.
- `haiiie-testkit/tests/allocation.rs`: published-reader integration witness.

## Test Coverage

The parallel, borrowed-row and resume regressions check the final source.
The clean `9ed609f` integration gate passed after bounded worker planning.
The allocation guard is never skipped to declare a candidate acceptable:
diagnostic tests excluding it merely localized the upstream regression.

## Pitfalls

A zero-scorer traversal measures setup/read cost, not kernel throughput.
Separate snapshots did not fix the open-only floor. Large voluntary-switch
counts support serialization but do not identify every remaining lock.
Published immutable metadata is safe only while the snapshot protects it;
the optimization does not permit bare storage references after expiry.

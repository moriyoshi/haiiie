# Transactional Ingest and Reader Tails

## Summary

Ingest improvements preserve ordered atomic mutations while reducing work
that does not affect the stored code. Encoder cost, point operations, packed
patches, commit frequency and checkpoint cost must be measured separately.
Concurrent-reader tails are sensitive to actual changed writes and cursor
planning, not merely to checkpoint frequency.

## Key Facts

- A replacement emits only changed bits. An identical re-put is a no-op,
  so an old same-code writer benchmark no longer represents updates.
- Model-bound indexes omit unused binary DIM/Z/STAT views; binary indexes
  still maintain them.
- Fresh aligned runs use packed tiles; repeated, overwritten, unaligned or
  otherwise declined rows retain the ordered point path.
- Encoding can run in parallel, but codes and errors join in input order
  before one ordered writer mutates storage.
- A rare large enum variant widens every batch element unless boxed.

## Details

### Point writes and safe packed admission

The original large operation count was partly an ordering problem: interleaving
keys made upstream sort too much. Key-major staging improved that cost before
columnar accumulation was implemented. Later changed-bit emission reduced
replacement writes and removed the historical same-code workload's mutations.
`flush_if_large` is explicit because an automatic commit would change partial
stream-failure semantics.

Packed residual tiles build FWD containers directly and patch them atomically
with LIVE/attributes. They are not whole-key replacement images. Admission
must prove the run is fresh, contiguous and aligned; overwrites/deletes/re-adds
still use point operations. A delete followed by put in one batch must update
the writer's liveness cache, or the subsequent put can emit a difference
against a row that the queued delete will erase.

The `Op::PatchChunk` pair previously held two 56-byte Containers inline,
widening every point-write Op from its necessary 32-byte bound to 128 bytes.
Boxing the masks restored 32 bytes and left patch semantics unchanged.
The relative `op_layout` guard derives its bound from the widest necessary
inline payload; an allocation counter alone could not detect this vector-width
regression. Upstream independently reproduced the same enum trap.

### Commit count changes the measured gain

The historical `2bef837` dirty-code / clean yesno `f7f9daf` rebaseline used
96,903 COCO-512 residual rows and 95 packed tiles. Its packed write step was
0.031-0.042 s versus 2.717-2.719 point, but packed used one final commit
while point flushed by pending operation count. It checked live-query recovery,
not every code byte. The 1.1% claim belongs to those unequal-commit arms.

The matched control pre-encoded outside the writer timer, committed after
every 1,024 rows in both arms, checkpointed, closed/reopened and compared
all eight FWD words of every row. Three fresh runs per arm yielded:

| Arm | Writer build, s | WAL bytes | Checkpoint, s | Reopen + exhaustive comparison, s |
|---|---|---:|---|---|
| point95 | 1.530 / 1.539 / 1.487 | 49,434,600 | 0.407 / 0.432 / 0.435 | 0.143 / 0.130 / 0.142 |
| tile95 | 0.501 / 0.497 / 0.497 | 6,298,688 | 0.426 / 0.410 / 0.438 | 0.137 / 0.134 / 0.135 |

Its 2.97-3.10x writer gain has a vmstat preflight but not per-run edge
samples. It corroborates the mechanism without replacing a stricter gated
frame. Construction is `packed-chunk-handoff-20260923/src/bin/haiiie_tile.rs`.

An unrelated qemu-img build once drove binary ingest from roughly 36 to
83-89 s while host CPU remained 90% idle. WAL-bound ingest needs disk
qualification and an in-band pure-CPU control; CPU idle alone misses that
interference. The later SHA-stamped upstream four-gate verdict for `f7f9daf`
closed its evidence gap; the earlier unstamped exit codes had described its
parent, not that revision.

### Encoding and served writing

The serial encoder's bounded float sign arithmetic and contiguous integer
norm reconstruction preserve the sequential rounding decisions. Ordered
parallel `encode_documents` accepts a bounded slice and explicit workers,
returns the first input error, and does not mutate a writer on failure.
Reusable scratch was byte-exact but too small a gain to justify an API.
The streamed pipeline holds a bounded encoded tile while one writer commits
the preceding tile; it does not retain document floats in the index.

Socket Apply remains a point-operation transport. Flight negotiates
`FEATURE_CONTAINER_PUT` for fresh additive container batches, preflights
the whole atomic transaction and retains ordered mutations for clears or
other non-additive work. On clean yesno `52ab729`, separate yesnod,
96,903 COCO-512 rows, seed-7 model and twenty encoding workers, two
quiet runs per arm measured Flight point writing 8.239-8.727 s and packed
0.116-0.199 s. Encode/checkpoint were separate; every peer top-10 ID file
matched embedded, and all 95 tiles were accepted. See
`.agents-workspace/tmp/p3packed-20261005/REPORT.md`. This is not socket
write performance or a total build ratio.

### Exact encoder optimization bounds

Contiguous norm reconstruction reads each signed-i16 decoder row and adds
i32 components, then widens before squaring. The coefficient/model bound
`500*2047 = 1023500` covers every partial component. This integer reordering
is exact independently of a sampled code-equality run.

For 512-coordinate sign atoms, four independent f32 accumulators are accepted
only when their conservative error bound proves the same sign as the original
dependent serial sum. The bound combines the residual maximum component
and cached atom L1 norm: the derived serial/four-lane error is below
3.85e-5 times the absolute product sum, and the acceptance uses 1e-4 plus
1e-30 for subnormal rounding. A half-f32::MAX overflow guard and uncertain
signs take the original serial expression in its original order. Other
model widths retain serial. This is not permission to change float rounding
and merely compare average recall afterward.

On seed-7 COCO-512's 96,903 documents, three full passes compared every
production byte with the retained serial encoder. All 48,451,500 sign
decisions matched per candidate pass; 146,426, 0.302%, fell back. Production
encode was 8.154-8.209 s versus staged serial 14.959-15.017, excluding
writer/checkpoint. Scratch/model provenance is
`.agents-workspace/tmp/packed-chunk-handoff-20260923/src/bin/encode_profile.rs`
and model `ae9d20c37491ef3d928c40bc0145864438483be4ae9c7b567c13301312042f89`.
These historical haiiie `2bef837` working-tree measurements are not current
end-to-end service latency.

The earlier contiguous-encoder experiment retained the old strided loop
and compared all 96,903 code bytes. Encoder-only wall was 27.484 s old
serial, 15.609 new serial and 3.960 new with twenty workers in 1,024-row
batches. A first-8,192-row twenty-worker batch sweep at 64/128/256/512/1024
rows took 0.268/0.150/0.142/0.136/0.133 s. This is the derivation for the
bounded service batch, not evidence that transport or WAL gained those ratios.
See `.agents-workspace/tmp/ingest-encode-20260923/`.

### Producer cancellation and prefix durability

The capacity-one encode/write pipeline bounds queued encoded chunks. If the
ordered writer exits, it aborts the producer instead of leaving background
work alive. A packed tile followed by an invalid prefetched message preserves
exactly the already committed prefix. The compare-after-reopen fixture checks
every FWD code byte, not merely the number of rows that a live query sees.

The private producer control used COCO-512's 96,903 rows, twenty encoder
workers, 1,024-row chunks and 95 matched commits. Three disk-preflight-quiet
serial totals were 1.312/1.347/1.313 s versus overlap 0.779/0.936/0.725.
Both arms reopened and compared all codes. VmHWM of 394,704-394,992 KiB
included preloaded input and failed to observe extra peak: that is not a
general memory bound. Loopback service ranges still overlapped, so that
control does not establish a service-wide speedup. Construction is
`.agents-workspace/tmp/packed-chunk-handoff-20260923/src/bin/pipeline_tile.rs`.

### Socket cap performance at equal document semantics

The clean `52ab729` cap A/B uses 8,192 pre-encoded seed-7 COCO residual
rows and 2,094,049 point operations, one separate fresh 32-shard yesnod per
arm, arena socket, and the same Index::Writer. Only the advertised cap and
matching flush boundary differ. It reserves 514 ops before each document,
so a document never splits across commits. Three runs per arm qualified at
both CPU/disk edges; fresh embedded opens verified every FWD bit and all
8,192 LIVE IDs after server exit. Encoding is outside the writer timer.

| Cap | Commits | Writer time, s | Checkpoint, s |
|---:|---:|---|---|
| 2,621 | 913 | 5.190-5.482, median 5.291 | 0.523-0.570 |
| 16,384 | 131 | 0.835-0.847, median 0.844 | 0.506-0.611 |

The 6.27x median gain is commit framing for this corpus, not a socket/Flight
ranking or full 96,903-row throughput. Fixture SHA is
`3491f855c821d9310bc7d22d827f722da89f7001a593d2ee13589f8edc9c6a75`;
construction is `.agents-workspace/tmp/socket-write-bench-20261004/src/bin/cap_rerun.rs`
and `run_cap.py`. The actual write limit is negotiated; unavailable
max_atomic_ops returns the protocol ceiling so the write reports the
connection error instead of falsely labeling the document too large.

### Changed writes and query tails

The P5 rebaseline uses 2,097,152 balanced D=256 rows with actual changed-code
overwrites and policy checkpoints. Qualified one/eight-worker query
median/p99/max were 5.38/25.24/39.32 and 3.74/21.97/30.55 ms, with
8k-24k changed docs/s and three checkpoints. The historical same-code
control now runs hundreds of thousands of re-puts/s and cannot be compared
to the older real-write tail. See `remeasure-20261003/REPORT-p5.md`.

Deferred-checkpoint and commit-interval controls show that the tail persists
without checkpoints and overlaps changed commits. Overlap is association,
not a lock-wait trace. A separate fixed-cohort residual-reader tail was largely
whole-FWD planning and was closed by bounded cursors; see
`forward-rows-and-filtered-scans.md`. These two causes must not be merged.

## Files

- `haiiie-core/src/index.rs` and `store.rs`: ordered differences, patches, Op.
- `haiiie-embed/src/residual.rs`: exact sign/norm encoder and parallel batches.
- `haiiie-grpc/src/service.rs`: bounded ingestion pipeline.
- `haiiie-peer/src/write.rs`: negotiated container/point Flight transport.

## Test Coverage

`op_layout`, `churn`, `row_boundary` and residual tests cover width,
delete/re-add, packed admission/fallback and exact bytes after reopen.
`haiiie-peer/tests/channel.rs` includes real-socket writes and Flight packed
feature negotiation. Worker-count tests compare encoding bytes and ordered
errors against the serial oracle. Uncertain commits are never replayed.

## Pitfalls

Do not quote one-commit tile time as equal-commit speedup. A path that omits
binary views says nothing about binary ingestion. Fresh packed throughput
does not cover arbitrary updates. Checkpoint deferral cannot isolate a
commit lock by itself, and no-op writers cannot measure update interference.

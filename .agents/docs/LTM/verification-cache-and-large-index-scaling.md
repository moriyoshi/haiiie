# Verification Cache and Large-Index Scaling

## Summary

The checksum-verification cache explains part of warm sparse-scan scaling
when a long-lived mapping's working set fits its generations. Fresh mappings
still verify payloads. Capacity observations are threshold evidence for
particular working sets, not a rule to increase the cache with every corpus.

## Key Facts

- Embedded serving keeps one Db mapping; peer serving keeps yesnod's mapping.
  Open/scan/close harnesses do not exercise the same reuse condition.
- The published haiiie pin `9ed609f` contains `VERIFIED_GENERATION = 65_536`.
  The journal's earlier uncommitted/16K before-state is historical.
- Checksums were not disabled in any capacity control.
- Diagnostic miss counters add atomics; their timings are not production
  query latency.
- A scan too large to fit is not evidence for another blanket capacity raise.

## Details

### Scaling and the original attribution correction

The historical filtered curve has a knee, not a single exponent extrapolatable
from two points. Later held-cursor, borrowed-word and lazy-setup work removed
local terms. The 67,108,864-row persisted D=256 Balanced fixture demonstrates
exact results beyond earlier 16M/33M measurements, but does not validate an
extrapolated billion-row latency. Disk exhaustion in `/tmp` was once mistaken
for a storage-engine scale ceiling; environment capacity needs its own control.

A fresh/reused mapping pair initially measured 133.894/94.167 ms without
miss counts. The attribution to verification-cache reuse was withdrawn:
the subsequent 16K/32K controls had essentially the same misses despite
different timings. Direct miss counters, not that latency gap, establish
coverage.

The six-point 2026-09-14 scaling table predates source pinning and its entry
does not record exact compiler/query construction. Keep it as historical
reported evidence, not a reproducible current release baseline:

| Rows | Point ingest docs/s | Serial ms | Eight workers ms | Every-1,024th-ID ms |
|---:|---:|---:|---:|---:|
| 262,144 | 31,882 | 0.9 | 0.8 | 0.3 |
| 1,048,576 | 32,373 | 4.0 | 2.0-2.1 | 1.1-1.2 |
| 2,097,152 | 32,125 | 8.2-8.3 | 3.9-4.0 | 2.3-2.4 |
| 4,194,304 | 32,871 | 16.9-17.1 | 6.6-7.3 | 4.6-4.7 |
| 8,388,608 | 32,478 | 34.9-35.3 | 12.8-14.6 | 10.2-10.3 |
| 16,777,216 | 33,939 | 72.8-73.5 | 24.6-25.2 | 24.4-24.5 |

Its empirical fit was `latency_ms = 1.479e-6*N^1.066`, maximum residual
3.3%. The 100M/1B figures were extrapolations, not measurements. Earlier
linear and N^1.18 estimates fitted read-path defects and were withdrawn;
six points showing a changed shape did not turn the new fit into an algorithmic
law. Later borrowed reads, planner changes and cache behavior supersede this
table for current latency.

The historical page-fault hypothesis for writer tails was tested on a
page-resident two-million-row fixture on a 121 GiB host. All reader major
fault deltas were zero across 1/8/32 shards despite large query tails.
That rules out a major-fault-driven disk mechanism in that observed frame;
it does not prove that every memory-resident workload is free of page-related
effects or that larger-than-RAM indexes behave the same. Reading an existing
kernel consequence counter was cheaper than simulating the suspected cause.

### The measured 67M point

The scale67 fixture used `Corpus::generate(5,256,N,Shape::Balanced)` at
N=67,108,864, namespace 1, Term(2) on every 1,024th ID, 8,000,000-op
flushes, refreshed stats, checkpoint/close/reopen. One embedded worker
searched Hamming top-10 with twenty seed-17 balanced queries, five timed
batches after two warmups. All 840 path/query executions matched an
independent regenerated scalar oracle. Host/disk edges passed. Source was
haiiie `b29114d` plus its recorded working diff and dirty yesno `b6973dc`,
so this is a source-bound measured point, not a clean-pin release verdict.

| Admission / path | Median ms/query | Range ms/query | Mean scored counter |
|---|---:|---:|---:|
| All / Auto | 148.262 | 146.917-149.419 | 10,240 |
| All / Gather | 1,000.931 | 999.903-1,010.520 | 67,108,864 |
| All / Inverted | 148.687 | 148.023-149.102 | 10,240 |
| Term(2) / Auto | 90.631 | 90.335-90.801 | 65,536 |
| Term(2) / Gather | 90.673 | 90.390-91.071 | 65,536 |
| Term(2) / Inverted | 150.531 | 150.143-150.623 | 10,240 |

The admitted filter actually contains 65,536 IDs. Inverted's scored counter
counts exact selected-score evaluations, not filter cardinality or rows
accumulated in bitmap planes. Corpus generation was 54.339 s, ingest
2,120.621 s and checkpoint 0.796 s; STAT-refresh duration was not captured.
The discarded first attempt confused scored with index length. Corrected
construction and raw bounds are in
`.agents-workspace/tmp/scale67-20261005/REPORT.md`.

### Persisted term-filter capacity control

The pinned scratch yesno `52ab729` instrument ran forced Gather against
Term(2), every 1,024th ID on 67,108,864 D=256 Balanced rows, scoring 65,536
rows. Five cold/five warm searches per arm, three warm-ups, full result
equality and CPU/disk edge gates accompanied the following medians:

| Generation | Mapping | Reverified regions | Verified bytes | Instrumented ms |
|---:|---|---:|---:|---:|
| 16,384 | Fresh | 68,397 | 540.0 MB | 193.566 |
| 16,384 | Reused | 68,259 | 539.7 MB | 135.033 |
| 65,536 | Fresh | 68,397 | 540.0 MB | 195.600 |
| 65,536 | Reused | 2,723 | 22.3 MB | 42.541 |

The cold behavior is unchanged; warm coverage improves. Term/explicit-ID
density sweeps and changed-writer controls show the benefit depends on the
combined working set. At some densities both capacities fit or neither does.
See `.agents-workspace/tmp/cache-policy-pinned-20261005/REPORT.md`.

The initial 985/711 ms write comparison was fixed-order and did not survive
the reverse-order control, whose writer medians were 806/801 ms. It cannot
support a write penalty or gain. Repeated writes/checkpoints reverified
fewer warm regions at 64K, but those post-write comparisons lacked an
independent changed-document oracle in some arms. A one-reader/one-writer
no-counter probe yielded query p95 132-142 versus 185-226 ms; it remains one
synthetic corpus and is not a multi-reader service objective.

### Memory and invalidation frames

Equal RSS/PSS samples did not establish equal cache memory. Valgrind Massif
3.22 over six interleaved rounds of Term(2/3/4), uninstrumented scratch source,
showed live-heap differences of 1,215,960 B and 1,143,336 B in opposite arm
orders. Both process peaks were about 32.9 MB because open-time allocator
rebuild dominated them. The roughly 1.1-1.2 MiB workload-end difference is
the sensitive observable; it is not a universal per-index budget.

An isolated repopulated BTreeMap invalidation test measured 121/153 ns at
16K/64K over 31 passes and excludes writes, commits and concurrent readers.
Upstream's later independent 70,000-extent/551 MB reuse test reported
80-106 ns/call without a capacity trend, anonymous growth 7.8-10.9 MiB
without a monotonic trend, and CRC/miss/hit costs of 667/89/26 ns for 8 KiB
regions. These are distinct constructions; do not merge their memory figures.
Miss bookkeeping was about 13% over hardware CRC, not a cliff.

### Accepted threshold and actual adoption

The isolated upstream one-file worktree based on `b6973dc` passed its Cargo
and PostgreSQL gates and reproduced warm 156.6 versus 44.5 ms at 16K/64K.
That entry originally still awaited a commit. Read-only inspection during
consolidation confirms both published `9ed609f` and clean integration
`44d44ee` contain the 65,536 constant. JOURNAL's later clean `9ed609f` pin
integration establishes adoption; the old TODO claim that it is uncommitted
and the sibling remains at 16K is superseded. This does not constitute a new
end-to-end 67M remeasurement under that pin.

## Files

- `haiiie-core/src/yesno_store.rs`: long-lived embedded Db ownership.
- `haiiie-peer/src/lib.rs`: server-owned mapping through snapshots.
- `YESNO_REVISION`: consumed source revision, separate from Cargo.lock.
- Scratch `.agents-workspace/tmp/cache-policy-pinned-20261005/` and
  `.agents-workspace/tmp/cache-policy-uninstrumented-20261005/`:
  miss, write, memory and density controls.

## Test Coverage

Existing exact-search and allocation tests constrain consuming the upstream
change. The cache-capacity probes are research, not a standing runtime API.
The 67M exactness checks used a regenerated scalar oracle; diagnostic post-write
equalities have narrower coverage as stated above. No upstream gate was run
by this consolidation.

## Pitfalls

Do not attribute unexplained warm/fresh latency differences from page residency
alone. Anonymous RSS, Massif live heap, cache entry estimates and physical
payload bytes have different denominators. The adopted threshold closes
implementation adoption, not every scaling or concurrent-write question.

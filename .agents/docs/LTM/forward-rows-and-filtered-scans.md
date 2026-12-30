# Forward Rows and Filtered Scans

## Summary

Selective exact search scores admitted packed rows through a retained FWD
cursor. Borrowing, limiting cursor plans and reducing candidates to top-k
solve different costs; none can be inferred merely from the row byte count.
The scan's bound, admission and scored rows must all come from one snapshot.

## Key Facts

- FWD is one global key. Its ordinal axis is code bits, not document IDs.
- `row_bits` is dimensions rounded up to a multiple of 64, at least 64;
  `rows_per_block = 65_536 / row_bits`. A row never straddles a chunk.
- One addressed `load_block` can open a fresh stream. A retained lane groups
  admitted rows by prefix and avoids repeating whole-key planning.
- The top-k of a union equals top-k over each part's top-k under the same
  total order. A bounded heap need not materialize a Hit for every row.
- Bounded cursor support is explicit; stores without it retain an exact
  fallback, not silently missing rows outside an optimization window.

## Details

### Three independent bottlenecks

The first forward executor materialized and sorted every admitted Hit to
return k. Per-block selection, then a bounded exact heap, removed this work
without changing which rows were examined. Scored counters must come from
the scorer, not the retained-Hit vector length: the old equality was an
accident that broke as soon as fewer hits were kept.

The original per-chunk FWD keys incurred a stream open for each visited
chunk. Merging them preserved global row ordinals while making one retained
cursor possible. Opening that merged key eagerly on Inverted regressed
search because it planned many forward chunks that Inverted never reads.
Lazy forward setup is essential; eager DIM/Z setup has different economics.

An aligned persisted bitmap can lend its words directly. Copying an 8 KiB
mask per visited forward chunk doubled the selective path in a separate
bulk-built no-STAT D=256 fixture. On five warm runs at 4,194,304 rows,
Hamming top-10 admitting every 1,024th ID changed 4.30-4.45 to 2.22-2.23
ms; at 16,777,216 it changed 24.86-25.02 to 12.90-13.03. Complete hits
matched an independent oracle and forced Inverted. This is the construction
in JOURNAL's "Borrow forward bitmaps" entry, not a retiming of the original
milestone corpus or a clean-pinned current-release number.

### Bounded planning for residual admission

The fixed-cohort residual experiment used clean haiiie `b29114d`, pinned
yesno `52ab729`, rows 0..1,023 admitted while 96,903 further D=512 residual
rows grew the same FWD key. An unbounded cursor planned hundreds of unrelated
chunks; replacing it with addressed loads was worse because each load
repeated setup. A range stream plans only the relevant prefix span.

Candidate spans derive conservatively from IdRange, explicit IDs, term maxima
and Boolean composition. AND intersects known bounds; OR needs every arm
bounded. Bounds clip to index geometry before FWD conversion. NOT and other
unbounded filters use geometric prefix windows only on a supporting store:
start at the first admitted chunk, then reopen at a later chunk with twice
the preceding window width. A retry resets the windows with its snapshot.
All keeps its full cursor and generic stores retain their old exact behavior.

The final-size experiment had 97,927 live rows, 300 serial searches per arm,
three quiet runs, the same query and exact top-10, and exactly 1,024 scored
rows. Before bounded planning, IDs/term/OR/NOT paid roughly 292-438 us p50
versus a range's 51 us. Final qualified p50/p99 were:

| Admission | Final p50 / p99, us |
|---|---:|
| Explicit IDs | 53 / 56 |
| Term | 52-53 / 55-56 |
| Bounded OR | 54-55 / 57-58 |
| NOT | 53 / 56 |

Construction, hashes, exclusions and loopback controls are in
`.agents-workspace/tmp/residual-p99-20261005/REPORT.md`. This closes that
fixed-cohort setup cost; it does not establish arbitrary-filter latency.

### Admission reuse includes helpers and retry state

Count and explain formerly reopened addressed LIVE/term streams once per
posting block. Count now retains the Admission cursor and explain a LIVE
lane, with one independent stream per repeated term occurrence. Cursor-
declining stores use the exact addressed fallback. A six-block persisted
watch regression requires one negotiation, no addressed reads when offered,
and actual fallback reads when declined; restoring the old helper loops
failed it. The no-STAT scale fixture gives helper timings, not search speed:

| Rows | Count before ms | Count after, two run ranges ms | Explain before ms | Explain after, two run ranges ms |
|---:|---:|---|---:|---|
| 4,194,304 | 0.584-0.591 | 0.068-0.070 / 0.066-0.068 | 0.326-0.329 | 0.063 / 0.063-0.069 |
| 8,388,608 | 1.758-1.771 | 0.132-0.135 / 0.130-0.141 | 0.918-0.921 | 0.128 / 0.128-0.131 |
| 16,777,216 | 5.837-5.853 | 0.262-0.273 / 0.257-0.262 | 2.144-3.072 | 0.252-0.255 / 0.252-0.256 |

The historical unmodified-upstream release experiment reopened namespace-1,
32-shard D=256 seed-5 fixtures, complete FWD/DIM/Z/LIVE, stride attributes,
no STAT, two warmups and five calls per batch. Count asserted N/1024 and
explain N/65536 live blocks inside timing; STAT loads were empty, so this
does not price statistics-rich explain. Construction is
`.agents-workspace/tmp/filtered-scaling.hNUcfX/`, `count-explain` binary.

Retry must discard a partially scored block even if the new snapshot's block
is empty or now filtered out. Successful ranges/hits cannot be mixed across
versions. The absence of a last block is Option::None, not block zero;
`empty_index.rs` pins zero visited/skipped work for both never-written and
fully deleted indexes. Differential answers alone cannot catch that statistic.
Arrow word borrowing stays quarantined in the embedded adapter through
`yesno_core::unstable_arrow`, with alignment/endian fallback; it is not a new
core Arrow dependency or a license to outlive the container/snapshot.

### Byte equivalence is not scorer equivalence

FWD is exactly `View::interleaved(row_bits)` on the bit-position packing.
The D=256 peer witness checked 200,000 document/bit pairs without a mismatch.
Summing constituents measures code weight, whereas query similarity requires
query-selected intersections; existing Any/All/Parity folding is not that sum.

One 32-byte D=256 row drawn from each 8 KiB chunk has a derived 256-fold
whole-chunk payload amplification. This is arithmetic, not measured physical
I/O; borrowing and cached pages change which costs actually materialize.

The later real-GloVe attribution used 1,048,576 D=256 rows, five queries,
haiiie `b29114d` plus core diff `0de7342a2d573f372fa38efeb8453e692c31fb68413edc34a0693ad18a346014`,
and clean yesno `52ab729`. Production DenseScan was 15.443 ms median;
a reconstructed loop was 18.269, including 1.236 ms row visits, 9.273 ms
masked Hamming scoring and 7.943 ms its own selection. The latter phases
explain the reconstructed loop, not an additive production equation or a
justification to remove DIM. See `.agents-workspace/tmp/fwd-real-20261005/REPORT.md`.

## Files

- `haiiie-core/src/search.rs`: admission spans, exact heaps and RowSearch.
- `haiiie-core/src/store.rs`: bounded-lane capability and exact defaults.
- `haiiie-core/src/yesno_store.rs`: prefix ranges, rewind and word borrowing.
- `haiiie-core/src/index.rs`: row geometry and addressing.

## Test Coverage

`row_boundary`, `blockmask`, `m5_resume` and the embedding tests cover word
seams, sparse/distant IDs, Boolean admission, cursor rewind and eviction.
Residual regressions compare range/IDs/term/OR/NOT, including distant chunks
that require expansion, after reopen. Allocation sabotages detect copying
that result equality alone cannot see.

## Pitfalls

The last live row must not be read from an earlier snapshot than the scan.
A sparse ID span can cost far more than its document count. A fast raw-byte
fold is not proof that row extraction, scoring or selection is equally fast.
Do not add forward setup to an inverted query that will never consume it.

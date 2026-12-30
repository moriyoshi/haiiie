# Binary Planner and Pruning

## Summary

The binary planner selects an exact executor per admitted document block.
Query width and in-block selectivity determine the measured crossover; the
choice changes work, never the result contract. Pruning bounds are safe only
when their document-weight assumptions are true for the same snapshot.

## Key Facts

- Auto is block-local. `explain()` describes the plan but cannot predict every
  executed block path from one global filter selectivity.
- The measured D=256 Hamming step table uses multipliers 11, 256, 512 and
  640 at query-width ratios >=0.40, >=0.20, >=0.10 and below 0.10.
- A missing STAT entry uses a looser bound. Writes invalidate statistics;
  they do not refresh them optimistically.
- Centroid/radius pruning on the original dense random-like codes was measured
  ineffective. Weight ordering and weight-range bounds are separate mechanisms.
- A timing crossover is corpus/kernel-specific; changing either executor can
  make an unchanged planner choose the slower path.

## Details

### The measured step table

The wide-band P1 construction was 1,048,576 GloVe-derived D=256 codes,
200 Hamming top-10 queries with 114-157 set bits, scattered attribute filters,
one worker, archived haiiie `ed930ae` and clean yesno `b712a03`. Each cited
cell passed start/end CPU idle >=85% and `vmstat` bi+bo <20,000 blocks/s.
The tiled Inverted scorer beat Gather at stride 8, but lost at stride 12:

| Filter stride | Gather ms/query | Inverted ms/query |
|---:|---:|---:|
| 8 | 2.627 | 2.384 |
| 12 | 2.068 | 2.197 |
| 24 | 1.643 | Auto with the former rule: 2.296 |

Eleven is the largest integer multiplier selecting Gather for 5,462 admitted
rows in a full block while retaining Inverted for 8,192. The ratio boundary
0.40 separates the measured 114-157-bit wide queries from the 60-79-bit group;
the earlier 0.30 boundary crossed into that latter group's opposite winner.

The subsequent fine-width experiment used the same persisted million-row
fixture and archived kernels, the first forty query codes thinned by factors
1/2/4/8, three alternating forced-path rounds and complete-hit comparisons.
All fourteen fine retake cells qualified; 39/40 broader cells qualified.

| Query bits | Filter stride | Gather / Inverted ms/query | Consequence |
|---|---:|---:|---|
| 60-79 | 128 | 1.201 / 1.220 | Retain middle multiplier 256 |
| 60-79 | 256 | 1.119 / 1.180 | Same middle band |
| 30-40 | 256 | 1.108 / 0.737 | Former 256 rule chose Gather too early |
| 30-40 | 384 | 0.813 / 0.735 | Retain Inverted here |
| 30-40 | 512 | 0.647 / 0.775 | New thin multiplier 512 |
| 15-20 | 512 | 0.644 / 0.536 | Retain Inverted here |
| 15-20 | 768 | 0.468 / 0.507 | Midpoint multiplier 640 |

The 0.20 and 0.10 ratio breaks lie between those measured groups. This is a
step table, not a universal cost law. Source and raw qualification are in
`.agents-workspace/tmp/planner-grid-20261003/`; the first fine run failed its
disk gate and is excluded from the constant derivation.

A separate wide-band A-B-B-A retake timed old and new Auto on identical
queries, kernels, persisted data and yesno revision. At stride 24, old Auto
took 2.212-2.487 ms versus new 1.647-1.671; forced Gather tracked the new
choice. All four cells qualified and every complete hit matched. This is a
planner effect in that frame, not a claim for all dimensions or metrics.

### Bounds and rejected shortcuts

Admission masks are evaluated a block at a time instead of materializing
whole-query BTreeSets. The historical MemStore snapshot also deep-copied
its map, so the allocation budget was measuring the test double rather
than the query. It now clones an Arc<Sets>; writes use Arc::make_mut so
held snapshots keep the old map. The implementation and method rationale,
not a legacy module-introduction sentence, establish that sharing boundary.

Dense half-set codes defeated several different pruning ideas through the
same occupancy property: every query dimension appears in nearly every
chunk, centroid/radius bounds are broad, and essential posting unions cover
most documents. A sparse caller-supplied code is a different regime; the
dense result does not license rejecting sparse IR-style methods without a
measurement. The initial staged-WAND proposal was declined after its
specific profile found accumulation only about 3% of total scan work.
That dated profile is not a permanent cost share after later kernel changes.

Within one block, the ratio refinement's second pass is a fixed point under
the same provisional intersection threshold. Carrying a better tau from
earlier blocks is a different optimization: it can tighten later blocks.
This is why the within-block proof did not retire cross-block threshold
reuse, and why thread-count work equality is not an invariant.

Jaccard/cosine refinement uses the minimum document weight, not just query
intersection. Weight-sorted ordinals allow useful block bounds; the original
centroid/radius bound could not separate dense random-like codes. Actual
offline compaction, rather than simulated caller ID assignment, demonstrated
the weight-order construction; see `storage-format-and-compaction.md`.

STAT is removed atomically with live code changes and live deletes. Attribute
changes and absent deletes leave it intact. `refresh_stats` is a separate
pass. Missing or malformed statistics degrade to no statistics, not a zero
minimum that might tighten a bound incorrectly.

The refinement loop propagates thresholds across blocks. Parallel workers
can use a weaker threshold and therefore score more candidates; equality of
scored-document counters with serial is not a correctness requirement.
Complete ordered results are the oracle.

## Files

- `haiiie-core/src/search.rs`: per-block path selection and bounds.
- `haiiie-core/src/score.rs`: exact metric comparisons and monotone bounds.
- `haiiie-core/src/index.rs`: STAT refresh and invalidation.
- `haiiie-testkit/tests/planner.rs`: persisted path-selection regression.

## Test Coverage

`cargo test -p haiiie-testkit --test planner` pins the measured transitions
without a stopwatch. `m5_stats`, `m2_inverted` and `m6_parallel` check filtered
oracle equivalence with forced paths, refreshed/missing statistics and worker
changes. Exactness checks compare full hits, not only admitted counts.

## Pitfalls

Global selectivity is not in-block selectivity. Historical 24/256/384/512
thresholds described older kernels and do not override the current source.
Inverted work is largely per visited block: a moderately dense filter may
reduce admissions without reducing its arithmetic. A lower scored-document
count is not automatically a query latency gain.

# Binary Ranking and Inverted Kernels

## Summary

The inverted executor adds document posting masks into bit-sliced integers,
then descends those planes to select exact top-k results. Its speed comes from
sharing arithmetic across a whole document block, while its correctness depends
on document weight, complete tie ordering and clearing all state on retries.

## Key Facts

- For query weight `m`, document weight `w` and intersection `a`, Hamming is
  `m + w - 2*a`. Maximizing intersection alone is wrong when weights vary.
- Complement-weight planes store `z = D - w`; maximizing `2*a + z` is
  equivalent to minimizing Hamming for a fixed query.
- `Kernel::Tiled` is the default. Carry-save and ripple remain independent
  forced oracles, and a store without borrowed lanes uses the plane fallback.
- A document block has 65,536 ordinals; each plane has 1,024 `u64` words.
  All planes and forward rows use word-packed, least-significant-bit-first bits.
- Allocations must be measured on the store that exercises the lane path.
  MemStore has no lane cursor and cannot detect a tiled expansion allocation.

## Details

### Metric and query boundaries

Dot ranks by `a`. Jaccard and cosine require the document's weight as well
as intersection. Their comparators use exact integer/rational ordering rather
than a rounded float proxy; the simple Hamming descent cannot replace them.
The query's weight counts only dimensions the index can match. Padding bits
outside `dims` must not change a distance or ratio denominator.

The original ripple accumulator establishes arithmetic before CSA optimization.
Plane-wide CSA combines addends without propagating every carry immediately.
The tiled executor instead borrows all requested posting lanes for one block,
compresses groups of sixteen lanes in sixteen-word Harley-Seal tiles, and
propagates the remaining carry into the same output-plane representation.
Non-bitmap containers expand into reused caller scratch; absent lanes are zero.
The visit begins only after every lane read succeeds. Eviction retries clear
both pending carries and finished planes before recomputing a block.

### Ratio refinement and comparison invariants

Intersection order is not ratio-score order. A provisional k-set gives a
valid lower score threshold tau; the monotone score upper bound can be
inverted to `min_intersection(tau)`. Scoring the superset of candidates above
that intersection threshold is exact. Iteration tightens tau and reduces
work but is not needed to repair correctness. With STAT, `bound_with` and
`min_intersection_with` use the minimum document weight from the same snapshot.
Properties verify reduction to the loose bound at minimum zero, a valid
upper bound, no larger than the loose bound, monotonicity and no exclusion
of a document that could reach tau.

The `ge` comparator's threshold may exceed the slice's representable values.
Before its edge fix, a threshold `2^L` looked like zero in L planes and
selected everything. That preserved result correctness while silently
disabling pruning. A property must run one value beyond the representable
range and a non-vacuity test must observe actual refinement, not only answer
equality. The historical 400-row witness scored 328/391 for Jaccard/cosine
versus thirteen for linear metrics; those counts establish that the branch
ran, not a permanent performance requirement.

Score equality follows exact ordering rather than fraction representation.
`RatioSq{4,80}` and `RatioSq{2,40}` are equal under cross-multiplication;
derived structural PartialEq once disagreed with Ord, violating Rust's
ordering contract. No per-document gcd is needed. Equality guards metric
kinds before comparison so scores of different variants remain unequal
without entering a same-metric debug assertion.

### Kernel-only and query timing are different frames

The copied-lane scratch probe in `.agents-workspace/tmp/invprofile/` used the
persisted 1,048,576-row D=256 binary fixture, twenty queries with a mean of
133.35 set bits, nine Z planes and serial Hamming top-10. On the same copied
buffers, tiled accumulation took 0.735 ms/query versus 1.694 for CSA plus
finish/Z arithmetic, with no mismatches over 20,971,520 offsets. Copying the
lanes itself cost 1.83 ms. The host was busy, so these stage timings do not
establish a quiet whole-query speedup.

The integrated `.agents-workspace/tmp/invprofile-current/` experiment used
haiiie `2bef837` plus the tiled working tree and yesno `5131814` plus dirty
source. Warm serial whole-query ranges were 2.961-3.002 ms tiled,
4.123-4.172 CSA and 4.893-4.937 ripple over twenty queries and five rounds.
These paired exploratory timings include lookup and admission. A separate
review on a snapshot and clean yesno `2db96ef` found a serial 1.31-1.41x
direction, but no eight-worker gain. Neither result is the current release's
benchmark; subsequent planner and extraction work changed the executor.

### Exact hit extraction

Hamming extraction reuses the nine Z masks already read for that block,
instead of nine persisted membership lookups per selected ordinal. Dot and
Hamming retain only the lowest-ID boundary ties needed to fill block-local
k slots. A later ID tied on score cannot displace an earlier one; higher
score classes still place first. This argument depends on the complete order,
not merely on distance-vector equality.

The extraction A/B in `.agents-workspace/tmp/extract-paired/` compared a
research pre-change copy with production against clean yesno `a710b28`, on
the same million-row D=256 fixture, twenty Hamming top-10 queries, six
alternating rounds and one/eight workers. All 240 complete hit comparisons
matched. Warm old/new medians were 3.244/2.545 and 2.396/1.991 ms/query;
the timings are exploratory and include both mask reuse and tie trimming.

### The real-store allocation witness

`yesno_tiled_width_does_not_allocate_a_mask_per_lane` uses a flushed
YesnoStore, 2,000 balanced D=512 rows, seed 9,001, Hamming Inverted top-10,
eight versus 256 query bits, one warm-up and one counted query. The healthy
width difference was 2,245 allocations. A private boxed-mask sabotage raised
it to 2,493 and failed the unchanged 2,300 bound. Most healthy width cost is
upstream per-key planning, so the failure message also names that cause.

## Files

- `haiiie-core/src/slice.rs`: ripple, CSA, tiled arithmetic and descent.
- `haiiie-core/src/search.rs`: score interpretation and exact tie extraction.
- `haiiie-core/src/yesno_store.rs`: simultaneous container borrows and scratch.
- `haiiie-testkit/tests/allocation.rs`: calibrated real-store width witness.

## Test Coverage

`cargo test -p haiiie-core --test csa` checks the arithmetic oracles.
`cargo test -p haiiie-testkit --test m2_inverted` forces the scoring paths.
The tiled properties cover lane counts around sixteen, zero/nine Z planes,
absent/sparse/run/dense masks, both score shifts and backward visits.
Persisted tie fixtures compare complete hits after reopen; allocation and
eviction suites cover the runtime paths rather than only the arithmetic.

## Pitfalls

Do not replace ratio comparators with the Hamming ordering. Do not score a
whole boundary tie class when only its earliest IDs can place. A copied-lane
kernel ratio omits the copy cost, and a MemStore budget does not exercise
YesnoStore borrowing. A retry with residual carries can silently corrupt
scores even if a larger fixture happens to trip an overflow assertion.

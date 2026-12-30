# Upstream Views and Expression Execution

## Summary

Packed views reorganize one stored set; haiiie's bit-sliced accumulator
combines many distinct posting keys. Their count axes are not interchangeable.
The historical view_count proposal was declined, while subsequent expression
fusion was useful only for the shapes it actually evaluates.

## Key Facts

- Any/All/Parity fold packed bits with associative OR/AND/XOR. Higher count
  planes need carry state and are not another pairwise monoid reducer.
- Per-ordinal counts and per-constituent cardinalities are opposite marginals.
- The shipped view_select plus Boolean operations can reconstruct count
  planes; view_count was a performance proposal, not a missing capability.
- JIT cardinality returns a global count, not per-document weighted scores.
- Selective expressions need candidate-prefix traversal; a fused loop that
  reads a dense union can discard all savings from intersection selectivity.

## Details

### The two-packings witness

| Packing | Constituent 0 | Constituent 1 | Per-ordinal sums | Per-constituent sums |
|---|---|---|---|---|
| A | `{0}` | `{1}` | `[1,1]` | `[1,1]` |
| B | `{0,1}` | `{}` | `[1,1]` | `[2,0]` |

The same column sums coexist with different row sums. Therefore neither
marginal determines the other. `vec_int_batch`'s worker counts one key under
N filters per view constituent; haiiie opens N different DIM keys and adds
indicators per document ordinal. A differing-key guard correctly falls back;
benchmarking that fallback cannot establish a weighted-accumulator primitive.

FWD is an interleaved packing of row bits and can fold to document code
weight. Query intersections select a subset that changes with the query,
not every constituent in the stored View. The count/codomain objection to
Reduce::Count was weaker than the real invariant: Plane(0) is Parity, but
Plane(j>0) cannot fold pairwise without carries even though it returns a set.

Upstream demonstrated count construction with ripple additions of
view_select indicators, eight constituents over 200,000 ordinals in both
layouts, matching a direct count oracle and reproducing Any/All/Parity.
The proposed view_count would save a walk for interleaved storage, not add
a capability; its blocked-layout path offered no such gain. All four
original bit-sliced proposal parts closed, three withdrawn after haiiie's
measurements and the remaining part declined. The source comment now
records that dated outcome rather than a live upstream waiting posture.

### Exact packed-view observations

Chunk-aligned blocked layouts can share payloads while relabeling prefixes;
interleaved FWD keeps contiguous row addressing. Trading those layouts
changes gather locality, not merely arithmetic. A parity fold of adjacent
bit pairs lower-bounds full Hamming distance; OR folding saturates for
dense half-set codes and loses pruning power. The historical GloVe study's
0.71% parity admissions versus 9.33% equal-width prefix admissions are
candidate fractions at its threshold, not timed Gather speedups. The
unmeasured wall-clock crossover stays research in TODO.

### Fused JIT review and verified repairs

The independent AArch64 resident-source probe on the `62c6e45` dirty-source
frame found three failures: terminal-prefix native count overflow, executable
mapping retention through cache destruction, and union-prefix traversal of
a selective AND. Reproducer hashes/logs remain in
`.agents-workspace/tmp/jit-review-20260922/`; no upstream gate was run here.

The boundary has logical ordinal `u64::MAX-1` in the final chunk. Before
repair FullScan counted one and Selective zero; afterward both counted one.
Twenty/forty compile/drop cycles previously added 81,920/163,840 executable
virtual bytes. Owned module cleanup made the mapping total flat; these are
executable virtual mappings, not heap/RSS samples.

For bitmap A at prefixes 0..255 and B at prefix 128, native intersection
returned two payload chunks while the original JIT returned 257. Conservative
automatic admission was restricted to known aligned bitmap spans and at
least four leaves, leaving simple binary kernels native. Explicit DagJit
then gained candidate-prefix seeks rather than draining the union. A truthful
bitmap metadata hint was required to test admission: an unknown hint merely
bypassed compilation and could falsely look like dense-path success.

The final selective probe, release/AArch64, five rotated batches of one
hundred complete calls, resident counted sources, warmed JIT and normal
planning inside timing, returned two chunks in all arms. Native/automatic/
explicit times were 1.035-1.076 / 1.044-1.101 / 1.625-1.644 us per call.
The 256-by-256 bitmap control returned 512 payload chunks and measured
87.479-89.025 / 87.061-88.103 / 107.274-109.382 us. Traversal work was
corrected; explicit overhead remained on those simple shapes. These are
microbenchmarks, not disk reads, a current JIT policy guarantee or a sparse
document-scorer latency.

The later bounded disjoint-union cursor review is another shape-specific
result: merging disjoint prefix streams can avoid a left-deep concat's
planning cost, but does not establish arbitrary overlapping Boolean or
candidate-score execution. New upstream interfaces still need an actual
consumer shape rather than a name resembling its desired arithmetic.

The `2dc4233c53bc8f6531a0cb2fb6d7214db5627698` review proves the exact
precondition for ConcatAll: sorted conservative inclusive prefix bounds must
be strictly disjoint. Bounds can be wider than the real streams, never
narrower. A seek skips exhausted parts by their upper bounds and seeks only
the current part. The old left-deep concat made 2,143 leaf seeks against
the calibrated limit 256. Chunk and cardinality walks both have conformance
coverage. On upstream's core-only Flight cache-page-filter fixture of 399
disjoint ranges, 511 selected bitmap chunks and 50% resident data, reported
count/seek times changed 1.862/0.922 to 0.198/0.023 ms. Those are upstream
fixture numbers, not haiiie timing. Haiiie's key lanes do not construct Expr
unions, so this is not a current top-k acceleration. Upstream reported its
Cargo/PG gates; the consumer review did not run them.

### Historical sparse-capability audit

At `85a41c2`, native Array/Bitmap/Run containers, snapshot-consistent keyed
reads, atomic multi-key batches, lazy payload streams and Boolean candidate
algebra already supported a functional sparse-score prototype. The proposed
weighted scorer and model fitting belonged to haiiie, not a missing backend
transaction or bitmap-to-array primitive. Contributor identity must survive
a union to count per-document feature matches; cardinality alone loses it.

The D4096/S24 illustrative shape has 384 entries per document chunk for a
uniform feature, 768 array payload bytes versus an 8,192-byte expanded mask.
Its forward geometry is a 512-byte logical row; compressed arrays storing
24 local ordinals are 48 payload bytes, plus about 48 posting payload bytes,
before index/header/live/model overhead. The often cited 36-byte figure was
24 tightly packed twelve-bit feature IDs, a distinct encoding that a generic
set does not promise. These are representation calculations, not measured
read/allocation ratios or uniformity claims for learned features.

Whole-key stream planning can remain eager even when payloads are lazy;
range cardinality is not a bounded payload cursor. Existing held streams
and the later prefix-range consumer solved different pieces of that boundary.
The same historical source audit found `let Ok((ck,cref)) = item else {
continue; }` discarding an index-plan read error. Correct payload error
propagation cannot establish the whole plan's failure contract: an incomplete
posting list must never become a successful empty/short result. This is a
source-bound historical finding, not a new claim against current yesno;
the measured fail-closed prescription remains in the retained journal entry.

## Files

- `haiiie-core/src/slice.rs`: local accumulator-plane implementation.
- `haiiie-core/src/yesno_store.rs`: requested DIM keys and forward containers.
- Scratch `.agents-workspace/tmp/jit-review-20260922/`: counted sources,
  truthful hints and assertions.
- `.agents/docs/JOURNAL.md`: retained prescriptions and their complete frames.

## Test Coverage

The two-packings witness and terminal-prefix executable assertions check
different axes and boundaries. JIT probes count payload-returning calls and
check results; their Cargo test target had zero tests, so executable checks
are the evidence. Upstream reported its own semantic/cleanup gates; haiiie
did not substitute these probes for those verdicts.

## Pitfalls

A global cardinality fusion does not supply integer scores or candidate
masks. A capability claim still has an API premise that must be checked.
Passing the sparse case by declining JIT does not validate dense admission.
Comments about a currently pending prescription rot even when its original
argument was sound; dated measurements and outcomes survive that decay.

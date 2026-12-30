# Scaled Batching and SIMD

## Summary

Fused sixteen-query tiles share forward reads and packed-row decoding while
preserving each query's exact integer top-k. AArch64 byte-dot and widening
multiply-accumulate kernels accelerate those tiles with checked preparation
and retained scalar oracles. Direct prepared-Rust throughput, public Python
calls and a future served terminal are distinct timing surfaces.

## Key Facts

- Every batch pins one snapshot; expiry returns an error rather than a matrix
  containing results from multiple versions.
- Tiles have sixteen query lanes; row workers remain capped at eight.
- Scaled8 uses runtime `dotprod`, three balanced signed base-256 weight limbs,
  i32 limb accumulators and exact i64 recombination.
- Scaled12 uses runtime NEON only when all prepared weights fit i32, with
  widening products accumulated in i64 vectors. Scalar remains the fallback.
- Kernel selection is once per FWD block, not once per row.
- One-worker Python full tiles now dispatch on the relevant CPU capability.
  Short one-worker batches and scalar-only CPUs retain the previous policy.

## Details

### Read/decode reuse precedes SIMD

The first same-snapshot batch still scanned each query separately. The fused
executor opens bounded FWD ranges once per worker, decodes each row once,
updates sixteen query scores and maintains independent exact heaps. LIVE
membership is shared, missing rows remain absent, and declined borrowed lanes
retain a correct fallback. Filters continue through the established row path.

The matched frame-3 scalar-tile remeasure used harness-owned MIRACL EN/JA x
e5/ruri corpora: pinned corpus `d921ec7`, qrels `5be20db`, e5-small `614241f`
and ruri-v3-70m `07a8b0a`, seeded million-row samples plus missed positives.
Non-finite fp16 ruri rows were re-encoded in fp32. It used clean yesno
`9ed609f`, Rust 1.98.1, the haiiie working snapshot with scaled source
`0111ee87...`, k=100, 400 queries, eight fast cores, opposite engine orders
and quiet host/disk/per-core edges. All 125 complete stored-code parity
checks matched; 279/301 cells qualified and every cell had a qualified run.

| Surface in frame 3 | Scaled8 | Scaled12 | Comparator |
|---|---:|---:|---|
| Eight workers, batch 16, ms/query | 7.33-7.90 | 7.87-8.51 | FAISS Flat 14.26-14.49 |
| Eight workers, single request, ms | 20.8-23.7 | 27.4-28.3 | FAISS Flat 23.7-24.4 |
| Float-neighbor recall@10 | 0.944-0.984 | 0.996-0.999 | Corpora-specific float truth |

The 1.68-1.95x batch advantage does not describe single-request latency.
One-worker haiiie was 2.71-3.78x slower than one-worker FAISS Flat and
4.49-5.70x slower than sqlite-vector quantize in that frame. The SQL
comparators had no batch path. Source and raw qualification are in
`.agents-workspace/tmp/batch-bench-641/frame3/REPORT.md`.

Scaled8 batch eight remained untiled. The apparent five/six-query crossover
was inferred from that old scalar tile, not measured via a tiled Python
batch-eight cell, and is not a valid current-SIMD dispatch constant.

### Exact SIMD representation and provenance

Scaled8 query weights have analytic magnitude at most 7,874,016 from
`QUERY_SCALE / 127`, inside the positive three-limb limit 8,355,711.
Balanced signed bytes represent `w = l0 + 256*l1 + 65536*l2` exactly.
Preparation checks representation rather than relying only on today's bound.
Four coordinates score together; a partial coordinate group uses scalar.
At maximum 8,192 dimensions, each i32 limb accumulator is bounded by
`8192*128*128 = 134,217,728`. Buffer lengths, CPU features and that bound
are the unsafe intrinsic invariants.

Scaled12 converts weights exactly to i32 or declines, uses `smlal/smlal2`
into eight i64x2 accumulators and retains scalar tail coordinates. Its
stored twelve-bit rows and i64 score contract are unchanged.

Both instruction strategies originated in yesno's scratch `topk` experiment,
then were ported into haiiie's runtime scorer. That is not a yesno production
API: the studied upstream revisions had no packed-integer-dot peer request.
The upstream 37-47% weight-stream decomposition was withdrawn; direct
ablation found 2.4-3.0%, and i32 weights alone were a null. The win comes
from instruction/accumulator organization, not simply narrower weights.

The scalar production Scaled12 loop's sixteen accumulators were already
register-resident. Earlier spill counts came from an overlong disassembly
window and a non-inlined scratch copy. Actual inlined code disproved that
explanation; bounded symbol inspection establishes code generation, not
an independently measured speed ratio.

### Qualified Scaled8 prepared-Rust comparison

The three-arm experiment preserves original source SHA
`0111ee87dadbeafa40ce3334cc8012f807a5bb95a3eae30216cc83f943272acf`,
forced current scalar and dotprod in one release binary, sharing core,
clean yesno `44d44ee751a2dc5e65b47b7a83fe992900f484a4`, one Db and snapshot.
Its binary SHA is
`48960413823369a3337749bcd529048354f15f195718171ca689eef686132268`.
The reopened 1,002,235-row harness MIRACL EN e5 D=384 fixture uses model SHA
`2a0f811ee8957c346be013914bdc0dc4133ee288f7b7bcaf16612fae72020b48`.
All 799 complete top-100 ID/i64-score arrays match on both full and 262,144-row
fixtures. The first sixteen prepared queries form each timed call, k=100,
warm-up plus median of three calls, reversed arm orders and equal budgets.

| Workers | Qualified groups | Original ms/query | Current scalar | Dotprod | Original / dotprod |
|---:|---:|---:|---:|---:|---:|
| 1 | 2 | 56.093-56.437 | 56.021-56.244 | 7.615-7.759 | 7.23-7.41x |
| 2 | 2 | 28.686-28.752 | 28.585-28.594 | 4.318-4.335 | 6.62-6.66x |
| 8 | 0 complete groups | No qualified paired verdict | No paired verdict | No paired verdict | None |

An initial subset comparison exposed a real 18.3% scalar-fallback regression.
Selecting/specializing once per block removed it; revised fallback stays
within 1% of original in the qualified full-corpus one/two-worker groups.
Later eight-worker partial successes do not establish a complete original
comparison. Artifacts are in `scaled8-qualified-20261013/v2/`.

### Qualified Scaled12 prepared-Rust comparison

This experiment also holds one snapshot and compiles original/current-scalar/
NEON into one binary against clean `44d44ee`, Rust 1.98.1. Original source SHA
is `a25d7be9414519d9b69d5e9ab57f288338cf912141b3522ce13bc81d22e8e8bc`,
production NEON source SHA
`a69a590841c375e273b1fe8b8d91462aca8406842336ce71ddc45d8828d75311`,
and binary SHA
`a24afd1f63b5c44251e3afe17fe2e3e21537adb93d8e9b19265f3dfbbdbf20bd`.
The freshly fit model SHA is
`e2f8aa3eeb48440bf9c11957ac2d8b6e7dbbf5c78ac6e4b1edd1a5fda2a0f5d0`.
All 799 full top-100 results match all three arms on rebuilt 262,144-row and
1,002,235-row D=384 harness MIRACL EN e5 fixtures after reopen.

| Qualified paired frame | Original ms/query | Current scalar | NEON | Original / NEON |
|---|---:|---:|---:|---:|
| One worker, CPU 16, opposite orders | 60.465-60.667 | 60.291-60.375 | 25.918-25.953 | 2.33-2.34x |
| Two workers, CPUs 15/16, opposite orders | 30.333-31.969 | 30.404-30.452 | 13.402-13.587 | 2.26-2.35x |
| Eight workers, CPUs 5-9/15-17, opposite orders | 7.744-7.834 | 7.755-7.800 | 3.330-3.393 | 2.28-2.35x |

Each cell is median of three warm sixteen-query k=100 calls. Original query
preparation, build and reopen are outside the timer; weight conversion,
lane opens, reads, scoring, heaps, thread spawn/join and merge are inside.
Every timed array is checked after timing. Every complete group's cells
pass host >=85% idle, each affinity core >=85% idle and vmstat traffic
<20,000 blocks/s at both edges, with workers joined during sampling and no
own-thread credit. All arm-pair orders reverse between repeats. Earlier
single or noisy cells are not pooled. Raw files are in
`scaled12-neon-20261013/`, including `full-w8-qualified-20261014-results.json`.

### Public Python caller: exact, timing still exploratory

Full unfiltered default-one-worker batches now reach SIMD on matching
AArch64 features. The caller A/B links the same scorer and clean `44d44ee`
into two native extensions, invoking public `.search` with threads omitted.
Production native SHA is
`c1f67f7a22306a36c4f87e19fab26d2457b9918523d06ed1387cd2e68fd6f2a1`;
`python-scaled-batch-20261014/SOURCE_STATE-simd-gated.json` records the graph.
It reopens the same million-row D=384 fixtures, k=100, CPU 16, three warm
calls per cell, opposite orders and complete before-array oracles.
Python validation/conversion, original query preparation and output conversion
are inside this timer, unlike prepared-Rust measurements above.

| Codec / batch size | Before ms/query | SIMD caller ms/query | Qualification |
|---|---:|---:|---|
| Scaled8 / 16 | 143.417-154.973 | 7.856-7.907 | All edges failed |
| Scaled8 / 17 | 142.582-194.343 | 15.267-17.275 | All edges failed |
| Scaled12 / 16 | 175.797-178.287 | 23.146-23.339 | All edges failed |
| Scaled12 / 17 | 183.218-212.241 | 44.863-50.460 | All edges failed |

These sixteen exploratory cells establish no qualified Python speedup.
The preceding strict run skipped all 64 cells before timing. Both codecs'
32-query prechecks and every timed full array match. Seventeen queries use
a second partial tile; no tail optimization or lower threshold was shipped.
Surviving benchmark/served tasks live in TODO's `scaled-neon-integer-dot`.

## Files

- `haiiie-embed/src/scaled.rs`: fused tiles, checked preparation and intrinsics.
- `python/src/lib.rs`: feature-aware public caller dispatch.
- `haiiie-embed/tests/scaled8.rs` and `scaled12.rs`: scalar and SIMD oracles.
- `python/tests/test_scaled8_local.py` and `test_scaled12_local.py`: independent
  NumPy ranking and reopened deletion cases around tile boundaries.

## Test Coverage

SIMD properties cover signed endpoints, weight-limb carries, i32 conversion
refusal, partial coordinates, word seams and maximum dimensions. Unsafe
blocks state the CPU/buffer/accumulator invariant. Python sweeps 1/15/16/17/32
queries, threads 1/8, filters, tied-code deletion and reopen. The exact final
implementation passed the eleven-step isolated `44d44ee` gate with 229 Rust
tests and a rebuilt extension with all 28 Python tests. These are recorded
source checks, not a fresh gate run during this documentation consolidation.

## Pitfalls

Do not promote a qualified scalar/SIMD pair into a missing original-baseline
verdict. Two different three-arm orders need not reverse every pair.
Disassembly and own-thread-adjusted quiet samples cannot substitute for
properly qualified timing. The prototype served terminal is not callable
production offload, and frame-3 scalar-tile FAISS ratios are not new SIMD ratios.

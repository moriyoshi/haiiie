# Scaled Coordinate Quantization

## Summary

Scaled8 and Scaled12 use one fit-derived coordinate-range model and uniform
packed signed row widths. Integer query weights preserve exact stored-code
dot ranking without per-document floats. Coordinate scales recover much of
the precision that a global normalized [-1,1] quantizer wastes.

## Key Facts

- Each coordinate's maximum absolute normalized fit value is rounded upward
  into the shared unsigned Q0.32 range model.
- Rows store signed 8- or 12-bit coordinates; the model's identity binds width
  and scales to the index. Wrong width/ranges refuse at reopen.
- `ScaledQuery::weights()` exposes prepared i64 weights. The score sums
  signed stored coordinates times those weights exactly.
- Fixed12 was removed. Its historical 0.993 recall is not a Scaled12 result.
- Fit-scale and width choices change quantization error; SIMD changes execution
  time without changing encoded rows, weights or ranking.

## Details

### Model and integer score

For fitted range `r_i` and `M = 2^(b-1)-1`, the conceptual encoding is
`d_i = round_ties_even(clip(x_i/r_i, -1, 1) * M)` after specified
normalization. Query preparation forms integer weights from
`q_i * r_i / M` at the common fixed-point scale. The runtime dot is
`sum_i d_i * weight_i`; equal scores break by ascending ID.
Production serializes integer Q0.32 ranges rather than a per-document float
side-store. The model magic/version and SHA distinguish both code widths.

For D=384, raw row bytes are 384 at eight bits and 576 at twelve.
Forward geometry rounds to u64 rows and fills only complete rows in each
65,536-bit chunk: Scaled12 has fourteen rows per chunk. Padding and file
allocation mean raw bytes are not persisted allocated bytes.

### The coordinate-scale ablation

The original codec simulation used the ragrug-frame 1,002,235 normalized
MIRACL EN e5 D=384 rows, first 400 queries and 50,000 fit vectors. FAISS
located candidate sets, then exact integer reranking ordered them; this was
not an exhaustive integer oracle or a persisted-index timing.

| Width and scale | Raw B/doc | Float recall@10 | Recall@100 |
|---|---:|---:|---:|
| Uniform 8, global +/-1 | 384 | 0.9010 | 0.8831 |
| Uniform 8, coordinate fit maximum | 384 | 0.9838 | 0.9813 |
| Mixed 7-10, mean 8, fit maximum | 384 | 0.9845 | 0.9827 |
| Uniform 9, fit maximum | 432 | 0.9925 | 0.9900 |
| Mixed 8-11, mean 9, fit maximum | 432 | 0.9943 | 0.9905 |
| Uniform 10, fit maximum | 480 | 0.9958 | 0.9944 |
| Prior uniform 12, global +/-1 | 576 | 0.9930 | 0.9910 |

Fit maxima had median magnitude 0.154, range 0.106-0.206. The global
quantizer wasted levels. A 99.9th-percentile range clipped more and gave
0.9780 at eight bits. Mixed widths added much less than coordinate scaling
at equal mean width. They were not selected as a production format; per-row
adaptive widths would additionally sacrifice direct row addressing.

The persisted scaled8 scratch control matched 400 top-10 ID/score lists
against its candidate-150 integer oracle and reached 0.98375 float recall.
That control used full-precision fitted ranges; production Q0.32 serialization
needed its own run, not inheritance of the number.

### Qualified serializer-era quality frame

The rebuilt native Python study used 1,002,235 MIRACL EN e5 fp16-source
documents, D=384, 400 angular queries, three rounds and CPU/disk gates at
both ends. Fit/build/reopen preceded timing. Source was haiiie `b29114d`
plus shared dirty changes; it was not a clean-release verdict.

| Code | Float recall@10 / @100 | Qrels@10 | p50 ms, 1 / 8 workers | Allocated B/doc | Build s |
|---|---:|---:|---:|---:|---:|
| Residual 64 B | 0.688 / 0.604 | 0.875 | 45.71 / 14.82 | 65 | 33.7 |
| Scaled8 | 0.984 / 0.981 | 0.910 | 301.30 / 72.08 | 662 | 9.1 |
| Scaled12 | 0.998 / 0.998 | 0.910 | 370.95 / 123.29 | 863 | 9.9 |

These are historical pre-decoder/published-read/tile/SIMD times, preserved
as a quality/space frame, not current latencies. Competitors used one query
worker; eight-worker haiiie cells were scaling evidence, not matched-budget
wins. The report is
`.agents-workspace/tmp/HANDOFF-606-miracl-haiiie-embedders-20261006.md`.
Current batching and SIMD timing frames are in `scaled-batching-and-simd.md`.

### Decoder optimization preserves the format

Scaled8 extracts eight signed bytes per row word. Scaled12 decodes sixteen
coordinates from three words with two explicit word seams; tails remain
scalar for arbitrary supported dimensions. This removed dynamic per-coordinate
bit-offset/sign work without changing the model or score. A synthetic
262,144-row D=384 kernel probe on the Cortex-X925 measured roughly
2.7x/3.0x scorer-only directions; exploratory persisted old/new calls were
about 2.2x. These were not the later qualified fused-batch measurements.

## Files

- `haiiie-embed/src/scaled.rs`: model, packing, query preparation and scorers.
- `python/src/lib.rs`: embedded model-bound native operations.
- `python/haiiie/_residual.py`: public fitted-code index lifecycle.
- `haiiie-core/src/index.rs`: model-row storage and packed-ingest fallback.

## Test Coverage

`cargo test -p haiiie-embed --test scaled8` and `--test scaled12` compare
independent integer dots, partial groups and twelve-bit seams. Both check
wrong/corrupt models, filters, checkpoint/reopen and mutation fallbacks.
Python tests independently reconstruct scores with NumPy rather than calling
the native scorer as its own oracle.

## Pitfalls

Source-vector recall, qrels relevance and exact stored-code equality answer
different questions. Float32 versus float64 normalization once caused an
oracle mismatch; the oracle must implement the specified encoder path.
Candidate-150/200 reranking cannot prove exhaustive integer ranking. Variable
coordinate-width research is not a shipped adaptive-row representation.

# Float-Free Decoder and Residual Model

## Summary

The selected residual codec spends a fixed 64-byte row on 500 signs and a
12-bit reciprocal-norm code, and ranks it by exact signed integer arithmetic.
Its exhaustive correctness is separate from its fidelity to source-vector
neighbors. Sparse-code and norm-free experiments establish bounded negative
results; the MIRACL diagnosis identifies reconstruction error near tiny
neighbor gaps rather than a broken exact executor.

## Key Facts

- Residual quantization is greedy sign selection plus a learned shared
  decoder, not per-coordinate scalar quantization.
- The stored score is `(sum_i weight_i * sign_i) * (offset + norm_code)`.
  Scores descend; equal scores break by ascending document ID.
- No per-document float or reconstructed vector is retained. Offline model
  fitting and transient ingest/query normalization can use floats.
- Raising norm precision did not recover the MIRACL neighbors in the sampled
  diagnostic. The sign representation with its decoder dominates that error.
- Exact stored-code ranking does not imply exact float-neighbor retrieval.

## Details

### Sparse and additive controls

Fixed-activity sparse binary documents with small integer query weights
performed poorly in the held-out COCO controls. Pairwise/listwise rank
training improved an in-index setting without transferring to a disjoint
document index. The oracle-guided 56.41% weight witness demonstrated
capacity on its own index, not a query encoder that generalizes. Grouped
categorical/PQ features stabilized semantic assignments, but packed integer
ADC beat exact bitmap scoring both unfiltered and in the tested filtering/
bit-slicing variants. These findings do not prove a limit on all sparse codes.

The structured-additive experiment used disjoint 16,384 fit, 44,355
validation and 44,356 test documents, separate 512-query sets, float64 cosine
truth and exhaustive ascending-ID-tied test ranking. Its 64-byte OPQ controls
were trained only on fit documents:

| OPQ shape | Float ADC test recall@10 | 8-bit integer test recall@10 |
|---|---:|---:|
| 64 groups x 256 categories | 71.04% | 70.80% |
| 128 x 16 | 72.58% | 72.54% |
| 256 x 4 | 70.18% | 69.96% |
| 512 x 2 | 61.84% | 61.74% |

Dropping normalization from the sign decoder reached 65.20%; a shared
reciprocal-norm predictor also lost rank-relevant precision. Rate-sharing
within 512 total bits was the useful compromise:

| Signs + norm bits | Validation recall@10 | Test recall@10 | Exact-norm diagnostic |
|---|---:|---:|---:|
| 510 + 2 | 67.03% | 65.29% | 76.52% |
| 508 + 4 | 70.06% | 69.55% | 76.58% |
| 506 + 6 | 77.09% | 76.02% | 76.45% |
| 504 + 8 | 77.44% | 76.27% | 76.15% |
| 502 + 10 | 77.42% | 76.33% | 76.33% |
| 500 + 12, validation-selected | 77.56% | 76.15% | 76.17% |
| 496 + 16 | 77.38% | 76.09% | 76.09% |

The exact-norm column is a diagnostic outside the payload budget. Seed-7/19/43
fixed 500+12 test recalls were 76.15/76.48/76.62% versus 76.66/76.78/76.86%
for 512 signs plus uint64 norm. Mean loss was 0.35 points; the conditional
query bootstrap interval was -0.58 to -0.10 points. It is a repeat-model
check on one split, not accuracy parity or a training-split confidence interval.
Full constructions/tables are in `structured-additive-20260923/summary.json`.

### Packed representation and exact bounds

Bytes 0..61 store signs 0..495, LSB-first. The final little-endian u16 holds
four remaining signs in bits 0..3 and the norm code in bits 4..15. Eight u64
words enter the existing 512-bit forward row without another representation.

The model owns the ingest encoder, signed-12-bit decoder, norm offset and
quantizer step. Its canonical serialization hashes geometry and coefficient
bytes; metadata binds that identity. Wrong width/model and corrupted identity
refuse before row interpretation. Query preparation produces exact weights
and byte lookup tables; the final norm multiply happens after the sign sum.

Model validation derives an all-normalized-query bound using
`32767 * sum(abs(decoder)) * (offset + 4095)` and separately bounds decoded
squared norm. Both must fit i64. The seed-7 model's bounds were
360,839,541,349,854 and 1,090,954,637 respectively: analytic model bounds,
not the much smaller products observed in a sampled evaluation.

The native `haiiie-fit` command constructs the supported fixed model. The
old retained-float rerank and second result meaning were removed; typed
protobuf variants distinguish binary codes and residual embeddings.

### Independent resplit confirmation

The frozen 500+12 codec was tested again on the same finite COCO-512 source
with new document roles and queries excluded from the original selection.
Source had 113,287 documents and 10,000 queries, SHA
`fcaf3573d0decd37fa241883843037b503736dde14e99e1f0d9472a765d94e19`.
Document permutation seed 2,026,092,302 made 16,384 fit, 44,355 validation,
44,356 test and 8,192 unused documents. New validation/test query sets had
512 each and excluded all 1,024 previous evaluation query IDs. Encoder
seeds 7/19/43 were retrained only on the new fit partition; no validation
selection changed the codec. Exhaustive float64 cosine was the recall oracle.

| Seed | Validation 64 B | Validation 72 B | Test 64 B | Test 72 B |
|---:|---:|---:|---:|---:|
| 7 | 0.767578 | 0.770898 | 0.763672 | 0.767773 |
| 19 | 0.769922 | 0.775781 | 0.762500 | 0.767773 |
| 43 | 0.766797 | 0.773047 | 0.763086 | 0.765820 |
| Mean | 0.768099 | 0.773242 | 0.763086 | 0.767122 |

The mean test loss is about 0.4 recall points. The prespecified 10,000-query-
resample bootstrap, seed 2,026,092,303, gave test difference interval
[-0.006445,-0.001497] and validation [-0.007552,-0.002799]. These describe
fixed-query variation after averaging three encoder seeds, not new-corpus
or training-sample uncertainty. Clipping of fit-derived norm ranges remains
part of the rule; no test labels expand it. Full protocol hash
`9ca655547f04a341c79312fc4448e51d958b6a23d3c7d00ff6065504e2acaf53`,
splits, exact field round trips and independent rankings are in
`.agents-workspace/tmp/structured-additive-20260923/new-split-confirmation/`.

### Count-vector execution versus packed rows

The selected seed-7 64-byte code has offset 10,505. Its exact query dot
needs 27 two's-complement count planes; the full norm-product path adds
twelve singleton norm-bit filters, producing 39 dense result vectors. Those
APIs preserve scores but do not preserve sparse output cost.

The retained benchmark used the disjoint COCO test split's 44,356 rows,
first eight prepared queries, exact top-10, five rotated repetition means,
release/AArch64 pinned CPU 2. Filter and query preparation were outside
timing; scans/top-k/output/checksum were inside. Resident rows and reopened
warm-page persisted views are separate surfaces. Upstream fingerprint was
`760f6e74dfa60a460b4c3d4d562abf92ab9b0330`, haiiie base
`7785302856ec484b9c834bde34d20416326ef033`; no quiet-host release verdict
was established. Ranges below are us/query:

| Candidates / shape | Resident packed64 | Reopened borrowed64 | Dot27 planes | Score39 planes | Resident packed72 |
|---|---:|---:|---:|---:|---:|
| 44,356 / All | 2,646.317-2,943.045 | 3,928.640-3,970.996 | 10,015.862-10,110.874 | 12,439.417-12,573.211 | 3,394.519-3,463.631 |
| 5,545 / scattered | 353.242-360.386 | 607.625-616.991 | 5,494.958-5,546.304 | 7,790.112-7,859.554 | 447.271-456.868 |
| 5,545 / clustered | 343.048-351.226 | 506.935-710.889 | 5,487.046-5,652.402 | 7,630.120-7,728.922 | 440.291-467.755 |
| 694 / scattered | 64.288-69.946 | 194.174-238.528 | 4,952.221-5,089.019 | 7,038.565-7,137.399 | 85.094-94.996 |
| 694 / clustered | 51.654-58.462 | 78.056-81.032 | 4,884.281-4,930.423 | 6,969.273-6,995.319 | 70.618-71.814 |
| 44 / scattered | 12.394-16.422 | 36.960-38.698 | 4,834.079-4,873.013 | 6,894.745-7,052.639 | 19.172-21.096 |
| 44 / clustered | 12.188-18.046 | 19.574-23.094 | 4,828.809-4,979.529 | 6,911.123-7,115.121 | 18.148-20.074 |

Twenty-seven/thirty-nine outputs allocate 9,580,896/13,839,072 bytes per
query and the paired counter kernel makes fourteen/twenty payload passes.
Borrowed rows make one owner-chunk pass and no dense count-vector output;
their scattered/clustered difference is locality, not a different score.
All 56 query/filter cases matched a slow full-score oracle. The old 72-byte
norm comparator needed 77-bit cross-products and used u128, unlike the
selected integer-product score. Source, work accounting and all repetitions
are in `.agents-workspace/tmp/structured-additive-20260923/codec-benchmark/`.
The count decomposition is a useful oracle, not a competitive embedded
executor. A served top-k seam has a different byte boundary and cannot be
retired from this in-process comparison alone.

### Parallel row threshold and strict batch versions

The 32,768-live-row parallel threshold came from seven reopened 32-shard
indexes of 1,024 through 44,356 residual rows, eight prepared top-10 queries,
five interleaved samples of 128 searches per arm. At 16,384, serial and
effective eight-worker ranges overlapped; at 32,768 they separated at
1.503-1.691 versus 0.879-1.282 ms, and at 44,356 at 2.036-2.240 versus
1.097-1.452. These historical complete embedded timings exclude query
preparation and gRPC and do not predict current SIMD batch throughput.
Construction is `.agents-workspace/tmp/residual-parallel-benchmark-20260923/`.
The threshold applies to unfiltered row searches; filtered work remains
serial and workers cap at eight.

An ordinary retryable RowSearch discards the entire attempt after expiry,
including successful worker ranges. `execute_on_snapshot` never acquires
a new version even under ResumeOnEviction; a pinned multi-query call fails
as a whole. Retaining partial success would combine states that never
existed as one index. The eviction test asserts that its injection fired.

### Why MIRACL residual quality lagged

The first 1,002,235-row D=384 EN e5 comparison used 400 queries, three
rounds, one-worker single-query calls, local haiiie `b29114d` plus dirty
source and floating/dirty yesno relative to its `52ab729` pin. Quiet cells
gave residual float-neighbor recall@10 0.688, recall@100 0.604, qrels@10
0.875 and p50 45.76 ms. Several HNSW/IVF/SQL approximate cells were both
faster and more accurate against float neighbors. This is a codec/latency
finding, not a clean-release or universal 64-byte ceiling.

The production-sign diagnostic sampled 4,096 documents without replacement
with seed 20261006 and the first hundred queries. Stored integer score,
exact decoded norm and float-decoded cosine all reached sample-local recall
0.609. Norm relative error was tiny; the median true rank-10/11 gap was
0.000669. The earlier 0.01450 absolute error / gap comparison of 22x was
mostly a common score shift: median signed error was +0.01445. Per-query
median-centered error was 0.00582, 8.7x the gap; pairwise top-10 versus
ranks-11..100 error difference was 0.00840, 12.5x. These are sample-local
rank-relevant figures, not full-million-row gaps.

Exact-norm and float-decoded scoring are essentially one algebraic ablation,
apart from query integerization. Their equal recall does not independently
separate signs from the ridge decoder. The supported diagnosis is the
representation with its decoder, optimized for average reconstruction rather
than the tiny ordering gaps. Reproduction and corrections are in
`residual-gap/` and `residual-gap-review/REVIEW.md`.

## Files
### Separate binary/FAISS matched frame

The final P2 timing uses clean yesno `b712a03`, archived haiiie `ed930ae`,
FAISS CPU 1.15.1, 1,048,576 GloVe-derived D=256 rows and the same first
hundred query projections. Both engines used warm-up and five one-thread
passes, median reported, CPU/disk edges qualified. Auto was 2.314 ms/query
versus BinaryFlat 0.921, a 2.51x ratio. At every-1,024th-ID filtering,
haiiie was 0.380 ms at float-cosine recall 0.604; HNSW32 ef256 was
0.323/0.342 and ef1024 1.557/0.698. The independent thousand-query
BinaryFlat distance-vector/ID-set exactness check matched completely.
These are separate accuracy and timing subsets. Earlier best-of-three
hundred-query versus median-of-five two-hundred-query ratios were replaced,
not made matched merely by repeating quiet cells. Full provenance is in
`.agents-workspace/tmp/remeasure-20261003/REPORT-p2.md`.

### Earlier txtai investigation is not the later benchmark frame

The ragrug-frame probe used sparse copies of four existing MIRACL indexes,
normalized query vectors, k=100 and all 799 EN/860 JA queries. Source was
haiiie `b29114d` plus its recorded dirty changes and dirty yesno `b5e7b507`;
host load and disk activity were unqualified. Reported recall used sampled
qrels, not the later float-neighbor metric. One native matrix call exposed
RowSearch.threads but still looped queries serially; batching that boundary
alone did not share reads or improve the scan.

| Corpus | Rows / queries | Haiiie seconds at 1 / 2 / 4 / 8 workers | Reported R@10 / R@100 |
|---|---:|---|---:|
| EN e5 | 1,002,235 / 799 | 40.33 / 46.13 / 41.59 / 44.58 | 0.85546 / 0.95869 |
| EN ruri | 1,002,235 / 799 | 40.83 / 47.42 / 41.47 / 44.70 | 0.71919 / 0.88801 |
| JA e5 | 1,001,508 / 860 | 43.95 / 50.97 / 44.67 / 48.21 | 0.89654 / 0.98208 |
| JA ruri | 1,001,508 / 860 | 43.65 / 50.58 / 47.67 / 48.57 | 0.93296 / 0.98783 |

Every thread-count score/ID array matched. Faiss's nprobe sweep used existing
4,003/4,004-list indexes and twenty OpenMP workers for batched queries:

| Corpus / matched target | nprobe | Faiss total seconds | Reported R@10 / R@100 |
|---|---:|---:|---:|
| EN e5 / R@10 | 250 | 0.829 | 0.85728 / 0.91725 |
| EN e5 / R@100 | 1,000 | 3.097 | 0.88525 / 0.96321 |
| EN ruri / R@10 | 400 | 1.263 | 0.72642 / 0.84981 |
| EN ruri / R@100 | 1,500 | 4.086 | 0.75146 / 0.89184 |
| JA e5 / R@10 | 400 | 1.247 | 0.90875 / 0.96878 |
| JA e5 / R@100 | 1,000 | 3.156 | 0.92411 / 0.98623 |
| JA ruri / R@10 | 400 | 1.226 | 0.93306 / 0.98180 |
| JA ruri / R@100 | 750 | 2.556 | 0.93758 / 0.98805 |

The ratios are neither quiet-qualified nor equal-worker comparisons. Full
probe nprobe=nlist changes Faiss to exhaustive float IP, which is still a
different stored-score meaning. No nlist rebuild/space curve was measured.
This investigation motivated the explicit ANN and fused-query studies;
it is not a latency baseline for the subsequent harness-prepared vectors.
Scripts and raw data are in `.agents-workspace/tmp/miracl-thread-bench/`.

- `haiiie-embed/src/residual.rs`: fitted model, canonical bytes and exact scorer.
- `haiiie-cli/src/bin/haiiie-fit.rs`: deterministic offline model fitting.
- `haiiie-core/src/meta.rs`: model binding.
- `haiiie-proto/proto/haiiie.v1.proto`: named binary/residual wire variants.

## Test Coverage

`cargo test -p haiiie-embed --test residual` checks bit packing, independent
scalar scores, bounds, identities and reopened filtered search. The original
cross-language subset matched 2,048 document bytes, 4,000 weights, 256 scores
and eight full top-10s; those counts describe codec compatibility, not recall.
Production full-scan results use scalar integer oracles; candidate rerank
simulations are labeled separately in the scaled-code memory.

## Pitfalls

Norm-free and float-free are different claims. A witness chosen using one
index's neighbors is not a transferable fit-only encoder. High reconstruction
cosine can still reorder nearly tied neighbors. Do not repeat the withdrawn
22x rank-error interpretation or treat the two norm ablations as independent.

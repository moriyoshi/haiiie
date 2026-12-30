# Forward-Key Placement Experiments

## Summary

Splitting FWD can balance bytes across yesno's key-only shards, but adds
streams and fan-out. The scratch studies found a selective benefit on a very
large synthetic fixture and no reliable query/ingest improvement on the
requested real corpora. The persisted single-key format remains selected.

## Key Facts

- yesno shards keys, not chunks. More keys do not imply equal byte placement.
- `chunk % k` plus hashed key routing can still leave uneven shard loads.
- The prototype used disjoint kind `0x50`; it did not change the production
  FWD kind or prove legacy-format migration.
- Stream traversal, exact search and point ingest are separate experiments.
- None of k=8/32/64/128 earned a production performance-driven format change.

## Details

### Placement and large synthetic controls

The manifest-routing probe assigned 4,096 simulated D=256 chunks to
consecutive split keys on a dirty yesno `b6973dc` 32-shard manifest. Counts
1/8/32/64/128 touched 1/8/20/27/32 shards. At k=128, chunks per shard still
ranged 32-320 around a mean of 128. These are exact counts for those keys
and that manifest, not a random occupancy prediction.

The retained 67,108,864-row binary fixture's 262,144 FWD containers were
copied into fresh one-key and split32 scratch databases, checkpointed,
reopened and compared container-for-container. Full serial raw traversal
medians were 271.5/102.4 ms; every-fourth-chunk reads were 90.9/22.6 ms,
including a prefix heap merge for the split arm. Quiet CPU/disk edges passed.
Copy/checkpoint cost was 14.204/94.093 s, and largest-shard allocation fell
99.99% to 9.37%, while total allocated bytes stayed about 2.164 GB.
This is the `fwd-copy-20261005/REPORT.md` control, not point ingest.

A static exact adapter kept ordinary keys in the original immutable database
and FWD in each copied database. Twenty regenerated seed-17 queries matched
scalar full hits. All Auto was a non-FWD control at 153.353/152.948 ms;
Term(2), admitting every 1,024th ID, was 97.663/39.363; forced DenseScan was
1,008.224/888.643. Both timing edges passed, but the two-database adapter
establishes neither mutable atomicity nor one-snapshot production ownership.
See `fwd-search-20261005/REPORT.md`.

### Requested real-corpus tradeoff

The real controls used haiiie `b29114d` plus core diff
`0de7342a2d573f372fa38efeb8453e692c31fb68413edc34a0693ad18a346014`,
clean yesno `52ab729`, fresh 32-shard databases and normal point puts.
Each arm checkpointed and reopened; binary complete Hamming hits matched
ten-query oracles and residual integer hits matched 32-query prepared oracles.

| Corpus / surface | Single FWD | Split32 |
|---|---:|---:|
| GloVe 1,048,576 D=256 rows: point ingest, s | 34.941 | 40.359 |
| GloVe: All search, ms/query | 2.947 | 2.951 |
| GloVe: Term(2), ms/query | 0.386 | 0.411 |
| GloVe: largest allocated shard | 49.63% | 6.31% |
| COCO 96,903 residual rows: point ingest, s | 2.561 | 3.250 |
| COCO: All search, ms/query | 4.368 | 4.393 |
| COCO: Term(2), ms/query | 0.118 | 0.133 |
| COCO: largest allocated shard | 95.05% | 8.85% |

The whole-run CPU/disk edges passed; write arms did not each get an
isolated gate and order was not counterbalanced. These numbers show the
tradeoff, not a precise causal slowdown. `fwd-real-20261005/REPORT.md` keeps
the full frame and tables.

The k=8/32/64/128 addendum retained complete reopened parity. GloVe largest
shares were 8.57/6.31/6.86/6.11%; COCO 12.20/8.85/8.54/7.16%.
GloVe stream-open medians rose from 103-106 us single to 109/128/160/201;
COCO from 20-27 to 22/33/48/66. Full scans did not reliably improve; term
queries and point writes generally worsened with fan-out. Fixed-first single
arm and write outliers prevent precise write-ratio conclusions.

## Files

- `haiiie-core/src/keyspace.rs`: persisted single-FWD kind and fixed META.
- `haiiie-core/src/yesno_store.rs`: key stream acquisition.
- Scratch `.agents-workspace/tmp/fwd-key-routing-20261005/`,
  `.agents-workspace/tmp/fwd-copy-20261005/`,
  `.agents-workspace/tmp/fwd-search-20261005/`,
  `.agents-workspace/tmp/fwd-point-20261005/` and
  `.agents-workspace/tmp/fwd-real-20261005/`:
  placement, read and write constructions.

## Test Coverage

The studies check every copied container, reopened complete scalar-oracle
hits and normal point-write semantics. They do not establish legacy-format
refusal or a production migration. Existing `key_layout` and `row_boundary`
tests describe the current single-key layout.

## Pitfalls

Shard balance is an operational property, not proof of a faster scorer.
Apparent file lengths are not allocated blocks. The 67M raw-read ratio cannot
be projected onto a 1M point-ingest path. Reusing FWD(0) for a split format
would silently misread old indexes unless the format rejects them.

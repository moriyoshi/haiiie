# Bitmap ANN Admission and ID Layouts

## Summary

The ANN study uses yesno membership sets to select candidates, then ranks
those candidates exactly under a chosen stored-code score. Overlap admission
and cluster-ordered rows have measured locality benefits, but durable identity,
cold behavior and transactional mutation constrain the format. The study is
scratch research; no production ResidualIVFIndex format is selected.

## Key Facts

- Ordinary IVF admits the union of probed lists; overlapping membership
  admits documents present in at least t of L probed sets.
- Duplicate probes/cells must be refused, or threshold counting changes
  the candidate definition.
- Product materialization and factorized intersections must produce identical
  candidates before their execution cost can be compared.
- Internal cluster order is not a free toggle: external IDs must participate
  in score-tie ordering and filters under the same snapshot.
- Warm sparse-read locality can reverse after a fresh cold open.
- A0's oracles are complete; A1 remains a study and A2-A5 are tracked in TODO.

## Details

### Independent candidate and score oracles

The A0 Rust crate defines candidates three ways: per-document membership
count, descending-degree Boolean threshold recurrence and product-cell
selection. It compares the Boolean recurrence with CSA/ripple counter planes
plus `ge`, then reconstructs every residual score sign by sign and fully
sorts score-descending/external-ID-ascending. All-list/all-cell admission
must equal exhaustive scoring. Fixtures cover missing postings, sparse IDs
including nine billion, block boundaries, empty/Boolean filters and ties.

The tiny EN/JA persisted pilots use P32/r3, 4,096 rows and sampled query
partitions, checkpoint/reopen and one snapshot. Separate code/membership
commits prove static execution, not atomic ANN mutation. Those constants
construct fixtures, not defaults. The later full A1 study compares overlap,
ordinary IVF and product controls using one canonical residual row.

The exploratory P4096 full-corpus EN/JA x e5/ruri study found overlap r8/t2
1.2-1.5x faster than IVF near matched residual-neighbor recall, but its
interim timing gates were incomplete. Product cells lost in the tested
settings. Residual-neighbor recall is not float recall. With shared FAISS
centroids, probed lists matched but near-tie document assignments differed
for ten/eleven of about a million rows; candidate sets were near-identical,
not identical, and IVFFlat ranked float IP while haiiie ranked residual scores.

At EN e5 P4096/r8, FWD plus postings alone were 64,143,360 + 13,933,168
payload bytes, 77.90 B/doc over 1,002,235 rows. The shared test database
also held other families. Neither that directory nor a 64-byte code-width
field is a fair whole-index size for comparison to FAISS.

### Stable identities and exact late translation

Primary-cluster physical IDs give posting/FWD locality. A physical-to-external
column has an eight-byte raw lower bound; reverse lookup adds its own keys.
The exact late-map optimization first retains all candidates at or above
the kth score, then translates every retained tie and sorts by external ID.
Truncating a tied class on physical ID before translation is wrong.

The qualified late-map/filter A/B used pin10: clean yesno `52ab729`, haiiie
`b29114d` plus diff `33b93d39...`, EN e5 1,002,235 rows, P4096,
one worker, CSA admission, hundred eval queries, five rotating-arm rounds.
Every cited cell passes CPU idle >=85% and disk <20,000 blocks/s at both
edges; 300 candidate and full top-100 verifications preceded timing.

| Filter | r/t/L | Random ms | Cluster-only ms | Mapped cluster ms | Paired random / mapped |
|---|---|---:|---:|---:|---:|
| None | 8/2/64 | 11.56 | 6.36 | 6.44 | 1.77x |
| None | 1/1/256 | 17.71 | 9.21 | 9.26 | 1.90x |
| Independent | 8/2/64 | 4.52 | 3.59 | 3.68 | 1.21x |
| Independent | 1/1/256 | 9.03 | 6.38 | 6.48 | 1.39x |
| Correlated | 8/2/64 | 4.51 | 3.35 | 3.42 | 1.29x |
| Correlated | 1/1/256 | 9.56 | 6.05 | 6.10 | 1.57x |

These are warm dense-ID layout results. A separate served warm 64-query,
three-round arena experiment had 192 full oracle checks and qualified
cells, but cluster gain largely disappeared: single-query/one-worker
random/mapped/full-FWD p50 was 26.73/25.41/28.38 ms. Its query subset is
different, so subtracting embedded timings is only indicative.

### Cold construction and reverse-map growth

The qualified fresh-open cold A/B confirmed zero resident pages with mincore
before reopen, timed sixteen P4096/r8/t2/L64 queries and kept reopen separate.
Random sparse FWD was 93.8 ms median; cluster sparse 132.5; mapped-cluster
sparse 155.8; mapped-cluster full sequential FWD 78.7. All external full
top-100s matched. Mapped sparse/full read about 3,147/7,830 chunks but had
335/31 query major faults. This is a fresh-open finding, not a long-lived
yesnod cold decision rule. Held-open DONTNEED left pages resident; cgroup
permissions prevented the served in-place reclaim construction.

The sparse map stores sorted full `(u64 external ID, u32 physical row)`
records in bounded bitmap-backed keys. Full-ID comparisons prevent hash
aliases. A fixed 2,048-bucket, 682-record capacity model over the deterministic
ID stream first overflowed at 1,171,412 rows; doubling fixed buckets only
postponed the problem. The tested snapshot-atomic split directory allows
growth while old snapshots retain the previous bucket. Exploratory random
lookup timings are not qualified map-latency claims.

### Full mutation witness

The hand-built atomic mutation probe carries FWD, LIVE, two filters,
overlap/product memberships, both identity maps and split markers together.
Haiiie's generic Writer has no foreign-key attachment surface, so this is
not a shipped ANN write path. The deterministic 705-op stream had 465
inserts, 116 updates, 78 deletes and 46 re-adds, and crossed two split levels.

| Surface | Group 1: 705 transactions | Group 64: 12 transactions |
|---|---:|---:|
| Total commit wall | 22,634 ms | 1,196 ms |
| Commit median / max | 31.6 / 52.7 ms | 101.8 / 137.6 ms |
| Batch operations total | 197,358 | 174,050 |
| WAL before checkpoint | 23,047,312 B | 3,134,512 B |
| Checkpoint / reopen | 626.8 / 154.0 ms | 577.3 / 194.7 ms |
| Allocated before / after checkpoint | 142.29 / 151.64 MB | 142.42 / 151.58 MB |

Both commit edge gates passed; grouping reduced total commit wall 18.9x
while increasing transaction latency. Split/periodic snapshots and reopened
candidate/full top-100/map oracles matched. Dropping new r8 memberships
failed the first new-snapshot candidate assertion. Sparse copies, fixed
stream and no compaction limit any whole-index space conclusion.
Full reports reside in `.agents-workspace/tmp/bitmap-ann-format-ab/`.

### Admission does not repair a weak score automatically

The read-only source-order scaled overlap study reached Scaled12 float recall
0.935 with about 93k candidates and 60 ms total, or 0.987 with about 338k
and 128 ms. It was exploratory under 54-59% host idle. Direct prefix-grouped
borrowed scoring matched filtered RowSearch and saved only about 1.2-1.3x.
The first mislabeled residual-ground-truth columns were discarded and replaced
with float-IP truth. This does not select a scalable high-quality format.

## Files

- Scratch `.agents-workspace/tmp/bitmap-ann/`: A0/A1 candidate and score oracles.
- Scratch `.agents-workspace/tmp/bitmap-ann-format-ab/`: maps, cold/layout
  controls, mutation and REPORT-641.
- `haiiie-core/src/search.rs`: exact candidate row scorer, not an ANN router.
- `haiiie-embed/src/residual.rs` and `scaled.rs`: separately named score families.

## Test Coverage

Scratch crates require their own test/Clippy runs because the workspace gate
does not include them. Candidate masks, complete IDs/scores, all-list endpoint,
old/new snapshots and reopen checks are separate obligations. The verified
study does not supply production crash recovery or generic Writer composition.

## Pitfalls

Retain all boundary ties until external-ID ordering. Static two-store equality
does not prove atomic updates. A cold fresh-open gain cannot describe warm
or held-open service behavior. Probing approximation is explicit candidate
omission; the existing exact APIs are not quietly retuned into ANN.

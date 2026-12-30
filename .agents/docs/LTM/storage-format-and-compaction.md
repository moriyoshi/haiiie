# Storage Format and Compaction

## Summary

The layout separates document ordinals, forward bit positions and packed
metadata records. Namespace and format checks prevent a valid-looking key
from naming somebody else's data. Offline compaction changes IDs through an
acknowledged durable mapping; filesystem reclamation has an additional
upstream process-lifetime condition.

## Key Facts

- Generic keys are `(namespace << 56) | (kind << 20) | index`; INDEX is
  bounded by 1,048,575. META is fixed at its historical address independently
  of future INDEX width.
- Namespace creation checks all defined kind ranges in one snapshot, not
  just META. Later foreign writes must still avoid the reserved ranges.
- Server namespace defaults to 1. An implicit open/create on namespace-0-only
  data refuses with an explicit `--namespace 0` hint.
- Compaction publishes new rows and `old_ids[new_id]` atomically and refuses
  ordinary opens until the caller durably migrates references and acknowledges.
- Reusable extents and returned filesystem bytes are different outcomes.

## Details

### Key and ordinal axes

| Kind | Variable key index | Ordinal meaning |
|---|---|---|
| META | fixed 0 | Bits of a framed metadata blob |
| LIVE | fixed 0 | Caller document ID |
| DIM | dimension | Caller document ID |
| ZPLANE | complement-weight plane | Caller document ID |
| FWD | fixed 0 | Global packed-row bit position |
| STAT | 65,536-document block | Bits of a weight-range record |
| ATTR | caller term | Caller document ID |
| COMPACTION / REMAP | fixed 0 | Handoff record / packed ID-map row |

META has a sentinel at `len*8` so trailing zero bytes survive decoding.
STAT has a separate presence bit; REMAP has a presence bit at bit 63 of each
64-bit row, making old ID zero distinguishable from absence. FWD chunks and
65,536-document STAT blocks are different geometries.

A release reproduction showed `Filter::Term(16,777,223)` aliasing term 7.
Writes already checked INDEX but queries did not. Query filters now recurse
through the same runtime term check before opening admission lanes, including
empty-index execute/count/row-search and explain. Debug assertions alone
would only make debug tests panic while release returned wrong documents.

Namespace-0 LIVE is integer key 2,097,152. Creation previously accepted an
application set there and treated its ordinals as documents. The all-kind
guard closes creation-time contamination. A brief intermediate server build
could create an empty namespace 1 beside real namespace 0; when both have
META, intent cannot be inferred, so explicit namespace selection is necessary.

Splitting FWD under its current kind would reuse FWD(0), silently reading only
part of old data. Such a change needs a disjoint kind or rejecting version.
Widening INDEX can move generic META before its version is read; pinning
META's address prevents that trap but does not make other kinds compatible.

There are three distinct ceilings: upstream ordinal space, forward row
geometry and the STAT block-number field. Core max_doc_id takes their
minimum; for the ordinary measured geometries STAT yields `2^36-1`.
The core binary row-width ceiling is 65,536 bits because a row must fit
one chunk, not the one-million INDEX field size. Creating the widest index
must still permit putting a row; a create-only accepted-neighbor test once
missed rows_per_block becoming zero. Caller tuple constructors do not replace
validation at the write boundary. Attribute terms remain bounded separately
by `2^20-1`; hashing arbitrary u32 values into ATTR is not a supported identity
scheme.

### Persisted leaf comparison

The persisted leaf regression is separate from application INDEX overflow.
Upstream chunk keys concatenate `(user_key << 48) | prefix`. Ten-byte suffixes
cannot be compared after narrowing to u64: that drops user-key bits 16..32.
LIVE and DIM(0) differ in kind bits inside that window, so narrowing can return
another key's ordinals, not merely fail to find a key. The fixed decoder and
comparison use u128. `key_layout.rs` pins both the persisted round-trip and
the fact that its key pair still differs inside the discarded window; moving
the schema to avoid the original crash would have removed the witness.

### Allocator integrity and calibrated churn

The allocator defect behind "extent reference points at another chunk" reused
a reclaimed slab under a different size class without retiring its previous
`active[class]` bump pointer. Two slot sizes then indexed one occupancy bitmap.
Retirement at both Free transitions fixed the class alias. Tag/checksum paths
could skip packed or unaligned cells, so a loud wide-index failure did not
prove smaller earlier indexes were intact; their recall was independently
remeasured after repair rather than trusted.

The first reduced churn test passed with that fix reverted in an isolated
vendored copy. The historical calibration matrix is the reason its volume
cannot be shrunk by an argument about equivalent density sweeps:

| Documents | Dims | Density rounds | Shards | With allocator fix reverted |
|---:|---:|---:|---:|---|
| 6,000 | 128 | 5 | 32 | Passes, blind |
| 15,000 | 256 | 4 | 32 | Passes, blind |
| 15,000 | 256 | 4 | 4 | Passes, blind |
| 25,000 | 256 | 4 | 32 | Passes, blind |
| 40,000 | 256 | 4 | 4 | Passes, blind |
| 40,000 | 256 | 4 | 32 | Fails at round 3, density 160 |

These are calibration outcomes, not present-day timing. The old 320-second
cost later remeasured at 32.8 seconds after writer/range improvements; that
does not change which construction detected the fault. Reopen remained
uncalibrated by this patch because it reverted runtime freeing but left
open-time retirement intact. Never claim the same sabotage covered both.

Churn gates upstream `FsckReport::is_clean()` rather than reimplementing it
field by field. The copied predicate once omitted `leaked`; `pending` is
retention and is not waste. The per-field diagnostic explains failures but
cannot overrule the canonical predicate. An unknown future field can produce
an unattributed failure instead of silently passing. Synthetic report tests
exercise that quiet attribution branch.

### Offline identity handoff

`compact(directory, namespace)` packs live documents by descending weight and
ascending old ID within weight ties. It clears/rebuilds all defined document
views in one batch, including attributes attached only to deleted IDs.
Model-bound indexes rebuild only their forward/live/filter views. Other
namespaces survive. The same batch stores the old-ID mapping and source
version marker. Repeating compact recovers that mapping; only a matching
`acknowledge_compaction` removes it and permits normal reopen.

The caller owns external object and saved-filter migration. Compaction changes
IDs and can change equal-score ordering. Ordinary store handles are excluded
by the directory lock; upstream `Db::open_reader` bypasses that lock and must
be stopped explicitly. The implementation is whole-namespace and holds rows
plus a rewrite batch in memory; there is no CLI/gRPC compaction entry point.

The actual-compaction control used three fresh 524,288-row balanced D=256
seed-7 databases, 32 shards, refreshed stats and release builds. The timed
surface was directory open through compact's final checkpoint; migration,
acknowledgement and search were outside. Compaction took 15.120-16.116 s.
For input-code-0 serial forced-Inverted top-10, all four metrics matched the
oracle and scored-document counts changed as follows:

| State | Dot | Hamming | Jaccard | Cosine |
|---|---:|---:|---:|---:|
| Original IDs, refreshed stats | 120 | 97 | 67,672 | 90,784 |
| Actual compacted IDs | 128 | 105 | 358 | 385 |

The 189x Jaccard and 236x cosine figures are scored-document ratios, not
latency speedups. Construction is `.agents-workspace/tmp/m5-compaction.I5VZwc`;
this early haiiie source used the pre-revision-check sibling dependency, so
the timing is historical and not clean-pin release evidence.

### Corrected disk-reclamation result

The initial delete/refill cycle grew allocated disk and prompted a local
fresh-directory rebuild proposal. That workaround was withdrawn after
yesno `03cd5a3` implemented fresh-process punching of slabs freed at open.

The clean-archive probe used 32 shards, 262,144 D=256 rows,
allocated bytes `st_blocks*512`, and each delete/refill/compact/ack/checkpoint
phase in its own process. From cycles 2-6, allocation settled at 26.82 MB
versus 18.24 MB fresh; the same-process cycle remained at 58.77 MB. Compact's
transient peak was 55.76-60.05 MB. See
`.agents-workspace/tmp/evacsweep/run_mp.sh` and `mp.log`.

For this behavior the upstream requirement is `03cd5a3` or a descendant.
An earlier open of the same directory in the process permits reuse but
prevents filesystem return. Idle checkpoints punch nothing; the next dirty
checkpoint does. Separate short-lived embedded maintenance programs can meet
the condition; no nonexistent compaction CLI should be described as tested.

## Files

- `haiiie-core/src/keyspace.rs` and `meta.rs`: keys and metadata framing.
- `haiiie-core/src/index.rs`: creation guards, liveness and STAT invalidation.
- `haiiie-core/src/compact.rs`: atomic rewrite and identity handoff.
- `haiiie-cli/src/bin/haiiied.rs`: default/legacy namespace startup rules.

## Test Coverage

Run `cargo test -p haiiie-testkit --test key_layout`, `--test attributes`,
`--test compaction` and `--test churn`. Release runs matter for term-overflow
aliasing. Compaction tests reopen, compare all metrics and attributes to an
independent remap/sort, reject malformed maps and stale acknowledgements,
and reuse IDs without old code or memberships. Private sabotages of ATTR
clearing and the pending marker failed their intended assertions.

## Pitfalls

An absent delete must not clear a real block's STAT. A metadata set is not a
byte string unless its framing preserves zero. Apparent sparse-file length,
allocated bytes and resident memory are separate measurements. ID reclamation
does not itself guarantee filesystem reclamation or stable tie order.

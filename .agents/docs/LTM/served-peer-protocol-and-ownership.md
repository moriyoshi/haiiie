# Served Peer Protocol and Ownership

## Summary

PeerStore adapts yesnod-owned snapshots and lanes to haiiie's exact store
interface. The channel avoids direct database-directory access but still
has version, ownership, framing and uncertain-write obligations. Shared
arenas reduce payload framing; they do not make remote queries equivalent
in cost to embedded reads.

## Key Facts

- yesnod alone opens the database directory. The peer can link yesno-core
  in its own process without duplicating yesnod's per-process open registry.
- The old dlopen/C-table design is retired. Its init/drain callbacks are not
  requirements of the out-of-process socket protocol.
- One snapshot version governs scalar reads, paged reads, admission and
  composite lane handles. A surviving lane keeps its parent snapshot alive.
- Greeting limits are negotiated policy: max lanes, handles, blocks and writes.
  Inline-specific limits are enforced upstream and not guessed by the adapter.
- A lost commit reply is indeterminate and is never automatically replayed.

## Details

### Snapshot and storage ownership

A bare Container is insufficient across database replacement. A Snapshot
holds the reader slot/reclamation floor and Arc<DbInner>, hence the directory
lock. Evicting the reader drops its reclamation floor but does not release
the lock; it exposes held containers to reuse without gaining liveness.
This was the flaw in the old proposed forcible-drain repair.

The served design replaces plugin lease trust with session ownership. A
connection close drops its session and snapshots. Follower cutover shuts
existing peer sockets and quiesces new snapshot admission until the database
slot is replaced; the listener stays up for reconnect/new-generation greetings.
An expiry yields no partial top-k. A caller may restart the entire request
on a new version, never resume old hits onto new data.

Parallel lane cursors clone one snapshot reader slot while maintaining
independent positions. Cursor ownership must keep that snapshot alive after
the outer adapter value is dropped. Partial acquisition uses raw handle IDs
until the connection lock is released; destroying a cursor under that lock
previously deadlocked when Drop tried to release its handle.

### Lane and paging contracts

The channel uses a twelve-byte `YSNL` header and direction-specific kinds.
Arena mode hands off a sealed memfd via SCM_RIGHTS. Each lane payload slot
is 8,192 bytes, the exact maximum encoded container; batched offsets add a
block stride. Inline advertises `arena_bytes = 0` and sends no descriptor;
yesnod actually selects it on configuration or arena-creation failure.
A protocol library fallback alone did not establish that server behavior.

Array, bitmap, Run and absent lanes retain their original indices. The peer
splits wide lane requests into handles on the same snapshot, honoring
advertised budgets; if handles are exhausted it takes an exact addressed
fallback. A short block batch proves end-of-scan and avoids the former extra
empty round trip.

Persisted native Run pairs are `(start, len_minus_1)`, whereas IPC emits
`[start, inclusive_end]`. yesno `29ec07e` converts in its encoder. The original
start-zero fixture hid the bug; nonzero-start short-looking and reversed
intervals witnessed both silent corruption and loud refusal. Arena and inline
regressions reopen persisted runs and compare complete contents. C-ABI scratch
retry behavior from that fix is historical, not the current peer contract.

SnapshotLoad resumes strictly above `(after, has_after)`. SnapshotKeyRange is
half-open `[lo, hi)` and raises lo past the last returned key. `more` is derived
by fetching one extra item, so a full final page can correctly have `more=0`.
Max returns a presence flag to distinguish ordinal zero from empty.
`MAX_PAGE` is 4,096. Early key paging materialized the whole remaining range;
the `5b3613b` tree's bounded enumeration closes that quadratic behavior.
Large pages now reduce transport trips, not that old engine amplification.

### Historical Flight transaction counterexamples

The loopback audit at yesno `74f4ba5242f19bec9ee2f9d76ce23287c50d80ba`
proved request-local ordered `apply()` sufficient for a SetStore batch: it
commits once or drops its unpublished request-local work. It separately
found defects in the then-existing multi-request transaction facility:
an invalid staged stream left its valid prefix committable; a restarted
service reused sequential WriteTxn(1) and let a stale handle commit another
transaction; and replay remembered only the last 1,024 outcomes in memory.
Those are distinct atomic-validation, handle-epoch and durable-idempotency
problems. They are historical source-bound findings, not assertions that
current yesno retains them. Haiiie did not need a resident transaction to
translate its already complete ordered batch. Probe construction is
`.agents-workspace/tmp/flight-setstore-probe/src/bin/write_contract.rs`, SHA
`7d37025defca8640fc8f4e84d8de25efbf8a1d6de248bf77313d04233e86b8cf`.

### Atomic writes and capabilities

Socket Apply commits an ordered operation list once and returns its version.
At `52ab729`, encoder/decoder share `APPLY_MAX_PAYLOAD = 4 + 25*16384 =
409604` and the greeting advertises configurable `max_writes`.
The former 64 KiB frame admitted only 2,621 widest operations despite a
larger advertised count. The adapter preflights the negotiated atomic bound
without splitting a document mutation across commits.

Flight remains an explicit alternate for larger transactions and negotiated
additive container batches; it is not a second snapshot authority for channel
queries. Control Checkpoint verifies an acknowledged watermark. Token files
are reread per operation. Lost/malformed write acknowledgement poisons the
writer's determinate state; concurrent possible writes make replay unsafe.

### Measured transport and shared-client findings

The qualified P4 `b712a03` / haiiie `ed930ae` frame used a separate yesnod,
262,144 rows, D=64/256, arena/inline, natural/wide queries, one/eight workers
and complete embedded/peer hit checks. D=256 natural one-worker Run-shaped
queries took embedded 0.38-0.40 ms, arena 2.39-2.64, inline 1.72-1.89;
the separately rerun bitmap-heavy arm took 0.40-0.48, 2.95-3.25 and
3.79-4.90. Wide bitmap ranges overlapped. Lane shape matters; neither
transport wins universally. Unqualified earlier bitmap-inline cells were
withdrawn and replaced, not pooled. See `remeasure-20261003/REPORT-p4.md`.

The low-level client was later replaced by `yesno_plugin::client`; PeerStore,
CompositeLanes, retry, Flight/control and exact expansion remain adapter
responsibilities. A clean `44d44ee` old/new A/B used one separate yesnod,
32 shards, 262,144 mixed-format D=256 rows, 100 deterministic queries,
one worker and alternating client processes. All 7,600 complete ordered
top-10 comparisons matched. Qualified medians were:

| Transport / width | Pairs | Auto old / new, ms | Inverted old / new, ms | Client allocations old / new |
|---|---:|---:|---:|---:|
| Arena natural | 3 | 2.04 / 2.27 | 2.00 / 2.06 | 132 / 125 |
| Arena wide | 1 | 5.45 / 5.51 | 5.34 / 5.79 | 135 / 129 |
| Inline natural | 3 | 2.11 / 1.77 | 1.88 / 1.83 | 180 / 183 |
| Inline wide | 2 | 4.90-4.92 / 5.02-5.65 | 4.78-5.27 / 4.98-5.26 | 288 / 291 |

Natural rows summarize medians of per-cell medians; wide rows retain single
values/ranges. Both-edge host/affinity CPU >=85% and disk <20,000 KiB/s
qualified only complete pairs. No consistent latency direction supports
a precise swap-speed claim; allocation changes are fixed by query shape.
See `.agents-workspace/tmp/client-ab-20261012/`. Integration passes do not
move the published pin; its external-gate prerequisite is separate.

### Reply pairing and channel hardening

The old private client briefly returned on an out-of-band Unavailable notice
before consuming the outstanding reply. Frames have no request IDs, so a
reused connection could pair that leftover response with its next request.
The repaired private-client path consumes/classifies the actual reply;
different-key cardinality replies and a second write acknowledgement witness
the pairing. Generation changes and actual socket closes expire the snapshot.
yesnod follower cutover sends Unavailable and disconnects peers, so this
repair does not imply fewer retries on that path. The later upstream-client
swap owns its own framing behavior; inspect that revision rather than
projecting the historical implementation onto it.

The clean `5b3613b` channel-hardening tree bounds socket writes, snapshots
and peer admission; releases the global peer-list mutex before writing
notifications; and disconnects after a partial-frame timeout because there
is no resynchronization. Configured peer/snapshot caps refuse, not evict
readers with handles. Socket bind refuses regular files and live listeners,
and only removes a refused stale socket; mode parsing and Unix credentials
enforce the local authorization policy. Cutover quiesces new snapshot
acquisition before database replacement and closes old sessions.
The reported green upstream Cargo/PG gates include real-socket cutover,
stalled notification writer, simultaneous admission and invalid-mode tests.
At that verdict no deterministic full-receive-buffer response-stall test
existed; setting one write timeout does not manufacture such coverage.

### Direct arena encoder measurement

The scratch direct encoder on clean `5b3613b` writes arrays, converted
inclusive Run endpoints and bitmaps directly to fixed arena slots, avoiding
temporary lane/word Vecs and the final copy. Aligned little-endian words use
bytemuck; other targets use byte writes. Inline remains the unchanged control.
The clean production candidate later shares an `encode_into` conversion;
the initial scratch patch is not a downstream source fork.

The separate-process A-B-B-A control had 262,144 D=256 rows, 32 shards,
namespace 3, mixed Array/Bitmap/Run lanes and 265-lane Hamming top-10,
one 600-query batch per server. Server CPU ticks exclude startup/shutdown:
arena baseline 4.12/4.04 s versus direct 3.27/3.23; inline baseline
3.52/3.52 versus 3.55/3.56. All 3,200 complete hit comparisons matched.
Every wall-time cell failed quiet gates, so the approximately 20% CPU
reduction is not a qualified wall-latency gain. Construction and source
fingerprints are in `.agents-workspace/tmp/peerprofile5b/run-ab-direct.sh`
and `direct-arena.patch`.

The follow-up whole-process VmHWM was arena baseline 41,248/40,492 KiB
versus direct 31,460/32,076; inline controls were about 30-31 MiB in both
arms. These include all database mappings/heap, not just arena residency.
A zero arena-smaps sample after peer close was invalid because the mapping
was already gone. Preserve that measurement trap, not the zero as evidence.

### Cold warming is an independent boundary

Upstream's Qwen3-0.6B generation-2 restore control carried 230,866,944 exact
BF16 attention bytes, separate yesnod, sixteen lanes, an 8 MiB arena and
sixteen Rayon workers with pipelined SHA-256 verification; no Flight, GPU
or model execution. Three independent non-reflink checkpoint copies were
DONTNEED-reset and mincore showed zero resident file pages before each
fresh server. It was a busy-host experiment without quiet qualification.

| Arm | Prewarm median ms | Verified foreground median ms | Server major faults |
|---|---:|---:|---:|
| No prewarm | 0 | 535 | 953 |
| pread largest observed payload span | 255 | 179 | 6 |
| pread other observed ranges | 66 | 514 | 946 |

The prior-read oracle touched 238.2 MiB in 118 runs, including one contiguous
220.5 MiB payload run. WILLNEED/readahead populated only 16-32 MiB and did
not improve this foreground read. The 179 ms excludes warming; the paired
phase sum median is about 433 ms and still excludes startup/connection/range
discovery, so it is not measured end-to-end restore latency. Earlier
771/836/781 ms cold results remain another frame. Raw construction is
`../yesnodb/.agents/docs/LTM/cold-peer-page-warming-20261006.md` and
`../yesnodb/.agents-workspace/tmp/cold-prewarm-20261006/`.
Physical offsets are checkpoint-specific oracle information, not a haiiie
prefetch plan. Any real facility must let yesno resolve logical reads to
bounded version-valid spans; RPC batching alone does not imply read-ahead.
Contiguous KV evidence also does not predict scattered ANN row reads.

### The measured terminal seam is traffic, not a faster scan

The Scaled12 prototype in yesno's scratch `topk/REPORT-664-topk-offload.md`
ran both arms in one process, against the same snapshot of 1,002,235
MIRACL EN e5 D=384 rows, eight workers and 799 queries. All complete ordered
top-100 IDs/signed scores matched. Control/terminal scan ratios across its
batch/k cells were 0.95-1.08, establishing parity rather than a new scorer
gain. Source was `009f961a` plus five dirty files, later identified as changes
outside this scan path. Its host-wide quiet gate did not check individual
worker cores; it is not a qualified separate-process latency result.

Useful code payload is `1002235 * 576 = 577287360` B. The census of 71,589
bitmap FWD containers instead totals `71589 * 8192 = 586457088` B with padding.
The estimated top-k response is 74,752 B: about 7,723x less useful payload
or 7,845x less full-container payload. These are format/census estimates,
not observed served socket bytes or end-to-end speedups. The report initially
confused the two row-byte calculations and was corrected.

Its gather control paid 1.97 ms per prefix through fresh `load_block` opens
versus 0.0027 ms through a held lane. Grouping ascending candidates by prefix
also removed fourteen repeated row-block visits in its clustered construction.
Those prototype timings explain why a candidate-aware terminal needs cursor
reuse; they do not price production peer Gather.

Prepared i64 weights are available through `ScaledQuery::weights()` and row
geometry through metadata. The chosen semantics require strictly ascending
candidate IDs, reject duplicates, and return a typed expiry/generation fault
with no partial result. A caller may restart the whole batch; the terminal
cannot continue across versions. Neither this contract decision nor the
later Scaled8 cross-process scratch arm supplies a shipped declarative peer
request. The remaining production seam is tracked in TODO's
`served-scaled-topk-offload`.

## Files

- `haiiie-peer/src/lib.rs`: PeerStore, snapshots and CompositeLanes.
- `haiiie-peer/src/write.rs` and `control.rs`: optional Flight/control workers.
- `haiiie-peer/tests/channel.rs`: scripted real-socket contract boundaries.
- `haiiie-core/src/store.rs`: exact adapter defaults and capabilities.

## Test Coverage

Real-socket tests cover both transports, all container kinds, paging endpoints,
width/handle/write limits, notifications, reconnect, Run conversion and
partial acquisition failure. The clean-client integration also passed the
real-process embedded/leader/follower/restart scenarios. Upstream itself has
real UnixStream/SCM_RIGHTS tests; the old claim that all its coverage was
Session-only was false.

## Pitfalls

A socket exists before the database slot is ready. A memfd capacity such as
536,870,912 bytes is virtual mapping size, not measured residency. Client
allocation counts omit server allocation. `Unavailable` framing and retry
behavior must be read in the tested client revision; stale implementations
cannot be described from a later client's semantics.

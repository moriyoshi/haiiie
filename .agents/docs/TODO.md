# Project To-Dos

Active backlog only. Once an item is addressed, move its work summary into
`JOURNAL.md` and remove it from here.

## Open Items

- [ ] **progressive-scaled12-qualification** ( 2026-10-19, runtime integrated;
  HIGH8 active SIMD groups integrated and gated2026-10-20;
  dedicated single-query SDOT integrated and gated2026-10-22 ):
  Opt-in `ProgressiveScaled12` / Python `progressive=True` keeps exact D384
  HIGH8/LOW4 codes, atomic mutations, arbitrary filters, bounded peer cursors,
  strict discarded-witness certification and full-scan fallback. Packed remains
  the default/oracle; other dimensions, migration and compaction are unsupported.
  Pin/CI are c5b3696, protocol4 ( upgrade both sides together ).
  Nov5 combined checked-trailer + global owner-cache V5 native A/B qualifies:
  warm EN e5-small1,002,235 rows,D384,k100/M800,one worker,batch1,CPU19,
  6 samples/arm ( first8 queries ), both launch/fixture orders: C5 ->V5
  29.730 ->25.209ms/q ( -15.21% ), reversed28.366 ->25.118 ( -11.45% ).
  Same-code shifts -1.30%/+2.73%; all4 groups qualify first attempt, no retries.
  All52 boundary checks pass host/disk/EVERY selected core limits unchanged.
  2,624 full ordered top100 checks match across32 reference queries,8 timed.
  Cap131072 cached entries per candidate linked-core instance; not cache bytes
  or a proof of whole-working-set fit. Combined prototype, not owner-only ablation.
  Source `progressive-singlelock-native-paired-20261105/`;27 harness tests pass.
  Max sampled combined RSS2,467,799,040bytes under4GiB; all8 processes exit0.
  Separate eight-worker frames now pass all quiet/exactness checks but do
  NOT establish a stable source-speed ratio. Single-query: A/B -19.93%/-22.51%,
  same-code+12.66%/+2.02%; batch8: A/B+1.02%/-17.93%, same-code-2.33%/+9.43%.
  No parallel gain promoted. Both add2,624 exact checks each over the same32
  queries. Scratch `progressive-singlelock-native-parallel-20261105/` and
  `progressive-singlelock-native-batch8-20261105/`;32/33 harness tests pass,
  real request/affinity faults caught. All16 native processes exit0.
  Latest400-file/192-WAL audit: left/packed+progressive56 opens each since
  original FIXTURE_STATE,right20 each,unused split0; exact4864 fence additions.
  Both new frames'1,033 frozen inputs and92 root gate hashes still match. Earlier held frames
  and user's attribution of the Oct25 OOM to another session stay in JOURNAL.
  No older/partial clocks or same-code floors pooled into this new result.
  NEXT: upstream ownership/capacity/API review plus its own gates and
  representative writer/metrics costs; parallel/cold gains remain unqualified.
  CURRENT_REVIEW_INPUTS.json alongside staged patches indexes all3 Nov5 native
  frames and limits; prepared only, no message or actual-upstream write.
  Staged trailer/cache patches stay ready,unsent/unintegrated in
  `progressive-singlelock-native-evening-20261026/`; prior text replay only on
  upstream65995de. Current upstream HEAD83304df is not replayed/built/gated
  by us; no actual-upstream change or pin move. Native timing evidence is now
  available for a prescription; production remains on pinned C5.
  Latest native A/B: JA ~1M rows, k100/M800, first8 queries for single/batch8
  calls, six samples per arm in both orders, CPU+disk+all8 selected cores quiet
  at both edges. At8 workers the integrated variant improves single calls
  41.31 ->22.43 ms/q ( matched packed36.78 ), batch8 5.61 ->3.73 ms/q.
  The one-worker JA cells and full16 controls on JA1/8 and EN8 also qualify.
  All3536 study/control top-100 checks match across64 distinct queries,32 timed.
  The earlier full16-HIGH short-call regression and batch32 results remain
  historical frames in JOURNAL, not current-source numbers to reuse.
  Reopened tests cover0..33 queries; certified/full allocation guards cover
  1/8/16 queries at1/8 workers with zero caller-allocation growth. The current
  source passes the pinned-source241-test gate; scalar fallback and ordinary
  Scaled8 batch dispatch are unchanged. Native provider ownership costs are
  outside the constant caller-allocation claim.
  EN follow-up2026-10-21 qualifies single/one-worker119.29 ->84.29 ms/q
  ( matched packed133.78 ) and batch8/eight-worker5.58 ->3.76 ms/q, six
  samples per arm in both orders in separate fixed-core windows. Another1720
  complete ordered top-100 checks match across32 reference queries. At that stage
  other EN groups were held; the final focused single/eight-worker frame launches
  zero cells after its failed initial quiet wait. No thresholds were raised.
  Dedicated single-query SDOT2026-10-22 packs16 consecutive coordinates per
  operand, preserves exact signed limbs/tails and changes no stored bytes.
  Warm native D384 ~1M rows, k100/M800, six runs/arm with both orders and
  all8 selected cores+host+disk quiet: EN1-worker78.12 ->42.07 ms/q,
  EN8-worker23.06 ->11.67; JA1-worker87.34 ->42.08, JA8-worker22.99 ->14.32.
  Ranges and construction are in JOURNAL2026-10-22. The full16/eight-worker
  controls were repeated in a separate frame after an ambiguous JA cell:
  final medians differ by <1%, with overlapping ranges. No samples pooled.
  All3200 complete ordered top-100 comparisons across both frames match;
  signed-coordinate oracle, deliberate horizontal-sum fault and unchanged
  zero-growth allocation budgets checked before integration. The matching
  clean-pin workspace gate passes all11 steps and241 executed tests.
  Remaining: batch8/one-worker and full16/one-worker requalification;
  Served latency ( arena/inline already have584 exact native comparisons );
  batch32 JA1-worker completion in a quiet window; build/ingest/checkpoint/
  cold/peak-memory frames; peer provider allocation attribution; mid-query
  follower rebootstrap. Native attribution2026-10-22 now measures3 allocation
  calls per visited warm HIGH bitmap chunk (192/1536 prefixes, six repeats on
  both corpora), about146k coarse calls/single query over~1M rows. One qualified
  EN/eight-worker broad profile places89.66-92.32% of wall time in coarse work.
  Finer per-prefix clocks change execution by~9.5% and are NOT accepted as a
  production cost breakdown. Next: faithful storage-versus-scoring attribution
  with an ownership-cache A/B preserving extent pins/eviction safety;
  storage mechanism belongs upstream, with no speedup inferred from allocation
  counts. A safe private stack-trailer experiment now reduces native walking
  from3 to2 calls/chunk (both corpora, six repeats at192/1536 prefixes), but does
  NOT establish a repeatable parallel latency gain. Homogeneous-X925 retake
  passes8 groups/3008 full-hit checks: normal8-worker medians differ by<0.6%,
  swapped EN regresses22.5%; no promotion or pin change. Mixed-model affinity
  confounded earlier cross-process controls; record topology, use homogeneous
  comparative sets and retain launch/fixture controls. Benchmark provenance now
  records optional topology and safely hashes untracked directory symlinks.
  Oct23 private owner reuse now reaches0 warm walking calls/chunk with a
  Buffer owner cache plus checked stack trailer (192/1536 native Bitmap prefixes,
  six repetitions per width per launch, two launches/arm/corpus). All masks and2048
  full-hit comparisons match; a per-prefix allocation fault fails192 vs0 AFTER
  exact hits.20 segment tests (including7986 length/drop-order cases),19
  consumer-lock MVCC cases, standalone fmt/Clippy/workspace tests pass. Existing
  custom-allocation unsafe site has a new mapping-owner argument; pins include
  ALL live retired owners after longer reads. Whole-process post-warmup anonymous
  RSS rises~10.4-10.9 MiB while holding BOTH packed/progressive DBs; not bytes/doc
  or isolated cache live memory. No idle-cache capacity policy yet. Two AB/AA
  latency frames qualify (six groups, then four), candidate ABs
  faster, but identical-code AA differs~13-19% (one nearly tied): no calibrated
  source speed ratio for that parallel frame. Exact-CPU19 one-worker follow-up
  (taskset BEFORE startup/warmup) qualifies all four A/B launch/fixture directions:
  healthy28.24-28.94 -> candidate24.86-25.38 ms/q,10.44-14.03% lower. Six samples
  per arm, both timed orders, all8 selected X925 cores+host+disk quiet at both
  edges. Healthy-first same-binary AA differs0.33/1.82%; both cache-first AA
  groups fail both whole attempts, as does a separate focused retake. No pooling
  of rejected fragments, so the full attribution remains incomplete. All5952
  complete top-100 comparisons match across32 distinct queries; qualified cells
  have identical coarse/fine/prefix/fallback counters. Both frozen frames verify
  all source/lock/binary/input hashes. Those older-source missing controls remain
  historical, not fillable with another revision's samples. New latency work now
  targets the latest range-aware revision below, then measured worker placement;
  do not infer the eight-worker gain from a serial result.
  Scratch: `progressive-buffer-cache-singlecpu-20261023/`,
  `progressive-buffer-cache-singlecpu-controls-20261023/`.
  Latest control-only retry fails INITIAL quiet wait (core16 idle44.3%,6/8
  cores quiet), zero query processes/cells; no new timing samples. Independent
  private bounded-owner prototype now separates original weak ExtentGuard pins
  from a FIFO strong-Buffer cache (C owners/stripe,64*C/SegmentedMmap, NOT a Db-wide
  byte/RSS bound). Eviction preserves escaped/older owners via their shared guard;
  no retained-owner Vec. At experimental C2048, six warm walks of ALL HIGH chunks
  (EN47,726; JA47,691) allocate0; disabled reuse allocates2/chunk. Small192/1536
  windows also pass at C0/2/2048, with every word checked. Openings still allocate;
  complete-query/LOW allocations are not claimed zero. All2560 complete top100
  checks match across64 distinct query vectors; all frozen hashes verify.23
  segment tests include23,958 length/drop/capacity cases;19 MVCC cases pass at
  C0/2/2048;16 unchanged production oracles pass at C2/2048. Three pin-policy
  faults caught, healthy source restored, private standalone fmt/Clippy/tests
  pass. First bounded v1 matched follow-up now qualifies2 actual A/B pairs
  (27.21->25.14 and28.20->25.26 ms/q) plus1 same-binary AA (~1% difference);
  5/8 groups held,11 whole failed attempts excluded. Its whole warmed process
  holding BOTH indexes uses16.855-17.285 MiB more anonymous memory across4 paired
  launches; not isolated cache bytes or a cap. All4688 full-hit checks match.
  Sources: `progressive-bounded-native-ab-20261023/`. Those numbers do NOT transfer
  to the new range-aware revision. Source audit found the v1 range check swept
  all cached weak records per reclamation candidate (derived, not a timed write
  regression). A NEW private variant keeps cached/uncached maps disjoint and
  moves weak tracking atomically on admission/eviction. Range lookup inspects1
  owner among1024 idle owners in the test; calibrated full-scan fault fails1024
  vs1 while the boolean result stays correct.25 segment tests,19 MVCC cases and
  16 unchanged production oracles at C2/2048 pass; four sabotages caught, source
  restored, standalone fmt/Clippy/workspace tests pass. New native frames again
  pass2560 complete top100 checks and zero warm full-HIGH allocations on EN/JA
  at experimental C2048; opening/LOW/whole-query work is not called free.
  Range-aware v2 review patch: `progressive-range-owner-cache-20261023/`; earlier bounded
  source: `progressive-bounded-owner-cache-20261023/`; zero-query control retry:
  `progressive-buffer-cache-singlecpu-controls-retake-20261023/`.
  Keep source/pin unchanged until upstream reviews the latest tracking-transition
  and address-reuse argument, chooses an aggregate capacity policy and obtains
  its own full gate verdict. Latest-code latency frame now completes with0/8
  groups qualifying: all16 whole attempts excluded on CPU/I/O, all4440 complete
  top100 checks exact; no speedup claim. Sources: `progressive-range-native-ab-20261023/`.
  Static two-index process observations give13.461-14.738 MiB extra anonymous
  RSS, not isolated cache bytes. A separate ONE-index process study generates
  packed truth in another PID, then opens only progressive (fd/maps checked).
  Two launches/arm/corpus,6 observations/child: one-index anonymous overhead
  6.25-7.10 MiB on EN/JA~1M D384. All2048 full top100 checks pass across64
  distinct queries; no swaps; source/input/binary hashes and byte-identical
  callers verify. Includes prepared queries/truth/allocator state, not cache-only
  bytes, peak memory, a global bound or Python/haiiied RSS. No timings taken.
  Source: `progressive-one-index-memory-20261023/`; both research packages pass
  fmt/Clippy/workspace tests/build. Scoped Arrow59.3.1 ownership API re-review
  finds no safe public internal-Bytes Weak exposure; still needs upstream review.
  Oct24 independent latest-source retake now qualifies ALL8 EN one-worker
  A/B/control groups with SAME binaries/CPU19/cohort8/quiet rules, six samples
  per arm in both orders. Four actual AB medians27.72-28.31 ->24.70-25.20 ms/q,
  10.325-12.142% lower across launch/fixture reversal. AA controls differ0.181-
  3.552%; report cases/controls, not a universal ratio or fixed AA subtraction.
  One whole6-cell attempt excluded for I/O53,584, no pooling. All4912 complete
  top100 checks match (32 reference queries, first8 timed), identical work counts
  and frozen hashes. Source: `progressive-range-native-retake-20261024/`.
  Latency is warm native EN harness holding BOTH indexes; separate one-index
  memory result still6.25-7.10 MiB, not proof of single-index latency or a global
  cap. Current review patch also passes READ-ONLY apply check against clean
  upstream98deff4 (not compiled/gated there, no pin move). The upstream review
  packet is in JOURNAL2026-10-24. Next: upstream ownership/publication/reuse
  review, aggregate capacity/admission policy, representative-scale/concurrent
  checkpoint and metric-polling cost, then own upstream gates and haiiie integration.
  Oct24 synthetic update follow-up: one key/shard,4096 native bitmap chunks
  (32 MiB),256 escaped containers across4 changing checkpoints, then release;
  16 fresh runs/128 changing checkpoints match original reclamation counters
  and all reopened contents. Two count-only opposite schedules repeat exactly:
  capacity2048 first post-change walk573-749 allocations, immediate full repeat15
  (includes snapshot/KeyStream planning); disabled reuse immediate repeat8461,
  tiny2/stripe8295. All pin-diagnostic calls allocate0; CPU/lock cost is NOT0.
  Sources: `progressive-checkpoint-cache-20261024/`. INITIAL timing preflight
  fails at59% host idle, only1/8 selected cores quiet: zero timing children,
  no qualified write/miss/diagnostic latency and no promotion of smoke/count
  times. Ownership, aggregate capacity and concurrent checkpoint/metrics costs
  remain open. Root92 gate inputs, C5 pin and actual upstream source untouched.
  Independent System retake now qualifies ALL10 protocols (both orders, original/
  identical-code/reuse0/tiny2/fit2048),80 changing checkpoints,860160 complete
  native chunk checks and46080 old-held checks. Fit warm walks11.580/12.816%
  lower on this32MiB one-key/shard fixture; checkpoint medians+1.031/-5.031%
  vs original, no consistent penalty direction. Tiny mostly-miss warm walks
  3.623/4.675% HIGHER: admission/capacity is not free. Repeated warm global
  counts final11.58-11.92 us vs0.635-0.656, but FIRST final poll51.974/66.452 us
  vs123.877/154.758 us (original cleans dead weak entries). Do not conflate
  repeated polling with first-call sweep. Source:
  `progressive-checkpoint-native-retake-20261024/`. Closes only this small
  synthetic serial timing gap; global capacity, concurrent metrics/write/read
  costs at representative scale, upstream review/own gates and integration
  remain open. No source/pin changes, no old rejected/smoke/count timing pooled.
  NEW aggregate-budget prototype now replaces the per-stripe multiplier with
  one shared cached-owner FIFO across files/Db instances in a linked core
  instance.29 segment tests (all25 previous plus4 cross-file/concurrency cases),
  19 unchanged MVCC cases and16 unchanged production oracles at TOTAL2/131072,
  unchanged width guard at0/131072 pass. Four calibrated faults caught/restored,
  including a per-file runtime selector that the injected-budget unit tests miss.
  Six real-consumer processes show192 entries moving between TWO128-chunk Dbs
  (A warm10 ->afterB272 ->rewarm10 allocations),512 fits both. New full native
  frame:1024 complete top100 checks exact on EN/JA, parent fingerprints identical;
  six full-HIGH warm walks allocate0 at TOTAL131072 across ALL files/twoDb handles,
  disabled reuse2/chunk, openings21 separately. Entry bound only, not RSS/bytes,
  live-pin or uncached-weak-registry bound. All new PRIVATE fmt/Clippy/tests pass.
  Source: `progressive-aggregate-owner-cache-20261024/`. No old v2 latency/RSS
  transferred: new measurements below reject blocking miss coordination.
  Opening latency and concurrent writer/metrics costs still need qualification
  and upstream capacity/API review.
  New patch applies read-only to clean C5; root92 inputs/pin and actual upstream
  unchanged. No private fork shipping or production integration verdict.
  Oct25 matched ONE-index aggregate-vs-local static memory now measured:
  0.78-0.86 MiB additional anonymous RSS on EN/JA~1M D384, actual/reversed pairs;
  identical-local controls differ<=12 KiB, all4096 full top100 checks exact,
  packed absent by fd/maps, VmSwap0. Includes query/truth/allocator state, not
  isolated cache bytes, peak/deployment RSS or global memory cap. Source:
  `progressive-aggregate-memory-20261025/`. No old C5 baseline delta added.
  Initial provider timing preflight fails79%idle/4of8cores quiet with zero
  measured children; independent same-binary retake now COMPLETES all20 groups/
  240 cells on fixed1/8-worker CPU assignments. Tiny aggregate cache is4.704-
  4.991x slower at8workers and14.5-15.1% slower at1worker vs local;8worker
  voluntary switches~42.4k vs66-68 per16-pass cell. Fit1worker nearparity,
  fit8worker direction changes with reversal; no repeatable gain. Source:
  `progressive-aggregate-provider-retake-20261025/`. These are checked32MiB
  provider passes, NOT vector-query/served/cold latency. Reject BLOCKING global
  admission; next implement guarded uncached bypass on contention, retain hard
  entry/pin bounds, and test held-coordinator progress,1worker overhead and warmup
  before any upstream adoption. Original driver exits1 on a WRONG final
  whole-directory immutability assertion: strict corrected audit proves ONLY
  exact20 open epochs/fences perdir (LOCK2->22, WAL+20 EpochFence,CV0,CRC/LSNvalid),
  all shard/manifest bytes and original WAL prefix unchanged. No WAL wildcard
  exemption or data/allocation oracle weakened; original driver/error retained,
  run-corrected.py reproduces correct checks. All17,039,360 full-mask checks
  pass (4096 prefixes repeated); no production/pin/source change. Do not promote
  smoke/count times or infer throughput from static memory.
  NEW nonblocking admission prototype materialized in
  `progressive-nonblocking-owner-cache-20261025/`: busy coordinator returns
  guarded uncached view, including longer view sharing cached-short guard;
  cache/FIFO cap and required pins unchanged.32 segment tests (29 prior+3),
  19 MVCC and16 byte-identical oracles at2/131072, unchanged width guard0/131072,
  seven caught/restored faults and1024 native exact top100 checks pass. Full
  HIGH warm walking allocations0 at total131072, openings21 separate. No new
  unsafe site/API/layout/score change; private standalone fmt/Clippy/tests pass.
  Allocation-only fitting warmup reached primed whole-wave baseline403 at
  wave7/8 with8workers,62 at wave2 with1worker in two schedules; includes
  cursor/thread/status/JSON/first-pass CRC setup, not a convergence guarantee
  or latency. New patch7df758a applies read-only cleanC5; root92/pin unchanged.
  Matched22-group System runner (blockingV3/localV2 vsV4 +controls) prepared in
  `progressive-nonblocking-provider-ab-20261025/` but INITIAL preflight fails
  64%idle/0of8cores quiet: zero measured children/cells. Later68%idle+153144
  blocks/s also fails. Next fresh quiet retake; do not claim the5x regression
  fixed or transfer old timing/RSS. Stripe locks can still wait; only admission
  is nonblocking. No production or actual-upstream edits/gates/integration.
  Fresh frozen-binary retake `progressive-nonblocking-provider-retake-20261025/`
  again fails INITIAL CPU quiet wait (61%idle,1of8cores quiet), zero timed
  children/cells. Later samples also fail CPU/disk; no speed claim or pooling.
  Corrected scratch `progressive-nonblocking-writer-disk-stress-20261025/`
  passes12 fresh-process concurrency/reopen cases:8 readers,16 escaped disk
  Containers,144 dirty checkpoint rounds racing current snapshots+diagnostics,
  144 additional post-reader dirty checkpoints,48 after producer Db drop/reopen,
  88,704 whole-word chunk checks. Both
  disabled/tiny/moderate total caps0/2/512 and evacuation0/2, opposite schedules;
  all pins/readers0 after release. Post-checkpoint streams assert Paged backing
  only AFTER live reader roots drain and a second dirty checkpoint evicts the
  overlay; fresh streams alone do not establish disk reads. Final reopen checks
  durable latest data. First probe retained separately, no counts pooled. Does not force specific physical slot
  reuse or measure writer/metrics cost. Private fmt/Clippy/workspace tests pass;
  backend/92root inputs/pin unchanged. Remaining: qualify matched throughput,
  writer/metrics/open costs and memory; upstream ownership/API review/gates.
  Latest frozen-binary wait-frame `progressive-nonblocking-provider-wait-20261025/`
  reaches all22 planned groups but0 qualify (44 whole attempts excluded on
  per-core/host load;2 timed cells discarded). All671,744 repeated full-mask
  checks and strict22-open epoch/WAL audits pass; data/manifest and92 root
  inputs unchanged. No latency claim. Wait for sustained quiet before another
  identical retake; safety/allocation counts do not clear the5x regression.
  NEW settled-host frame now qualifies9/22 groups (28 whole attempts excluded):
  nonblockingV4 recovers tiny8-worker provider throughput vs blockingV3,
  5.29->1.16 ms/32MiB checked pass (4.54-4.56x), both launch directions.
  Tiny localV2 comparison+0.9-1.45%, within one available tiny AA difference1.8%;
  reverse AA held. Off8-worker nearparity; actual fitting cases still held.
  Single-worker tiny local-first is13.72% slower (1.993->2.266 ms/pass).
  Independent4-group focused retake qualifies reverse actual14.12% slower
  (1.991->2.273) and one AA control0.39%; other two groups held. No sample
  pooling/old timing transfer. These are provider passes, not native query
  latency; all masks/strict22-or4-open input audits/92root hashes pass.
  Sources: `progressive-nonblocking-provider-settled-20261025/`,
  `progressive-nonblocking-single-miss-20261025/`. Next PRIVATE experiment:
  remove redundant miss-path stripe acquisitions without ever waiting on the
  coordinator while holding a stripe or holding two stripes; preserve all
  guards/caps/tests and remeasure. Source difference is not a measured14% cost
  decomposition. NEW private V5 implemented in
  `progressive-singlelock-owner-cache-20261025/`: initial stripe held through
  coordinator TRY only, no wait; bypass/free admission/longer-owner1 target
  acquisition, eviction2 after dropping target before any victim. No two
  stripes/no reverse wait edge.33 segment tests (prior32+strict counter guard),
  8 caught/restored faults (old path3 vs1),19 MVCC and16 unchanged oracles at
  2/131072, unchanged width guard0/131072,6 shared-Db count runs and1024 native
  exact top100 checks pass. Warm full-HIGH walking0, openings21 separate;
  caller/scorer byte-identical. Corrected writer/metrics/reopen probe passes12
  cases/88,704 whole masks; all pins/readers0. Private standalone gates pass.
  New patch5c054ca applies read-only C5;92root inputs/pin unchanged. No old
  V4 clocks/RSS transferred. Matched10-group System frame prepared in
  `progressive-singlelock-provider-ab-20261025/`, waiting for initial quiet;
  miss/parallel speed unmeasured. Post-startup-diagnostic off-mode first count
  8772 then8192 is reproduced in BOTH V4/V5; warm-command smoke is8192 and
  fit0, no allocation budget raised. Both constructions/raw failure retained.
  V5 System runner now completes: initial quiet after461.1s, but0/10 groups
  qualify (20 whole attempts excluded);315,392 repeated whole-mask checks and
  strict10-open input audits pass. Sole timed event is rejected local baseline,
  no V5 clock evidence. Next fresh quiet matched retake of SAME frozen binaries;
  do not infer speed from1/2 target-lock counts or transfer V4~14% penalty.
  Fresh same-binary `progressive-singlelock-provider-retake-20261025/`
  qualifies1/10 groups (18 whole attempts excluded): V5-first serial tiny pair
  V4 2.28174 ->V5 2.23687 ms/32MiB provider pass, observed-1.97%. Reverse,
  ALL AA controls, V2 comparison and parallel groups held; no causal speedup,
  noise-bound transfer or claim the14% penalty is cleared. Exact masks and
  strict10-open audits/92root hashes pass. Alternative fixed8-X925 check also
  fails (19%host idle,0/8 quiet), no recompiled caller or assignment change.
  Next qualified reversal/control frame of SAME binaries; no redesign or
  safety-suite expansion solely to replace missing clock evidence.
  COMPLETED focused serial retake:4/4 groups qualify,0 exclusions; V5 is
  1.70-1.87% faster vsV4, matching same-frame V4 AA differences0.084-0.261%.
  Separate8/8 qualified follow-up,0 exclusions: parallel V4/V5 direction flips
  +6.23%/-5.11%, identicalV4 AA varies3.57-9.87%, no parallel source verdict.
  Direct serial V2/V5 still+12.04-12.09%, V2 AA0.043-0.247%; measured directly,
  no subtraction/old-noise transfer. All masks/4or8-open strict input audits/
  92root source hashes pass. Source unchanged; old33tests/8faults/native1024
  proof retained. Sources: `progressive-singlelock-serial-controls-retake-20261025/`,
  `progressive-singlelock-parallel-baseline-20261025/`. First failed controls
  retained; observed upstream scratch CPU contenders were waited out, not
  stopped or edited; all final runs use original affinity/thresholds.
  Next end-to-end native-query A/B at representative FITTING total capacity,
  before further miss-path micro-optimization; these are provider passes,
  not query/served/cold/RSS results. No inference that12% is one lock's cost.
  V5 experimental/unshipped; upstream owns capacity/API review/gates, and
  query/writer/metrics/memory remain.
  Multi-worker/served/cold and production-like single-index latency remain open;
  do not rerun the completed four-case EN serial comparison without a new concern.
  No new bare-borrow API is needed by this
  prototype. New scratch: `progressive-pinowner-cache-20261022/`,
  `progressive-pinowner-cache-retake-20261022/` (zero-query failed preflights),
  `progressive-buffer-owner-cache-20261022/`,
  `progressive-buffer-trailer-cache-20261022/`,
  `progressive-buffer-cache-launch-order-20261023/`.
  New scratch: `progressive-trailer-ab-20261022/`,
  `progressive-trailer-direct-ab-20261022/` (stopped/topology-confounded),
  `progressive-trailer-x925-ab-20261022/`.
  Construction and all held frames are in JOURNAL2026-10-22 and scratch
  `progressive-phase-profile-20261022/`, `progressive-coarse-profile-20261022/`,
  `progressive-coarse-retake-20261022/`,
  `progressive-coarse-quiet-profile-20261022/`,
  `progressive-native-alloc-profile-20261022/`. Do not enable by default from a native throughput
  result or the older prototype's payload-volume reduction.
  Single-query sources, two qualified frames and the failed initial preflight:
  `progressive-single-sdot-20261022/`, `progressive-single-retake-20261022/`,
  `progressive-single-full-control-20261022/`.
  Source/pins/binaries/inputs and failed attempts: scratch directories
  `progressive-latency-qualification-20261020/`,
  `progressive-served-qualification-20261020/`,
  `progressive-short-calls-20261020/`, `progressive-active-groups-20261020/`,
  `progressive-active-retake-20261020/` and `progressive-active-gate-20261020/`
  under `.agents-workspace/tmp/`; Oct21 EN frames add
  `progressive-active-en-20261021/`, `progressive-active-en-retake-20261021/`
  and `progressive-active-en-single8-20261021/`. JOURNAL2026-10-20/21 carry the construction,
  ranges, source frames, full-word cursor controls and held measurements.

- [ ] **exact-prefilter-gather-and-crossover-study** ( 2026-09-19,
  deferred research recovered 2026-10-14 ): The parity-fold/prefix study
  measured candidate fractions, not end-to-end Gather wall time. No later
  journal result times that remaining comparison. If resumed, use a scratch
  retained-cursor executor, a valid Hamming lower bound and complete scalar
  top-k equality, and include sketch maintenance, FWD reads and allocation
  at matched thresholds; do not promote the 0.71% versus 9.33% admission
  fractions into a speed ratio. The associated MIH crossover remains an
  extrapolation until a stated unfiltered workload and a real corpus of at
  least ten million vectors justify measuring it. Neither is a release
  prerequisite or a selected production format. Sources: JOURNAL
  2026-09-19 "the view-module thread" and its archived sublinear survey.

- [ ] **matched-single-worker-sql-repeat** ( 2026-10-08,
  recovered 2026-10-14 ): Frame 3's batch suite has opposite-order
  repetitions, but its single-worker SQL comparison ran once. No later
  qualified SQL repetition is recorded. Repeat the same harness-prepared
  corpora/query subset, score/recall metrics and one-worker client-call
  surface with reversed engine order and per-core CPU/disk edge gates.
  Preserve code/source pins and distinguish current-source measurements
  from the historical frame; do not compare SQL single calls with haiiie's
  fused-batch throughput. Source: JOURNAL 2026-10-08 "Frame-3 matched batch
  and SQL-engine remeasure"; raw frame in
  `.agents-workspace/tmp/batch-bench-641/frame3/REPORT.md`.

- [ ] **adopt-upstream-channel-client-before-release** ( 2026-10-08 ):
  Replace only haiiie-peer's low-level socket, handshake, frame, arena and
  fault machinery with `yesno_plugin::client`; keep `PeerStore`, its
  `SetStore`/`SetSnapshot` adapter, `CompositeLanes`, bounded snapshot retry,
  Flight and control workers, and indeterminate-commit policy. Upstream
  `d0c021d` adds a real-channel arena test for the upstream client. The
  adapter is implemented and passes haiiie's socket tests, separate-process
  E2E scenarios, and a full isolated gate against clean `d0c021d`. It keeps
  the upstream snapshot alive with its cursors, enforces advertised handle
  limits, preserves half-open key ranges and the exact addressed fallback,
  and never retries an uncertain write. The upstream client's key-range doc
  comment incorrectly says inclusive; the wire and implementation are
  half-open. All 11 CI code-gate jobs passed at `d0c021d`; upstream `7f71231`
  fixes its Rust-1.95 release images without changing the client implementation.
  Haiiie's full isolated gate and four real-process E2E scenarios pass
  against clean `44d44ee`. A matched old/new A/B on one persisted fixture
  found 0/7,600 ordered top-10 mismatches; qualified old/new timing pairs
  cover both transports and both query widths. Their small, inconsistent
  latency differences establish no clear gain or regression; allocation
  differences are fixed per query shape.
  Before moving the published `9ed609f` pin, obtain the applicable upstream
  PostgreSQL, MySQL and Search gate verdicts for the included yesno-core/Flight
  changes. The previously reported short-batch and arena-offset nits are
  already fixed.

- [ ] **peer-socket-additive-container-client** ( 2026-10-14, upstream seam ):
  The protocol already provides atomic union-only ChunkPut, but the shared
  upstream Client has no chunk-write method. PeerStore therefore still uses
  point socket writes or negotiated packed Flight writes. Additive fresh
  FWD/LIVE/ATTR containers could share one ChunkPut commit once that public
  client seam and real-server tests exist; clears/removes/replacements retain
  one ordered fallback batch. The structural cap is 64 containers, so never
  split one SetStore write into multiple frames. A 1,024-row D=384 Scaled12
  tile already exceeds that cap before LIVE/ATTR; use a smaller bounded tile
  at ingest or fall back before sending any part. Preserve leader/follower,
  old/new-snapshot atomic visibility and lost-reply non-replay semantics.
  A prescription remains held until a working scratch caller and an equal-
  commit point/packed/Flight benchmark establish the benefit; do not restore
  a duplicate production low-level client to bypass the missing method.
  Source audit: `.agents-workspace/tmp/todo-pin-audit-20261014/REPORT.md`.
  A scratch consumer now exercises the existing frame against a separate
  clean-44d44ee yesnod in arena and inline modes. A real fresh Scaled8 writer
  batch ( 128 rows, D=17 ) has 8,867 point operations and three container
  records; complete sets, old/new snapshot visibility, overlapping union,
  malformed-later-record refusal, checkpoint/reopen and filtered/unfiltered
  integer rankings pass. Encoded request bytes are 221,691 versus 8,373;
  this is a wire-size comparison, not measured ingestion speed. The daemon
  was a debug build and host preflight failed, so equal-unit point/packed/
  Flight latency remains open. The shared public client method is still absent.
  Source review and socket checks also find malformed Array codec errors
  reported as Internal while reversed Run pairs report InvalidArgument;
  normalize caller-input faults when adding the seam. Production chunk-write/
  fallback integration is still required. Artifacts:
  `.agents-workspace/tmp/chunkput-consumer-20261014/RESULTS.json`;
  JOURNAL 2026-10-14 "Fresh residual ChunkPut consumer works through real sockets".
  A separate scratch planner now validates whole-batch fallback for actual
  Writer overwrites, deletes, re-adds, repeated IDs and attribute changes;
  clear/set overlap, DeleteKey ordering and a 65-container batch use one Apply.
  If that fallback exceeds the advertised point cap, it sends nothing. Reopened
  complete filtered/unfiltered results remain exact. An inline reply suppressor
  also tests the existing production PeerStore Apply guard against real yesnod:
  after an observed commit and intervening writer change, no reconnect/replay
  occurs and later writes are refused as indeterminate. This proves the current
  Apply policy, not the absent ChunkPut client method's behavior. Construction:
  `.agents-workspace/tmp/chunkput-fallback-20261014/SOURCE_STATE.json`;
  JOURNAL 2026-10-14 "Whole-batch fallback and a real lost-reply control".
  A two-shard separate-process leader/follower control now passes in both
  arena and inline modes: ChunkPut and Apply return WrongRole on the follower,
  refused keys stay absent on both nodes, live catch-up preserves a held old
  snapshot, and production PeerStore rankings plus reopened rankings match
  independent integer oracles. This uses the existing raw frame in scratch;
  it does not supply the public client method or prove rebootstrap/TLS/operator
  behavior. Construction:
  `.agents-workspace/tmp/chunkput-replica-20261014/SOURCE_STATE.json`;
  JOURNAL 2026-10-14 "Container commits replicate and followers refuse them".
  A separate forced-WAL-gap control now checks actual rebootstrap in both
  transports. Two independent production PeerStore connections retain a
  snapshot and a lane cursor while the follower is paused, the leader writes
  beyond a 64 KiB per-shard hard WAL cap and checkpoints, then the follower
  resumes. Both shards rebootstrap, generation advances 2 to 4, and remote
  reads on each old connection return SnapshotExpired at version 15. Fresh
  version-16 reads, all 12,000 auxiliary records and 128 complete served/reopened
  ranking checks are exact. This establishes the existing read adapter's
  cutover behavior; it is a scratch correctness control, not a maintained E2E
  scenario or qualification of the absent ChunkPut client method. Construction:
  `.agents-workspace/tmp/chunkput-cutover-20261014/SOURCE_STATE.json`;
  JOURNAL 2026-10-14 "Held peer readers expire across real follower rebootstrap".

- [ ] **served-scaled-topk-offload** ( 2026-10-07, upstream prototype measured ):
  yesno's one-process persisted Scaled12 terminal matched the complete ordered
  top-100 IDs and signed scores for all 799 MIRACL EN e5 queries. Its scan
  time was at parity with haiiie's embedded borrowed-row scorer ( ratios
  0.95-1.08x ); the large potential gain is removing forward-row transfer
  across the peer socket, not faster scoring. The reported 577,287,360 B is
  useful packed-row payload, while 71,589 full 8,192-byte FWD blocks total
  586,457,088 B. Upstream counted all 71,589 stored FWD containers as
  bitmaps, so the latter is the expected container payload, about 7,845x
  the estimated top-k reply. Upstream's newer Scaled8 scratch prototype
  matched complete ordered results at 262k and 1M rows, including gather and
  a separate-process socket round trip. Its eight-worker tile16 scan was
  8.639 versus 22.095 ms/query at 1M; the prototype round trip was 136.134
  ms for sixteen queries with 49,160 B request and 25,672 B response. Those
  are prototype measurements on an older vector frame, not a production
  served consumer, and give no recall verdict. The Scaled12 socket boundary
  remains unmeasured. A later same-frame ablation withdrew the proposed
  37%/47% weight-stream split: the observed stream contribution was 2.4-3.0%.
  Narrowing weights alone was a null. An `i32`-weight NEON `smlal` scratch
  Scaled12 tile was 2.3-2.5x faster than its scalar scan; a later Scaled8
  `sdot` scratch scan was 5.47x faster than its scalar control at eight
  workers, with complete ordered hits and scores identical. Its old in-cell
  foreign-core gate was unsound; separate raw per-core samples immediately
  around the runs read at least 95.3% idle across all twenty cores, without
  crediting own threads. This supports the reported ratio but is not a rerun
  under the corrected gate. Neither result
  measures a shipped served consumer; see **scaled-neon-integer-dot** below.
  Await a versioned
  declarative packed-integer-dot peer
  contract and a served haiiie integration under a clean, gated upstream pin.
  On haiiie's side, send `ScaledQuery::weights()` and index metadata geometry,
  keep candidate IDs ascending, and compare full ordered hits against the
  embedded scorer for broad, clustered and scattered filters. A gather path
  must hold a cursor and group candidates by FWD prefix. Expiry or generation
  change must return no partial top-k and surface a typed fault; only the
  caller may restart the whole batch on a new snapshot. Record exactness,
  per-query latency, CPU, traffic and allocation under equal worker budgets
  before routing production searches through the terminal.

- [ ] **scaled-neon-integer-dot** ( 2026-10-07, upstream scratch prototype ):
  The embedded Scaled8 batch now has a runtime-gated AArch64 `sdot` path,
  three checked signed-byte weight limbs, scalar fallback, and boundary
  parity tests; its clean-pin workspace gate passed ( JOURNAL 2026-10-13 ).
  Kernel selection is now once per forward block, removing a measured scalar
  fallback regression. A controlled original/fallback/dotprod A/B on the
  1,002,235-row D=384 MIRACL EN e5 fixture qualified the warm Rust batch-sixteen
  gain at one and two workers, with all 799 complete top-100 results exact
  against the original scorer. Eight-worker cells failed the quiet-edge gate.
  Scaled12 now has a checked i32-weight NEON widening arm, selecting once per
  block and retaining the scalar oracle. All 799 full top-100 results match
  the original/fallback/NEON arms on reopened 262,144-row and 1,002,235-row
  D=384 MIRACL EN e5 fixtures, and its clean-pin 229-test gate passed.
  A later quiet-host CPU-16 retake qualified the original/fallback/NEON
  comparison in opposite orders on the same million-row D=384 fixture
  ( warm Rust batch sixteen, k=100, one worker ): original 60.465-60.667,
  NEON 25.918-25.953 ms/query, 2.33-2.34x faster; the forced-scalar
  fallback stayed within 0.7% of the original. All timed complete hit arrays
  matched. Earlier noisy and partial comparisons remain separately framed
  in JOURNAL 2026-10-13, rather than contributing to this qualified range.
  A two-worker retake on CPUs 15/16 also qualified opposite-order triples:
  original 30.333-31.969, NEON 13.402-13.587 ms/query, 2.26-2.35x.
  The 2026-10-14 eight-worker retake on the eight fast cores qualified both
  opposite-order triples: original 7.744-7.834, fallback 7.755-7.800,
  NEON 3.330-3.393 ms/query, 2.28-2.35x. This closes the embedded Scaled12
  original/fallback/SIMD checks at one, two and eight workers in this frame;
  it does not measure Python or served queries.
  The item remains open for a qualified Scaled8 eight-worker retake and the
  served terminal.
  The bounded 2026-10-14 Scaled8 retake preserved all 799 complete ordered
  top-100 results across original/fallback/dotprod, but all eighteen prospective
  timing cells failed their start-edge host gates. No timing comparison ran.
  Python's default one-worker full tiles now select the fused scorer when
  AArch64 has Scaled8 dotprod or Scaled12 NEON support. Earlier caller timing
  attempts failed host gates. The later private-copy 2026-10-14 retake qualifies
  both arm orders at batch sixteen, default one worker, on 1,002,235 MIRACL EN
  e5 rows, D=384, k=100: Scaled8 134.299-135.175 -> 7.498-7.506 ms/query
  ( 17.89-18.03x ); Scaled12 161.469-168.986 -> 22.666-22.705 ( 7.11-7.46x ).
  These public-call gains include batching and SIMD together, not a kernel-only
  attribution or a single-query/served/FAISS claim. All 32 queries per codec
  and every timed complete top-100 score/ID array match. Batch seventeen also
  qualifies both orders for Scaled12 ( 166.909-168.455 -> 42.370-42.610,
  3.92-3.98x ); Scaled8 has only one qualified pair in that shape and no
  opposite-order verdict. The padded second tile was expensive. Scaled12 now
  selects only active NEON groups rounded upward to four queries, retaining
  the full-width scalar oracle and the same stored-code ranking. All tail
  lengths pass reopened equivalence at one/eight workers; an independent
  extreme-weight/sentinel property and round-down sabotage cover the unsafe
  lane bounds. The clean-44d44ee full 231-test gate and unchanged allocation
  budgets pass. The later same-source default-one-worker caller retake now
  qualifies opposite-order pairs on the million-row D384 EN e5 fixture: batch21
  34.419-34.812 -> 30.270-30.619 ms/query ( 1.124-1.150x ); batch25
  28.961-29.039 -> 26.797-27.069 ( 1.073-1.081x ). Complete scores/IDs match.
  Full-width controls are slightly slower: batch16 about 0.9%, batch32
  0.9-2.5%, batch29 1.6-2.5% by paired medians. Batch17 has only one qualified
  order. A once-per-tile NeonFull/NeonTail selector is exact in scratch, but
  its three-arm full-tile comparison fails to qualify; it is not promoted.
  A second bounded private-copy window also fails all eighteen start gates,
  so no timed comparison runs. Static inspection of the real native symbols
  finds identical full-width arithmetic instruction bytes and identical six
  loaded vector constants in original/active/prepared-selector arms; only
  their constant addresses and cold diagnostics differ. The small full-width
  cost is not explained by additional arithmetic in that helper. Caller and
  code/data-placement effects remain unattributed. Construction:
  `.agents-workspace/tmp/scaled12-selector-retake-20261014/NORMAL_PATH_COMPARISON.json`.
  A later read-only caller check finds the original block visitor inlined into
  the FWD callback, while both newer selectors emit a separate visit_rows.
  Forcing that method inline alone merely outlines ScaledRows::visit instead.
  A two-attribute scratch variant removes both boundaries, passes eighteen
  scratch-workspace tests and unchanged allocation guards, and matches complete
  top-100 score/ID arrays for 32 queries per codec on private million-row
  Scaled8/12 fixtures. Because the shared row helper affects both widths,
  qualify both Scaled8 and Scaled12 controls before considering promotion.
  No latency comparison runs: the actual-core/host preflights fail. This is
  a code-generation hypothesis, not an attributed or resolved slowdown.
  Artifacts: `.agents-workspace/tmp/scaled12-selector-structure-20261014/`;
  `.agents-workspace/tmp/scaled12-inline-retake-20261014/`.
  A scoped Callgrind follow-up counts all expected NEON rows and matches saved
  native ordered scores/IDs in42 opposite-order cells on2,048/8,192 real EN e5
  rows. Native-library self Ir at8,192 rows shows visitor inlining removes only
  about0.23% of current work. A larger scratch-only change explicitly enumerates
  the sixteen coordinates packed into three u64 words:18 tests, unchanged
  allocation budgets, fmt and Clippy pass;42 counted calls plus32 queries on the
  million-row fixture remain exact. Relative to current active-lane code, it
  reduces native-library guest instructions30.63-30.64% at batches16/32 and
  23.81-35.67% across tails17/21/25/29. These are simulated instructions, not
  latency. All four kernels together grow1,300 code bytes; no stack access
  appears inside their main coordinate-group loops. Those initial host/core
  preflights failed; subsequent qualified caller results below now justify
  promoting the enumerated group while keeping unmeasured worker/tail arms open.
  Artifacts: `.agents-workspace/tmp/scaled12-callgrind-20261014/`;
  `.agents-workspace/tmp/scaled12-unroll-20261014/`;
  `.agents-workspace/tmp/scaled12-unroll-counts-20261014/`;
  `.agents-workspace/tmp/scaled12-unroll-caller-20261014/`.
  The next bounded caller attempt fails all twelve batch16 start gates;
  no timings run. A separate derived-width Callgrind control ( 256 rows,
  batch16, twelve widths1..5461, newly fit private models ) matches all72
  complete top-100 reference arrays. Native-library self Ir is lower in both
  orders at every width, including below sixteen; D384 drops22.66% in this
  smaller frame. Short-dimension call-graph transition counts do not establish
  row coverage and are explicitly excluded from attribution. Neither this
  simulated result nor those failed quiet gates alone justified promotion.
  Artifacts: `.agents-workspace/tmp/scaled12-unroll-dimensions-20261014/`.
  The production NEON group now explicitly enumerates its sixteen packed
  coordinates. A later qualified public Python retake ( million-row EN e5,
  D384, k100, three calls/cell, two opposite complete arm orders ) measures
  batch16/32 at one worker: current22.817-22.939 -> unrolled18.974-19.171
  ms/query,1.192-1.203x by paired medians; two workers11.681-11.726 ->
  9.746-9.825,1.194-1.201x. One-worker batch17/29 also qualify both orders,
  with all complete score/ID arrays identical. The independent dot oracle
  catches duplicating coordinate14 for15 at D16; all18 candidate tests and
  unchanged allocation budgets pass. Full root and clean44d44ee integration
  gates are recorded in JOURNAL; the existing root upstream pin mismatch
  remains separate. Eight-worker performance is still open: all12 start gates
  fail, no timings run. One-worker tails21/25 and two-worker tail17 have only
  a single qualified order. Retake these cells; do not describe all widths or
  workers as universally faster. The tested full-width penalty is superseded
  and one-worker batch17 now has reverse-order evidence. Artifacts:
  `.agents-workspace/tmp/scaled12-unroll-workers-20261014/`;
  `.agents-workspace/tmp/scaled12-unroll-sabotage-20261014/`.
  Earlier active-group construction:
  `.agents-workspace/tmp/scaled12-tail-qualified-20261014/TABLE.json`;
  `.agents-workspace/tmp/scaled12-tail-dispatch-20261014/SOURCE_STATE.json`;
  JOURNAL 2026-10-14 "Scaled12 tail gains qualify with a small full-width cost".
  Initial prototype and promoted attempts remain separately excluded. Source:
  `.agents-workspace/tmp/scaled12-tail-20261014/PROMOTION.json`;
  JOURNAL 2026-10-14 "Scaled12 skips unused query groups in partial tiles".
  A scratch short-batch one-worker SIMD dispatch study now qualifies real
  Python caller gains at D384, k100, the same EN e5 model and prefix corpora:
  batch4 at1M,2.785-2.821x; batch8 at1M,5.233-5.298x and8,192,3.171-3.220x.
  Single-query fusion is1.816-1.834x slower at8,192 and1.412-1.625x slower at256.
  All96 correctness-only arrays for lengths1..16 across three corpus sizes
  match, and18 scratch tests/budgets/lint/fmt pass. A follow-up small-dimension
  control finds batch8 at D17/N64 slower by1.8-7.3%, so no universal min8 rule.
  Production now also fuses one-worker NEON Scaled12 batches8..15 only with
  at least384 dimensions and8,192 live rows. The guarded real Python A/B
  qualifies both orders for all7 shapes: batch8 gains5.263-5.340x at1M and
  3.189-3.212x at8,192; small/narrow fallbacks and full16 controls remain
  separately recorded. All224 complete arrays across7 reopened fixtures and
  lengths1..16 match. The freshly rebuilt private Python frontend passes all
  31 tests, including independent integer-score checks before/after a reopened
  8,193-to8,191 live-row deletion. Full11-step clean44d integration gate passes
  with231 Rust tests; root reaches all steps and fails only its existing
  sibling33e9670/public9ed609f mismatch. Constants carry measured conservative scope
  bounds; single-query, filtered, scalar-only and existing multiworker policies
  stay unchanged. Batch2/4 crossover outside the stated1M batch4 result remains
  open. Artifacts: `.agents-workspace/tmp/scaled12-guarded8-20261015/` and
  `.agents-workspace/tmp/scaled12-min8-controls-20261015/`.
  A fresh HNSW comparison must match floating-neighbor recall, worker budget
  and batch size. The prior frame3 eight-worker/batch16 report has HNSW
  ef512 at0.43-0.52 ms/query versus then-Scaled12 at7.87-8.51, with r@10
  0.988-0.998 versus0.996-0.999 across4 MIRACL corpora. It predates these
  improvements; do not project current kernel/dispatch gains onto that frame. The latest two eight-worker full16 frames each lack
  opposite-order qualification, even on alternate fast cores; no repeated
  eight-worker speedup is established. No worker-cap or storage-layout change.
  Artifacts: `.agents-workspace/tmp/scaled12-short-batch-20261014/`;
  `.agents-workspace/tmp/scaled12-unroll-altcores-20261014/`.
  Two private-copy Rust eight-worker windows preserve all 799 complete ordered
  top-100 results across original/fallback/dotprod. Of 24 prospective cells,
  twelve run and nine pass both edges, but only one complete triple qualifies
  and its reverse does not. Scaled8 eight-worker qualification remains open;
  no excluded cells or partial attempts are combined into a speedup verdict.
  Original fixture metadata and model/query/source/binary hashes remain
  unchanged; only private-copy LOCK epochs and EpochFence WAL records advance.
  Construction and exclusions:
  `.agents-workspace/tmp/scaled-quiet-retake-20261014/SUMMARY.json`;
  JOURNAL 2026-10-14 "Default Python full tiles qualify on private fixtures".
  On one 1,002,235-row Scaled12 fixture, eight workers, k=100 and tile16,
  a per-core-gated interleaved prototype measured 7.81-8.36 ms/query for
  the i64 scalar scan versus 3.37-3.41 for `i32` weights plus NEON widening
  multiply-accumulate; complete answers matched. A later Scaled8 tile16
  `sdot` arm on 1,002,235 rows measured 7.482 -> 1.368 ms/query at eight
  workers ( 5.47x ) against its scalar control, with complete ordered
  ( ID, score ) results bit-identical. Its in-cell quiet gate was unsound;
  the ratio is supported by separate raw per-core edge samples, not that gate.
  The Scaled8 kernel-only and one-worker
  scan ratios were 8.58x and 6.70x respectively; these are different frames,
  and none is a shipped served-query latency. Three signed base-256 weight
  limbs cover the current analytic bound by only 1.06x, so a production
  prepare step must prove that each weight fits or choose a safe fallback.
  Keep the scalar oracle, gate `sdot` on AArch64 dotprod support, establish
  accumulator bounds, add the required `// SAFETY:` invariant and property
  test for any unsafe intrinsic, and run the full workspace gate. Compare
  complete ordered scores and matched worker budgets before dispatch changes.
  Row blocking's earlier 1.44x claim was retracted to 0.8%, and the 122
  MAC/cycle ablation and its cost attribution were discarded; prioritize the
  measured instruction path. Do not narrow the peer wire format merely for
  bandwidth.

- [ ] **scaled12-progressive-refinement** ( 2026-10-15, exact algorithmic study ):
  The high8 bits of each existing Scaled12 coordinate give deterministic
  integer-dot upper bounds; an O(k) exact-score heap refines only rows with
  U>=current kth score. Preserve equality for external-ID ties and floor
  division for negative coordinates. These are the SAME12-bit codes/weights,
  not an independently fitted Scaled8 replacement. No ANN omission is needed.
  In the scratch full1,002,235-row harness-prepared EN/e5 D384, first32-query
  study, high8 one-pass refinement makes median2,256 fine-score calls for
  top100 ( 0.22510%, range0.19207-0.31849% ) and295.5 for top10. All512
  global/streaming complete ordered top-k checks match exhaustive production
  Scaled12; signed/tie sabotages fail, good2/2 tests/fmt/Clippy pass. Candidate
  counts are not latency or I/O savings; the diagnostic precomputes truth
  and bounds, while the streaming decision uses no future/oracle score.
  The private persisted high8+low4 versus current packed12 prototype is now
  built/checkpointed/reopened at1M. Both bands/control/LIVE/ATTR share atomic
  tile commits and one snapshot. All512 nontrivial full top100 comparisons
  across32 queries, batch1/8/16, one/eight workers and All/1-in8 filters match.
  Scalar/SIMD and reopened old/deleted/new snapshot mutation witnesses pass;
  two fault copies fail. Scratch fmt/Clippy/2 tests pass, no production change.
  Batch1/worker1 requests5.92% of low chunks ( 68.64% of unpruned-split total
  FWD wordimages ); batch16/eight workers requests92.48% of low chunks.
  Local worker heaps weaken cutoffs: fine calls average2,326/query at one
  worker versus13,595 at eight. The private monotone shared certified cutoff
  arm is now implemented: publish only after a worker has k exact distinct hits
  on the same snapshot; preserve U==floor ties and final merging. At eight
  workers batch1, fine calls drop to5,032-5,501/query over three scheduler
  repetitions, but total requested FWD wordimages fall only5.24-5.41% versus
  local pruning. Batch16 still requests84.98-87.98% of low chunks and saves
  only1.54-2.56% total FWD wordimages. All1,024 full top100 comparisons match
  exhaustive production; scratch4/4 tests, fmt/Clippy and two calibrated fault
  witnesses pass. Single-worker counts unchanged. No new timing: all eight
  actual-core quiet preflights fail. Artifacts under
  `.agents-workspace/tmp/scaled12-shared-20261015/`; JOURNAL2026-10-15
  "Shared certified Scaled12 cutoffs save fine work, but batch traffic stays
  high". The private merged-global certificate is now implemented and exact:
  O(k) distinct-ID global heaps combine partial workers and publish a floor
  after each refined group, with no I/O under the per-query lock. All1,536
  full top100 comparisons and5 private tests pass. In its OWN32-query frame,
  batch16/eight-worker mean fine calls fall from8,816-11,940 to2,531-2,571;
  LOW-chunk requests from87.50-90.11% to42.80-42.88%, total requested FWD
  wordimages down15.52-16.31%. Three scheduler passes retained for both arms.
  A dedicated existing-allocator guard counts ZERO global-submit allocations
  after setup across queries1/16, workers1/8 and groups8/96; a per-group Vec
  fault fails8 against0. This is not a whole-search allocation guarantee.
  Timing is still provisional: only one complete reverse-order group at batch1
  gives13.765ms merged versus14.124 shared and27.628 packed12; batch16 has
  none, and no opposite-order case qualifies across36 prospective cells.
  Four separately framed idle-fast-core selection preflights also fail.
  Artifacts: `.agents-workspace/tmp/scaled12-global-20261015/`; JOURNAL2026-10-15
  "A merged global Scaled12 certificate restores strong batch pruning".
  A private exact coordinate-prefix Cauchy-Schwarz bound is now checked:
  integer squared comparison, tie retention and checked-overflow fallback;
  reused coarse SIMD segments and row suffix norms on stack. All632 complete
  top100 checks and7 tests pass; two calibrated fault packages fail. At
  batch16/eight-worker All ( same first32 queries ), early64 saves17.21-17.22%
  of score-coordinate products but adds6.25% norm-coordinate squares and
  about4.85 checks/query-row; early128 saves only5.06-5.09%. These are different
  operation counts, NOT latency or physical I/O. One-worker candidate/FWD
  counts stay identical; all HIGH bytes are read for norms. Singles get no
  norm amortization. Eight timing preflights all fail on disk, so no timing
  launches. No prefix mode promoted. See JOURNAL2026-10-15 "Exact prefix-norm
  bounds stop too late to establish a coarse-scan win" and
  `.agents-workspace/tmp/scaled12-prefix-bound-20261015/`.
  Global integer centering and exact one-axis projection have now been tested
  in TWO separate private crates. Both pass10 tests and784 full top100 checks.
  The fitted center removes69.57% of aggregate high-code residual energy, but
  translated64 saves only5.69% score-coordinate products versus ordinary17.24%.
  Proper orthogonal projection restores17.41%, only0.17 percentage points more,
  while adding a full row-axis dot pass. In all seven projected128 passes,
  checkpoint counts prove ZERO exits before256 coordinates, including none at
  the metadata-only initial test. No timing attempted; no speed/format claim.
  Artifacts under `.agents-workspace/tmp/scaled12-centered-bound-20261015/` and
  `.agents-workspace/tmp/scaled12-projected-bound-20261015/` in `.agents-workspace/tmp/`;
  JOURNAL2026-10-15 "Global integer centering and one-axis projection do not
  improve Scaled12 pruning enough". Stop prioritizing this global per-row
  geometry. Fresh region/cluster feasibility is now negative: six shapes,
  including balanced1024 and physical21, two conservative bounds/intersection,
  three filters and k10/100 retain EVERY HIGH prefix even with an oracle cutoff.
  Do not build these region metadata planes. A bounded coarse-frontier path is
  now a working private held-lane prototype: keep M+1 coarse hits, seed k exact
  hits, grouped fine passes, STRICT discarded-upper certificate or ordinary
  exact fallback. Budget8k takes no fallback in the192-cell query/filter/k pilot;
  smaller budgets DO fall back. Do not turn this sample into a universal cap.
  All416 complete ordered top100 checks and7 private Rust tests pass; missing
  fallback and discarded-equality faults fail on returned IDs. At batch16 All,
  counted fine scores fall to9,816 from80,995-82,280 in the previous merged
  runs over SAME32 queries; LOW requests to9,147 from20,425-20,463 with SAME
  95,452 HIGH requests. Counts are not latency or filesystem bytes. Parallel
  fine phases are now implemented in a separate private prototype: whole-prefix
  ownership, local k-heaps and deterministic merging; actual eight workers in
  both batch16 fine phases. All416 full top100 checks and8 private tests pass;
  HIGH/LOW/fine counts equal serial. Complementary whole-search and fine-kernel
  allocation-growth guards pass against matched native reads, preserving the
  existing24 slack. HIGH/LOW per-prefix faults fail86/90 after exact hits pass;
  the LOW fault passes the whole-search guard alone, so retain both. This does
  not prove constant total allocations/bytes or whole-fallback allocation cost.
  One reverse-order eight-worker group is slower than merged ( medians14.729
  vs13.623 ms/query; packed28.767 ), still PROVISIONAL: neither batch1 nor16
  has both complete opposite arm orders; batch16 has no complete group. No
  frontier speedup established. The one-worker preflight also fails. Next
  quiet four-arm retake ( packed12, merged, heap frontier, buffered frontier )
  in both complete orders and forced fallback. CPU profiling now attributes
  93.8-97.4% of process CPU to coarse scanning on the SAME32-query D384 frame;
  fine sorting/merging are small. Heap-removal sensitivity saves20% coarse CPU
  at batch16. An EXACT bounded2B partition buffer retains top-(M+1), keeps
  strict discarded certification/fallback, and lowers coarse CPU10.8%/11.6%
  in opposite orders at batch16; batch1 is inconsistent. These are CONTENDED
  CPU-time results, NOT latency or an HNSW win. All992 full top100 checks and
  10 private Rust tests pass; unchanged24-call whole/fine allocation guards
  pass16 growth cells. Per-HIGH/LOW allocation faults fail88/88 after exact
  hits, and a dropped-ID-tie fault fails the selector oracle. Both timing
  preflights fail, launching NO timings. Keep buffered selection private,
  preserve merged/serial controls and broaden corpora before promotion.
  Construction: JOURNAL2026-10-16 "Coarse scanning dominates frontier CPU;
  exact buffered selection reduces its batch cost";
  `.agents-workspace/tmp/scaled12-frontier-buffered-20261016/` and
  `.agents-workspace/tmp/scaled12-frontier-cpu-20261016/`.
  The widened query sweep now passes5,214 complete top100 comparisons with
  ALL799 available queries and three filters; normal8k takes no fallback in
  2,397 query/filter combinations. Forced small-budget controls do fall back.
  A64-query budget sweep is negative for shrinking:4k falls back11/5/11 times
  for All/Term/Not, doubling All/Not HIGH requests. Private active-query retry
  skips coarse dots for already-certified queries, preserving all hits/read
  counts in1,152 comparisons and11 Rust tests;4k All retry dots64.1M ->11.0M.
  This is work, NOT latency; optimized4k still does more total dots than8k.
  Keep8k as the study setting, not a universal cap. Fresh latency retake has
  32 prospective cells,4 timed,2 individually qualified, NO complete group.
  Matched CPU follow-up now confirms active4k saves32% All CPU versus full
  4k retry, but still costs23% MORE than8k; preserve8k. This is CPU attribution
  on a contended host, not latency. A fresh independently fitted Japanese/ruri
  1,001,508-row store now passes5,580 full top100 comparisons over ALL860
  queries, three filters and controls; normal8k needs no fallback in2,580
  query/filter combinations, forced controls do retry. Its arithmetic/selector
  kernels match the EN prototype. Fresh Japanese timing preflights fail,
  launching no timings. Next keep active retry, qualify both complete timing
  orders at8k and measure standalone format/update/cold/served behavior before
  promotion. New construction: JOURNAL2026-10-16 "Active retry saves CPU but
  not enough to lower the budget; independent Japanese/ruri exactness passes";
  `.agents-workspace/tmp/scaled12-retry-cpu-20261016/` and
  `.agents-workspace/tmp/scaled12-frontier-ja-ruri-20261016/`.
  New JA retake has ONE complete batch16 forward group ( buffered2.709 vs
  merged2.319, packed3.645 ms/query ), no reverse/batch1 group: PROVISIONAL,
  no qualified comparison. A private cooperative coarse frontier now shares
  top-(M+1) across disjoint workers with bounded delta buffers and strict
  tie-safe atomic score floors. All1,536 real-store full top100 checks and12
  Rust tests pass over an initial96-vector two-dataset pilot. The subsequent
  FULL799 EN/860 JA query sweep now passes20,468 complete ordered top100 checks,
  including three filters, capacities64/256/1024, actual partial batches,
  one-worker/single-query and forced-retry controls. Normal M=8*k takes zero
  fallback in4,977 distinct query/filter cases; all96 forced-small cases fall
  back correctly in every arm. No new production source/format/pin change.
  Unchanged24-call allocation slack passes
  at capacity64; per-HIGH allocation and late-small-ID equality faults fail.
  CPU sweep adds2,688 checks: steady comparisons suggest only1.5-5.1% lower
  CPU; EN forward has a large order effect, not a replicated34% improvement.
  Fresh opposite-order elapsed retake has64 prospective cells:63 fail the
  start gate, one times but fails the end; ZERO qualified cells/groups. No
  cooperative elapsed verdict. Full-query exactness gap is closed. A separate
  fresh64-cell retry also fails ALL start gates, launching no timings.
  Standalone packed-only/split-only copies now preserve ALL2,003,743 live rows
  after reopen and pass2,304 ordered top100 checks on64 distinct queries.
  Split allocated space is within16KiB EN/24KiB JA of packed ( about590B/doc ),
  without a duplicate packed FWD. Model/layout guards and a129-row mutation,
  repeated-ID, old-snapshot and checkpoint/reopen test pass; omitted LOW clearing
  fails actual returned scores/ranks. Private13-test gate passes. Construction:
  JOURNAL2026-10-16 "Standalone split stores preserve every row at near-identical
  allocated space"; `.agents-workspace/tmp/scaled12-standalone-layout-20261016/`
  and `.agents-workspace/tmp/scaled12-cooperative-retake3-20261016/`.
  This is a private copy-built format, not production integration or encode/build
  performance. A separate synthetic WAL-only recovery frame now passes18
  process cases (17 SIGKILL/one clean exit ), checkpoint sequence0 throughout.
  Six kills after observed0.9-17.5MB WAL growth recover exact old states; ACKed
  phases1/8 survive. All648 scalar/packed and7,776 split/packed ordered top-k
  checks plus complete code/LIVE/filter bit checks match. A faulty LOW writer
  is ACKed/killed, then the HEALTHY verifier fails after replay. Private14-test
  gate passes. This is132/2,179-row synthetic process-crash coverage, NOT power
  loss, replication/PITR or full-size churn. Construction: JOURNAL2026-10-16
  "Split-layout WAL recovery survives acknowledged and interrupted cross-shard
  writes"; `.agents-workspace/tmp/scaled12-split-recovery-20261016/`.
  Actual vector-to-store construction now also passes: refit both50,000-row
  models exactly, stream/encode ALL2,003,743 documents in bounded2,688-row tiles,
  reopen and match143,190 FWD/LIVE/ATTR prefixes against independent old stores,
  then pass2,304 full top100 checks on64 query vectors. Maximum tile operations
  are196 in each layout; no document floats persist. This closes construction
  CORRECTNESS, not performance: paired writes share encoding and have no quiet
  gates. A shared row-reversal fault passes both-layout checks but the independent
  persisted-input oracle fails; retain it. Private14-test gate passes. Fresh
  retake has22 timed/15 individually qualified cells out64, ONE EN batch16 forward
  group, no complete reverse/JA group. PROVISIONAL medians: packed2.829,
  merged1.772, buffered1.976, cooperative1.849 ms/query; no adoption verdict.
  Construction: JOURNAL2026-10-16 "Streaming vector ingest reproduces both full
  fixtures; shared permutation needs an input oracle";
  `.agents-workspace/tmp/scaled12-stream-ingest-20261016/` and
  `.agents-workspace/tmp/scaled12-cooperative-retake4-20261016/`.
  Full-size churn now passes on BOTH fresh1M-row pairs: per corpus131,040
  nonidentical overwrites,65,520 deletes,16,380 re-adds,42 repeated IDs in one
  batch. Six current/held/reopened views preserve all codes, dead-plane clearing
  and filters;6,912 complete ordered top100 checks match (32 distinct queries ).
  Bulk LOW set-image OR sabotage fails after reopen; private14-test gate passes.
  A narrowed batch16 three-arm timing retry fails both initial quiet selection
  gates and launches zero timings. Construction: JOURNAL2026-10-16 "Full-size
  split-layout churn preserves old snapshots and reopened ranks";
  `.agents-workspace/tmp/scaled12-large-churn-20261016/` and
  `.agents-workspace/tmp/scaled12-cooperative-focus-20261016/`.
  New ONE-worker batch16 frame qualifies all12 cells in BOTH complete arm
  orders/corpus (fixed CPU7, first32 queries each ): packed19.16-19.27,
  merged11.94-17.01, cooperative13.11-15.91 ms/query;1,536 full checks match.
  Both split arms beat packed in every group, but cooperative/merged winners
  flip with order on BOTH corpora. No cooperative adoption verdict; do not
  pool with the still-unqualified EIGHT-worker frame. Separate served pilot
  passes192 ordered top100 comparisons (only FOUR distinct query vectors )
  across both1M corpora, arena/inline, batches1/2, workers1/8, three filters.
  Traffic exposes whole-key cursor replay:8-worker HIGH walks populate4.5x
  the1-worker payload despite identical requested prefixes. Fine seed/refine
  also walk intervening LOW prefixes; bounded opens alone will not fix gaps.
  An existing-API mask A/B passes256 whole-mask checks and reduces full LIVE/
  ATTR reads from306 requests/~10MB responses to3/~128KB boundary bytes.
  These are traffic reductions, not served speed ratios. Held mask cursors
  are now integrated privately:196 top100 checks pass, including four REAL
  30-of-32 occupied-handle fallback controls; normal cells use no ordinal pages.
  Matched first-query/Tag/one-worker examples cut requests34%, TOTAL boundary
  response bytes only3.2% because HIGH/LOW dominates. Private16-test gate passes.
  The same Reader adds ZERO allocation growth over matched raw native lane
  reads at8->96 mask prefixes; two passes and buffer/returned-hit sabotages pass
  calibration. Review then catches optional cursors stealing future data slots.
  Final17-test, same-session-greeting policy permits masks only if ALL workers'
  data+mask handles fit: eight merged workers use scalar masks at16 slots and
  native at24; cooperative fits masks at16. Eight additional full top100 checks
  pass through both transports. This assumes an exclusive query snapshot;
  shared-session reservations, primary-data fallback and public errors remain
  integration work. It does not make eight workers fit the default four slots.
  One-pass LOW is now validated in TWO separate frozen workspaces:10,362
  full top100 checks for seed/refine versus all-retained one-pass, and5,589
  for the bounded one-pass frame, each across ALL799 EN/860 JA queries plus
  filters/controls. Separate-process pilots pass160 and240 comparisons but
  use only FOUR distinct vectors each. Response boundary bytes fall24.1-25.0%
  at one worker,8.7-9.1% at eight ( arena includes shared writes; inline does
  not double-count payload ). One-pass costs2.44-3.86x LOW dots; a local bound
  removes24-27% EN/41-44% JA but still scores more than seed/refine. Each
  private17-test gate and both targeted wrong-winner sabotages pass. A fresh
  four-arm one-core elapsed retake fails both CPU/disk selection gates and
  launches ZERO timings. No latency/adoption claim. The follow-up bounded
  LOW cache now COMBINES the properties:10,566 native ordered top100 checks
  pass over ALL queries/filters/controls; every batch matches seed/refine's
  LOW dot counts and fallback bits. All240 separate-process comparisons
  pass ( FOUR distinct vectors ); response traffic equals one-pass, retaining
  its24.1-25.0%/8.7-9.1% reductions at1/8 coarse workers. Max batch16 raw row
  payload2,457,600 B plus204,936 B plan, not RSS. Fixed192-row helper probe
  at8->96 prefixes: raw36->304/cache39->307 allocations, zero excess growth.
  Main18-test and separate2-test private gates pass; wrong-row and per-prefix
  allocation faults fail their oracles. Fresh elapsed retake again launches
  ZERO timings ( CPU preflights fail; disk passes ). The upstream access seam
  now has a working PRIVATE codec prototype: bounded lane windows and batched
  ascending target-prefix reads. Its23-test gate and108 ordered top100 checks
  pass over FOUR distinct vectors;24 whole-key payload/block controls match
  the earlier REAL inline server cells. At8 workers, windows remove70.0-70.1%
  of lane payload; targets remove79.4-79.7% total. At1 worker targets remove
  31.2-32.2%. LOW dot counts/fallback bits stay identical. These are ONE-PROCESS
  codec byte results, not socket timings or a shipped API. Both first-prefix
  loss and silently truncated Run sabotages fail the full-word oracle. The
  batch16 expansion now passes1,152 ordered top100 checks over64 distinct
  vectors with the SAME codec/kernels/oracles; its eight-worker target payload
  reduction is76.0-76.3%, not the small-batch79.4-79.7%. A separate fresh elapsed
  retake again launches ZERO cells ( CPU fails; disk passes ). A new streamed
  target helper then passes768 top100 checks on those64 vectors, with identical
  traffic/dots and retained plan-vector capacity102,400->512 B ( plus512 B
  caller scratch ). Its25-test gate and2-test helper allocation guard pass;
  zero excess growth and both calibrated faults hold. A separate fallible
  cached executor then passes30+2 private tests,768 normal top100 checks and
  three error/retry sabotages. It returns typed store failures and retries
  only expiry from an EMPTY whole-query state on a fresh snapshot;20 lowering-
  winner version changes and old-reader drop checks pass. Live-peer cutover,
  reservation/error integration and frame/client-wide allocations remain
  uncertified. Next:
  upstream protocol/version/limits design, real Session/server/official-client
  wiring with existing allocation budgets, separate-process integration, and
  qualified full opposite elapsed orders. Public format/errors/retries and
  concurrent-session integration remain. No change to server defaults or
  shipping Rust. Latest construction: JOURNAL2026-10-18 "Fallible cached queries
  restart only on expiry and discard the whole prior version";
  `.agents-workspace/tmp/scaled12-fallible-query-20261018/`.
  Earlier construction: JOURNAL2026-10-18 "Stream target batches
  from retained tasks instead of owning a second prefix plan";
  `.agents-workspace/tmp/scaled12-prefix-streamed-plan-20261018/`.
  Earlier construction: JOURNAL2026-10-18 "Batch16 prefix
  qualification reaches64 vectors; elapsed retake still fails quietness";
  `.agents-workspace/tmp/scaled12-prefix-batch-qualification-20261018/`.
  Earlier construction: JOURNAL2026-10-18 "Bounded lane windows
  and batched prefix reads remove replay in a codec prototype";
  `.agents-workspace/tmp/scaled12-prefix-wire-20261018/`. Earlier construction:
  JOURNAL2026-10-18
  "Retained LOW cache combines one-pass traffic with seed/refine dot counts";
  `.agents-workspace/tmp/scaled12-low-cache-20261018/`. Earlier construction:
  JOURNAL2026-10-18 "One LOW walk reduces served bytes, but loses seed/refine's
  strong arithmetic cutoff"; `.agents-workspace/tmp/scaled12-low-once-20261018/`
  and `.agents-workspace/tmp/scaled12-low-bound-20261018/`. Earlier construction:
  JOURNAL2026-10-17 "Held masks remove query paging; optional cursors must not
  starve data workers"; `.agents-workspace/tmp/scaled12-held-masks-20261017/`
  and `.agents-workspace/tmp/scaled12-mask-session-20261017/`.
  The earlier13-test served and1-test isolated mask workspaces also remain.
  Construction: JOURNAL2026-10-17 "Served split queries pass; whole-key cursors
  amplify traffic" and "A qualified single-worker split comparison; cooperative
  does not consistently win"; `.agents-workspace/tmp/scaled12-served-20261017/`,
  `.agents-workspace/tmp/scaled12-mask-traffic-20261017/` and
  `.agents-workspace/tmp/scaled12-cooperative-single-20261017/`.
  Eight-worker quiet elapsed, qualified build cost, cold/full served behavior
  and production integration remain before promotion.
  Construction: JOURNAL2026-10-16 "Cooperative frontier passes the full two-corpus
  query sweep; elapsed retake fails quiet gates";
  `.agents-workspace/tmp/scaled12-cooperative-full-20261016/`.
  Prefix/tail-energy feasibility is now NEGATIVE on a16-vector two-corpus
  pilot: even FINAL coarse-cutoff oracles omit at most15.8% of EN coarse MACs
  and0% of JA at64/128/192/256/320. Integer global centering lowers EN to4.4%
  and still0% JA. These are hypothetical arithmetic ceilings, not timing/bytes;
  no norm metadata was persisted. All864 complete ordered coarse top801 checks
  match; four tests/crate and equality fault calibration pass. Do NOT add suffix
  norms/early-exit branches on this evidence. Construction: JOURNAL2026-10-16
  "Oracle-cutoff prefix-energy bounds save too little coarse arithmetic";
  `.agents-workspace/tmp/scaled12-prefix-energy-20261016/` and
  `.agents-workspace/tmp/scaled12-centered-energy-20261016/`.
  Next qualify complete opposite timing orders; a different bound needs
  substantial two-corpus pruning first.
  Do not adopt a capacity or storage format on CPU counts. Earlier construction:
  JOURNAL2026-10-16 "Cooperative coarse selection is exact and bounded, but
  CPU savings remain small";
  `.agents-workspace/tmp/scaled12-frontier-cooperative-20261016/` and
  `.agents-workspace/tmp/scaled12-ja-retake2-20261016/`.
  Earlier construction:
  JOURNAL2026-10-16 "Full-query frontier validation; smaller budgets amplify
  fallback, active retry removes wasted dots";
  `.agents-workspace/tmp/scaled12-frontier-querysweep-20261016/`,
  `.agents-workspace/tmp/scaled12-frontier-budget-20261016/` and
  `.agents-workspace/tmp/scaled12-frontier-active-retry-20261016/`.
  Earlier artifacts:
  `.agents-workspace/tmp/scaled12-frontier-parallel-20261015/`;
  JOURNAL2026-10-15 "Parallel frontier fine passes preserve exactness;
  allocations bounded against reads, speed still provisional". Earlier artifacts:
  `.agents-workspace/tmp/scaled12-region-20261015/`,
  `.agents-workspace/tmp/scaled12-frontier-20261015/`,
  `.agents-workspace/tmp/scaled12-frontier-frozen-20261015/` and
  `.agents-workspace/tmp/scaled12-frontier-store-20261015/`;
  JOURNAL2026-10-15 "Region bounds reject too little; a bounded coarse frontier
  reduces exact fine work". Preserve exact hits, extend corpus/query and
  standalone format/build/update/cold/served frames, avoid N-query
  materialization and do not change the worker cap.
  Timing is still PROVISIONAL: one complete quiet three-arm group, reverse
  order only, gives packed12 168.79-170.81 versus split-pruned30.71-40.37
  ms/query over three32-query passes ( median ratio5.48x ); split-full226ms
  is slower than packed12. Of60 prospective cells only9 time and4 qualify;
  no case has both complete arm orders. Eight fresh quiet preflights also
  fail, so no retake timings launch. Retake both orders without pooling noisy
  cells. Add allocation guards, extend queries/corpora, and measure independent
  whole-index/build/update plus cold/served behavior before format selection.
  The high8 full scan remains O(N); fine-call reductions are not byte or speed
  reductions. Details: JOURNAL2026-10-15 "Persisted Scaled12 8+4 refinement is
  exact; timing remains provisional" and
  `.agents-workspace/tmp/scaled12-split-20261015/`.
  Source, proof, rejected4-bit arm and exact frames: JOURNAL2026-10-15
  "An exact progressive-precision filter removes most Scaled12 refinements";
  `.agents-workspace/tmp/scaled12-progressive-20261015/`.

  Scaled8 transfer was separately tried2026-10-18 with its OWN production
  model/codes/weights, HIGH4/LOW4 and HIGH6/LOW2, on full1M EN/e5 and JA/ruri.
  Both private studies pass1,368 full top100 comparisons over64 distinct
  queries each; final split-only fallback uses held HIGH+LOW, not packed8.
  At batch16/k100, HIGH4/LOW4 certifies0/192 at M800/3,200/12,800 and reads
  1.68-2.00x packed8 after fallback. HIGH6/LOW2 certifies192/192 at M12,800
  but reads99.7% of packed8; retained-query unions touch nearly all LOW chunks.
  Do not promote HIGH4/LOW4 or transfer Scaled12's read-saving claim to Scaled8.
  HIGH6 SIMD/elapsed remains unmeasured; keep the current Scaled8 format.
  Final private fmt/Clippy/five-test gate and three calibrated faults pass.
  These are native requested word images, not peer bytes or allocation/timing
  evidence. Construction: JOURNAL2026-10-18 "Scaled8 progressive bands are
  exact, but do not reproduce Scaled12's read savings";
  `.agents-workspace/tmp/scaled8-progressive-bands-20261018/`.

- [ ] **scaled-store-allocation-cost-study** ( 2026-10-14 ):
  The new reopened real-store allocation probe disproved whole-path constant
  allocation counts: persisted FWD reads allocate per prefix even for packed
  Bitmap rows. Matched held-lane controls explain the measured growth at
  dims17/tile16/k4/workers1/4; the standing guard bounds additional scorer
  overhead, not those upstream ownership costs. Profile their latency/heap
  contribution on a clean, compatible full-corpus frame before proposing an
  upstream borrowed-read or reusable-buffer change. Preserve snapshot/extent
  lifetime, checksum and actual Array/Run/Bitmap coverage. Do not weaken the
  existing allocation policy or claim total O(1) allocations from a passing
  differential guard. Any prescription still needs a working implementation
  and measured benefit. Construction:
  `.agents-workspace/tmp/todo-scaled-allocation-20261014/measurement-data.json`.
  The clean-44d44ee follow-up now attributes full-corpus FWD allocation counts:
  Scaled8 native and adapter payload walks both allocate 143,178 times over
  47,726 Bitmap chunks; adapter opening adds five allocations to native
  planning. Scaled12's 71,589 Bitmap chunks also incur verification-cache
  miss/promotion bookkeeping, so repeated walks range around 240k allocations.
  Small Array/Run/Bitmap controls and retained/released ownership ablations
  isolate a baseline copied integrity/header read, extent-owner Arc and Arrow
  wrapper Arc; the Run control adds a length read. Complete native/adapter
  masks match. These are allocation-call counts, not a latency attribution.
  Measure a safe fixed-size metadata-read improvement before considering
  ownership API changes; do not retain the entire FWD key or remove extent
  guards to reduce the count. Latency/heap-byte attribution and a measured
  working prescription remain open. Construction and counts:
  `.agents-workspace/tmp/store-read-attribution-20261014/COUNTS.json`;
  JOURNAL 2026-10-14 "Clean-source FWD allocation attribution".

- [ ] **residual-quality-frontier** ( 2026-10-06, before A3 format freeze ):
  The first qualified 1M EN e5 cross-engine suite found the exhaustive
  64-byte residual score at float-neighbor recall@10 0.688, MIRACL qrels@10
  0.875 and 45.76 ms per query with one worker. Qualified FAISS HNSW and
  IVFFlat cells, sqlite-vector quantize, and pgvector HNSW include settings
  that are both more accurate against float neighbors and faster. The
  production-code MIRACL sample diagnostic in JOURNAL found that rank-relevant
  decoded score error near the top results exceeds their true score gaps;
  exact norm and float reconstruction scoring did not recover the lost
  neighbors. This implicates the sign representation and its fitted decoder
  together rather than the norm code or an inexact scan, without proving a
  universal 64-byte ceiling. The
  former unscaled 12-bit control stored packed signed rows and ranked by
  exact integer dot without retaining floats. Its preliminary
  400-query codec study and persisted-index cross-check reached 0.993
  float-neighbor recall@10 at 576 code B/doc; the 1M-row build allocated
  864 B/doc and took about 373 ms/query at one worker or 115.5 ms at eight
  in exploratory warm runs. This establishes a historical quality control but not a
  competitive latency frontier. A persisted symmetric 8-bit row control
  reached 0.901 float recall@10, 662 allocated B/doc and exploratory p50
  139/69 ms at one/eight workers. Fit-set per-coordinate scaling raised the
  8-bit codec simulation to 0.984 recall at the same raw width; uniform 9-
  and 10-bit scaled simulations reached 0.993/0.996 at 432/480 raw B/doc.
  Mixed widths offered only a small further gain at equal mean width. The
  persisted scaled 8-bit row confirms 0.984 recall at 662 allocated B/doc;
  its exploratory warm p50 was 134/74 ms at one/eight workers. The embedded
  `Scaled8Index` and `Scaled12Index` now use a versioned integer scale model.
  The qualified 1M-row MIRACL rerun reached float-neighbor recall@10
  0.984/0.998 at 662/863 allocated B/doc, with one-worker p50 301/371 ms
  and eight-worker p50 72/123 ms. Scaled12 clears the accuracy bar against
  the tested approximate engines, but remains much slower; the eight-worker
  cells do not share the competitor worker budget. Use the one-worker haiiie
  cells against FAISS's one-OpenMP-thread per-query cells. A bounded
  64-query, eight-core batch pilot ( JOURNAL 2026-10-07 ) found that FAISS
  Flat gained from batching at eight OpenMP threads while haiiie's current
  same-snapshot batch did not; eight independent query scans were slower than
  eight row workers. The follow-up fused Scaled12 probe returned all 799
  complete top-100 results exactly and raised eight-core warm embedded
  throughput 3.58x by sharing FWD reads and packed-row decoding across
  16 queries ( JOURNAL 2026-10-07 ). The Scaled12 embedding layer now has
  the exact sixteen-query scorer, and embedded Python routes unfiltered
  multi-query searches with more than one worker to it. LIVE membership,
  declined cursors, snapshot read errors and incomplete worker ranges are
  handled; filtered calls keep the established row path. The Rust and Python
  oracles compare complete IDs and integer scores, including reopened
  deleted/re-added rows. The clean-pin 799-query production run measured
  27.818 -> 7.894 ms/query at batch sixteen with full result parity and
  eight workers; a paired first-64 warm search run measured 7.906-8.630
  ms/query versus FAISS Flat's 14.157-14.635 at equal eight-worker budget,
  with 0.996875 float-neighbor recall@10 ( JOURNAL 2026-10-07 ). The
  calibrated Scaled8/12 scorer-over-read allocation guards are now added
  ( JOURNAL 2026-10-14 ); upstream per-prefix ownership allocations remain
  separately tracked below. Report build and ingest separately; the
  frame-3 remeasure ( JOURNAL 2026-10-08 ) broadened the paired comparison
  to EN/JA x e5/ruri. The Scaled8 embedding layer
  now has an exact sixteen-query scorer too, and embedded Python routes full
  unfiltered tiles to it with multiple workers. The persisted 64-query probe
  matched every complete top-100 ID and score; its partial timing sweep is
  exploratory because worker cores were busy. A separate 262,144-row trial
  on harness-prepared MIRACL EN e5 vectors matched all 64 full top-100 lists
  and took 7.49-7.51 versus 15.42 ms/query at two workers, but lacked its own
  quiet-core gate. The first canonical full-corpus sweep used an older source
  snapshot without the Scaled8 tile and is an untiled control. The frame-3
  remeasure ( JOURNAL 2026-10-08 ) reran all four harness-prepared MIRACL
  corpora on the current source with clean yesno `9ed609f` and rustc 1.98.1:
  at eight workers and batch sixteen Scaled12 took 7.87-8.51 and Scaled8
  7.33-7.90 ms/query against FAISS Flat's 14.26-14.49 ( 1.68-1.95x ), with
  125 complete parity checks and no mismatches. A read-only 1,002,235-row trial with the
  current tile scorer matched all 64 full top-100 lists and took 28.53-28.54
  versus 67.36-67.73 ms/query in stable two-worker warm passes; one tiled
  pass rose to 41.25 ms under co-tenant load, and the trial had no quiet-edge
  gate. Full-corpus Scaled8 tile throughput is now
  qualified. Since 2026-10-14, full unfiltered Python tiles also reach the
  fused scorer at one worker when AArch64 has Scaled8 dotprod or Scaled12
  NEON; scalar-only CPUs retain the previous policy. The direct Rust Scaled8
  one-/two-worker and Scaled12 one-/two-/eight-worker SIMD comparisons are
  qualified. Public Python default-one-worker batch-sixteen A/B now qualifies
  both orders on the 1,002,235-row EN e5 frame: Scaled8 17.89-18.03x and
  Scaled12 7.11-7.46x over the earlier per-query caller dispatch, with complete
  score/ID parity. This is not a new cross-engine or recall comparison. Rerun
  the short-batch and tail-width sweep before changing the sixteen-query
  one-worker threshold: frame-3's five/six
  break-even estimate came from the earlier scalar tile. Measure candidate admission
  over the selected score. The packed-row scorer now decodes 8-bit
  bytes and 12-bit groups of sixteen; an exploratory paired persisted-index
  probe found about 2.2x lower one-worker query time than the former scalar
  decoder with identical top-100 scores. The qualified frame-3 rerun above
  closes that timing gap; single-request latency remains behind the tested
  approximate engines. An exploratory same-snapshot sweep found that four and
  eight workers overlap for scaled8 and four beat eight for scaled12, while
  zero-score traversal becomes slower as workers rise. The follow-up traced
  part of the cause to `KeyStream::next_chunk` holding one shard-store mutex
  through each FWD payload read: all FWD chunks share one key and shard.
  yesno `9ed609f` now publishes chunk and segment views without the
  per-chunk shard-store or segment-list locks and shares their metadata
  across key streams. Its twenty-reader one-key benchmark improved 2.78x
  over the preceding striped revision. The intermediate revisions failed
  haiiie's calibrated per-lane allocation budget, but `9ed609f` passes the
  guard and the clean full haiiie gate. %641's matched, quiet, rebuilt-fixture
  A/B found Scaled12 eight-worker split scoring 94.1 -> 27.9 ms and
  zero-scorer traversal 88.9 -> 20.9 ms, with complete top-100 parity.
  Production `threads(8)` still took 53.6 ms because its workers planned
  the entire FWD key instead of their assigned ranges. Bounding each
  worker's cursor brought a paired production probe from 44.3-46.1 ms to
  27.4-27.7 ms on the same yesno revision and fixture, also with exact hits.
  Keep the worker cap at eight until a qualified sweep above eight; the
  remaining 20 ms traversal floor at four to eight workers is unattributed.
  A read-only
  100-query EN e5 overlap-admission A/B on the persisted source-order Scaled8
  and Scaled12 indexes found Scaled12 float recall@10 0.935 at an exploratory
  60 ms total of routing, admission and scoring, or 0.987 at 128 ms, against
  1.000 at 171 ms exhaustive. The host was not quiet. Thus admission reduces
  serialized reads but this layout has not met the latency/accuracy bar. A
  paired direct borrowed-FWD scratch scorer returned identical top-100
  results and saved only about 1.2-1.3x over `Filter::Ids` scoring at the
  high-recall settings. Measure a cluster-ordered dense-ID layout before
  selecting a format. The
  release comparison must use the same 400 queries and report float-neighbor
  recall@10/@100, qrels@10/@100, latency, whole-index bytes, build and ingest
  phases, and worker budgets. Study no-retained-float code widths and score
  rules in scratch first, with exact stored-code top-k oracles; keep the
  existing 64-byte codec as a control. Then combine promising codes with
  measured bitmap admission and compare the resulting latency/accuracy
  frontier. Do not treat exhaustive 64-byte recall as a mathematical ceiling
  for an approximate candidate rule, or let a routing win stand in for a
  measured quality gain. A changed score/code requires a separately named
  index kind and an explicit exactness contract. Do not freeze A3's format
  until a qualified configuration meets the maintainer's accuracy-or-speed
  bar against the selected comparators.

- [ ] **approximate-residual-ivf-frontend** ( 2026-10-06 ): The 1M-row
  MIRACL workload motivates a separately named, opt-in `ResidualIVFIndex`.
  The actionable specification is JOURNAL's 2026-10-06 "Implementation
  roadmap for bitmap-driven residual ANN", which supersedes the earlier
  single-assignment implementation plan. First target: NAPP-inspired
  overlapping centroid membership and threshold admission; ordinary bitmap
  IVF is its control, factorized product cells its challenger. No measured
  winner or format is claimed. Preserve the exact residual API, one canonical
  64-byte row per document for the A1 control, one snapshot per search batch,
  transactional memberships and no per-document FP32 retention. A0 is
  recorded complete in JOURNAL on 2026-10-06; A1-A5 remain in dependency
  order. The original
  exploratory Faiss batch
  used 20 workers versus haiiie's one-worker scan; it is not a matched-resource
  latency baseline.

- [ ] **ann-set-execution-study** ( A1, in progress ): A bounded persisted
  pilot now reads posting and FWD blocks through YesnoStore after checkpoint
  and reopen, and checks candidate IDs and complete top-100 results against
  A0's scalar oracles on EN and JA samples. This is exploratory: both source
  trees are dirty, there is no quiet-host gate, and the pilot uses scratch
  membership keys and separate row/posting commits. It chooses no design or
  default. On persisted yesno sets,
  compare union admission, Boolean threshold state, existing bit-sliced
  counting as a control, and materialized versus factorized product cells.
  Calibrate routing on a bounded corpus, then validate shortlisted settings
  on full MIRACL EN/JA with the same codebooks and exact residual scorer.
  Measure complete candidate delivery, FWD reads, scoring, batch reuse,
  storage and mutation costs at matched recall and worker budgets. Select a
  design only after the recorded decision criteria pass; retain a negative
  result if none improves the relevant baseline. Separate warm transport/batch
  gains from file-page-cache-cold payload reads: record residency, server major
  faults, prefetch bytes/time and complete request latency. The 2026-10-06
  JOURNAL addendum "Cold payload warming is a separate batch-query axis"
  records the shifou control; its prior-read page mask is not a deployable plan.
  The 2026-10-06 cluster-order format A/B shows a warm unfiltered gain even
  with persisted dense ID maps. The qualified late-map/filter A/B and the
  served-peer warm batch cells are done ( JOURNAL 2026-10-06 "Format A/B
  follow-up cells" ); served-peer long-lived cold remains unmeasured because
  no reclaimable cgroup can hold yesnod on this host. A qualified fresh-open cold follow-up found a sparse-read
  reversal and a sequential-FWD control that returns the identical top-k.
  Held-open DONTNEED did not make the mapping cold, so long-lived cold behavior
  remains unmeasured. The reverse-map follow-up found that one long dense key
  is expensive for random point lookups; bounded keys and a full-ID hash
  bucket map were checked, including 300 exact full-search comparisons with
  sparse 64-bit IDs. The fixed 2,048-bucket probe first overflows at
  1,171,412 IDs in its deterministic stream. One-level split publication and
  100 metadata-only ID changes preserved snapshot consistency and exact
  results; batching those changes cut qualified commit wall time 8.8x.
  A full-document mutation stream ( 705 insert/update/delete/re-add ops,
  every document key in one batch ) drove one bucket through two split
  levels with snapshot and reopened oracle checks passing; 64-op grouping
  cut commit wall 18.9x. Resolve crash recovery and fair whole-index
  space/latency before selecting a persisted map layout.

- [ ] **ann-upstream-execution-contract** ( A2, after A1 ): Prepare a
  measured prescription only for generic operations the selected design
  needs: a threshold result stream and/or snapshot-bound peer expression
  lanes. Include working scratch code, independent differential tests,
  container-shape/allocation measurements and the current-API fallback.
  Cardinality-only JIT timings do not establish candidate-mask performance.
  If existing operations suffice, record that and close without requesting
  new machinery. Targeted prefetch, if independently justified, must resolve
  logical reads to versioned physical spans inside yesno; haiiie must not cache
  observed offsets. Upstream implementations and gate verdicts remain upstream.

- [ ] **ann-persistent-index-and-snapshot** ( A3, after A1, the quality frontier
  gate and any required A2 ):
  Add the explicit index-kind/version discriminator, immutable trained router,
  reserved membership and assignment records, and serialized atomic mutation
  ownership. Feed candidate blocks and user filters to the row scorer from
  the same snapshot. Preserve packed ingest, reject unsafe generic writers
  and compaction, and prove ordered mutation/reopen/interrupted-publication
  behavior on both test and embedded stores. Keep core's dependency budget.

- [ ] **ann-python-and-query-tiles** ( A4, after A3 ): Expose the separate
  trained-index lifecycle, explicit probing and overlap threshold, and an
  exhaustive method. Batch with one snapshot, bounded prepared-query tiles,
  shared membership/FWD reads and one worker budget; release the GIL during
  native work. The existing embedded exact residual batch now pins one
  snapshot ( JOURNAL, 2026-10-06 ); ANN tiles and read reuse remain open.
  Require partial-probe candidate-oracle equality, exhaustive
  parity, batch/single equality on a fixed version, calibrated allocation
  budgets, full Rust gate and CI-equivalent Python checks. Publish only
  measured defaults and clearly label routing approximation.

- [ ] **ann-served-and-replica** ( A5, after A4 and required upstream support ):
  Deliver the selected candidate execution through PeerStore and the named
  server API, including codebook identity/delivery, atomic document limits,
  snapshot expiry and bounded handles. Add separate-process leader/follower
  scenarios for catch-up, restart, updates and generation changes. Verify
  arena and inline results; run the workspace, Python and real-process E2E
  gates on a clean, upstream-verified pin. This package is not implied by
  completion of embedded Python support.

- [ ] **secure-sidecar-checkpoint-control** ( 2026-10-04 ): The peer Unix
  socket now commits bounded atomic batches, so a secure sidecar can update
  an existing index without Flight credentials. Fresh-index creation and
  follower catch-up now pass in the live unauthenticated evaluation profile;
  this does not establish secure-profile initialization. The control worker
  still cannot use the operator's client mTLS credentials, so explicit
  checkpoint requests are unavailable. The 2026-10-14 source audit also
  verifies an upstream prerequisite: PluginSpec has no credential Secret
  reference and mounts only the socket volume. The generated cluster-client
  identity has control-admin authority; do not grant it to arbitrary plugins
  implicitly. Upstream must define explicit scoped credential/admission
  wiring, then haiiie can consume CA/domain/identity and prove checkpoint,
  wrong-identity refusal, rotation and follower policy through real endpoints.
  Public haiiied auth/TLS remains a separate design decision.

- [ ] **external-replica-cluster-proof** ( 2026-10-04 ): The standalone
  follower chart renders and its configs pass `yesnod --check-config`. A local
  separate-process HTTP leader/follower smoke passed bootstrap, exact filtered
  reads, follower write rejection and catch-up. A live Kubernetes evaluation
  install also joined an external-replica chart to an operator-managed leader,
  served the replicated filtered result, and caught up a later write. This used
  explicit unauthenticated HTTP inside one local k3d cluster; it does not prove
  cross-cluster TLS authorization, Secret rotation, PVC recovery or upgrade
  replacement. An operator-generated leader currently does not authorize an
  arbitrary external replica certificate; that admission facility belongs
  upstream.

- [x] **served-peer-query-overhead** ( profiled 2026-10-05 ): P4 on clean
  yesno b712a03 and archived haiiie ed930ae code found 0 full-hit mismatches
  in 19,200 comparisons over separate-process arena/inline peer modes, Run
  and bitmap-heavy fixtures, D=64/256, natural/wide queries and one/eight
  threads. On the qualified D=256 natural run-shaped one-thread cells,
  embedded took 0.38-0.40 ms, arena 2.39-2.64 ms, and inline 1.72-1.89 ms.
  A fresh bitmap-heavy D=256 rerun passed both quiet gates in all eight cells
  and found zero full-hit mismatches. On natural one-thread queries, embedded
  took 0.40-0.48 ms, arena 2.95-3.25 ms and inline 3.79-4.90 ms; arena beat
  inline by about 1.3x. Wide 265-lane one-thread ranges overlapped at
  7.32-8.04 and 7.52-7.87 ms. The original P4 report excludes seven noisy
  cells; the later rerun supplies this arm. The former 5b and c2 frames are
  in the 2026-09-29/30 JOURNAL and must not be merged with P4. The 2026-10-05
  matched 1M-document D=256 follow-up used 16 blocks, identical query vectors,
  a separate yesnod process, and run-heavy versus bitmap-heavy fixtures. It
  found zero embedded/peer hit mismatches. At 265 lanes, bitmap-heavy wide
  peer Auto was about 3-4 ms slower than the run-heavy fixture even though
  embedded Auto was about 0.6 ms faster; four concurrent clients retained
  that direction. `/proc/*/smaps` sampling found 150.1 MiB summed arena PSS at
  the bitmap-heavy wide high-water versus 106.7 MiB for the run-heavy wide
  case. This attributes the observed extra peer cost to lane/container shape
  at the system level, but does not split it among conversion, copying, socket
  scheduling and scoring. Four-client throughput and the 20 Hz resident-memory
  sampler are recorded; an eight-client attempt hit the configured peer cap
  and is not a scaling result. No tuning is justified from this exploratory
  frame: the server binary was not verified against a clean pinned yesno
  checkout. The arena's 536,870,912-byte value is mapping capacity, not
  resident memory. P4 sources:
  `.agents-workspace/tmp/remeasure-20261003/REPORT-p4.md`; follow-up:
  `.agents-workspace/tmp/p4overhead-20261005/REPORT.md`.


- [x] **served-peer-packed-residual-ingest** ( 2026-09-29, completed 2026-10-05 ):
  The Flight peer negotiates yesno's `FEATURE_CONTAINER_PUT` and sends fresh
  aligned residual tiles as bounded additive container batches inside one
  atomic transaction. Clears, overwrites, other mutations, and servers without
  the feature retain ordered point writes; the socket `Apply` channel remains
  point-only. On the recorded yesno `52ab729` pin and 96,903 COCO residual
  rows, two quiet runs per arm measured Flight point writing at 8.239-8.727 s
  and packed writing at 0.116-0.199 s ( 95 tiles accepted, 0 declined ).
  Encoding and checkpoint remained separate. Every peer top-10 ID file matched
  the embedded baseline byte-for-byte. Construction and frame:
  `.agents-workspace/tmp/p3packed-20261005/REPORT.md`; original point-only
  baseline: `.agents-workspace/tmp/remeasure-20261003/REPORT-p3.md`.

Accuracy research note: the maintainer ruled out retained per-document floats.
The 2026-09-20 JOURNAL entry "Float-free decoder experiment: recall improves, bitmap
execution loses" records the completed standalone experiment and its construction.
Residual codes improve held-out COCO recall; rank training adds a small gain, while
the exact bitmap prototype loses to packed-code scanning. This does not establish
novelty or near-float accuracy at the tested high-dimensional storage budgets.
Production work remains unscheduled. A further study would need stronger optimized
quantization controls and a measured compressed-store execution win; learned
correction-bit selection and joint encoder/executor training remain untested.
The maintainer subsequently authorized a complete encoder/decoder redesign; the
JOURNAL entry "Encoder redesign is unconstrained by an installed format" proposes
sparse binary document codes and sparse small-integer query weights. A first
unsupervised fixed-activity COCO ablation is recorded in the 2026-09-22 JOURNAL:
2-bit query weights help, but the best tested sparse arm reaches only 20.02%
float-oracle recall@10, with a broad positive-score union. Every unfiltered
float top-10 neighbor was in that union, so ordering is the bottleneck. A
single-seed straight-through pairwise training follow-up ( 2026-09-22 JOURNAL )
raised recall on the small validation index but lost recall on the larger held-out
index, and increased positive candidates. A later size-matched, document-disjoint
validation check also failed to show a test gain. A 4,096-fit-query listwise
follow-up ( 2026-09-22 JOURNAL ) rejected every trained checkpoint on its larger
validation index, including an exploratory popularity-penalty arm and a
query-only ablation. An oracle-guided per-query search on 64 labeled queries
found 56.41% recall with the same fixed document codes and at most 32 integer
query weights, versus 23.91% for the shared query encoder on that exact slice.
Those labels also selected the weights, so this is a capacity witness, not a
serving result. The 2026-09-23 fit-only distillation and cross-index controls
resolved that witness: none of 31 learned linear query encoders beat the initial
encoder on validation, and oracle weights that doubled recall on the document
half which selected them produced no gain on a disjoint document half for the
same queries. Arbitrary per-query weight distillation is therefore not the next
experiment. The 2026-09-23 grouped categorical control supplies stable shared
features and exact eight-bit bitmap weights: its 64-byte full table reaches 70.43%
test recall, while a 32-category truncation reaches 57.66%. The existing 72-byte
residual decoder remains stronger at 76.66%. On the unfiltered 44,356-document
frame, yesno's fused persisted eight-plane evaluation takes 5.66-5.86 ms for the
truncated table and 26.20-26.42 ms for the full table, versus 1.26-1.27 ms for a
packed-code scan; the one-view fixture plus shared codebook occupies about 155.8
allocated bytes per document. The upstream checkout was dirty and unproven, so
these figures apply only to its fingerprinted state. The 2026-09-23 filtered and
bit-sliced follow-up rejects both remaining bitmap execution paths. Owner-targeted
persisted scoring takes 0.206-0.210 ms for 694 admitted documents versus
0.0183-0.0191 ms for packed gather. A matched 64-byte bit-sliced code performs
exact full-index top-k in 3.99-4.00 ms versus 2.10-2.12 ms packed and loses more
under scattered filters. Its smaller 16-category alphabet reaches 68.44% recall,
below both the 70.43% categorical control and 76.66% residual control. Do not ask
upstream for a materializing bitmap-integer JIT from this evidence. The subsequent
structured-code study rejects the pure norm-free route: the best 64-byte OPQ arm
reaches 72.54%. Rate-sharing the same 64 bytes between 500 residual signs and a
12-bit integer reciprocal norm reaches 76.15% on seed 7 and averages 76.42% across
three fixed encoder seeds, versus 76.76% for 512 signs plus a uint64 norm at 72
bytes. The three-seed paired difference is -0.35 points with a conditional
[-0.58, -0.10] point bootstrap interval. This is a new accuracy/bytes control, not parity.
An exact yesno decomposition uses 27 two's-complement intersection-count planes on the
selected model. It allocates 9,580,896 bytes of dense count vectors at 44,356
documents and makes fourteen payload passes. Adding the 12 exact norm planes
through the current API allocates 13,839,072 bytes and makes twenty passes.
Measured unfiltered complete top-10 takes 2.65-2.94 ms for resident packed
scoring, 3.93-3.97 ms for reopened persisted borrowed-row scoring, and
12.44-12.57 ms for the 39-plane score path. Sparse candidates widen the gap, so
count decomposition is only an exact oracle. The existing borrowed bitmap-row
surface is the useful persisted complement: it makes one pass over owner chunks,
returns no dense vectors and is only 1.35-1.49 times slower than resident packed
scoring unfiltered, but it does not beat the resident control and scattered
candidates expose whole-chunk amplification. No new fused weighted-top-k
terminal is prescribed for the embedded path; it would move the same loop
without a demonstrated gain. The frozen 64-byte codec has now passed its
new-split confirmation: three encoders retrained on a new same-size document
split average 76.31% test recall@10 versus 76.71% for the 72-byte control, with
all 1,024 new evaluation queries excluded from codec selection. This closes the
accuracy research gate. The production codec component is now built: it persists
the 500-sign decoder and norm quantizer under a content-derived model identity,
encodes the 64-byte boundary, rejects unbounded integer models, prepares exact
integer queries, and matches a separate scalar oracle. Core index metadata can
bind that identity and preserves it across reopen. The filter-aware embedded scan
is now integrated: core owns admission, borrowed row traversal, retry isolation and
exact integer top-k, while the prepared residual query supplies the row math after
checking the model identity. gRPC now loads that bound model, encodes float
documents without retaining them, exposes exact residual queries and refuses
ambiguous or binary interpretation of model-bound rows. The residual scan now
uses an exact shared-snapshot parallel path for unfiltered indexes at the measured
32,768-live-row crossover, capped at the measured eight-worker width; selective
queries stay serial. The supported native offline fitter now reproduces that construction with an
explicit seed and source fingerprint; its held-out validation is recorded in the
2026-09-23 JOURNAL entry. The incompatible SimHash plus retained-float rerank
surface has been removed; residual ingest is the sole float-to-code product path.
The 2026-09-21 expression-math prescription is delivered under
`../yesnodb/.agents-workspace/tmp/haiiie-expression-math-prescription-20260921/`.
It measures nested-map normalization and native/selective exact count kernels
against upstream's fused evaluator. Upstream integration and sparse-code accuracy
remain separate follow-ups; the new JOURNAL entry records the measurement frame.

### Storage-layout follow-up

- [x] **dense-forward-read-profile** ( resolved 2026-10-05, no production change ): on a 1,048,576-document D=256 binary
  fixture, a 2026-09-24 peer probe measured forced DenseScan at 16.98 ms,
  resident popcount at 2.55 ms and forced Inverted at 4.15 ms. A 2026-09-27
  quiet-window probe on the same fixture measured upstream
  `view_fold(interleaved(256), Any)` at 2.57 ms over resident FWD plus
  0.77 ms to load it, against DenseScan at 17.05-17.26 ms and Inverted at
  4.12-4.25 ms. Fold and top-k do different computations, so this is a lead,
  not a speedup estimate. Attribute elapsed time separately to cursor open,
  LIVE/admission, FWD chunk reads and borrowed-row extraction, masked
  popcount, per-block ranking and final top-k on the exact same corpus.
  The first same-fixture profile found 0.12 ms to open FWD, 1.04-1.14 ms
  for borrowed FWD chunk visits, 2.51-2.60 ms for borrowed row popcount,
  0.60 ms for LIVE admission, and 14.8-15.3 ms to construct/select each
  block's hits. A reused exact heap through k=128 now cuts the full forced
  DenseScan from 19.1-19.5 to 12.5-13.4 ms at k=10. Profile the remaining
  gap with exact admission and scoring together. The new tiled inverted
  accumulator changes the default-path baseline to 2.96-3.00 ms on this
  fixture. The 2026-10-03 quiet-host GloVe D=256 sweep ( yesno b712a03,
  haiiie ed930ae code, 1,048,576 documents, 200 Hamming top-10 queries
  with 114-157 set bits of 256 ) found the Gather/Inverted crossover between
  1 in 8 and 1 in 12, while old Auto switched after 1 in 24; at 1 in 24,
  Auto took 2.296 ms versus Gather's 1.643 ms. The wide-query multiplier is
  now 11, selecting Gather at 1 in 12 while retaining Inverted at 1 in 8.
  A qualified 2026-10-05 quiet-host 40-query width/density rerun compared
  forced paths across factors 1, 2, 4 and 8: all 14 fine cells passed CPU and
  disk gates with zero hit mismatches. It supports four coarse regimes:
  11 above ratio 0.40, 256 above 0.20, 512 above 0.10 and 640 below.
  The middle and thin changes select the measured winner at strides 256/384/512
  for 30-40-bit queries and 512/768 for 15-20-bit queries; the remaining
  middle regime retains 256. The JOURNAL records the construction, timings
  and limits. A qualified paired 200-query retake at one in 24 measured old
  wide Auto at 2.212-2.487 ms and new wide Auto at 1.647-1.671 ms, matching
  forced Gather within 0.2%. The remaining work is to attribute the forward
  scorer's cost and re-profile other widths and corpora before considering
  DIM removal. A 2026-10-05 exact-admission-plus-score profile on the reopened
  67,108,864-row D=256 balanced fixture now compares a borrowed-lane forward
  loop against production DenseScan and Gather. Its full scan attributes about
  287 ms to FWD read/setup, 370 ms to borrowed-row mask/score work and 512 ms
  to exact per-block ranking; LIVE reads take under 1 ms. At one in 1,024,
  the loop skips 196,608 empty FWD chunks and takes 116.6 ms, versus Gather at
  100.1 ms and forced DenseScan at 181.0 ms. Every full hit vector matched the
  forced production paths, and this exact seed-17 query is also in the 20-query
  full-oracle scale check. This closes the missing combined-admission-and-score
  profile, but only at D=256 on synthetic balanced data. A second D=64 profile
  on a persisted synthetic run-heavy fixture now checks the complete result
  against an independent scalar oracle and both production paths: DenseScan
  median 8.93 ms, Gather 8.70 ms. The reconstructed forward loop took 12.58 ms,
  with 9.09 ms spent in its own per-block selection on the sampled pass; that
  cost does not describe production ranking. A real GloVe D=256 profile now
  checks the complete reconstructed borrowed-lane result against production
  DenseScan and a scalar oracle on five queries. Median attribution was 1.24 ms
  FWD read/extraction, 9.27 ms masked scoring, 7.94 ms reconstructed block
  selection, and 0.13 ms lane open plus LIVE and final top-k; production
  DenseScan median was 15.44 ms. This closes the non-synthetic D=256 profile
  gap without claiming the reconstructed phases sum to production cost or
  changing the scorer. No DIM-removal change is justified by the profile.
  Full construction and limits:
  `.agents-workspace/tmp/fwd-real-20261005/REPORT.md`.
  Earlier width/component frames: `.agents-workspace/tmp/fwd-d64-20261005/REPORT.md`
  and `.agents-workspace/tmp/fwd67-20261005/REPORT.md`.

- [x] **parallel-tiled-scaling** ( resolved 2026-10-05, no production change ): on a 1,048,576-document D=256 persisted
  binary fixture, a 20-query eight-worker profile found no stable tiled win
  over CSA. The median critical worker spent 1.40 ms in tiled lane reads and
  accumulation versus 0.99 ms with CSA; per-worker cursor open, top-k and
  final merge did not explain the gap. Work stealing assigned one to four of
  the 16 blocks to a worker. Before changing scheduling or splitting blocks,
  distinguish uneven work from concurrent memory contention using matched
  block assignments and a quiet-host rebaseline. A same-fixture open-only
  comparison now measures about 0.32 ms serial/staggered versus 0.62 ms for
  eight concurrent workers; separate snapshots and a faster allocator do not
  remove the concurrent cost. Upstream holds a per-shard store mutex across
  each key's index range scan, so lock convoy is a lead. A counterbalanced
  shared-snapshot probe now compares same versus per-worker-rotated lane order
  across 100 samples: group wall median fell from 610.9 to 571.2 us and worker
  median from 344.3 to 308.8 us; 17 of 20 query medians improved. This is an
  open-only lead, not a full-query win, because the tiled accumulator expects
  lane order to match query dimensions. Prove an end-to-end gain before
  rotating keys locally; hold any upstream batched-open prescription until an
  implementation and benchmark exist. A matched-block follow-up assigned exactly two blocks to each of
  eight workers, both contiguously and strided: query medians were 1.57-1.62 ms
  for Tiled and 1.42 ms for CSA, with exact merged results. Per-worker times
  still rose about 2.5-3.5x under concurrency in both layouts. This rules out
  unequal block counts as the explanation but does not isolate the contested
  full-query cost; each worker opened a separate snapshot, unlike production.
  A scratch full-query prototype then shared one snapshot, mirrored the Tiled
  arithmetic, rotated only equal-weight DIM lanes and preserved Z order. A
  follow-up used the production `slice::top_k` descent after reconstructing
  its input planes. All five full hit vectors matched production Tiled, but
  same-order median was 6.949 ms versus 6.924 ms rotated ( 0.4% ); median
  slowest-worker time was 6.673 versus 6.627 ms. The scratch path still
  materializes counts and reconstructs bit planes, so this is not a production
  latency claim. Combined with the counterbalanced open-only result ( 610.9
  versus 571.2 us, 17/20 queries ), this does not establish a useful query
  gain. No scheduler or lane-order change is justified. The profile is closed
  without a production change; the per-shard store-mutex lead remains upstream
  context, not a pending haiiie action. Full frames and limits:
  `.agents-workspace/tmp/parallel-fixed-20261005/REPORT.md`.
  The 2026-09-28 JOURNAL entry gives the earlier frames; the 2026-10-05
  matched-block construction and limits are in
  `.agents-workspace/tmp/parallel-fixed-20261005/REPORT.md`.

- [x] **split-forward-shard-profile** ( measured, no persisted format change ): yesnodb invariant I7 shards by key, so
  the single FWD key cannot spread across shards. A peer measured the largest
  of 32 shards holding 49.8% of bytes for a 1M-document D=256 binary index
  and 95.4% for a 96,903-document residual index. Evaluate fixed FWD key
  counts on the same corpora: 8, 32, 64 and 128 randomly placed keys occupy
  about 7.2, 20.4, 27.8 and 31.5 of 32 shards in expectation. Measure
  ingest, selective and full scans, shard byte distribution, stream-open cost
  and exact reopened results before choosing a layout. Key routing depends
  on the storage manifest; do not hard-code a current shard map.
  A `chunk % k` split would reuse FWD(0) and silently read only a subset
  of an old single-key index. Require a layout-version bump or a disjoint
  new kind, plus a reopen refusal regression, before changing routing.
  Splitting LIVE by document block is a separate candidate after FWD measurement.
  An additional persisted-data probe ( 2026-10-05 ) used the retained 67M
  binary index. It copied FWD containers into scratch one-key and 32-key
  databases, checkpointed, reopened, and verified all 262,144 containers
  exactly. Under quiet gates, split32's raw serial container traversal was
  2.65x faster over all chunks and 4.03x over every fourth chunk; stream-open
  medians were similar. Physical `.yno` allocation stayed about 2.164 GB total,
  while the largest shard fell from 99.99% of it to 9.37%. The bulk copy took
  14.2 s / 94.1 s respectively, not point-ingest timings. This is synthetic
  67M data, not the required GloVe/residual pair, and raw stream reads do not
  include exact search scoring. Keep the layout undecided until point ingest,
  selective/full search and versioned reopen behavior are tested. Full frame:
  `.agents-workspace/tmp/fwd-copy-20261005/REPORT.md`.
  A 2026-10-05 manifest-routing simulation against a fresh 32-shard map
  confirms that consecutive keys in a disjoint experimental kind occupy
  1/8/20/27/32 shards for k=1/8/32/64/128. For 4,096 simulated D=256 FWD
  chunks assigned by `chunk % k`, k=32 leaves 12 shards empty and ranges from
  128 to 384 chunks per occupied shard; k=128 reaches all shards but ranges
  from 32 to 320 chunks. This is exact placement for that selected key range,
  not bytes or a production benchmark. Real GloVe D=256 and COCO residual
  point-write/reopen studies now compare k=8/32/64/128. They show much lower
  largest-shard shares (GloVe 49.6% single to 6.1-8.6%; COCO 95.1% to
  7.2-12.2%), slower point ingest in the cleaner pairs, no reliable full-query
  gain, and higher isolated lane-open cost as k grows. Some ingest arms were
  order-confounded and are explicitly not interpreted. No performance case
  supports changing the persisted format; keep single-key FWD. Any future
  proposal driven by operational shard limits still requires a versioned
  format and legacy-index refusal test. Full frame and limits:
  `.agents-workspace/tmp/fwd-real-20261005/REPORT.md`.
  The following read-only `SetStore` prototype routed logical FWD blocks to
  those copied keys and compared full hits against an independent scalar
  oracle for 20 queries under All and 1-in-1,024 filters, plus a forced full
  DenseScan. On the same 67M synthetic corpus, filtered Auto median was
  97.7 ms/query with one key and 39.4 ms with 32; forced DenseScan was
  1,008 ms and 889 ms. Unfiltered Auto stayed effectively unchanged at
  153.4/152.9 ms. The adapter composed two immutable snapshots and cannot be a
  mutable production store. This advances the scoring-path profile but does
  not choose the format. Full frame:
  `.agents-workspace/tmp/fwd-search-20261005/REPORT.md`.

  A separate 1M point-write prototype then routed FWD puts into 32 keys in
  one database batch, checkpointed, reopened, and matched scalar-oracle hits
  for 10 queries under All and Term(2). On this synthetic Balanced D=256
  corpus, split32 reduced the largest shard's physical allocation from 49.63%
  to 6.31%, but ingest rose from 34.145 s to 39.875 s ( 16.8% ); All search
  rose 1.9% and Term(2) rose 7.5%. This conflicts with the 67M read-only gains
  and shows a size-dependent tradeoff, not a layout win. The measurements
  used a dirty, unpinned yesno tree and do not satisfy the requested GloVe and
  residual corpus frame. Keep the format undecided. Full frame:
  `.agents-workspace/tmp/fwd-point-20261005/REPORT.md`.
  A pinned rerun against clean yesno `52ab729` repeated the same 1M synthetic
  point layout with exact reopened-oracle results. The quiet-gated search cells
  were 2.821/2.930 ms All and 0.391/0.405 ms Term(2) (single/split32); the
  largest shard remained 49.63%/6.31%. Point ingest was 35.023/38.890 s, but
  its interval was not independently host-gated, so treat those as observations,
  not qualified throughput. This verifies the result's compatibility with the
  pin but still lacks the requested corpus pair and migration/version refusal.
  Full frame: `.agents-workspace/tmp/fwd-point-pinned-20261005/REPORT.md`.

### Ingestion performance after the FAISS comparison

The 2026-09-23 JOURNAL entries "Ingestion plan after the FAISS comparison"
and "First encoder optimization" give the construction, priorities, measurements
and remaining acceptance gates.

- [x] **residual-encode-first-pass**: reconstruct decoder norms with contiguous
  exact integer accumulation; encode bounded gRPC chunks in parallel and apply
  mutations through one ordered writer. The full COCO-model encoder check matched
  all 96,903 old 64-byte codes; the journal records timings and the test frame.
- [x] **residual-forward-only-storage**: model-bound residual indexes now persist
  FWD, LIVE, ATTR and META without DIM, ZPLANE or STAT. Durable churn and
  compaction tests cover the layout; core binary search refuses it. The
  2026-09-23 JOURNAL entry records the same-corpus writer and disk measurements.
- [x] **bulk-packed-chunk-ingest**: fresh aligned residual tiles use native
  chunk patches, with the ordered point writer retained for all other mutations.
  Byte-exact reopened-row, WAL-only recovery, churn, loopback gRPC and
  matched-commit controls are recorded in the 2026-09-24 JOURNAL entries.
  Upstream `f7f9daf` passed its SHA-stamped four gates; haiiie's boxed `Op`
  and the SHA-pinned point/packed rebaseline closed the local width regression.

### Production blockers -- fixed 2026-09-14

Instrument at `.agents-workspace/tmp/prodcheck`. These were found by asking
"what would stop this being deployed" after M8, which is later than it should have been
asked -- eight milestones of correctness work never measured ingest at all.

- [x] **ingest-is-o-of-dims-per-document** -- fixed. `Writer::put` clears the old state
  unconditionally -- `dims` removes for the posting lists, `row_bits` removes for the
  forward row -- so a **fresh** insert pays `O(D)` for clearing nothing. Measured **784
  batch operations per document at D=256**, of which roughly 521 are that clearing.
  The fix is cheap and safe: consult the live set and skip the clear path for an id that
  is not present. Expect ~3x fewer operations, and `O(|x|)` rather than `O(D)`, which is
  the right complexity.

- [x] **ingest-accumulates-one-unbounded-batch** -- fixed for the service. an ingest stream builds a single
  in-memory batch, chosen deliberately so a document's code and liveness commit
  atomically. Measured **~3 GiB for 262 144 documents** and a **101 s** commit; ten
  million documents exhausts memory before finishing. **2 500 docs/s** end to end.
  The atomicity that motivated it is per document, not per stream, so chunked commits
  would keep the property that matters. Needs a decision on what a partially-ingested
  stream means to a reader, which is why it is not a one-line change.

- [x] **filter-selectivity-does-not-reduce-work** -- fixed. Originally measured at
  262 144 documents, D=256:

  ```text
  filter         inverted   forward   admitted
  none             1.67 ms   158 ms     262 144
  1 in 100         1.63 ms    88 ms       2 622
  1 in 10 000      1.55 ms   2.76 ms         27
  ```

  Three separate faults. **The inverted path is flat in selectivity by construction** --
  it reads every query dimension's posting list for any block holding one admitted
  document. **The forward path materializes the entire forward index per query**: it
  calls a whole-key load per forward block and caches by block, so a scan touches all
  1 024 of them and allocates hundreds of megabytes. It should use the same targeted
  block read the inverted path was given at M3 and never got. **And the planner picks
  inverted unconditionally**, so the path that would win at high selectivity is never
  chosen. Fixing the forward read is the prerequisite for the planner mattering.

  All three fixed. The forward path takes a targeted block read ( 88 ms to 1.64 ms at
  1 in 100 ), and `Auto` now chooses per block from a measured crossing at **1 in 256**.

  **The first crossing constant was 1 in 16 and was wrong**, taken from a forward path
  that was reading only its first block -- so it scanned a fraction of the documents and
  looked far faster than it is. The benchmark could not see that; a test asserting the
  two forced paths agree could, and did. A constant derived from a measurement taken
  through a defect is worse than no constant, because it carries the authority of a
  number.

### Production limits that remain

- [x] **ingest-order-was-the-ceiling** -- fixed. **37 400 documents/second**, commit
  6.3 s for 262 144 documents, against 7 200/s and 35 s before. `Batch::group_by_key`
  stable-sorts by key before commit.

  The intended fix was columnar accumulation over `WriteBatch::merge_set`, and
  **measuring first showed that premise was false**: merge_set is 598 ms against
  531 ms for 8.4 M dense inserts, a 1.1x that would not have paid for the rewrite.
  Upstream's own doc says why -- it folds onto the ordinary insert path, so it is an
  atomicity fix rather than a bulk-write one.

  The real cause was **insertion order**. The same 8.4 M inserts over 256 keys cost
  554 ms key-major and 7 712 ms document-major -- **14x for the order alone**. Ingest
  is document-major by nature, so it was paying that throughout. Reported upstream,
  because every yesnodb operation is scoped to a single key and ops on different keys
  commute, so the same sort inside `WriteBatch::commit` would give every caller the
  win rather than only the callers who know to ask for it. **Upstream reproduced it
  independently and shipped the fix the same day** ( 22.2x on their fixture; cause was
  `plan_ops` coalescing only consecutive same-key runs, so document-major flushed once
  per operation ).

- [x] **our-pre-sort-is-not-redundant-with-theirs** -- checked rather than assumed, **twice**.
  Going to delete `group_by_key` now that upstream sorts in `commit`, measured first:
  **5.5 s commit with it against 16.4 s without**, both fixes present, 2.8x. Both runs
  perform exactly one sort -- ours makes their `keys_ascending` flag skip theirs.
  **That inference was wrong and is disproven.** Upstream tested moving the sort ahead
  of bucketing: better at 4 shards, worse at 16, correctly not taken. And the
  discriminating experiment they suggested settles it -- at haiiie's shape ( 67 M
  operations, ~1 300 keys ), three runs per arm:

  ```text
  shards   push ( our loop )                commit ( theirs )
       1   1204-1386 vs 1323-1539 ms        8075-8495 vs 2008-2142 ms   4.0x
       8   1219-1601 vs 1372-1504 ms        7955-8311 vs 2171-2247 ms   3.6x
  ```

  Push ranges **overlap** in both: our translation loop is order-insensitive, so the
  residual is entirely inside `commit`. And it is 4.0x at **one shard**, where bucketing
  structurally cannot scatter -- so bucketing was never the cause.

  What the numbers do say is that the residual scales with batch size rather than shard
  count: upstream measured 1.50x at one shard on a 2 M-operation fixture and this is
  4.0x at one shard on 67 M. Reported with the inference that their in-`commit` sort is
  over `Vec<&Op>`, so every comparison is a pointer deref -- the same effect as the
  12% they measured for an `is_sorted_by_key` scan at 2 M, at 30x the scale.

- [x] **a-replacement-now-writes-only-the-difference** ( 2026-09-16 ): `Writer::put` on an
  id the store already holds reads the stored row back and emits operations only for bits
  that changed. The comment it replaces said the old code "is not known without reading it
  back, so clearing cannot be narrowed" -- correct in its first clause and a non-sequitur
  in its second. Reading it back costs one block read per `rows_per_block` documents.

  Worst-case reader stall under a concurrent writer, 262 144 documents, checkpoints
  deferred so none run, 40 000 rows in every arm:

  ```text
  batch    before   same code   changed
    500   27.17ms      2.43ms    7.78ms
   5000  121.97ms      5.09ms   24.15ms
  20000  485.96ms      8.97ms   95.05ms
  ```

  **Quote the `changed` column: about 5x.** The `same code` column is the idempotent
  re-put -- the documented stream-resume path -- where the difference is empty by
  construction and the gain is 24x to 54x. Every pre-change arm was measured that way
  without anyone noticing, which would have made the headline an order of magnitude too
  good. A realistic update still costs about twice a fresh insert, and that part is
  irreducible: changing a bit means both clearing and setting it.

  Within-batch re-puts keep clearing blindly, because their old row exists only in the
  batch and no snapshot can see it. Correctness first, and the case is rare.

  **That fallback was wrong, and had never once run.** 2026-09-16: both guards deciding
  whether an id was written in this batch held **one block** and were replaced when a
  `put` reached another. Ascending ingest never revisits a block, so nothing in the suite
  drove either. An update batch keyed by arbitrary ids does, and the API permits it:
  `put(0, a); put(70_000, b); put(0, c)` left doc 0 holding `a | c` -- weight 6 where the
  last code has 3, and every search then answering correctly from a row that was never
  stored. Two independent instances, one in the batch-written set and one in the
  live-block cache behind `is_present`, plus a third defect found while fixing them: the
  cache patch discarded the block id and wrote the offset into whichever block was
  cached.

  Fixed by making the batch-written record a set of ids rather than one block's mask,
  cleared at `flush_if_large` because a committed prefix is genuinely in the store by
  then. `reput.rs` pins it: two targeted regressions and one randomized arm over three
  blocks with deliberate repeats, checked against last-write-wins. Sabotage-verified --
  reverting either fix is caught, and the randomized arm catches both on its own.

  **Why it is 5x and not 2x, measured 2026-09-16 after upstream asked.** The entry above
  reports a speedup and no operation count, so the two could not be compared. Counting
  them on the *exact* pairing the `changed` arm uses -- a code from `BASE / 3` away in
  the same corpus, `Shape::Balanced`, D=256, density exactly 0.500 -- blind clearing
  emits 256.0 operations per put and diffing emits 128.0 plus 4.00 z-plane moves, an
  op-count reduction of **1.94x**. So roughly 2.6x of the measured 5x is *not* bought by
  emitting fewer operations.

  yesno-7c supplies the mechanism and it is the one above: a commit's cost tracks rows
  touched rather than work done, because every unit pays a tree descent under the
  exclusive lock. Removing a unit therefore saves a descent, not a bit-flip. Their
  inference arrived before either side had the op count; this is it confirmed rather
  than assumed, and it is the better reading of our own number.

- [x] **latency-is-super-linear-in-the-corpus** -- **mostly not, and the curve that said
  so was measuring two defects.** It was `N^1.18` ( 1.6 / 7.9 / 19 ms at 262 144 / 1 M /
  2 M ). After the run-container fill and the held-open cursors it is **`N^1.07`**
  ( 0.9 / 3.9 / 8.2 ms ), which is close enough to linear that the remaining curvature
  is not worth a hypothesis. The 10 M extrapolation moves from ~130 ms to ~44 ms and is
  still an extrapolation -- see `nothing-measured-above-2-million`.

  Worth keeping: the super-linearity was read as evidence for a cache/bandwidth story,
  and it was two fixable defects in the read path. A curve is not a mechanism.
- [x] **nothing-measured-above-2-million** -- measured to **16 777 216**, six points over
  a 64x range, and the extrapolation held for once:

  ```text
   documents   ingest/s   serial ms   8 threads   1 in 1024
     262 144     31 882    0.9          0.8         0.3
   1 048 576     32 373    4.0          2.0-2.1     1.1-1.2
   2 097 152     32 125    8.2-8.3      3.9-4.0     2.3-2.4
   4 194 304     32 871   16.9-17.1     6.6-7.3     4.6-4.7
   8 388 608     32 478   34.9-35.3    12.8-14.6   10.2-10.3
  16 777 216     33 939   72.8-73.5    24.6-25.2   24.4-24.5
  ```

  Least squares on log-log: `latency = 1.479e-6 * N^1.066`, worst residual **3.3%**. The
  README's 43 ms at ten million is the fit's own number rather than a linear guess, and
  **ingest is flat at ~32 000 docs/s to sixteen million** -- no knee anywhere in the
  range.

  Two things the extra points show that three could not. Parallel speedup **improves**
  with corpus size ( 2.1x at two million, 2.9x at sixteen ), because thread startup is
  fixed against a per-block gain and there are more blocks to go round. And the filtered
  column scales slightly *worse* than the unfiltered one -- a 1-in-1024 filter is 3.0x
  cheaper at 262 144 and 3.0x at sixteen million, but 3.4x at eight, which is the forward
  path's own curve showing through and is not yet explained.

- [x] **nothing-measured-above-16-million** -- **checked at 33 554 432 on 2026-09-19, and
  the extrapolation held.** Two prior extrapolations from this table were contradicted by
  later measurement; this is the third and the first to survive.

  ```text
   documents   ingest/s   serial ms    8 threads   1 in 1024
   2 097 152     24 510   9.1-10.3     4.6-6.6     2.3-2.4     <- control
  33 554 432     28 936   161.5-166.7  63.8-91.6   83.6-86.1
  ```

  **The control is what makes the new row readable.** The machine was 1.20x slower that
  day than when the six-point table was taken ( 9.7 ms against the fit's 8.1 at two
  million ), so the like-for-like prediction at 33 million is **186 ms**, not the fit's
  156. Measured 164 -- **0.88x the adjusted prediction**, beating it. Within-run exponent
  across the two same-day points is **N^1.020**, against N^1.066 from six points.

  **The filtered column does not scale, and this is the first measurement that shows it.**
  At one in 1024 the same two points give 2.3 ms to 84.8 ms, a 36-fold rise across a
  16-fold corpus. **That was first written here as "N^1.294", which is an average across a
  knee quoted as though it were a law.** Reading the six-point sweep consecutively -- six
  points already on one machine state, already in this file -- shows filtered flat to four
  million ( N^0.969, N^1.031, N^0.985 ) and degrading after it ( N^1.140, then N^1.254 ),
  while serial stays at 1.04 to 1.08 throughout. The open item below carries the table and
  the corrected reading.

  One instrument fault found and worth stating: the fitter printed `worst residual 0.0%`
  for a **two-point** fit. Two points fit a two-parameter model exactly, so that number is
  vacuous and reads as a quality claim. It is the fit over six points, quoted above, that
  has a real 3.3% residual.
- [ ] **filtered-queries-stop-scaling-at-four-million**: **there is a knee, and it is in
  data this project already had.** **Partially improved 2026-09-20, still open:**
  forward scoring now borrows aligned bitmap words instead of copying 8 KiB per
  visited chunk. On a new persisted D=256, Hamming, k=10, every-1024th-ID fixture,
  five warm runs at 4 194 304 documents changed from **4.30-4.45 to 2.22-2.23 ms**;
  at 16 777 216, **24.86-25.02 to 12.90-13.03 ms**. Complete Hits match an independent
  oracle and forced Inverted. This is a separate bulk-built, no-STAT fixture, not a
  replacement measurement of the historical corpus below.

  A private upstream-copy diagnostic found a second mechanism: at 16 777 216,
  every warm sparse forward scan rechecks **677 payloads / 5 545 984 bytes** under
  the 16 384-entry verification-cache generation; at 4 and 8 million, none.
  Doubling that capacity only in the diagnostic removes those misses and changes
  the raw container-read loop from **7.18-7.37 to 5.40-5.49 ms**, five samples in
  each of two passes. Checksums were never disabled. This is not an end-to-end
  fix. The planner-boundary subtask was remeasured
  on 2026-10-05 over 40 GloVe queries thinned by factors 1, 2, 4 and 8; see the
  `dense-forward-read-profile` entry and the quiet width-grid JOURNAL entry. That
  sweep does not validate a cache change or replace the sparse 67M scaling point.
  The first alternating 67M fresh/reused-mapping timing showed 133.894/94.167 ms
  medians but had no direct miss counts; do not attribute that timing gap to
  verification-cache reuse. A pinned scratch instrument then varied the cache
  generation on the same 67M filtered query. At 16K and 32K, fresh/reused queries
  verified 68,397/68,259 regions ( about 540 MB ) with no material cache coverage.
  At 40K/49K, reused scans retained only part of the working set. At 64K, reused
  scans verified 2,723 regions / 22.3 MB versus 68,397 / 540 MB fresh. The
  instrumented reused-query median fell from about 140 ms to 37.6 ms, but that
  timing includes atomic probe overhead and is not a production claim. A later
  process-memory sample after four scans measured 27,292 KiB anonymous RSS at
  16K and 28,364 KiB at 64K, a 1,072 KiB increase for this fixture; file-backed
  RSS was unchanged. This is one process sample, not a cache-only allocation
  count. A quiet-gated scratch data-structure probe measured invalidation
  medians of 121 ns/write at 16K and 153 ns/write at 64K over 31 passes, with
  cache repopulated before every pass. It excludes file writes, commits and
  concurrent reads. A same-index `Filter::Ids` sweep at strides 256, 1,024,
  4,096 and 16,384 found that 64K materially reduced warm misses at 1-in-1,024
  and 1-in-4,096, but not at the densest or sparsest arm. These are
  explicit-ID controls, with timings that include diagnostic counters. A
  2026-10-05 `Filter::Term(2)` check on the same persisted 67M index now shows
  the same cache-coverage change directly on the term path: after three warmups,
  16K reverified 68,259 regions / 539.7 MB and took 135.0 ms; 64K reverified
  2,723 / 22.3 MB and took 42.5 ms. Cold mappings were unchanged at 68,397 /
  540 MB and 193.6/195.6 ms. Every result matched, and both arms passed
  start/end quiet gates. This is one synthetic corpus, one term and an
  instrumented probe, not production latency or a capacity recommendation.
  A first end-to-end point-write diagnostic used two copies, Term(2) warmups
  and 8,192 changed rows: three writer-plus-commit rounds had 985 ms median at
  16K and 711 ms at 64K. The 16K arm always ran first, so that comparison was
  confounded. A counterbalanced fresh-copy repeat then measured 801 ms at 64K
  and 806 ms at 16K; checkpoint medians were 558 and 597 ms, with overlapping
  ranges. It did not reproduce the apparent write penalty or prove equivalence.
  A persisted-term sweep at 1-in-4,096 found 2,766 warm verified regions at
  16K and zero at 64K; at 1-in-16,384 both capacities had zero warm misses.
  A fresh-copy write/commit/checkpoint/read probe reproduced the same
  write-triggered miss counts in both arm orders: after 8,192 changed rows,
  16K reverified about 65,600 regions and then about 68,200 on the next query;
  64K reverified about 2,950 and then about 2,700. A separate no-counter
  scratch build measured the 64K Term(2) query around 35-38 ms versus 89-92 ms
  at 16K before writes and on two of three post-write rounds; the second round
  was slower at both capacities. Reopening all four result databases produced
  identical full hits and 65,536 scored rows. This is one 67M D=256 synthetic
  corpus and one query/filter shape, with no independent oracle after the
  writes. A single-process interleaved Term(2)/Term(3)/Term(4) run showed 64K
  retaining the combined working set: after the first round, Term(2) misses
  stabilized at 2,723 and the other two at zero; 16K continued to miss tens of
  thousands. That run's RSS profile could not distinguish the capacities. A
  paired Massif profile of the same interleaved workload measured 1.14-1.22
  MiB more live heap at 64K than 16K after six query rounds; the process peak
  was dominated by yesno's open-time allocator rebuild and matched across
  settings. This supports a roughly 1.2 MiB per-process cost in this one
  index/shard frame, not a universal bound. The query evidence is enough to
  propose 65,536 as a bounded upstream candidate, not to claim a universal
  optimum. A no-counter one-reader/one-writer probe in both arm orders measured
  query p95 at 132-142 ms for 64K versus 185-226 ms for 16K; it used this same
  single corpus and does not establish a multi-reader service SLO. On
  2026-10-06 upstream accepted 65,536 as a bounded threshold. A dedicated clean
  worktree based on yesno `b6973dc`, containing only
  `yesno-core/src/store/segment.rs` with `VERIFIED_GENERATION` changed from
  16,384 to 65,536, passed both `scripts/gate.sh` and `scripts/gate-pg.sh`.
  Upstream independently reproduced the reused-mapping benefit with 70,000
  bitmap extents / 551 MB: warm scan 156.6 ms and 70,722 regions reverified at
  16K versus 44.5 ms and 5,186 at 64K. Their invalidate cost was 80-106 ns per
  call with no capacity trend; anonymous growth across four capacities was
  7.8-10.9 MiB with no monotonic trend. This supports the threshold at this
  corpus scale, not an increasing-size curve. Do not raise the limit again to
  chase a larger working set; upstream's report says the larger-scan miss path
  should avoid caching rather than keep increasing the bound. The earlier
  uncommitted-worktree status is superseded: read-only inspection on
  2026-10-14 confirms the published `9ed609f` pin contains
  `VERIFIED_GENERATION = 65_536`, as does clean integration `44d44ee`.
  The recorded clean `9ed609f` haiiie gate closes adoption of that source.
  A current-pin 67M remeasurement remains distinct from adopting the constant;
  do not keep requesting an implementation that is already in the dependency.
  Full capacity,
  memory, invalidation and selectivity frames:
  `.agents-workspace/tmp/cache-policy-pinned-20261005/REPORT.md`.
  Upstream reproduction and gate status:
  `../yesnodb/.agents-workspace/tmp/item3-verdict-20261006.md`.
  Construction and cache controls are in the 2026-09-20 JOURNAL entries.

  **Follow-up, 2026-09-20:** LIVE and attribute stream plans were also being
  rebuilt per posting block. A timing wrapper measured their combined cost at
  **0.37-0.40 ms at 4M, 4.02-4.07 ms at 16M**, despite only four times as many
  blocks. Scoring scans now retain one admission cursor per worker, with separate
  lanes for repeated term occurrences and fresh cursors after eviction. On the
  same persisted fixture, five warm full-query samples changed from
  **2.23-2.24 to 1.87-1.93 ms at 4M**, **4.76-4.80 to 3.65-3.83 ms at 8M**, and
  **13.20-13.39 to 8.88-8.92 ms at 16M**. A related pre-existing retry bug is fixed:
  partial hits are discarded even if the retried block is now empty or filtered out.

  Extended the same construction to **33 554 432** documents: exact results,
  32 768 admitted/scored, 512 visited blocks, zero skipped; full-query batches
  **47.14-47.68 and 51.93-52.29 ms**, five warm samples each. There is no before
  measurement of this new 33M fixture. The private raw-read probe now records
  **34 119 checksum misses / 269 818 880 bytes per warm scan** with the actual
  16 384-entry generation limit. The 32 768-capacity control reduces that to
  **1 351 / 11 067 392 bytes**, and raw-loop timing from **41.79-42.14 to
  14.37-14.84 ms** across two five-sample passes. These are raw loops, not query
  speedups. Upstream remains untouched; a safe bounded-cache policy is still
  unproven. A further local improvement now opens inverted scoring lanes only
  when a block actually chooses Inverted, retaining the declined-cursor state
  and resetting both scoring cursor families on retry. Gather opens no inverted
  lanes. On the same fixture a fresh five-sample 16M baseline was **8.88-8.95 ms**;
  two five-sample batches after lazy setup were **8.23-8.44 and 8.44-8.60 ms**.
  Raw-read controls also shifted, so this is a modest observed improvement, not
  an isolated setup-cost subtraction. The nine-cell planner screen still chooses
  the better path in eight cells. The qualified 2026-10-05 width/density sweep
  supersedes this nine-cell screen for the measured GloVe query widths; its
  construction and limits are recorded under `dense-forward-read-profile`.
  `count()` now reuses admission lanes too, and `explain()` holds its LIVE lane.
  On this fixture at 16M, five samples changed from **5.84-5.85 to 0.262-0.273 ms**
  for a one-in-1024 count, and from **2.14-3.07 to 0.252-0.255 ms** for explain;
  a second post-change batch confirmed **0.257-0.262 and 0.252-0.256 ms**. These
  helper timings are not search latency. The scaling item stays open. Adapter
  reopen behavior across missing chunks was not optimized by these changes.

  **Historical diagnosis follows.** The entry first said "N^1.294", from two same-day
  points across a 16x range, and closed by noting that two points are a slope and the next
  step is intermediate sizes on one machine state. The six-point sweep **is** six points on
  one machine state, and reading it consecutively gives the shape for free:

  ```text
  step                          serial     filtered
     262 144 ->   1 048 576    N^1.076     N^0.969
   1 048 576 ->   2 097 152    N^1.044     N^1.031
   2 097 152 ->   4 194 304    N^1.043     N^0.985
   4 194 304 ->   8 388 608    N^1.046     N^1.140
   8 388 608 ->  16 777 216    N^1.059     N^1.254
  ```

  Serial is flat across the whole range. **Filtered is flat to four million and degrades
  after it**, and cost per admitted document says the same: 1.15 us from 262 144 through
  4 194 304, then 1.25 at eight million and 1.49 at sixteen. The 33 554 432 point is
  consistent with continued degradation.

  So `N^1.294` was an **average across a knee**, quoted as though it were a law, and it
  understates the small sizes and overstates nothing at the large ones. Corrected here and
  in `README.md` within the hour, which is the only reason it is worth writing down: the
  two-point number was published before the six-point data it contradicts was looked at,
  and that data was already in this file.

  **Measured 2026-09-19: it is costlier blocks, not more of them.** `ScanStats` already
  reports the block count, so the division needed no new instrumentation:

  ```text
   documents    filt ms   visited   skipped   us per block
   4 194 304       5.62        64         0           87.8
  16 777 216      29.18       256         0          114.0
  ```

  Blocks visited grew **exactly 4x** across a 4x corpus -- linear, as the model says -- and
  the per-block cost grew **1.30x**. Their product is the 5.19x in total time, and the
  implied exponent is `1 + log(1.30)/log(4) = 1.19`, which brackets the 1.14 and 1.25 the
  consecutive steps show.

  **And the per-block figure says where to look.** 87.8 microseconds to score 64 admitted
  documents in a block is about a hundred times the cost of moving the data, so the 8 KiB
  container read is not one read -- it is **one per admitted document**. Those 64
  documents sit in up to 64 *different* forward blocks, because a forward block holds
  `rows_per_block` documents and the admitted ones are scattered across the scan block's
  65 536 ordinals. So a filtered query reads about `admitted * 8 KiB`, which at 4 million
  is 512 KiB per scan block and lands near memory bandwidth. That is
  the forward path's whole-chunk read amplification: scattered admitted rows
  touch different 8 KiB FWD chunks, now with the historical filtered scaling
  curve attached to that cost.

  At that time the **1.30x** remained unexplained: the same number of reads,
  individually slower on a bigger file. Locality was a hypothesis, not a measurement.
  The new control above identifies verification-cache churn as one contributor;
  it does not establish that it explains all of this older corpus's slowdown.

  **What was unmeasured before this, and the note that stood here:** At a fixed selectivity the admitted rows
  per block are constant, so blocks touched grows linearly and the per-block cost is what
  rises. Candidates: B+tree descent depth inside the forward key, whose chunk count is
  `N * row_bits / 65536` and so grows with the corpus -- 8 192 chunks at two million
  against 65 536 at sixteen, which is three more levels and about the right size for a 30%
  rise; or a cache level being outgrown. `ScanStats` already reports `blocks_visited`, so
  the first diagnostic is time per visited block at two sizes, which needs no new
  instrumentation.

  A filtered query is still about a third the cost of an unfiltered one at every measured
  size. This is an eroding advantage, not an inversion.
- [x] **nothing-measured-above-33-million** ( measured 2026-10-05 ): the old fit
  projected 0.5 s at 100M and 5.8 s at 1B from data ending at 33,554,432.
  A new 67,108,864-document persisted point took 148.3 ms/query for unfiltered
  Auto and 90.6 ms at 1-in-1,024 Term selectivity. Every one of 840 full-hit
  results across 20 independent queries, Auto/Gather/Inverted and both filters
  matched a scalar exact Hamming oracle after checkpoint and reopen. The
  experiment took 2,120.6 s to ingest (31,646 docs/s), 0.796 s to checkpoint;
  `refresh_stats()` completed before reopen, but its duration was not captured.
  This closes the missing-above-33M point, not the 100M or 1B projection: one
  corpus and one 20-query batch do not establish a scaling exponent. Construction,
  source frame, all ranges and limits:
  `.agents-workspace/tmp/scale67-20261005/REPORT.md`.
- [x] **no-parallelism** -- built. `Search::threads(n)`, work-stolen per block through
  one atomic counter, no shared mutable state on the hot path, one shared snapshot.
  Results are **byte-identical at any thread count** and `m6_parallel.rs` asserts it
  across metrics, k, forced paths, filters, and repeated runs at the same count.

  **~1.3x at four to eight threads**, measured after the read-path work below: 3.6 to
  3.2 ms at 1 M documents, 8.3 to 5.9 ms at 2 M, and **twenty threads is no better than
  serial**. Nothing at 262 144, where the corpus is four blocks and the path does not
  engage. The sentence that used to stand here -- "not a defect to tune, the scan is
  memory-bandwidth bound" -- was wrong, and `parallel-scaling-is-unexplained` below
  replaces it.

- [x] **the-real-ceiling-is-memory-bandwidth** -- **refuted as stated, 2026-09-14, then
  made true by fixing the code.** Two indirect signals had been read as bandwidth:
  latency growing as `N^1.2`, and parallel speedup capping at 2x. The direct test cost
  one instrument and said otherwise. Three arms on this machine ( 20 cores, Cortex-X925
  + Cortex-A725, 24 MiB L3 ):

  ```text
  streaming read, whole buffer per thread     36.3 GB/s @1    125.1 GB/s @20   3.4x
  compute-bound, resident in L1              444.7 Mops/s     6337.5 @20      14.3x
  3 776 scattered 8 KiB chunks ( the scan )   12.3 GB/s @1     95.6 GB/s @20   7.8x
  haiiie, 30.9 MB per query at 2 M docs        1.62 GB/s        3.25 GB/s      2.0x
  ```

  The scan was at **13% of its own access pattern's single-thread ceiling**, so it was
  not bandwidth-bound; and the compute arm scaling 14.3x ruled out the other candidate
  the original conclusion never tested, that the cores are uneven. Both fixes below came
  from the ablation that followed. After them the read path achieves 12.6 GB/s against
  that 12.3 GB/s ceiling -- so the claim is now true, having been false when it was made.

- [x] **live-mask-scattered-bit-by-bit** -- fixed. `LIVE` is a contiguous ordinal range,
  so every chunk of it is a single whole-chunk run, and `load_block` scattered it one
  position at a time: 65 536 iterations to build 1 024 words of all ones, 110 us per
  block against 2.3 us for a dimension read, **19% of a whole query**. Run containers now
  fill word ranges. 3.52 ms to 0.05 ms at 2 M documents.

- [x] **one-stream-open-per-dimension-per-block** -- fixed. `load_block` is addressed by
  `( key, block )` and so reopened a key stream 3 776 times per query to read bytes that
  take a fraction as long. `SetSnapshot::open_lanes` returns a cursor over a fixed key
  list, held open across blocks: **8.68 ms to 2.27 ms** for the same bytes. Whole query
  at 2 M: 19.1 to 8.3 ms serial, and the latency curve flattened from `N^1.18` to
  `N^1.07`. `SELECTIVITY_CROSSOVER` moved 256 to 384 as a consequence -- it is a ratio
  between two paths, so improving one moves it.

- [x] **parallel-scaling-is-unexplained** -- **found, 2026-09-14: the shard count.**
  `KeyStream::next_chunk` takes `Mutex<ShardStore>` once per chunk and holds it across
  the decode, and yesnodb's default is **eight shards**, so at most eight threads can
  decode at a time against the 3 776 chunk reads a query issues. Confirmed by sweeping
  the count with one shard as the control, where twenty threads deliver 0.36x of one
  thread; scaling then climbs monotonically to 5.56x at sixty-four.

  **Re-run 2026-09-18 on the same instrument: the shape reproduces and the headline ratio
  does not.** Twice, back to back: **4.23x** at sixty-four both times against the 5.56x
  recorded here, with the single-shard control at 0.34x and then 0.57x against the
  recorded 0.36x. Absolute throughput is lower across the whole sweep, which points at the
  machine rather than the code -- nothing in the read path changed this week beyond a
  per-scan weight calculation.

  Annotated rather than rewritten, because **the conclusion does not rest on the headline
  number.** What this item claims is that the shard count is the concurrent-reader ceiling,
  and the evidence is the monotone climb plus the sub-1x single-shard control, both of
  which reproduced. A ratio between the two noisiest endpoints of a sweep is the least
  stable figure it produces and the most quotable -- a bad combination, and this one was
  quoted out of this entry earlier the same day.

  **Parallel speedup at the default was 1.06x on twenty cores**, which is to say the
  parallel scan had been very nearly pointless since it was built. `DEFAULT_SHARDS = 32`
  doubles it for 12% of ingest rate, and `YesnoStore::open_with_shards` exists because
  the count is fixed in the MANIFEST and cannot be revised without a rebuild.

  The refcount hypothesis recorded here was **wrong**; it was sent upstream labelled
  untested, which is the only reason it cost nothing.

  **2026-10-06 update:** yesno `3c3c6aa` removed the per-chunk
  `Mutex<ShardStore>` acquisition through a published chunk reader. This
  historical item explains the earlier shard-count effect; the new
  one-key benchmark still degrades at twenty readers ( 0.38x of one ),
  because mapping and verification locks are now load-bearing. The
  Scaled12 integration follow-up is recorded under
  `residual-quality-frontier` above and in JOURNAL.

- [x] **commits-stall-in-flight-queries-more-than-checkpoints-do** ( this item used to be
  named for checkpoints, which was the conclusion rather than the subject -- renamed
  2026-09-16 when a measurement separated the two; the old name is written out here
  rather than in backticks because a provenance note is not a citation and the slug check
  rightly could not tell the difference ):
  with checkpoints **deferred so that none run**, a concurrent writer still takes query
  p99 from 4.38 ms to 82.61 ms. Nineteenfold, zero checkpoints.

  ```text
  while querying                 median       p99      worst   ckpts
  no writer                      3.97ms    4.38ms     6.79ms       0
  writer, default policy         4.24ms   83.18ms   363.76ms       2
  writer, checkpoints deferred   4.13ms   82.61ms   138.29ms       0
  ```

  The two costs separate cleanly. **Commits own the tail** -- whatever a commit holds, a
  concurrent query waits for. **Checkpoints own the worst case** -- 138 ms becomes 364 ms.
  Everything below this line was measured about the second and attributed to it; most of
  it belongs to the first.

  **How the attribution went wrong is the part worth keeping.** The metric was *excess
  latency above the no-writer median, divided by the number of checkpoints*. That
  denominator presupposes the cause: it can only express the cost as a per-checkpoint
  quantity, it is undefined when no checkpoint runs, and its values were then read as
  evidence that checkpoints caused the excess. A measurement whose units assume the
  conclusion cannot test it. The control that settles it -- a writer with zero
  checkpoints -- was unreachable through that metric by construction.

  Follows upstream's candidate (2), the memtable `RwLock` and the shard write lock, which
  neither side had measured and which is now the one with evidence behind it.

  **Upstream has since measured the cause under the effect, and it makes the fix smaller
  rather than larger** ( yesno-7c, 2026-09-16 ). Frame: their numbers are *per-commit
  memtable write-lock hold*, measured inside yesnodb at 20 000 resident rows with the
  memtable cold after a reopen, 4 000 rows per arm. Ours above is *haiiie reader p99* at
  262 144 documents. Different surfaces, and they compose rather than compete: ours says
  commits own the tail, theirs says what inside a commit owns it.

  **71-80% of that hold is disk I/O, not memtable mutation.** Each unit's memtable miss
  falls back to a tree descent and a checksum-verified container read, all inside the
  exclusive hold, and **it fires once per row even for a key that does not exist** -- a
  fresh insert into a brand-new key still pays a descent under the lock to learn the
  chunk is absent.

  ```text
    mode        rows/commit   hold per commit   disk_chunk share
    insert               10           13.1us              70.9%
    insert             1000          585.7us              80.3%
    overwrite            10           19.4us              75.4%
    overwrite          1000          881.3us              78.6%
  ```

  This **retracts their earlier advice to us**, which was that the hold is `O(records)`
  for atomicity and only a shadow overlay or a versioned memtable could help. The
  `(key, prefix)` set is known from a batch's planned units before the lock is taken, so
  the reads can be resolved outside it and applied under it, keeping the miss check
  inside because a concurrent commit may have filled it. Theirs to build, not ours.

  They also checked the lock ordering: the only pair anywhere is `mem.write()` then
  `store.lock()` inside the disk fallback, and the checkpoint path drops the store lock
  before taking `mem.write()`. No inversion. Worth recording because the combination
  reads like a deadlock and is not one -- and because this session once misattributed a
  harness deadlock to that very shape.

  Original entry, still accurate about checkpoints specifically: under a writer at the storage policy's
  own cadence, query **p99 goes from 5-10 ms to 85-109 ms and the max to 140-164 ms**,
  while the median does not move at all. A checkpoint is made durable holding the
  shard's store lock; readers take that lock per chunk; and `WriteBatch::commit` runs
  the policy before returning, so it lands underneath the queries. 2 097 152 documents,
  32 shards, a thread updating ~2 800 docs/s, nothing forced -- the policy fired every
  ~20 s, on the 256 MiB dirty trigger rather than the 60 s timer:

  ```text
  threads  writer   median      p90      p99      max   ckpts
        1      no   8.14ms   8.45ms   9.91ms  12.42ms       0
        1     yes   8.57ms   9.56ms 108.94ms 139.86ms       2
        8      no   4.15ms   4.51ms   4.84ms   5.32ms       0
        8     yes   4.16ms   4.71ms  85.74ms 142.46ms       3
       20      no   4.60ms   4.81ms   5.03ms   7.52ms       0
       20     yes   4.88ms   5.49ms  85.92ms 164.16ms       3
  ```

  **The cost scales with dirty state accumulated since the last checkpoint**, not with
  corpus size. Varying the flush interval directly at one reader, holding all else
  fixed -- `excess` is total latency above the median, divided by checkpoints that ran:

  ```text
  flush every   ckpts  docs/ckpt   median      p99      max   excess/ckpt
     1 commit      18      5 000   8.63ms  85.03ms 135.91ms        506ms
     5 commits      5     26 000   8.72ms 106.39ms 138.80ms       2465ms
    20 commits      2     57 500   9.19ms 135.56ms 409.65ms       9281ms
    policy          2     65 000   8.96ms 107.33ms 145.26ms       6364ms
  ```

  Normalised it is **~100 us of query stall per document written** in every row, so
  write volume sets the total and frequency only decides whether it arrives as many
  small stalls or few large ones. Checkpointing more often is not a mitigation.

  **This entry twice said 15-20 ms, and both times the number came from a benchmark
  that forced a checkpoint about once a second.** That kept every checkpoint small, so
  the harness understated the per-event cost by an order of magnitude at the same time
  as it overstated the frequency -- wrong in both directions from one choice. The
  correction did not come from measuring harder; it came from removing the `flush()`.

  It also puts a frame on upstream's "flat in dataset size" ( 11.9-16.8 ms across a 64x
  range of resident keys ): that was taken at **four dirty keys**, holding constant the
  variable that turns out to drive it. Two correct measurements, one misleading
  conclusion, because neither named which quantity was held fixed.

  **Re-taken after upstream moved the three fsyncs out of the store lock** ( their HEAD
  5bffd89 + 23 uncommitted files, diff sha256 a0f2efb5d5c9288f; upstream has
  since committed the same work as `f7f76bb` ). At this write volume
  the change is **below the noise floor**: p99 108.94 -> 108.47, 85.74 -> 84.71, max
  164.16 -> 140.25, all under 1.5%. That is the predicted result and both sides
  predicted it -- the syncs are a fixed ~17 ms floor, and upstream's re-sweep with dirty
  volume as the variable shows a floor plus a **shallow, strongly sublinear** term that
  only separates at millions of dirty ordinals ( ~2x the floor for 20x the dirty volume
  at four million; below a few hundred thousand there is no measurable slope at all ).

  That correction is upstream's, and it retired a number I had quoted from them here.
  Their first sweep was one run per point and implied proportionality; re-run three
  times, the bottom two rows overlap completely. **The shape survived and the steepness
  did not.**

  **Then the arithmetic settled it, and not in either side's favour.** A ~17 ms floor on
  an 85-165 ms stall is 10-20%, which is 10-20 ms and far above my noise -- so my
  "below the noise floor" reading was wrong about its own evidence. Under 1.5% across
  four thread counts does not mean "cannot resolve it"; it **bounds the fsync hold's
  contribution to my stall at under about 2 ms**. Upstream made that argument against
  their own change, which is what made me re-run.

  The discriminator was shard count, and it refutes the remaining store-lock reading.
  One reader, policy-frequency writer, 2 097 152 documents, excess latency above the
  no-writer median per checkpoint:

  ```text
  shards   median      p99      max   ckpts   excess/ckpt
       1   9.61ms  18.09ms  543.20ms      3      5341ms
       8   9.05ms 163.23ms  528.33ms      3      5993ms
      32   9.09ms 105.22ms  363.71ms      3      4892ms
  ```

  **Flat within noise across a 32x range of shard counts.** If the stall were the
  per-shard store lock's exclusive hold, concentrating every checkpoint into one such
  region would have made one shard dramatically worse; I predicted exactly that before
  running and it did not happen. What shard count changes is the **distribution**: one
  shard gives fewer, harder hits ( p99 18 ms, max 543 ms ), thirty-two gives more,
  softer ones ( p99 105 ms, max 364 ms ). The total is the same.

  Read together with the earlier interval sweep -- ~95 us of stall per document written,
  near-constant whatever the checkpoint frequency -- the stall behaves as **work
  proportional to write volume that a reader waits behind however it is divided**, not
  as a lock hold. Untouched candidates upstream named: the memtable `RwLock` and the
  shard write lock. A third, which upstream now backs as the likeliest: the reader reads
  through an mmap and a concurrent `fsync` of the same file can stall its page faults,
  which would be invariant to shard count for exactly the reason observed. **Untested**,
  and recorded as a hypothesis.

  **Refuted on the real system.** The reader takes **zero major page faults** in every
  arm, including the ones carrying 5 600 ms of excess stall per checkpoint, so it never
  waits on disk and a mechanism requiring a fault cannot be the one. Counted from
  `/proc/self/stat` -- cheaper than every other measurement in this investigation, and it
  should have been the first. Upstream's isolated probe found no effect at 512 MiB, which
  bounds rather than excludes; the fault count settles it at the right scale.

  *Scope*: at 2 097 152 documents the data is page-cache resident on a 121 GiB machine.
  An index exceeding RAM would fault and the hypothesis could revive there. It is dead
  for anything that fits in memory, which is every figure this project has published.

  So the structural mitigations -- separating the read and write paths onto different
  files, or not fsyncing the file readers fault on -- are **off the table**, and that
  matters because an unreproduced 3 995 us outlier upstream nearly sent would have
  implied exactly that redesign.

  What remains: the memtable `RwLock`, the shard write lock, or something neither side
  has named. All four pieces of evidence now point away from a lock -- shard-invariant,
  proportional to write volume, no disk wait on the reader, and 0.04% from removing the
  fsyncs from the exclusive region. That shape says the reader is **competing for
  something the checkpoint consumes, not blocking on something it holds**. CPU and memory
  bandwidth are the obvious candidates and neither has been measured.

  **The actionable finding does not depend on any of that.** The shard sweep says the
  total is invariant but the *distribution* is not, so shard count is a tail-shape knob:
  one shard gives fewer, harder hits ( p99 15 ms, max 543 ms ), thirty-two gives more,
  softer ones ( p99 105 ms, max 135 ms ). That is the one conclusion from this thread
  that survived every correction made to it, and it is now in `docs/operations.md`.
  Their light-writer A/B ( worst reader stall 5.9-8.3 ms -> 0.5-0.7 ms, disjoint ranges )
  is the regime where it shows, and it is a real win there.

  The repeat run also **retires two of my own numbers**. Normalised stall per document
  written is now 93, 97, 97, 93 us across the four rows where it was 101, 95, **161**,
  98 -- so the earlier claim of "roughly 100 us, constant" was right, and I made it from
  a set containing an outlier. The 409.65 ms worst query in that same row did not
  reproduce either ( 136.41 ms ); it was noise, and I had published it.

  The fix is upstream. Not measuring it was here, and the next server-shaped claim
  should carry a percentile taken with a writer live.

  Exploratory current-code retake ( 2026-10-05 ): a corrected harness verified
  every replacement code differs from its target, then ran one reader plus a
  5,000-put-per-commit writer on 2,097,152 synthetic D=256 rows at 1, 8 and 32
  shards. Writer p99 was 14.6, 52.9 and 64.0 ms versus paired no-writer p99
  6.4, 5.7 and 7.2 ms; only two or three checkpoints occurred per arm. The
  source yesno tree was dirty and did not match the required pin, and the run
  lacked start/end quiet gates and counterbalanced order. This confirms a tail
  under changed writes but neither attributes it to commits versus checkpoints
  nor updates the historical shard-count conclusion. The full frame and
  limitations are in `.agents-workspace/tmp/commit-tail-20261005/REPORT.md`;
  the item remained open at that point.

  A pinned 2026-10-05 retake used a clean yesno `52ab729` clone, one 32-shard
  index and quiet start/end windows. With the default policy, the changed writer
  produced p99 54.62 ms versus 5.48 ms without a writer, alongside five
  checkpoints. With checkpoints deferred by high but finite dirty/WAL limits,
  the writer still produced p99 55.24 ms versus 6.45 ms without a writer, and
  the asserted checkpoint count stayed zero. This confirms the tail does not
  require a checkpoint in this frame. Treatment order was fixed, only one
  shard count/corpus was used, and query intervals were not joined to commit
  timestamps, so it does not attribute the exact blocking operation or settle
  the earlier shard-count profile. Full frame:
  `.agents-workspace/tmp/commit-tail-pinned-20261005/REPORT.md`.

  Closed 2026-10-05 with a counterbalanced interval join on the same pinned
  source, corpus shape, shard count and changed-write workload. The two runs
  reversed writer/no-writer order. Across both, query p99 was about 55 ms when
  the query interval overlapped a `commit()` call, versus 13.3 ms with no
  overlap; queries starting within 20 ms after a commit also stayed near
  13.3 ms. Both runs asserted zero checkpoints. This localizes the measured
  tail to commit windows without claiming which internal lock or resource
  causes it. One end quiet window had two brief CPU-idle samples below 85%; its
  median remained 94%, and the first run's end samples both passed. Full frame
  and limits: `.agents-workspace/tmp/commit-tail-interval-20261005/REPORT.md`.

- [ ] **checkpoint-exclusive-region-upstream** ( narrowed 2026-10-14 ):
  The read-side RwLock prescription is obsolete: published `9ed609f`
  already reads snapshot-protected chunks without a per-chunk store mutex.
  Source review also confirms previous-tree enumeration and fsync occur
  outside that mutex. The remaining mutation/index-allocation region and
  writer-starvation assessment belong upstream. Obtain a current matched
  critical-section profile before prescribing a new lock or shard default;
  the historical 70-82% exclusive-region figure and shard sweep do not
  describe the present code. See LTM's parallel-cursor and reader-tail
  documents for the measured completed read-path changes.

- [x] **eviction-cannot-observe-a-stale-cursor** -- closed. `EvictingStore::on_evict`
  runs a callback at the injection point, so a **write lands between the fault and the
  retry** and the retry's snapshot holds a version a carried-over cursor cannot see. All
  three rebuild sites are now sabotage-caught: the serial rebuild, the lazy forward
  cursor's reset, and refreshing the snapshot at all.

  Three things had to be true before the test could observe anything, and each was found
  by a sabotage that passed:

  * **The fault must land where a cursor is open.** `arm` now restarts the read count, so
    a fault's position in a scan is a property of the test rather than of everything that
    ran before it. A fault arriving before the forward cursor opens leaves nothing stale
    to carry.
  * **Each arm must promote a different document.** Promoting one id made the second path
    unobservable -- that promotion was already durable, so the stale snapshot contained
    it too.
  * **Both paths must run.** They hold different cursors, reset in different places, and
    covering one leaves the other exactly as unguarded as before.

- [x] **upstream-leaf-suffix-width-crash** -- **fixed upstream and verified here
  2026-09-14.** `suffix_u64` became `suffix_u128` and `t_lo` is compared at u128 width,
  so widths 10 and 12 compare all 80 / 96 bits instead of underflowing and then
  truncating. Both `YesnoStore` reopen tests are un-ignored and green; 32 tests pass.
  `tests/key_layout.rs` now pins the property directly rather than relying on it
  falling out of the scoring tests: our `(namespace << 56) | (kind << 20) | index`
  layout makes `live()` and `dim(0)` differ **only** at bits 20..28, entirely inside
  the range a narrowed comparison discards, so that pair is the decisive case and it
  exists in every index. Declining to bend the key layout around the bug was the right
  call -- the layout is what made the test decisive.

### M8 -- done 2026-09-14

- [x] **grpc-wire-format**: `haiiie-proto` ( generated types, **no transport** ) and
  `haiiie-grpc` ( service and client ), plus `haiiied` and `haiiie` binaries. Chosen
  over Arrow Flight at the maintainer's preference and it is the better fit: the remote
  surface is a query in and a top-k out, where Flight is built for streaming record
  batches and would import Arrow into the server to carry a ten-element answer. Ingest
  is client-streaming, which gRPC has natively. Talking **to** yesnodb stays Flight,
  because that is yesnodb's protocol rather than ours.
- [x] **remote-equals-embedded**: tested over a real socket across all four metrics,
  three values of k, filters, and streaming ingest -- including that the **exact
  rational score** survives the wire, not merely its `f64` rendering.
- [x] **protoc-is-vendored**: `protoc-bin-vendored` supplies the compiler, so a
  checkout builds with nothing installed on the host.
- [ ] **multi-index-daemon-routing** ( design, narrowed 2026-10-14 ):
  `haiiied` exposes one configured index. Namespaces and shared Db clones
  already support multiple indexes embedded, and distinct database
  directories may coexist in one process; the exclusive writer lock is
  per directory. OPENED_DIRS tracks previously opened paths only for
  inherited-slab punching safety. A multi-index daemon needs an explicit
  routing/lifecycle decision, not a storage-lock workaround. Defer that
  product scope until requested; no new service routing is selected here.
- [ ] **no-auth-no-tls**: the service is unauthenticated and unencrypted. Do not expose
  it. Upstream's control plane has a worked model ( principals, `pg_hba`-style rules,
  mutual TLS ) if this ever needs one.
- [x] **empty-index-reports-one-skipped-block** -- fixed. `last_block` returns
  `Option<u64>`, so "the last block is block zero" and "there is no last block" stop
  being the same value and `0 ..= 0` stops running over a block that does not exist.
  Fixed at the type rather than at each of the four call sites, because the three that
  were right were right by accident.

  Cosmetic, and worth the test anyway: the **hits were never wrong**, so no differential
  oracle in the suite could see it -- they all compare results. `empty_index.rs` covers
  both an index that never held a document and one whose documents were all deleted,
  which are different states ( the second has a written `LIVE` key ), across four forced
  paths and two thread counts.

### M6 -- done 2026-09-14

- [x] **profile-before-optimizing**: instrument at `.agents-workspace/tmp/profile`.
  Over a **real yesnodb store**, 262 144 documents at D=256 and a 118-bit query:
  reads 2.02 ms of a 3.45 ms scan ( 59% ), accumulation ~3%, everything else the rest.
- [x] **consume-bitmap_words**: the read path reassembled 1 024 `u64`s from bytes per
  block per dimension. `unstable_arrow::bitmap_words` -- the API we asked upstream for
  and had not used -- lends a bitmap container's words directly. Reads **2.02 ms to
  0.48 ms ( 4.2x )**, whole scan **3.51 ms to 1.66 ms**. Sparse containers take a
  position scatter instead, which is also cheaper than materializing a mask to copy.
- [x] **staged-wand-would-not-help**: **not built, and the profile is why.** It reduces
  *accumulation* cost, which was ~3% of the scan before the read fix. Even eliminating
  accumulation entirely could not have paid for the mechanism.
- [x] **parallel-blocks** -- built; this entry was a duplicate of `no-parallelism` above
  and survived it by three milestones. Its stated reason for deferring ( "1.66 ms
  single-threaded, not worth the machinery" ) was also obsolete twice over: the figure
  is 0.9 ms after the read fixes, and the machinery it feared -- a shared threshold --
  was never needed, because blocks merge without coordination.

### M5 -- done 2026-09-20

- [x] **block-aligned-filter**: the filter is evaluated one block at a time into a
  reused mask. Whole-query allocations went from 4.3 million at 196k documents to
  **16 at 131k against 13 at 20** -- constant in the corpus.
- [x] **memstore-snapshot-was-a-deep-copy**: `MemStore::snapshot` cloned the entire map,
  so the double's cost model differed from the thing it doubles and every budget taken
  through it was measuring the double. Now copy-on-write behind an `Arc`, which is also
  what a real MVCC snapshot is.
- [x] **block-statistics**: `BlockStats { w_min, w_max }` under `STAT`, invalidated by
  any write to the block in the same atomic batch, recomputed by `refresh_stats()`.
  Absence is the safe state: a block without statistics gets the loose bound.
- [x] **centroid-pruning-is-measured-dead**: **do not build it.** Instrument at
  `.agents-workspace/tmp/radius`. The bound `|q AND c_b| + r_b` prunes **0.0%** on
  524 288 random 128-bit codes, under every ordering tried and at every granularity
  from 65 536 documents per group down to **16**:

  ```text
  group    radius min/mean/max    bound ~   tau ~   prune
  65 536         57/62/67 of 128        94      49    0.0%
   1 024         48/65/84               98      49    0.4%
      16         43/56/72               83      49    0.0%
  ```

  The mechanism is not tuning: random binary codes at density 0.5 are ~D/2 apart, so a
  centroid's radius stays near D/2 however few documents share it, and the bound never
  approaches the threshold. **Clustered ordinal assignment cannot fix this** -- sorting
  cannot create structure the data does not have, which is why the sweep goes down to
  16 documents and still fails. Revisit only with **real embeddings** at M8, where
  cluster structure is a property of the data; our synthetic generators cannot validate
  it, and that is a limit on the suite worth knowing.
- [x] **weight-range-bound-instead**: what the measurement *did* find. A per-block
  `w_min` tightens Jaccard from `a/m` to `a/max(m, m+w_min-a)` and cosine likewise,
  needing no centroid and no clustering. Candidates admitted, on the same corpus:
  loose **42.5%**, tightened **20.7%**, and with weight-sorted ordinals **0.1%**.
- [x] **weight-sorted-ordinal-assignment**: the caller assigns ordinals, and sorting
  them by code weight is what makes a block's weight range narrow. Measured end-to-end
  rather than at the bound: **189x** on documents scored for Jaccard, 67 672 to
  358 at 524 288 documents; cosine is 90 784 to 385, **236x**. It was 40x until
  2026-09-19, when the scan began carrying its
  threshold between blocks and moved both ends -- the unsorted case improved 1.9x and the
  sorted case 8.8x, so the **gap widened**. Originally a documented caller strategy;
  the user docs now carry the table rather than the adjective "narrow", because a reader
  cannot act on an adjective.

  It cannot be owned silently at ingest -- ids are caller-assigned, dense and stable.
  The maintainer selected explicit compaction and ordinal reclamation together on
  2026-09-20, extending M5 to include both.

  Worth noting what the numbers do *not* justify: haiiie silently reordering anything.

  **The cheaper honest move is built**, and this entry did not say so for a release.
  `Plan::block_weight_spread` reports the mean of `w_max - w_min` over blocks carrying
  statistics, so a caller querying by Jaccard on badly ordered ids can see the 189x they
  are paying rather than being told about it in prose they may never read. It is shown
  only for the ratio metrics -- it is a fact about the index either way, but only an
  actionable one when it is costing them -- and compared against `dims`: a spread near
  `dims / 2` means ids are in no weight order, a small one means they are. Mean rather
  than max, because one outlying block says little and the reader's question is about
  the whole index. `m5_stats.rs` pins the tightened-versus-loose ordering and the `None`
  case before `refresh_stats`.

  **Built 2026-09-20:** `compact(directory, namespace)` rewrites the namespace in
  descending weight order under the exclusive directory lock, rebuilding codes,
  postings, attributes and `STAT` atomically. Dead-only attribute memberships are
  removed before ordinals can be reused. A durable ID mapping lands in the same batch;
  `Index::open` refuses the namespace until `acknowledge_compaction` confirms external
  references have been migrated. Retrying compaction recovers the pending mapping.

  Three actual compactions reproduce the score counts above exactly against the
  brute-force oracle at D=256, k=10, seed 7, `Shape::Balanced`, 524 288 documents.
  Compaction itself takes **15.120-16.116 s**, including opening and checkpointing,
  on this machine with 32 shards; these are not query latency ratios. It holds live
  rows and one rewrite batch in memory, requires downtime, and has no CLI/gRPC entry.
  Construction and correctness coverage are recorded in `JOURNAL.md`.
- [x] **explain**: `Search::explain()` returns a `Plan` -- path and the reason for it,
  kernel, accumulator width, blocks live and blocks carrying statistics, and whether
  the ranking key is exact or a bound plus refinement. It reports decisions and cheap
  facts and **does not predict cost**: there is no measured cost model here, and a
  plausible number carrying no measurement is worse than an absent one. A test asserts
  the `Auto` reason still says "not a measured choice", so the default cannot quietly
  start reading as a planner decision.
- [x] **resumable-scan-under-eviction**: `Consistency::{Strict, ResumeOnEviction}`,
  `Hits::version_range`, `ScanStats::resumes`, and `EvictingStore` as a fault injector.
  Every resume test asserts the fault actually **fired**, because a passing resume test
  with zero injections proves nothing -- and that assertion immediately caught an
  injection interval tuned for the inverted path firing never on the forward one.
- [x] **a-planner-needs-a-cost-model** -- the grid it asked for is measured, and it found
  a real defect rather than confirming the constant. At D=256 over 262 144 documents the
  crossover moves **thirty-fold** with the query's width:

  ```text
  |Q|    |Q|/D   inverted still wins up to
  118    0.461                     1 in 16
   59    0.230                    1 in 256
   40    0.156                    1 in 256
   30    0.117                    1 in 384
   20    0.078                    1 in 512
   15    0.059                    1 in 512
  ```

  Flat in corpus size ( same cells at 262 144 and 1 048 576 ) and tracking the *ratio*
  rather than either width alone ( same shape at D = 128, 256 and 512 ).

  **Why it moves is the durable part.** Gather reads whole rows, so its cost does not
  depend on the query at all -- 0.74 ms against 0.70 ms at one in twenty-four, for queries
  of 118 and 15 bits. The inverted path reads one posting list per query bit and is affine
  in `m`: 0.85 ms at 118, 0.30 ms at 15. Only one side of the comparison depends on `m`,
  so a single constant was always a constant for one query width.

  Cost of the old rule, measured: for a 15-bit query the planner picked the forward path
  from one in twenty-four onward and was **1.1x to 2.4x slower** than the alternative
  across that entire band. Sparse codes are an advertised use case, so it is not a corner.

  `crossover_for(m, dims)` replaces it with three coarse regimes, breakpoints placed
  between measured rows. **Deliberately not a curve**: a power-law fit gives
  `23.8 * (D/|Q|)^1.06` with a **238% worst residual**, because the crossover saturates
  below `|Q|/D` of about 0.08 and a power law cannot. This project has already retired one
  model that fitted its own numbers and nothing else. Residual error is bounded and stated
  at the constant: about 1.3x near the 0.12 breakpoint, against 2.4x for what it replaces.

  Verified by timing `PathHint::Auto` itself rather than predicting it -- `Auto` now
  tracks the better path at every point in both regimes. `planner.rs` pins the two
  regimes behaviourally via `Hits::path`, with no stopwatch; it is **not** sabotage-checked
  and says so.

  What stays open is the honest remainder: this is a measured step function, not a cost
  model. A model would compare estimates of both paths from `m`, `admitted` and
  `rows_per_block` -- the affine-in-`m` and independent-of-`m` shapes above are what one
  would be built from -- and would need per-machine constants, which is the reason
  `explain()` deliberately reports decisions and not predicted costs.
- [x] **all-four-metrics**: Jaccard and cosine on the inverted path via the
  monotone-bound refinement pass, `slice::ge`, exact rational comparators. Every suite
  now runs all four metrics across all four path/kernel combinations. 46 tests.
- [x] **the-ratio-bound-is-loose** -- the prescribed fix shipped with M5's `STAT` keys
  and the entry was never re-measured, so it read as an open problem with a known remedy
  while the remedy sat in the tree. Re-measured at 524 288 documents, D=256, k=10,
  counting documents given an exact score:

  ```text
  arm                                       Dot    Hamming    Jaccard     Cosine
  no per-block statistics                   120         97     456336     521562
  statistics, arbitrary ordinals            120         97     126160     155536
  statistics, weight-sorted ordinals        128        105       3136       4834
  ```

  `Metric::bound_with` taking `w_min` is worth **3.6x**; assigning ordinals in weight
  order is worth a further **40x**, and together they take a Jaccard query from scoring
  87% of the corpus to 0.6%. The bound is no longer the loose part.

  **Superseded 2026-09-19 by carrying the threshold between blocks.** Same instrument,
  same corpus, with the scan's running `k`-th best fed into each block's refinement:

  ```text
  arm                                       Dot    Hamming    Jaccard     Cosine
  no per-block statistics                   120         97     373835     509531
  statistics, arbitrary ordinals            120         97      67672      90784
  statistics, weight-sorted ordinals        128        105        358        385
  ```

  **1.9x on arbitrary ordinals and 8.8x on weight-sorted ones**, on top of everything
  above. Dot and Hamming are unchanged at 120 / 97 and 128 / 105, which is the control:
  they are linear, skip the refinement entirely, and must not move.

  The sentence that stood here -- "the dominant factor is not in this crate at all" -- was
  wrong, and it was wrong in a way worth recording. It concluded from a table that the
  remaining headroom belonged to the caller, when the scan was throwing away a threshold
  it already had. A Jaccard query on **arbitrarily ordered** ids now scores 67 672 against
  the 3 136 that weight-ordered ids used to cost, so this crate closed most of the gap it
  had attributed to the caller. See `weight-sorted-ordinal-assignment`, which is still
  worth 189x on top.
- [x] **refinement-is-one-pass** -- **closed 2026-09-19 with a proof, not a measurement.
  One pass is already the fixed point.**

  This sat open for three milestones as "an optimization waiting on a measurement showing
  the second pass is wide", and the measurement it waited for was the wrong question.
  Iterating what is implemented **cannot change anything**:

  * the descent picks the top `k` by intersection;
  * `tau` is the `k`-th *exact* score among those `k`;
  * the survivors keep everything whose intersection could still reach `tau`, which
    necessarily includes those same `k` -- the one that achieved `tau` has
    `bound(a) >= tau` by the definition of a bound, so its `a` is at or above the
    threshold;
  * so a second descent over the survivors returns the same `k`, computes the same `tau`,
    and keeps the same set.

  Pinned as a unit test across two ratio metrics, three values of `k` and three `w_min`,
  with a companion asserting the refinement removes candidates at all -- without which the
  fixed-point test would pass vacuously against a refinement that narrowed nothing.

  **The design sketch's loop is a different loop**, and conflating them is what kept this
  open. Its step scores *every* survivor rather than the top `k`, which does raise `tau`
  and is exactly the cost the refinement exists to avoid. So iterating what is built is
  free and buys nothing; iterating what was designed buys something and is not cheap.
  Both readings close the item, and the previous entry's "points both ways" was reasoning
  about a version of the loop that was never written.

### M3 -- done 2026-09-14

- [x] **carry-save-kernel**: `Csa`, four-way path equivalence, allocation budgets,
  and the 2026-09-14 local-plane benchmark used to assess the upstream
  bit-sliced-lens proposal, closed on 2026-09-19.
- [x] **live-set-is-materialized-per-query**: the scan built `live` and `admitted` as
  `BTreeSet`s -- `O(N)` allocations on every query, 4.4 million at 196k documents, which
  dwarfed everything the kernels do. `Filter::eval_block` replaced it: the filter is
  evaluated one block at a time into a reused mask, costing one mask per operand and
  nothing per document.

  **This entry stayed open for a release after the fix landed**, which is the same
  failure `the-ratio-bound-is-loose` records two entries above -- an item reading as an
  open problem while its remedy sits in the tree. Both were found by reading the code
  rather than the backlog. The closure is not a code read alone:
  `allocations_do_not_scale_with_the_corpus` is a standing gate test, so a regression
  here fails the build rather than reopening the entry.
### M2 -- done 2026-09-14

- [x] **inverted-path-and-slice**: `slice.rs` ( ripple-carry accumulator, descent ),
  `DIM` and `ZPLANE` written at ingest, `Path::Inverted`, and a three-way
  path-equivalence gate. 31 tests.
- [x] **the-forward-key-merge-is-a-layout-break** -- **no bump; the layout version stays
  1.** haiiie has not shipped, so no index exists that this build did not write, and a
  version number distinguishing two layouts nobody holds is ceremony. I bumped it to 2
  first and was corrected. The first release fixes the meaning of 1; every layout change
  after that needs a bump.

  What survives, because it does not depend on the number: `decode` refuses an unknown
  version with `Error::UnsupportedLayout` rather than `CorruptMeta`. The header parsed
  and the magic matched, so telling the holder of an intact index that it is damaged
  sends them looking for a fault that is not there; the message says the layout moved and
  the index must be rebuilt. A test asserts the **variant** rather than `is_err()`, since
  an `is_err()` assertion would survive a change that reclassified it as corruption.

  Worth recording why the check earns its place before it has ever rejected anything: the
  forward-key merge is exactly the shape of change that would be **silent**. The merged
  key's number is the number the old scheme used for block zero, so an index from the
  earlier layout would find real data there, read its first `rows_per_block` documents
  correctly, and return an all-zero row for every document after them -- scoring as a
  code of weight zero, with no missing key and no decode failure. Once there is a release
  to break, that check is the only thing between such an index and a result that looks
  normal and is wrong over most of the corpus.

- [x] **backfill-for-m1-data** -- **the gap it names is closed and its premise is gone**,
  and it stayed open past the milestone it was due before ( M3 ) saying otherwise.

  What it asked for was a version marker, so that an index without `DIM` or `ZPLANE` keys
  is refused rather than silently scored as all-zero on the inverted path. That marker
  exists: the metadata blob carries a layout version, a mismatch raises
  `UnsupportedLayout` naming both versions, and the suite constructs it -- verified by an
  error-variant audit rather than assumed, six constructions across the workspace.

  The backfill half is moot rather than done. haiiie has not shipped, so no index exists
  that this build did not write, and the one layout change since was made **in place**
  under version 1 on that reasoning. There is no M1 data to backfill anywhere.

  What remains live is already recorded where it belongs, beside the constant rather than
  in a backlog entry: the first release fixes the meaning of version 1, and every layout
  change after that needs a bump. The forward-key merge is the worked example of why --
  the merged key's number is the number the old scheme used for block zero, so such an
  index would read its first `rows_per_block` documents correctly and return weight-zero
  rows for every document after them, with no missing key and no decode failure.
- [x] **load_block-still-materializes** -- `YesnoStore` overrides it through chunk
  containers, and `open_lanes` now goes further: a cursor held across blocks, which is
  where the read path reached the machine's memory ceiling. The allocation budget landed
  with the override as planned.

### M1 -- done 2026-09-14

- [x] **key-space-ingest-and-forward-paths**: `Index`, `Writer`, `META`/`LIVE`/`FWD`/
  `ATTR`, `Gather` and `DenseScan`, Dot and Hamming, filters, deletes. 24 tests.
- [x] **m1-materializes-on-purpose** -- superseded. `SetSnapshot::load` still returns an
  owned `Vec<u64>` and still should: it is the right shape for whole-key reads and for
  the `MemStore` double. The scan does not use it. **The standing rule survives the
  entry: do not build anything new on `load`** -- block reads go through `load_block`,
  and a fixed key list read across blocks goes through `open_lanes`.
- [x] **no-dim-or-zplane-yet**: both landed at M2 with the kernel that reads them.
  The backfill obligation is tracked above as `backfill-for-m1-data`.

### M0 -- done 2026-09-14

- [x] **workspace-and-oracle**: workspace, `haiiie-core` ( code, score, keyspace,
  error ) and `haiiie-testkit` ( oracle, corpus, rng ). 14 tests, gate green.
- [x] **gate-scripts-are-inert-until-m1**: resolved early. `check-layout.py` was
  verified live by watching it refuse nine unlisted source files, and `check-deps.py`
  by adding `tokio` to `haiiie-core` and watching it refuse. Neither was decorative for
  a milestone, which was the risk this item existed to prevent.

### Deferred out of M0, deliberately

- [x] **memstore-and-store-traits** -- landed at M1 as planned, beside `YesnoStore`,
  with `the_two_stores_return_byte_identical_hits` as the property that justifies the
  abstraction.
- [x] **haiiie-embed-and-haiiie-cli** ( M8, M7 ) -- both have content and both are in
  `[workspace] members`, which is load-bearing: `cargo test --workspace` would not
  otherwise reach them.

### Repo scaffolding -- done 2026-09-14

- [x] **licences-and-notices**: dual `LICENSE-APACHE` / `LICENSE-MIT`, `NOTICE`,
  `THIRD_PARTY_NOTICES.md`. Licence texts copied from upstream rather than reproduced
  from memory -- an inaccurate licence file is worse than an absent one.
- [x] **readme**: `README.md` owns the human-facing description, the measured numbers,
  and an explicit "what is not built" list.
- [x] **user-docs**: `docs/` -- index, getting started, data modeling, query language,
  recall, operations. Self-contained by the gate, which refuses a source path in prose.
- [x] **ci**: `.github/workflows/ci.yml` runs `scripts/gate.sh` as one command, plus a
  separate job proving the workspace still builds at the 1.89 floor.

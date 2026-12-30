# haiiie Development Journal

Append-only. Findings, insights and review history, newest section at the bottom.
The sole reason to edit an existing entry is that it was **never true**: a wrong
account is not worth preserving as history, so correct it in place and say that you did.

## LTM Consolidation Record

Audited against the actual LTM topic content and TODO.md on 2026-10-14,
including corrections, numeric frames, calibration witnesses and outstanding
actions. The explicitly invoked reconcile-journal-ltm skill permits removing
the 319 entries mapped below after their durable information is verified.
Fifteen proposals/literature/archived-design entries remain unchanged because
they have not been promoted to LTM. There is one canonical record and eighteen
source-topic documents; no synthesis documents have been created.

Historical references to removed journal headings resolve through this table
to their standing topic. The original chronological prose is not the durable
reference after reconciliation. Measurements are source-bound observations,
not current latency promises; surviving work is in TODO.md.

| Journal section | Verified LTM document |
|---|---|
| 2026-09-13 -- design settled, and a prescription filed upstream | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-13 -- harness adopted from yesnodb, and every check sabotaged before being trusted | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-14 -- M0: the oracle, before anything it checks | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-14 -- M1: a working exact search engine, and the bug only a reopen could see | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-14 -- M2: the inverted path, and an upstream crash our schema walks straight into | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-14 -- M3: the carry-save kernel, and a benchmark that shrank its own case | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-14 -- M4: the ratio metrics, and two tests that had to be aimed at themselves | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-14 -- M5 part one: the filter stops being proportional to the corpus | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-14 -- M5 part three: explain(), and a resume path that was wrong until it was exercised | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-14 -- M5 part two: the headline feature is dead, and measuring first is why that is cheap | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-14 -- M6: the profile cancelled the milestone, and then an optimization reappeared | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-14 -- M7: gRPC, and a heuristic that had to be unlearned | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-14 -- M8: recall, and a bad number that was measuring the corpus | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-14 -- asked what would block production, and found three things | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-14 -- both blockers fixed, and a constant measured through a defect | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-14 -- confirming the memory bandwidth ceiling, which was not there | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-14 -- ingest is 15x faster, and the fix was not the one that was planned | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-14 -- measured to sixteen million, and the extrapolation held | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-09-14 -- parallelism, and what it revealed about the ceiling | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-09-14 -- the contention was a mutex count, and it was a settings default | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-14 -- the forced flush was wrong in both directions | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-14 -- the forward path materialized every candidate | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-14 -- the forward path was one key per chunk, and paid an open for each | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-14 -- the ratio bound was fixed three milestones ago and nobody re-measured | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-14 -- the repository becomes something a stranger could pick up | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-14 -- the upstream hold cleared, and a sabotage lesson that inverts the earlier one | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-14 -- the upstream leaf-suffix bug is fixed, and the silent half is now pinned here | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md), [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-15 -- a real corpus, and the bug it found in forty minutes | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-15 -- a sabotage that was never reverted, and a day of green gates over it | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-15 -- closing the gap that was specified rather than fixed | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-15 -- section 4 finally got a script, and it failed on its first run | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-15 -- the corruption was an allocator bug, and confirming the fix mattered more than reporting it | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-15 -- the planner grid, and a constant that was right for one query | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-15 -- two-stage search reaches the wire, and refuses rather than degrades | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-15 -- zero major page faults, and the cheapest measurement came last | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-09-16 -- a baseline that had never been used did not work, and the check could not see its own source | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- a bound applied without being told, and a withdrawal that went too far | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-16 -- a check audited against a fault it did not have, and one it did | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- a documented bound that nothing enforced, and a type that answered equality two ways | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md), [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-16 -- a replacement writes only the difference | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-16 -- a silently wrong row, found by asking which branch had never run | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md), [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-16 -- auditing six output sentences, because no control can | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- five of eight error variants had never been constructed, and one of them was hiding an overflow | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- mechanize the arithmetic, read the judgement | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- seven defensive branches, two of them never reached | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- the backlog decays the same way comments do, and this half is not checkable either | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- the cause under the effect, and an inference about our own number that we had not checked | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- the commit hold is per-byte, and half the bytes are ours | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-16 -- the removal half of an API, and a sabotage that measured the wrong path | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- the scope of an audit is part of its result, and the probe has a limit | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-16 -- the tail was commits, and the metric could not have said so | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-16 -- two instruments, opposite answers, and the second one is right | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-17 -- Explain was never called over the wire, and one fixture could not test it | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-17 -- a setter whose caller was never written, and a namespace nothing tested | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-17 -- adapting to upstream's new write API, and a boundary the change created | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-17 -- count had one tested shape and an unpinned performance claim | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-17 -- the filter language's composition operators had never been evaluated | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-17 -- the ingest RPC's other three fields, and a recovery story that was a comment | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-17 -- the query's weight counted bits the scan cannot match | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-18 -- "by construction" was two literals agreeing | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-18 -- a flag a user cannot discover is a feature that is not shipped | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md), [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-18 -- a guard that turned a silent fault into a panic, and the API that had to catch up | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-18 -- a query costs what the id range costs, not what the corpus costs | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-18 -- an accepted neighbour that was accepted and unusable | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-18 -- checking a claim I had just made, and finding the bound four million times too high | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-18 -- half of what I said could not be checked, could be | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-18 -- our integrity check ignored the finding upstream names first | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md), [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-18 -- the boundary cases were testing the wrong arm | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-18 -- the documentation described a wider API than the engine accepts | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-18 -- the module headers still described M1 | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-18 -- the predicate existed, and we had copied it badly | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md), [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-18 -- the shape reproduced, the ratio did not | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-18 -- the third copy, and it said whose rule it was | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-18 -- three tight reps of the wrong measurement | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-09-18 -- what column-major ingest would buy, in closed form | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-19 -- I reported a regression I had not caused | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-09-19 -- M9 declined, and the argument that was "immune to measurement" was an unchecked premise | [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-19 -- a failure that looked exactly like a scale limit | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-09-19 -- a fold does reduce the dimension, and I predicted the wrong winner | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-19 -- ask the engine where its boundary is | [auditing-quiet-paths.md](LTM/auditing-quiet-paths.md) |
| 2026-09-19 -- the extrapolation held, and the filtered path does not | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-09-19 -- the refinement should iterate across blocks, not within one | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-19 -- the six points that contradicted my two were already in the file | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-09-19 -- the sublinear question, asked for the first time and answered by one number | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-09-19 -- the view-module thread, and a hole in a prescription already sent | [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-20 -- Admission cursors remove another scaling term; 33M cache churn | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-20 -- Borrow forward bitmaps; filtered scaling remains open | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-20 -- Float-free decoder experiment: recall improves, bitmap execution loses | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-20 -- Literature review of the float-free binary decoder proposal | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-20 -- M5 owns explicit compaction and ordinal reclamation | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-20 -- Sparse redesign: yesno capability and gap audit | [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-20 -- count and explain retain their admission streams | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-20 -- lazy inverted scoring cursors remove unused Gather setup | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-22 -- Binary JIT admission verified after upstream follow-up | [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-22 -- Explicit JIT candidate-prefix traversal verified | [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-22 -- Listwise sparse training rejected; integer-weight capacity witnessed | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-22 -- Pairwise straight-through sparse rank training fails to transfer | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-22 -- Unsupervised sparse-code ablation misses on ranking | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-22 -- Upstream JIT review and handoff to pane %609 | [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-22 -- Verification of upstream JIT review fixes | [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-23 -- Exact bitmap scoring remains slower after filtering and bit slicing | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- Exact residual row scoring crosses over at 32,768 live rows | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- FAISS comparison re-measured after the ingest work: Arm B moved 1.88x, Arm A did not move at all | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-23 -- Filtered persisted residual search is integrated | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- First encoder optimization: contiguous integer norms and ordered parallel batches | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-23 -- Fit-only weight distillation fails; capacity witness does not cross document indexes | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- Flight can preserve a read snapshot, but it is not a scoring-store boundary | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-23 -- Flight mixed apply closes the write gap; transaction recovery still has holes | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-23 -- Grouped categorical weights transfer; bitmap execution loses the unfiltered control | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- Integer-dot pushdown is exact but needs a fused candidate terminal | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- Native chunk-image control motivates transactional patch, with a WAL caveat | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-23 -- Norm-free additive ceiling and a 64-byte rate-shared residual code | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- Packed residual scoring beats count pushdown; borrowed rows complement it | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- Residual float ingest and exact search cross the service boundary | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md), [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-23 -- Residual indexes now omit binary storage views | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-23 -- Retained floats and the second ranking meaning are removed | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md), [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-23 -- The frozen 500+12 codec holds on a new split | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- The frozen residual fit is now a supported native command | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- The pre-release protobuf contract is rebuilt around typed variants | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-23 -- The production 500+12 codec boundary is built | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-23 -- measured against FAISS: an independent engine confirms the exactness claim, and locates the two places haiiie loses | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-09-24 -- Bounded encode/write overlap for streamed residual ingest | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-24 -- Bounded sign arithmetic halves the serial residual encoder | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-24 -- Box haiiie's chunk masks to restore point-write Op width | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-24 -- Correct stale bit-sliced upstream posture at the source | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md), [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-24 -- Matched-commit control after the Op-width repair | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-24 -- Packed residual tiles reach the ordered writer and gRPC service | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-24 -- Reusable encoder scratch was byte-exact but too small a gain | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-24 -- Space review: refuse occupied key kinds and distinguish IDs from disk | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-24 -- Storage-layout review: reject aliased terms and preserve STAT on absent deletes | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-24 -- Upstream chunk patch landed; two contract gaps found in read-only audit | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-24 -- an upstream enum grew and haiiie's ingest paid for it: a measured regression, diagnosed and fixed upstream | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-24 -- haiiie reproduced the same enum-widening defect in its own `Op`, and neither gate saw it | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-24 -- rebaseline after both fixes: binary ingest is back to baseline, packed ingest makes the write step 1.1% of the point path | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-24 -- the same axis error twice, four days apart, and a two-element witness that catches it under any name | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md), [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-09-25 -- Guard implicit namespace creation; pin format hazards before splitting keys | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-25 -- Plain open identifies the legacy namespace | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- A bounded exact heap removes the first forward-ranking bottleneck | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-27 -- Exact tiled inverted accumulation with all-lane borrow | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-27 -- FWD is an interleaved view; the forward cost and upstream revision need separate frames | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-09-27 -- Fresh-process hole punching returns compaction's space | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- Hold the local fresh-directory rebuild pending yesno | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- Ordered parallel encoding for embedded residual builds | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-27 -- Remeasure after upstream hole punching: unchanged except residual encode | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-09-27 -- Reopened slabs keep their occupancy; the open-time rebuild frees but never punches | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- Repeated delete and refill plateaus once haiiie compacts | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- Retire the fresh-directory rebuild after fresh-process punching | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- Review of the tiled inverted accumulator | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-27 -- Upstream hole punching does not reach haiiie's compaction cycle | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- Upstream slab evacuation does not reclaim haiiie's delete growth | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-09-27 -- Where the default Hamming query's 4.4 ms goes, and an exact tiled accumulator | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-28 -- A Snapshot-backed plugin lease pins the yesno directory lock | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Choose a read-only channel and yesnod-owned writes | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Concurrent key-stream open: half of it is shard sharing | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-09-28 -- Correction: the preferred peer shape removes the core split | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- First hosted-plugin ABI increment and haiiie's linking boundary | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Five served-channel snapshot reads landed | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Hosted lane pointers need one-block, all-lane coexistence | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Inline channel is now wired into yesnod | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Operational tracing at the daemon and gRPC boundaries | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-09-28 -- Page cost and inline transport are separate deployment questions | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Parallel lane handles may share one Snapshot and one reader slot | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Parallel lane-open attribution and exact Hamming hit extraction | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-28 -- Plugin drain contract, and what eviction does not release | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Review of parallel-open attribution and exact tie trimming | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-28 -- Review of the tiled allocation guard and eight-worker profile | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-28 -- Served peer channel contract and haiiie's first integration gaps | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Served-channel lane-width gap closed upstream | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-28 -- Tiled lane allocation guard and eight-worker stage profile | [binary-ranking-and-inverted-kernels.md](LTM/binary-ranking-and-inverted-kernels.md) |
| 2026-09-28 -- Upstream's unlocked key-stream scan: sound, small in haiiie's shape | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-09-29 -- A partial multi-handle acquisition cannot drop cursors under the connection lock | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-29 -- A scan bound and its rows must come from one snapshot | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md), [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-29 -- Clean yesno channel pin and bounded key paging | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-29 -- Move the yesno release pin to the inherited-slab correctness fix | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-29 -- Peer adapter benchmark: exact on bitmap and array lanes, Run lanes broken upstream | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-29 -- Peer adapter with Run lanes after the upstream fix: exact, and cheaper than bitmap-heavy lanes | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-29 -- Persisted Run lanes round-trip after yesno's wire fix | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-29 -- Pin yesno's Run fix through a clean revision gate | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-29 -- Run-lane fix verified by the implementer; frames kept separate | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-29 -- Served yesnod SetStore is functional; the transport is not free | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-29 -- b5c is upstream-proven; 8370 channel hardening is pending | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-30 -- A forced channel close expires the pinned peer snapshot | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-30 -- Direct arena encoding prototype reduces served-query CPU | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-30 -- Direct arena prototype process high-water check | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-09-30 -- Hold the c2 pin until upstream publishes it | [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-30 -- Pin and integrate yesno's shared lane encoder | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-09-30 -- Served peer block-transfer attribution ( exploratory ) | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-02 -- Repin to published yesno encoder and compact WAL revision | [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-03 -- Current binary and residual ingest phases, including served point writes | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-03 -- Current peer query cost depends on lane shape | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md), [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-03 -- Draft the operator-managed haiiie sidecar chart | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-03 -- FAISS rerun confirms accuracy; two latency cells need control repeats | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-10-03 -- FAISS-shaped Python binary client | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-03 -- Matched-query FAISS timing resolves the P2 frame | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-10-03 -- P1 planner-width addendum | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-10-03 -- P4 bitmap-heavy D=256 inline timing is now qualified | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-03 -- P4 corrected quiet-cell census | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md), [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-03 -- P5 changed-code writer rebaseline | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-03 -- Qualified one-million-document planner remeasurement | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-10-03 -- Qualified post-change binary planner timing | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-10-03 -- Quiet P2 controls clear the latency gate | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-10-03 -- Recalibrate the binary planner's measured wide-query band | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-10-03 -- Reframe the README around current evidence | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-10-03 -- Remeasure of the README's dated figures, five separate frames | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-10-03 -- Review yesno's bounded disjoint-union cursor | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [upstream-views-and-expression-execution.md](LTM/upstream-views-and-expression-execution.md) |
| 2026-10-04 -- Move the Python project and add an embedded binary binding | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-04 -- Operator-managed follower as haiiie's local replica | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-04 -- Peer socket commits become the default write path | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-04 -- Pin META before an INDEX-width change | [storage-format-and-compaction.md](LTM/storage-format-and-compaction.md) |
| 2026-10-04 -- Pin the bulk Apply frame and negotiate its server limit | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-04 -- Real-process E2E harness for embedded, peer and replica paths | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-04 -- Replace the CPython E2E shortcut with Monty in Rust | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-04 -- Retire three non-actionable backlog entries | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-10-04 -- Socket write throughput is commit-bound at the real frame cap | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-04 -- Standalone follower sidecar and bootstrap retry | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-05 -- **residual-nonrange-forward-plan** | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-10-05 -- A 32-key FWD copy spreads the 67M hot shard and shortens stream scans | [forward-key-placement-experiments.md](LTM/forward-key-placement-experiments.md) |
| 2026-10-05 -- A 64K verification-cache generation covers the 67M sparse scan | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Addendum: cache invalidation data-structure cost | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Bound residual FWD plans to admitted ID ranges | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-10-05 -- CI has run on GitHub | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-10-05 -- Cache capacity depends on the candidate working set | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Cache-policy write repeat and additional term densities | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Changed writes retain the query tail with checkpoints deferred | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-05 -- Changed-code writer reproduces the query tail, attribution remains open | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-05 -- Concurrent queries during changed writes at two cache limits | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Counterbalanced lane rotation trims concurrent open time | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-10-05 -- Current changed-code writer tail persists without checkpoints | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-05 -- D=64 forward scan measured on a second synthetic fixture | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-10-05 -- DIM lane rotation did not improve the exact scan prototype | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-10-05 -- Dense-filter Inverted cost is per visited block, not per admitted row | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-10-05 -- DenseScan attribution on real GloVe rows | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-10-05 -- Embedded Python residual ingest and exact integer search | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-05 -- Exact forward admission and scoring profile at 67M | [forward-rows-and-filtered-scans.md](LTM/forward-rows-and-filtered-scans.md) |
| 2026-10-05 -- Exact persisted search measured at 67M documents | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Exact search through the split-FWD read prototype | [forward-key-placement-experiments.md](LTM/forward-key-placement-experiments.md) |
| 2026-10-05 -- FWD key-count placement is uneven under the live manifest | [forward-key-placement-experiments.md](LTM/forward-key-placement-experiments.md) |
| 2026-10-05 -- Flight container batches restore packed residual peer ingest | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-05 -- Fresh verification cache raises the 67M filtered query cost | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Interleaved term filters under one verification cache | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Isolated verification-cache invalidation cost | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Massif resolves the cache-footprint question for one workload | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Matched block assignment does not remove parallel query cost | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-10-05 -- Peer query cost and arena residency depend on lane shape | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-05 -- Point-write split-FWD prototype trades ingest and small-index search for balance | [forward-key-placement-experiments.md](LTM/forward-key-placement-experiments.md) |
| 2026-10-05 -- Process RSS for the verification-cache capacity candidate | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Production top-k descent does not rescue DIM lane rotation | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-10-05 -- Python residual verification rerun on the current worktree | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-05 -- Query tails overlap changed commit windows | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-05 -- Quiet width grid retunes the narrow binary planner bands | [binary-planner-and-pruning.md](LTM/binary-planner-and-pruning.md) |
| 2026-10-05 -- Quiet-gated 31-pass invalidation retake | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Residual pipeline reader tail is now qualified on the pin | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-05 -- Residual reader-tail phase split points at commits | [transactional-ingest-and-reader-tails.md](LTM/transactional-ingest-and-reader-tails.md) |
| 2026-10-05 -- Sidecar Helm charts exercised in a local Kubernetes cluster | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md) |
| 2026-10-05 -- Split-FWD candidate-count addendum | [forward-key-placement-experiments.md](LTM/forward-key-placement-experiments.md) |
| 2026-10-05 -- Split-FWD point layout rechecked on the clean yesno pin | [forward-key-placement-experiments.md](LTM/forward-key-placement-experiments.md) |
| 2026-10-05 -- Split-FWD point write on the retained GloVe and COCO corpora | [forward-key-placement-experiments.md](LTM/forward-key-placement-experiments.md) |
| 2026-10-05 -- Verification-cache capacity on a persisted term filter | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Write-side cache-capacity diagnostic on cloned 67M indexes | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-05 -- Write-triggered verification-cache retention | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-06 -- A persistent cross-engine benchmark harness ( bench/ ) | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-10-06 -- A1 calibration narrows ANN candidates but does not select a layout | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- A1 physical-row format A/B retains the warm gain with persisted ID maps | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- A1 reverse-map A/B closes sparse-ID exactness, leaves growth open | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- Bitmap ANN A0 oracles and first persisted A1 pilot | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- Cold A/B reverses sparse-read ordering; sequential FWD restores it | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- Cold payload warming is a separate batch-query axis | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-06 -- Exact residual batches now share a pinned snapshot | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md), [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-06 -- Fixed reverse buckets exhaust their headroom near 1.17M rows | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- Format A/B validation on the shared checkout | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- Fresh-open cold reversal qualified; reverse-map changes batch well | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- Full-corpus A1 and FAISS interim comparison need separate size frames | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- MIRACL cross-engine result moves the ANN release gate to quality and latency together | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md), [scaled-coordinate-quantization.md](LTM/scaled-coordinate-quantization.md) |
| 2026-10-06 -- MIRACL residual search is an exact full scan; IVF explains the gap | [float-free-decoder-and-residual-model.md](LTM/float-free-decoder-and-residual-model.md) |
| 2026-10-06 -- Persisted ANN execution controls prepared for A1 measurement | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md) |
| 2026-10-06 -- Upstream accepts the bounded verification-cache threshold | [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-06: Format A/B follow-up cells ( HANDOFF-641 ): late-map/filter, served peer, full mutation | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md), [scaled-coordinate-quantization.md](LTM/scaled-coordinate-quantization.md) |
| 2026-10-06: Overlap admission does not yet close Scaled12's latency gap | [bitmap-ann-admission-and-id-layouts.md](LTM/bitmap-ann-admission-and-id-layouts.md), [scaled-coordinate-quantization.md](LTM/scaled-coordinate-quantization.md) |
| 2026-10-06: Published yesno chunk reads help, but Scaled12 still contends | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-10-06: Scaled row scans stop scaling on one yesno shard mutex | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md) |
| 2026-10-07: A fused 16-query Scaled12 tile shares both FWD reads and decode | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-07: Batching helps FAISS Flat, but haiiie's current batch repeats the scan | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-07: Production Scaled12 batch reaches the fused-probe gain | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-07: Production Scaled12 tile accumulators do not spill per coordinate | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-07: Published yesno reads scale; bound each haiiie row worker's cursor | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-07: Published-reader pin blocked by a per-lane allocation regression | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-07: Raise haiiie's Rust floor to 1.98 | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-07: Scaled8 gains a same-snapshot fused batch scorer | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-07: Shared published views clear the allocation gate | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-07: State query and build parallelism separately in cross-engine results | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-10-07: The further published-segment gain still fails the width budget | [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-07: Tiled Scaled8 trial on harness-prepared MIRACL EN e5 | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-07: Upstream Scaled8 `sdot` prototype and retractions | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-07: Upstream Scaled8 terminal prototype answers the tile handoff | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md), [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-07: yesno's exact packed-dot terminal preserves the scan; serving remains to be measured | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md), [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-08: Choose one channel client before release, after live verification | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-08: Derive structural-check scope from the Cargo workspace | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-08: End peer lane walks on a short batch | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-08: Frame-3 matched batch and SQL-engine remeasure on harness-prepared MIRACL | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-08: Integrate the upstream channel client against a clean candidate pin | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-08: Keep peer replies paired across `Unavailable` notices | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md) |
| 2026-10-08: Separate the d0c021d code-gate verdict from release packaging | [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-08: Test 7f71231 and close haiiie's Dockerfile discovery gap | [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-12: Exercise the shared channel client against a later yesno tree and compare it with the old adapter | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-12: Quiet retakes cover every peer-client A/B transport and width | [served-peer-protocol-and-ownership.md](LTM/served-peer-protocol-and-ownership.md), [yesno-pins-and-toolchain.md](LTM/yesno-pins-and-toolchain.md) |
| 2026-10-13: Controlled Scaled8 A/B finds a fallback regression and qualifies the full-corpus gain | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: First quiet-host Scaled12 fallback/NEON pair passes; the original baseline remains open | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Generated code explains the Scaled8 port's direction, not a precise speed ratio | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Port the Scaled12 widening NEON prototype into the embedded batch scorer | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Provenance correction for the Scaled8 dot-product path | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Scaled12 original-baseline retake is blocked by host load; an unrelated polling shell burns a core | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Scaled12 original/fallback/NEON comparison qualifies in opposite orders | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Scaled12 retakes remain unqualified; a fixed-core exploratory A/B shows the expected direction | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Scaled12 two-worker gain qualifies; eight workers has one qualifying group | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-13: Scaled8 batch uses exact AArch64 dot-product instructions | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-14 -- Consolidation finds superseded cache, mutex and Python dispatch backlog status | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md), [parallel-cursors-and-published-reads.md](LTM/parallel-cursors-and-published-reads.md), [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md), [verification-cache-and-large-index-scaling.md](LTM/verification-cache-and-large-index-scaling.md) |
| 2026-10-14 -- the agent skills were never adopted with the harness | [engineering-gates-and-evidence.md](LTM/engineering-gates-and-evidence.md) |
| 2026-10-14: Python default one-worker scaled batches reach the SIMD scorers | [python-service-and-replica-boundaries.md](LTM/python-service-and-replica-boundaries.md), [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |
| 2026-10-14: Scaled12 eight-worker opposite-order A/B qualifies | [scaled-batching-and-simd.md](LTM/scaled-batching-and-simd.md) |

The retained entries follow this record. See [LTM/INDEX.md](LTM/INDEX.md)
for the complete source-topic index.

## 2026-09-20 -- Proposed plan for recall close to original float search

Planning only, requested by the maintainer; no implementation or new measurement.
Interpret "linear-space vector index" as retrieval in the original float embedding
space, with linear storage growth also accounted for. The target below is proposed,
not an established product guarantee. Existing binary exactness stays intact.

### Evidence and the first experiment

`docs/recall.md` records GloVe angular recall@10 over 1 183 514 base vectors of
25 components and 100 queries: 256-bit SimHash plus 400 float candidates gives
0.953; 1024 bits plus 100 gives 0.990; 1024 bits plus 400 gives 1.000 on that sample.
These are historical measurements, not universal recall or fresh validation.

Read the construction in `.agents-workspace/tmp/realrecall/src/main.rs`: vectors
are supplied unit-normalized, projection seed is 20260915, and candidate selection
uses `Metric::Cosine` on zero-one codes. SimHash's angular relation instead applies
to Hamming disagreement. Binary cosine divides intersection by code weights and
is not the same ranking. Compare both before changing the encoder; Hamming is
already supported. No improvement is assumed until measured. Reproduce the old
configuration as the control, including its metric, rather than relabelling it.

`haiiie-embed/src/store.rs` reranks by dot product, not an independently computed
cosine, so cosine requires normalized data and queries. Its immutable side-file
has no shared transaction with codes and no presence bitmap for ordinal holes.
An in-range hole reads as zeros, and an outdated replacement row can have a finite
score; the service's non-finite-score counter does not detect either mismatch.
Compaction also changes the ordinal-to-vector mapping. These are correctness
prerequisites for a recall claim, not encoder quality.

`haiiie-core/src/meta.rs` persists geometry only. Encoder comments claim stored
parameters and mismatch refusal, but the current metadata/service do not enforce
an encoder identity. A seed must be bound to an algorithm version, dimensions,
normalization and any trained transform, not merely reproduced in a unit test.

### Proposed sequence and decision gates

1. Establish an evaluation contract. Start with cosine against exhaustive float
   scoring of the same live, filtered generation, with deterministic ID tie breaks.
   Propose mean recall@10 >= 0.99 on held-out queries as the initial acceptance
   target: this means recovering at least 99% of the reference neighbors in
   aggregate, not answering 99% of queries perfectly. Report confidence intervals,
   the distribution across queries, fully recovered-query fraction, and the
   reference scores at ranks 1, k, k+1 and 10k. Check other application k values.
   Freeze separate tuning and evaluation queries. Retain GloVe for reproduction
   and add representative higher-dimensional application embeddings. Include
   unfiltered, selective and embedding-correlated filters, with ground truth
   recomputed inside each filter. An empty admitted set is handled separately;
   otherwise recall uses min(k, admitted live documents) as its denominator.

2. Measure the existing pipeline first. Sweep code widths 256, 512 and 1024:
   existing endpoints plus their geometric midpoint. Compare Hamming and binary
   cosine with identical codes/seeds, and candidate counts k, 10k, 40k, 160k and
   640k, capped by admitted count. At k=10 these include the published 100/400
   controls and fourfold expansions to locate saturation. These are experimental
   grid points, not proposed runtime constants. Repeat over independent seeds;
   increase evaluation queries until uncertainty distinguishes configurations at
   the target. Record candidate coverage before rerank and final float recall.
   With complete, matching vectors and identical metric/ties, those two recalls
   must agree: reranking cannot recover an omitted true neighbor. Choose the
   lowest end-to-end cost configuration meeting the target, including encoding,
   filtered scan, top-C maintenance, vector fetch and rerank. Measure warm/cold
   p50/p95/p99 and concurrent-write behavior, not only in-memory dot products.

3. Make that configuration reliable in the embedding/service layer. Introduce
   an explicit float metric and input policy for normalization, zeros, dimensions
   and non-finite values. Bind encoder identity and vector/index generation in a
   validated manifest, including membership and ordinal mapping. For an initial
   high-recall mode, use immutable matched generations and refuse mismatches;
   checking only row count cannot detect stale overwrites. Publish generations
   safely across crashes, reopen before validating durability, and require vector
   remapping before acknowledging compaction. Mutable synchronized vectors remain
   the separate upstream storage problem already in the backlog; no claim that
   a manifest makes concurrent updates atomic. Keep raw-code APIs available.
   Expose effective candidate count and the float-ranking mode. Calibrated presets
   are empirical quality profiles, not per-query recall guarantees. A score gap or
   stable results after doubling C cannot certify that unseen neighbors are absent.

4. If candidate count or float I/O is too expensive, prototype richer scoring
   outside production. First try a larger binary candidate set, an int8 intermediate
   rerank, and a smaller final FP32 rerank. Measure losses introduced at each stage
   and count the extra vector storage; int8 cannot repair first-stage omissions.
   Then compare an asymmetric estimator that retains query magnitudes, including
   RaBitQ and its multi-bit extension, against the tuned SimHash baseline at equal
   total bytes and end-to-end latency. RaBitQ couples random rotation, per-vector
   factors and a query-dependent estimator; changing the encoder and retaining
   ordinary Hamming does not implement it. Its probabilistic error bounds must
   never become pruning rules in the exact binary API. Any new estimator needs an
   explicitly named optional mode and corresponding scope documentation. A rerank
   prototype measures ordering/I/O only; improving candidate coverage requires
   applying the estimator before truncation, possibly to the entire filtered set.
   Promote only a measured improvement that survives held-out filters and queries.

5. Preserve an exact float fallback when demanded. Exhaustively score every live
   vector admitted by the filter from a matched generation. This can be practical
   for small filtered sets and is exact under the declared numeric/tie contract.
   Candidate-limited reranking remains approximate relative to global float top-k,
   however high its measured recall. Choose the crossover by measurements, not an
   invented admission threshold. No IVF/graph routing is needed for this accuracy
   work; such routing introduces a separate candidate-loss source.

### Space accounting and scope

Let N be live documents, H the ordinal high-water mark plus one, d the input float
width, and B the code width. Packed forward code payload is approximately
N * (8 * ceil(B/64)) bytes and dense inverted bit payload adds about N * B/8,
excluding weights, attributes, storage overhead and allocation effects. The
current float file is 16 + 4*H*d bytes, not 4*N*d for sparse ordinals. With dense
IDs, dual B=1024 layouts and d=768 FP32 vectors give 256 + 3072 = 3328 payload
bytes per document before overhead. The 256-byte binary index is therefore not
an honest description of total storage when floats are retained. Mmap changes
residency behavior, not file size. An added int8 stage adds approximately H*d
bytes plus scales/metadata unless it replaces another representation. These are
arithmetic payload constructions, not resident-memory or disk measurements.

All proposed representations have linear storage in N for fixed d/B and dense
ordinals; retaining FP32 vectors retains their storage cost. If the real constraint
is binary-sized total storage with no original vectors, exact float rerank is
unavailable and the richer-quantizer experiment becomes the main path, with no
promised 0.99 outcome.

Implementation should start in `haiiie-embed` and the service, with research crates
under `.agents-workspace/tmp/` and findings appended here. Do not add research API
or dependencies to `haiiie-core`. Property coverage should pin metric equivalence,
reproducible encoding, manifest mismatch refusal, missing/stale vector handling,
compaction remapping, reopen behavior, filter/tie correctness, and embedded/remote
agreement. Preserve the binary oracle, all forced kernel/path checks and allocation
budgets. Future Rust changes run `cargo fmt --all` and the complete workspace gate.
Recall/latency experiments are reported measurements, not flaky corpus-dependent
correctness tests.

Primary research consulted for the conditional prototype:
[RaBitQ](https://arxiv.org/html/2405.12497v1), and
[its multi-bit extension](https://arxiv.org/abs/2409.09913).
Neither paper supplies a measured prediction for haiiie's workload.


## 2026-09-20 -- Float-free accuracy: proposed rank-repair binary decoder

The maintainer rejected retained floats and requested a novel method. This supersedes
all float-side-store and float-rerank recommendations in the preceding accuracy plan.
Assume floats may exist transiently at ingestion/query time and in offline evaluation;
production retains no per-document floats, including FP16 or a float residual store.
No production implementation or new product guarantee is introduced by this entry.

### Proposed construction

Store B binary choices c_j in {-1,+1} per document, and use a shared integer dictionary
V with d rows and B columns to define the decoded vector y = V*c. Store its squared
norm n = y dot y as an integer cache, or derive it from the code; account for that
cache in the budget. V is shared across all documents and has a versioned identity.
There is no independent float vector, per-document float scale or float codebook row.
A zero decoded vector needs an explicit refusal/re-encoding policy.

At query time normalize/transform the query consistently, round it to an integer
vector Q, and compute w_j = Q dot V_j once. Define the new code score as

    S(Q,c) = (sum_j w_j*c_j) / sqrt(n).

The query norm is common to all documents and can be omitted for ranking. Compare
signed numerators and squared ratios using integer arithmetic, including negative
scores and deterministic ID ties. Derive overflow bounds from dimensions, coefficient
widths and B; never silently saturate a comparator. Query rounding is another measured
quantization error. This score is exact over the declared integer representation,
not exact original float cosine and not ordinary Hamming. It therefore needs an
explicitly named optional metric/mode and a scope update before shipping. Existing
binary modes keep their present oracle and guarantees.

The codec can express magnitude: several bits can contribute to the same direction,
with different strengths. A dyadic scalar codec is a special case where dictionary
columns are powers of two along coordinate axes. The research step is to learn shared
correction directions instead of spending all bits on unrelated sign projections.

Train with separate fitting, validation and test queries. Construct hard pairs (x+,x-)
straddling each query's float top-k boundary, including filtered boundaries. Starting
from a scalar/rotated or fitted binary-decoder baseline, alternate binary code inference
and dictionary updates. Fit each added group of bits to remaining score/rank errors;
use a pairwise margin objective on S(q,x+) - S(q,x-), with margin derived from the
reference float score gap. Quantize dictionary weights and evaluate the actual hard
codes and integer query conversion before accepting a step. A decoder fitted only
for squared reconstruction error is an essential ablation. New documents require a
query-independent encoding procedure, such as deterministic residual inference and
bounded coordinate descent; do not pretend a training-query score table is an encoder.
Measure that inference's cost and quality on documents excluded from training too.

An especially useful experimental objective is joint: minimize held-out boundary
inversions at a fixed code budget, then among equal-quality codecs minimize remaining
uncertainty per posting byte read. The proposed contribution is this combination of
rank-error correction, an integer binary decoder, and an exact bitmap execution plan.
It is not a claim that residual quantization, learned binary decoders or score-aware
losses were invented here. A literature search is not a proof of novelty.

### Exact execution, with no fixed candidate shortlist

For t_j = b_j when w_j >= 0 and t_j = 1-b_j otherwise, c_j = 2*b_j-1 gives

    sum_j w_j*c_j = 2*sum_j |w_j|*t_j - sum_j |w_j|.

Thus every code plane is still a document bitmap. Intersect it, or its complement
within the live filtered set, with the active mask. Add the coefficient by shifted
bit-sliced additions. This extends the scoring kernel; it cannot be achieved by
changing the existing encoder and retaining the current unweighted accumulator.

After reading a subset J, let P = sum_{j in J} w_j*c_j and R = sum_{j not in J}|w_j|.
Every full numerator is in [P-R, P+R], deterministically. Divide both endpoints by
the known positive sqrt(n). A document is discarded only when its upper bound is
strictly below the kth best current lower bound; retain score ties unless the ID
ordering proves they lose. Process all documents admitted by the filter. Order planes
by potential bound reduction relative to measured read cost, without changing the
score. Exact integer comparisons handle both the bounds and the final result.

The elementary bound can be loose and dense mask reads can remain expensive even
when few rows survive. Benchmark bytes, mask work, and the gather crossover; never
infer latency from survivor counts. Worst case is a complete scan of every code bit,
returning the same result. Refinement cannot recover information the codec discarded.

### Feasibility measurements, not results for the proposed learned codec

New standalone instrument: `.agents-workspace/tmp/float-free-probe/main.rs`.
Built with `rustc --edition=2024 -O`; results in `results-cosine.txt` alongside it.
Input is the existing `.agents-workspace/tmp/realrecall/glove.f32`: 1 183 514 base
vectors, d=25, first 100 of 10 000 query rows, k=10, no filter. Re-normalize each
input in f64. Exhaustive f64 cosine over the complete base is ground truth, ties
by ascending ID. No trainable parameters, no candidate selection and no float rerank.

For signed width b, encode z_i = round((2^(b-1)-1)*x_i). Query coefficients are
round(32767*q_i), a signed 16-bit symmetric grid. The integer dot baseline scores
Q dot z. The integer cosine baseline compares (Q dot z)/sqrt(z dot z) using sign
and u128 cross-products; all norms are nonzero on this corpus. Original floats are
read only for offline encoding and the reference oracle, not to score encoded rows.

| bits/component | packed code bits/document | integer dot recall@10 | integer cosine recall@10 | fully recovered cosine queries |
|---|---|---|---|---|
| 4 | 100 | 0.307 | 0.534 | 0/100 |
| 6 | 150 | 0.754 | 0.870 | 15/100 |
| 8 | 200 | 0.933 | 0.968 | 69/100 |
| 10 | 250 | 0.979 | 0.986 | 86/100 |
| 12 | 300 | 0.997 | 0.996 | 96/100 |

Packed lengths are arithmetic b*d, not measured index storage: the instrument uses
unpacked i16 rows and a u64 norm array. An implementation that caches the norm must
count it, along with forward/inverted duplication, dictionary storage, padding and
index overhead. GloVe's low d matters: 12 bits/component is 9216 bits at d=768,
not 300. These results are not evidence of 99% recall with a 300-bit high-dimensional
code. Normalizing the decoded code helps here at 4 through 10 bits, but slightly
hurts at 12; do not turn that into an unconditional claim.

A progressive integer-dot scan additionally matched exhaustive integer top-10 on
the first three queries at each of the five widths, 15 comparisons. It uses offset
codes, complements negative-query coordinates and sums high-to-low bit planes. The
remaining bound is (2^remaining_bits - 1)*sum_i |Q_i|; pruning keeps equality. For
12-bit rows, summed survivors over those three queries after each plane were
3 550 542, 3 549 389, 3 046 807, 618 729, 63 815, 7 208, 871, 210, 79, 44, 32, 30.
Those are per-document scalar-instrument counts, not bitmap read counts or speedups.
This test covers the dot bound only, not the learned codec's normalized bound.

### Next experiments and go/no-go conditions

1. At identical total bytes, compare current SimHash/Hamming, uniform scalar codes,
   rotated scalar codes, a reconstruction-trained binary decoder and rank-trained
   correction bits. Use GloVe only as reproduction, then representative high-dimensional
   embeddings. Report model bytes and any norm cache separately as well as in totals.
2. Ablate rank training, norm correction and progressive evaluation independently.
   First show a recall improvement from rank repair, then show useful execution cost;
   a winning scan does not establish a winning encoder or vice versa.
3. Test both held-out queries and held-out documents, filter strata, several seeds,
   near ties, negative scores and shifts in query distribution. Report per-query
   recall and intervals. The earlier 0.99 target is aspirational, not assured by the
   new design or by the low-dimensional probe.
4. Prove and property-test integer comparison/bounds, then compare every optimized
   result with exhaustive scoring of the same codes. A counterexample stops promotion.
   Reject the research direction if it cannot beat the strongest float-free baseline
   at matched total space, or if its rank gains vanish outside training.
5. Production promotion is a separate step: codec metadata, atomic code/norm writes,
   compaction, reopen, allocation budgets and complete workspace lint/test gates.
   Keep all instruments out of production source. No upstream source was changed.

Prior art consulted: [score-aware quantization](https://proceedings.mlr.press/v119/guo20h),
[residual binary-code learning](https://www.ecva.net/papers/eccv_2018/papers_ECCV/papers/Fatih_Cakir_Hashing_with_Binary_ECCV_2018_paper.pdf),
and [weighted bit-sliced arithmetic](https://cs.umb.edu/~poneil/DenisRinfretThesis.pdf).
They establish overlap in the ingredients; this proposal has not established
publication-level novelty. The new learned method is unimplemented; the measurements
above are feasibility controls, not a mislabeled evaluation of it.


## 2026-09-20 -- Keeping bitmap arithmetic and exactness together

Follow-up request: propose a representation or executor that preserves cheap bitmap
math and exact top-k after the residual-decoder experiment. No production code was
changed. Two distinct meanings of preservation must remain separate: exactness of
a newly defined compact-code score, and preservation of the previous decoder's
particular ordering. Neither means universally preserving original float rankings
after lossy compression.

### Constrain the learned score to small integer query coefficients

The direct bitmap-compatible design stores c_j in {-1,+1} per document and emits
a_j(q) in {-1,0,+1} per query. Let m count nonzero query coordinates and M count
coordinates where the document sign matches the requested query sign. Then

    score(q,c) = sum_j a_j c_j = 2 M - m.

For positive query coordinates add the document's positive posting plane; for
negative coordinates add its complement within the live/filter mask; skip zero
coordinates. These are unit bitmap additions. For a fixed query, maximizing M
exactly maximizes the declared score, including deterministic ties. No stored
document norm, floating-point score or wide query-specific multiplier is involved.
The query encoder may be asymmetric with the document encoder; its greater
complexity is paid once per query. The stored document code remains B bits.
Cosine between these binary document and ternary query codes has the same ordering
because their norms are sqrt(B) and sqrt(m), constant across documents. An all-zero
query has tied dot scores and must use the normal ID tie rule, not divide by zero.

A more expressive screen should allow coefficients {-3,-2,-1,0,1,2,3}. Split each
absolute coefficient into its two binary magnitude bits. Let M0/M1 count requested
sign matches in the low/high magnitude bit groups and m0/m1 their query sizes.
Then the exact score is

    2*(M0 + 2*M1) - (m0 + 2*m1).

Rank by M0+2*M1: two unit-count accumulators and one shifted addition. The unsigned
rank key lies in [0,3B]; at B=256 this requires ceil(log2(769))=10 bit planes. The
ternary key lies in [0,B], requiring nine planes at B=256. These are derived widths
and operation shapes, not latency measurements. Posting reads can be shared when
a coordinate appears in both magnitude groups. The existing Slice shift-add and
carry-save components provide arithmetic vocabulary, but no new score mode or
query encoding has been integrated with them.

Training must constrain the actual deployed integer score from the start: train
both document bits and the asymmetric query encoder on teacher rank violations,
with a query active-coordinate budget and measured bitmap-work objective. Rounding
the previous unrestricted decoder after fitting does not accomplish this. Query
zeros allow uncertain/unhelpful coordinates to abstain; the seven-value alphabet
adds two magnitude levels beyond unit voting. Neither benefit has been shown to
retain the residual decoder's measured recall. This is a new metric, requiring an
explicit name and contract, not an optimization of existing Hamming or decoded
cosine. The accuracy-versus-cost experiment remains unscheduled.

The ingredients have precedents: [Asymmetric Binary Coding for Image Search](https://ieeexplore.ieee.org/document/7915734/)
learns different binary mappings for queries and database vectors;
[Ternary Hashing](https://arxiv.org/abs/2103.09173) studies ternary encodings and their
bitwise evaluation. These sources do not establish performance for the specific
binary-document/small-integer-query bitmap design above. No novelty claim is made.

### Preserve the existing decoded metric with a deterministic certificate

An alternative keeps its integer dictionary, codes and exact norm cache unchanged.
For one query, write w=Delta*a+e, with integer Delta and small integer a. For every
sign code c, E=sum_j abs(e_j) gives the deterministic bound

    Delta*(a dot c) - E <= w dot c <= Delta*(a dot c) + E.

Divide by the document's exact decoded norm to bound its existing cosine score.
Use exact seed scores or valid lower bounds to establish a kth threshold; discard
only documents whose upper bound is strictly below it. Refine uncertain documents
using the full integer scorer over retained codes, or increase coefficient
precision. There is no fixed-size candidate shortlist, probability of failure, or
original-vector rerank. The full score is representable from the retained data,
so fallback to complete integer scoring always resolves the encoded ranking.
Worst-case work can still be a full scan.

Per-document division/extraction across all N would repeat an earlier cost. For a
norm stratum n in [n_min,n_max], upper-bound t/sqrt(n) by
max(t/sqrt(n_min),t/sqrt(n_max)). Given a threshold, this becomes an integer cutoff
on a dot c, implemented by bit-sliced comparison intersected with the stratum and
filter masks. Compare with integer squared cross-products and explicit signs;
production must not prune using rounded sqrt results. Norm strata introduce layout
or membership-storage cost, which must be charged in an executor benchmark.

A preliminary candidate-count screen used the saved seed-7 residual-decoder
fixtures, their first eight held-out queries, all-live filters, k=10, and 256
approximately evenly spaced documents for an exact seed threshold. It compared
signed coefficient precisions 3/4/5/6/8 bits. Delta is a power of two, chosen so
rounding w/Delta fits the signed positive cap 2^(p-1)-1. There are 16 hypothetical
equal-cardinality norm strata, made by stable sorting the cached norms. This screen
uses transient dense arithmetic and float64 ratios with a conservative 1e-6 margin
for counting survivors; it is not the proposed integer bitmap implementation or
an exact-executor validation. All actual encoded top-10 IDs survived every screen,
and every integer numerator was bounded by its computed upper numerator.

The first attempt exposed a large constant coefficient: COCO's first residual bit
is +1 for every document in these test fixtures. Its average absolute query weight
is about 56.5 million, while the next-largest mean coefficient is about 2.65 million
for B=256. Scaling every coefficient by that outlier makes 3-6 bit bounds useless.
The same exact treatment generalizes to a nonconstant outlier: isolate the largest
absolute-weight coordinate j, split documents by c_j, and retain w_j*c_j as a
constant offset in each sign group; round only the remaining coefficients. The
split uses an existing posting and its live complement and loses no information.
It is not safe to assume a test-fixture constant remains constant after updates.

After this single-coordinate split, mean survivor fractions with the seeded
threshold and 16 norm strata were:

| Coefficient precision | GloVe B=256 | COCO B=256 | COCO B=512 |
|---|---:|---:|---:|
| 4 bits | 91.86% | 99.63% | 100.00% |
| 6 bits | 25.70% | 42.72% | 89.61% |
| 8 bits | 8.10% | 8.71% | 12.87% |

For COCO B=256 at eight bits, the rounded varying coefficients contain a mean
399.5 set magnitude bits per query, versus 2338.25 for the original full query
coefficients including the isolated bit. This counts one-bit shifted addends,
not CPU instructions, posting reads, allocations or speedup. With just one global
norm interval the same method retains 77.55%, instead of 8.71%; norm handling is
load-bearing. Using the true kth threshold supplied free retains 0.40% with 16
strata, but that is an optimistic diagnostic, not an attainable initial threshold.
These are eight-query, one-seed, unfiltered construction checks. Filtered behavior,
stratum maintenance, measured memory and wall time remain untested.

Crucially, 9% surviving documents can still occupy nearly all uint64 posting words.
A hybrid switch to packed-code integer gathering is therefore part of the credible
execution design. Keeping all late refinement as dense bitmap work would not inherit
a 91% arithmetic reduction. It remains unknown whether the coarse scan, sign-group
and stratum comparisons, and survivor gathering beat the existing packed scan.

Incremental precision is established, for example in the official
[RaBitQ incremental estimation documentation](https://vectordb-ntu.github.io/RaBitQ-Library/rabitq/estimator/).
The certificate proposed here is the deterministic L1 remainder bound on the
already stored integer decoder; it is not a claim that an approximate distance
estimator alone recovers original float rankings.

Reproduction: `coarse_bounds.py` and `coarse_bounds_offset.py` under the existing
`.agents-workspace/tmp/decoder-experiment` directory, using its isolated Python
and NumPy environment with OPENBLAS_NUM_THREADS=4, produce `coarse-bounds.json`
and `coarse-bounds-offset.json` plus the corresponding logs. Input dataset/split,
code construction, integer dictionary and norm caches are those recorded in the
preceding experiment entry. No executor timing was performed for this follow-up.

## 2026-09-20 -- Encoder redesign is unconstrained by an installed format

The maintainer clarified that the product has never shipped and the encoder and
decoder may be redesigned completely. Preserving the experimental residual
codebook or its decoded-cosine ranking is therefore not a requirement. The
certified coarse-decoder screen above remains a possible baseline optimization,
not the architecture that must be preserved. This entry is a proposed research
construction, not a shipped implementation or measured accuracy claim.

Prioritize a sparse unsigned representation, extending the preceding small-query-
coefficient idea. Let D be a feature universe, S the fixed number of active features
per document, and R the maximum number selected by a query. A document encoder
outputs a binary set b(x) with exactly S active positions. A separate query encoder
outputs a(q) in {0,1,2,3}^D with at most R nonzero positions. Define the deployed
score directly as sum_j a_j(q)*b_j(x). There is no reconstructed dense vector.

For Q0={j: a_j has its low magnitude bit set} and Q1={j: a_j has its high bit set},

    score(q,x) = |b(x) intersect Q0| + 2*|b(x) intersect Q1|.

The bitmap path is two unit-count accumulations and a shifted addition. With
fixed document activity, the cosine of these stored codes has exactly the same
ranking as this score: its denominator sqrt(S*sum_j a_j^2) is query-constant.
No per-document norm cache is required. Nonnegative weights also avoid forming
dense complemented posting lists to reward absence, a cost hidden by a proposal
that concentrates only on signed coefficient bit width.

Illustrative, uncalibrated shape: D=4096, S=24, R=32. A forward list of 24 feature
IDs requires 24*12=288 bits, or 36 bytes if tightly packed. This is forward payload
only, excluding the inverted index, document IDs, metadata, alignment and shared
models. The logical binary code is 4096 bits, not 288 bits; confusing its dense
and sparse representations would hide the storage tradeoff. Current forward
layout/gather behavior would need measurement or redesign before treating these
36 bytes as a runtime storage figure. The score lies in [0,3*min(S,R)]=[0,72], so
its final integer rank key takes seven bit planes. These figures are arithmetic
consequences of a candidate shape, not measured tuning constants.

Fixed S gives average posting density S/D ( 0.586% for that example ), averaged
over feature lists. It does not guarantee every posting is rare, any bound on
query-selected list popularity, or a speedup. Joint training should penalize
popular uninformative features and measured query work, while measuring the recall
cost of those penalties. The relevant runtime quantities are admitted posting
entries, occupied words/containers, bytes decoded and accumulation work; logical
sparsity alone is not an execution benchmark.

All nonzero-score documents lie in the union of the query's selected postings.
Intersect that union with the user filter and rank its members exactly. If fewer
than k admitted documents have positive score, fill from the admitted zero-score
set in deterministic ID order. Any further skipping must use a valid upper bound,
and retain ties as required by the API. Thus sparse candidate generation is exact
for this declared score; it is not an approximate shortlist. Worst-case work may
still reach the entire filtered corpus. The original float ranking remains an
offline accuracy target, not a promise recovered by redefining the metric.

Train document and query encoders jointly against original-vector rank violations,
using hard negatives and the actual hard activity/weight constraints in the forward
training pass. Train a shared document encoder that can encode unseen inserts,
not only a free table of training-document codes. Frozen/versioned encoder pairs
must define an index's code space; changing that space requires explicit re-ingest
or access to upstream source embeddings, since retained codes cannot generally be
re-encoded into an unrelated new feature space. Training may use original vectors;
serving retains only codes and shared models.

A useful next experiment is an ablation: sparse binary document/query overlap;
the same representation with {0,1,2,3} query weights; then rank and measured-work
training. Compare both with dense small-integer-query codes, the existing residual
baseline, and stronger quantization controls. Sweep S/D/R under matched total
physical storage, including forward and inverted forms and shared models. Use
held-out documents and queries, realistic filters, complete integer-score oracles,
and actual bitmap/gather timings. The success criterion is a better recall/bytes/
latency frontier, not a gain over SimHash alone. Sparse codes could lose recall
or require too many active features to win; that is the central unmeasured risk.

This clarification changes the research direction, not the current implemented
contract. No production metric, API or persisted format was changed in this turn.

## 2026-09-20 -- Upstream prescription: fail-closed plans and bounded streams

At the maintainer's explicit request, wrote the prescription bundle under
`../yesno/.agents-workspace/tmp/haiiie-sparse-read-prescription-20260920/`.
`PRESCRIPTION.md` is the upstream-facing deliverable; the bundle also contains
minimal and combined patches, an isolated reference workspace, a benchmark probe,
raw CSV, fault-reproduction logs, and validation status. Original upstream source
was not edited. SHA-256 checks confirmed the three copied source files still match
the originals at checkout `85a41c2`; no actual upstream gate was run.

The prior source-level error-propagation concern is now reproduced at the index
iterator boundary. A reopened 16-chunk fixture with a synthetic error at item 0
makes the original planner report success, failing the new regression. With
`let (ck, cref) = item?`, errors at items 0, 3 and 15 propagate. The injection
models the real iterator's error-then-termination shape; it is not physical index
corruption. The prescription requests the minimal correctness fix independently
of the performance feature and a separate audit of other discarded errors.

The reference adds a half-open chunk-prefix-range stream, restricting both the
B-tree scan and MVCC overlay scan before planning. It preserves tombstones, reader
pins, eviction checks and checked payload reads. Tests compare old/new snapshots
with an independent BTreeSet oracle, including gap insertions, deletes, an updated
chunk, empty/invalid bounds, absent keys, the final prefix endpoint, cardinality
iteration and seek bounds. Additional integration acceptance cases are explicitly
listed in the prescription rather than claimed as already tested.

Measured construction: one persisted key with 1024, 4096 or 16384 chunks at even
prefixes; 24 positions per chunk, position j = 17*j + prefix%7. Checkpoint, close,
reopen and warm all payloads; perform 32 deterministic narrow lookups per arm per
repetition, five repetitions with rotated arm order, consuming 1 or 32 populated
chunks. Each lookup checks count and ordinal sum against an independent generated
oracle. Compare fresh full planning, fresh bounded planning and existing cached
KeySource plan reuse. Timing includes open/seek/payload enumeration and equal
oracle work, excluding setup, warmup and cached-source initial construction.

For one-chunk lookups in a 16384-chunk key, repetition means are
440.398-440.835 us fresh full, 1.068-1.239 us bounded, and 4.375-5.023 us cached full.
At 1024 chunks the cached control wins: 0.509-0.536 us versus bounded
0.820-0.848 us and fresh full 26.488-26.655 us. These are warm isolated read
microbenchmarks on Linux aarch64, Rust 1.97.1 release, not haiiie query timings,
per-lookup percentiles, or measurements of the proposed encoder. Full table and
construction travel together in the prescription and raw CSV.

Source inspection also found `KeyStream::seek` advances through every skipped
plan entry after locating the target, to maintain `disk_remaining`. This is a
separate candidate optimization; the reference does not change it, and the
benchmark does not isolate its causal cost. Reusing current plans remains the
first option where its lifetime and memory cost fit. Sparse container adaptation,
weighted scoring, encoder training, forward layout and sparse deletion remain
haiiie work, not prerequisites to demand from upstream.

Validation: isolated reference `cargo fmt --all --check`, strict workspace Clippy
with all targets/features, and workspace tests passed ( 1142 passed, zero failed
or ignored, including doc tests ). The workspace contains copied yesno-core and
the probe only; this does not establish that upstream's full Cargo/PostgreSQL gate
is green. The baseline fault test failed as expected. All 90 benchmark rows
completed with oracle checks. Prescription links, table values against raw CSV,
original source hashes, slug citations and whitespace were checked.


## 2026-09-21 -- Expression-math prescription after upstream map fusion

Wrote a new upstream prescription and working standalone probe under
`../yesno/.agents-workspace/tmp/haiiie-expression-math-prescription-20260921/`.
`PRESCRIPTION.md` specifies implementation order, exact count semantics, protocol
limits and acceptance tests. `RESULTS.md` retains the complete measurement table.
Upstream is independently editing mapped-select handling, so the baseline evaluator
was copied verbatim from commit `7ad2a17`. Its source fingerprint and the unchanged
core/wire dependency fingerprints travel with the results. No upstream source or
gate was edited or run. Only the authorized scratch bundle and local work records
were written.

The first request is expression normalization: `map(map(V, f(_)), cardinality(_))`
currently falls back to constituent extraction although its direct-map spelling
uses fusion. A narrow working normalization delegates to the unchanged evaluator.
For two intersection-count vectors over 256 interleaved constituents with 24 of
4096 features each, five warm single-evaluation repetitions after checkpoint/reopen
measured 7535.73-7553.95 us nested, 75.49-76.89 us direct, and 75.47-79.04 us with
normalization included. All complete results matched independent BTreeSet
intersections. The bundle records the deterministic feature/query construction.

The remaining requests are native container counting, query-driven interleaved
row traversal using the already implemented bounded streams, a shared full-scan
alternative for broad queries, and explicit sharing of sibling count terminals.
The required two-bit score is count(low) + 2*count(high), with overlap counting
in both planes. The current wire grammar has no integer add/multiply or multi-result
sharing contract; the benchmark computes two existing expressions and the reference
returns the same two count vectors. Document constituents must be tiled within the
4096 wire arity limit. Scoring/top-k and the new encoder stay in haiiie.

Construction for native counting: 4096 features, sparse24 documents at tile sizes
512 and 4096; separate 512-document dense50 and contiguous512 stress fixtures;
both interleaved and blocked layouts. Sparse containers achieved arrays, dense
containers bitmaps, and contiguous fixtures runs. Query support is 32, 512 or 4096
with low-only/high-only/both membership cycling across a deterministic feature
permutation. Build, commit, checkpoint, close, reopen and warm; check every arm's
whole output against independent intersections before timing. Five repetitions
of three complete two-vector evaluations, with rotated arm order, produce ranges
of repetition means in microseconds per tile. Setup, oracle and query-mask
preparation are excluded; the current evaluator still performs its normal AST
lowering inside timing. Resident references preload input; snapshot references
include their source planning and checked reads.

On the sparse 4096-document tile with 32 query features, current direct maps took
604.33-612.07 us, a shared resident scalar scan 183.71-185.31 us, selective resident
counting 2.54-2.85 us, and selective snapshot counting 24.78-26.36 us. On the blocked
512-document dense stress fixture with 32 query features, snapshot native
AND/popcount took 16.01-20.01 us against current maps at 40406.01-40441.58 us.
Blocked run counting uses interval rank differences instead of ordinal expansion.
These are warm isolated math microbenchmarks on Linux aarch64, Rust 1.97.1 release,
not production query latency or encoder recall. All 480 native-count timing rows
and 45 normalization rows are retained, including outliers and losses. A broad
query on the 512-document sparse tile makes selective resident traversal slower
than the shared resident scan, so no unconditional selective strategy or unmeasured
crossover constant is prescribed. Prefix addresses also matter: 32 selected
features touch 32 of 256 possible chunks at 4096 documents, but 31 of 32 at 512;
the latter mainly saves work inside payloads rather than payload reads.

The reference uses bounded feature-domain tables, two outputs and a restricted
aligned-word fast path; it is not a general checked view API. The prescription
requires upstream boundary/overflow, binding, error, allocation and workload
coverage before integration. Probe formatting, strict workspace/all-target/all-
feature Clippy and all seven tests passed. The baseline's five copied tests and
two new independent tests are distinguished in VALIDATION.md; neither these nor
the benchmark certify upstream's full gate. No test oracle was weakened.

Also reconciled the previous correctness request: current upstream keystream.rs
propagates index items with `?`, and upstream's own 2026-09-20 journal records real
corruption coverage plus passing Cargo/PostgreSQL gates for commit `5acfa3c`.
This is source verification and attribution of upstream's gate record, not a new
local gate run. The previous posting-plan error backlog entry is closed accordingly.


## 2026-09-23 -- the remote-store question has two peer groups, and naming them is most of the answer

Asked what a server `SetStore` backend would be compared against. The answer needed
the question corrected first, so the reasoning is recorded in
`DESIGN/server-setstore-comparison.md` rather than here.

The short form: "a server SetStore" names two architectures with **disjoint** peer
groups. Remote store with a local scorer belongs to the decoupled compute/storage
search class -- Quickwit, Elasticsearch's frozen tier, ClickHouse over S3 -- and
haiiie is not a member of it, because every system in that class works by pushing a
predicate down or caching byte ranges and `SetSnapshot` exposes neither: its six
methods are each scoped to one key and none accepts a predicate. That is the same
conclusion the Flight probe reached by measuring payload, arrived at from the API
surface instead.

Remote store with the scorer beside it is the current product with the network
moved, and its peers are the ordinary distributed vector systems. Two are worth
reading: Milvus executes queries on QueryNodes that load sealed segments from object
storage, and **Vespa's two-phase query protocol transfers only top-k summaries
precisely so data for losing hits never crosses the wire**. An independent system
reached *query in, top-k out* as a protocol design while haiiie reached it as the
only boundary its payload arithmetic allows; that convergence is the part worth
keeping.

One consequence for this project's own numbers. haiiie's filtered query is 0.365 ms
at 1 048 576 documents, which is the order of a datacenter round trip, so the FAISS
filtered-recall advantage survives a server deployment as an **accuracy** result and
not as a **latency** one. The figure that would dominate a server comparison is the
p99 of 83.18 ms under a concurrent writer -- nineteenfold its own 4.24 ms median at
2 097 152 documents, and larger than every latency in the FAISS tables combined.

FeatureBase, formerly Pilosa, is the closest structural twin -- a distributed bitmap
database with a `TopN` terminal, which is the candidate-aware server terminal the
Flight entry says haiiie would need. Its community edition is archived, so it is
prior art to read rather than a benchmark target.

Nothing was built and nothing was measured. The external claims are read from vendor
documentation, cited in the note, and must not be requoted as measurements.

## 2026-09-23 -- Ingestion plan after the FAISS comparison

The maintainer asked for an improvement plan after the independent comparison.
The relevant measurements are in `.agents-workspace/tmp/faiss-compare-20260923/`.
Arm B indexes 96,903 COCO-512 documents using the fixed 500-sign plus 12-bit norm
codec and seed-7 model. Its sequential Rust benchmark spends 27.5 seconds in
`ResidualModel::encode_document`, 6.2 seconds in Writer put/flush/commit, and
0.6 seconds in checkpoint: 34.3 seconds total, excluding fit and refresh_stats.
The matched-fit OPQ64/PQ64 arm's add takes 1.023 seconds with twenty FAISS
threads; the haiiie arm encodes and writes on one thread. This is a large real
performance gap, but not an equal-thread or equal-durability comparison.
The separate FAISS persistence script times write_index to /tmp, without an
explicit fsync or reopen, so it does not establish a crash-durable baseline.
Keep both in-memory add and durable ready-to-query build times in the next run.

The binary-code Arm A is a separate target: 1,048,576 identical 256-bit codes,
37.4 seconds ingest plus 0.84 seconds checkpoint, versus 0.011 seconds for
IndexBinaryFlat add. Optimizing the residual encoder cannot affect that arm.

Parallelism is the first low-risk experiment, but cannot explain away the
whole gap. Under perfect scaling of encoding alone, leaving the measured
serial write and checkpoint unchanged and not overlapping phases, the Arm B
arithmetic is 27.5/8 + 6.2 + 0.6 = 10.24 seconds for eight workers and
27.5/20 + 6.2 + 0.6 = 8.175 seconds for twenty. Zero encoder time still leaves
6.8 seconds. These are arithmetic bounds for that staged benchmark, not timing
predictions; a producer/writer pipeline can overlap phases but cannot eliminate
the write work.

### 1. Make the unchanged encoder cheap before changing the codec

`haiiie-embed/src/residual.rs::encode_document` has two distinct hot loops:
500 sequential residual sign decisions and a decoder reconstruction used only
to calculate the integer norm. The residual sign decisions depend on earlier
ones, but documents are independent. Add a bounded batch encoder with worker
scratch reuse, keep output order stable, and sweep 1/4/8/20 workers against the
same serialized model. The pass criterion is equality of all 64 output bytes
for every document, not merely equal recall. Include near-zero dot products,
norm-code rounding boundaries and invalid vectors in regression coverage.

An initial reading of "two-entry residual atoms" suggested sparse coordinates;
that was wrong and was corrected during this review. The two entries are the
positive and negative atom. Parsing the actual comparison model confirms all
500 atoms have 512 nonzero coordinates. There is no zero-skipping optimization
here. Do not change FP reduction order or enable fused/reassociated arithmetic
without checking code equality; a sign decision changes the subsequent path.

The norm loop currently iterates output dimensions first and reads
`decoder[sign * width + dimension]`, a 1,024-byte stride on this 512-dimensional
signed-i16 decoder. Reorder it to visit each decoder row contiguously and add or
subtract into reusable integer component accumulators. Every component and
prefix is bounded by 500 * 2,047 = 1,023,500, so signed i32 accumulation is safe;
square after widening and retain the validated i64 bound on the sum. Integer
addition permits exact vectorization without perturbing codec decisions.
Measure this separately from sign selection. Only if it remains material,
benchmark shared nibble lookup tables: 125 groups * 16 patterns * 512 dimensions
* 4 bytes = 4,096,000 bytes, versus 32,538,624 bytes for 62 full byte tables
plus the final four-sign table ( corrected the initial table-size arithmetic
before completing this entry ). This trades additions for cache footprint and
is an experiment, not a chosen implementation.

Service integration belongs in `haiiie-grpc/src/service.rs`: encode independent
puts in bounded CPU-worker batches, then apply all puts, deletes and attributes
in original request order through one writer. Preserve repeated-ID semantics,
message/flush boundaries and the single-writer discipline. Run CPU work off
Tokio reactor threads and bound queue bytes as well as worker count. Transient
input floats are released after their codes are produced; no float side-store
is introduced. Once both stages are measured, overlap encoding of the next
batch with committing the current one using backpressure.

### 2. Stop maintaining binary-only views for residual indexes

`haiiie-core/src/index.rs::Writer::put` writes FWD, DIM, ZPLANE and invalidates
STAT for every code, including model-bound residual rows. Residual row scoring
uses FWD plus filter admission and does not consume DIM or ZPLANE. At roughly
half density a 512-bit residual row emits about 256 forward inserts and another
256 inverted inserts before weight planes, liveness and statistics operations.
Omitting unused views therefore removes approximately half those point writes;
that is an operation-count estimate, not a measured 2x speedup.

Make forward-only residual storage an explicit metadata capability and audit
core binary-query entry points as well as gRPC: the generic embedded API must
not silently answer a binary query using missing posting lists. Creation,
reopen, overwrite, deletion, compaction and stats handling must agree on the
layout. Code, LIVE, ATTR and model identity remain one consistent snapshot.
Ordinary binary indexes retain the views their selected query paths need.
This also makes physical residual storage better match the advertised 64-byte
payload budget. Deduplicate repeated per-admission-block STAT invalidation
within a batch on layouts that still need it, if its profile warrants the work.

### 3. Ingest packed containers instead of expanding every set bit

The structural storage target is the per-bit mutation representation. A residual
forward container is 8,192 bytes holding 128 complete 64-byte rows. At half
density those bytes currently arrive as approximately 32,768 separate forward
insert operations. Build the final bitmap words directly from a bounded tile of
codes; build LIVE/ATTR and, for binary indexes, transposed DIM/ZPLANE containers
in the same tile. Publish the tile atomically with ordered last-write-wins
behavior. Operation reduction alone is not a speedup claim: include mask
construction, sorting, WAL bytes, replay cost, checkpoint and memory in the
measurement.

Existing upstream `WriteBatch::store_set` provides a whole-key image control
for a fresh offline import. It deletes the whole key first, so invoking it per
tile on the shared FWD key would erase earlier tiles. A bounded incremental
loader needs a real chunk image or masked patch operation, with base-version or
in-lock update semantics where necessary to prevent lost writes. This belongs
upstream as general set storage, and a prescription needs a working prototype
and measured benchmark before delivery. Use a fresh offline namespace for the
initial current-API experiment; do not introduce an unbounded whole-index
buffer or a second permanent code store.

`merge_set` is not that primitive. Current upstream lowers it into ranges or
point inserts. Its previous half-dense run-fold measurement was only 2x, and
there is no reason to repeat that abandoned approach under a new name. Also
preserve the known distinction between chunk-image live replacement and replay
union: an upstream patch must prove that crash recovery produces exactly the
same container as the live commit. WAL fsync and snapshot atomicity remain part
of the required behavior.

### Measurement and adoption gates

Keep both original corpus arms, fixed serialized model, ID order and code
bytes. Measure encode-only, pre-encoded ingest, combined streamed ingest,
checkpoint and reopen-ready build. Repeat at matched thread counts and at each
engine's best measured count; separate fit/training from add and include equal
attribute/filter work in comparable storage arms. The current benchmark's
refresh_stats is outside total_build_s, which should be explicitly accounted
for whenever ready-to-query construction requires it. Record bytes allocated,
peak memory, operations and WAL bytes per document, plus query p99 with a
writer active; larger batches cannot be called an improvement solely from
throughput if they inflate memory or reader stalls.

Adopt encoder changes only with byte equality to the retained slow encoder.
Adopt storage changes only after reopened row equality, exact top-k/filter
agreement, overwrite/delete and repeated-ID tests, and crash-boundary checks
for any new upstream operation. Retain the original writer as an oracle.

Priority: benchmark contiguous integer norm reconstruction and bounded parallel
encoding first; remove unused residual views next; then prototype packed-chunk
bulk ingestion for the remaining storage ceiling and the binary Arm A gap.
No new speedups were measured in this planning pass. The plan is queued in
TODO.md. No production source or upstream source changed.


## 2026-09-23 -- Storage-format opportunity after the encoder first pass (code inspection, not timing)

The model-bound residual query reads `FWD`, `LIVE` and filter `ATTR` through
`Index::row_search`; it does not use binary `DIM`, `ZPLANE` or `STAT`. The
current writer nonetheless emits those binary views because `Writer::put` and
`delete` do not branch on the metadata's model identity. This is a concrete
local storage-format opportunity: make model-bound indexes forward-only, keep
`FWD`/`LIVE`/`ATTR`/`META` in one atomic commit, and refuse ordinary binary
`Search::execute` and `explain` in core for that index kind. The gRPC service
already refuses binary search on a model-bound index, but the core API still
exposes the path and must not silently score from missing postings.

The arithmetic frame is **pending `Writer` batch operations per fresh 512-bit
put, before yesnodb applies or serializes them**, not resident bytes or
latency. For a code with `b` set bits and `h = popcount(512 - b)`, the current
path queues `b` forward inserts, `b` dimension inserts, `h` weight-plane
inserts, one LIVE insert and one STAT invalidation: `2b + h + 2` operations
before attributes. A forward-only path would queue `b + 1`, plus attributes.
At the illustrative `b = 256`, this is 515 versus 257 operations. This is
roughly half the write operations, **not a measured 2x speedup**. A delete
currently queues one forward range remove, 512 dimension removes, ten plane
removes, one LIVE remove and one STAT invalidation: 525 pending operations
for a 512-bit index, including absent IDs. Forward-only would queue two.
Actual WAL bytes, memtable cost, checkpoint time and reader stalls need the
end-to-end benchmark before making a performance claim.

A complete format change also branches `refresh_stats` (whose weight reads
would be invalid), offline compaction (which currently rebuilds DIM, ZPLANE
and STAT), overwrite differencing, and reopen validation. Binary indexes
retain all views. No upstream change is needed to omit redundant views; a
more ambitious packed-chunk writer would need an upstream atomic incremental
container operation, because today's set API expresses each forward bit as an
insert. The queued `residual-forward-only-storage` and
`bulk-packed-chunk-ingest` items in TODO.md track those separate steps.


## 2026-09-24 -- a plan for Flight overhead, and the arithmetic that reorders it

Asked for a plan to reduce Flight protocol overhead. It is in
`DESIGN/flight-overhead.md`; what belongs here is the two findings that changed
its shape, both from reading upstream's current source rather than the surface
the 2026-09-23 probe measured.

**Most of the pushdown evaluator already exists, and the gap is one wire
opcode.** `yesno-flight` carries `SetExpr` with server-side `cardinality` and
`lower`, plus `vec_int` and `vec_int_batch` evaluating integer
intersection-cardinality vectors against a snapshot -- `vec_int_batch` sharing
one packed-key traversal across sibling vectors, which is the shape haiiie's
bit-sliced accumulator wants. Upstream states the gap in its own source: **the
wire format deliberately has no multi-result opcode**, so that entrypoint is
in-process only. Asking to expose a shipped and tested evaluator is a much
smaller request than this project has made upstream before, and it is explicitly
**not** the M9 `view_count` prescription declined on 2026-09-19, which asked for
a new counting primitive on an argument rather than evidence.

**The arithmetic disqualifies the obvious build order.** Grant the two
payload-and-request levers perfect success -- container-shaped payloads at zero
expansion, one request, no protocol cost. A 2 097 152-document query still moves
**30.9 MB**, against an embedded query that completes in **8.2 ms**. Transfer
parity alone then needs **3.77 GB/s ( 30 Gbps )** with nothing left for
serialization or scoring, and a realistic quarter-budget needs **15.1 GB/s**.
At 10 GbE the transfer is **24.7 ms**, three times the whole embedded query; at
100 GbE it is 2.5 ms.

So those two levers convert a catastrophe into a 3x loss on ordinary Ethernet,
and cheapest-first would spend the effort while leaving the scoring question
untouched. **The earlier note's "not a member of this class" verdict is
bandwidth-dependent rather than absolute**, which is a more useful and more
falsifiable statement than the one it replaces.

The plan therefore sequences the pushdown prototype **first**, against the
in-process `vec_int_batch` with no wire change at all: if a local harness
driving that evaluator cannot beat the embedded scan, no wire opcode will, and
the remaining levers are bulk-path work only. Nothing is built, nothing is
measured, and nothing is filed upstream -- a prescription is held here until it
carries a working implementation and a benchmark, and this has neither.

There is still **no measured need for a remote store at all**. The gap is the
same one the cluster-model and server-setstore notes leave open: no corpus size
or query rate at which one node stops serving has been established.

The final haiiie gate passed after formatting: workspace Clippy with all
targets/features and warnings denied, workspace tests ( 177 defined ), and
every structural check. The first gate pass found only Clippy's grouping of a
deterministic test seed; it was corrected before the passing run.
The measured encoder source file has SHA-256
`c8aaf95ee0ffae0265858dfe6f67ae2fc1c14c56828804846fe4df1ad2775507`
at this uncommitted worktree state; upstream's runtime code matches the proven
`f7f9daf` commit beneath later documentation-only commits.

## 2026-10-03 -- Consolidate design notes and the chunk-patch prescription

The five source files named below are folded here in full so their measured frames, construction details and decision criteria remain recoverable. Their status and recommendations are historical snapshots from when they were written. For current product behavior and open work, read README.md, ARCHITECTURE.md and TODO.md. In particular, the later yesnod peer channel supersedes the notes that say a served SetStore is unbuilt, and the packed-chunk prescription was subsequently implemented upstream. Earlier journal entries that name these paths now point to the archived sections below by their original filenames. Only Markdown heading depth and one relative cross-note link are adjusted in the transcriptions.

### Archived source: `DESIGN/sublinear-exact-search.md` -- Sublinear exact search

Original: 462 lines; SHA-256 `2752525f82a6eef2a208bc3f686e951dc96d49dc2fbb03b6689213547eab5cec`. Transcribed on 2026-10-03.

### Sublinear exact search over binary codes

**Status: research, nothing built, nothing scheduled.** No line of `haiiie-core` changed
for it. It is written down because the question -- *the codes are zero-one vectors, so is
there something better than a graph index at large N?* -- is the obvious one to ask, it
has a real literature, and the answer turns on a single measured property of the corpus
that nobody had measured here.

The short answer: **one method survives** -- multi-index hashing -- and on GloVe it is
**1.6 to 6.5 times slower than a brute-force scan** at every corpus size this machine can
hold, crossing over somewhere between four and ten million documents, and never by the
order of magnitude that would close the gap to a graph index. Everything else in the
literature either abandons exactness or dies on one number: **a SimHash code has density
0.5033, and a balanced code has no rare terms.**

#### 0. Frames, stated once

Every figure below is: this machine, single-threaded, GloVe -- 1 183 514 word vectors of
25 components, the ann-benchmarks distribution -- encoded to 256-bit SimHash with seed
`20260915`, which is the same corpus, encoder and seed that produced the recall table in
`docs/recall.md`. 100 queries, k=10, exact Hamming top-k.

**The baseline is a brute-force popcount scan over a flat in-memory array: 1.31 ms.** It
is not haiiie's engine. That is deliberate -- the question is whether an *algorithm* is
sublinear, and the thing to beat is the best linear one, not a path that also pays
storage reads, a filter and a transaction. Any comparison between a number here and a
number in `README.md` crosses that frame and needs its own measurement first.

#### 1. The one number the whole question turns on

Every method in this literature is a pigeonhole argument, and every pigeonhole argument
is priced by the **Hamming radius at which the k-th neighbour sits**. Measured:

| k | min | mean | max | mean r/D |
|---|---|---|---|---|
| 1 | 11 | 31.0 | 52 | 0.121 |
| 10 | 14 | **38.7** | 60 | **0.151** |
| 100 | 19 | 46.4 | 68 | 0.181 |
| 1 000 | 30 | 56.0 | 76 | 0.219 |
| 10 000 | 47 | 68.4 | 86 | 0.267 |

For a random-projection code, r/D estimates `theta/pi`, so this is a statement about the
*corpus's angular geometry* and not about the encoder. It is therefore **invariant in the
code width**, which was checked rather than assumed:

| D | 64 | 128 | 256 | 512 | 1024 |
|---|---|---|---|---|---|
| mean r at k=10 | 6.5 | 17.2 | 38.7 | 81.3 | 168.0 |
| r/D | 0.102 | 0.135 | 0.151 | 0.159 | **0.164** |

It converges upward to `theta/pi` as the code gets wide enough to resolve the angle. So
**widening codes cannot buy a pigeonhole method anything**: the substring radius
`floor( r/m )` is unchanged and there are simply more tables to probe. The row-64 figure
is not an exception to that; it is quantization noise flattering a short code.

The k=10 000 row is there because it is what a **1-in-1000 filter** forces. To be sure of
ten admitted documents, a method that cannot see the filter must reach ten thousand code
neighbours, and the radius grows from 38.7 to 68.4 to do it. Section 5 prices that.

#### 2. Multi-index hashing

Norouzi, Punjani and Fleet ( CVPR 2012, TPAMI 2014 ). Split a D-bit code into m disjoint
substrings and index each in its own table. Two codes within Hamming distance r must
agree on some substring to within `floor( r/m )`, so probing every table at that radius
yields a candidate superset; verification is exact. It is the only widely cited method
that keeps haiiie's promise and claims sublinearity, and it has a reference
implementation. Substring length is chosen near `log2( N )`.

Counted exactly against the corpus rather than modelled -- the candidate set is
`{ x : min over substrings of the substring distance <= a }`, which one pass per query
gives as a histogram:

| m | substring bits | k | mean a | candidates | of corpus | probes |
|---|---|---|---|---|---|---|
| 4 | 64 | 10 | 9.2 | 1 183 514 | 100.00% | 1.4e13 |
| 8 | 32 | 10 | 4.4 | 28 435 | 2.40% | 2 427 371 |
| 13 | 20 | 10 | 2.5 | 141 693 | 11.97% | 11 834 |
| 16 | 16 | 10 | 1.9 | 261 232 | 22.07% | 3 239 |
| 32 | 8 | 10 | 0.8 | 886 883 | 74.94% | 237 |

**The two costs move against each other and there is no configuration where both are
small.** Few long substrings are selective, and the probe count `sum_{j<=a} C( s, j )`
explodes; many short substrings need only a small radius, but the candidate set is a
union of m balls and swallows the corpus. The best total at this corpus size is about
150 000 units against 1 183 514 documents -- an 8x reduction in *counted work*.

Counted work is not time. Built for real -- direct-address tables, the paper's stopping
rule, verification by popcount -- and timed against the scan:

| documents | scan ms | best m | MIH ms | ratio |
|---|---|---|---|---|
| 36 985 | 0.029 | 16 | 0.188 | 6.51 |
| 73 970 | 0.056 | 16 | 0.373 | 6.61 |
| 147 940 | 0.118 | 16 | 0.645 | 5.46 |
| 295 879 | 0.259 | 13 | 1.240 | 4.78 |
| 591 757 | 0.631 | 13 | 1.942 | 3.08 |
| 1 183 514 | 1.307 | 11 | **2.680** | **2.05** |

**Sublinear and slower, both true.** MIH's work grows as `N^0.52` and the scan's as
`N^1.0`; the ratio still favours the scan because every unit of MIH's work is a random
access and every unit of the scan's is a sequential one. The measured penalty is about
14x per unit. An algorithm that is asymptotically better and loses by a constant is the
normal case on modern hardware, not a surprise, and a counted-operations argument would
have concluded the opposite.

#### 3. Where it crosses, and how much that claim is worth

Per step, in the idiom `README.md` uses because an averaged exponent has hidden a knee
here before:

```text
    36 985 ->    73 970    N^+0.022
    73 970 ->   147 940    N^-0.276
   147 940 ->   295 879    N^-0.192
   295 879 ->   591 757    N^-0.634
   591 757 -> 1 183 514    N^-0.587
```

**It is not a power law**, and the reason is structural: the optimal m changes with N
( 16, 16, 16, 13, 13, 11 ), and each change is a discontinuity. The six-point fit gives
`N^-0.338` and the last two steps `N^-0.611`. Anchored at the last measured point:

| exponent | parity with the scan | ratio at 1e9 |
|---|---|---|
| `N^-0.338` ( six points ) | 9.9 M documents | 0.21, so 4.8x the scan |
| `N^-0.611` ( last two steps ) | 3.8 M documents | 0.033, so 30x the scan |

So the honest statement is **parity somewhere between four and ten million documents**,
and a billion-document figure spanning 5x to 30x over a brute-force scan. That second
column is an 850-fold extrapolation from the last measured point, which in this project
is a claim to be checked rather than a fact -- `README.md` has published two
extrapolations that later measurements contradicted. What would settle it is a real
corpus of ten million or more vectors; GloVe ends at 1 183 514 and a synthetic corpus
cannot answer it, because the whole quantity being extrapolated is the corpus's own
angular geometry.

Even taken at its best, 30x over a *scan* is not 30x over haiiie, and it is not the
100x-plus a graph index gets by not looking at most of the corpus at all. **`OVERVIEW.md`
says haiiie will not close the unfiltered billion-scale gap to HNSW by tuning. That was
an assertion; this is the evidence for it.**

Storage: the timed configuration used 522 MB of tables for 38 MB of codes, but that is
direct-address bucket arrays and is not MIH's real cost -- a hash table gives `m x 4`
bytes per document, so about 44 bytes against 32 bytes of code. Call it a doubling of
resident bytes, on an engine whose scan is already at this machine's memory ceiling.

#### 4. Dynamic pruning from information retrieval, and why the density kills it

A binary code *is* a bag of terms, so exact top-k over binary codes is the problem
MaxScore ( Turtle and Flood 1995 ), WAND ( Broder 2003 ) and Block-Max WAND ( Ding and
Suel 2011 ) were built for. All three are exact. haiiie already has the substrate they
need -- one posting list per dimension, a bit-sliced accumulator, per-Block statistics.
This is the family that looks like a free win.

It is not, and one measurement is enough to say so. Their leverage is the *essential
list* argument: terms whose maximum contributions sum to less than the threshold cannot
by themselves reach it, so a document appearing in none of the remaining lists can be
skipped unscored. Here every term contributes exactly 1 -- a set bit is a set bit -- so
the essential set has a fixed size `|q| - tau + 1` and the only question is how much of
the corpus appears in at least one of them. Measured, with every choice made in the
algorithm's favour: the threshold is the *true* k-th score handed over free, and the
essential lists are the rarest ones.

```text
posting lists          shortest 11.8% of the corpus, longest 92.5%
query weight |q|       129.3 of 256
threshold tau          112.0   ( 86.6% of the attainable maximum )
essential lists         18.3 of 129.3
documents not skipped  96.65% of the corpus
```

**3.35%, with a perfect threshold.** A balanced code has no rare terms: the shortest
posting list in this index still holds an eighth of the corpus, so eighteen of them cover
almost everything. The tight threshold, which on text is what makes the method work, buys
nothing here because it is the *list lengths* rather than the threshold that decide
coverage. The same argument retires per-Block max-score bounds, and it is the same shape
as the finding already in `docs/recall.md` -- centroid-and-radius pruning eliminated 0.0%
of blocks at every granularity -- and the same shape as the first-day finding that
"count of non-empty query dimensions per chunk" prunes nothing. **Three independent
pruning ideas have now died on code density 0.5.** That is not three coincidences; it is
one property of the encoder, and it should be the first thing checked of the fourth idea.

This reverses cleanly, and it is the one case where the answer changes. Survivors are
`1 - ( 1 - p )^e` for code density p and e essential lists. At p = 0.5 and e = 18 that is
99.999%; at p = 0.02 it is 30%; at p = 0.005 it is 9%. **A caller who supplies genuinely
sparse codes is in a different regime, and the IR toolkit is the right answer there** --
which matters, because haiiie accepts caller-supplied codes and only the optional encoder
layer guarantees a balanced one. Nothing about that regime is measured. If sparse codes
ever arrive, measure the density and the essential-list coverage before anything else.

#### 5. What multi-index hashing cannot do, which is what haiiie is for

Two structural gaps, and they are larger than the speed question.

**It does not compose with a filter.** MIH cannot see a predicate, so under a 1-in-1000
filter it must reach ten thousand code neighbours to be sure of ten admitted ones, at
radius 68.4 rather than 38.7. From the table of §2 at k=10 000: 29.98% of the corpus as
candidates at m=8, 59.59% at m=13. Against a forward path that costs about 1.15
microseconds per admitted document -- 256 of them, under that filter -- this is not a
competitor. **The regime haiiie exists for is the regime where MIH degenerates**, and the
regime where MIH eventually wins is the unfiltered one that `OVERVIEW.md` already
declines to compete in.

**It is a Hamming method, and haiiie has four metrics.** The pigeonhole bound is on
Hamming distance alone. Inner product, Jaccard and cosine all depend on `|x|` as well,
and haiiie's whole unifying result -- one accumulator, because every metric is a monotone
function of `a = |q AND x|` -- does not transfer, because MIH's guarantee is about the
*distance*, not about `a`. There is a way through: stratify the tables by document weight
`|x|`, since within a fixed `|x|` the Hamming order **is** the order of every one of the
four metrics, then sweep strata against a threshold. That is a real design and it
multiplies the table count by the number of populated weight strata -- for a SimHash code
`|x|` concentrates in roughly `sqrt( D )` values around D/2, so call it 30 to 50 strata at
D=256. Nobody should build that on the strength of a 2x loss at a million documents.

#### 6. The lever that is not a hashing scheme

Hamming distance over a code **prefix** is a lower bound on the distance over the whole
code, since the remaining words can only add. So a scan may read the first p bits of every
document, discard whatever already exceeds the k-th best so far, and read the rest only
for survivors. Exactness is untouched, filters are untouched, and access stays sequential
-- which is the property every method above gives up.

Measured, with the true threshold and with a deliberately loose one standing for a
threshold seeded from a first block ( the k-th radius over a 1/16 sample of this corpus
is 48.0 against a final 38.7, so +10 is the honest slack ):

| prefix bits | survivors, true tau | bytes/document | survivors, tau+10 | bytes/document |
|---|---|---|---|---|
| 64 | 90.47% | 29.71 | 98.96% | 31.75 |
| 96 | 45.88% | 21.18 | 79.93% | 27.99 |
| **128** | **9.33%** | **17.49** | 33.42% | 21.35 |
| 160 | 1.04% | 20.13 | 7.42% | 20.89 |
| 192 | 0.09% | 24.01 | 1.07% | 24.09 |

**1.83x fewer bytes at a perfect threshold, 1.50x at a realistic one**, optimum at half
the code. The shape is forced: the partial distance to an unrelated document concentrates
at p/2, so the prefix is useless until p/2 passes the threshold near 38.7 and nearly
total shortly after.

This is worth recording mainly because of what it costs to collect. It needs a
**plane-major forward layout** -- word 0 of every document, then word 1 -- so that reading
a prefix reads one contiguous run rather than touching every row. That is a storage
decision, not an algorithm, and `README.md` already says the scan is at this machine's
memory ceiling with "narrower codes or better posting-list compression" named as the only
levers. This is a third one, on the forward path, worth about 1.5x, and it is the only
candidate in this note that helps the filtered regime.

What that layout costs, and the one upstream primitive that already describes it, are
in §11.

It is also not the largest lever available, and that should be said plainly: `docs/recall.md`
already measures 256-bit codes with a 400-candidate float rerank at recall 0.953 against
1024-bit codes at 0.620 unreranked. **Narrowing the code is a 4x on bytes read** and beats
every exact-algorithm result in this note. The cheapest way to read fewer bytes remains
having fewer bytes.

#### 7. Why nothing here is worst-case sublinear, and what that implies for HNSW

Rubinstein ( STOC 2018 ) shows that under SETH, even a `( 1 + epsilon )`-approximate
bichromatic closest pair in Hamming space needs near-quadratic time, which implies
near-linear query time for approximate nearest neighbour with polynomial preprocessing.
The cell-probe lower bounds point the same way. So **no method, exact or approximate, is
strongly sublinear in the worst case** at these dimensions, and every practical win --
MIH's and HNSW's alike -- is a statement about the data rather than about the algorithm.

That is worth holding onto when comparing against a graph index. HNSW is not sublinear
because it is clever about the metric; it is sublinear because real corpora have low
intrinsic dimension, and it converts that into speed by giving up the guarantee. haiiie
converts the same property into nothing at all, because it insists on the guarantee.
**The gap between haiiie and HNSW is the price of exactness, not an implementation
deficit**, and no amount of the literature surveyed here changes that.

#### 8. The decision rule, in a form a user could apply

Everything above reduces to one condition. MIH is worth building when the substring
radius `a = floor( r_k / m )` stays at 2 or below with substrings near `log2( N )` bits,
which is `r_k <= 2D / log2( N )`. At D=256 and N=1e6 that is `r_k <= 26`, or `r_k/D <=
0.10`, and for a random-projection code `r_k/D = theta/pi`:

> **Multi-index hashing pays when the k-th neighbour sits above cosine 0.95.**
> On GloVe it sits at 0.89 -- `r_10/D = 0.151` -- and it does not pay.

That is a property of a corpus, measurable in one pass before anything is built, and it
is the form the finding should travel in. A near-duplicate corpus -- image hashes, shingled
documents, the workloads MIH was published against -- sits well inside it. A semantic
embedding corpus, where the tenth neighbour is a *related* item rather than a near copy,
does not. haiiie's stated case is the second.

#### 9. What would justify building any of this

In the order the project has settled into:

1. **A stated unfiltered workload at ten million documents or more.** Nothing in §2 helps
   below four million even at the optimistic exponent, and nothing in it helps a filtered
   query at any size. Without such a workload this is all preparation for a query nobody
   has asked.
2. **A real corpus of ten million or more vectors** to replace the extrapolation in §3
   with a measurement. This is cheap and is the single thing that would most change how
   much §2 is worth.
3. **A caller with sparse codes** ( §4 ), which is the one regime where the answer
   inverts and where the substrate already exists.
4. The prefix bound of §6 is the only item here that is cheap, exact, filter-compatible
   and independently motivated. It is still a 1.5x behind a storage-layout change, and it
   should be weighed against narrowing the code, which is a 4x and is already measured.

#### 10. How to re-derive every number above

A standalone crate under `.agents-workspace/tmp/mih` -- gitignored, so this section is the
record. Path dependency on `haiiie-embed` for the encoder; no dependency on
`haiiie-core`, because none of it goes through the engine. Four binaries against
`glove.f32` ( the `realrecall` conversion of the ann-benchmarks glove-25-angular file:
a 12-byte header of base count, query count and dimension, then the vectors as
little-endian f32 ):

* the radius table of §1, the candidate and probe table of §2, and the timed MIH of §2
  built with direct-address tables over contiguous substrings and the paper's stopping
  rule ( stop after radius a once the k-th distance found is at most `( a + 1 ) m - 1` );
* the corpus-size sweep of §2 and §3, by strides of 32 down to 1, with m re-chosen by
  measured time at each size from `{ 11, 13, 16 }` -- the grid is bounded below by
  direct addressing, since m=8 means 32-bit substrings and 4G buckets;
* the essential-list coverage of §4;
* the prefix survivors of §6.

Two details that matter for reproducing the shape rather than the digits. The candidate
counts of §2 are exact set sizes, not a uniform-code model -- the model understates them
by more than an order of magnitude here, because a clustered corpus puts far more mass
near the query than a uniform one does, and that error runs against MIH. And the
subsampling is by stride rather than by prefix: GloVe is ordered by word frequency, so a
prefix is a different corpus rather than a smaller one.

#### 11. Where upstream's `view` module fits, and where it does not

Raised mid-research, and it lands on §6 rather than on §2. yesnodb's `view` module packs
n constituent sets into one ordinal space under two layouts -- `Interleaved`, where
constituent i's logical ordinal x sits at `x * n + i`, and `Blocked`, where it sits at
`i * stride + x` -- with `view_select`, `view_fold`, `view_expand` and `view_cardinality`
over the packing. Three observations, in increasing order of usefulness.

**haiiie already builds two views by hand and calls them neither.** The forward row
layout -- a document's D bits at `row_bits` consecutive ordinals -- *is*
`View::interleaved( D )` with the constituent as the dimension and the logical ordinal as
the document. The per-dimension posting lists are what `View::blocked( D, stride )` packs
into a single keyed set instead of D of them. Recognising that costs nothing and changes
nothing on its own, but it means the module is a vocabulary for decisions this index has
already taken, not a new capability to adopt.

**`view_fold` cannot score, and the reason is structural rather than a gap.** `Reduce` is
closed at `Any`, `All` and `Parity` because those are the monoids available on packed
bits. Scoring is a **count** -- how many of the query's dimensions hold this document --
and no combination of three booleans is a count. This is exactly the standing M9
proposal: upstream's own re-pitch argued `view_count` is the strong case precisely
because `view_fold` already computes that count and discards it, so it is a capability
being thrown away rather than a kernel being sped up. Last checked on 2026-09-17 it is
still absent upstream. So the part of this module haiiie's scoring path wants is the part
that does not exist yet, and the case for it is unchanged by anything in this note.

The fold's other advertised use is as a caller-declared zone map -- sound for proving
disjointness, never non-emptiness. That is the block-pruning pattern, and §4 is the third
independent measurement in this repository saying block pruning eliminates nothing at
code density 0.5. The fold is not the reason to reach for this module.

**The packing is, and specifically for §6.** `ViewLayout::Blocked` with a stride that is a
multiple of 65 536 is exactly the plane-major forward layout the prefix bound needs, and
upstream has already specialised it: a constituent then occupies a whole number of chunks,
its low 16 bits are unchanged, and `view_select` is a prefix relabel with container
payloads shared by refcount rather than rebuilt -- `O( chunks )` with no payload access at
all. §6's 1.5x is unreachable without a layout of that shape, and that is the layout, with
a name, an algebra and a tuned arm already upstream.

It is not free, and upstream's own cost table says why: `Blocked` makes *reaching all n
slots of one logical ordinal* cost n distant regions. That is the gather path -- which is
haiiie's product. A pure plane-major layout would turn a one-probe gather into a
256-probe one, which is not a trade worth 1.5x on the scan. The shape that survives is
nested: four word-plane constituents, each holding 64 bits per document, so a 128-bit
prefix is two contiguous regions and a gather is four probes rather than one. **Whether
four probes is affordable is precisely the quantity this engine has already shown itself
sensitive to** -- the forward path's crossing point moved from one admitted document in
384 to one in 24 when it stopped re-opening a storage cursor per block of codes. That is
the measurement to take before the layout, and it is cheap: it needs no view and no
upstream change, only the existing gather path timed against a four-way split of the row.

**None of this bends the curve.** Packing, folding and relabelling are constant-factor
work on a scan that is already at this machine's memory ceiling; nothing in the module
makes a query sublinear in the corpus, which is what §2 was about. It belongs to the
question "how few bytes can an exact scan read", where this note's answer is 1.5x from
§6 and 4x from narrowing the code -- and where it is a genuine contributor to the first.

#### 12. Dimension reduction by folding, which beats truncation and has a ceiling

Raised after §11 and measured against §6's baseline, because a fold over groups of
dimensions *is* a dimension-reduction operator and a narrower code is cheaper arithmetic.
It only counts if the reduced code prunes **exactly**, which needs a one-directional
bound. Two folds have one, and they are different bounds:

* **Parity.** A group's parity bits differ only if an odd number of the group's bits
  differ, so `reduced Hamming <= full Hamming` whenever the groups **partition** the
  code. Prune a document whose reduced distance already exceeds tau.
* **Or.** A group empty in the query or in the document contributes nothing to the
  intersection, so `a <= sum over groups non-empty in both of |q_g|` -- an upper bound on
  the inner product, from the reduced codes and the query's own group weights.

Both are exact. Measured on the same corpus, k=10, with survivors re-reading the full
32-byte code and the reduced structure counted as the extra storage it is:

| reduction | bits | survivors | of corpus | bytes/document | vs 32 |
|---|---|---|---|---|---|
| **parity fold, s=2** | 128 | 8 387 | **0.7086%** | 16.23 | **1.97x** |
| parity fold, s=4 | 64 | 945 312 | 79.8733% | 33.56 | 0.95x |
| parity fold, s=8 | 32 | 1 175 224 | 99.2995% | 35.78 | 0.89x |
| or fold, s=2 | 128 | 103 155 | 8.7160% | 18.79 | 1.70x |
| or fold, s=4 | 64 | 1 142 031 | 96.4949% | 38.88 | 0.82x |
| or fold, s=8 | 32 | 1 183 375 | 99.9882% | 36.00 | 0.89x |
| truncation | 64 | 1 070 680 | 90.4662% | 29.71 | 1.08x |
| truncation | 128 | 110 398 | 9.3279% | 17.49 | 1.83x |

**Parity at s=2 admits thirteen times fewer candidates than truncation at the same
width**, and the reason is amplification rather than anything subtle. Truncation compares
`p x G` against tau; parity compares `2p( 1 - p ) x G`, which for a near neighbour is
close to *twice* as large while tau does not move. A document at full distance 70 sits at
35 under truncation -- inside a threshold of 38.7 -- and at 50.8 under parity, outside it.
Truncation also throws half the code away, where the fold reads all of it.

**This was predicted wrong before it was measured, and the prediction is worth keeping.**
The argument against folding was that a random projection spreads information uniformly,
so there is no redundancy to exploit and a fold must lose to reading fewer bits. That is
true of the *information* and irrelevant to the *bound*: pruning is decided by where a
distance sits relative to a fixed threshold, not by how much information survives, and
folding moves the threshold's position favourably. The same error in the same place as
§2's uniform-code model -- reasoning about codes as though the corpus were random when
the whole quantity is how the corpus is not.

**There is a hard ceiling on the reduction, and it is derivable.** A fold can only prune
if an unrelated document's reduced distance exceeds tau, and an unrelated document sits at
`G/2`. So the reduced code must satisfy `G > 2 x tau`, which at tau = 38.7 means
`G >= 78`, so `s <= 3`. That is why s=4 collapses to 79.9% and s=8 to 99.3%: at 64 groups
an unrelated document sits at 32, below the threshold, and nothing is prunable at all.
**The whole family is capped at about a 3x reduction on this corpus**, and the cap tightens
as k grows, since tau grows with it.

**Or-folding is the worse half and it is the one usually meant by a signature.** 8.72% at
s=2 against parity's 0.71%, and worthless beyond. It saturates: at density 0.5 the OR of s
bits is 1 with probability `1 - 2^-s`, so the reduced code is all ones and the bound is
vacuous. That is the fourth thing in this note killed by density 0.5, and it was
predictable from the first three.

**What this costs against §6.** Parity is 1.97x and truncation 1.83x, which is a thin win
on bytes for a second structure -- 48 bytes per document against 32. It is not thin where
candidates cost **random access** rather than sequential bytes: 0.71% against 9.33% is a
thirteenfold difference in scattered fetches, which is the gather path's currency rather
than the scan's. That is the case where it earns its storage, and it has not been timed.

**On the API, the useful reducer is the one already shipped.** `Reduce::Parity` is exactly
this fold, and the packing falls out with no enhancement at all: under
`View::interleaved( 2 )` a logical ordinal `x = document x 128 + group` maps to physical
`x x 2 + i = document x 256 + 2 x group + i`, which **is** the forward row layout at
dimension `2g + i`. So `view_fold( View::interleaved( 2 ), Reduce::Parity )` over the
existing forward set produces the entire reduced index in one walk. Nothing in §11's
argument for `view_count` is needed for it, and nothing in the monoid-breaking extension
of §11 would improve it -- the best-measured member of this family is a shipped monoid.
Its value is as a **bulk-build** primitive: at write time a parity bit is computed inline
from the row, and the fold earns its keep only when rebuilding the reduced index over a
corpus that already exists.

### Archived source: `DESIGN/cluster-model.md` -- Cluster model

Original: 173 lines; SHA-256 `3a8632f4986b7ef04225192169f0a98efe3af29f12be9773ff5b708acdc317e6`. Transcribed on 2026-10-03.

### Cluster model

**Status: design, not built, and not scheduled.** Nothing in M0-M7 depends on it and
nothing in it is implemented. It is written now because two decisions at M8 would be
awkward to retrofit ( §7 ), and because reconstructing the reasoning later is more
expensive than recording it.

There is **no measured need**. The largest corpus run so far is 262 144 documents at
1.66 ms per query on one node. The number that would justify building this -- the corpus
size or query rate at which one node stops serving -- has not been taken. See §8.

#### 1. A premise worth correcting first

The question that prompted this was posed as *Elasticsearch uses a quorum model, yesnodb
uses leader-follower, which suits haiiie*. Elasticsearch uses **both**, at different
layers:

| layer | Elasticsearch | yesnodb |
|---|---|---|
| cluster state ( membership, shard placement ) | Raft-like consensus, quorum | none; an external operator arbitrates |
| shard data | primary-replica, synchronous to in-sync replicas | leader to standby, asynchronous WAL shipping |

So the two are not alternatives. Consensus is for **metadata** -- small, low-churn, and
genuinely needing agreement. Leader-follower is for **data** -- high volume, needing
throughput. yesnodb has the second layer and is explicit about lacking the first: its
operator is "a single external arbiter rather than a consensus protocol, so its own
availability and correctness bound the guarantee".

Reading the question as an either/or is what makes it look hard.

#### 2. What haiiie's position actually is

haiiie already uses `yesno-core` as an **embedded engine**, not yesnodb as a database:
`YesnoStore` wraps `Db::open` on a local directory. It has never consumed yesnodb's
replication, so adopting a cluster layer abandons nothing -- it fills a layer that is
currently empty.

haiiie also owns **no durable state outside that engine**. Every byte is a yesnodb key,
metadata included: the index header is bit-packed into the store rather than kept in a
side file, decided at M1 so there was no second thing to keep consistent across a crash.
The only state that will ever sit outside it is the float side-store for rerank, which
is why §7 raises it.

#### 3. Why this is more tractable for haiiie than for yesnodb

yesnodb replicates a **general mutation stream**: arbitrary key-to-set operations,
read-modify-write patterns, no compare-and-set, no idempotency keys. Ordering that
correctly needs a consensus log, which is a substantial part of why quorum was deferred
there.

haiiie's write surface is far narrower, and the narrowness is the point:

* `put( id, code )`, `delete( id )`, `attr( id, term )`, `unattr( id, term )`.
* Every operation is **keyed by document** and **idempotent**.
* **No cross-document invariant exists.** A put of document 5 and a put of document 9
  commute completely.

So the ordering requirement is **per document, not total**. That is a much weaker
constraint and it admits designs considerably cheaper than putting Raft on the data
path. It is a property of what haiiie stores, and it is not available to a general set
database.

#### 4. The motivation is sharding, not availability

**Availability is the weak argument.** haiiie is a derived index: the codes come from an
embedding pipeline over some primary store, so a lost node is recoverable by re-ingest.
That is the difference from Elasticsearch, which is frequently the system of record and
must not lose a shard. Paying for consensus to protect data that can be rebuilt is the
wrong trade.

**Throughput and corpus size are the strong arguments**, and they rest on two facts:

1. **The scan is linear in the filtered candidate set.** M6 measured reads at the
   majority of scan time and the accumulator at roughly 3%; no kernel work removes the
   linearity. The only thing that divides a linear scan is more machines.
2. **The result type merges exactly.** The top-k of a union is the top-k of the parts'
   top-k's -- the same argument the scan already uses to merge blocks, unchanged across
   nodes. Scatter-gather to `n` shards and merge is **exact, not approximate**.

That second point is why the Elasticsearch shape fits: haiiie has the algebra that makes
sharding correct rather than a recall trade.

#### 5. Recommended layering

Elasticsearch's split, for Elasticsearch's reasons:

* **Consensus over cluster state only** -- membership and shard placement. Kilobytes,
  changing on failure and rebalance, never on the write path.
* **Per shard: one writer.** yesnodb's exclusive directory lock enforces this anyway,
  so it is a constraint to build on rather than one to work around. Read replicas come
  from its existing WAL shipping to standbys, which can serve reads.
* **Queries scatter-gather and merge**, exact by §4.2.
* **No consensus on the data path.** It would buy a total order that §3 shows haiiie
  does not need.

#### 6. Shard = a contiguous ordinal range

This falls out of the design that already exists, which is the main reason deferring
costs little:

* `DocId` **is** the yesnodb ordinal, dense and caller-assigned.
* A block is an ordinal range; statistics, filters and the scan are already per block.
* Shard `i` owns `[ i * S, ( i + 1 ) * S )`, which also solves ordinal allocation
  without coordination -- each shard mints ids only inside its own range.
* Filters are expressions over the same ordinal space, so each shard evaluates its own
  range with no rewriting.

Nothing in M0-M7 needs changing to accommodate it. That is a claim to re-check before
building rather than to trust: the check is whether any key, bound or merge assumes a
single global ordinal space rather than a range of one.

#### 6a. Per-shard locks in yesnodb would not help, and the reason is instructive

Asked directly: if yesnodb supported per-shard locks and allowed multiple writer
processes, would that give haiiie a cluster? **No, and the mismatch is structural rather
than a matter of degree.**

**yesnodb shards the dimension axis; haiiie needs to shard the document axis.**
`vshard_of` is a splitmix64 of the **key**, and invariant I7 puts all chunks of one key
in one shard. So a yesnodb shard holds a subset of *keys* with all of their ordinals. A
haiiie shard is a subset of *documents* across all keys. The two partitions are
transposes of each other.

That is not a coincidence to route around. Dimension-partitioning is **architecturally
wrong for this engine**: a query needs every one of its `|Q|` posting lists accumulated
over the *same* documents, so splitting the dimensions across nodes means shipping
partial accumulator planes between them -- `L` planes of 8 KiB per block, scaling with
the **corpus**. Document-partitioning ships `k` hits, scaling with the **result**. The
whole reason scatter-gather works here ( §4.2 ) is that the thing crossing the network
is the answer.

**It would also cost the property haiiie most depends on.** A document's forward row,
its posting-list bits, its weight planes and its liveness commit in **one** `WriteBatch`,
atomic across yesnodb's internal shards, so a snapshot never sees a document that is
live with no code. Those keys hash all over the shard space by construction. Multiple
writer processes holding per-shard locks would break that single-batch atomicity unless
paired with a cross-process transaction protocol -- a far larger change than locking,
and one that would buy haiiie nothing it wants.

**So the cluster layer stays in haiiie**: `n` independent yesnodb instances, one per
haiiie shard, each with a single writer, used exactly as yesnodb is today. The engine
needs no change. That is a better outcome than needing one, and it is worth stating
plainly so the question is not reopened as though it were unresolved.

#### 7. Two decisions at M8 that would be awkward to retrofit

* **The float side-store must be per shard.** It is the first state haiiie will own
  outside yesnodb, and a single global file would either force all rerank through one
  node or need its own replication. Per-shard keeps it on the same failure and placement
  boundary as the data it reranks.
* **Ingest routing: client or coordinator.** Whoever assigns document ids decides the
  shard, since the shard *is* an ordinal range. A client that assigns its own ids is
  choosing placement whether or not it knows it. This wants deciding before an ingest
  API is published, not after.

#### 8. What would justify building it

A measurement, in the order this project has settled into:

1. The corpus size or query rate at which one node's latency exceeds a stated target.
   There is no such target yet, which is itself the gap.
2. Whether scatter-gather actually divides latency as the arithmetic says, or whether
   merge and fan-out overhead dominates at realistic shard counts.

Both are cheap to take once there is a workload. Neither has been taken.

#### 9. What would change the recommendation

* haiiie becoming the system of record for its codes, with no rebuild path. Then
  durability stops being recoverable and availability becomes the strong argument.
* An ingest pipeline that cannot buffer, making write availability during a failover a
  hard requirement.
* The float side-store becoming primary data rather than a rerank cache.

### Archived source: `DESIGN/server-setstore-comparison.md` -- Server SetStore comparison

Original: 201 lines; SHA-256 `de2eea4542789600aa81cdc3dda0266e73f6cf9523da8c1257edd9e7e4f2ade7`. Transcribed on 2026-10-03.

### What haiiie compares with when the SetStore is a server

**Status: design, not built, and not scheduled.** Nothing here is implemented and
nothing in M0-M8 depends on it. It exists because the question *what would we even
be compared against* was asked, and answering it turned out to require correcting
the question first -- which is the kind of reasoning that is expensive to
reconstruct and invisible once lost.

There is **no measured need**. The 2026-09-23 Flight probe already decided against a
production `FlightSetStore` over the current read API; this note does not reopen
that. It records what the *peer group* is on either side of that decision, so that a
future argument for a remote store has to name which architecture it means.

#### 0. Frames, stated once

* Two measurements are reused below and both are the project's own. The **Flight
  loopback probe** is 8 keys, 4 blocks per key, one-half density, 1 048 576
  memberships, client and server in one process, release mode, one warm-up and five
  measured runs. The **production-frame figures** at 118 lanes and 2 097 152
  documents are *arithmetic for a stated construction*, not measured traffic.
* The **FAISS comparison** figures are from the 2026-09-23 journal entry: GloVe-25
  projected to 256 bits, 1 048 576 documents, single-threaded, this machine.
* Claims about other systems are read from **their own documentation**, listed in
  §9. Nothing about them was measured here, and none of it should be quoted as
  though it were.

#### 1. The question splits in two, and the split decides the answer

"A server SetStore backend" names two architectures that share a sentence and
nothing else:

| | where the store is | where the scorer runs | what crosses the wire |
|---|---|---|---|
| **A** | remote server | haiiie's process | posting lanes, per query |
| **B** | remote server | beside the store | a query in, top-k out |

These have **disjoint peer groups**. Asking "what do we compare against" without
saying which one is asking two questions at once, and the useful answer to each
contradicts the other.

`haiiied` is already B with the distance set to zero: it opens yesnodb in its own
process. So B is not hypothetical, it is the current product with the network moved.

#### 2. Architecture A: the peer group haiiie is not a member of

If the store is remote and the scorer is local, the comparison class is
**decoupled compute and storage search**, not vector search:

* **Quickwit** -- search executed directly against object storage.
* **Elasticsearch / OpenSearch** searchable snapshots and the frozen tier.
* **ClickHouse** over S3; **Lucene** over a remote `Directory`.

Every one of them makes the architecture viable by **not shipping postings**:

* Quickwit keeps a **hotcache** -- the split's metadata, held in memory -- so a
  searcher fetches only the byte ranges it needs.
* Elasticsearch's frozen tier keeps a bounded **node-level shared cache** with LFU
  eviction and fetches **16 MiB regions** from the repository to amortize later
  reads in the same area.
* Druid prunes segments first, then pushes filters, aggregations and limits down to
  the node holding the segment.

Now read `SetSnapshot` against that list. Its surface is `load`, `cardinality`,
`contains`, `max`, `load_block` and `open_lanes`. Every one of them is scoped to
**one key**, and **not one of them accepts a predicate, a filter expression or a
score**. `contains` answers a membership question about a single ordinal and
`cardinality` a count for a single key; neither composes, which is what pushdown
requires. There is nothing to push down because no method can be handed one.

That is the whole finding for architecture A. haiiie would not be a slow member of
this class; it would not be a member of it. The comparison it invites is not
"haiiie against Quickwit" but "haiiie lacks the single mechanism every system in
this class is built around", and the Flight probe already priced the consequence:
**32x payload expansion** measured on loopback, and 3 776 requests plus a 944 MiB
lower bound per query in the 118-lane production frame against 29.5 MiB of bitmap
words.

**A benchmark here would be uninformative.** The arithmetic settles it before a
socket is opened, and a measured number would only restate the byte count with
noise added.

#### 3. Architecture B: the peer group haiiie is already in

With the scorer beside the data, the peers are the ordinary distributed vector
search systems: **Milvus**, **Vespa**, **Qdrant**, **Weaviate**, **Turbopuffer**,
**LanceDB**, **pgvector** on a remote Postgres, **Elasticsearch kNN**.

Two of them are worth reading rather than merely listing:

* **Milvus** separates storage from compute and its **QueryNodes load sealed
  segments from object storage and execute queries against them**. The segment
  moves once, on load; the query does not move data at all.
* **Vespa** states the principle outright -- computation is executed where the data
  resides -- and its query protocol has **two phases**: content nodes match and
  rank locally, and only the top-k summaries are fetched afterwards, precisely so
  that data for hits which will not reach the global top-k is never transferred.

Vespa's two-phase protocol is the same conclusion the Flight probe reached from the
other direction. That is worth recording: an independent system arrived at *query
in, top-k out* as a protocol design, and haiiie arrived at it as the only boundary
its payload arithmetic permits.

#### 4. The closest structural twin

**FeatureBase**, formerly **Pilosa**, is a distributed database whose storage and
query model is set algebra over bitmaps, with a `TopN` terminal. That is close to
"yesnodb as a server" plus exactly the *candidate-aware exact top-k server
terminal* the Flight entry says haiiie would need, which makes its API shape the
most directly transferable prior art available.

**It is a design reference, not a benchmark target.** Pilosa became FeatureBase in
2022 and the community edition is archived and unmaintained, so nothing here should
propose measuring against it.

**Druid** is the live equivalent of the same shape: bitmap indexes, a broker doing
scatter-gather, historicals evaluating the filter with bitwise operations across
index entries and returning results rather than rows.

The pattern across FeatureBase, Druid, Vespa, Milvus, Quickwit and Elasticsearch is
unanimous, and unanimity across six systems is the strongest part of this note:
**none of them ships posting lists to a remote scorer.**

#### 5. What the FAISS numbers become once a network exists

This matters because it is easy to carry the embedded comparison into a server
scenario unchanged, and it does not survive the trip.

haiiie's measured filtered query at 1 048 576 documents, 1 in 1024 admitted, is
**0.368 ms** serial. That is the whole query. A datacenter round trip is of the same
order, and a cross-zone one is an order of magnitude more.

So in architecture B the scoring advantage measured against FAISS -- 26 points of
recall at matched latency under a selective filter -- **survives as an accuracy
result and disappears as a latency result**, because one RTT is the entire budget.
The figure that would dominate a server comparison is not in the FAISS tables at
all: it is the p99 of **83.18 ms under a concurrent writer** already recorded in
`README.md`. Frames, because these are different corpora: that p99 is at 2 097 152
documents where the same arm's median is 4.24 ms, so it is **nineteenfold its own
median**, and it is larger than every latency in the FAISS tables put together.

Stated as a rule: **below about 1 ms of server-side work, a remote comparison
measures the network and the write path, not the scorer.** Any benchmark proposed
for a server deployment should say which of the three it intends to measure.

#### 6. Storage substrate, if A is ever revisited

If a remote store is attempted anyway, the substrate candidates are ordered,
transactional key-value stores holding **chunk containers** -- **FoundationDB**,
**TiKV** -- rather than anything whose read surface returns ordinals. This is the
unmeasured part of this note and is recorded as a direction, not a recommendation:
no probe has been built against either, and the container-level read surface that
would make them viable is the same one Flight does not expose.

#### 7. What would justify building any of this

In the order this project has settled into:

1. **A stated requirement that one node cannot meet.** This is the same missing
   number as the cluster-model note: the corpus size or query rate at which one
   node's latency exceeds a target, and there is no target. Without it, a remote
   store is a solution to an unmeasured problem.
2. **A measured candidate-aware top-k terminal.** Per-query bytes and RTT count for
   `score( query, filter ) -> top-k plus statistics` executed beside the data,
   against the embedded path. The Flight entry names this as the viable boundary
   and explicitly says it is not yet an implementation or an upstream prescription.
   Building it is what would change that.
3. **A crossing point.** Given §5, the terminal is only interesting where
   server-side work exceeds the round trip. At 0.368 ms filtered that is not the
   current shape; a corpus large enough to push serial latency into tens of
   milliseconds would be.

Nothing in 1-3 has been taken, and 2 is cheap once 1 exists.

#### 8. What would change the recommendation

* **Storage elasticity becoming a requirement** -- a working set that cannot sit on
  one machine's disk. That is the argument every system in §2 was built for, and it
  is the only one that makes architecture A's costs worth paying.
* **A pushdown surface appearing upstream.** If yesnodb's remote read API ever
  exposes compressed containers or a filtered count rather than ordinals, §2's
  central objection weakens and the peer group in §2 becomes real rather than
  aspirational.
* **Multi-tenancy with per-tenant isolation**, where the shard boundary has to be a
  process boundary for reasons that are not about performance.

#### 9. Sources

Repository measurements, both 2026-09-23: the Flight SetStore probe entry and the
FAISS comparison entry in `JOURNAL.md`; the `README.md` write-path tail figures.
The `SetStore` and `SetSnapshot` surfaces are read from `haiiie-core/src/store.rs`.

External architecture claims, not measured here. All but the Milvus line are the
projects' own documentation; the Milvus line is an encyclopaedic summary and is the
weakest citation in this note:

* Quickwit architecture and the hotcache: <https://quickwit.io/docs/overview/architecture>
* Elasticsearch frozen tier and the shared cache: <https://www.elastic.co/blog/introducing-elasticsearch-frozen-tier-searchbox-on-s3>
* Druid scatter-gather and pushdown: <https://druid.apache.org/technology/>
* Vespa distributed serving and two-phase ranking: <https://vespa.ai/ai-search-platform/architecture/distributed-serving/>
* Milvus storage-compute separation: <https://en.wikipedia.org/wiki/Milvus_(vector_database)>
* FeatureBase, and its archived status: <https://github.com/FeatureBaseDB/featurebase>

### Archived source: `DESIGN/flight-overhead.md` -- Flight protocol overhead

Original: 218 lines; SHA-256 `a56dac0e6aef5bbdfe8b9c72a47cd136974fe7c621a68c6d90baeaa7887de66a`. Transcribed on 2026-10-03.

### Reducing Flight protocol overhead

**Status: design, not built, and not scheduled.** Nothing here is implemented,
and none of it is a prescription yet: this project holds a prescription until it
carries a working implementation and a measured benchmark, and this document has
neither. It is the plan for producing them, and the order it puts them in is the
point.

It extends the server SetStore comparison archived above in this journal,
which establishes that a remote store with a local scorer has no viable peer
group. This note asks the narrower question that one left open: **how much of
the overhead is removable, and does removing it change the conclusion?**

#### 0. Frames, stated once

* The **loopback probe** figures are from the 2026-09-23 JOURNAL entry: 8 keys,
  4 blocks per key, one-half density, 1 048 576 memberships, client and server
  in one process, release mode, one warm-up and five measured runs.
* The **118-lane production figures** are *arithmetic for a stated
  construction*, not measured traffic.
* The **embedded baseline** is this repository's own: a query at 2 097 152
  documents reads 30.9 MB of posting lists and completes in 8.2 ms serial, with
  the raw block-read path sustaining 12.6 GB/s on one core.
* Upstream's Flight surface was read from its source on 2026-09-24. Nothing in
  `../yesno` was built, edited or gated.

#### 1. The overhead is three separable costs, not one

| | loopback probe | 118-lane production frame |
|---|---|---|
| **Payload expansion** | 8 MiB of ordinals for 256 KiB of bitmap words, **32x** | 944 MiB against 29.5 MiB |
| **Request count** | 8 or 32 `DoGet` calls | **3 776** block tickets, or 118 whole-key streams |
| **Client shape** | async mutable client against a `Sync` snapshot shared by parallel workers | same |

They are separable and have different fixes. The probe already isolates the
second from the first: its **empty-ticket time alone rules out an RPC per
key/block**, independently of row payload. So batching is necessary whether or
not the payload shrinks, and a container payload is necessary whether or not the
requests are batched.

The third is real but is not a protocol problem -- a dedicated runtime with a
client pool bridges it, and cannot repair either of the others.

#### 2. The arithmetic that decides which of these is worth fixing

This is the section that should be read before any of the proposals, because it
disqualifies the obvious ordering.

Suppose levers 1 and 2 both succeed **perfectly**: container-shaped payloads at
zero expansion, one request per query, zero protocol overhead. A query at
2 097 152 documents then moves **30.9 MB** across a socket, and the embedded
query it must beat takes **8.2 ms** end to end.

| fabric | usable bandwidth | transfer alone |
|---|---:|---:|
| 10 GbE | 1.25 GB/s | **24.7 ms** |
| 25 GbE | 3.1 GB/s | 9.9 ms |
| 100 GbE | 12.5 GB/s | 2.5 ms |

**Transfer parity with the whole embedded query needs about 3.8 GB/s, or
30 Gbps, with nothing left over for protocol, serialization or scoring.**
Leaving a realistic quarter of the budget for transfer needs roughly 15 GB/s.

Three conclusions follow, and the second is the one that reorders the work:

1. On ordinary datacenter Ethernet, **levers 1 and 2 cannot make remote scoring
   competitive.** They convert a catastrophe into a 3x loss.
2. On a fast enough fabric they *can*, and the crossing point is computable
   rather than a matter of opinion. The earlier note's "not a member of this
   class" verdict is **bandwidth-dependent**, which is a more useful statement
   than the flat impossibility it implied.
3. Lever 3 moves a top-k and statistics instead -- **under 1 KiB against
   30.9 MB, about 30 000x** -- and is the only option whose viability does not
   depend on the fabric at all.

So levers 1 and 2 are worth building for **bulk and administrative reads**,
where correctness and throughput matter and a 25 ms query does not. They are
not the scoring answer on any fabric this project is likely to meet.

#### 3. Lever 1: container-shaped read payloads

**What is wrong.** Flight returns ordinal record batches. The memberships
already exist as Roaring containers; expanding them to `u64` ordinals and
re-materializing them client-side is the 32x, and it is pure loss at every
density above the array/bitmap crossing point.

**Why it is now cheap to propose.** Upstream already moves containers on the
*write* side: `patch_chunk` takes bounded native container masks, and
`BitmapContainer::from_words` constructs one from 8 KiB of words. The concept,
the validation and the encoding all exist; this asks for the read direction of
something the write path already has.

**Shape.** A ticket variant returning a record batch of
`( key, prefix, container_kind, payload )` with the payload as an opaque binary
column. Arrow carries that today, so this needs no Flight protocol surgery --
only a new ticket kind and an encoder. The client reconstructs containers
directly into the caller-owned `BlockMask` that `SetSnapshot::load_block`
already takes, which is what keeps haiiie's allocation budget flat.

**What it does not fix.** The request count. On its own it takes the production
frame from 944 MiB to 29.5 MiB and leaves 3 776 round trips.

#### 4. Lever 2: one request for many blocks

**What is wrong.** One ticket names one key, or one key and one block. haiiie's
scan wants 118 lanes across 32 blocks.

**Shape.** A ticket carrying a bounded list of `( key, block-range )` pairs,
answered by one stream whose batches are tagged with which pair they belong to.
Ordering must be the client's to choose or the server's to declare, because the
scan consumes block-major across lanes and a key-major stream would force the
client to buffer the whole result -- which reintroduces the memory the borrowed
block path exists to avoid.

**The bound that needs measuring, not assuming.** A single stream of 29.5 MiB
has a head-of-line problem the 3 776-request version does not: the scan cannot
start until the first batch lands, and cannot skip. Whether streaming beats
batching here is a measurement, and it is the first one this plan asks for.

#### 5. Lever 3: push the scorer down -- and the ask is not what it first looked like

**This section was wrong in its first draft and the correction is the most
useful thing in this note.** It claimed `vec_int_batch` was close to what
haiiie's accumulator wants, so the ask would be a wire opcode over a shipped
evaluator. Upstream corrected the shape; both halves were then verified here
against source.

**What `vec_int_batch` actually fuses.** Not sibling vectors in general. The
guard is `direct_key_intersection`, which requires
`Map( View( Key(k), spec ), Cardinality(body) )`, and any vector naming a
different key or view spec drops the **whole batch** to independent scalar
calls. The worker is `count_key_intersections( key: u64, view: View,
filters: &[&OrdSet], .. ) -> Vec<Vec<u64>>`: **one key, N filters**, returning
one count per view constituent.

**What haiiie's current accumulator wants.** `search.rs` opens lanes as
`query dims .map( |d| keys.dim(d) )` -- **N distinct keys**, one per query
dimension -- and `slice.rs` sums them into one integer *per ordinal*:
"one plane operation adds a bit to all 65 536 accumulators at once".
The same binary code bits also exist under FWD as
`View::interleaved(row_bits)`. That packing can produce per-document column
sums, but a count across all constituents would be `|x|`, not the
query-selected `|q AND x|`. Existing `view_fold` returns a Boolean reduction. The persisted scorer already reads FWD locally when appropriate.
`view_count` remains closed for lack of a caller, not because FWD cannot be
expressed as an interleaved view.

So the two are not the same computation at different batch widths. Upstream
returns **counts per constituent of one key**; haiiie needs **an integer per
ordinal summed across N keys**. Nothing about batching bridges that.

**And the correct ask was already filed, and already declined.** Bit-sliced
arithmetic over sets was prescribed upstream by this project and **closed on
2026-09-19 with all four parts declined** -- three withdrawn by this project on
its own measurement, one declined upstream. The recorded decisive reason:
*there is no caller; the proposer is not blocked, does not consume it, and has
its own bit-sliced accumulator.*

**That reason has not changed.** A remote store would create the caller, but
there is still no measured need for a remote store ( §7 ), so reopening it
today would re-file a proposal against the same absence that closed it.

**Which leaves one honest route.** Someone must run haiiie's accumulator beside
the data. Either upstream acquires bit-sliced arithmetic -- declined, and
rightly, while there is no caller -- or haiiie ships a process that co-locates
with the store. The second is `haiiied`, which already exists, and it dissolves
the remote-store question rather than answering it. That is the same conclusion
`server-setstore-comparison.md` reached from payload arithmetic, arrived at here
from the evaluator's shape.

#### 6. Sequencing, and why it is not the obvious one

The obvious order is 1, then 2, then 3 -- cheapest first. §2 says otherwise:
1 and 2 together still lose on ordinary Ethernet, so building them first spends
the effort and leaves the scoring question exactly where it started.

1. **Measure the breakdown.** Extend the existing probe to attribute the
   loopback time between serialization, transport and materialization. Nothing
   below should be built against the guess that payload dominates; the empty
   ticket already showed request count matters independently.
2. **Do not prototype lever 3 against `vec_int_batch`.** The first draft of
   this plan proposed exactly that, and it would have produced a **false
   negative**: 118 lanes are distinct keys, so the fusion never engages, and the
   harness would have measured the scalar fallback of a computation that is the
   wrong shape anyway. §5 is the correction. There is no cheap prototype here,
   because the primitive does not exist in-process either.
3. **Levers 1 and 2 together**, scoped to bulk and administrative reads, with
   the head-of-line measurement from §4 deciding streaming against batching.
4. **File upstream** only with a working implementation and a measured
   benchmark, per this repository's standing rule.

#### 7. What would justify any of it

Nothing yet, and that must be stated as plainly as the design.

* **There is no measured need for a remote store at all.** The gap named in
  `server-setstore-comparison.md` §7 is unchanged: no corpus size or query rate
  at which one node stops serving has been established, so every lever here is
  a solution to an unmeasured problem.
* **Lever 3 additionally needs the crossing point from that note's §5**: below
  about 1 ms of server-side work a remote comparison measures the network, and
  haiiie's filtered query is 0.368 ms. A corpus large enough to push serial
  latency into tens of milliseconds is where a pushdown terminal starts being
  interesting.
* **Levers 1 and 2 need a named bulk consumer** -- a rebuild, a migration, an
  administrative scan -- because §2 disqualifies them for scoring and a
  protocol improvement with no consumer is a benchmark, not a product.

#### 8. What would change the recommendation

* **A fabric above about 15 GB/s in the deployment.** §2's verdict is
  arithmetic, not principle, and it inverts on fast enough hardware.
* **An upstream wire multi-result opcode appearing for its own reasons.** Lever
  3's cost then drops to a client and a benchmark, and its sequencing argument
  gets much stronger.
* **A pushdown surface on `SetSnapshot`.** Today it exposes six methods, each
  scoped to one key, none accepting a predicate. Until one does, haiiie cannot
  consume a pushdown terminal even if upstream ships it, and that is this
  repository's work rather than upstream's.

### Archived source: `PRESCRIPTION-YESNO-CHUNK-PATCH-20260923.md` -- Packed chunk patch prescription

Original: 41 lines; SHA-256 `e9e139e50474761d2394cc11ec073b10b56a0dfcdce44d901a07cca24210a0fe`. Transcribed on 2026-10-03.

### Upstream prescription: transactional packed chunk patches for set writes

Date: 2026-09-23. Consumer: haiiie residual and binary indexes. Target: yesnodb `WriteBatch`, its memtable, and WAL replay. This document is a hand-off for implementation and benchmark, not a claim that the proposed API already exists.

#### Concrete need

A residual document is a 512-bit row in one shared `FWD` set; `LIVE` and any `ATTR` writes must commit with that row. The current forward-only format is already 68.5 allocated bytes per document on the 96,903-row COCO fixture, but each fresh row still queues roughly 255 `FWD` point inserts. A 65,536-ordinal forward chunk contains 128 complete rows and is one 8 KiB bitmap. Build those words once from a bounded tile and commit them with the other key mutations in one yesnodb batch. Binary indexes can use the same facility for transposed `DIM` and `ZPLANE` chunks.

Current `WriteBatch::store_set` is only an offline whole-key replacement. Calling it per tile deletes preceding tiles. Current `merge_set` folds runs then stages point/range operations; at half density random bits yield about two ordinals per run and do not solve the operation count. `Op::PutChunk` is not safe as an incremental image: live apply replaces its chunk, while the existing `RecType::ChunkImage` WAL replay unions it. The leading `DeleteKey` in `store_set` alone makes those agree. Do not expose bare `PutChunk` or reuse that record with different semantics.

#### Working control and measured result

The standalone source at `.agents-workspace/tmp/packed-chunk-handoff-20260923/src/main.rs` is a working direct-container construction and durable fresh-import control. It reads the exact seed-7 serialized COCO residual model and 96,903 document vectors from `.agents-workspace/tmp/faiss-compare-20260923/`, pre-encodes them with 20 Rayon workers outside the timed build, then compares three direct `yesno_core::Db` paths on fresh 32-shard directories. The point path calls `WriteBatch::insert` for every set bit plus one `LIVE` insert per row, committing at 8,000,000 pending operations. The sorted-image path builds all forward ordinals and calls `OrdSet::from_sorted_slice` and `store_set`. The direct-image path copies each 64-byte row into its 8 KiB chunk words, constructs `BitmapContainer::from_words` and `OrdSet::from_chunks`, then calls `store_set` once for `FWD` and `LIVE`. Each run checkpoints, closes, reopens and checks every `LIVE` bit and all 512 bits of every row against the encoded code. The WAL-only runs close and reopen without checkpoint. There are no attributes or metadata in this direct-Db benchmark; it is not an end-to-end haiiie or FAISS comparison.

| 96,903-row direct-Db arm | build, including all commits | WAL bytes before checkpoint | checkpoint | checkpointed reopen plus exhaustive verification |
| --- | ---: | ---: | ---: | ---: |
| Point inserts, 4 commits | 1.778 s | 49,408,952 | 0.491 s | 0.608 s |
| Sorted whole-key image, 1 commit | 0.213 s | 198,218,648 | 0.493 s | 0.624 s |
| Native bitmap whole-key image, 1 commit | 0.115 s | 198,218,648 | 0.496 s | 0.596 s |

The corpus produced 24,675,638 forward set bits plus 96,903 live bits. The native-image fresh build is 15.5 times faster at this direct-Db boundary, but its existing WAL is 4.01 times larger, and the full-key one-commit strategy cannot be used for incremental ingest. All three checkpointed directories occupy 6,588 KiB of allocated disk blocks after checkpoint; this is not a resident-memory figure. The point run's `/usr/bin/time -v` peak RSS was 893,452 KiB; native image without checkpoint was 403,332 KiB. These include model input and code vectors and differ in batch staging; do not read them as a pure storage allocation comparison.

Without checkpoint, exact WAL-only reopen plus the same exhaustive verification took 4.303 s for point inserts and 4.569 s for native image. The latter replays the existing ordinal-expanded `ChunkImage` record, so the rapid live commit is not a rapid recovery. This is a required part of the new operation's benchmark, not a detail to defer. At 8,192 rows, native-image WAL-only reopen also passed exact verification. These are single runs, not confidence intervals.

The working control demonstrates both the native 8 KiB constructor and a large live-apply win. It does **not** implement the transactional incremental operation below or establish its speedup. Its all-index ordinal buffer in the sorted-image arm and its whole-key replacement in both image arms are deliberately invalid as production tile loading.

#### Proposed operation and semantics

Add a batch operation with a bounded chunk-local clear mask and set mask, for example `WriteBatch::patch_chunk(key, prefix, clear: &Container, set: &Container)`. Its exact transformation under the shard write lock is `new = (old \ clear) union set`; set wins on overlap. Validate the prefix and all ordinals against invariant I8 before commit. Empty masks are a no-op. A full clear must produce a tombstone if the result is empty. The method must compose in insertion order with other operations for the same key, including `DeleteKey`, ranges, and another patch to the same prefix. Operations on distinct keys may still be grouped by the existing stable key sort.

Implement one internal apply routine shared in semantics by live commit and WAL replay. The live path resolves the current chunk from the latest memtable value or the persisted base inside the existing shard-write-lock and prefetch protocol, applies the two masks, computes the real changed cardinality, and publishes one MVCC value at the batch version. A dedicated WAL record must encode `key`, `prefix`, and the two masks using bounded native container payloads or equivalent bitmap words; replay decodes and applies **the same transform**, in record order, against its current chunk. Do not use the existing ordinal-expanded `ChunkImage` replay arm. Update WAL validation and replication parsing for the new record. Preserve the transaction's one version and atomic visibility across FWD, LIVE and ATTR keys. If a complete-chunk replace form is added, its WAL record must also replace on replay; it must not inherit the current image-union mismatch.

The haiiie tile builder can use 128-row forward chunks. For a fresh row, `clear` is empty and `set` contains its 512-bit code. For an overwrite or delete, `clear` covers all 512 positions of the touched row; `set` carries the final code bits for a put, or is empty for a delete. Repeated IDs within a tile must resolve to their final forward state in arrival order, while `LIVE` and `ATTR` mutations stay in the same transaction with their existing semantics. A tile touching the same chunk as an earlier committed tile must patch the current chunk, never replace it from an old snapshot. Bounded tiles may commit independently, as current `Writer::flush_if_large` already permits per-document atomicity rather than whole-stream atomicity.

#### Required demonstration before adoption

Implement and benchmark the incremental operation against the current point path on the same fixed 96,903 code bytes and 32-shard store. Include tile construction, all commits, checkpoint, and reopen-ready build; report WAL bytes, peak RSS, query p99 with a writer, and WAL-only recovery. Repeat with 1,024-row tiles and a sweep of tile sizes, recording the chosen size's derivation. For a fair full product comparison, also run through haiiie's ordered writer and service at matched encoder thread counts; the direct-Db figures above must not be substituted for that result.

The exactness gate needs byte-for-byte reopened `FWD` and `LIVE` equality to the point writer, filtered and unfiltered exact top-k equality, updates, deletes, put-delete-put of one ID in a single batch and across tile boundaries, repeated patches to one chunk, patch after `DeleteKey`, overlapping clear and set, chunk boundaries, the reserved maximum ordinal, checkpoint interleavings, and crash/replay at every record boundary. A separate test must demonstrate that the current bare `PutChunk` would diverge on replay without its leading delete, so the new record cannot quietly regress to that encoding. Keep the slow point writer as oracle.

Upstream should own this because it is general set algebra and WAL behavior. haiiie will add the adapter and tile assembler only after the upstream implementation and gate are green and the complete durable benchmark shows a worthwhile win.

## 2026-10-06 -- Plan for an approximate residual IVF frontend

The maintainer requested an implementation plan for approximate IVF after
the MIRACL investigation. This entry is a proposal, not implemented behavior.
Build a separately named `ResidualIVFIndex`, initially embedded and exposed
through Python. Approximation selects candidates; the existing residual
integer scorer and ascending-ID tie order still determine their ranking.
`ResidualIndex` remains exhaustive. Update OVERVIEW and the user-facing
accuracy contract when introducing the new API. No per-document float vectors
are retained, and this work does not replace the 64-byte residual codec with
centroid-subtracted codes or PQ.

The preceding MIRACL timing ratios compare a 20-worker Faiss matrix search
with haiiie's one-worker scan on an unqualified host and floating sources.
They motivate measuring candidate reduction, not a promised speedup or a
fair single-query latency comparison. A new benchmark must hold the worker
budget and query schedule equal.

### 1. Establish recall and locality before freezing storage

Use a standalone scratch experiment, private index copies and the existing
normalized MIRACL vectors. Train a coarse router, assign each document to
one list, select query lists, and score their candidates with the unchanged
integer scorer. Start with spherical k-means in normalized embedding space;
this is a proposed routing metric, not a demonstrated optimum for the
integer residual score. Use a reproducible training sample, separate tuning
queries from evaluation queries, and record list imbalance as well as recall.
Try `nlist` 256, 1024 and 4096 as experiment points, not production defaults.

Measure time in routing, membership/filter admission, FWD planning and reads,
scoring and top-k. Count candidates, distinct forward chunks and bytes read.
Current FWD rows follow document IDs, with 128 residual rows per chunk. Under
an illustrative independent assignment assumption, probing 250 of 4000
equally sized lists selects 6.25% of rows but touches
`1 - (1 - 250/4000)^128 = 99.974%` of chunks. This is derived arithmetic,
not a measurement of MIRACL. Candidate reduction can save scoring without
reducing storage reads proportionally.

Start with one canonical document-ID FWD copy and dedicated list postings.
If scatter dominates, measure a list-packed prototype before choosing its
format. That alternative needs stable external IDs mapped to list-local slots,
filter translation and atomic relocation on reassignment; a permanent second
64-byte code copy is not a free optimization. Choose the layout from measured
latency, build and space results, rather than assuming IVF implies sequential
list reads in today's format.

### 2. Define training, persistence and ownership

Proposed Python surface: `ResidualIVFIndex.open_local(..., model_path=...,
nlist=..., create=True)`, `train(training_vectors)`, `is_trained`,
`add_with_ids`, `delete`, `checkpoint`, and matrix `search(..., nprobe=...,
threads=...)`. Creation is untrained; opening an existing index obtains
`nlist` from persisted metadata and rejects conflicting requested settings.
The supplied residual model remains the codec; `train` fits only the coarse
router. Reject ingest/search before training and require `1 <= nprobe <= nlist`.
Keep the existing signed-score return convention and padding.

Persist immutable centroid parameters, normalization/metric, training version,
dimension, residual model identity and a content fingerprint. Centroids are
model parameters, not retained document embeddings: a 4096 by 384 FP32
codebook has a raw payload of 6 MiB, excluding metadata and storage overhead.
Training floats are transient. A trained generation cannot be retrained in
place; a different router requires a new build. Initial v1 conversion from
an existing residual index requires the caller's source embeddings, since
the index cannot recover the original vectors for the same assignment rule.

Use distinct reserved kinds for IVF metadata, list memberships and packed
document-to-list assignments; never consume the caller's ATTR term space.
Introduce a layout discriminator/version at the fixed META address so
ordinary writers and old binaries refuse an IVF-managed namespace. Stage
bounded immutable codebook chunks before atomically publishing a complete
trained state, preventing partial creation from appearing usable. Keep these
records in yesno so commit, backup and replication include them. Match the
loaded codebook identity to every search snapshot; do not mix generations.

### 3. Preserve transactional updates and exact candidate scoring

For each upsert, encode and assign the new vector, remove its previous list
membership, and commit new membership, assignment, code, liveness and requested
attributes together. Deletion removes membership and assignment with the row.
Track pending assignments within a batch so repeated IDs and delete/re-add
sequences observe earlier staged changes. Extend packed ingestion with these
same operations and account for them in atomic batch limits.

Atomic commits alone do not prevent two read-modify-write writers from using
the same stale assignment. V1 needs one enforced mutation owner, serialized
from reading the old assignment through commit; do not claim arbitrary
concurrent writers without a conflict protocol. All entry points must obey
that ownership rule. Existing generic compaction must explicitly refuse IVF
before any mutation until it can rewrite the new memberships and assignments
along with its ID remap.

Open one snapshot for selected list postings, LIVE, user filters and FWD.
Evaluate `LIVE AND user_filter AND union(selected_lists)` before scoring;
filtering after top-k would drop valid filtered neighbors. Stream block masks
and score each admitted document once, rather than materializing the corpus
through `load`. Add a snapshot-bound internal row execution path: obtaining
candidate IDs on one snapshot and calling today's `RowSearch::execute`, which
opens another, is incorrect under writes. An evicted strict snapshot fails
the attempt and discards every partial result.

Probe exactly the requested number of lists in v1, with deterministic
centroid ties. Fewer than k admitted documents produce the existing padding;
there is no silent probe expansion or candidate-count cutoff. At
`nprobe == nlist`, results must equal exhaustive residual search on the same
snapshot, including filters, scores and ID ties.

### 4. Implement batching as shared work

The current Python native matrix call loops over independent `RowSearch`
executions. Replace that pattern in the new frontend with one pinned snapshot,
bounded query tiles, reused prepared scorers, and a schedule that coalesces
candidate forward chunks across the tile. Borrow a chunk once and score its
rows only for queries whose selected lists and filters admit them. Keep one
bounded top-k heap per query and preserve input query order.

Tile size must be measured: one prepared residual query already holds
`62 * 256 * 8 = 126,976` bytes of full lookup tables before its weights and
tail. Preparing the whole query matrix eagerly is not a bounded-memory
batch engine. Use one worker budget across the call, release the Python GIL
around native work, and avoid nesting a query pool with row-scan pools.
Output allocation necessarily scales with query count times k; scratch must
stay bounded by the chosen tile and workers.

### 5. Prove the contract and choose settings from evidence

Keep the exhaustive residual scorer as the oracle. For partial probing,
compare against brute force over the explicitly selected candidate set;
for all-list probing, require complete score/ID equality with the exhaustive
index. Cover centroid ties, empty lists, list zero, skew, fewer than k
candidates, boolean filters, thread counts and batch versus single-query
results. Inject concurrent changes between admission and row reads to prove
one-snapshot semantics. Test overwrite relocation, ordered repeated IDs,
delete/re-add, failed publication, checkpoint/reopen, wrong model, unsupported
layout and compaction refusal. Add allocation budgets for query tiles and
membership width without raising existing exact-path budgets.

Benchmark nlist/nprobe curves against exact residual results as well as MIRACL
qrels, reporting recall@10 and @100 separately. Reuse identical vectors,
queries, k, filters and total worker budgets for Faiss controls. Separate
single-query median/p95/p99 latency from batch throughput; measure multiple
batch sizes, warm and cold reads, and CPU/disk quiet at both ends of each cell.
Record clean haiiie/yesno revisions and the upstream gate verdict. Split build
cost into coarse training, assignment, residual encoding, writing, checkpoint
and reopen; report codebook, assignment and list storage plus total allocated
bytes. No default nlist, nprobe or query tile size is justified yet.

### 6. Roll out embedded first, then served

Keep training and routing in the embedding/frontend layer. Core owns reserved
keys, transactional index maintenance, snapshot-bound row admission and top-k;
its two-dependency budget stays unchanged. Add Python lifecycle and reopen
coverage and run the workspace gate and the separate Python checks.

The existing SetStore snapshot and batch boundaries are the initial transport
contract. Embedded IVF need not wait for new yesno batching. Once its layout
and access pattern are measured, exercise the same semantics over PeerStore
and follower replication, including model delivery/identity and transaction
limits, with the real-process E2E gate. Request further transport primitives
only for a measured limitation. A served frontend is a later milestone, not
implied by the first embedded release.

## 2026-10-06 -- Prior work for approximate search driven by yesno set operations

The maintainer redirected the IVF plan: optimize the algorithm for yesno's
set arithmetic, and review prior work before choosing it. This review replaces
the earlier assumption of one spherical-k-means assignment per document with
two research candidates. It does not implement either one, select a format,
claim novelty, or establish performance on MIRACL.

### Relevant primary sources

* **Tellez, Chavez and Navarro, Succinct Nearest Neighbor Search**
  ( SISAP 2011, journal version 2013 ). NAPP represents each object by its
  nearest references, indexes reference memberships, and retrieves objects
  sharing at least a threshold number of references with the query. This is
  the closest algorithmic match: similarity routing becomes a set-overlap
  problem. Learned centroids in place of sampled references would be our
  adaptation. [Author-hosted journal paper](https://users.dcc.uchile.cl/~gnavarro/ps/is12.pdf).
* **Kaser and Lemire, Compressed bitmap indexes: beyond unions and
  intersections** ( 2014 preprint ). Studies threshold outputs that remain
  bitmaps, including bit-sliced counting, a Boolean dynamic program called
  LOOPED, and algorithms exploiting runs. Their results depend on bitmap
  representation and density; EWAH measurements are not yesno Roaring results.
  This supplies execution alternatives for the NAPP predicate.
  [Paper](https://arxiv.org/pdf/1402.4466).
* **Rinfret, Patrick O'Neil and Elizabeth O'Neil, Bit-Sliced Index Arithmetic**
  ( SIGMOD 2001 ). Establishes arithmetic and top-k selection over bit slices,
  including ranking documents by matching-term counts. Relevant to a
  coarse overlap scorer; it does not justify reviving a full weighted-residual
  bitmap scorer that our earlier experiments rejected.
  [Author-hosted paper](https://www.cs.umb.edu/~poneil/SIGBSTMH.pdf).
* **Babenko and Lempitsky, The Inverted Multi-Index**
  ( CVPR 2012; TPAMI 2015 ). Uses product coarse quantization and ordered
  traversal of cells. The paper stores postings for joint cells; representing
  those cells as intersections of factor postings is a proposed execution
  adaptation, not what its benchmark measured.
  [Journal paper](https://cmp.felk.cvut.cz/~toliageo/rg/papers/BabenkoLempitsky_PAMI2014_The%20Inverted%20Multi-Index.pdf).
* **Baranchuk, Babenko and Malkov, Revisiting the Inverted Indices for
  Billion-Scale Approximate Nearest Neighbors** ( ECCV 2018 ). Reports a
  strengthened ordinary inverted index outperforming IMI, including on deep
  descriptors. This is counter-evidence to choosing product partitions just
  because their algebra is attractive. It does not measure text embeddings.
  [Paper](https://arxiv.org/abs/1802.02422).
* **Naidan, Boytsov and Nyberg, Permutation Search Methods are Efficient,
  Yet Faster Search is Possible** ( PVLDB 2015 ). Compares NAPP and other
  permutation methods with alternative search structures. NAPP is not a
  universal winner; routing overhead matters especially when the final
  distance is cheap. Measure the complete pipeline, not the threshold kernel
  alone. [Paper](https://www.vldb.org/pvldb/vol8/p1618-naidan.pdf).
* **Chen et al., SPANN** ( NeurIPS 2021 ). Balanced clusters and extra
  memberships near boundaries provide a modern precedent for overlapping
  inverted lists. Its stored-vector replication and disk layout differ from
  our proposed shared code store plus bitmap memberships; its performance
  does not transfer. [Paper](https://papers.nips.cc/paper/2021/file/299dc35e747eb77177d9cea10a802da2-Paper.pdf).
* **Norouzi, Punjani and Fleet, Multi-Index Hashing**
  ( CVPR 2012, TPAMI 2014 ). Exact Hamming lookup uses substring buckets
  and a covering-radius argument. It is distinct from product-centroid IMI.
  Its proof does not cover haiiie's query-dependent weighted residual score.
  [Authors' paper](https://www.cs.toronto.edu/~fleet/research/Papers/chunkingCVPR12.pdf).

Two further bitmap/quantization papers narrow rather than strengthen the
recommendation. **Polysemous Codes** uses trained PQ labelings for Hamming
prefiltering; our residual signs do not inherit that training or its distance
behavior. [Paper](https://arxiv.org/abs/1609.01882).
**bImageLSH** prunes index-file reads using compressed image-membership
bitmaps, but evaluates images represented by multiple descriptors, not one
embedding per document, and reports I/O-volume savings rather than a stable
query-latency result. Treat it as an I/O-pruning precedent, not a matching
ANN benchmark. [Paper](https://arxiv.org/pdf/1912.07101).

### Candidate A: overlapping centroid memberships and a bitmap threshold

Proposed specialization: train P centroid parameters, associate each document
with r distinct centroids, and store each membership set as a yesno key B_i.
Keep one residual code per document. For a query, select L centroids Q and
let U be LIVE intersected with the user's Boolean filter. Candidate admission
is the following exact set predicate; its relationship to residual neighbors
is approximate:

```text
C(q) = U intersect {d : sum over i in Q of [d in B_i] >= t}
```

There is no per-document scalar counter requirement in this specification.
For example, two matches out of three lists is just
`(A AND B) OR (A AND C) OR (B AND C)`. Small thresholds can use reusable
Boolean state; larger widths warrant a comparison against bit-sliced counting
and sparse merging. Preserve container-kind dispatch: expanding every sparse
posting into a dense bitmap can erase the benefit. Do not turn a reusable
circuit into a cloned expression tree with repeated leaf reads and call the
operation count unchanged.

Ordinary single-assignment bitmap IVF is the r=1, t=1 control. L is analogous
to nprobe, P to nlist; r and t must be explicit parameters if this extension
ships. An all-P-lists search with t <= r and no candidate truncation admits
every live document, giving an exhaustive residual oracle. Reassignment must
atomically remove all obsolete memberships, increasing write work with r.
The construction creates sparse routing features rather than relying on
the roughly half-filled sign planes of the existing binary codes.

### Candidate B: derive product cells from component sets

Store memberships A_i and B_j for two coarse subquantizers. A virtual cell
has membership `A_i AND B_j`. For the selected cell pairs Pq, evaluate:

```text
C(q) = U AND OR over (i,j) in Pq of (A_i AND B_j)
     = OR over i of ((U AND A_i) AND OR over j with (i,j) in Pq of B_j)
```

This factoring preserves the selected pair set and exposes Boolean work to
yesno. It is not generally equivalent to intersecting two independent unions:
that would add unselected Cartesian-product cells. With K centroids per half,
2K membership keys describe K squared potential cells, at a cost of two
memberships per document. This saves cell-key bookkeeping, not necessarily
bytes or query work. Repeated component reads, dense intermediate unions,
correlated subspaces and empty cells can all make it slower than materialized
joint cells. Compare both representations of identical assignments before
crediting bitmap factorization with a win.

### What yesno actually provides

Source inspection was read-only, at sibling HEAD
`0fda7aff5c403fef17efb1018c6fe7b3f267cc3f` with other sessions' dirty files;
haiiie's recorded pin remains `52ab72949426862da8ef2b12476489880b9e4698`.
This is a capability review of those sources, not an integration gate verdict.

* `yesno-core/src/stream/dynamic.rs` supplies lazy AND, OR, XOR, difference
  and bounded complement expressions; `Snapshot::key_expr` binds a stored
  key to its snapshot. Planned streams can return candidate containers.
* `yesno-core/src/jit.rs` fuses eligible Boolean expressions for cardinality.
  That terminal returns a scalar count, not candidate masks or a match count
  for every document. A cheap cardinality benchmark is not a benchmark of
  candidate delivery. Sparse arrays and runs also follow different paths.
* There is no threshold variant in `Expr`. Arbitrary-precision integer lenses
  and packed-view any/all/parity folds are not a per-ordinal threshold stream.
  Counted bit-matrix multiplication exists, but computes/materializes its
  output matrix; it is not evidence for a sparse batched ANN implementation.
* `yesno-plugin/src/ipc.rs` exposes key lanes and batched block delivery, not
  a general expression-lane request. `SetSnapshot` likewise does not currently
  expose an expression stream. Algebra possible inside yesno-core is not
  automatically available through haiiie's peer adapter on its pinned snapshot.

A generic threshold stream or expression-result peer handle belongs upstream.
First compare working scratch implementations and transport costs; do not
reissue the withdrawn bit-sliced lens proposal or put a research kernel into
haiiie-core. Simple Boolean evaluation can exercise the algebra now, without
assuming a fused candidate-mask JIT exists.

### Revised experiment and limits

The next experiment should compare the single-assignment bitmap IVF control,
overlapping memberships with threshold admission, and factorized versus
materialized product cells. Hold the residual codec, corpus, query set,
filters, snapshot and worker budget fixed. Measure candidate recall against
exhaustive residual top-k separately from qrels recall, routing time, posting
containers and bytes read, admission time, FWD chunks touched, final scoring,
memory and update/build amplification. Use both single queries and bounded
batches; reuse common membership lanes across a query tile instead of
constructing a dense query-by-document matrix. The matrix-call speedup is not
assumed. No source-paper latency or dataset optimum is a tuning constant here.

All three candidates still pay for scattered FWD reads. They can reduce score
computations without proportionally reducing disk traffic. Highly selective
filters should also be compared with exhaustive filtered scanning; filter
cardinality can guide work budgeting but cannot prove residual recall.

The archived Hamming-MIH experiment remains negative evidence for that exact
algorithm on its measured GloVe codes: 2.680 ms versus a 1.307 ms flat in-memory
Hamming scan at 1,183,514 rows, one thread and k=10. It is not a yesno benchmark
or a test of either new candidate. Its statement that MIH cannot compose with
filters was too strong and is incorrect as an algorithmic claim: bucket
candidates can be intersected with a predicate. Finding enough filtered
neighbors may require wider radius expansion; the recorded unfiltered
experiment did not establish a universal filtered impossibility.

Research recommendation: begin with the overlapping-membership threshold
control family, and keep product-cell factorization as the second arm. This
uses the literature to choose experiments, not to declare a winning engine.
Both are adaptations of known methods; any future novelty claim would require
a more specific contribution and a wider search.

## 2026-10-06 -- Implementation roadmap for bitmap-driven residual ANN

The maintainer asked to materialize the plan after the prior-work review.
This is the current implementation specification; it supersedes the earlier
single-assignment-first plan, not the recorded measurements. Work packages
A0-A5 are individually tracked in TODO. All remain unimplemented at this
entry. The preceding literature review supplies the sources and distinguishes
published methods from our proposed yesno execution adaptations.

### Decisions and mathematical contract

Start with overlapping centroid memberships and threshold admission, with
single-assignment bitmap IVF as the same-family control. Product-cell
factorization is an experimental challenger. A1 chooses what graduates to
production; no second persisted layout is built speculatively.

For this first target, let P be nlist, r the fixed number of distinct
assignments per document, L the requested nprobe and t the minimum matches.
Training produces immutable normalized centroid parameters. Document and query
assignment rank centroids by dot product with the normalized input, with
centroid ID breaking ties. Persist the routing rule and model identity;
do not quietly replace it with residual Hamming distance. Let Q_L(q) be the
first L query centroids, B_i their document-membership sets, and U the live
documents satisfying the user's filter on the pinned snapshot:

```text
C(q) = U intersect {d : count({i in Q_L(q) : d in B_i}) >= t}
answer(q) = first k of C(q), ordered by (residual score descending, ID ascending)
```

Require `1 <= r <= P`, `1 <= L <= P` and `1 <= t <= min(r, L)`.
Each live document must have exactly r distinct assignments. This makes the
ordinary IVF control r=1, t=1; L=P admits all U for every valid threshold.
Increasing L with fixed t produces a candidate superset, but qrels recall need
not increase monotonically because the final residual ranking differs from
human relevance. Validate candidate inclusion and relevance separately.

Keep one canonical 64-byte code per document. Centroid parameters are a small
model artifact, not retained source embeddings. Multiple memberships duplicate
postings only. No candidate-count cap, automatic probe expansion, centroid
retraining or alternative residual scoring is hidden in v1. Fewer than k
admitted documents use the existing missing-score and ID padding.

### A0: executable definitions and independent oracles

Create a standalone crate and bounded benchmark driver under
`.agents-workspace/tmp/bitmap-ann/`; no study-only API enters production crates.
Its manifest records input/model hashes, codebook bytes/hash, training seed,
training/tuning/evaluation query IDs, source revisions and dirty-state hashes,
thread counts and storage configuration. Source data and original ragrug
indexes remain read-only; persistence tests use fresh private directories.
The existing artifacts under `.agents-workspace/tmp/miracl-thread-bench/`
locate the EN/JA corpora and provide exhaustive-score references, not a
qualified timing baseline.

Before timing, construct an obvious per-document membership-count oracle and
full-sort residual oracle. Test all threshold values on small fixtures;
absent/empty sets; duplicated input list IDs, which must be deduplicated or
rejected; scalar filters with AND/OR/NOT; ties; sparse IDs; and boundaries near
65,536. Product-cell admission must equal the union of the selected joint
cells, not an accidental Cartesian product. All-probe equality must exercise
the postings path even if production later bypasses it with an exhaustive scan.

**Exit:** reproducible candidate sets and complete score/ID equality for every
implementation against its oracle. Runtime estimates or a count-only checksum
do not satisfy this package.

### A1: measure routing and real set execution

Use a two-stage study so the full corpus is not rebuilt for a combinatorial
grid. First calibrate on a fixed bounded document sample and tuning queries;
then freeze shortlisted configurations and evaluate the full 1M-row EN/JA
corpora and held-out query IDs across the available residual models. Training
uses document vectors only. The partition and seed must be written before
examining tuning outcomes; earlier use of this dataset means this is a held-out
configuration comparison, not a claim of a previously unseen benchmark.

Initial experiment values, not shipping defaults: P in {256, 1024, 4096},
r in {1, 2, 4, 8}, t in {1, 2, 4} where valid, and L in
{16, 64, 256, P}. These bracket routing granularity, posting replication,
threshold work and the exhaustive endpoint. Refine probe values only on the
tuning partition. Train one codebook per P and reuse its ordered document
assignments across r, rather than confounding the membership comparison with
different training runs. For product cells, compare factorized and materialized
representations of exactly the same assignments and selected pairs.

Implement and compare these execution paths on persisted yesno keys:

| arm | work to measure |
|---|---|
| ordinary bitmap IVF | union of selected lists, intersected with U |
| overlapping memberships | threshold admission using Boolean state versus an existing bit-sliced counter control |
| product-cell challenger | union of joint-cell postings versus factored AND/OR over component postings |
| exhaustive reference | current residual scan, including its selective-filter path |

The threshold Boolean reference can update temporary masks from high threshold
down to j=2: `C[j] |= C[j-1] & B`, then `C[1] |= B`. Descending order is necessary
so one input does not contribute twice. Reuse state per chunk; compare sparse
and run-aware execution before choosing dense expansion. A recursive cloned
expression tree is not an implementation of shared circuit state. Keep any
new generic operator in scratch until the upstream decision in A2.

Measure warm and separately constructed cold reads, no filter and documented
independent/correlated filters, one worker and equal-budget parallel runs,
single queries and bounded batches. Initial batch experiment sizes are
1, 8 and 32, testing reuse without preparing every query at once. Break out
centroid routing, posting planning/read, admission, FWD read, integer scoring
and heap work. Also record bytes and container kinds consumed, FWD chunks
touched, allocations, peak memory, index bytes and update operations per
document. Build phases remain separate: training, assignment, encoding,
write, checkpoint and reopen. Batch throughput is not single-query latency.

**Decision:** compare latency/space/build tradeoffs at matched residual-neighbor
recall@10 and @100, with MIRACL qrels recall reported separately. A design
graduates only after repeated qualified end-to-end runs demonstrate a useful
tradeoff against the controls at a stated recall level. A faster Boolean
microkernel or smaller candidate count alone is insufficient. Use clean pinned
sources with the upstream verdict for qualifying results; exploratory results
on floating sources are labeled as such. If all arms lose, record that result
and keep the production exact path. If FWD reads dominate, a separate
list-packed-layout experiment must justify its ID mapping and storage cost
before A3; it is not an automatic consequence of the ANN plan.

### A2: settle the upstream boundary with an actual caller

For the winning arm, first establish whether existing yesno Boolean streams
and container operations suffice. If they do, do not request a new primitive.
If threshold execution needs a generic operator, the prescription contains
working scratch code, full candidate-mask differential checks, representation
and allocation measurements, and end-to-end impact. Specify a lazy stream
bound to an existing snapshot, bounded scratch and correct sparse-prefix
seeking; a scalar cardinality terminal cannot fulfill that contract.

Peer expression-result lanes are a distinct question from an embedded
threshold implementation. Their contract must retain the caller's snapshot,
stream bounded candidate blocks, enforce expression/handle limits and expire
on generation changes. Compare with current key-lane transport before requesting
them. Neither core expression support nor a working direct Session test proves
the server socket path exists. yesno owns these generic implementations and
their gates; haiiie does not edit its tree. Only a recorded upstream verdict
plus integration validation permits a dependency pin update.

### A3: persist the selected index and preserve one-version execution

Implementation surfaces are `haiiie-core/src/meta.rs`, `keyspace.rs`,
`index.rs`, `search.rs`, `store.rs` and `yesno_store.rs`, with routing/model
logic in `haiiie-embed`. Keep core's two direct dependencies. The intended
boundary is a snapshot-bound candidate-block producer consumed by the existing
row scorer. Its concrete trait/API is selected with the execution backend,
not a new generic expression language duplicated in haiiie.

Add a distinct persisted index kind/version at the existing fixed META address.
Reserve kinds for the router artifact, membership postings and packed reverse
assignments; include them in foreign-data collision checks. Do not borrow ATTR
terms or silently reinterpret FWD. Numeric kind assignments and the artifact
encoding are frozen with the selected A1 layout. The first target keeps FWD's
existing document-ID addressing and stores r assignments per document; list
zero needs an unambiguous representation. Bound all ordinal arithmetic.

Lifecycle is untrained -> trained-empty -> live. Compute and validate training
output before publication; stage immutable artifact chunks in bounded writes
and atomically mark the complete artifact trained. Interrupted creation cannot
serve or accept rows. Persist P, r, routing/normalization version, dimension,
residual model identity and artifact fingerprint. Retraining a live generation
is refused; rebuilding requires source embeddings supplied by the caller.

Serialize mutations from reading prior assignments through commit. A guard
must cover every write entry point for the index, not just Python calls; an
atomic batch does not resolve stale concurrent read-modify-write decisions.
Replace old memberships, reverse assignments, FWD, LIVE and requested attribute
changes together. Track pending state for arbitrary ordered repeated IDs and
delete/re-add sequences. Keep packed fresh-row writes in the same transaction
as memberships. Count the extra operations before accepting a document into
a batch; never split one document to satisfy a peer frame limit. Ordinary
writers must refuse this managed index kind. Generic compaction refuses it
before writing until a complete membership/assignment remap is implemented.

A search attempt pins one snapshot for model identity, membership, LIVE,
filters and rows. A batch uses that version across query tiles. Strict expiry
discards the whole attempt and returns an error; an internal retry, if added,
must restart the whole batch. An exact filtered scan may be a measured fast
path for selective filters, but cannot weaken the exhaustive API.

**Exit:** mutation and interrupted-publication tests on the in-memory oracle
store and real YesnoStore, reopen before durability assertions, generation/model
refusals, forced concurrent-change tests at the admission/row boundary, and
full workspace gate. Allocation budgets are calibrated by sabotage; existing
budgets are not raised. Container-shape and ID-zero fixtures are mandatory.

### A4: native query tiles and the Python contract

Proposed new class is `ResidualIVFIndex`; `ResidualIndex` remains unchanged.
Use the existing local-open pattern with explicit P/r at creation, then
`train`, `is_trained`, `add_with_ids`, `delete`, `checkpoint` and `close`.
Reopen reads P/r from metadata and rejects conflicting requested values.
Proposed query methods are:

```text
search(x, k, *, nprobe, min_matches=1, filter=None, threads=1)
search_exact(x, k, *, filter=None, threads=1)
```

Explicit nprobe makes partial routing visible; min_matches=1 means union,
not a tuned performance constant. No r/nlist performance default is chosen
before A1. These are planned signatures, not existing API. Both return the
current int64 score/ID matrices and tie order. The explicit exact method is
also useful when the application does not want routing error. It does not
substitute for testing L=P through membership admission.

In `python/src/lib.rs` and the native execution layer, release the GIL around
work, pin once, prepare bounded query tiles, reuse membership lanes and FWD
chunks across queries that need them, and maintain individual bounded heaps.
Do not nest query and row worker pools or materialize a query-by-document count
matrix. Scratch is bounded by tile/worker/list width, not corpus size; output
storage necessarily scales with queries times k. Include the existing large
prepared-query lookup tables when measuring tile memory. Preserve input query
order and scalar equivalence at the same database version.

**Exit:** complete batch/single/thread equality on a fixed snapshot, independent
partial-candidate and exhaustive oracles, validation and close/reopen tests,
allocation budgets, full Rust gate and CI-equivalent Python checks. Update the
human-facing accuracy description when this API exists, distinguishing code
quantization error from routing omissions and reporting measured build/storage
costs. OVERVIEW marks the product direction now, explicitly as unimplemented.

### A5: served and replica support is separately proven

Extend `haiiie-peer`, the named gRPC query surface and serving model loading
only after the embedded algorithm and actual upstream capabilities are settled.
A follower needs the same router and residual model identity, not a local
retraining step. Preserve one snapshot for all membership and row handles,
bounded arena/inline batching, generation invalidation and atomic document
limits. Snapshot expiry must not silently reconnect a cursor at a new version.

Add real-process scenarios in the existing E2E harness: leader ingest and
reopen, follower initial bootstrap/catch-up, overwrite that moves memberships,
delete/re-add, peer disconnect and generation replacement. Compare full scores
and IDs against the same candidate definition and the exhaustive mode. Run
workspace, Python and real-process E2E gates with a clean upstream-verified
pin; then measure peer and embedded execution in separate matched frames.
Embedded completion alone is not a claim that hosted or replica ANN works.

## 2026-10-06 -- Candidate ANN format: cluster-ordered physical rows with stable external IDs

The A1 interim result suggests a format experiment, not a selected format. At
P=4096 on EN e5, overlap r=8/t=2/L=64 used the same candidate rule but took
5.5 ms with cluster-sorted IDs and 9.9 ms with random-order IDs. The report
attributes the broader 1.5-2x locality effect to fewer FWD chunks touched,
roughly 7,800 down to a 500-6,000 range across cells. These are warm,
one-worker, exploratory figures from
`.agents-workspace/tmp/bitmap-ann/A1-REPORT-INTERIM.md`, before
its quiet, cold, batch, filter and mutation gates. The current document axis
equates caller `DocId` with a yesno ordinal, so sorting it by cluster changes
the IDs returned to callers. That laboratory sort is not a production format.

For the separately named approximate residual index, test a distinct,
versioned physical document axis. At bulk build, assign internal ordinals by
primary centroid and store the existing canonical 64-byte residual rows in
that order in one packed FWD stream. LIVE, user filters, primary and secondary
centroid membership, and reverse assignment records must all refer to the
internal ordinal so yesno's set arithmetic still operates directly. Persist a
physical-to-external 64-bit ID column and a snapshot-consistent external-to-
physical lookup. The former alone has an 8-byte/doc raw lower bound; the
latter's storage and lookup costs are unresolved, especially for sparse caller
IDs. Keep the canonical code once per document despite overlapping membership.
Every result must be translated to its external ID *before* score-tie ordering,
and `Filter::Ids`, put and delete must resolve external IDs in the same pinned
snapshot. The residual integer score and exact top-k over admitted candidates
must remain unchanged. The existing exact binary/residual formats remain as
they are; this would require an ANN-specific kind/version and migration rule.

Updates need one atomic publication of both maps, FWD, LIVE, filters and old
and new memberships. An overwrite can keep its physical slot while changing
membership, so incremental writes need not constantly move rows. Such writes
will erode cluster locality; a bounded delta area or explicit generation
rebuild with atomic publication must be measured before either becomes part
of the format. A sorted bulk build by itself does not demonstrate sustainable
query latency. One global ordered FWD key is the first control because it
preserves the current scan interface; splitting it by centroid would add keys,
cursor opens and different yesno shard behavior, requiring a separate test.

Measure three identical-candidate arms on the same source, codebook and
queries: random-order physical IDs; cluster-order physical IDs without maps
( the locality upper bound ); and cluster-order with durable bidirectional
mapping and real filter/write paths. Record warm and cold p50/p99, batch
latency, FWD chunks, total on-disk bytes, build/commit/checkpoint time and
update churn, plus complete ID/score/tie-order parity against the scalar
oracle. If the maps or maintenance erase the locality gain, retain the
current format. This is an adaptation of inverted-list locality and external
ID indirection to haiiie's bitmap/packed-row layout, not a claim of novelty:
Faiss describes code/ID list storage and ID mapping in its own documentation
( `https://github.com/facebookresearch/faiss/wiki/Inverted-list-objects-and-scanners`,
`https://github.com/facebookresearch/faiss/wiki/Pre--and-post-processing` );
SPFresh discusses the cost of keeping clustered lists current
( `https://arxiv.org/abs/2410.14452` ).

## 2026-10-14 -- TODO sweep calibrates fused allocation scope and retires stale lock claims

The approved tackle-todos sweep inventories eighteen unchecked items and no
actionable source TODO/FIXME comments. Source references to TODO.md in the
slug checker are informational, not work. Three file-disjoint units cover
allocation guards, read-only upstream eligibility and bounded SIMD/caller
qualification; shared documents remain parent-owned. No approximation,
worker-cap, persisted format or dependency pin change is selected.

### Allocation hypothesis, control and sabotage

`haiiie-embed/tests/scaled_allocation.rs` adds two explicitly declared tests.
The first whole-path +8 growth hypothesis was false on the healthy backend:
at dims 17 / query tile 16 / k 8 and one worker, Scaled8 counted 109 -> 377 and
Scaled12 112 -> 380 allocations over eight -> ninety-six persisted forward
prefixes. It was not repaired by raising an existing budget. Attribution
compares the exact same prefixes, snapshot.max and one LIVE read per worker
through a held lane. Sparse point fixtures contain actual Array/Run chunks;
dense packed fixtures contain Bitmap chunks, asserted by native census after
checkpoint/close/reopen. All census Containers are dropped before warm-up
and counting, since retaining them pins extent guards and undercounts reads.

The final construction uses dimensions 17, sixteen prepared queries, k 4,
workers 1/4 and FWD prefixes 8/96. Sparse fixtures have 16/192 live rows. Dense
Scaled8 has 2,728/32,736 rows, Scaled12 has 2,048/24,576; all IDs fit one LIVE
block. The sixteen input vectors use coordinate
`((query_id * 13 + coordinate * 7) % 61) - 30`; rows cycle the first fifteen
codes, and the last row alone uses code 15. An independent signed-field dot
and full score/ID sort must place that late row first for query 15. Thus a
scan skipping the tail cannot pass by retaining earlier equal-score winners.
The direct control also asserts the exact number of visited prefixes.

Healthy one-worker batch/read counts, eight -> ninety-six prefixes:

| Codec / persisted shape | Fused batch | Matched held-lane reads |
|---|---:|---:|
| Scaled8 sparse | 93 -> 361 | 57 -> 325 |
| Scaled8 packed Bitmap | 95 -> 363 | 59 -> 327 |
| Scaled12 sparse | 97 -> 371 | 58 -> 332 |
| Scaled12 packed Bitmap | 98 -> 366 | 59 -> 327 |

Two final-source healthy passes cover all eight codec/shape/worker cells.
Four-worker scorer growth beyond matched read growth is -4..7 allocations;
the fixed new slack 24 sits strictly between this and injected excess 82..93.
Earlier k8 and differently placed-row samples are not mixed into that range.
A private per-prefix allocation injection preserves every hit but fails both
codecs at both densities and worker counts. A separate skipped-tail injection
fails every complete ordered-hit oracle. All sixteen injected test cells fail
at their intended assertion; the pristine private copy passes. Existing
budgets, scalar oracles and production scoring code are unchanged. This is
an additional-haiiie-over-store guard, not a total-allocation or latency claim.
The remaining ownership cost is tracked separately rather than hidden.

Frame: root haiiie HEAD c2946e4 plus working changes, current sibling yesno
HEAD 9c09ab8 plus dirty source, Rust 1.98.1. The post-measurement upstream diff
hash is 57da036328e52f12a3615d050dea46b6163eadf351c1ad503e805428e198e4c2;
it is a source observation, not a clean upstream verdict. Scorer SHA stays
`a69a590841c375e273b1fe8b8d91462aca8406842336ce71ddc45d8828d75311`;
final test SHA is
`a43fee9a68722c39e3746f01bdb280eb13464717dff44ca54c0012a7501329ea`.
Full construction, cell counts and sabotage exit/assertion logs are in
`.agents-workspace/tmp/todo-scaled-allocation-20261014/measurement-data.json`.
The unit's eleven-step gate passes format, workspace Clippy, all 231 Rust
tests and structural checks, but exits 1 for the existing dirty/mismatched
upstream pin. Parent final validation follows separately.

Automatic review initially rejected an unexplained differential-budget edit;
no edit landed from that rejection. The evidence-first attribution and
independently calibrated failures resolve it without pending approval or
weakened existing assertions.

### Current upstream boundaries and stale obligations

The read-only audit compares full published 9ed609f and candidate 44d44ee,
not just the latter's last commit. C and Flight Python/Java/Go gates are
applicable and are represented by the historical exact-SHA eleven green CI
jobs. PostgreSQL/MySQL/Search source-bound verdicts are still absent from the
reviewed candidate evidence. The pin remains unchanged. Report, full trees,
122-path delta and hashes are in
`.agents-workspace/tmp/todo-pin-audit-20261014/REPORT.md` and SOURCE_STATE.json.

No production packed signed-dot/top-k channel request exists. Secure checkpoint
control needs both haiiie's TLS identity/CA support and upstream explicit
plugin credential/admission wiring; PluginSpec mounts only the socket and
has no Secret reference. The generated admin client identity must not be
handed to arbitrary plugins implicitly.

ChunkPut is a separate real protocol feature, already in the published tree:
union-only containers commit atomically in one frame, capped at 64 records.
It has no public shared-client method or reviewed real-socket client arm, so
PeerStore socket writes still use points. A fresh additive FWD/LIVE/ATTR
batch can use it only after that client seam and integration exist; clears
and oversized atomic batches must retain a single fallback transaction.
The missing seam is queued, not bypassed with another production framing
client, and a prescription is held until a working caller and benchmark.

The old per-chunk RwLock task is narrowed to the remaining checkpoint mutation/
allocation critical region: published readers, previous-tree enumeration and
fsync already run outside the old store hold. The process-directory claim is
also corrected: the flock is per directory and distinct directories can
coexist; OPENED_DIRS is an ever-opened-path punching-safety registry. Only
multi-index daemon routing remains a deferred product choice. No routing or
security design is silently implemented.

Those stale mechanisms had survived into DEFAULT_SHARDS rationale, CLI
threads/shards help and the operations guide. They now date the old sweep,
state the published-read behavior and retain the measured derivation of 32
without calling it a current worker ceiling or optimum. Historical same-code
writer tails are labeled as such instead of setting current shard policy.
No runtime option, threshold or storage behavior changes.

### Parent validation and bounded qualification outcome

The parent ran the final eleven-step workspace gate after reviewing the new
test and source/documentation diffs. Format, all-target/all-feature workspace
Clippy, all 231 Rust tests and every structural check passed. The shared-tree
gate exited 1 solely because the sibling is dirty HEAD 9c09ab8 rather than
the published clean 9ed609f pin. Log:
`.agents-workspace/tmp/todo-sweep-final-gate-20261014.log`.

An isolated copy of the final integration source against clean full candidate
`44d44ee751a2dc5e65b47b7a83fe992900f484a4` passed all eleven gate steps,
including 231 tests. Only that private copy's dependency pin and CI checkout
references were changed. Log:
`.agents-workspace/tmp/todo-sweep-integration-gate-20261014.log`;
copy construction is recorded in
`.agents-workspace/tmp/todo-sweep-integration-location.json`.
This establishes haiiie integration, not the missing upstream gate verdicts.
The published pin remains unchanged. A real `haiiied --help` invocation also
passed and displayed the corrected threads/shards text.

After those builds and tests finished, the saved-binary qualification unit
attempted six Scaled8 original/fallback/dotprod triples at eight workers and
four public Python original/candidate pairs per codec at default one worker.
The harness-prepared MIRACL EN e5 frame has 1,002,235 rows, D=384, batch 16,
k=100, clean candidate 44d44ee and rustc 1.98.1. Before prospective timing,
all 799 Rust queries matched complete ordered top-100 hits and prepared
weights across three arms; 32 Python queries per codec matched complete
ordered int64 score/ID arrays. The public caller includes conversion and query
preparation, unlike the Rust prepared-query frame; their numbers must not be
pooled.

All 34 prospective cells failed the start-edge host gate: eighteen Rust cells
and sixteen Python cells, zero timed cells and zero qualified groups. Every
affinity core must be at least 85% idle, host idle at least 85%, and disk bi+bo
below 20,000 blocks/s at both edges, without own-thread credit. Rust's minimum
affinity-core idle was 0.0-23.9%; Python's CPU 16 idle was 5.5-76.6%. Foreign
load persisted despite no parent builds/tests during the measurement window.
No speedup, short-batch crossover or seventeen-query tail claim follows.
Both qualification tasks stay open. Source/model/query/binary fingerprints,
arm orders, complete parity and exclusions are recorded in
`.agents-workspace/tmp/todo-scaled-qualification-20261014/REPORT.md` and its
FINGERPRINTS.json / SUMMARY.json.

Normal search-only database opens changed the reused scratch fixtures' LOCK
epochs and shard WALs. Inspection classified every appended record as a
48-byte type-10 EpochFence with an eight-byte body and commit_version 0:
384 bytes per Scaled8 shard across eight opens, 336 per Scaled12 shard across
seven opens. MANIFEST SHA and every .yno file's size, allocated-block count
and mtime stayed unchanged; no document mutation or checkpoint was requested.
This is not fixture byte identity. No WAL was truncated, restored or reset;
future strict immutable-input retakes must construct private fixture copies
before opening. FIXTURE_OPEN_BOOKKEEPING.json preserves the observations.

## 2026-10-14 -- Clean-source FWD allocation attribution

The continued TODO sweep studies `scaled-store-allocation-cost-study` without
changing production or upstream source. A host preflight still read 57-65%
idle in its interval samples, so no latency comparison was attempted. The
deliverable here is operation-level allocation attribution, not a claim that
allocation dominates elapsed time or that removing one allocation yields a
proportional speedup.

Construction: a standalone release probe uses the existing testkit Counting
allocator against clean full yesno
`44d44ee751a2dc5e65b47b7a83fe992900f484a4`, rustc 1.98.1 and the isolated final
haiiie integration source. No new unsafe code is introduced. The harness-prepared
MIRACL EN e5 Scaled8/12 fixtures each contain 1,002,235 live rows at D=384.
Independent sparse copies are made with `cp --reflink=never --sparse=always -a`
before opening; this filesystem does not support reflinks. COPY metadata and
post-run original-fixture size/mtime/block-count and MANIFEST checks confirm
the original fixtures were not opened or changed. Ordinary open bookkeeping
affects only the private copies. This is neither a storage-cold experiment
nor a new ranking-quality comparison.

The probe holds one snapshot per codec, warms its native FWD walk, then counts
plan construction separately from consuming containers. No census Container
is retained during the ordinary walks. It counts native cardinality-only
walks, haiiie's held-lane callback walk, and a 256-prefix retained/released
ownership control. Callbacks and digests use stack state; logging and result
formatting are outside armed allocation regions. Final-source runs compare
every native/adapter Bitmap word exactly over all 119,315 chunks per run,
with no mismatches. A digest is a sanity check, not the equality oracle.

| Surface, one complete FWD walk | Prefixes | Plan/open allocations | Payload-walk allocations |
|---|---:|---:|---:|
| Scaled8 native, two repetitions | 47,726 | 2,965 | 143,178 each |
| Scaled8 haiiie held lane | 47,726 | 2,970 | 143,178 |
| Scaled12 native, first repetition | 71,589 | 4,548 | 240,273 |
| Scaled12 native, second repetition | 71,589 | 4,432 | 240,288 |
| Scaled12 haiiie held lane | 71,589 | 4,437 | 240,233 |

All full-corpus FWD chunks are actual Bitmap containers. Scaled8 pays exactly
three allocations per consumed chunk; the adapter adds five at opening and
none per payload beyond the native walk. Scaled12 cannot be described as a
fully cached three-allocation walk: the bounded striped verification cache
can allocate during both misses and old-generation promotion. The direct
per-next_chunk histogram is 55,567 chunks at three allocations, 7,914 at four,
6,983 at five, 900 at six, 161 at seven and 64 at eight. The histogram is not
a count of CRC misses: promotion can allocate without a CRC. Native and
adapter counts vary with that cache state; their differing totals are not
evidence of an adapter speedup. Metadata-only next_cardinality consumes all
matching prefixes/cardinalities with zero allocations after plan construction.

Independent checkpoint/close/reopen controls each have 96 identical chunks:
Array ordinals `[7,19,200,60000]`; a Run interval `[1000,6000]` inclusive;
and a Bitmap of every even offset. Every persisted ordinal is compared with
its input container, including the nonzero-start Run. Counts are stable across
the two unretained repetitions and after release:

| Persisted control | Ordinary reads | Reads with all 96 Containers retained | Reads after release |
|---|---:|---:|---:|
| Array | 288 | 192 | 288 |
| Run | 384 | 288 | 384 |
| Bitmap | 288 | 192 | 288 |

Native planning is eleven allocations for each control; cardinality-only
consumption is zero. Retaining only the first 256 FWD containers in each real
codec changes bounded payload counts 768 -> 512 -> 768. That isolates one
allocation per independently owned extent, and explains why retaining census
containers before counting would understate normal reads. It is a control,
not a proposed full-index cache.

Source attribution at this pin: `db/store.rs::read_container_for_in` copies
integrity/header bytes via `SegmentedMmap::read_at_in`; the packed and standalone
branches differ, but both allocate that small Vec. `segment.rs::buffer_from`
allocates an ExtentGuard Arc when no live owner for that cell remains.
Arrow 59.3.0 `Buffer::from_custom_allocation` then allocates its Bytes Arc.
Run payload sizing reads its two-byte length header separately. This accounts
for the steady controls; verification-cache misses/promotions and node planning
add other allocations. Counts do not measure allocated bytes, retained memory
or CPU time.

The next measured candidate should preserve all integrity checks while moving
fixed-size metadata reads to caller-owned or stack storage. Removing extent
ownership is a separate lifetime/reclamation design and is not justified by
these counts. No unsafe raw-slice shortcut, full-key materialization, budget
increase or upstream prescription is shipped. A working implementation with
qualified elapsed-time and heap-byte attribution is still required; the TODO
remains open with narrower next steps.

Artifacts: `.agents-workspace/tmp/store-read-attribution-20261014/` contains
the scratch source, lockfile, COUNTS.json, COPIES.json, SOURCE_STATE.json and
probe logs. Final probe binary SHA is
`7e5d3bb8f35b469bef4c49b2d1a4ce4f3424b5bbc7ec235fa590c43ca6aaf6c4`.
Private rustfmt and Clippy with `-D warnings` pass, and the final probe exits 0
with every mask/ordinal assertion satisfied. Production scorer/native-extension
hashes are unchanged from the preceding parent gate; this continuation changes
only tracked JOURNAL/TODO documentation and private research artifacts.

## 2026-10-14 -- Fresh residual ChunkPut consumer works through real sockets

The next TODO continuation rechecked upstream read-only: current sibling
HEAD 147f85a plus dirty restore work adds no shared-client chunk-write method
or served packed signed-dot terminal, and no newly reviewed exact-candidate
PostgreSQL/MySQL/Search verdict was found. The published dependency pin stays
unchanged. The Python qualification preflight at CPU 16 read host idle 45%,
core idle 8.0%, disk bi+bo 3,488 blocks/s and zero own jiffies: not quiet.
No new timing comparison was run or qualified.

Independent correctness work supplies the missing consumer construction for
`peer-socket-additive-container-client`. A release scratch executable links
the final isolated haiiie source and clean full yesno
`44d44ee751a2dc5e65b47b7a83fe992900f484a4`; a separately running yesnod is
rebuilt from that same clean private source with Rust 1.98.1. This is a debug
daemon, not a benchmark artifact. No upstream files or gates are changed/run.
The raw framing helper lives only under scratch; production PeerStore still
uses the shared client. It adds no new unsafe code or request callback API.

Construction: fit Scaled8 on 128 transient 17-coordinate vectors with
`((id * 13 + coordinate * 7) % 61) - 30`. Create model-bound empty indexes in
namespaces 7 and 8 before starting the 32-shard daemon. A capturing MemStore
records the actual production Writer batch for IDs 0..127, with term 9 on
every third ID. Every captured operation is an Insert; no clear, removal,
replacement or STAT invalidation is silently dropped. Namespace 7 receives
one ChunkPut, namespace 8 one Apply of the equivalent point operations.
Each has 8,867 point operations, within the greeting's advertised write cap.

Aggregation by ( key, prefix ) produces exactly three records: FWD Bitmap,
LIVE Run and ATTR Array. Runs are encoded as inclusive [start,end] pairs,
not copied from native [start,len_minus_1] storage. The encoded requests,
including the twelve-byte frame header, are 221,691 bytes for Apply and
8,373 for ChunkPut ( 26.48x ). This excludes replies, paged verification reads,
model fitting, metadata creation and checkpointing. It is a real encoding
comparison on equal atomic document units, not an ingestion-time result.

Fresh independent fixtures pass in both arena and inline configurations:

- An old snapshot sees no FWD/LIVE/ATTR additions; a new snapshot at the
  returned commit version sees all expected sets. Every paged ordinal is
  compared against the captured point-batch BTreeSet. The source path supplies
  the one-WriteBatch commit guarantee; these old/new checks alone are not a
  calibrated concurrent-intermediate-visibility test.
- A valid first record followed by an unsorted Array or reversed Run commits
  neither record and leaves the visible version unchanged. The connection
  remains usable for further reads/writes.
- Sixty-four one-element Array records commit together and read back exactly.
  The sixty-fifth is refused locally by Frame::encode before sending. No claim
  is made about a handcrafted oversized frame's server-side refusal path.
- The persisted nonzero-start Run 1000..=6000 loads completely, then an
  overlapping write 5000..=7000 produces 1000..=7000. Its old snapshot retains
  the original interval. A replacement implementation would fail this check.
- After daemon shutdown, an embedded open checkpoints the committed data,
  drops, and reopens before assertions. Four queries in both namespaces compare
  complete ordered top-128 IDs/signed scores against independent signed-byte
  extraction and integer dot/full sort. Term-9 results compare with the same
  oracle restricted to ID multiples of three. Both transports yield sixteen
  unfiltered and sixteen filtered complete-list checks, all exact.

The arena descriptor is received through SCM_RIGHTS and closed without mapping:
this caller verifies writes through paged SnapshotLoad responses, which have
no arena payload. Thus both connection configurations are exercised, but no
new arena-lane zero-copy or transport-latency claim follows. Every snapshot
handle is explicitly closed. Startup readiness retries only SnapshotOpen before
the first write on Fault(Unavailable); same-generation Available is consumed.
Other lifecycle events abort. No uncertain write is replayed.

The scratch driver's first fault-status hypothesis was wrong and was corrected
explicitly after source review: unsorted Array payloads reach codec::decode,
whose error maps through status_from_core to Internal ( 2 ); reversed Run
pairs are checked earlier and return InvalidArgument ( 1 ). The final probe
asserts each observed status separately and preserves the same no-partial-write
and unchanged-version checks. No production oracle or allocation budget was
weakened. This caller-input status inconsistency is queued with the missing
public method, not presented as consistent validation behavior. Earlier failed
scratch launches also diagnosed the required loopback control authorization,
the socket-before-database startup window, and the point wire's lo == hi rule;
their logs are retained rather than included in the successful verdict.

Private rustfmt and all-target Clippy with `-D warnings` pass. Final separate-
process arena and inline runs exit 0, as do checkpoint/reopen oracles. Scratch
source, lockfile, configs, server logs, RESULTS.json and SOURCE_STATE.json are
under `.agents-workspace/tmp/chunkput-consumer-20261014/`. Final probe SHA:
`8796feae5b2172cbbacd2c073c2ce093c9fbf690897db3a2b85ff336cda6beb6`;
daemon SHA:
`e8ae17da2d8e2eeb9c1a6b74be32a3f64bbc7f8271c29f3cbb353146d6075b62`.
Only JOURNAL/TODO documentation and private artifacts change in this continuation.

Remaining prerequisite: a public shared Client chunk-write method plus upstream
real-socket coverage; then haiiie can integrate the additive planner with whole-
batch clear/remove/oversize fallback and its non-replay indeterminate-write
policy. This prototype does not cover follower refusal, lost-reply injection,
rebootstrap or the mixed fallback. Qualified release-daemon point/packed/Flight
timing with encode/commit/checkpoint/reopen separate is still needed before
delivering a measured performance prescription. Nothing was sent upstream.

## 2026-10-14 -- Whole-batch fallback and a real lost-reply control

The continued socket-ingest study closes additional consumer-side correctness
questions in scratch while keeping production and upstream source unchanged.
The previous ChunkPut construction and logs are preserved. This independent
probe uses clean full yesno 44d44ee, Rust 1.98.1, a debug executable and a
separate-process debug yesnod; it supplies no ingestion-time measurement.

The private planner classifies the whole Batch before sending. Inserts and
empty-clear native patches aggregate by key/prefix; two masks and a point for
the same prefix coalesce into one additive record. Any clear, removal, range
removal or DeleteKey retains the original ordered point/range translation in
one Apply. Clear masks expand before set masks, preserving `( old \ clear )
union set`. More than 64 additive containers also select one whole Apply;
point expansion above the greeting's cap fails before any write frame. No
single SetStore batch is split or partially sent. This is an experimental
planner, not a new production client.

Both arena and inline live fixtures pass:

- Captured production Writer updates overwrite ID 5 twice, delete ID 3,
  delete/re-add ID 9, remove term 9 from ID 6 and add it to ID 10. The entire
  update uses one Apply per namespace; old snapshots match the original sets
  and new snapshots match the obvious MemStore result. Same-ID operation order
  remains observable in the complete reopened ranking.
- Empty-clear patches plus point inserts merge correctly. A nonempty clear
  `[8,11]` and set `[8,9,13]` over `[8,11,15]` retain `[8,9,13,15]`, so
  reversing clear/set order cannot pass. Insert/DeleteKey/Insert yields only
  the last inserted ordinal.
- Sixty-five distinct one-element containers become one 65-operation Apply,
  with exactly one observed write-send increment and every ordinal exact.
  One 32,768-element Bitmap plus 64 one-element containers would require
  32,832 point operations. It exceeds the advertised 16,384-operation cap:
  the planner returns an error, the send count is unchanged, and all 65 keys
  remain absent, including after reopen.
- Daemon close, embedded checkpoint, close and reopen precede all final
  assertions. The independent signed-byte/full-sort oracle accounts explicitly
  for the changed codes and deleted ID, yielding 127 live rows and 42 admitted
  rows for term 9. Four queries in both namespaces and both modes give sixteen
  complete unfiltered lists and sixteen complete filtered lists, all identical.
  Every auxiliary fallback key is checked after reopen too.

The inline-only lost-reply control uses the **existing production PeerStore**
from the isolated integration tree; its source hash matches the main checkout.
A socket relay forwards to the real daemon, reads the original Apply's
Committed at version 15 but withholds it from PeerStore. Before closing that
client socket, a separate acknowledged writer deletes the original key and
sets ordinal 9 at version 16. The first caller receives the connection-close
error. Retrying the original batch and submitting a different later batch both
return the indeterminate-outcome refusal; the relay observes one original Apply
and no reconnect queued on its still-live listener. A fresh observer and the
reopened database retain `[9]`, and the later batch's key remains absent. A
replay of the original insertion of 5 would have produced `[5,9]`, so the
intervening writer makes replay observable rather than harmlessly idempotent.

This verifies Apply's existing non-replay guard against a separate-process
daemon. It does not prove the absent public Client ChunkPut method inherits
that policy, and it does not exercise arena descriptor forwarding under reply
loss, follower refusal or rebootstrap. Those remain integration obligations
when the upstream seam lands. No automatic reconciliation or latch reset is
added to production.

Final private rustfmt and Clippy with `-D warnings` pass for the scratch package;
its dependency-only Flight build emits three existing unused-item warnings,
which is not an upstream gate verdict. The final arena/inline scenarios and
reply-loss control exit 0. A post-build CPU-16 host sample reads idle 21%,
core idle 0.0%, disk bi+bo 1,053,428 blocks/s and zero own jiffies, so no timing
cell follows. Thresholds and published pin remain unchanged.

Artifacts and bound source/binary hashes are under
`.agents-workspace/tmp/chunkput-fallback-20261014/`, including RESULTS.json,
SOURCE_STATE.json, run-final.log and the inline loss.log. Final probe SHA:
`7fd5f3592544cd23ebec99539e4d39c4762c07403b2cd45fd5b991c230b3f08f`;
daemon SHA remains
`e8ae17da2d8e2eeb9c1a6b74be32a3f64bbc7f8271c29f3cbb353146d6075b62`.
Only JOURNAL/TODO documentation and private research artifacts change.

## 2026-10-14 -- Container commits replicate and followers refuse them

The next consumer control starts real separate-process leader and serving
follower daemons, grants replication only in an explicit loopback unauthenticated
fixture, and exercises both arena and inline channel configurations. Full clean
yesno 44d44ee, Rust 1.98.1 and the same debug daemon as the preceding study
remain the source frame. The current haiiie PeerStore/scorer source matches the
isolated integration source. Production code, default shard count, worker caps,
dependency pin and upstream files/gates remain unchanged.

The first attempt used 32 shards. Its fixed 40-second readiness window expired
while the follower was still bootstrapping shard images; the log completed
shards 0..9 before timeout. Source files have nominal 1 GiB lengths per shard,
which is not a measurement of wire bytes or allocated disk. No role/refusal
check was reached in that attempt. Its configs and logs are retained. The
functional fixture was then explicitly reduced to two shards, matching the
existing haiiie E2E fixture's shape; the same 40-second readiness deadline and
all correctness assertions remain. No 32-shard performance conclusion follows
from the successful smaller fixture.

Construction: seed only model-bound metadata for namespaces 7 and 8 on the
leader, then bootstrap an empty follower and wait for its /readyz. Open a
follower snapshot at version 2 before any document writes. Through the leader
socket, run the previous fresh 128-row Scaled8 ChunkPut/Apply pair and ordered
fallback updates, including native patches, repeated IDs, deletes/re-adds and
attribute changes. While both nodes remain open, poll fresh follower snapshots
until its visible version reaches the leader's final version 14. Every temporary
snapshot is closed. Compare complete FWD/LIVE/ATTR ordinal sets on both nodes
with the independent MemStore state. The held version-2 follower snapshot still
sees none of those additions after catch-up, so this proves a live reader and
writer coexist rather than merely verifying a later reopened copy.

A valid ChunkPut and a valid Apply sent to the caught-up follower both return
typed WrongRole ( 6 ), in both transport configurations. Its visible version
does not change; both refused marker keys remain absent on follower and leader.
This is a successful refusal with the database available, not a startup
Unavailable fault standing in for read-only enforcement.

The **production PeerStore** then serves exact Scaled8 searches from each live
node. Four queries, two namespaces, unfiltered/term-9 admission, two nodes and
two transports produce 64 complete ordered ID/integer-score lists, all matching
independent signed-byte extraction and full sorting. They include all 127 live
rows or all 42 filtered rows; ties retain ID order. These calls use the shared
client's real arena mapping or inline payload path, not just scalar wire reads.
After graceful node shutdown, explicit checkpoint/close/reopen adds another
64 complete-list checks on both directories, with no mismatches. Auxiliary
fallback keys and rejected over-cap batches are also exact after reopen.

All held handles are closed before teardown. The test does not force log loss,
rebootstrap or a generation cutover, and it does not test cross-cluster TLS,
operator admission, Secret rotation or deployment upgrades. It verifies the
existing protocol frame's replica semantics; the shared Client chunk-write
method is still absent, and the production additive planner is still not wired.
No throughput/latency, recall, disk-reclamation or secure-deployment claim is
made from this small functional fixture.

Final private rustfmt and Clippy with `-D warnings` pass for the research
package; dependency-only Flight warnings remain as previously recorded.
Both final leader/follower scenarios and durability checks exit 0. Artifacts:
`.agents-workspace/tmp/chunkput-replica-20261014/`, including RESULTS.json,
SOURCE_STATE.json, run-two.log and per-node configs/logs. Probe SHA:
`9bbb93a8fc3b15e167586baa1ad9737300b60bc2b6c6589c4ffff7cea1e7a78e`;
daemon SHA remains
`e8ae17da2d8e2eeb9c1a6b74be32a3f64bbc7f8271c29f3cbb353146d6075b62`.
Only JOURNAL/TODO documentation and private research artifacts change.


## 2026-10-14 -- Held peer readers expire across real follower rebootstrap

The next additive-container consumer control forces a real replica WAL gap
rather than treating ordinary catch-up or restarting a daemon as a cutover.
Frame: current haiiie production scorer and PeerStore, hash-equal to the earlier
private integration copy; clean yesno
`44d44ee751a2dc5e65b47b7a83fe992900f484a4`; Rust 1.98.1; the same debug yesnod.
This is a separate-process, two-shard, explicit loopback unauthenticated
correctness fixture. The published 9ed609f pin, production source, default
shard/worker counts and upstream files are unchanged. It is not a qualified
latency, TLS, Kubernetes or release-pin verdict.

Construction: seed model metadata for namespaces 7/8, run the previous fresh
Scaled8 container/point writes and ordered mutation controls, then insert a
marker key with ordinals 7, 65543 and 131079. Bootstrap the serving follower.
Two independent **production PeerStore** connections retain version-15 readers:
one snapshot and one snapshot with a lane cursor that has read prefix 0. The
advertised two-block cursor batch covers prefixes 0/1, so requesting prefix 2
later requires another channel request. An independent greeting records the
old generation 2. Both retained handles remain alive through replacement.

Pause the follower with SIGSTOP. Send one 12,006-point Apply to the leader:
12,000 auxiliary keys plus removal of the three old marker ordinals and
insertion of 9, 65545 and 131081. It commits at version 16. With the test-only
leader policy's wal_bytes and max_wal_bytes both 65,536 bytes per shard, invoke
the supported authorized control Checkpoint RPC, then SIGCONT the follower.
No file truncation, cursor editing or manual WAL deletion manufactures the gap.
The daemon's ordinary write policy also checkpointed this oversized transaction;
the explicit control call confirms the completed checkpoint. Wait for a positive
rebootstrap counter and readiness, not just a socket or a reachable process.

Both arena and inline fixtures report two shard rebootstraps. Logs identify
real rejected cursors: shard 0's 16,648 is below retained log start 446,304, and
shard 1's 26,024 is below retained start 461,008. Order varies by fixture. The
follower successfully reopens while both client handles remain alive, and the
new greeting advances generation 2 to 4. This counter advances per replacement,
not necessarily once for a whole multi-shard recovery. Fresh snapshots see
version 16 and the replaced marker, with all 12,000 auxiliary records exact.

The old snapshot's load and the old cursor's next remote batch each independently
return `SnapshotExpired { version: 15 }`. Distinct connections prevent the load
from first poisoning the cursor's connection and making its assertion trivial.
These expiry checks force a remote request; they do not assert that a locally
buffered block is synchronously revoked without a request. Fresh production
PeerStore connections return all 64 complete ID/integer-score lists across
four queries, two namespaces, filtered/unfiltered admission, both nodes and
both transports. Each agrees with independent signed-byte extraction and full
sorting, including ties. Checkpoint/close/reopen on both directories supplies
another 64 complete-list checks, also exact, plus all auxiliary keys and the
replaced marker. No partial result or reconnect of an old snapshot substitutes
for typed expiry.

The first runner attempt checkpointed the leader but waited forever for a
second line already buffered by Python's readline while select watched the
underlying descriptor. Its fixed 40-second timeout fired; cleanup resumed and
stopped the follower. It gives no cutover verdict. The corrected runner uses a
reader thread and a queue, retains that failed attempt under attempt1, and
repeats on fresh directories. Attempt2 passed with the old snapshot and cursor
sharing a connection; the final run strengthens that control to two independent
connections without weakening any assertion. All daemon/probe processes are
reaped after both transports; paused-process cleanup sends SIGCONT before stop.

Private rustfmt and Clippy with -D warnings pass for the scratch package;
three existing dependency-only Flight warnings remain as recorded earlier.
Both final transport runs and their durability checks exit 0. No production
Rust changed, so this is not a new workspace gate verdict. The scratch caller
still uses the existing raw ChunkPut frame; a public shared-client chunk method,
production whole-batch planner, maintained cutover E2E scenario and equal-commit
qualified point/packed/Flight ingestion timing remain separate work. No upstream
prescription is sent or marked implemented from this correctness result.

Artifacts: `.agents-workspace/tmp/chunkput-cutover-20261014/`, including
SOURCE_STATE.json, RESULTS.json, run.log, per-node configs/logs and the ready
rebootstrap metrics. Final probe SHA:
`d4114a9f8d7343961c30dd2d92a3802d8a4442705e16df27542000dea0c51466`;
daemon SHA:
`e8ae17da2d8e2eeb9c1a6b74be32a3f64bbc7f8271c29f3cbb353146d6075b62`.
Only JOURNAL/TODO documentation and private research artifacts change.


## 2026-10-14 -- Default Python full tiles qualify on private fixtures

A quiet initial preflight opened a bounded continuation of the unfinished
Scaled8 eight-worker and public Python caller comparisons. The earlier retake
excluded every timing cell; this one qualifies the default-one-worker Python
full-tile change. No production code, threshold, oracle, worker cap, dependency
pin or upstream file changes. No builds or tests run alongside the timed cells.

Frame: harness-prepared MIRACL EN e5, 1,002,235 rows, D=384, k=100, no filter,
warm embedded indexes, clean yesno 44d44ee, rustc 1.98.1. The saved Rust
original/scalar-fallback/dotprod executable and Python before/after native
extensions, model/query bytes and current scorer/binding hashes match the
preceding recorded experiment. The candidate native source is the current
python/src/lib.rs. Both arms load in one Python process through the same public
Scaled8Index/Scaled12Index wrappers; close one index before opening another.
The extensions differ in batch dispatch. This is a caller comparison of fused
reads, shared packing/scoring and SIMD together; it does not isolate SIMD or
compare float accuracy, FAISS, a served query or single-request latency.

Private inputs: copy both saved DB directories with cp -a --reflink=never
--sparse=always. Override only fixture paths in copied research runners; use
unchanged saved executables/extensions. The original directories' complete
file-size/allocated-block/mtime metadata and MANIFEST hashes remain unchanged.
Model/query/source/binary fingerprints also match after every run. Normal opens
change only the private copies' LOCK epochs and append 48-byte type-10
EpochFence records with eight-byte bodies and commit_version 0: Scaled8 has
14 fences ( 672 bytes ) per shard and Scaled12 10 ( 480 bytes ). Private
MANIFEST hashes and .yno sizes/mtimes remain unchanged. There is no document
write or checkpoint. Copy construction and appended-record audit are recorded,
so searching the saved fixture is no longer described as byte-immutable.

Python surface: public search(query_matrix, 100), threads omitted ( default
one ), CPU affinity 16, three timed calls per cell. Validation/conversion,
query preparation, snapshot acquisition, scans, scoring/heaps and result
conversion stay inside the timer; the complete-array oracle comparison follows
timing. This differs from the Rust prepared-query surface. Verify 32 queries
per codec before each runner, and compare every warm/timed complete ordered
int64-score/ID top-100 array to the saved original. All match.

A qualified comparison uses complete pairs from one attempt and requires both
orders. Host idle is at least 85%, CPU16 idle at least 85%, disk bi+bo below
20,000 blocks/s at both edges, with no own-thread credit. Eight full-tile cells
( four complete pairs ) all pass. Each table range contains the two
opposite-order medians, not best samples pooled across attempts.

| Public caller, default one worker | Batch | Earlier dispatch ms/query | Candidate ms/query | Paired gain |
| --- | ---: | ---: | ---: | ---: |
| Scaled8 | 16 | 134.299-135.175 | 7.498-7.506 | 17.89-18.03x |
| Scaled12 | 16 | 161.469-168.986 | 22.666-22.705 | 7.11-7.46x |
| Scaled12 | 17 | 166.909-168.455 | 42.370-42.610 | 3.92-3.98x |

The separate seventeen-query runner has twelve prospective cells, nine timed
and seven edge-qualified. Scaled12 has both complete orders. Scaled8 has one
qualified reverse-order pair and no complete forward-order pair, so do not
promote it to a repeated/opposite-order verdict. CPU and disk failures remain
in the raw records. Sixteen remains the dispatch threshold; no shorter-batch
crossover was measured. Seventeen exposes padded-tail cost: the Scaled12
candidate takes about 720-724 ms per batch rather than 363 ms for sixteen.
The production batch scorer forms a second fixed-width sixteen-lane tile and
its NEON kernel computes all eight accumulator pairs even when only one query
is active. A narrower active-lane kernel or same-snapshot hybrid is a next
scratch comparison, not an implemented improvement or a selected threshold.

Rust surface: saved embedded search_batch_on_snapshot, sixteen prepared queries,
eight workers on CPUs 5/6/7/8/9/15/16/17. All 799 complete ordered top-100 arrays
match across original, forced scalar and dotprod; each WARM/RUN also checks
complete answers. Its first six-attempt window has eighteen prospective cells,
six timed, four edge-qualified, no complete qualified triple. A later bounded
two-attempt window has six timed cells, five edge-qualified and one complete
forward triple. The reverse dotprod cell fails its end edge. Across the two
separate windows, twelve of twenty-four cells run and nine pass both edges,
but they cannot be pooled to manufacture opposite orders. The single complete
triple's original/scalar/dotprod medians are 7.276/7.240/1.757 ms/query; its
4.14x ratio is one qualified observation, not the required repeated verdict.
Scaled8 eight-worker qualification remains open. The earlier upstream 5.47x
prototype frame is not substituted for this current consumer measurement.

Runners exit 0 and all exactness checks pass. No new production Rust/Python
change needs a new workspace gate in this measurement window; the previous
clean integration gate is separate evidence. Published YESNO_REVISION stays
9ed609f and the missing upstream release-pin verdicts remain missing. Artifacts:
`.agents-workspace/tmp/scaled-quiet-retake-20261014/`, including per-cell gates,
probe/console logs, four independent summaries, combined SUMMARY.json,
FIXTURE_COPIES.json, FIXTURE_BOOKKEEPING.json, RUNNER_STATE.json and matching
before/after fingerprints. Python runs use uv run --project bench --no-sync.
The unchanged executable/extensions retain the hashes recorded in the preceding
bounded qualification entry. TODO now marks the Python full-tile qualification
as established while keeping the Rust eight-worker, short/tail dispatch and
served-terminal work scoped separately.


## 2026-10-14 -- Test plan: Scaled12 active query lanes

The qualified public batch-seventeen retake exposes a fixed sixteen-lane tail
kernel. Prototype in scratch before promotion: retain the full-width scalar
oracle, select two/four/six/eight NEON accumulator pairs once per forward block,
round active queries up to four-lane weight loads, and leave snapshot, heap,
row geometry and stored format unchanged. No new heuristic cutoff is proposed.

Failure classes: rounding down could lose the final query; narrowed score
loads/stores could access the wrong pair; packed fields could cross a word
incorrectly; signed i32 products or i64 totals could overflow; changing loop
specialization could regress full tiles; a failed read could expose partial
results. Extend the existing independent signed-code dot property over all
four physical lane widths, sentinel suffix scores, word-boundary dimensions
and extreme weights. Extend the reopened batch/single-query equivalence test
to all query counts 17..32 ( tail sizes 1..16 ) across worker counts and deleted
rows, preserving existing independent row-score and scalar fallback oracles.
Existing scorer-over-store allocation budgets must pass without adjustment.

A private Python native copy will compare unchanged full-tile caller dispatch
with active-lane scoring on the same private million-row EN e5 fixture, default
one worker, batch 16 and partial batches, complete score/ID parity, opposite
orders and three runs per arm with CPU/disk edge gates. No source floats are
retained, no new public API is needed, and no upstream files are changed.
Qualification is scoped to embedded scoring; served offload, short-batch
frontend thresholds, other code widths and recall comparisons are not covered.


## 2026-10-14 -- Scaled12 skips unused query groups in partial tiles

Implemented the active-lane optimization in haiiie-embed/src/scaled.rs after
scratch exactness checks. The sixteen-query logical tile and coordinate-major
weight layout remain. The Scaled12 NEON row loop selects two/four/six/eight
64-bit accumulator pairs, computing four/eight/twelve/sixteen query lanes.
Selection is once per forward block and rounds active heap count upward to
four, the width of a vld1q_s32 weight group feeding two widening two-lane
accumulators. This is instruction geometry, not a fitted admission threshold.
A one-query tail now computes four scores instead of sixteen; that is an
operation-count reduction, not a measured query speedup. Full tiles retain
the eight-pair arm. No stored format, query preparation, model identity, heap
ordering, FWD traversal, LIVE checks, snapshot semantics, public API or Python
frontend dispatch threshold changes. Scaled8 and the scalar oracle are retained.

The existing unsafe NEON helper is generalized by a const PAIRS parameter.
An inline const assertion requires a positive even value no larger than eight.
Zipped score loads/stores cover only those pairs inside [i64;16], and complete
four-weight groups stay inside [i32;16]. Remainder-coordinate scalar arithmetic
also updates only the selected score prefix. The prior row-coverage, 5,461-
coordinate and widened-i64 sum bounds remain. SAFETY comments name the bounds.
The scalar fallback still handles weights that cannot narrow exactly to i32.

The independent signed-code property now exercises every physical lane width
with nonzero initial scores and untouched suffix sentinels, signed code/weight
extremes, dimensions 1..33, 383/384/385 and the maximum 5,461. It compares
against separately constructed signed dots, not a second decode of the same
packed row. The first prototype failed this property at dimension 1: its
remainder loop still wrote inactive suffix scores. The invariant was not
weakened; the loop was narrowed and the original failure log retained.

The existing reopened batch property now tests all counts 17..32, hence every
tail length 1..16, at one/eight workers and k=0/1/30/600. Dimensions 11/16/17,
deletes, re-adds, a distant chunk and exact tie ordering remain. Its individual
queries use the independent full-width row scorer. A scratch sabotage rounding
an eight-lane tail down to four fails full ordered results at dimensions11,
k1, batch21, worker1: the last query returns ID1/score0 instead of the expected
ID2/score1000139718. The injected source is restored before promotion. This
calibrates that the property can see a lost tail lane, rather than just checking
output lengths. No new test function count or allocation budget is introduced.

Validation: scratch six unit plus five integration tests pass; scratch Clippy
-D warnings passes. The main full workspace gate reaches every step and passes
all 231 Rust tests, formatting, all-feature/all-target lint and structural checks;
its sole failure is the existing dependency pin check. That run builds floating
yesno 06d66fc rather than published 9ed609f, with dirty upstream files. A private
copy of the same changed Rust source against clean
44d44ee751a2dc5e65b47b7a83fe992900f484a4 passes the complete eleven-step gate,
including all 231 tests and unchanged Scaled8/12 allocation guards. This is
integration evidence, not a published-pin or upstream gate verdict. No upstream
gate is run and no pin/commit is made. ARCHITECTURE/TESTING now describe the
physical query groups and strengthened properties.

Performance remains unqualified. The initial private native prototype shares
the current Python binding source and baseline runtime dependency versions;
new dependencies are test-only. It reads a non-reflink sparse private copy of
the million-row EN e5 Scaled12 fixture, D384, k100, default one worker, CPU16.
All 32 public-query complete top-100 score/ID arrays agree with the current
full-width NEON baseline. Twenty prospective cells fail start gates, zero run;
the sweep is interrupted and the probe releases normally. The copied helper
incorrectly printed codecs=2 despite checking only Scaled12; the corrected
retake prints the actual count 1. That first label is not two-codec coverage.

After all builds/gates finish, a bounded promoted-source retake again preserves
all 32 full arrays. It attempts batch16/17/21/25/32 in opposite orders, three
calls per timed arm, unchanged CPU/disk gates. Twenty prospective cells yield
three timed cells and one edge-qualified cell, with no complete qualified pair.
Do not claim a tail gain or full-tile regression from those partial samples.
The intended full-tile prerequisite stop also had a copied-loop scope bug:
break left the singleton count loop rather than the outer case loop, so later
tail cells were still attempted after the control failed. The raw samples are
retained and excluded; the guard is corrected for future use without calling
that edit another timing run. A clean equal-caller full/tail retake remains in
TODO. No old full-tile gain is transferred to this new kernel.

The original fixture's complete metadata and MANIFEST remain unchanged. Private
opens only append type10, 48-byte EpochFence WAL records with commit_version0;
private MANIFEST and .yno sizes/mtimes stay unchanged. Construction, fences,
source/binary hashes, initial failure, calibrated sabotage, unqualified samples,
runner corrections and both workspace gate logs are under
`.agents-workspace/tmp/scaled12-tail-20261014/`. PROMOTION.json records the
production delta; SOURCE_STATE.json describes the rebuilt candidate native
library and unchanged binding source. Only haiiie's scaled scorer/property,
ARCHITECTURE/TESTING/TODO/JOURNAL and private research artifacts change.


## 2026-10-14 -- Scaled12 tail gains qualify with a small full-width cost

Continued the prior Scaled12 active-lane measurement without a production edit.
Frame: public Python Scaled12Index.search, threads omitted ( one ), CPU16,
warm harness-prepared MIRACL EN e5 index with 1,002,235 rows, D384, k100,
unfiltered. Validation, conversion, query preparation, snapshot acquisition,
FWD scan, heap work and output conversion remain inside the timer. Baseline
is the already-fused full-width NEON caller, not the earlier per-query caller
whose full-tile improvement was 7.1-7.5x. Candidate is current production
active-lane scoring ( source SHA 19293ca1e10ba33f6daa54ad732a8775f47bfcb2150d2ad7644e1392a33e640b ).
Both use identical binding source c1f67f7a and clean yesno 44d44ee, rustc1.98.1.
The unchanged native extensions are bbf412881168681d2117c23289cd09f6c1f2fa7a5c90619b81ae59ba552ec817
and cf834fc3be7282cca6eb2935ba7e462728b1281c8cf59a76e235fd6306033a02.
No model/query bytes, dispatch threshold, worker budget or dependency pin move.

Prepare a fresh non-reflink sparse private copy of the saved fixture. Verify
32 complete top-100 score/ID arrays, including dtype/tuple cardinality, and check
every warm/timed result. They all match. Run at most four attempts per batch,
three timed calls per arm, alternating whole-pair orders. Both edge gates
require host/CPU16 idle at least85% and disk bi+bo below20,000 blocks/s; own
jiffies are not credited. Full16 and full32 controls precede partial batches;
the corrected prerequisite guard is structurally checked at the outer case
loop. Both controls qualify in opposite orders, so tail cells are reached
legitimately. No builds or tests overlap measurements.

Forty prospective cells yield33 timed and28 edge-qualified cells. Eleven complete
pairs qualify, and five batch shapes have both orders. Reported gains use those
whole pairs only, not isolated cells combined between attempts. Each raw range
below covers six timed calls per arm across the two opposite-order pairs;
paired gains use each pair's median independently.

| Batch | Physical tail lanes | Baseline raw call range ms/query | Active-lane raw call range ms/query | Paired median baseline/active |
| ---: | ---: | ---: | ---: | ---: |
| 16 | full16 | 22.640-22.812 | 22.825-22.970 | 0.991x |
| 21 | 8 | 34.296-34.882 | 30.039-30.667 | 1.124-1.150x |
| 25 | 12 | 28.901-29.198 | 26.766-27.141 | 1.073-1.081x |
| 29 | 16 | 24.924-25.668 | 25.423-25.699 | 0.975-0.984x |
| 32 | full16 | 22.667-22.933 | 23.053-23.460 | 0.976-0.991x |

Paired median ranges: batch21 34.419-34.812 ->30.270-30.619;
batch25 28.961-29.039 ->26.797-27.069. These establish repeated tail gains,
not proportional speedup from the reduced multiplication count. Full16 is
about0.9% slower in both orders with barely disjoint raw ranges. Full32 and
batch29's full physical tail are about0.9-2.5% and1.6-2.5% slower by paired
medians; batch29 raw ranges overlap. State that cost rather than saying full
tiles are unchanged. Batch17 has one qualified forward pair at42.531 ->35.652
ms/query ( raw42.516-42.576 versus35.574-35.836 ), but no qualified reverse
pair, so it does not establish the required opposite-order verdict.

A follow-up scratch-only constructor decides physical width once per query
tile, storing NeonFull or NeonTail and leaving the full block loop without
repeating heap-count rounding. The cutoff is tile width minus the four-query
instruction group, not a fitted heuristic. Current scalar fallback and exact
NEON helpers stay; queries/heap/snapshot/format semantics do not change. Six
unit and five reopened integration tests plus Clippy-Dwarnings pass, covering
all tail lengths and independent signed/extreme/sentinel dots. It is not
promoted because its three-arm caller comparison fails qualification.

The three-arm comparison loads original full-width NEON, current active-lane,
and once-per-tile scratch native libraries into one process on another private
copy. All32 complete results match across all three. Four bounded attempts at
batch16 produce12 prospective cells, five timed, four edge-qualified and zero
complete triples. The verified outer-loop guard then stops before full32 or
tail timing. No stopped cell is pooled with the preceding two-arm frame to
claim that the prototype fixes the penalty.

Read-only assembly inspection records actual symbol extents and direct calls
from each production native library, not an arbitrary instruction window.
The original and active full-width NEON helpers are both816 bytes and both
have direct production call sites. Thus this evidence does not license a claim
that the generic change newly outlined an inlined helper. The penalty's causal
attribution remains open; preparation-time selection is a hypothesis. Complete
disassemblies and per-arm symbol/call records are retained with the prototype.

Both runners exit0. Original fixture metadata/MANIFEST and production sources,
models, queries and frozen native binaries remain unchanged. Private copies
only accumulate normal open fences; recorded WAL suffixes consist exclusively
of48-byte type10 EpochFence records with commit_version0. Private MANIFEST
hashes and .yno sizes/mtimes remain unchanged. No new workspace gate runs,
since this turn changes only scratch instruments and TODO/JOURNAL. The prior
231-test integration verdict is separate from this performance result.

Artifacts: `.agents-workspace/tmp/scaled12-tail-qualified-20261014/`
( SUMMARY.json, TABLE.json, per-cell logs, input/source fingerprints and fixture
bookkeeping ) and `.agents-workspace/tmp/scaled12-tail-dispatch-20261014/`
( constructor prototype/tests, three-arm SOURCE_STATE/SUMMARY, per-cell logs,
full disassembly, symbol extents and fixture bookkeeping ). TODO now separates
established tail gains from the unresolved full-width cost and batch17 repeat.


## 2026-10-14 -- Full-width Scaled12 arithmetic is identical across selector arms

Continued the preparation-time selector study without changing production.
Frame: default-one-worker public Python Scaled12Index.search, CPU16, warm
harness-prepared MIRACL EN e5, 1,002,235 rows, D384, k100, unfiltered.
Compare the original already-fused full-width NEON, current active-lane
production, and scratch NeonFull/NeonTail constructor using the same current
binding source c1f67f7a, clean yesno44d44ee and rustc1.98.1. Frozen native
extension hashes remain bbf41288 / cf834fc3 / ff64b8db; full hashes, model and
query hashes are in SOURCE_STATE.json. No pin, scorer, worker budget, format,
dispatch threshold or public API change.

A preliminary edge sample is quiet ( host92%, CPU16 98%, disk9,272 blocks/s ),
so prepare another non-reflink sparse private fixture. All32 complete top-100
score/ID arrays match across three kernels, including dtype and tuple checks;
every subsequent warm result also matches. The bounded runner allows six
attempts per shape, alternating before/active/after and its reverse, three
timed calls per arm. Complete opposite-order triples at full16 and full32
remain prerequisites for tail measurement. The existing host/actual-core
idle85% and disk bi+bo<20,000 gates apply at both edges with no own-thread
crediting. Background activity resumes: all18 prospective batch16 cells fail
their start gates, zero cells are timed, and the prerequisite guard correctly
stops before full32 and tails. Runner exits0. No partial cells, earlier runs or
the preliminary quiet sample are substituted for a qualified comparison.

Use the saved complete disassemblies and actual nm extents for a read-only
code comparison. Each full-width helper is816 bytes. Read the ELF64 PT_LOAD
segments from each hashed native extension, decode its six ADRP/LDR-Q constant
addresses, and verify all six 16-byte values and destination registers match.
Between function-relative offsets0x90 and0x2c8 ( exclusive ), the142 instruction
words, including the arithmetic loops and normal return,
are byte-identical in all three binaries. Through the first normal return,
the only12 differing instruction encodings are the six ADRP and six LDR
address relocations just verified. Cold bounds/panic diagnostics have different
addresses as well. These are static words, not retired instruction counts or
timings. This rules out additional arithmetic instructions inside the
full-width helper as an explanation for the preceding0.9-2.5% paired slowdown.
It does not locate the cost: caller dispatch, code/data placement and cache
effects still require attribution. The once-per-tile selector stays in scratch.

Original fixture metadata/MANIFEST and production kernel/binding, model/query
and native-library hashes remain unchanged. Private MANIFEST and shard
size/mtime remain unchanged; each private WAL only gains sixteen48-byte type10
EpochFence records with commit_version0. This is another excluded measurement
window, not a fresh speed verdict. No workspace gate rerun is needed because
only scratch instruments and TODO/JOURNAL change; the preceding231-test
clean-candidate integration gate remains distinct. Artifacts:
`.agents-workspace/tmp/scaled12-selector-retake-20261014/` ( source/input pins,
exactness/edge logs, SUMMARY.json, compare-full-kernels.py,
NORMAL_PATH_COMPARISON.json and FIXTURE_BOOKKEEPING.json ); original complete
symbol comparison and diffs remain under the earlier dispatch study directory.


## 2026-10-14 -- Scaled12 visitor outlining gives a testable caller ablation

Continued the full-tile cost investigation while the host remains unsuitable
for latency comparison. Initial timing preflight records host1%, CPU16 1%
idle and disk26,516 blocks/s; after builds stop it records host6%, CPU16 0%
and disk33,520. Neither opens the gate. Do not launch another series of skipped
timing cells or relax the gates. Production source, Python dispatch, model,
format, worker budgets and YESNO_REVISION remain unchanged.

Read the three frozen native extensions with nm-S-C and complete disassembly,
then map every direct NEON-helper call to its actual enclosing symbol. The
original full-width helper is called from a2,072-byte monomorphized FWD
callback: Scaled12TileKernel::visit_rows and ScaledRows::visit are inlined there.
Current active-lane and preparation-time variants instead call the NEON helper
from3,464/3,468-byte standalone visit_rows functions. Each newer function has
incoming BL instructions from the scan/callback code. This is a caller-shape
difference distinct from the identical arithmetic helper recorded above. Static
symbol sizes and call sites neither count dynamic work nor establish its cost.

First run the unchanged production allocation guards against the preparation-
time selector, altering only the private package import. Both pass, including
real reopened sparse/dense containers, one/four workers and full independent
rankings; PREFIX_SLACK stays24. Then make a one-attribute scratch ablation
against current active-lane production: force only Scaled12TileKernel::visit_rows
inline. Source SHA51ce75c8, native f37fcb6d. Six unit properties, five reopened
Scaled12 properties, two allocation guards and Clippy-Dwarnings pass. Assembly
shows it merely moves the outline boundary to four specialized ScaledRows::visit
functions,728 bytes each. Do not report the absent standalone visit_rows as
having eliminated the boundary.

A second scratch ablation forces ScaledRows::visit inline as well. This shared
helper also serves Scaled8, so include the existing Scaled8 properties and both
allocation guards rather than only the Scaled12 suite. Only those two attributes
change from production; no unsafe block, arithmetic, loop bound, heap, query
preparation or store logic changes. Candidate source
9185a1e1241eb20a082e92284a63fbbfd4275fb3aef62f77c57c68e83a020e51;
native a1735e3e8951d10014628a0ee0416b0e17f0ecda19666dc580a03211d3d0f8b9.
The scratch workspace's eighteen tests, all-target/all-feature Clippy-Dwarnings
and rustfmt pass. The actual release binary has no standalone Scaled12 block
or row visitors; direct NEON calls now occur inside the scan/callback symbols.
Those enclosing symbols are4,100 and2,492 bytes, a different compilation
structure from the original, not proof of its original latency being restored.

Allocation construction remains dims17/querytile16/k4, prefixes8 ->96,
real YesnoStore reopen and matched held-lane read controls. Scaled12 healthy
batch/read counts in the two-attribute variant are: sparse/w1 97/58 ->371/332,
sparse/w4 243/126 ->526/405, dense/w1 98/59 ->366/327,
dense/w4 247/128 ->526/406. Excess growth over the store read control is0..4,
below the unchanged calibrated24 bound. Scaled8 guards also pass. These are
allocation counts, not latency samples or store-allocation elimination claims.

For release-native correctness, create fresh non-reflink sparse copies of both
saved million-row fixtures. Load original/full-width, current active-lane and
two-attribute candidate libraries on the identical binding source c1f67f7a,
clean yesno44d44ee, rustc1.98.1. Through public Python search with threads
omitted ( one ), verify32 queries per codec, N1,002,235, D384, k100: all
complete score/ID arrays, dtypes and tuple cardinality match. There are128
candidate-versus-reference ordered top-100 comparisons across two codecs and
two candidates. No search latency is measured in this correctness run. Its
post-run preflight still fails ( host23%, CPU16 29%, disk5,172 ). Future timing
must qualify both codecs' full controls because the shared visitor changed;
the existing same-attempt opposite-order triple requirement remains.

Record setup failures rather than silently treating them as green: an inherited
RUSTUP_TOOLCHAIN=1.97.1 first refuses the scratch test build on MSRV before
compilation; explicitly using cargo+1.98 selects rustc1.98.1. The first release
command names the library target as a package and is refused, after tests and
Clippy passed; the corrected native manifest build succeeds. A rustfmt command
from the unrelated root reports no targets; running it from the scratch
workspace succeeds. The failed logs remain beside corrected logs. No upstream
source or gate is touched, and the shared workspace is not reformatted.

Both canonical fixture metadata/MANIFESTs, production kernel/binding, models,
queries and frozen native libraries remain unchanged. Private MANIFESTs and
shard size/mtime remain unchanged; each private WAL only gains three48-byte
type10 EpochFence records with commit_version0. Both variants remain research,
not production changes or a new workspace-gate verdict. Artifacts:
`.agents-workspace/tmp/scaled12-selector-structure-20261014/` ( both private
source variants, source/build environment hashes, complete caller symbols,
incoming branch records and test/lint/build logs );
`.agents-workspace/tmp/scaled12-inline-retake-20261014/` ( private fixture
construction, same-source native hashes, public correctness result, failed
timing preflight and fixture bookkeeping ). TODO carries the next qualified
caller comparison and the unresolved causal attribution.


## 2026-10-14 -- Test plan: Scaled12 explicit coordinate-group unrolling

The native-library Callgrind sweep on2,048/8,192 real EN e5 rows finds identical
full-width NEON self counts across original, active-lane and forced-visitor
variants. Visitor inlining reduces current native-library guest instructions
about0.23%, leaving about0.21% over the original at8,192 rows. This is not a
latency result. Width-specific kernels take2,213 /5,466 /6,620 /7,394 guest
instructions per row at D384 for4 /8 /12 /16 physical queries. Complete symbol
inspection shows the4-query kernel unrolls the sixteen-coordinate group, while
the wider kernels retain a coordinate loop.

Try a scratch-only rewrite of the coordinate enumeration in score12_tile_neon:
explicitly visit the16 coordinates packed in three u64 words, preserving each
coordinate's widening multiply/add, coordinate order, active accumulator pairs,
scalar fallback and remainder path. Reuse the independent signed-dot unit
property for all physical widths, i32 extrema, word/dimension boundaries and
untouched suffix sentinels; reuse reopened full-query/tail/deletion/worker
equivalence and the unchanged allocation guards. No new unsafe block or public
API, and no Scaled8/shared-visitor change. Run the scratch workspace's fmt,
Clippy/all-targets/all-features and tests. Then cross-check release-native
ordered scores/IDs against the saved native references in scoped Callgrind
regions, require every expected row's NEON call and additive self-cost totals,
and keep simulated instruction counts distinct from quiet-host latency. Do not
promote the prototype without qualified caller controls.


## 2026-10-14 -- Explicit Scaled12 coordinate unrolling cuts simulated native work

Completed the instruction-count follow-up and the preceding test plan. Actual
host/CPU16 preflights remain below85% idle; the latest is65%/74.5%, disk3,416
blocks/s. No new latency cell is timed. perf refuses even user instructions
with perf_event_paranoid4; no host permissions or sysctl changes. Use installed
Valgrind3.22 Callgrind, cache/branch simulation off, instrumentation initially
off and collection on. A scratch C shim starts/resets immediately before one
public Python search and stops/dumps before array equality checks. One worker,
CPU16, D384, k100, no filter; query preparation/output conversion remain in the
counted call. Setup, reopen, warm-up and validation are outside it. This measures
guest instruction references ( Ir ), not hardware retired events or wall time.

Build two checkpointed/reopened Scaled12 stores from the first2,048/8,192
harness-prepared MIRACL EN e5 document vectors, using the same saved model and
first32 queries as the million-row frame. IDs are0..N-1; row bits4,608,
row words72, rows per FWD prefix14. Actual document-subset hashes are recorded;
the manifest's complete-source hash is provenance, not a fresh whole-file
attestation. Save native-execution complete32-query score/ID arrays before
profiling; the emulated reference and every warm/counted call match them.
Both studies compare original already-fused full-width NEON, current
active-lane and one candidate on identical binding c1f67f7a, clean yesno44d44ee,
rustc1.98.1. Each runs batch16 at2,048 rows and batches16/32/17/21/25/29 at8,192,
in both whole-arm orders:42 counted calls per study. Parse additive self costs,
skip outgoing inclusive-edge costs, require their sum to equal each file's
footer, and require N*ceil(batch/16) counted NEON row calls. Only the selected
native module has native self costs in each region. Whole Python totals vary
with allocator/GC state; inclusive graph annotation produces nonsensical
recursive totals, so neither is used to attribute the kernel/caller difference.
Valgrind's brk-segment-overflow warning is retained as another limit of the
instrumented environment. This does not reproduce native scheduling/caches.

The first study uses the two-attribute forced-visitor variant. At8,192 rows,
batch16, original native self Ir is66,111,854/66,112,006; current
66,402,785/66,402,869; forced-inline66,250,658/66,250,648. All three kernels
have exactly60,571,648 self Ir and8,192 calls. Current native work is about0.44%
over original; inlining removes about0.23%, leaving0.21%. Batch32 gives the same
pattern. The2,048-row control and opposite order corroborate it. This locates
additional caller work and proves the one-time selection/visitor boundary is
only a small opportunity in this frame; it does not account for a native clock
penalty or license transferring these ratios into the million-row latency.

Width-specific kernel self Ir per row is2,213/5,466/6,620/7,394 for4/8/12/16
physical queries. Actual complete symbol disassembly shows the4-query kernel
unrolls its sixteen-coordinate group, while the others retain that loop. The
second candidate explicitly enumerates all16 coordinates in the three-word
12-bit group, keeping multiplication/coordinate order, safe bounds, active
accumulator pairs, scalar fallback and remainder path. It starts from production
source, with neither visitor attribute forced; Scaled8 is unchanged. No format,
query policy, model, metric, worker limit, public API or new unsafe block.
Prototype source ad7de850f26d4f225241eafdeef3bfe2d6280c5a44de716cdaac07b3b471368b;
native2130605e7fac6b5a2c8b8970b399a2d6162ac1f9df25b0b2377c8013ebaa91ac.

Eighteen scratch-workspace tests, rustfmt and all-target/all-feature
Clippy-Dwarnings pass. The retained independent dot property includes signed
codes, i32 extrema, all physical widths, word/dimension limits and untouched
suffix sentinels. Reopened tails/deletes/thread-count properties and both
real-store allocation guards pass at their unchanged24 budget. Against the
same native references, all42 counted calls in the second study are exact.
Results below are native-library self Ir per whole public search, not ms/query;
the two values per arm are opposite-order repetitions from complete triples.

| Rows | Batch | Current active self Ir | Unrolled self Ir | Instruction reduction |
| ---: | ---: | ---: | ---: | ---: |
| 2,048 | 16 | 17,554,929 /17,555,155 | 12,468,898 /12,468,981 | 28.97% |
| 8,192 | 16 | 66,402,795 /66,402,698 | 46,061,225 /46,061,223 | 30.63% |
| 8,192 | 32 | 132,792,157 /132,792,372 | 92,109,030 /92,109,154 | 30.64% |
| 8,192 | 17 | 86,343,623 /86,344,326 | 65,788,755 /65,788,948 | 23.81% |
| 8,192 | 21 | 114,066,883 /114,067,014 | 73,384,372 /73,384,351 | 35.67% |
| 8,192 | 25 | 124,592,585 /124,592,611 | 83,909,054 /83,909,807 | 32.65% |
| 8,192 | 29 | 131,992,085 /131,992,093 | 91,309,055 /91,308,990 | 30.82% |

Kernel self Ir per row becomes2,187/2,983/4,137/4,911. The wider kernels remove
exactly2,483 guest instructions per row at D384. All four helpers total4,264
code bytes versus2,964 ( +1,300 ); full-width grows816 ->1,380. Inspecting actual
outer-group backedge extents finds no stack accesses inside those loops. Code
growth and native instruction-cache/pipeline effects still need the real A/B;
a30% instruction reduction is not a30% latency reduction.

On another fresh private copy of the1,002,235-row D384 fixture, all32 complete
top-100 arrays match across original/current/unrolled native libraries through
default-one-worker public Python search. The actual preflight fails, so the
prepared full16/32 and tail latency runner does not run. The unrolled kernel
stays in scratch; no production Rust edit or new main231-test gate verdict.
Only TODO/JOURNAL and scratch instruments change, and YESNO_REVISION stays9ed609f.

Recorded setup corrections: the initial six-cell Callgrind pilot lacked saved
non-emulated references and is separate from the42-cell sweep. An automatic
permission-review timeout left the oracle-mode edit unapplied; the dependent
oracle attempt failed, after which reading the actual file, reapplying and
rerunning succeeded. Logs are retained. The unroll count frame inherited the
old top-level source hash even though its nested prototype and checked native
hash were correct; correct that never-true annotation before reporting. The
counted binaries/profiles are unchanged by these record fixes. All model/query/
native/production hashes remain unchanged, and the private upstream stays clean.
The original million-row fixture metadata/MANIFEST are untouched. Unroll count
copies leave their source fixtures untouched, with private MANIFEST and shard
size/mtime unchanged; private WAL suffixes contain7/37 normal48-byte type10
EpochFences at2,048/8,192 rows. The million-row copy gains three such fences.

Artifacts: `.agents-workspace/tmp/scaled12-callgrind-20261014/` ( fixture
construction, native references, scoped shim, pilot/sweep logs and self-cost
parser ); `.agents-workspace/tmp/scaled12-unroll-20261014/` ( source/properties,
fmt/test/lint/build logs ); `.agents-workspace/tmp/scaled12-unroll-counts-20261014/`
( complete count triples, TABLE.json, actual symbol sizes/full disassembly,
loop stack-access records and fixture bookkeeping );
`.agents-workspace/tmp/scaled12-unroll-caller-20261014/` ( million-row source and
binary pins, exact arrays check, failed preflight and pending latency runner ).


## 2026-10-14 -- Scaled12 unrolling survives derived-width instruction controls; latency remains unqualified

Continue the scratch-only unrolling study without promoting another Rust change.
The million-row public Python old/active/unrolled retake makes four prospective
opposite-order attempts at batch sixteen. All twelve start gates fail; zero
cells are timed and zero complete groups qualify. The runner stops before
batch thirty-two or tails. All thirty-two complete reference top-100 score/ID
arrays still match. A later actual CPU16 preflight also fails. Do not pool these
cells with earlier windows or convert simulated instruction counts to latency.

Check the remaining short-dimension and packed-group remainder risk in a private
Callgrind frame. Take the first256 document vectors and first32 query vectors
from harness-prepared EN e5 D384 files; crop coordinates for smaller D, repeat
columns modulo384 for larger D. Fit a new private Scaled12 model per width, write
IDs0..255, checkpoint, close and reopen before saving ordinary native top-100
score/ID arrays. Derived widths are1/11/15/16/17/31/32/33/383/384/385/5461.
This is a coordinate-width control, not a new MIRACL accuracy measurement or
an equal-dataset comparison across dimensions. INPUTS.json records each model,
derived document/query hash and row geometry.

Compare the same frozen original/current/unrolled native libraries as the prior
study, default one worker on CPU16, batch sixteen, k100. Two opposite orders
per width give72 scoped calls in24 complete triples. Preparation, reopen,
warm-up and equality checking are outside instrumentation; public query
preparation/output conversion are inside. Every warm and counted complete
ordered score/ID array equals its saved ordinary native reference, including
dtype and tuple cardinality. All three binary hashes are checked before and
after. Additive self-cost sums equal every profile footer and only the selected
native library contributes native self instructions.

Relative to current active-lane production code, the unrolled prototype reduces
native-library guest self instructions in both orders at every tested width:

| Derived dimensions | Native-library instruction reduction |
| ---: | ---: |
| 1 | 0.204-0.206% |
| 11 | 0.156-0.158% |
| 15 | 0.137-0.139% |
| 16 | 3.519-3.521% |
| 17 | 3.470-3.472% |
| 31 | 2.728-2.730% |
| 32 | 5.975-5.975% |
| 33 | 5.884-5.886% |
| 383 | 20.555-20.558% |
| 384 | 22.659-22.660% |
| 385 | 22.523-22.523% |
| 5,461 | 29.828-29.828% |

The D384 reduction is smaller than the previous8,192-row frame's30.63% because
this256-row public call has greater non-kernel overhead. These counts resolve
no native cache/pipeline or code-size risk, and do not establish a latency gain.
In particular, dimensions below sixteen show no guest-instruction regression
when the enumerated coordinate-group loop is unused. Retain the prior18-test
scratch gate and independent extreme-weight/remainder/sentinel oracle as the
correctness evidence; this measurement introduces no production test or budget
change.

Two instrument limitations surfaced rather than being silently passed. The
first launch wrapped uv in Valgrind and collected zero instructions; exclude
its count.2633062 output and retain count.log. Launching uv run valgrind python
instead yields72 scoped profiles under PID2635028. Second, the reused parser's
kernel call-count assertion fails for remainder dimensions: the profiler emits
apostrophe-suffixed kernel contexts and totals512 or1024 transitions for256
rows, identically in all arms. Their correspondence to actual runtime calls is
not established. The dimension parser records the mismatch and does not claim
row coverage from that graph. The original real-D384 parser and its coverage
assertion remain untouched. Use only the additive native-library self boundary
for the table; neither inclusive edges nor these call counts are an oracle.
Saved native ranking references remain unchanged. The brk-overflow warning is
retained; this simulated environment is not native execution.

Post-latency bookkeeping confirms the original million-row fixture metadata
is untouched. The private copy's MANIFEST/shard lengths and mtimes stay fixed;
three private shard allocated-block counts increase by16/8/8 filesystem blocks
since the initial copy, with no cause attributed. Each private WAL now has15
appended48-byte type10 EpochFence records, commit_version0, rather than the
three at the earlier exactness-only check. Do not describe this private store
as byte-identical after opens. Source hashes remain production19293ca1,
bindingc1f67f7a, prototypead7de850; clean private yesno stays44d44ee. Published
YESNO_REVISION remains9ed609f. No sibling yesno edit/gate/commit, production Rust
edit, allocation-budget increase or new main-workspace gate verdict.

Artifacts: `.agents-workspace/tmp/scaled12-unroll-dimensions-20261014/`
( source/binary/instrument pins, derived inputs/model hashes, native references,
raw profiles/logs, EXACTNESS.json, COUNTS.json and TABLE.json );
`.agents-workspace/tmp/scaled12-unroll-caller-20261014/`
( unroll-latency-results.json, LATENCY_SUMMARY.json, POST_DIMENSION_PREFLIGHT.json
and FIXTURE_BOOKKEEPING_POST_LATENCY.json ). Pending: qualified million-row
old/active/unrolled full-tile controls, tails and subsequent multi-worker
controls before any promotion.


## 2026-10-14 -- Scaled12 explicit coordinate unrolling qualifies at one/two workers and enters production

A quiet window finally qualifies real public-call controls for the unrolled
candidate. The frame is warm embedded Python Scaled12Index.search, unfiltered,
N1,002,235, D384, k100, first32 harness-prepared MIRACL EN e5 queries. One worker
uses the omitted/default argument on CPU16; two explicitly request threads2 on
CPUs15/16. Three frozen native libraries share the same current binding source:
original full-width NEON bbf41288, active-group production cf834fc3, explicit
coordinate unroll2130605e. All use clean private yesno44d44ee, Rust1.98.1,
the same model/query hashes and the same private checkpointed/reopened index.
Preparation/output conversion are inside the public-call timer; warm-up, open,
hit checking and host sampling are outside. Every timed and warmed complete
ordered score/ID array equals the original reference, including dtype and
cardinality. Initial32-query checks match in every arm at each worker count.

Qualification remains both CPU and disk at both edges: host and every actual
affinity core idle at least85%, vmstat bi+bo below20,000 blocks/s, with existing
own-jiffy retakes and no thread crediting. Each cell has three calls; each row
below contains two complete three-arm groups in opposite orders, six calls per
arm. Ranges are the two cell medians, with every raw sample retained. No partial
cells are pooled across attempts or windows. Compare current active code to
unrolled code, not the historical per-query Python loop:

| Workers | Batch | Current ms/query | Unrolled ms/query | Paired speedup |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 16 | 22.817-22.819 | 18.974-19.054 | 1.198-1.203x |
| 1 | 32 | 22.854-22.939 | 19.073-19.171 | 1.192-1.203x |
| 1 | 17 | 35.398-35.613 | 31.780-31.813 | 1.113-1.121x |
| 1 | 29 | 25.140-25.273 | 21.033-21.046 | 1.195-1.201x |
| 2 | 16 | 11.681-11.726 | 9.746-9.825 | 1.194-1.199x |
| 2 | 32 | 11.715-11.715 | 9.756-9.790 | 1.197-1.201x |

One-worker batch21/25 and two-worker batch17 each have just one complete group;
they remain single-order observations, not repeated verdicts. The one-worker
window has54 prospective cells,43 timed,39 edge-qualified,10 complete groups.
Two workers:60 prospective,15 timed/qualified,5 complete groups. Eight workers
on5/6/7/8/9/15/16/17: all12 full16 start gates fail, zero timings or complete
groups; full32/tails are deferred. Background CPU/disk load is recorded in the
raw cells rather than explained away. An eight-core preflight made while the
one-worker run was still active is not an independent host-quiet verdict and
is not used to qualify anything.

The retained independent signed-dot property catches a private sabotage which
replaces coordinate15 with a second coordinate14. It fails at D16: first lane
5,260,267,849 vs expected5,327,378,760 ( full failing arrays retained ). The good
candidate's18 scratch-workspace tests pass again, including unchanged Scaled8
and Scaled12 real-store allocation guards. No test oracle, property, threshold
or allocation budget is relaxed. The sabotage copy remains isolated; neither
production nor the original candidate receives the fault.

Promote only the explicit sixteen-coordinate enumeration into the production
NEON group; add module rationale. Production source e08b49962c3a229cb4d52a759a17893309f18b1b1ad4d97319cc328292f78b04;
measured candidate ad7de850f26d4f225241eafdeef3bfe2d6280c5a44de716cdaac07b3b471368b;
the difference is module documentation. Bounds, coordinate order, all active
widths, remainder, widening i64 sums, scalar oracle, stored format, query model,
worker cap and public API are unchanged. No new unsafe block or tuning number.
The previous hold for every eight-worker timing was an experiment plan, not a
correctness requirement. Revise that hold after repeatable one/two-worker gains:
AGENTS/TESTING explicitly make benchmarks findings rather than a release gate.
Eight-worker performance and incomplete tail timings stay open; no universal
worker/width speedup is claimed.

The whole root gate and clean44d44ee integration gate run on the identical new
production scorer. Their final verdicts are recorded in the following gate
entry; a clean integration verdict is not a published-pin/upstream verdict.
The root dependency check sees sibling52dcae59 rather than published9ed609f,
so it already refuses the release pin. Neither sibling source nor pin is edited,
and no upstream gate or commit is made.

Post-run pins verify all measured binaries, runners, binding/model/queries and
captured wrapper hashes. The original million-row fixture metadata is unchanged.
Private MANIFEST/shard lengths and mtimes remain fixed; allocated-block changes
are recorded separately. Each private WAL has111 appended48-byte type10 fences
with commit_version0 since the original copy. No private byte-identity claim.

Artifacts: `.agents-workspace/tmp/scaled12-unroll-caller-20261014/`
( quiet-retake-console.log, unroll-quiet-retake-results.json and
QUIET_RETAKE_SUMMARY.json );
`.agents-workspace/tmp/scaled12-unroll-workers-20261014/`
( source/runner pins, both worker raw logs/results, summaries, TABLE.json,
POST_RUN_CHECKS.json, PROMOTION.json and workspace gate logs );
`.agents-workspace/tmp/scaled12-unroll-sabotage-20261014/`
( isolated duplicated-coordinate source, failing independent-oracle arrays
and typed expected-failure record );
`.agents-workspace/tmp/scaled12-unroll-20261014/qualified-retake-tests.log`.


## 2026-10-14 -- Quality gate for production Scaled12 coordinate enumeration

Apply the quality-gate skill to this continuation's scope:
`haiiie-embed/src/scaled.rs` and associated JOURNAL/TODO/TESTING documentation.
No other agent's dirty change is claimed as this change. Explicitly select
Rust1.98 ( rustc1.98.1 ), avoiding the older RUSTUP_TOOLCHAIN override.
Root `cargo fmt --all`, then the complete11-step `scripts/gate.sh` exits1:
fmt, all-target/all-feature workspace Clippy-Dwarnings, all231 workspace tests,
and every structural check pass. Only the yesno dependency revision step fails:
it sees sibling52dcae59 against published9ed609f. Do not weaken that check or
change the sibling/pin without its required upstream verdict.

Copy the identical production scorer into the existing isolated full haiiie
workspace using clean private44d44ee. Its complete11-step gate exits0,
all231 tests pass and all structural/lint/format checks pass. Source hash e08b4996
is identical in the root and this integration copy. This is an integration
verdict, not a clean published-pin or upstream verdict. Applicable upstream
pin evidence remains the existing separate backlog item.

| Quality-gate section | Verdict | Scope/evidence |
| --- | --- | --- |
| Baseline and structural | FAIL root / PASS integration | All11 steps reached in both; root fails only dependency revision |
| Exactness and test layers | PASS | Scalar oracle retained; forced path suite, independent extreme/remainder/suffix dots, reopened tails/deletes and thread-count properties pass |
| Allocation | PASS | Existing real-store guards pass at unchanged budgets; no per-coordinate allocations |
| Upstream boundary, research and constants | PASS | No sibling source/gate/commit, core dependency or public API change; sixteen derives from three packed words; research stays in scratch |
| Unsafe | PASS | No new unsafe block; existing checked bounds/widening invariant holds; independent oracle catches duplicate-coordinate sabotage at D16 |
| Documentation and backlog | PASS | Module why updated, calibration in TESTING, exact measurement frames/exclusions in JOURNAL, unmeasured arms retained in TODO |

Peer/replica/chart E2E and Python generator/frontend changes are out of scope
for this continuation; no such surface changes. Rust workspace tests still
include the native binding. The private18-test candidate rerun and deliberately
failing sabotage remain separate from the231-test workspace verdicts. No oracle,
property, allocation budget or structural baseline is weakened. No commit made.

Logs/structured verdicts:
`.agents-workspace/tmp/scaled12-unroll-workers-20261014/main-gate.log`,
`MAIN_GATE_VERDICT.json`, `integration-gate.log`, `INTEGRATION_GATE_VERDICT.json`.
The production change is implemented and tested; release clearance remains
blocked by the recorded upstream pin mismatch. Eight-worker performance and
incomplete one/two-worker tail repetitions remain measurement follow-ups.


## 2026-10-14 -- Scaled12 short-batch dispatch has a real crossover, not an always-fuse rule

Continue the remaining performance measurements without changing production
Python dispatch. The original eight-worker affinity5/6/7/8/9/15/16/17 retake
starts from a quiet preflight but makes12 prospective full16 cells: one timed,
zero edge-qualified and zero complete groups. A separate alternate affinity
7/8/9/15/16/17/18/19 avoids the repeatedly busy5/6 cores. All are3.9GHz maximum
cores, but cluster composition changes from5+3 to3+5 and capacities range997
through1024; this is a new frame, not an absolute comparison with the old one.
It has12 prospective cells,4 timed,3 qualified and one complete triple in just
one order. Neither frame establishes a repeated eight-worker speedup; full32
and tails remain deferred. No worker limit, gate threshold or scorer changes.
Native batch workers are joined before reply, verified by reading the scope
and JoinHandle collection. A fresh source search finds no new recorded
44d44ee/52dcae59 upstream pin verdict; published9ed609f remains unchanged.

Investigate the independently queued one-worker sub-sixteen dispatch gap.
The production native binding only selects unfiltered Scaled12 fusion at a
complete tile on a SIMD CPU. In scratch, change only that condition to every
nonempty unfiltered batch on a SIMD CPU. Keep Scaled8, filters, scalar-only CPU
policy and worker limits unchanged. Both libraries use the identical unrolled
scorer ad7de850 and clean private yesno44d44ee with Rust1.98.1. Baseline native
2130605e, experimental native4610e89f13f97af6dbc8f7645eb2dcf7f8988b581fa50a12c45b0fc79b103237.
SOURCE_STATE records full binding/binary/instrument hashes. The inherited full-
tile source rationale belongs to the baseline policy; this private condition
is an experiment, not a shipping rationale or proposed always-fuse contract.

Use prefix corpora of256,8,192 and1,002,235 harness-prepared MIRACL EN e5
vectors, D384, IDs0..N-1, the same canonical million-row-trained Scaled12 model
and first32 queries. The256-row store is newly created, checkpointed and reopened;
the others are private already-reopened stores. Default one worker on CPU16,
warm public Python search, k100, query preparation/output conversion inside the
timer, opens/warm-up/reference checking outside. Compare complete ordered
integer score/ID arrays, not qrels or floating-vector accuracy. This holds the
model fixed across corpus sizes; no new dimension/model accuracy frame.

Two initial bounded windows each produce only one reverse-order complete pair
for the full16 no-op control and stop before shorter cases. Keep them separate.
Before the third window, explicitly change the experiment protocol to qualify
each fixture/batch independently rather than stop the whole sweep on another
shape's unresolved control. Its script hash and reason are in
INDEPENDENT_PROTOCOL.json; all actual CPU/disk thresholds, reference arrays,
three calls per cell and within-shape opposite-order requirements remain
unchanged. Full16 still runs as an independently reported no-op control. No
partial pairs are pooled across windows or attempts.

The independent sweep has98 prospective cells,77 timed,70 edge-qualified and
25 complete pairs;8 shapes qualify both arm orders. Every warm and timed full
score/ID array matches. Below are ranges of complete cell medians; each cell has
three calls, so two pairs mean six calls per arm and three pairs mean nine.
The speedup is baseline/current short-dispatch divided by experimental fusion:

| Rows | Batch | Baseline ms/query | Experimental ms/query | Paired speedup | Complete pairs |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,002,235 | 4 | 166.71883-168.37352 | 59.49113-59.87272 | 2.785-2.821x | 3 |
| 1,002,235 | 8 | 166.86998-168.26000 | 31.75717-31.88763 | 5.233-5.298x | 2 |
| 1,002,235 | 16 | 19.01048-19.15793 | 19.11815-19.25810 | 0.987-1.002x | 2 |
| 8,192 | 1 | 1.05493-1.05507 | 1.91610-1.93435 | 0.545-0.551x | 2 |
| 8,192 | 8 | 1.01375-1.03333 | 0.31972-0.32091 | 3.171-3.220x | 2 |
| 8,192 | 16 | 0.22070-0.22369 | 0.21798-0.21851 | 1.010-1.026x | 2 |
| 256 | 1 | 0.09621-0.10960 | 0.15470-0.15632 | 0.615-0.708x | 2 |
| 256 | 16 | 0.05606-0.05641 | 0.05606-0.05627 | 0.996-1.006x | 2 |

These are substantial short-batch wins and substantial single-query losses.
At1M, batch4 qualifies2.785-2.821x and batch8 qualifies5.233-5.298x; at8,192,
batch8 qualifies3.171-3.220x. Single-query fusion at8,192 is1.816-1.834x slower,
and at256 is1.412-1.625x slower. Source shows it rounds up to four physical
query lanes and spawns one scoped worker even when only one query is present;
those costs have no multi-query traversal reuse. This explains why amortization
is needed, not a measured cost decomposition or proof of which cost dominates.
The full16 controls use the same fused arithmetic in both arms; paired changes
range from a1.3% slowdown at1M to a2.6% gain at8,192, without attributing the
small caller/code-placement/timing effect.

Incomplete shapes remain explicit:1M batch1 has one forward pair;1M batch2 has
two pairs both reverse;8,192 batch2 has one forward pair, batch4 two forward
pairs;256 batch2 one forward pair and batch8 one reverse pair. Batch4 at256 has
no complete pair. Do not call these repeated crossover verdicts. In particular,
there is no universal two-query threshold: the256-row single-order batch2
observation is slower while the1M observation is faster. Eight is a conservative
candidate cutoff, not a production constant justified at every geometry:
qualify the256-row batch8 reverse direction and small-dimension cases before
choosing the production rule. Keep single-query dispatch unchanged.

A separate correctness-only pass checks every length1..16 in both arms on all
three reopened corpora:96 complete arrays match the32-query native reference,
including dtype/cardinality. This does not require a quiet host and records no
latency. The private workspace's18 tests, unchanged real-store allocation
budgets, all-target/all-feature Clippy-Dwarnings and rustfmt pass. Production
binding c1f67f7a and scorer e08b4996 are unchanged in this continuation; no new
root workspace gate is claimed. Original million-row fixture metadata remains
unchanged. Private model/MANIFEST and shard sizes/mtimes stay fixed; allocated-
block changes are recorded, and private WALs gain67/60/57 normal48-byte type10
EpochFences at full/8,192/256 rows since the captured pre-study state. No private
byte-identity claim or sibling yesno edit/gate/commit.

Artifacts: `.agents-workspace/tmp/scaled12-short-batch-20261014/`
( source/native/protocol pins, raw companion and independent window results,
INDEPENDENT_SUMMARY.json, TABLE.json, SHORT_EXACTNESS.json, retained private
scorer tests/lint/format and POST_RUN_CHECKS.json );
`.agents-workspace/tmp/scaled12-unroll-workers-20261014/WORKERS8_RETAKE_SUMMARY.json`;
`.agents-workspace/tmp/scaled12-unroll-altcores-20261014/`
( topology, separate raw eight-worker results and SUMMARY.json ).


## 2026-10-15 -- Scaled12 eight-query fusion ships only in the measured wide-index scope

Continue the short-batch dispatch investigation with two separate windows.
The first runs the private always-fuse arm against the current full-tile-only
Python policy on D1/D17 models fitted from the first256 harness-prepared EN e5
vectors, stores of64/256 prefix rows, and the earlier D384/N256 fixture. Every
store is checkpointed/reopened and every timed output is checked in full.
At D17/N64, batch8 has two opposite-order qualified pairs: cell medians are
0.034590-0.034580125 ms/query before and0.037128125-0.035184 after, paired
speedups0.932-0.983x. It is1.8-7.3% slower. D1/N64 batch8 only has a single
reverse-order pair, so it is not a repeated verdict. The window has76
prospective cells,44 timed,33 edge-qualified,7 complete pairs; do not promote
a universal min8 rule from the earlier large-index gain. Artifact:
`.agents-workspace/tmp/scaled12-min8-controls-20261015/SUMMARY.json`.

The second window tests a conservative guarded candidate, copied from the
production Python binding c1f67f7a: unfiltered one-worker Scaled12 uses NEON
fusion for batches8..15 only with D>=384 and at least8,192 live rows. Full16,
explicit multiworker, single-query, filtered and scalar-only policies stay as
before. Cardinality comes from the same pinned snapshot as the rows, never
highest ID; full tiles skip the extra cardinality read. Scope bounds are the
lowest qualified wide dimensions/population, not estimates of the crossover
at every geometry. Constants and their derivation sit beside the dispatcher.
Scaled8, public signatures, models, storage, worker limits and all kernels
are unchanged by this frontend increment.

Both native arms contain the same unrolled Scaled12 scorer ad7de850, differing
from production e08b4996 only by module prose. Baseline native2130605e;
guarded native0a755dce31394cd96a0e447ebc85f4d2898c8d166a7c3224398adcab76c1c5c9.
Both use clean private yesno44d44ee751a2dc5e65b47b7a83fe992900f484a4 and
rustc1.98.1. The published9ed609f pin remains unchanged. SOURCE_STATE and
PROMOTION_STATE retain full hashes and fixture construction.

Warm public Python search, default one worker pinned to CPU16, k100, first32
queries, includes query preparation/output conversion but excludes opens and
reference checks. D384 prefix corpora have8,192 and1,002,235 rows and the same
canonical million-row-trained model as the earlier experiment. The small
controls retain their separately stated models. Each independent shape uses
three calls/cell, one complete A/B pair in each arm order, actual host and
pinned-core idle>=85% and vmstat bi+bo<20,000 blocks/s at both edges. All28
prospective cells run and qualify; all14 pairs are complete, and all7 shapes
cover both orders. No cross-attempt or cross-window pooling.

| Fixture | Batch | Baseline ms/query | Guarded ms/query | Paired speedup |
| --- | ---: | ---: | ---: | ---: |
| D384/N1,002,235 | 8 | 165.323-167.829 | 31.415-31.426 | 5.263-5.340x |
| D384/N8,192 | 8 | 1.00416-1.00481 | 0.31262-0.31511 | 3.189-3.212x |
| D384/N1,002,235 | 16 | 18.958-18.974 | 19.034-19.178 | 0.989-0.997x |
| D384/N8,192 | 16 | 0.21592-0.21887 | 0.21556-0.21836 | 1.002x |
| D17/N64 | 8 | 0.03440-0.03483 | 0.03390-0.03394 | 1.015-1.026x |
| D1/N64 | 8 | 0.03339-0.03351 | 0.03322-0.03350 | 1.000-1.005x |
| D384/N256 | 8 | 0.08240-0.08241 | 0.08140-0.08300 | 0.993-1.012x |

These are ranges of two cell medians, six calls per arm per shape. Full16 and
small-index controls retain the same algorithm; their small timing differences
are not attributed to arithmetic or claimed as optimizations. The eight-query
large-index gain is reproduced with the actual guard and its cardinality cost.
A correctness-only pass checks both arms at every length1..16 on all seven
reopened fixtures:224 complete score/ID arrays, including dtype/padding, match
the full32-query reference. All warmed/timed arrays also match. No claim about
floating-neighbor recall is made from integer-array equivalence.

Promote the guarded binding, update its module explanation and Python-facing
search documentation, and retain all slow paths. New frontend oracle coverage
uses D384,8,193 rows with sparse stable IDs and repeated codes, checkpoints and
reopens, compares full ordered integer scores/IDs at batches7/8/15/16 and
one/eight workers, checks term filters, then deletes two rows and reopens with
8,191 live rows to cover the other side of the population scope. Extend the
existing narrow test to batches7/8 as well. A freshly rebuilt private native
extension passes the generator check and all31 Python tests against a real
haiiied with clean private44d44ee; the full Rust gate verdict is recorded below
when every step finishes. No new unsafe block, public API or allocation-budget
increase. No sibling yesno edit, gate or commit.

The user's HNSW comparison remains open: the last matched frame3 eight-worker
batch16 report, before these changes, has Scaled12 7.87-8.51 ms/query versus
HNSW ef512 0.43-0.52, with float-exact r@10 0.996-0.999 versus0.988-0.998 over
four MIRACL corpora. Those are batched wall-time throughput figures, not single-
request latency. The latest one-worker/batch8 gain cannot be multiplied into
that older worker/query/model frame. Retake at matched recall, cores and batch
size before claiming proximity or a win; exact stored-code ranking alone does
not guarantee exact floating-vector neighbors.

Artifacts: `.agents-workspace/tmp/scaled12-guarded8-20261015/`
( source/binary hashes, raw qualified cells, SUMMARY, PROMOTION_STATE,
SHORT_EXACTNESS, full frontend and workspace logs );
`.agents-workspace/tmp/scaled12-min8-controls-20261015/`
( model/input construction, raw small-index window, SUMMARY );
`.agents-workspace/tmp/batch-bench-641/frame3/REPORT.md` ( older matched HNSW frame ).


## 2026-10-15 -- Quality Gate: guarded Scaled12 short-batch Python dispatch

Result: private clean44d44ee integration PASS; published-root gate FAIL solely
on the existing sibling/pin mismatch. This is a frontend/scorer integration
verdict, not an upstream gate verdict or certification of the published pin.
Scope of this increment: Python native dispatcher, its search docs and tests;
no core, peer protocol, replica, deployment, bench harness or unsafe edit.
The working tree also contains earlier sweep changes, retained intact.

| Check | Verdict and evidence |
| --- | --- |
| QG-1.1 / 1.5 baseline and dependency pin | Root reaches all11 steps, fmt/all-target/all-feature workspace Clippy-Dwarnings and231 Rust tests pass; exit1 solely because sibling33e9670 differs from published9ed609f. Same promoted binding/scorer/tests in existing isolated integration reaches all11 steps,231 tests, exit0 with clean private44d44ee. Public pin unchanged. |
| QG-1.2-1.4 lint and gate integrity | PASS: no new suppressions, gate steps or structural baseline increases. |
| QG-1.6 / 1.8 conditional E2E and bench | PASS out of this increment's scope: no service/replica/chart or shipping bench changes. |
| QG-1.7 Python frontend | PASS on private44d integration: rebuild real native extension, generator check exit0, real-haiiied suite31/31, including reopened integer oracle at the new geometry/live-row boundary. |
| QG-4.1-4.5 exactness | PASS: exhaustive stored-code semantics retained, all slow paths reachable, complete score/ID arrays and ties unchanged; no pruning or candidate omission. Full forced-path Rust suite remains green. |
| QG-5.1-5.6 coverage | PASS: independent NumPy integer dots, sparse IDs, repeated rows, filters, one/eight workers and checkpoint/reopen before assertions; no seeds/oracles weakened. Correctness-only224 arrays retained separately from timings. |
| QG-6.1-6.2 allocation | PASS: same fused kernel and unchanged real-store allocation budgets; the added cardinality read is once per eligible batch on its existing snapshot. No per-block/query containers or accumulators introduced. |
| QG-7.1-7.3 upstream boundary | PASS: no dependency/quarantine change, set algebra or sibling yesno edit/gate/commit. |
| QG-8.1-8.4 research and constants | PASS: scratch stays gitignored; no public research API or binary in tracked source. All3 new private tuning constants state the measured conservative scope. |
| QG-9 unsafe | PASS: no new unsafe block. |
| QG-10.1-10.6 docs | PASS: module rationale and both Python search explanations updated, figures carry geometry/surface/worker/run frames; docs self-containment and slug checks pass. |
| QG-11.1-11.3 records | PASS: construction and all7 opposite-order results appended above; lower-width crossover and matched-recall HNSW comparison remain queued. |

Remediation: no Rust/frontend failure found. Do not raise an allocation budget,
change the worker cap or move the yesno pin to turn the root's known failure
green. Await a SHA-bound upstream verdict plus integration evidence before the
existing pin follow-up; passing this private integration does not provide that
upstream verdict. Artifacts:
`.agents-workspace/tmp/scaled12-guarded8-20261015/MAIN_GATE_VERDICT.json`,
`INTEGRATION_GATE_VERDICT.json`, `FRONTEND_VERDICT.json` and their full logs.


## 2026-10-15 -- An exact progressive-precision filter removes most Scaled12 refinements

The maintainer asked for an algorithmic approach to the remaining HNSW gap.
Read the existing ANN, layout and scaled-admission studies before selecting
another experiment. The source-order overlap study admitted337,709 of1,002,235
rows at float r@10 0.987, using r8/t2/L512; it was exploratory on a busy host,
not a current latency baseline. This is a candidate-reduction problem, not
something a smaller multiply alone resolves. Hierarchical bitmap IVF with
complementary assignments remains a plausible ANN arm. SOAR deliberately
chooses redundant assignments to reduce correlated routing failures, rather
than simply taking several nearest centers; its reported gains vary by data.
Source: [SOAR](https://arxiv.org/html/2404.00774v1), sections3.3-3.4 and appendixA.2.
Do not claim it will supply the needed recall/candidate frontier here.

Before selecting another approximate router or storage format, test a precise
coarse-to-fine alternative that preserves the current Scaled12 ranking. Related
precedent is [PQ Fast Scan](https://vldb.org/pvldb/vol9/p288-andre.pdf): cheap
bounds avoid expensive complete PQ distances. Our following construction is
an adaptation to the existing signed integer dot, not PQ or a new quantizer.
It does not use a probabilistic error bound as an exact pruning predicate.

### Exact bound and deployable threshold

For each stored signed12 coordinate x, discard r low bits using floor division:

```text
x_i = 2^r h_i + l_i,       h_i = floor(x_i / 2^r),  0 <= l_i <= 2^r-1
C = 2^r sum_i(w_i h_i)
L = C + (2^r-1) sum_{w_i<0}(w_i)
U = C + (2^r-1) sum_{w_i>0}(w_i)
L <= exact Scaled12 score <= U
```

The w values are the production Scaled12 prepared i64 weights. Negative x
requires floor, not truncation toward zero. The sums over positive/negative
weights can be prepared once per query. High8 means exactly the upper8 bits
of the existing12-bit code with r4; it is NOT a separately fitted Scaled8
model or a separately rounded reconstruction.

Keep a heap of k exact fine scores. Before it fills, refine every row. Once
full, skip a row only when U is strictly below the current kth score; otherwise
compute its full production score and update the heap. Equality is retained
for deterministic external-ID ties. Heap thresholds only rise. A discarded
row cannot displace any current hit; independent local heaps and the existing
merge preserve parallel exactness. The streaming helper uses O(k) heap state,
no full candidate list or final/oracle threshold.

Also measure a separate computable two-pass control: T is the kth largest L
and refine all rows with U>=T. At least k exact scores are>=T, making that
predicate safe. A true-kth-score diagnostic is recorded only as an oracle
floor, never used to construct either real candidate rule.

### Construction and observed counts

Scratch crate `.agents-workspace/tmp/scaled12-progressive-20261015/` depends
on the existing isolated same-source haiiie integration and clean private
upstream44d44ee751a2dc5e65b47b7a83fe992900f484a4. rustc1.98.1. Production scorer
SHA e08b4996, canonical Scaled12 model SHA e2f8aa3e; full source, binary,
model and actual consumed document/query prefix hashes in SOURCE_STATE.json.
Use harness-prepared MIRACL EN/e5, D384, first32 queries and the first262,144
then all1,002,235 document rows. Every document is encoded by production
Scaled12, every query uses its public prepared-weight accessor, and every
production packed-row score equals an independent decoded integer dot.
Nonmonotone synthetic external IDs are a verified permutation above9b, so
physical source order cannot silently decide boundary ties. No database,
external-ID map or new persisted format is created by this study.

Sweep coarse widths4/6/8/10 and k10/100. Check every row's score lies in its
interval, compare complete ordered top-k against an exhaustive production-score
full sort, and record the number of actual fine-score callback calls in the
streaming helper. The diagnostic driver precomputes bounds and full truth to
verify results, so its runtime and allocations are not those of a deployed
coarse-only scan. The streaming helper itself never reads future fine scores
or truth. Source traversal order is fixed; different ordering can alter its
refinement counts without changing the answer.

Full-corpus results below are medians and min/max across32 queries, not repeat
latency samples. All256 global-threshold and256 streaming top-k checks match
complete ordered score/ID vectors. Each bound covers its production score.

| Coarse bits | k | Streaming fine calls, median | Streaming rows refined, median | Min/max refined fraction |
| ---: | ---: | ---: | ---: | ---: |
| 4 | 10 | 985,781 | 98.3583% | 84.4835-99.9640% |
| 4 | 100 | 1,001,506 | 99.9273% | 98.5012-99.9993% |
| 6 | 10 | 4,721.5 | 0.4711% | 0.2011-1.8361% |
| 6 | 100 | 27,875.5 | 2.7813% | 1.5173-9.2288% |
| 8 | 10 | 295.5 | 0.02948% | 0.02085-0.04440% |
| 8 | 100 | 2,256 | 0.22510% | 0.19207-0.31849% |
| 10 | 10 | 150.5 | 0.01502% | 0.01177-0.01686% |
| 10 | 100 | 1,187 | 0.11844% | 0.11045-0.12931% |

The two-pass computable-L threshold at full N/coarse8/k100 retains a median
0.08835%, versus0.22510% actual fine calls for the no-oracle one-pass heap.
Those are different algorithms, not conflicting figures. The earlier262,144-
row pilot's two-pass coarse8/k100 count was0.32597% median. Keep pilot/full
and global/streaming frames separate. Four-bit coarse bounds are too loose
on this workload; eight is the first byte-aligned candidate with very small
refinement sets. This supports an end-to-end experiment, not a production
constant, universal dimension result, new latency or HNSW win.

Two adversarial tests cover signed floor at all4096 possible12-bit values,
zero/positive/negative and i32-extreme weights, all drop widths, full-sort
ranking, nonmonotone IDs, ties and k1..4. Both good tests pass. Private fault
copies show power: truncation toward zero violates the interval; changing
streaming U>=kth to U>kth returns tied ID9000000003 instead of correct ID0.
Both fault packages fail, and a fresh good rebuild passes. Initial same-name
fault crates shared a Cargo target filename and the good crate subsequently
ran the cached fault binary. Fix the experiment by giving each fault package
a unique name, then force a real rebuild of the unchanged good source. Keep
that failed validation log; final fmt, whole-scratch-workspace Clippy-Dwarnings
and2/2 tests pass. No production source or upstream tree is changed this turn.

### Next decision: measure the coarse scan and actual lower-band reads

Prototype a private persisted8+4 layout holding the SAME12-bit code, with
all bands, LIVE and filters read under one snapshot. A contiguous existing
12-bit row still requires reading all its bytes; arithmetic pruning alone
cannot establish an I/O saving. At D384, eight-bit coarse data are384 raw
B/doc and the remaining four bits192, so even a zero-refinement full coarse
scan reads two thirds of the raw code bytes. Sparse lower-bit reads may
materialize whole yesno chunks; count chunks/bytes and cross-query unions,
not just refined rows. This remains O(N) coarse work and does not automatically
close HNSW's latency gap.

Compare current packed12 with byte-aligned high8 plus packed low4, retaining
6/10-bit controls if their measured tradeoff justifies them. Reuse prepared
fine weights, exact coarse SIMD or its scalar oracle, per-query upper-bound
masks, ascending grouped lower-band cursors, bounded heaps and buffers.
Use a block's stale lower cutoff safely if needed for batching: a later rising
threshold can cause extra refinement, never missed hits. Apply user filter
and LIVE first; if a selective filtered scan is cheaper, retain it as control.
Do not turn the scratch driver's dense truth/bounds arrays into production API.

Before any format choice, require complete single/batch/worker/filter oracle
parity, same-snapshot old/new visibility and reopen, allocation budgets, low-
band chunk/byte counts, three-call opposite-order quiet end-to-end timings and
whole-index space/build/update costs. Extend beyond the first32 EN/e5 queries
and compare against the current exhaustive control. No claimed traffic or
runtime speedup is inferred from the fine-call reduction. If the coarse scan
remains the bottleneck, the explicit ANN frontend can combine this refinement
with hierarchical/complementary bitmap routing; its routing omissions remain
separate from the exact refinement guarantee. No pin move, worker-cap change,
FWD-sharding decision, upstream prescription or production format change yet.


## 2026-10-15 -- Persisted Scaled12 8+4 refinement is exact; timing remains provisional

Continue the progressive-precision study with a real YesnoStore fixture and
three runtime arms: current production packed12, split8+4 with pruning disabled,
and identical split8+4 with the conservative upper-bound predicate enabled.
This is private research under `.agents-workspace/tmp/scaled12-split-20261015/`,
not a new shipping format, codec API, worker cap or upstream change.

### Same-code layout, reader and correctness

Use the same canonical Scaled12 model e2f8aa3e, production scorer e08b4996,
harness-prepared MIRACL EN/e5, D384, all1,002,235 documents and first32 queries.
The private dependency is clean44d44ee751a2dc5e65b47b7a83fe992900f484a4 in the
existing isolated same-source integration; rustc1.98.1. SOURCE_STATE pins the
full source/native/input/model hashes, including actual consumed input prefixes.
The public yesno pin is unchanged; no sibling source/gate/commit operation.

For D384, each ordinary12-bit row has72 words, high8 has48 and low4 has24.
A native1,024-word bitmap therefore holds14/21/42 rows respectively. One
42-row group occupies three control chunks or two high plus one low chunk.
All use1,008 payload words plus16 zero padding words per complete chunk.
Store ordinary model-bound namespace7 control FWD, scratch HIGH/LOW keys,
LIVE and ATTR5 in one Db; attrs admit IDs divisible by8. Every build tile
commits full12, high, low, LIVE and attrs together, then checkpoints and closes.
Only after reopen does the reader take its one shared snapshot. The directory
contains BOTH representations, so it cannot establish either arm's physical
whole-index size or independent build/ingest cost. The combined fixture was
1,182,212,096 allocated bytes at capture. Native census after reopen:
packed12 71,589 Bitmap chunks; high47,726; low23,863. Census owners are dropped
before query timing. No per-document float is persisted.

The reader borrows two high chunks for each42-row group, fills a fixed42x16
score array and42 query masks, and requests the held low cursor's chunk only
if some query still needs refinement. After the borrow, recheck each row's
bound against its current heap; then add ONLY the exact low-nibble dot to the
already computed high score. Skipped lower chunks are sought past, not read
one-by-one. One worker owns bounded ascending high/low cursors and an O(k)
heap per query. Workers share the same snapshot and merge complete ordered
hits. No query-by-corpus score matrix or per-group candidate allocation.
Upstream container ownership still allocates; this study is not an allocation-
budget verdict. Formal matched-allocation guards remain required before promotion.

The coarse kernel uses exact signed base256 weight limbs and AArch64 SDOT
across coordinates; all32 actual queries attain two limbs. Unsupported CPUs,
unrepresentable weights or unsupported length use the scalar reference. The
new unsafe calls are scratch-only and carry SAFETY comments: feature detection,
owned limb buffers, d+16 within each buffer, little-endian word interpretation,
and limb sums bounded by5461*128*128 < i32::MAX. Independent dot properties
cover dimensions1/2/15/16/17/383/384/385/5461, zero/sign changes, weight limb
boundaries and i32-extreme fallback. An independent decoded12-bit dot checks
high-score plus low correction.

The persisted witness covers distant IDs around65,536, repeated-code ties,
filters and complement, k0/1/10/200, one/three queries and one/eight workers,
with and without pruning. It reopens first, retains an old snapshot across an
overwrite and delete/re-add, and separately verifies the deleted snapshot
before AND after re-add. Checkpoint/reopen checks the final mutation. The last
addition touches only cfg(test); TIMED_SOURCE.rs preserves the exact measured
source, and the runtime prefix hash is unchanged. Final scratch workspace fmt,
all-target/all-feature Clippy-Dwarnings and2/2 tests pass.

Unique-package fault copies calibrate both layers. Omitting low correction
leaves a stored result score999903312 instead of999959520, caught by reopened
full-hit equality. Dropping high SDOT limb shifts returns6777360 instead of
999959520 and fails both kernel and persisted tests. No real source was
sabotaged; package names are distinct to avoid the earlier Cargo target collision.

A separate no-latency traffic pass runs32 identical queries for each of eight
batch/worker/filter cases and all three arms. The512 nontrivial split-versus-
production full ordered top100 query comparisons all match; the256 production
control queries are not counted as independent checks against themselves.
Timer values from this pass are discarded. Single-worker fine-score calls
sum74,443 over32 queries, exactly the previous mathematical one-pass count,
including when batched. The average is2,326.34/query, not the prior study's
per-query median2,256. These are different summaries, not changed pruning.

### Native-chunk traffic and the worker-bound finding

The following percentages are actual successful8,192-byte FWD wordimage
requests relative to the unpruned SPLIT reader. They exclude LIVE/ATTR,
planning/index pages, CRC/header work, allocator bytes and physical/cache I/O;
metadata planning can still visit more entries than the sparse payload reads.
Batched low requests are the union within each query tile, amortized across
those queries. Fine percentages use admitted QUERY-ROW pairs. An initial
summary divided fine query scores by shared row visits, inflating batch8/16
fractions by8/16; it was corrected before recording this table. The analyzer
now asserts fine+pruned == admitted_row_visits*batch and leaves raw counters
unchanged.

| Batch | Workers | Filter | Fine scores/query, average | Low chunks requested / all low chunks | FWD wordimages / split-full |
| ---: | ---: | --- | ---: | ---: | ---: |
| 1 | 1 | All | 2,326.34 | 5.92% | 68.64% |
| 8 | 1 | All | 2,326.34 | 27.63% | 75.88% |
| 16 | 1 | All | 2,326.34 | 42.47% | 80.82% |
| 1 | 1 | 1-in8 | 1,729.59 | 5.60% | 68.53% |
| 1 | 8 | All | 13,594.59 | 26.83% | 75.61% |
| 8 | 8 | All | 13,594.59 | 78.74% | 92.91% |
| 16 | 8 | All | 13,594.59 | 92.48% | 97.49% |
| 1 | 8 | 1-in8 | 8,876.28 | 24.48% | 74.83% |

For batch1/worker1, requested high+low wordimages are402,548,992 B/query,
versus586,457,088 for full split; fine math falls by99.77%, bytes by31.36%.
Do not turn the former into a bandwidth or end-to-end speedup. With eight
workers, independent local top100 heaps impose weaker cutoffs and fine work
rises5.84x. Batch16 then unions nearly all low chunks. This is a concrete
algorithmic parallelism issue, not a reason to change the worker limit.

Next candidate: a query-scoped monotonically increasing shared certified score
floor. Once ANY worker has k distinct exact, live, filtered hits on the common
snapshot, its kth score is a safe lower bound for the GLOBAL kth score.
Publishing the maximum such certificate lets other workers prune below it
even before their local heaps fill. Keep equality for ID ties and retain final
merging. Readers may use stale lower floors safely; no statistical threshold,
query mixing or cross-version reuse. Publish at group boundaries to limit
contention; measure cache-line effects instead of assuming them away. Work
counts may then depend on scheduling while complete hits must remain identical.
The experiment runner must retain per-repeat count ranges rather than its
current deterministic-counter assertion. Do not materialize N-query scores
or silently switch the current exact API.

### Timing frame and honest partial verdict

Warm prepared-query embedded Rust, first32 queries at k100, identical between
arms/batch sizes. Query preparation, snapshot/open, census and reference checks
are outside the timer; lanes, all scoring, group buffers, heaps, joins, merges
and returned hit vectors are inside. One worker on CPU16; eight workers use
7/8/9/15/16/17/18/19 in their separate frame. Every timed cell has three
complete32-query passes, reporting wall ms/query ( batch throughput, not
single-request latency for batch>1 ). Require host AND every actual pinned
core idle>=85%, vmstat bi+bo<20,000 at both edges, a complete same-attempt
three-arm group and both opposite arm orders. No pooling partial cells.

The first bounded window has60 prospective cells,9 timed,4 edge-qualified,
ONE complete three-arm group, only in reverse order for batch1/worker1/All.
Its three32-query pass averages are:

| Arm | ms/query range | Cell median |
| --- | ---: | ---: |
| production packed12 | 168.79-170.81 | 170.53 |
| split-full, pruning off | 225.86-226.05 | 225.96 |
| split-pruned | 30.71-40.37 | 31.11 |

This is a provisional5.48x ratio of cell medians against packed12, not an
opposite-order-qualified speedup. The split layout/coarse kernel alone is
slower than production; disabling pruning is the necessary control. Reverse-
order evidence cannot be completed by an individually quiet cell in another
attempt. All remaining batch/filter/eight-worker cells lack a complete qualified
group. Background compilation/load also drives disk above the gate. A fresh
bounded retake tries eight preflights; none qualifies, so it launches NO extra
timings. No thresholds were loosened and no noisy throughput is promoted.

No production format is selected. Retake opposite orders on a quiet host;
prototype and measure shared certified cutoffs, add matched allocation guards,
extend queries/corpora and compare cold/served behavior and independent
whole-index/build/update costs before any migration or shipping change.
Artifacts: `.agents-workspace/tmp/scaled12-split-20261015/`
( SOURCE_STATE, TIMED_SOURCE, raw matched results, TIMING_SUMMARY,
TRAFFIC/TRAFFIC_SUMMARY, reproducible analyze.py, eight failed retake preflights,
final tests/lints, fault witnesses and the private combined fixture ).


## 2026-10-15 -- Shared certified Scaled12 cutoffs save fine work, but batch traffic stays high

Continued the persisted same-code high8+low4 study in a NEW private crate,
`.agents-workspace/tmp/scaled12-shared-20261015/`, preserving the frozen local-
cutoff baseline and its raw results. No production, upstream, pin, worker-cap
or shipping-format change. This is a private algorithmic experiment.

Construction: reopen the existing1,002,235-row EN/e5 D384 combined fixture
from `scaled12-split-20261015/db-1m`, with normal packed12 and HIGH/LOW bands,
common LIVE/ATTR5,32 shards and the same pinned model. Use the SAME first32
queries and exact production Scaled12 weights. Private upstream remains clean
44d44ee751a2dc5e65b47b7a83fe992900f484a4; public YESNO_REVISION stays9ed609f.
Rust1.98.1. SOURCE_STATE pins source/binary/model/query-prefix hashes and
inherits the document-input provenance of the unchanged persisted fixture.
Production scorer/binding hashes still match that construction. The combined
fixture contains both layouts and is still not a whole-index space comparison.

The new arm owns one per-query AtomicI64 floor for the duration of a search.
Only a worker with k DISTINCT exact, live, filtered hits on the SAME snapshot
may publish its local kth SCORE, with fetch_max. Those k witnesses establish
a lower bound on the global kth score even if the worker later replaces its
hits. A relaxed numeric atomic is sufficient: no dependent payload is published,
and a stale LOWER floor only causes extra work. Workers load once per42-row
group and publish only changed certificates. They refine if U>=max(local kth,
shared floor); a partial local heap may use another worker's certificate.
Equality survives for ID ties. Final merging may use partial local heaps:
no global top-k hit can lie below the certified floor, and all tied candidates
still receive exact scores. Floors are stack-bounded to the existing16-query
limit and never shared between calls/queries/snapshots. With one worker, shared
publication is disabled because the local heap already has its best certificate.
No new unsafe code was added; the earlier coarse-SDOT safety/property tests stay.

Validation: scratch workspace fmt check, strict all-target/all-feature Clippy
and4/4 tests pass. The independent scalar/coarse oracle remains; the reopened
real-store test forces Full/Local/Shared across one/eight workers, positive/
negative filters, repeated-code ties, k0/1/10/200, retained old/deleted/new
snapshots, overwrite/re-add and final reopen. A separate event-order oracle
checks1,024 schedules/settings against an independent global sort, with signed
scores, deliberately loose bounds, ID permutations, ties and k exceeding the
corpus. Two uniquely named fault packages prove that publishing a partial heap
and rejecting U==floor each fail BOTH a focused certificate assertion and the
independent global-sort observable. Faults are not injected into the good crate.

Full-corpus traffic verification has1,024 nontrivial complete ordered top100
query comparisons against exhaustive production, zero mismatches: batch1/8/16
All and batch1/1-in8 filter, one/eight workers,32 queries per pass; local arm
once and shared arm three times. Another256 production self-comparisons are
not counted as evidence. Shared work varies with scheduling, so ALL three
counter sets are retained; exact hit equality is never relaxed. Single-worker
shared counts match local counts exactly. At eight workers:

| Batch/filter | Local fine scores/query | Shared fine scores/query, three-pass range | Local lower chunks requested | Shared lower chunks requested |
| --- | ---: | ---: | ---: | ---: |
| 1/All | 13,595 | 5,032-5,501 | 26.83% | 14.56-14.94% |
| 8/All | 13,595 | 5,749-6,573 | 78.74% | 65.24-68.24% |
| 16/All | 13,595 | 7,285-8,345 | 92.48% | 84.98-87.98% |
| 1/1-in8 | 8,876 | 3,417-4,048 | 24.48% | 11.88-13.23% |

Each fine count is an arithmetic mean over32 queries, NOT a candidate median.
Lower fractions count successful native8192B LOW-wordimage requests against
an unpruned split pass; batches request the UNION per tile. HIGH still scans
all admitted rows, including after a stronger floor. Consequently the2.47-2.70x
single-query fine-call reduction saves only5.24-5.41% of ALL requested FWD
wordimage bytes against local pruning. Batch16 saves only1.54-2.56%. Neither
metric measures physical disk/cache traffic, CRC, metadata, LIVE/ATTR or IPC.
This narrows the next bottleneck: stronger cutoffs help, but another reduction
of fine calls alone will not remove the coarse scan or batch chunk unions.
The shared max-of-local-kth certificate is also weaker than a merged global
kth; that distinction is a possible follow-up, not a measured improvement.

No new timing is reported. Eight bounded preflights on the actual eight-core
affinity all fail: host idle45-56%, worst pinned core0% idle in all eight
samples ( corrected the draft range against the raw samples ). Disk alone
is quiet. No matched timing launches, no threshold is loosened and no numbers
are pooled with the older provisional single-worker group. The prepared runner
requires three32-query repetitions, complete same-attempt packed/local/shared
arm groups and both opposite orders, with host/every pinned core idle>=85%
and vmstat bi+bo<20,000 at both edges. It records scheduler-dependent work per
repetition instead of asserting equal work. No root release gate was rerun:
this increment changes only private research and agent docs, not shipping Rust.

Artifacts: SOURCE_STATE, SABOTAGE, fmt/Clippy/test logs, both calibrated fault
logs, TRAFFIC/TRAFFIC_SUMMARY, failed RETAKE_PREFLIGHT, TIMING_SUMMARY and the
reproducible analyze.py/run.py/verify-traffic.py. Next: qualified timings and
allocation guards; assess reducing coarse work rather than treating fine-call
savings as speed. More queries/corpora and independent space/build/update,
cold and served checks remain prerequisites for any production format change.


## 2026-10-15 -- A merged global Scaled12 certificate restores strong batch pruning

Continued the high8+low4 study with an additional private arm in
`.agents-workspace/tmp/scaled12-global-20261015/`. The new global cutoff merges
exact hits from every worker, rather than taking the max of their local kth
scores. Partial local heaps can therefore combine into a full global certificate.
This improves pruning markedly at batch16. Runtime benefit over max-of-local
certification is NOT established; no production format or scorer was changed.

Same construction as the preceding persisted study: existing reopened
1,002,235-row EN/e5 D384 fixture, same first32 source queries, model and integer
weights, k100,32 shards, common pinned LIVE/ATTR5 and both stored layouts.
All-band/control writes were atomic during the earlier construction; no corpus
is re-encoded for this increment. Source/model/query-prefix/dependency hashes
are in SOURCE_STATE. Private upstream remains clean44d44ee751a2dc5e65b47b7a83fe992900f484a4;
public YESNO_REVISION remains9ed609f. Final tests/build use Rust1.98.1 and a
lockfile identical to the frozen shared study except for the private package
name ( arrow-buffer59.3.0 ). An initial exploratory test resolved59.3.1;
that resolution was saved separately and discarded BEFORE full-corpus work.
The actual linked scorer hash matches both the frozen source and current tree.

Algorithm: each query has one O(k) heap behind a mutex and a numeric AtomicI64
floor. A worker submits NEW exact hits from its42-row group after the LOW
container borrow has ended; it never resends its local heap. It reuses the
existing group score buffer and a fixed42-entry query-bit mask, without a hit
Vec or corpus-sized materialization. The global heap defensively rejects repeat
IDs, because duplicate witnesses would falsely certify k results. It publishes
only after containing k distinct exact, live, filtered hits on the same
snapshot. The score floor is monotone and loaded once per worker/query/group;
relaxed atomics publish no dependent payload. Equality stays eligible for ID
ties, stale lower floors only add work, and final merging of local heaps stays
unchanged. Only heap operations run under the lock, with no I/O or borrowed
Container. One-worker mode uses its existing local certificate, with no global
heap. No worker cap, key sharding, query semantics or unsafe block changed.

Validation: private workspace fmt check, strict all-target/all-feature Clippy
and5/5 tests pass. The reopened store test now forces Full/Local/Shared/Merged
across one/eight workers, k0/1/10/200, positive/negative filters, repeated-code
ties, retained old/deleted/new snapshots, overwrite/re-add and final reopen.
The event-order oracle checks BOTH shared and merged certification against an
independent global sort over2,048 seed/k/order/mechanism settings, with signed
scores, loose bounds, permuted IDs, ties and k exceeding the input size. A
focused test combines partial workers, resubmits duplicate witnesses and tests
tie admission/monotonicity. Separate, uniquely named fault packages prove:
removing duplicate rejection publishes90 from only two distinct witnesses at
k3 and fails that assertion; rejecting U==floor fails focused checks and the
independent full ordered-hit oracle. The good source is never sabotaged.

Full-corpus verification:1,536 nontrivial complete ordered top100 query
comparisons against exhaustive production, zero mismatches. Batch1/8/16 All
and batch1/1-in8 filter, one/eight workers,32 source queries; BOTH shared and
merged arms get three scheduler-dependent passes. Another256 production
self-comparisons are excluded from this count. All three raw counter sets
survive, with admitted query-row pairs == fine+pruned and merged submissions
== fine calls at eight workers. Single-worker shared/merged counts are identical.
Eight-worker arithmetic means over32 queries, ranges across three passes:

| Batch/filter | Max-of-local fine scores/query | Merged-global fine scores/query | Max-of-local LOW chunks | Merged-global LOW chunks |
| --- | ---: | ---: | ---: | ---: |
| 1/All | 7,707-8,106 | 2,397-2,418 | 20.75-21.67% | 6.00-6.02% |
| 8/All | 9,584-10,815 | 2,465-2,488 | 72.20-73.67% | 28.01-28.08% |
| 16/All | 8,816-11,940 | 2,531-2,571 | 87.50-90.11% | 42.80-42.88% |
| 1/1-in8 | 5,548-5,577 | 1,750-1,761 | 18.33-18.44% | 5.65-5.69% |

These are the SAME-frame controls from THIS binary, not the previous shared
study's scheduling outcomes. Fine-call counts are not unique queries or latency.
LOW fractions are successful native8192B wordimage requests over an unpruned
split pass; batches read the union per query tile. At batch16, total HIGH+LOW
wordimages fall from95.84-96.70% of an unpruned pass to80.93-80.96%, a
15.52-16.31% savings envelope against shared certification. This counts neither
physical disk/cache traffic nor metadata/CRC/LIVE/ATTR/IPC. HIGH still scans
all admitted rows, so the coarse scan remains O(N). Global submission makes
about1,434-1,441 mutex calls/query at batch16; these are call counts, not
measured lock wait or contention time. No causal latency attribution follows.

A separately named allocation-probe package imports the EXISTING counting
allocator, with no new unsafe code. A dedicated single-test binary prevents
other fixture setup from contaminating the process-wide counter. Preallocate
the k-heaps and start/warm workers before counting; park threads until counting
begins and keep them alive until it ends. At queries1/16, workers1/8 and
8/96 submitted groups, all EIGHT cells count ZERO allocations during global
submission. The zero bound is derived from preallocated heaps and borrowed
iterators, not raised to fit observations. A separate fault adds one Vec per
submit and fails at8 against0 in the first8-group cell while leaving score
semantics unchanged. Probe fmt/strict Clippy/1 test pass. This guards ONLY the
new global-certificate submission path: initial O(k*queries) allocation,
query/thread setup and yesno's existing per-container allocations are excluded.
A passing zero here is not a whole-search allocation guarantee; matched full-
path growth guards remain before promotion.

Timing remains provisional. The runner preserves the same prepared-query Rust
surface: snapshot/open/query preparation/reference outside; stream opens,
coarse/fine scoring, certification locks/heaps, workers/merging/output inside.
Require three complete32-query repetitions, host AND every actual pinned core
idle>=85%, vmstat bi+bo<20,000 at BOTH edges, complete SAME-attempt three-arm
groups and BOTH opposite arm orders. Original fixed CPUs7/8/9/15/16/17/18/19.
Eight preflights produce one quiet sample; a two-case bounded window and one
batch16 retake produce36 prospective cells,14 timed and10 edge-qualified.
There is ONLY ONE complete qualified group, reverse order for batch1/eight
workers in the first window:

| Arm | Three32-query pass averages, ms/query | Cell median |
| --- | --- | ---: |
| production packed12 | 27.6278 / 27.3165 / 27.7158 | 27.6278 |
| shared max-of-local | 14.6118 / 13.8641 / 14.1236 | 14.1236 |
| merged global | 14.0658 / 13.7651 / 13.5315 | 13.7651 |

This is a provisional2.6% improvement over shared certification and2.01x ratio
against packed12 in ONE order, not a qualified speedup. Batch16 has NO complete
qualified group; individually quiet cells are not pooled across attempts or
windows. A third, explicitly separate frame tries selecting eight idle fast
cores once from the ten3900MHz cores, keeping that mask fixed for all arms
and applying the same both-edge gate. All FOUR selection preflights fail on
CPU or disk, so no selected-affinity timing launches. All raw gates survive;
no threshold, worker budget or opposite-order requirement is weakened.

No production/upstream source or public pin changes, and no root release gate
rerun is claimed for this research/docs-only increment. Artifacts: SOURCE_STATE,
SABOTAGE, private gate/fault logs, TRAFFIC/TRAFFIC_SUMMARY, TIMING_SUMMARY,
both timing windows, selected-core preflight failures, reproducible drivers
and the independent allocation-probe/fault. Next: obtain opposite-order batch
and single-query timings, attribute lock cost and check full-path allocation
growth. The global certificate now restores nearly single-worker refinement
counts at eight workers; reducing the unavoidable coarse scan, more queries/
corpora, independent layout space/build/update and cold/served checks remain
before selecting a shipping format. No HNSW comparison was rerun here.


## 2026-10-15 -- Exact prefix-norm bounds stop too late to establish a coarse-scan win

Continued the private persisted Scaled12 high8+low4 work with a conservative
coordinate-prefix bound, in `.agents-workspace/tmp/scaled12-prefix-bound-20261015/`.
The bound is exact and cuts high-byte score-coordinate products, but the plain
uncentered form offers limited savings and adds norm calculation, vector
reductions and nearly five bound checks per query-row. No latency result
qualified, no format is selected, and no production/upstream source changed.

Construction: reopen the SAME1,002,235-row EN/e5 D384 fixture with packed12,
HIGH/LOW bands and common LIVE/ATTR5. Same stored codes/model and production
integer query weights, k100,32 shards. No document vectors are reloaded or
re-encoded; the existing bands remain untouched. Use first32 queries for
batch16 All, first4 for batch1 All and first16 for batch16/1-in8. Every arm
within each shape sees the identical subset. One/eight workers for All and
eight for the full-corpus filter arm; force every filter at both worker counts
in the reopened small-store regression. Private clean upstream remains
44d44ee751a2dc5e65b47b7a83fe992900f484a4, published pin stays9ed609f.
Rust1.98.1 and the prior global-study lockfile with only the private package
name changed ( arrow-buffer59.3.0 ). SOURCE_STATE pins source/binary/query/
model/dependency hashes and inherits the unchanged fixture's document provenance.

Proof: x_i=16*h_i+l_i with h_i=floor(x_i/16),0<=l_i<=15. After a coordinate
prefix, let p=sum_prefix(w*h), W2=sum_tail(w*w), H2=sum_tail(h*h), and
E=15*sum_positive(w) over ALL coordinates. A row that reaches threshold T must
have integer tail dot t >= z=ceil((T-E-16*p)/16). When this margin is positive,
Cauchy-Schwarz gives t*t<=W2*H2. Therefore reject only when z*z>W2*H2.
Equality stays eligible for external-ID ties. Negative/zero margins cannot
reject. All squared products are checked u128; an unrepresentable product
makes the test decline to prune. No floating square root or rounded-down norm
is involved. The threshold is the existing exact local/merged-global certificate
on one snapshot, never the future kth score.

Implementation: prepare64- or128-coordinate query segments and suffix squared
weight norms once per search. Reuse the EXISTING exact coarse SIMD scorer on
each segment; no new unsafe block. Per admitted row, compute all high-byte
suffix squared norms once into a seven-u64 stack buffer, shared by queries in
the tile. This reads ALL high bytes even when a query later exits early. The
only saved work is score-coordinate evaluation, not native HIGH chunk reading.
No new per-row heap allocation or stored norm metadata is introduced; query
segment preparation allocates outside the row loop and is inside any timing.
The segmented-no-early control calculates those same row norms and evaluates
all coordinate segments, while preserving the existing high8/low4 refinement
and merged global cutoff. It isolates segmentation/norm overhead from pruning.

Validation: scratch workspace fmt check, strict all-target/all-feature Clippy
and7/7 tests pass. New tests check the exact squared-bound equality witness,
overflow fallback, full scalar-dot equivalence and norm coverage on24 signed
row/weight constructions with both segment widths and thresholds around the
full high-byte upper bound. The reopened mutation/snapshot/filter/tie test
forces ALL eight arms, including the two early and two segmented controls.
A uniquely named fault using >= instead of > rejects an attainable equal
score and fails the focused witness. A second fault zeroes tail norms and
fails the independent norm/bound checks AND the reopened complete ordered
hit oracle ( equal-score winning IDs are lost ). Fault packages are separate
from the good source; inherited scalar/SIMD and certificate oracles remain.

Full-corpus work probe:632 nontrivial complete ordered top100 query comparisons
against exhaustive production, zero mismatches; another88 control self-checks
excluded. This is88 query-shape instances times five non-production arms,
plus two extra repetitions of the three main arms for batch16/eight-worker
All. The shape count was corrected against WORK.json before reporting. The five arms are global full-dot, segmented64, early64, segmented128 and
early128. All three scheduler-dependent repeats survive. At one worker,
ALL arms have IDENTICAL admitted/fine/pruned counts AND HIGH/LOW chunk-request
counts to the full-dot control, separately asserted. Thus coordinate pruning
neither changes the fine candidate sequence nor buys extra FWD I/O avoidance.
At eight workers, fine calls vary with schedule, but complete results may not.

| Shape/query subset | Early64 score-coordinate products saved | Early128 saved | Extra row-norm squares relative to full score-coordinate count |
| --- | ---: | ---: | ---: |
| batch16/worker1/All, first32 | 17.24% | 5.09% | 6.25% |
| batch16/workers8/All, first32, three repeats | 17.21-17.22% | 5.06-5.09% | 6.25% |
| batch1/worker1/All, first4 | 16.09% | 3.05% | 100% |
| batch1/workers8/All, first4 | 15.91% | 2.91% | 100% |
| batch16/workers8/1-in8, first16 | 10.94% | 0.74% | 6.25% |

The denominator is384*(admitted query-row pairs). Score-coordinate products
count exact weight*high-byte terms, NOT SIMD instructions or weight-limb MACs;
norm squares are different scalar operations. Adding these counts is only
bookkeeping, not a cycle model. Early64 additionally makes4.847-4.848 squared
bound checks/query-row at batch16/eight-worker All, plus segment dot reductions.
Early128 makes exactly two. Its roughly5% score-coordinate savings are already
smaller than the6.25% additional norm-coordinate count before bound overhead.
At batch1 the norm pass touches another full384 coordinates per row, with no
tile amortization. Persisting norms might remove that pass but would add index
bytes/update obligations; no such layout has been built or benchmarked here.
These uncentered bounds do not offer the large coarse-work reduction sought.

A matched timing driver is prepared for global full-dot / segmented64 /
early64, batch16/eight workers, same first32 queries. It includes query segment
preparation, suffix-weight norms, row norms, all bounds/reductions, streams,
certification locks, fine scores, heaps and final output in the timer; snapshot/
query preparation/reference/open are outside. Same original eight-core affinity,
three complete32-query repetitions, complete same-attempt three-arm groups in
BOTH opposite orders and host/every pinned core idle>=85%, vmstat bi+bo<20,000
at BOTH edges. All EIGHT preflights fail: host idle87-89%, disk205,316-289,352
blocks/s. The driver launches NO timing cells. No noisy result or projected
speedup is reported; no benchmark gate requirement is weakened.

The next algebraic candidate is a query-independent INTEGER center a_i for
high-byte codes: h=a+r. The remaining dot is then sum_tail(w*a) + w_tail*r_tail,
so the same squared test can use the exact residual norm and a prepared anchor
dot. A good center may shrink residual energy; any integer center is safe if
the matching residual norm is used. This is a hypothesis, not an implemented
or measured improvement. Block/cluster bounds that can skip entire HIGH
chunks may matter more than another within-row arithmetic shortcut.

No production/upstream edit, public pin move, format migration or new root
release-gate verdict. Artifacts: SOURCE_STATE, SABOTAGE, seven-test/fmt/Clippy
logs, two calibrated fault logs, WORK/WORK_SUMMARY, failed RETAKE_PREFLIGHT,
TIMING_SUMMARY and reproducible verify-work.py/analyze.py/run.py/retake.py.
The prior global heap's isolated zero-submit-allocation guard is unchanged;
this increment does not claim a full-path allocation budget for segmentation.


## 2026-10-15 -- Global integer centering and one-axis projection do not improve Scaled12 pruning enough

Continued the exact high8+low4 coarse-scan study with TWO separate private
crates: `.agents-workspace/tmp/scaled12-centered-bound-20261015/` and `.agents-workspace/tmp/scaled12-projected-bound-20261015/`
under `.agents-workspace/tmp/`. Both are exact; neither merits production or
format work on the arithmetic evidence. Translation makes bounds looser despite
removing most aggregate norm energy. Proper orthogonal projection repairs that
problem but adds only about0.17 percentage points of coordinate pruning in the
deterministic comparison. No timing or runtime-regression claim is made.

Frame: SAME reopened1,002,235-row EN/e5 D384 stored-code fixture,32 shards,
integer Scaled12 weights/model, k100 and common LIVE/ATTR5. Same public pin9ed609f,
private clean upstream44d44ee751a2dc5e65b47b7a83fe992900f484a4 and Rust1.98.1.
Both final lockfiles match the preceding prefix study except the private
package name ( arrow-buffer59.3.0 ). No document floats are loaded or re-encoded
and no stored code/band is rewritten. SOURCE_STATE files pin the actual source,
binary, model/query-prefix hashes, dependency lock and analysis drivers. Existing
production scorer/binding hashes remain unchanged. All findings here concern
integer stored-code geometry, without a new float-recall or HNSW comparison.

Fit a query-independent integer center a_i from ALL live high8 bytes h_i in
one held-lane scan of the immutable dense fixture. The center is the nearest
integer coordinate mean, with halfway cases away from zero. No query, qrel or
source float participates. Record row count, snapshot version, model ID, center
and exact integer energies in center.json. Center coordinates range-69..57.
The ratio sum(h-a)^2 / sum(h^2) over all rows/coordinates is0.30428639945:
69.57% less aggregate residual norm energy. Scores remain the original integer
code dot products; this energy statistic alone says nothing about ranking.

First formulation, integer translation: h=a+r. For each remaining coordinate
suffix, the high-byte dot is w.a + w.r and the upper bound is
w.a + sqrt((w.w)*(r.r)). Use the preceding squared integer inequality with
the prepared suffix anchor dot added to the accumulated score; exact scoring
still consumes original high bytes. Norms use the SAME a as the anchor dot.
Checked anchor-sum/score arithmetic or squared-product overflow declines that
pruning test. Smaller row residual energy does not imply a smaller bound:
the known anchor term and the remaining query direction still matter.

The deterministic one-worker/batch16 first32-query results are:

| Bound |64-coordinate score products saved|128-coordinate score products saved|
| --- | ---: | ---: |
| ordinary uncentered suffix norm |17.24283%|5.09223%|
| translated integer center |5.69463%|0.00109%|
| orthogonal projection below |17.41256%|5.29810%|

Translation is therefore not adopted. It adds per-row centering subtraction
and a norm pass but rejects later than the ordinary norm on this corpus.
The whole center fit does not alter any document code or its exact score.

Second formulation, exact one-axis projection: decompose BOTH query and row
along a. For a coordinate suffix define A=a.a, C=w.a, B=h.a, W=w.w, H=h.h.
For A>0, the tail dot t satisfies
A*t <= C*B + sqrt((A*W-C*C)*(A*H-B*B)). For required INTEGER tail score
z=ceil((T-E-prefix16)/16), reject only when M=A*z-C*B>0 and
M*M > (A*W-C*C)*(A*H-B*B). E remains the original low4 upper contribution
15*sum_positive(w), and T is a live exact local/merged-global certificate.
Signed ceil handles negative score thresholds; strict > preserves ID ties.
Query suffix coefficients are prepared once. Row suffix H and B are exact
integer stack arrays, shared across a query tile. Zero axis, checked-product
or difference overflow declines the projected test. The ordinary Cauchy test
remains as a fallback at each coordinate checkpoint, so projection cannot
weaken it at a fixed threshold. There is also a projected test BEFORE scoring
any high coordinate. No floating square root or new unsafe code is introduced.

Each crate passes its private workspace fmt check, strict all-target/all-
feature Clippy and10/10 tests. In addition to inherited scalar/SIMD and
certificate oracles, translation covers arbitrary signed anchors, an attainable
equal score and overflowed anchor contributions. Projection covers signed
full scalar dots, zero axes, overflow, initial-coordinate exclusion and a
NONZERO squared-bound equality witness. The reopened small-store test forces
all ELEVEN modes in each crate across one/eight workers, positive/negative
filters, k0/1/10/200, repeated-code ties, retained old/deleted/new snapshots,
overwrite/re-add and final reopen. Uniquely named fault packages calibrate:

- Translation: omitting the anchor correction loses an attainable equal
  score; using the uncentered norm fails the centered norm/bound witnesses.
- Projection: omitting C*B fails the nonzero equality witness; zeroing the
  perpendicular variance fails scalar-bound witnesses AND the reopened full
  ordered-hit oracle, which loses equal-score winning IDs.

Full-corpus verification is784 nontrivial complete ordered top100 comparisons
PER crate, zero mismatches, plus88 control self-checks per crate excluded from
that count. Construction:88 query-shape instances times SIX non-production
arms, plus two extra repetitions of FOUR core arms over32 queries, giving
528+256=784. Batch16 All uses first32 queries at one/eight workers; batch1
All first4 at one/eight workers; batch16/1-in8 first16 at eight workers. Every
arm of a shape sees the same subset. Three scheduler-dependent main-arm passes
are retained at batch16/eight workers. At one worker, all admitted/fine/pruned
counts AND HIGH/LOW chunk requests equal the full-dot control exactly. These
bounds save score arithmetic, with no candidate, ranking or FWD-request change.
At eight workers, complete hits are invariant while fine work follows scheduling.

At batch16/eight-worker All, translated64 saves5.668-5.679% of score-coordinate
products against an ordinary64 arm saving17.205-17.227%. Projected64 saves
17.389-17.404% against its OWN ordinary64 arm's17.204-17.241%; projected128
saves5.272-5.357%. The one-worker table is the cleaner causal comparison since
its threshold/admission sequence is IDENTICAL across arms. Projection's
incremental0.16973 percentage points at64 comes with another FULL row-axis dot
pass,6.25% of the baseline score-coordinate count at batch16, on top of the
norm pass's6.25%. Operation types have different SIMD/scalar costs: these
counts are not a cycle estimate. At batch1, each geometry pass is a full384
operations per admitted row with no tile amortization. Geometry still touches
ALL high bytes and uses only bounded stack scratch; query coefficient vectors
allocate during preparation. No full-path allocation budget is claimed.

A useful negative format result can be DERIVED from the existing checkpoint
counters without another instrument: projected128 has at most THREE events
per query-row ( initial, post128, post256 ). In ALL seven recorded projected128
passes the total is EXACTLY three times the admitted query-row count. Therefore
ZERO rows exit at the initial or post128 test in those observed passes; exits
occur only after256 coordinates. A hypothetical metadata-only initial filter
using this same global axis would exclude no rows in these passes. This does
not prove the statement for other data, regions, queries or stronger seeds.
INITIAL_EXCLUSION.json records the inference and its scope. No geometry plane
is persisted on the strength of an aggregate energy decrease.

Timing was NOT attempted for these two low-priority formulations; no quiet-
host verdict from the older prefix binary is transferred here, and no speed
or runtime-regression claim is made. This increment changes only private
research and agent docs; no new root release-gate verdict or upstream pin move.
Artifacts in EACH root: frozen SOURCE_STATE, SABOTAGE, ten-test/fmt/Clippy
logs, calibrated fault logs, WORK/WORK_SUMMARY, center.json and reproducible
analysis/work drivers; center construction source/log in the translated root.
The original progressive and global-cutoff prototypes remain unchanged.

Next direction: measure exact bounds for DISTINCT regions/clusters, with
integer centers/radii or other conservative summaries, and report admitted
rows AND native HIGH prefixes before changing a format. A single corpus-wide
norm/mean direction carries too little separating information in this frame.
Require exact stored-code top-k and tie equivalence, snapshot/update-safe
metadata, and a small feasibility probe before building another storage path.
This is queued, not a measured benefit or an ANN omission.

Artifact references in the entry above were expanded to complete scratch paths
after the citation check interpreted bare hyphenated basenames as backlog slugs.
The recorded findings and counts are unchanged.


## 2026-10-15 -- Region bounds reject too little; a bounded coarse frontier reduces exact fine work

Tested two distinct directions on the SAME immutable reopened1,002,235-row EN/e5
D384 Scaled12 high8+low4 fixture, first32 harness-prepared queries, k10/100 and
All/ATTR5/Not(ATTR5). Public pin stays9ed609f; actual research dependency is the
private clean44d44ee751a2dc5e65b47b7a83fe992900f484a4 with Rust1.98.1 and locked
Arrow59.3.0. No production or upstream source changed. The region pilot rejects
these particular group geometries. A bounded coarse frontier is now a working
private persisted-store prototype with fewer fine scores and LOW requests;
latency, full-path allocation and independent format qualification remain open.

Region construction ( `.agents-workspace/tmp/scaled12-region-20261015/` ):
the earlier A1 assignments belong to a DIFFERENT source-vector hash and were not
reused. Export signed12 codes from one held packed12 lane on the current fixture,
plus integer prepared weights and96 complete production top100 lists on the SAME
snapshot. No source document floats, old memberships or qrels participate. The
final lint-clean exporter reproduces codes and JSON byte-for-byte. Code-export
SHA2565166a10764dd5343f6f3abeac5744eaed2a1bb6821f4e707423a94f18697dec2;
model/query/source-prefix hashes and actual source/binary/lock are in SOURCE_STATE.

Train hierarchical2-means on16,384 sampled high-code rows, seed20261015, six
iterations/node, retain64/256/1024 leaves. Add four radius-ranked strata/leaf and
an independent balanced1024-leaf control ( seed20261016, at most512 fit rows per
node, six iterations, full-member projection median with source-ID tie-break ).
Balanced leaves contain978-979 rows. Also test native21-row HIGH chunks. Floating
arithmetic ONLY chooses membership; refit integer coordinate means, maximum
squared radii and coordinate extrema using EVERY assigned stored high code.
Every membership is covered, including outliers. No statistical radius is used.

For h=a+r, group upper bound is16*(w.a+ceil(sqrt((w.w)*max(r.r))))
+15*sum(positive w); box upper is16*sum(w_i*(max h_i if w_i>=0 else min h_i))
+the SAME low-bit allowance. Intersect bounds by taking their minimum. Python
integers protect products/root calculations; actual i64 vector-dot magnitudes
are checked. Supply the TRUE filtered kth score as an explicitly ORACLE diagnostic
cutoff, preserve U==cutoff. This is more favorable than a live certified cutoff,
so negligible admission savings here rule out these particular layouts before
building metadata storage. It is not a theorem about every possible clustering.

All32 queries x3 filters x2 k x6 shapes x3 bounds retain the exact endpoints:
3,456 retention cells. Independently compare96 COMPLETE ordered production
lists, and check576 whole-region maximum arrays ( 5,126,304 nonempty region/bound
comparisons ). At All/top100, best radial layout excludes at most460/1,002,235
rows ( 0.04590% ); balanced1024 and physical21 exclude ZERO. Over ALL tested cells,
the largest excluded fraction is0.05029% at Tag/top10. EVERY eligible native HIGH
prefix remains requested in EVERY cell. Consequently any union of those queries
also retains every prefix. Even hypothetical perfect repacking cannot remove
more than the negligible admitted-row fraction; no cluster-order speed claim.
Private Rust fmt/strict workspace Clippy/1 test and6 Python arithmetic tests pass;
understated-radius and missing-anchor fault variants fail. Flooring the square
root was explicitly rejected as a sabotage: integer-dot bounds remain sound with
that tighter rounding. No region timings were attempted.

Bounded-frontier construction: `.agents-workspace/tmp/scaled12-frontier-20261015/`
and `.agents-workspace/tmp/scaled12-frontier-frozen-20261015/` first checked counters
using one query's O(N) diagnostic score vectors at a time. Sweep budgets
M=k*{1,2,4,8,16,32}. These DIAGNOSTIC vectors are not the memory model of the Rust
implementation. First retain highest coarse C=16*w.h, score the first k retained
rows exactly to obtain a real certified floor, then refine remaining retained rows
with C+low_allowance>=floor. Track the largest discarded coarse upper bound.
Finish only if it is STRICTLY below the final exact kth score; otherwise do the
ordinary high8+low4 scan with that certified floor. Equality must fall back so a
discarded smaller external ID can still win. No true/oracle kth score decides
admission here. Missing fallback makes this approximate and is not allowed.

The fixed-cutoff variant freezes each fine phase's certified floor instead of
updating it per row. It admits306.75 versus300.406 fine rows/query at All/top100,
but needs no shared scoring heap/cutoff inside that phase. Both pilots pass1,152
complete ordered top-k checks each and4 tests; missing-fallback and equality-loss
faults fail. Budget8k has zero fallbacks over192 query/filter/k cells in this SMALL
query sample;4k falls back21 times. This is calibration, not a universal8k theorem.
A larger corpus/query set can require fallback, which remains exact.

Materialized the fixed-cutoff path in
`.agents-workspace/tmp/scaled12-frontier-store-20261015/` with the REAL held HIGH/LOW
lanes. Per-worker coarse heaps retain M+1 rows; merging their disjoint windows
recovers the global top M+1 and the largest discarded score. Only bounded heaps,
ranked candidates, exact hits and fine tasks are retained: O(workers*queries*M),
not N*queries. Each of two fine passes sorts tasks by native LOW prefix and holds
one cursor, borrowing a prefix once across query lanes. This FIRST prototype
parallelizes the HIGH pass only; grouped fine passes are still serial. Fallback
uses the existing ordinary scan and deduplicates seed IDs when merging results.
No source-code format, deployment or worker-cap policy changed.

Actual persisted-store results:416 COMPLETE ordered top100 comparisons TOTAL:
384 across32 queries, batches1/16, workers1/8 and all three filters, plus32
forced-fallback comparisons, all exact. These reuse32 source queries, not416
unique queries. Budget8k
has no fallback; budget k really falls back for ALL32 unfiltered queries. Fine/HIGH/
LOW counts are identical between one and eight coarse workers for every tested
batch/filter. Batch16 All across32 queries:9,816 fine scores ( 306.75/query ),
95,452 HIGH requests and9,147 LOW requests, exactly matching the fixed-counter
pilot. Earlier merged-global runs on the SAME fixture/queries at eight workers
made80,995-82,280 fine scores and20,425-20,463 LOW requests with the SAME95,452
HIGH requests. This is87.88-88.07% fewer fine scores,55.22-55.30% fewer LOW requests,
and9.73-9.76% fewer total HIGH+LOW wordimage requests. These are counted logical
requests, not actual filesystem bytes or a latency ratio; earlier scheduling and
current serial fine phases differ. The current path does not use the global
certificate mutex during fine scoring. Heap maintenance/phase costs are untimed.

Private Rust fmt, strict workspace/all-target/all-feature Clippy and7 tests pass.
The existing reopened hole/filter/delete/re-add/old-snapshot oracle now also forces
frontier factors1/8 and workers1/8. A new persisted equal-coarse/low-only winner
forces fallback; an attainable discarded tie requires recovering smaller ID0.
Two UNIQUE-package faults fail on the returned IDs: removing fallback returns0
instead of99; allowing discarded U==cutoff to certify returns1 instead of0.
No new unsafe implementation; the inherited exact SIMD coarse scorer and its
independent signed/limb/length tests remain unchanged. Rebuilding after final
test-only changes gives a release binary byte-identical to the full-corpus-tested
one. This is a PRIVATE-crate verdict, not a fresh whole-haiiie release gate or a
whole-search allocation guarantee.

Timing remains unresolved. After the region probe, a separately framed preflight
for the unchanged original global-cutoff binary sampled29% host idle,0% worst
pinned-core idle and32 disk blocks/s on cores7,8,9,15,16,17,18,19. It failed;
no timing launched. Frontier elapsed fields are deliberately discarded. Next:
parallelize grouped fine tasks with a fixed certified floor and deterministic
merging; add a whole-path allocation/differential guard; run matched opposite-order
quiet timing against packed12 and merged cutoffs, including forced fallback.
Extend queries/corpora and independent standalone storage/build/update/cold/served
frames before choosing a production format. Stop prioritizing these region bounds.

Count clarification: the new entry's comparison sentence was corrected in place
to state416 total =384 nominal +32 forced-fallback checks.


## 2026-10-15 -- Parallel frontier fine passes preserve exactness; allocations bounded against reads, speed still provisional

Continued the bounded coarse-frontier8+4 prototype in a NEW private crate,
`.agents-workspace/tmp/scaled12-frontier-parallel-20261015/`, preserving the serial
fine prototype and its artifacts. Same reopened1,002,235-row EN/e5 D384 fixture,
first32 prepared queries, model, LIVE/ATTR, k100, private clean upstream
44d44ee751a2dc5e65b47b7a83fe992900f484a4, locked Arrow59.3.0 and Rust1.98.1.
Shipping scorer/binding hashes and public pin9ed609f are unchanged. No production
or upstream code was edited. This entry is a private experiment verdict, not a
new whole-haiiie release gate or a production-format decision.

Fine passes now sort bounded candidate tasks by ID and partition only between
WHOLE native42-row LOW prefixes. Quantile cuts advance past the current prefix;
keep O(workers) cuts, not one allocation per prefix. Each worker opens one held
LOW cursor restricted to its first/last task prefix, borrows a prefix once for
all query lanes there, and scores into empty query-local k-heaps. After joining,
merge partial top-ks into the phase's exact heaps. Seed and subsequent task IDs
are disjoint; worker ranges are disjoint. No shared scoring heap/mutex or mutable
cutoff is used inside a fine phase. Phase barriers preserve the original exact
seed-floor certificate and STRICT discarded-upper test; equality still triggers
the retained ordinary-scan fallback. That fallback remains serial in this pilot.
Local heaps and results add O(workers*queries*k) storage to the already bounded
O(workers*queries*M) coarse frontier; no N*queries matrix is introduced.

The actual launched fine-worker count is returned and recorded for EACH phase.
On all three filters at batch16/workers8, both32-query tiles use eight workers in
both fine phases ( sum16 workers/phase across the two calls ). A single-prefix
task set legitimately uses only one worker. A boundary-biased range property
checks complete task coverage and unique prefix ownership for lengths0..299,
workers1/2/3/8 and repeated-prefix spans1/2/9/42/200. Deleting a worker's merge
breaks the reopened full-hit oracle; splitting a prefix breaks the ownership
property. Both calibrated fault packages are distinct to avoid target-cache
collisions. The original low-only winner/discarded-tie fallback, sparse holes,
filters, overwrite/delete/re-add and old-snapshot properties remain green.

Full-corpus counter verdict:416 complete ordered top100 comparisons TOTAL,
including32 forced-fallback comparisons, over the SAME32 source queries and
batch1/16, workers1/8, All/Tag/Not filters. No mismatches. Excluding achieved-worker
fields, EVERY counted field agrees between one/eight workers. Batch16 All still
makes9,816 fine scores,95,452 HIGH and9,147 LOW requests across32 queries, exactly
the serial fine prototype's counts. The8k budget takes no fallback on this sample;
budget k really falls back on all32 unfiltered queries. Do not generalize this
sample into a universal candidate cap. Private fmt/strict workspace-all-target-
all-feature Clippy/8 tests pass; the coarse SIMD implementation and its independent
signed/limb/length oracle are unchanged. No new unsafe implementation.

Allocation construction: one dedicated single-test binary under
`.agents-workspace/tmp/scaled12-frontier-parallel-20261015/allocation-probe/` uses
the EXISTING process-wide Counting allocator, with its lock held across setup,
and compiles the same runtime body as the prototype ( apart from comments and
test wiring ). Count complete search versus matched HIGH/LIVE/LOW reads on
reopened fixtures at D384, k4, M32, queries1/16, workers1/8,8->96 occupied HIGH
prefixes, twice for each cell. Six codes occupy each42-row group; pseudo-random
unused coordinates force Bitmap HIGH and LOW containers, while zero unused
coordinates produce verified Array/Run controls. Census owners are dropped before
counting. Query weights have only coordinate0 nonzero, so a separate algebraic
oracle requires complete top4 scores/IDs and a unique late winner. Warmup/setup
are outside counting. The whole-search count includes kernels, candidate heaps,
task construction, thread setup, result merging and store ownership allocations.
This pair's fine requests stay at two LOW borrows, so it cannot alone catch
per-LOW-prefix growth.

A complementary fine-only pair visits EVERY LOW prefix, with6*prefixes*queries
prepared tasks, destination capacity and query kernels outside counting, and
local heaps/worker setup/reads inside. It checks the independent full-hit oracle,
actual workers1/8 and exact prefix counts. Its native read control uses the same
ranges, cursor bounds and borrows. This is a KERNEL guard with externally prepared
inputs, not a whole-search candidate-memory claim. Both growth guards subtract
matched read growth. They defend extra allocation CALLS, not constant total
allocations/bytes or upstream ownership. Fixed M/queries/workers bound retained
algorithm state by construction; these counters do not independently prove peak
live bytes or cover the whole fallback allocation path.

Calibration: two healthy passes initially gave full-search excess-20..4 and
fine-only excess-4..7. Keep24, the EXISTING scaled differential slack, unchanged;
it lies above both ranges and below88 new allocations across8->96 prefixes.
The final two healthy passes (16 growth cells ) pass at full-search excess-5..4,
fine-only-4..9. In separate queries16/workers8/Bitmap fault copies, one allocation
per HIGH prefix produces excess86; one per LOW prefix produces fine excess90.
Both fail24 AFTER complete exact-hit checks pass. The LOW fault's whole-search
excess is only22 and PASSES that guard, proving the complementary fine guard is
load-bearing. Final allocation crate fmt, strict Clippy and its dedicated test
pass. No existing budget/oracle was raised or weakened.

Timing construction and limits: fixed original eight cores7,8,9,15,16,17,18,19
fail two preflights despite host94-95% idle ( worst actual core8%/51% idle ).
A separately framed selection samples the ten3900000-kHz maximum fast cores,
chooses eight ONCE and freezes cores5,6,7,8,9,16,18,19 for all arms, batches and
both orders. Same snapshot/mapping throughout; compare packed12, merged cutoffs
and parallel frontier. Prepare queries/snapshot/reference outside reported time;
include lanes/coarse/fine/heaps/worker setup/output. Warm ALL32 queries before each
cell, run three complete32-query repetitions, require host>=85% idle, EVERY
actual core>=85% idle and vmstat bi+bo<20000 at BOTH edges. Require complete
three-arm groups in BOTH opposite orders; never pool partial groups/affinities.

Across24 prospective cells,13 time and7 pass both edge gates. Only one COMPLETE
group qualifies, reverse order at batch1/eight workers:
frontier14.686-15.008 ms/query ( median14.729 ), merged13.484-13.816
( median13.623 ), packed12 28.536-28.794 ( median28.767 ). Thus the frontier is
SLOWER than merged in this one group despite its smaller fine work. This remains
PROVISIONAL: no forward group qualifies, and batch16 has NO complete group.
Do not claim a frontier speedup or a qualified8.1% regression from it. A separate
one-worker attempt fails host quiet at74% idle and launches no timing. The timing
responses verify1,398 batches =2,208 complete per-query ordered top100 lists across
all arms/warmups/repetitions, using the SAME32 queries, not new unique queries.
That figure is separately framed from the standalone416 counter comparisons.

A final provenance audit caught the timing driver's source hash naming an
explanatory comment added AFTER the release build. Adding lines had also shifted
panic-site metadata, so a preliminary rebuilt hash differed. Preserve the
intermediate source and an explicit BINARY_PROVENANCE correction; reconstruct the
measured source, put the derivation beside the call on its original line, and
rebuild. The final fmt-clean executable is BYTE-IDENTICAL to the measured one,
SHA25674c5cd3999ce581399a1180fdbd60e891b90d71f7a61c4bd319e5d5fc9a47d2e.
Do not treat the raw timing source-hash field as the compiled source pin; use the
corrected record and final source/binary hashes. Runtime body equivalence with the
allocation probe is audited separately, ignoring explanatory comments only.

Next: attribute HIGH frontier-heap work, fine-worker setup/join and phase-merging
costs before choosing further optimization. Extra thread launches are a hypothesis,
not an established cause. Retake opposite complete timing orders, broaden queries
and corpora, and measure forced-fallback/standalone build/update/cold/served frames
before production adoption. Counter reductions alone have not established a win
over the existing merged-cutoff prototype.


## 2026-10-16 -- Coarse scanning dominates frontier CPU; exact buffered selection reduces its batch cost

Continue the bounded-frontier overhead study before changing shipping code. Four
private crates under `.agents-workspace/tmp/` separate wall-phase profiling,
process/thread CPU accounting, a heap-removal sensitivity control, and an exact
buffered top-(M+1) selector:
`.agents-workspace/tmp/scaled12-frontier-profile-20261016/`,
`.agents-workspace/tmp/scaled12-frontier-cpu-20261016/`,
`.agents-workspace/tmp/scaled12-frontier-heap-ablation-20261016/` and
`.agents-workspace/tmp/scaled12-frontier-buffered-20261016/`.
Shipping scorer/binding hashes remain e08b4996/5708ade1. No upstream edit or
public pin move; private clean yesno44d44ee, rustc1.98.1, published pin9ed609f.

Construction: same reopened1,002,235-row D384 MIRACL EN/e5 fixture and same
first32 prepared queries, k100, M800, HIGH signed8/LOW unsigned4 from the SAME
Scaled12 codes. No document floats loaded. Hold one snapshot/mapping; include
lane opens, coarse dots/selection, fine scoring, merges/output and cleanup.
Prepare queries and cached production reference outside the measured body.
Compare coarse8/fine1 with coarse8/fine8 at batch1/16. Three full32-query
repetitions per cell in BOTH opposite arm orders, fixed fast-core affinity
5,6,7,8,9,15,16,17. These are CPU-attribution runs on a CONTENDED host, NOT quiet
latency trials. Linux process CPU brackets disjoint parent phases; thread CPU
measures worker bodies/opens. Detail fields overlap parents and must NOT be
added to them. All phase sums and worker-subset inequalities are checked per
request. CPU excludes off-CPU waits, but frequency/cache contention still changes
CPU cost. Do not interpret CPU milliseconds as wall milliseconds or divide them
by eight to infer latency. perf hardware counters are unavailable under the host
policy; safe rustix clock_gettime wrappers introduce no new unsafe implementation.
Clock calibration is197-212 ns/thread-clock call,217 ns/process-clock call in
three100k-call samples each; clocks occur at phase/worker boundaries, not per row.

Result: coarse scanning occupies93.8-97.4% of process CPU across these cells.
At batch16, parallel-fine median coarse/total CPU is14.04/14.76 CPU ms/query;
serial-fine14.06/14.48. Global coarse merge/rank is0.099 CPU ms/query, fine
sort0.0045, fine merge0.0005-0.0045. Fine dispatch minus summed worker bodies is
0.0036 CPU ms/query serial versus0.0558 parallel; at batch1 it is0.039 versus
0.711. That residual includes parent/runtime/trampoline/clock work and is NOT a
measurement of thread creation alone. Fine opens are also repeated across
workers. These CPU findings prioritize coarse work; they do NOT explain all
wall scheduling cost or establish a serial-fine latency win. The instrumented
crate passes9 tests and608 full ordered top100 comparisons; CPU collection adds
896 comparisons using the SAME32 unique queries.

A separate matched heap sensitivity control computes every coarse dot and a
wrapping checksum in BOTH arms. Disabling retention forces ordinary exact
fallback, so returned hits remain checked; only its FIRST coarse phase is a
comparable cost, not the whole query. Score checksums/admitted counts match.
At batch16, removing retention lowers coarse CPU19.94% and20.60% in opposite
orders. This includes compiler control-flow/scheduling differences, not an
isolated instruction cost for BinaryHeap. All896 full top100 checks pass in this
collection; the9 private tests include no-heap fallback on reopened mutations,
old snapshots, filters and partial heaps.

Implement the next candidate privately: each coarse worker/query appends into a
buffer of capacity2B, B=M+1. When full, select_nth_unstable retains the exact best
B under (Reverse(score), external ID) and saves the worst retained tuple. Reject
only tuples no better than that cutoff: B better distinct witnesses already
exist, and later partitions only improve the cutoff. Compact once at finish,
then use the unchanged global merge, exact seed/refine phases, STRICT discarded
upper certificate and mandatory full fallback. Capacity2B is an experimental
amortization choice, not a correctness cap or a newly selected storage format.
Retained coarse state is O(workers*queries*M), with twice the heap's candidate
capacity. No O(N) retained candidate set.

The selector passes63,040 independent sorted-prefix checks with permuted IDs,
ties, negative scores and partial buffers, plus the existing reopened mutation
oracles:10 Rust tests total. Complete production-reference top100 lists match
in992 checks over batch1/16, workers1/8, All/Term/Not filters, normal and forced
fallback controls; buffered HIGH/LOW/fine counts equal the heap control.
CPU collection adds896 full-list checks on those same32 queries. Coarse8/fine1
in BOTH arms, batch16 opposite-order median coarse CPU is13.199 ->11.774 and
12.974 ->11.465 CPU ms/query (10.80%/11.63% lower ). Whole-body CPU is13.639
->12.233 and13.398 ->11.886. Batch1 is INCONSISTENT: forward order suggests5%
lower coarse CPU, reverse order26% higher. Do not pool those into a speed claim.

Allocation: reuse both differential whole-search and fine-only guards against
matched native held-lane reads, prefixes8->96, queries1/16, workers1/8,
Array/Run and Bitmap, two complete passes. All16 growth cells pass the EXISTING
24-call slack: whole excess-11..11, fine-4..7. A source-prefix comparison proves
the counted runtime equals the profiled implementation. Separate HIGH/LOW
per-prefix allocations each produce excess88 and FAIL the respective guard
AFTER exact hits pass. Dropping external-ID comparison in the buffered cutoff
also fails the independent selector oracle. These bounds concern extra allocation
CALL growth, not constant total allocations/bytes, peak live memory or the whole
fallback path; upstream read ownership still allocates. Private allocator
lockfile resolution adds only the existing path testkit package, no version
changes. No budget/oracle was raised or weakened.

Elapsed timing remains UNQUALIFIED. Initial phase-profile preflights show
host2%/5% idle and launch no timings. The final buffered retake would compare
packed12, merged cutoffs, heap frontier and buffered frontier in both complete
opposite orders, with three full passes per cell, host/all actual cores>=85%
idle and disk bi+bo<20000 at BOTH edges. Its preflights show host59%/54% idle,
worst candidate core6.5%/2.5%, first disk sample786052 blocks/s: NO timing starts.
Do not transfer earlier provisional frontier wall numbers to this executable or
claim an HNSW/FAISS improvement. Per-crate fmt checks, strict workspace Clippy
and workspace tests pass, including the dedicated1-test allocation binary; this
is not a shipping workspace gate verdict. Source/binary pins and constructions
are in SOURCE_STATE, CPU-PROFILE/CPU-SUMMARY, COUNTS, allocation and sabotage
records in the four scratch roots.

Next: quiet four-arm latency retake in both orders, including forced fallback;
then broaden queries/corpora and standalone format/build/update/cold/served
frames. Keep the buffer experimental until elapsed benefit is qualified. Most
CPU still lies in the O(N) HIGH scan after selection, so fine-call reductions or
this batch CPU improvement alone do not meet the HNSW comparison bar.

Writing correction in this entry, made in place during verification: the thread-
clock upper value is212 ns, and the memory claim concerns O(N) retained rows;
the selector does materialize its bounded candidates.


## 2026-10-16 -- Full-query frontier validation; smaller budgets amplify fallback, active retry removes wasted dots

Continue the buffered-frontier study without changing shipping code or the
published yesno pin. New private correctness/counting crates:
`.agents-workspace/tmp/scaled12-frontier-querysweep-20261016/`,
`.agents-workspace/tmp/scaled12-frontier-budget-20261016/` and
`.agents-workspace/tmp/scaled12-frontier-active-retry-20261016/`.
Same private clean yesno44d44ee, rustc1.98.1, reopened1,002,235-row D384 EN/e5
split fixture/model, k100. Load ALL799 available query vectors instead of the
first32; full query-file hash and frozen executable/source hashes accompany
SOURCE_STATE. No document floats loaded. Literal-source comparison verifies the
Coarse arithmetic, FrontierBuffer selector and fine kernels are unchanged from
the preceding buffered prototype. Query loading, fallback tracing/budget controls
and the explicit active-query retry are the changes. Busy-host CPU/wall values
are DISCARDED by the count drivers; none is a latency result.

All799 queries pass complete ordered(id, score) top100 comparisons with the
exhaustive production Scaled12 scorer at batch16/workers8, for All, Term5 and
NotTerm5, in BOTH heap and buffered selection. The last tile has15 queries.
That is4,794 comparisons over2,397 query/filter combinations. Additional worker1
samples, single-query and7/8/15-width boundaries, and forced small-budget
controls bring the sweep to5,214 comparisons, with799 unique source queries.
Normal M=8*k needs NO fallback in any of the2,397 combinations. Forced M=k
controls exercise48 buffered query fallbacks (96 comparisons including the heap
control ). This is observed coverage, not a universal guarantee for M=8*k.
Per-query fallback bits are checked against counts and retain slot identity.

Logical totals for799 queries per arm, batch16 All:261,420 fine evaluations,
242,082 LOW requests,2,386,300 HIGH requests. Term:246,477/226,378/2,386,300;
NotTerm:262,474/243,181/2,386,300. Heap and buffered counts match exactly. HIGH
is shared across queries in a tile: these are REQUEST/EVALUATION counts, not
unique rows, bytes, filesystem reads or latency. The kernel still scans all
admitted HIGH rows, so the larger exactness sweep proves no new speed result.

Budget sensitivity uses64 queries in four distributed contiguous16-query tiles,
offsets0,256,512,783, same three filters/workers8/fine1. Compare M=2k,4k,8k with
mandatory exact fallback:576 complete top100 comparisons all pass. Fallback
counts out of64 are respectively61/11/0 ( All ),63/5/0 ( Term ),62/11/0 ( Not ).
At4k, every All/Not tile and two Term tiles retry. All HIGH requests double from
190,904 at8k to381,808 at4k, and fine evaluations rise21,546 ->25,702. Do NOT
shrink the retained budget on the strength of its cheaper heap alone. Even one
uncertified query causes an extra HIGH walk for its batch.

Source inspection finds avoidable arithmetic in that fallback: the original
worker evaluates every query's coarse dot before its certified-floor check,
including queries whose frontier already certified. Implement a private explicit
failed-query mask, borrowed only for the synchronous retry. It skips those
queries BEFORE dot computation; keep original query slots, heaps, row masks,
strict discarded-bound proof, seed deduplication and snapshot lifetime. This is
not a shortcut based on floors==i64::MAX, which would confuse a score with an
execution mask. It adds no per-row allocation and does not repack query kernels.
Only failed queries receive the ordinary full retry.

A reopened two-query fixture has one genuinely failed and one certified query;
reverse their slots and exercise workers1/8. Exact hits match the independent
production path before checking fallback dot calls200 ->100. Ignoring the mask
in a separate fault copy preserves hits but FAILS that work assertion, so the
guard detects wasted computation. The active-retry crate passes11 Rust tests.
On the real64-query x3-filter x3-budget frame, baseline versus active retry adds
1,152 complete ordered top100 comparisons, all exact. All fallback masks,
HIGH/LOW requests and fine evaluations remain IDENTICAL. Actual counted dot
calls agree per tile with admitted_rows * query_count on the initial scan, and
admitted_rows * failed_query_count on active retry.

At4k All, retry dots fall64,143,040 ->11,024,585 (82.8% fewer ), total coarse dots
128,286,080 ->75,167,625 (41.4% fewer ). Term retry4,008,960 ->626,400; Not retry
56,125,120 ->9,646,505. These are DOT INVOCATIONS, not CPU time, MAC counts or
latency. HIGH/LOW requests do NOT decrease. Even optimized4k All still uses
17.2% more total coarse dots than8k (64,143,040), with more fine work; preserve
the current study budget until an elapsed-time comparison supports another.
This path has no effect on the observed8k no-fallback cases. Existing allocation
guards defend the unchanged buffer/fine kernels; whole-fallback allocation cost
is still unmeasured, and no allocation/peak-memory claim is added here.

Elapsed retakes use the PREVIOUS frozen buffered executable4b263346/source7155b964,
not these widened-query binaries. Preserve separate roots:
`.agents-workspace/tmp/scaled12-buffered-retake-20261016/` and
`.agents-workspace/tmp/scaled12-buffered-retake2-20261016/`.
First retake fails both preflights (host74%/69% idle) and launches no timings.
Second opens a qualifying selection, freezes cores6,7,9,15,16,17,18,19 and tries
packed12/merged/heap-frontier/buffered-frontier, batch1/16, three32-query passes
per timed cell, both opposite complete orders. Require host/every actual core
>=85% idle and disk bi+bo<20000 at BOTH edges, unchanged. Of32 prospective
cells,4 time,2 qualify individually, NO complete four-arm group qualifies in
either case/order. Only packed12 and merged have individual passing cells;
there is no new frontier latency comparison to report. Starts reach51% host
idle,0% minimum pinned-core idle and310296 disk blocks/s. Warmups/trials check
1,664 full query lists through1,064 batch requests, using the SAME32 unique
queries. Do not pool partial cells or transfer latency to the new executables.

Private fmt, strict workspace/all-target/all-feature Clippy and workspace tests
pass (query sweep10, budget10, active retry11 tests). No public API, production
source, upstream code or pin is changed. These private checks are not a shipping
workspace release verdict. Next retain active-query retry in the prototype,
retake qualified complete timing groups when the host permits, broaden to a
second corpus/embedding and measure independent format/build/update/cold/served
frames. Budget reduction alone is now a measured negative lead on work counts.


## 2026-10-16 -- Active retry saves CPU but not enough to lower the budget; independent Japanese/ruri exactness passes

Follow the retry work counts with matched process-CPU accounting, then test the
frontier on an independent embedding/corpus/model. Shipping Rust and Python
sources and YESNO_REVISION remain unchanged; no upstream edits or gates.
Private clean yesno44d44ee and rustc1.98.1 throughout. Constructions:
`.agents-workspace/tmp/scaled12-retry-cpu-20261016/`,
`.agents-workspace/tmp/scaled12-frontier-ja-ruri-20261016/` and
`.agents-workspace/tmp/scaled12-ja-retake-20261016/`.

CPU study reuses the PREVIOUS frozen active-retry executable49ad3d8c,
sourceff3097e3, reopened EN/e5 N1,002,235/D384/k100, same64 queries at offsets
0,256,512,783, batch16/coarse8/fine1. Compare4k with full retry,4k with active
retry,8k with active retry; warm all query/arm combinations first. Three full
passes per cell, BOTH complete opposite arm orders, fixed cores5,6,7,8,9,15,16,17.
Snapshot/query preparation/cached production reference are outside CPU phases;
reads/scoring/selection/retry/output inside. Process CPU brackets disjoint phases;
worker/detail fields overlap parents. All phase sums/subset inequalities and
actual coarse-dot count equations are checked per request.4,032 complete ordered
top100 comparisons pass, using the SAME64 unique source queries. No Rust source
was rebuilt for this study; the source copy is provenance only.

These are CPU milliseconds/query on a CONTENDED host, NOT elapsed latency.
Frequency/cache interference still changes CPU cost; no dividing by workers to
infer wall time. Raw edge samples accompany every cell; only6/18 cells happen
to have both quiet edges, and they are NOT retroactively promoted to a latency
benchmark. Opposite-order medians, reported separately:

| filter |4k full retry CPU |4k active retry CPU |8k active retry CPU |
|---|---:|---:|---:|
| All, forward |23.229 |15.653 |12.742 |
| All, reverse |23.216 |15.743 |12.750 |
| Term, forward |7.300 |6.963 |5.736 |
| Term, reverse |7.572 |6.408 |6.046 |
| NotTerm, forward |21.428 |14.806 |11.832 |
| NotTerm, reverse |21.475 |14.923 |11.944 |

Active retry reduces All whole-body CPU32.2-32.6% relative to4k full retry;
NotTerm30.5-30.9%. Term whole-body savings vary4.6-15.4% with coarse-phase CPU
variation, so do not assign that whole difference to skipping dots. All retry
phase itself drops10.80-10.84 ->3.24-3.30 CPU ms/query. Yet active4k still costs
22.8-23.5% MORE total CPU than8k on All, roughly25% more on NotTerm and6-21%
more on Term. All's initial coarse phase only falls from about12.30 at8k to12.00-
12.07 at active4k, insufficient to pay the retry. Preserve8k as the study setting.
User-facing percentage correction made immediately during this work:23% MORE
for4k versus8k is about19% LESS for8k versus4k, not23% less. The denominator
matters; the table is the source of both ratios.

Independent corpus: harness-prepared MIRACL Japanese/ruri-v3-70m,
1,001,508 normalized FP32 input rows at D384,860 queries, fit50,000 rows.
Check all three files against the harness manifest: document SHA256d3be420f,
queries8e80adf3, fitb41bed5c; model revision07a8b0aba47d29d2ca21f89b915c1efe2c23d1cc.
Fit a NEW Scaled12 model (model SHA256a2776c2f9811829123f4b97dfa77b6ab8770b6eb09d25a1ae90df7a7442b601d),
not the English/e5 model. Build a fresh32-shard private index with packed12
CONTROL plus HIGH8/LOW4 rows from the SAME codes, LIVE and Term5 atomically per
tile; checkpoint, close and reopen before search. Document floats are transient
build input and are NOT retained by the index or loaded during search. Build's
raw writer/checkpoint seconds are unqualified construction records, not ingest
performance. This co-resident control+bands fixture is NOT a standalone split
format or disk-space benchmark.

All860 queries match exhaustive production packed12 full ordered top100 with
heap-frontier and buffered active-retry paths, M=8*k, batch16/workers8, All,
Term5 and NotTerm5:5,160 comparisons across2,580 query/filter combinations. The
last batch is12. Add worker1 samples, single-query and7/8/15-width boundaries,
and forced M=k controls:5,580 complete comparisons total,860 unique queries.
Normal8k takes NO fallback in any combination; forced controls exercise48
active-query fallbacks. Masks, query slots and exact scores/IDs match. Literal
source hashes confirm Coarse, FrontierBuffer and fine kernels match the prior
EN prototype. Per-tile dot-count equations are also checked after collection.

Per arm, batch16 All totals189,501 fine evaluations,176,366 LOW requests and
2,575,314 HIGH requests; Term178,262/168,041/2,575,314;
NotTerm189,907/177,162/2,575,314. These are EVALUATION/REQUEST counts, not bytes,
physical I/O, timing or a cross-corpus speed comparison. HIGH is still scanned
exhaustively for admitted rows; no HNSW/FAISS speed conclusion follows.

A fresh separately framed Japanese four-arm elapsed retake is prepared against
the frozen Japanese executable (not the EN CPU executable). Same packed12,
merged, heap-frontier and buffered active8k controls; both opposite complete
orders and three first32-query passes per cell. Preserve host/every actual core
>=85% idle and disk bi+bo<20000 at BOTH edges. Preflights fail at42%/50% host
idle, second disk sample50,624 blocks/s; NO timings launch. No new qualified
latency result or adoption claim.

The Japanese private crate passes fmt, strict workspace/all-target/all-feature
Clippy and11 workspace Rust tests. Clippy's fixed-width-row lint was fixed with
as_chunks before the final release build/any corpus construction; no lint was
suppressed. Source/executable/model/input hashes are frozen in SOURCE_STATE and
BUILD-INPUTS. Production source hashes remain e08b4996/5708ade1; these private
checks do not certify a shipping workspace release. Next: qualify complete
latency groups for the current8k buffered path, then measure standalone format,
update/cold/served behavior. The second-corpus exactness gap is closed for this
frame; faster normal-path execution remains unproven by wall latency.


## 2026-10-16 -- Cooperative coarse selection is exact and bounded, but CPU savings remain small

Fresh elapsed retake first, then an independent private cooperative-selection
experiment. No shipping code, public API, yesno source or pin changes; private
clean44d44ee/rustc1.98.1. New roots:
`.agents-workspace/tmp/scaled12-ja-retake2-20261016/` and
`.agents-workspace/tmp/scaled12-frontier-cooperative-20261016/`.

Elapsed retake uses the PREVIOUS Japanese executable5e633fdf/source59f7bccc,
not the cooperative executable. Same reopened Japanese/ruri1,001,508-row D384
fixture/model, first32 queries, k100, budget8k, coarse8/fine1 frontiers. Prioritize
batch16 because that is where buffered CPU gains appeared; retain batch1.
Select eight fast cores ONCE, freeze5,6,7,8,9,16,17,18, warm all32 queries before
each cell, three full repetitions, host/every actual core>=85% idle and disk
bi+bo<20000 at BOTH edges. Require all four arms in both complete opposite orders.
Of32 prospective cells15 time and11 individually qualify. ONE complete group,
batch16 forward attempt3, qualifies; neither its reverse nor a batch1 group does.

That ONE group's medians ( wall ms/query ): packed12=3.645, merged=2.319,
heap-frontier=3.400, buffered active8k=2.709. Three-pass ranges are respectively
3.461-3.964,2.030-2.391,2.933-3.409,2.240-2.800. Buffered is slower than merged
in this group, despite earlier CPU savings. This is still PROVISIONAL: do not
claim a qualified regression or speedup from one order or pool partial cells.
Warmups/trials verify2,720 full top100 lists via950 batch requests over the SAME
32 unique queries. Preserve this frame rather than transferring its numbers to
the cooperative executable or other corpus.

Test a different coarse-selection organization privately. Old workers each keep
M+1 coarse candidates and merge up to workers*(M+1) afterward. New workers own
disjoint HIGH windows and send bounded DELTAS into one request-local mutex heap
per query, keeping B=M+1. Each row/query pair is submitted at most ONCE: draining
the pending buffer does not resubmit snapshots. Hence witnesses have distinct
IDs without an O(N) seen set or O(B) dedup scan. Only a FULL B-heap publishes its
worst score through a relaxed atomic. Reject C strictly BELOW that floor; keep
equality for smaller external IDs. Stale floors merely submit more candidates.
Mutex ownership protects heaps; atomics publish score certificates, not pointers.
Final global heaps are the exact coarse top-B, so seed/refine/discarded-upper
certification and mandatory active-query fallback remain unchanged.

Batch submissions at capacities64/256/1024 as an EXPERIMENTAL sweep, not a shipping
constant. Per worker/query, reserve capacity+21 entries once (one HIGH prefix
holds21 rows), flush after a prefix reaches the requested size, drain at end.
Maximum pending length is checked against capacity+21. All retained state is
bounded by query/worker/B/capacity, not corpus size; this is not a measured
resident/peak-memory claim. Every admitted HIGH row is STILL scored, so this
changes selection work rather than coarse dot count or HIGH traffic.

Exactness:12 private Rust tests cover independent top-B sorting under event
orders, negative scores, partial heaps and ties, plus reopened filters/mutations,
old snapshots, oversized k and workers1/8. Real-store comparison against the
buffered control and production packed12 adds1,536 complete ordered top100 checks
on BOTH full-size EN/e5 and JA/ruri stores. Pilot queries are first32 plus final16
per dataset (48 each,96 distinct vectors ), with three filters, workers1/8,
three capacities and forced-small-budget controls. This is NOT a full799/860
cooperative query sweep. HIGH/LOW/fine counts, fallback masks and scores/IDs
match; submission/flush counts may vary with scheduling. In48-query All pilots,
cooperative submissions are368,491/505,364/798,001 on EN and
373,529/512,388/872,401 on JA for64/256/1024, against about48M coarse dot calls
per dataset. Those are submitted candidates, not a measured reduction relative
to old buffer submissions, which that control does not count.

A separate one-test reopened probe forces HIGH window1 to publish score0 before
window0 runs: all rows have equal coarse score, so late IDs0/1 must replace42/43.
Healthy runtime passes. Changing >= to > in a fault copy returns42/43 and FAILS
that returned-ID oracle. Literal runtime-prefix hashes prove the tie and
allocation probes use the measured implementation. The dedicated allocation
binary retains the SAME24-call slack and whole/fine guards against matched native
reads, prefixes8->96, queries1/16, workers1/8, Array/Run/Bitmap, two passes. At
capacity64 all16 growth cells pass: whole excess-10..13, fine-13..5. A deliberate
per-HIGH-prefix allocation fails88 AFTER exact hits pass. This is extra allocation
CALL growth at that capacity, not total allocations, peak bytes or fallback-path
coverage. No budget/oracle was raised.

CPU sweep uses the SAME frozen cooperative executable for buffered and three
cooperative capacities, both datasets, batch16/coarse8/fine1/M8k, same48 queries,
three passes and BOTH complete opposite orders. Fixed fast cores5,6,7,8,9,15,16,17;
prepare/reference/snapshot outside body, all selection/reads/output inside.
Per-request phase sums, worker subsets, exact hits and count identities pass.
Collection adds2,688 complete top100 checks on the SAME96 distinct vectors.
CPU excludes off-CPU mutex/scheduling waits; the host is contended, frequency/cache
interference remains, and no elapsed speed conclusion is permitted.

Whole-body CPU ms/query, medians separately by arm order:

| dataset/order | buffered | cooperative64 | cooperative256 | cooperative1024 |
|---|---:|---:|---:|---:|
| EN forward |18.262 |11.964 |11.951 |12.001 |
| EN reverse |12.402 |11.925 |11.763 |11.901 |
| JA forward |14.600 |14.193 |14.305 |14.384 |
| JA reverse |14.931 |14.172 |14.244 |14.292 |

EN's forward buffered cost is far above its reverse baseline while cooperative
costs stay near12: there is a strong order/condition effect. Do NOT report a
replicated34% CPU gain from it. The EN reverse differences are3.8-5.1%; JA's two
orders are1.5-5.1%. Global merge/rank CPU falls from about0.093-0.108 to0.011-
0.012 ms/query. Most CPU remains in the exhaustive coarse phase. No cooperative
elapsed-latency verdict exists, and mutex waits could undo CPU savings. Do not
select a production capacity or replace merged/ordinary paths on this evidence.

Private main/tie/allocation crates pass fmt, strict workspace/all-target/all-
feature Clippy and their12/1/1 tests. Source/executable/corpus frame hashes,
COUNTS, CPU-PROFILE/CPU-SUMMARY, probe-equivalence and calibrated fault logs are
retained. No new unsafe implementation. These private gates do not certify the
shipping workspace. Next: extend cooperative correctness beyond this96-vector
pilot and qualify elapsed comparisons before promotion. Before more heap tuning,
study whether exact integer prefix/tail-energy bounds can reject rows before
finishing their HIGH dot. Start with an oracle-cutoff feasibility ceiling and
account for extra norm metadata/arithmetic; this is an UNMEASURED hypothesis,
not a requested production storage change. Standalone format/update/cold/served
measurements remain open.


## 2026-10-16 -- Oracle-cutoff prefix-energy bounds save too little coarse arithmetic

Feasibility study for stopping individual HIGH dots, separate from the earlier
whole-region bounds and coarse-selection changes. No shipping source, public API,
storage format, upstream tree or pin changes. Private clean yesno44d44ee and
rustc1.98.1; unique private crates under
`.agents-workspace/tmp/scaled12-prefix-energy-20261016/` and
`.agents-workspace/tmp/scaled12-centered-energy-20261016/`.

Read the SAME two reopened co-resident packed12/HIGH/LOW fixtures: EN/e5
1,002,235 rows, JA/ruri1,001,508, independently fitted models, D384, native HIGH
signed bytes (48 words/row,21 rows/prefix ). Document floats are NOT read. Query
floats prepare the existing exact i64 weights. Predeclare eight evenly spaced
queries per corpus: EN0/114/228/342/456/570/684/798 and
JA0/122/245/368/490/613/736/859. All, actual stored Term5 and NotTerm5 masks
are read on one held snapshot; no inference of filter membership from IDs.
This is a16-unique-vector pilot, NOT the full799/860-query sweep.

First held-lane pass computes the complete unscaled coarse dot d=sum(w*h) and
keeps global top-B, B=801 from the existing k100/M8k experiment. C=16*d, so
working in unscaled integer units preserves every score/ID ordering. Use its
FINAL B-th score as the cutoff F on every row of a second pass. This is an
optimistic oracle: a real frontier starts without a floor and can only have a
weaker score cutoff. At coordinate prefix t, with partial p and tail squared
norms Q/H, certify rejection only if r=F-p>0 AND r*r>Q*H. Checked u128 products
and checked i128 subtraction conservatively return no certificate on overflow.
Strict inequality preserves equality for external-ID ties. Test checkpoints
64/128/192/256/320, their five-point union,128+256 and64+128+256.

The second instrument computes ALL coordinates and counts hypothetical early
exits; it is NOT an optimized early-exit implementation. Per-row norms are
constructed in that pass, not persisted or fetched as metadata. Reported saved
MACs exclude norm loads, branch/check costs, SIMD/batch divergence and cutoff
construction. The borrowed HIGH prefixes are still fully read; omitted dot
coordinates are NOT avoided disk bytes or a latency improvement.

Uncentered bound, best five-check schedule, hypothetical coarse MACs omitted:
EN All15.775%, Term10.305%, Not15.454%; JA0% in ALL filters and ALL schedules.
EN All rejects88.411% of rows, but usually only after320/384 coordinates; the
large rejection fraction buys few omitted coordinates. It pays4.938 bound
checks/row and hypothetical20B/doc of u32 suffix norms. The single320 check
gets14.735% EN All savings at4B/doc;256 alone gets2.079%, and128 gets0%.
Thus the optimistic arithmetic ceiling is small even before overhead and is
absent on the independent Japanese fixture for the tested checkpoints.

Follow-up changes only the certificate's origin. Fit a per-coordinate signed
integer center to ALL LIVE HIGH codes during pass one ( integer-rounded mean,
384 extra model bytes ). For each tail use h-center norms and add the exact
query center-tail dot to p before applying the same certificate. This preserves
scores, not a new quantizer. Also test256+320 and192+256+320. Smaller norm alone
does not imply a tighter upper bound because the shifted tail dot matters.
Best centered omitted MACs: EN All4.425%, Term1.220%, Not4.155%; JA still0%
in every filter/schedule. The tested global mean does NOT rescue this approach.

Exactness: all384 uncentered and480 centered comparisons match the COMPLETE
ordered coarse top801 from the independent full-dot pass (864 total, same16
unique vectors ). Every rejected row is also asserted strictly below F. This
is a coarse-frontier feasibility oracle, NOT864 new full fine-score top100
comparisons. Four tests per crate cover independent prefix/norm arithmetic,
10,000 deterministic signed-vector certificate cases, overflow/zero tails and
late-smaller-ID ties; the centered property checks both shifted/unshifted bounds.
Fault copies changing strict > to >= fail the returned-ID oracle ( exit101 ),
so equality handling is observed beyond a bound's boolean result.

Both private workspaces pass fmt --check, strict workspace/all-target/all-feature
Clippy and workspace tests (4 each ). Source frozen BEFORE final builds/runs;
SOURCE_STATE.json records toolchain, clean upstream revision, source/executable,
model and full query-file hashes. Raw outputs, SUMMARY.json, GATE.json and
SABOTAGE.json carry the construction. Source/executable hashes rechecked after
measurement. No quiet-host timing attempted or performance claim. These private
checks do not certify the root workspace or a new release pin.

Decision: do NOT add suffix norms, centered metadata or an early-exit branch to
the shipping format on this evidence. The tested prefix-energy bound does not
provide the broad arithmetic reduction needed. Preserve the exact8k frontier
and active fallback as private candidates; remaining work is full cooperative
query validation and complete opposite-order elapsed qualification, then
standalone format/build/update/cold/served checks. Any different bound must
first demonstrate substantial pruning on BOTH corpora under explicit costs.


## 2026-10-16 -- Cooperative frontier passes the full two-corpus query sweep; elapsed retake fails quiet gates

Close the cooperative candidate's full-query exactness gap using its UNCHANGED
frozen executable a6b4f93d/source42b1d21a from
`.agents-workspace/tmp/scaled12-frontier-cooperative-20261016/`.
New drivers/results live under
`.agents-workspace/tmp/scaled12-cooperative-full-20261016/`.
No new Rust implementation, shipping source, public API, format, upstream source
or revision change. Private clean yesno44d44ee/rustc1.98.1; the published pin
remains9ed609f. Source/executable/input hashes are checked before use and source,
executable, drivers and shipping-file hashes again after the experiment.

Reopen the existing independent EN/e5 (1,002,235 rows ) and JA/ruri (1,001,508 )
D384 co-resident packed12/HIGH/LOW fixtures, prepare queries from their own models,
and hold one snapshot per corpus. ALL799 EN queries and ALL860 JA queries run
with actual All/Term5/NotTerm5 masks. Main batches are16, with REAL final partial
batches15 and12. Compare the buffered active-retry control and cooperative
capacities64/256/1024 against the same production packed12 oracle, checking the
COMPLETE ordered top100 IDs AND integer scores for every execution. All stable
logical-work counters agree between buffered and cooperative; only cooperative
submission/rejection/flush/peak counters may differ with schedule. Assert submitted
plus rejected equals admitted rows times query count and pending length is at
most capacity+21. No timing from this exactness collection is used.

Main sweep:19,908 full ordered top100 comparisons, four arms times three filters
times1,659 DISTINCT query vectors. This is4,977 distinct query/filter cases,
not19,908 unique queries. Normal budget M=8*k=800 at k100, retaining B=M+1=801:
ZERO fallback queries in2,397 EN and2,580 JA cases, for every arm/capacity.
Add first16 queries with one coarse worker, first/last single-query cases under
all filters, and forced M=k controls. Total20,468 full ordered comparisons,
zero mismatches. The96 forced query/filter cases (48 per corpus ) ALL fall back
in buffered and every cooperative arm while preserving exact results. Active
retry/fallback remains mandatory: absence of fallback in this normal static
sweep is not a universal safety cap. Maximum observed pending lengths are
84/273/1043 EN and84/274/1043 JA for capacities64/256/1024, below each capacity+21
bound. These are lengths, NOT allocation-call or peak-memory measurements; the
existing differential allocation guard still covers capacity64 only.

Elapsed attempt starts AFTER the exactness sweep and private checks finish.
Freeze eight fast cores ONCE after a preflight:5,6,7,15,16,17,18,19 (same3.9GHz
maximum frequency ). Both corpora use first32 queries, batch16 then1, k100,
coarse8/fine1 for buffered/cooperative and eight workers for packed12/merged.
Four arms: production packed12, split merged-bound control, buffered active8*k,
cooperative64 active8*k. Capacity64 is the candidate with the existing allocation
guard, NOT a demonstrated optimum. Warm all32 queries before each cell. Require
three complete32-query repetitions, host>=85% idle, EVERY fixed core>=85% idle
and vmstat bi+bo<20000 at BOTH edges, all four arms in both complete opposite
orders. Four bounded attempts per dataset/batch; no changed affinity, partial
cell pooling or import from a previous executable/order.

Of64 prospective cells,63 fail their START gate and do not time. One starts
quiet but fails its END gate. ZERO qualified cells or complete groups, so no
latency numbers, speedup or regression verdict. Start samples span host idle
9-87% and disk0-352,292 blocks/s; individual-core failures also occur with a
quiet host aggregate. Warmups/the one unqualified trial verify another2,144 full
top100 lists via1,184 batch requests over the SAME first32 vectors per corpus,
not a larger unique-query set. Do not combine these rejected cells with the
previous Japanese single-order provisional group.

Private cooperative workspace fmt --check, strict workspace/all-target/all-feature
Clippy and12 tests pass again ( logs in the new root ). These checks use the
private clean dependency and do NOT certify the root release gate or authorize a
pin move. COUNTS.json, ELAPSED.json, SUMMARY.json and SOURCE_STATE.json retain
construction and hashes. Full cooperative query validation is now complete for
these two fixed corpora. Next: complete opposite-order quiet elapsed qualification
against merged and packed controls, then standalone format/build/update/cold/served
checks before any promotion. No production change is justified by this run.


## 2026-10-16 -- Standalone split stores preserve every row at near-identical allocated space

Fresh quiet-host retake first, then independent storage/durability work. No
production source, public API, upstream source, published pin or existing fixture
changes. New roots:
`.agents-workspace/tmp/scaled12-cooperative-retake3-20261016/` and
`.agents-workspace/tmp/scaled12-standalone-layout-20261016/`.
Private clean yesno44d44ee/rustc1.98.1, published pin still9ed609f.

Retake reuses frozen cooperative executable a6b4f93d/source42b1d21a. Same first32
EN/e5 and JA/ruri queries, k100, batch16/1, eight coarse workers/fine1 for buffered
and cooperative, packed12 and merged controls. Select eight fast cores ONCE:
6/7/9/15/16/17/18/19, then freeze across all arms/orders/corpora. Three complete
passes/cell, host AND every actual core>=85% idle, disk bi+bo<20000 at BOTH edges,
all four arms and both complete opposite orders required, no pooling. All64
prospective cells fail their START gates; ZERO timings launch. Warmups still
check2,048 complete top100 lists via1,088 requests over the SAME32 queries per
corpus. No new latency/speed/regression verdict and no combination with previous
partial groups. Stop adding timing attempts within this turn; proceed with
correctness/space work that does not require a quiet host.

The old full-size fixtures held packed12 PLUS HIGH/LOW, so they could not measure
standalone space or prove the split representation had no hidden packed-data
read. Build TWO fresh32-shard directories per corpus by COPYING persisted codes
from the original held snapshot: packed-only FWD/LIVE/ATTR with ordinary metadata,
and split-only HIGH/LOW/LIVE/ATTR with a separate native layout marker binding
version, D384, namespace7, keys, word geometry and the full32-byte model identity.
NO public META or FWD is written to the split store. A completion marker is
committed only AFTER all copied planes/masks. The private loader refuses absent,
wrong-version or wrong-model markers and public META/FWD contamination; the public
Index::open actually refuses each full-size split store. This is a PRIVATE format
candidate, not a deployed schema, migration or shipping reader/writer API.

The unchanged research scorer helpers receive the packed Index only to obtain
key NUMBERS; every split scoring read uses its explicitly passed split snapshot.
No packed code is available in that store. This adapter shape is not a shipping
API. The full runtime prefix before main is byte-identical to the frozen
cooperative source after removing only the new module declaration, including the
existing SIMD implementation and its property tests. No new unsafe implementation.
New standalone executable26f8def4; source/executable hashes are separate from the
previous timed executable, so no elapsed result transfers automatically.

Copy construction uses held source lanes and64 native chunk patches/batch, not
float documents, encoding, or an ingest-throughput benchmark. Packed is copied
first, split second. Both layouts hit checkpoint sequence0->1 before the explicit
flush and finish at2, in BOTH corpora: deferral does not bypass the512MiB hard
ceiling. Drop all construction handles, reopen in a separate verifier process,
and compare actual LIVE/ATTR masks plus HIGH and LOW against the independent
split of EVERY packed row. EN1,002,235 and JA1,001,508 all match:2,003,743 live
rows checked bit-for-bit after reopen. Payload-plus-mask chunks are71,621 in
both EN layouts,71,569 in both JA layouts; the split marker is additional.

On these separate stores, compare merged, buffered and cooperative64 split arms
with the packed-only production oracle. First32 queries per corpus, batch1/16,
workers1/8, All/Term5/NotTerm5, k100:1,152 complete ordered top100 checks per
corpus,2,304 total, ZERO score/ID mismatches. This is64 distinct queries, not the
full799/860-query sweep on the newly constructed directories. Full-row identity
is broader than this query sample, but do not relabel the sample as a full sweep.

Allocated filesystem space ( st_blocks*512 over ALL DB files, not apparent file
length, payload-only bytes or resident memory ), after copy/flush/CLOSE and before
verifier open:

| corpus | packed-only bytes | split-only bytes | split minus packed |
| --- | ---: | ---: | ---: |
| EN/e5 | 591,253,504 | 591,269,888 | 16,384 |
| JA/ruri | 590,823,424 | 590,848,000 | 24,576 |

After verifier CLOSE the corresponding values are591,384,576/591,400,960 EN and
590,954,496/590,979,072 JA. Each DB's increase is exactly131,072 bytes, observed
as4,096 additional allocated bytes in EACH of32 WAL files; .yno allocations do
not change. Keep both measurement moments rather than silently substituting one.
Post-verifier allocated B/doc is590.066/590.082 EN and590.065/590.089 JA. The
format preserves12 bits/component; it is NOT a compression win. Net split cost
in this construction is only0.0028%/0.0042%, establishing near-parity without
retaining a duplicate packed representation. This does not characterize churn,
crash recovery, cold reads, served traffic or build/encode performance.

A separate reopened129-row mutation test covers overwrites at14/21/42-row
geometry boundaries, repeated ID41 in one ordered batch, LOW bit clearing,
deletes ( including absent IDs ), re-add, partial final rows and filter changes.
Held old snapshots retain129 original rows while the latest snapshot has128;
all three split scorers match the packed oracle before/after mutations, across
workers1/8 and batching, and after another flush/CLOSE/reopen. Wrong-model and
version markers are refused; a held earlier marker snapshot stays valid. The
first wrong-model fixture was mistaken: uniformly scaling its training vectors
normalizes to the SAME model. Correct construction changes one coordinate's
direction and explicitly asserts DIFFERENT model IDs before testing rejection.
This was a test-construction correction made before the frozen release build.

Calibrated fault copy omits the LOW remove_range before an overwrite. Initial
reopen passes, but repeated ID41 retains nibble15 rather than8. The real ordered
hit oracle FAILS ( exit101 ): faulty score999,853,056 versus correct996,433,920,
with a changed ordering relative to ID21. Thus the mutation oracle observes the
storage defect through returned results, not only byte inspection. No oracle or
allocation budget was weakened. Main private workspace fmt --check, strict
workspace/all-target/all-feature Clippy and13 tests pass. These are private
checks, NOT the root release gate or authorization to move the upstream pin.

SOURCE_STATE.json freezes source, unchanged runtime-prefix proof, executable,
model/query hashes and drivers; source/executable/shipping-file hashes are
rechecked after both full-size runs. RESULTS.json and SUMMARY.json retain per-file
allocated/apparent sizes at both moments; logs and SABOTAGE.json retain the fault.
Decision: standalone static storage and small mutation/checkpoint/reopen checks
are now positive, at near-identical space. Do not promote before complete quiet
elapsed comparisons; end-to-end encode/build, larger churn, WAL/crash recovery,
cold and served behavior remain separate open frames.


## 2026-10-16 -- Split-layout WAL recovery survives acknowledged and interrupted cross-shard writes

Private separate-process recovery experiment under
`.agents-workspace/tmp/scaled12-split-recovery-20261016/`.
No production code/API, upstream source, published revision or prior full-size
fixture changes. Private clean yesno44d44ee/rustc1.98.1, published pin9ed609f.
New executable6f36d4a1; the scoring runtime and standalone format helpers are
unchanged from the previous private study ( literal source-prefix/helper checks ).
New code constructs transactions, independent expected states and process probes;
no new unsafe implementation. No latency measurement or quiet-host requirement.

Use a fresh32-shard split-only database in EACH case. Model is deterministically
fitted from two synthetic directions; queries are the SAME four synthetic vectors
in every case ( positive, negative, alternating signs and one coordinate ). Start
with132 live rows: IDs0..128 plus65535/65536/65537. Mutation phases perform sign
changes, repeated ID41 in one batch, deletes including absent IDs, re-adds, filter
changes and2,048 additional rows, giving2,179 live rows. Cases with eight phases
repeatedly overwrite that state. No MIRACL/full-million-row crash result implied.

HIGH, LOW, LIVE and ATTR operations are in ONE Batch, across actual data shards
29/3/7/9. The private layout marker is on22; a TEST epoch witness on6 is updated in
the SAME transaction, never afterward. Recovery reads that witness to select the
independent expected WHOLE state. It then compares all four keys' actual bit images
and cardinalities, rejects unexpected keys, and checks complete ordered top-k.
A mixed replay with either old or new epoch must still match all planes/masks;
the witness does not relax the oracle to partial state. Expected state uses an
independent map of signed coordinates/tags and ordered put/delete semantics, not
values decoded from the recovered store. Scalar dots use those coordinates and
actual prepared weights; a separate newly built packed reference is also checked.

All writes use deferred checkpoints, but the hard limits remain. Assert checkpoint
sequence ZERO at READY, before attempted writes, after every acknowledged write,
after replay, and after all verifier queries. No explicit flush/checkpoint occurs.
This proves the result exercises WAL replay rather than the earlier checkpoint
fixtures. Writer and verifier are separate processes; SIGKILL never runs writer
Drop. One clean-exit case additionally checks that ordinary close still leaves
sequence zero. Model identity/layout is checked before any recovered row scoring.

Initial12-case matrix:
- ACK then SIGKILL at base, phase1 and phase8: all acknowledged state survives.
- Clean exit after phase8: same complete state survives without checkpoint.
- Eight kill-after-BEGIN cases (0/1/5/20ms, twice each ): no ACK, old state recovers.
  Critically, all eight have ZERO observed WAL-length growth. They interrupt the
  attempt but do NOT establish behavior during WAL I/O. Do not call them partial
  WAL-write tests.

Follow up with six distinct cases gated on actual WAL LENGTH growth instead of
a short delay. Three repetitions each kill at first observed growth >=1 byte and
>=16MiB ( about half the34,363,360-byte phase1 WAL delta from the ACK pilot ).
Poll every1ms with a5s bound; thresholds are TEST construction, not tuning constants.
All six reach their threshold: observed growth876,688/17,475,056/1,277,200/
17,182,592/1,589,496/17,172,512 bytes. Kill immediately after observing it, record
per-file sizes before/at/after kill and drain stdout to check whether ACK escaped.
None has ACK; ALL recover exact epoch0 with no mixed code/liveness/filter bits.
These establish interrupted WAL attempts with bytes present. They do not prove
that every unacknowledged write aborts: the verifier permits either COMPLETE state
for this ambiguous point, and would require new state if ACK had been observed.

Across18 healthy cases (17 SIGKILL, one clean exit ), every recovery has checkpoint
sequence0 and matches expected state. Scores:648 packed-versus-independent-scalar
ordered top-k checks plus7,776 split-versus-packed checks, zero mismatches. Test
k1/7/200, batch1/4, workers1/8 and All/Term5/NotTerm5, all three split arms
( merged, buffered and cooperative64 ). k200 also exceeds the initial132 live
rows. The same four query vectors are repeated; these are NOT8,424 unique queries
or new full top100 corpus checks. Complete key-image validation checks84,346
logical prefixes including absent/zero spans and8,517 live rows ACROSS repeated
cases, not8,517 distinct documents. Full-word comparison complements top-k by
catching wrong bits in rows below the returned cutoff.

Calibrate the observable after actual recovery. A separate fault WRITER omits
LOW clearing before overwrite, receives ACK1 with checkpoint0, then is SIGKILLed.
The HEALTHY frozen verifier reopens it through WAL replay and FAILS the ordered
RowHit oracle ( exit101 ): ID41 score999,853,056 rather than996,433,920, changing
its rank relative to ID21. The fault is not installed in the verifier or expected
state. This demonstrates that the cross-process recovery layer catches durable
code defects, beyond the source-only state-transition test. No oracle or allocation
budget changed. Logs and SABOTAGE.json retain both executable hashes/events.

Private workspace fmt --check, strict workspace/all-target/all-feature Clippy and
14 tests pass; tests include the inherited13 and an independent transition check.
These are NOT the root release gate or authorization to move the public pin.
SOURCE_STATE.json freezes source, executable, dependency and driver hashes and
rechecks source/executable/shipping files after both matrices; RESULTS.json,
OBSERVED-WAL.json and SUMMARY.json retain raw constructions and counts.

Scope: local process crashes with the OS/page cache alive. This is NOT power-loss,
fsync-hardware, replication or PITR validation, nor full-size churn/cold/served
performance. No new quiet elapsed attempt this turn. The small synthetic WAL/crash
frame is now positive; complete quiet elapsed, end-to-end encode/build, larger
churn, cold/served behavior and production integration remain before promotion.


## 2026-10-16 -- Streaming vector ingest reproduces both full fixtures; shared permutation needs an input oracle

Fresh timing retake, then actual fit/encode/ingest construction after that run
finishes ( no own build/encoding work competes with its timing cells ). Roots:
`.agents-workspace/tmp/scaled12-cooperative-retake4-20261016/` and
`.agents-workspace/tmp/scaled12-stream-ingest-20261016/`.
No production source/API, published pin, upstream source or original code-data
changes. Private clean yesno44d44ee/rustc1.98.1, published pin9ed609f.

Retake reuses frozen cooperative executable a6b4f93d/source42b1d21a. Same reopened
co-resident EN/e5 and JA/ruri stores, first32 queries each, k100, batch16/1,
coarse8/fine1 for frontiers, packed12/merged controls. Freeze eight3.9GHz fast
cores5/6/7/8/15/16/17/19 once. Same host/every-core>=85% idle and disk bi+bo<20000
at BOTH edges, three complete passes/cell, all four arms in both opposite complete
orders, no partial-cell pooling. Of64 prospective cells22 time,15 individually
qualify. ONE complete group qualifies: EN batch16, third forward attempt. No
complete reverse or Japanese group. Warmups/trials check4,160 complete top100
lists through2,030 requests over the SAME64 distinct query vectors.

That SINGLE group's wall ms/query, median ( three-pass range ):

| arm | median | range |
| --- | ---: | ---: |
| packed12 | 2.829 | 2.823-2.845 |
| merged bound | 1.772 | 1.769-1.776 |
| buffered8*k | 1.976 | 1.963-2.388 |
| cooperative64 | 1.849 | 1.827-2.181 |

PROVISIONAL: not a qualified speedup/regression comparison without the opposite
complete order. In this group merged is faster than either frontier. Do not
promote cooperative selection or replace merged on these data, and do not combine
these cells with the earlier Japanese group or different executable/affinity.

Prior standalone directories were COPIED codes, not a fresh quantizer-to-store
build. New private builder refits Scaled12 from all50,000 original fit rows per
corpus and ASSERTS exact equality with the previous model bytes. Re-read normalized
precomputed document FP32 vectors in bounded tiles, encode with eight scoped
workers and concatenate worker results in input order. Models reproduce exactly
on BOTH EN/e5 and JA/ruri. This covers vector quantization/store construction,
not embedding-model inference or corpus download.

Tile size42*64=2,688 follows lcm(14 packed rows,21 HIGH rows,42 LOW rows ); it is a
construction batch, NOT a measured throughput optimum. Each native batch contains
ALL row planes and LIVE/ATTR changes for that tile. Native LIVE/ATTR masks OR into
existing chunks at crossing65,536 boundaries. Fresh-only tile starts must align
to42 rows; this is NOT a replacement for the arbitrary-update writer. Packed and
split stores share the SAME encoded tile; native commit order alternates per tile.
A completion/model marker is written only after all split tiles; no public META
or FWD is written there. Document floats are transient input and are not persisted.
At most2,688 document vectors are buffered per tile; this is an input-count bound,
NOT an RSS/total-store-memory bound ( byte and float buffers coexist and storage
memtables have their own policy ). Fit input is released before document ingest.

Both full-size builds complete in373 tiles: EN1,002,235 and JA1,001,508 rows.
Maximum native batch operations are196 for BOTH formats, including mask-boundary
cases. In both corpora both stores checkpoint once automatically before final
flush and finish at sequence2; deferral does not evade the hard ceiling. Reopen
in separate verifier processes. Check fresh packed FWD/LIVE/ATTR word-for-word
against the independently built ORIGINAL fixture, not merely against the fresh
split store that shares its encoder. Compare143,190 native prefixes total and
exact model metadata. Then recombine every split row and compare with fresh packed:
ALL2,003,743 rows are identical after reopen in both checks. This catches changed
quantization, document order and ID binding, not only representation equivalence.

Reopened query checks add2,304 COMPLETE ordered top100 comparisons: first32 queries
per corpus, batch1/16, workers1/8, All/Term5/NotTerm5, merged/buffered/cooperative64
split arms against the separate fresh packed control. ZERO mismatches. This is64
query vectors, not another full799/860 query sweep. Public Index::open refuses
both split-only stores, and the private marker binds the correct model/layout.

Important calibrated blind spot. A fault copy reverses the ENTIRE encoded tile in
BOTH serial and parallel modes. The new14-test workspace's focused serial/parallel
and reopened packed/split test still PASSES, because both share the permutation.
Construct a separate98-vector prefix from the actual EN file, using the full fit
file and unchanged model, then fresh healthy and faulty pairs. The HEALTHY reader
also passes ALL1,152 packed-versus-split top100 checks on the faulty pair: correct
code scores agree while input vectors have silently acquired the wrong IDs.
The independent healthy persisted-input reference FAILS on FWD prefix0 ( exit101 ).
The fault is real, not weakened by aggregation; equivalence simply cannot establish
input identity when both arms share its encoder. Keep that third reference. Added
this durable distinction beside path equivalence in TESTING.md. No oracle or
allocation budget was weakened.

Main private workspace fmt --check, strict workspace/all-target/all-feature Clippy
and14 Rust tests pass. The new test also covers98 rows through42/42/14-row tiles,
partial final row groups, persisted filters and workers1/8. New executable0c4c2dad;
scoring runtime and standalone helper source are byte-identical to the preceding
private version, checked before build. No new unsafe implementation. SOURCE_STATE
records source/executable, full corpus/fit/query hashes checked against manifests,
model bytes, drivers and logs. Source/executable/shipping-file hashes rechecked
at the end. These private checks are NOT the root release gate or a pin verdict.

No build/ingest throughput claim: construction has no quiet gates, one shared
encoder feeding two stores and one ordered paired run. Raw phase seconds remain
labelled unqualified in BUILD.json, rather than becoming two end-to-end timing
arms. The vector-to-store correctness gap is now closed for these two fixed
corpora; encoding uses bounded input tiles. Before production promotion: complete
quiet opposite-order elapsed comparison, independently qualified build costs,
large churn, cold/served behavior and production integration. Preserve the merged
control; no evidence yet warrants replacing it with the cooperative frontier.


## 2026-10-16 -- Full-size split-layout churn preserves old snapshots and reopened ranks

Construction: `.agents-workspace/tmp/scaled12-large-churn-20261016/`, a new
private workspace cloned from the standalone study. Fresh packed-only and
split-only stores are copy-built from each fixed EN/e5 and JA/ruri fixture;
original stores and previous measured pairs are preserved. D384, namespace7,
same fitted Scaled12 models and integer weights; split remains signed8 HIGH
plus unsigned4 LOW for the SAME12-bit coordinates. Original source snapshots
supply persisted donor codes. No document floats enter this experiment.
Private yesno stays clean at44d44ee751a2dc5e65b47b7a83fe992900f484a4;
public YESNO_REVISION stays9ed609f. Release executable f9c6788c, source and
executable frozen before either full run, rechecked afterward. Scoring runtime
before main is byte-identical to the prior standalone study; new code is private
mutation assembly, independent validation and orchestration, with no new unsafe.

For EACH corpus, phase1 overwrites131,040 IDs using the next original donor in
its14-row packed prefix, inverts their initial term5 membership, then deletes
65,520 IDs. Every overwritten code is measured nonidentical to its initial code;
this is actual update work, not an idempotent re-put. Phase2 re-adds16,380 deleted
IDs from a different donor with term5 iff ID is divisible by5. It then puts each
of the first42 IDs TWICE in the same batch, with different donor shifts and term5
iff ID is divisible by3. Final donor must win. Writes use bounded2,688-ID tiles
and one native Batch per layout per tile, with HIGH/LOW/LIVE/ATTR together.
Bulk clear/set images overwrite each row in INPUT ORDER, rather than ORing set
images for repeated IDs. Phase1 has74 paired batches, phase2 has8; maximum196
native patch operations/layout. Both phases explicitly checkpoint while earlier
snapshots remain held. These are correctness construction sizes, not tuned
performance constants or ingestion throughput measurements.

Six state views per corpus pass: latest after phase1; original snapshot after
phase1; latest after phase2; held phase1 and original snapshots after phase2;
then latest after dropping ALL handles for the two mutated stores and reopening
both. Original donor reference is a separate source DB, so it does not keep the
mutated DB open. Initial rows:1,002,235 EN and1,001,508 JA. Phase1 live rows:
936,715/935,988; phase2 and reopened live rows:953,095/952,368.

Independent state expectations are derived directly from ID and phase, not from
the writer's patch images or mutation list. ALL row positions are compared with
the appropriate original donor ( or zero for deleted packed rows ), LIVE and
term5 bits checked, and every live split row recombined against packed. A
separate native HIGH/LOW traversal checks ZERO storage for every dead row:
query parity would skip those rows behind LIVE and miss incomplete deletion.
Across six views this checks12,022,458 row-state positions; only2,003,743 initial
row identities are distinct. First16 real queries/corpus, batches1/16,
workers1/8, all/tag/not filters, and merged/buffered/cooperative64 split arms
produce6,912 COMPLETE ORDERED top100 comparisons against the production packed
control, zero mismatches. These are32 distinct query vectors repeated across
states and paths, not6,912 distinct queries. Both full runs exit0; CHURN.json
carries counts and frame.

New129-row regression covers native14/21/42-row boundaries, partial final chunks,
held snapshots, mutations, repeated IDs and reopen, with k200 exposing every
live hit. Calibrated fault: for LOW only, OR each new set row into the prior
image instead of replacing it. Initial population, first overwrites and old
snapshot checks pass; the HEALTHY invariant fails on LOW id0 in the reopened
final state ( exit101 ). This specifically catches the bulk repeated-ID defect,
not just a source-text mutation or cardinality difference. Fault sources/logs
are separately hashed in SABOTAGE.json. Private fmt --check, strict workspace
all-target/all-feature Clippy and14 tests pass. SOURCE_STATE.json/CHECKS.json
record sources, executable, input query/model hashes, logs and final checks;
shipping scaled.rs/Python extension hashes remain unchanged. These private
checks are NOT a root release gate or upstream pin verdict.

Elapsed decision remains OPEN. A separate narrowed retry at
`.agents-workspace/tmp/scaled12-cooperative-focus-20261016/` requests batch16
and only packed12, merged and cooperative64, same frozen a6b4f93d binary,
three passes and both complete opposite orders. BOTH initial eight-core
selection preflights fail ( host idle23%/2%, minimum core idle0% ); zero timing
cells launch. Thresholds remain host and every pinned core at least85% idle,
vmstat bi+bo below20,000 at BOTH edges. This retry precedes the churn processes;
we do not time against our own correctness workload. No latency/build/space
claim follows from these churn runs. Large-churn correctness is closed for
these two fixtures; quiet elapsed, qualified independent build cost, cold/served
behavior and production integration remain before promotion. Preserve merged
as the control; do not select cooperative on the existing provisional group.


## 2026-10-17 -- Served split queries pass; whole-key cursors amplify traffic

Construction: `.agents-workspace/tmp/scaled12-served-20261017/`. Private
split kernels are generalized from YesnoSnapshot to SetSnapshot; arithmetic
and selection bodies are byte-identical after normalizing those parameter
types and module declarations. Separate yesnod process alone opens each
split-only directory from the actual vector-ingest study; the client opens
ONLY its separate packed directory as the production scoring oracle. Same
D384 models, namespace7, EN/e5 1,002,235 rows and JA/ruri 1,001,508 rows.
Clean private yesno44d44ee, Rust1.98.1; daemon rebuilt with --locked from that
source. Daemon is a DEBUG build: no remote latency claim. Public pin unchanged.
Configure32 handles,2 lanes,64 blocks so eight workers' explicit cursor opens
fit. This is not a claim about the default four-handle configuration. Wait for
HTTP /readyz, not socket existence: the channel listener appears before the
DB is available. An initial socket-only readiness attempt correctly received
Unavailable; preserve it under startup-not-ready, then fix the harness.

A private transparent frame bridge relays the real SCM_RIGHTS descriptor in
arena mode and forwards official decoded/re-encoded frames. Shipped PeerStore
and upstream Client retain handshake, snapshot and arena ownership. Counters
record request/response wire lengths and descriptor-defined lane payloads.
Arena lane payload is SHARED-MEMORY POPULATION, not socket/network traffic;
inline payload is already in response wire bytes and must never be counted
twice. No new unsafe implementation. Count before forwarding so completed
client calls observe their complete response counts.

All192 COMPLETE ORDERED top100 comparisons pass: first TWO queries/corpus,
batches1/2, workers1/8 sharing ONE peer snapshot, all/tag/not filters,
merged/cooperative64 arms, arena/inline. Only FOUR distinct query vectors:
this is a served-path pilot, not a full-query or concurrent-writer sweep.
Each actual daemon shuts down cleanly. Private13-test workspace, fmt --check
and strict all-target/all-feature Clippy pass; dependency yesno-flight emits
three existing feature-selection dead-code warnings. No lint was suppressed.
Models/layout are checked on the same peer snapshot; split has no public
META/FWD. SOURCE_STATE.json records frozen sources, binary, daemon, driver,
query/model hashes and post-run checks; production files are unchanged.

Decisive traffic finding. A separate HIGH-only walk visits the same entire key
with1 or8 disjoint workers and obtains identical checksums. EN requests47,726
chunks in either case, but the server populates47,726 chunks (390,971,392B )
for one worker versus215,022 (1,761,460,224B ) for eight. JA is47,691 versus
214,859 (390,684,672 versus1,760,124,928B ). Both transports reproduce these
counts. PeerSnapshot has NO bounded-lane override; its inherited prefix-range
method opens a full-key cursor. PeerLanes advances from zero to the requested
worker prefix. For64-block batches, the measured total exactly equals
SUM min(total_prefixes,64*ceil(worker_hi/64)), including read-ahead. The
4.5-fold payload amplification is measured, not inferred from wall time.
It does NOT establish a4.5-fold latency ratio.

Selective fine reads have a related gap. Current LaneCursor has no seek, so
asking a held LOW lane for a distant candidate prefix traverses all intervening
prefixes. Seed and refine each open a cursor. For the first EN query, Tag,
one worker, cooperative reports47,726 logical HIGH and411 logical LOW chunks;
the bridge records95,205 delivered blocks and779,919,360B of lane payload.
Grouping candidates per prefix saves repeated scoring, but cannot save served
bytes while the cursor must walk every gap. Bounded worker opens alone would
not fix those internal gaps. Source review confirms LanesAcquire carries only
snapshot+keys and KeyLanes::new opens whole-key streams. Queue a versioned,
negotiated bounded/seek or ascending-prefix gather seam upstream; no original
upstream source was edited and no prescription is represented as delivered.

Haiiie-side A/B using existing methods:
`.agents-workspace/tmp/scaled12-mask-traffic-20261017/`. After the served runs
close, start a fresh separate yesnod for each corpus/transport. On ONE snapshot
compare load_block's paged ordinals with a held two-lane LIVE/ATTR5 cursor.
Verify every bit, including padded tails, against independent dense-LIVE and
ID-divisible-by8 expectations. All256 full mask-image comparisons pass across
four cases. Reading ALL16 blocks of BOTH masks takes306 SnapshotLoad requests
and9,994,794B response wire data on EN; held native lanes take3 requests and
128,152B response-side boundary data in arena (408B response wire plus127,744B
arena payload ),128,156B inline. JA is9,987,522B versus127,970/127,974B.
This is about78-fold response-byte and102-fold request reduction for this
whole-mask read, NOT a query or latency speedup. Scratch uses bounded reused
mask storage, not a corpus-sized preloaded mask table. Private fmt, strict
Clippy and its one counter test pass. A calibrated counter fault charging
EVERY lane as8192B fails:32,768 versus the correct8,206 for a mixed bitmap/
array/run/absent frame. The same counter source is used in both workspaces.

Next: hold native LIVE/ATTR lanes per worker with exact addressed fallback if
handle acquisition is unavailable; account for extra handles before promotion.
Test a one-pass LOW refinement arm against seed/refine: it may trade a few
more exact dots for one fewer long walk. Actual prefix seeking needs upstream;
do not hide it with fresh opens per candidate. Preserve exact fallback and
smaller-ID ties. Cold behavior, full served sweep and qualified served latency
remain open, along with production integration. These byte counts justify the
next experiments, not a deployment claim.

## 2026-10-17 -- A qualified single-worker split comparison; cooperative does not consistently win

The fresh eight-worker retry at
`.agents-workspace/tmp/scaled12-cooperative-focus-20261017/` fails BOTH initial
selection preflights: host idle84%, minimum candidate-core idle0%, no timed
cells. Instead run a SEPARATE one-worker frame at
`.agents-workspace/tmp/scaled12-cooperative-single-20261017/`, after all served
and mask processes finish. Same frozen a6b4f93d executable and42b1d21a runtime,
same fixed two co-resident packed/HIGH/LOW fixtures and first32 queries/corpus,
k100, M=8*k=800 plus one discarded witness, capacity64, batch16. Select ONE
quiet3.9GHz core once ( CPU7 ) and pin parent/children to it. Every arm uses
ONE worker, including coarse and fine. Query preparation, open and cached
production oracle are outside the timer; lane reads, scoring, selection,
refinement and output are inside. Frontier CPU profiling overhead remains.

All12 cells qualify at BOTH edges with host and actual pinned core at least
85% idle, vmstat bi+bo below20,000, three complete32-query repetitions/cell.
Each corpus gets one complete forward AND one complete reverse three-arm
group; no pooling partial groups. All1,536 complete ordered top100 checks,
including warming calls, match;64 distinct vectors and96 batch requests.
Median ms/query within each cell:

| corpus / arm order | packed12 | merged split | cooperative64 split |
|---|---:|---:|---:|
| EN/e5 forward | 19.263 | 17.011 | 14.146 |
| EN/e5 reverse | 19.265 | 11.942 | 14.101 |
| JA/ruri forward | 19.162 | 13.726 | 13.111 |
| JA/ruri reverse | 19.235 | 13.734 | 15.915 |

Both split arms beat packed in EVERY matched group in this ONE-worker batch16
frame (1.13-1.61x for merged,1.21-1.46x for cooperative ). The cooperative/
merged winner flips with order on BOTH corpora. EN merged changes17.01 to11.94;
JA cooperative changes13.11 to15.91 despite all edge gates passing. Treat that
variation as unresolved, not as a measured cache/frequency explanation. Do not
average it away or select cooperative from it. Retain merged as the control.
This closes one-worker elapsed evidence for the fixed32-query subset only;
it neither qualifies the pending EIGHT-worker comparison nor predicts served
performance or FAISS/HNSW superiority. No new model/format/scorer code or tuning
constant lands. Source/executable/driver hashes are frozen and rechecked in
SOURCE_STATE.json; SUMMARY.json and ELAPSED.json preserve every pass and gate.


## 2026-10-17 -- Held masks remove query paging; optional cursors must not starve data workers

Construction: `.agents-workspace/tmp/scaled12-held-masks-20261017/`.
Add a worker-local Reader holding LIVE and, when filtered, ATTR5 lanes on the
SAME query snapshot. Its caller-owned current/lookahead masks are reused.
Ok(None) from cursor acquisition preserves addressed load_block reads; errors
are NOT treated as missing cursors. Reading ATTR after LIVE can fail and must
return that error, not score a partially resolved filter. Merged and coarse
frontier workers use the Reader; integer arithmetic, top-k, fine refinement
and exact certification/fallback stay unchanged. MASK_INTEGRATION.diff records
the small worker changes. No shipping Rust or format/pin change; no new unsafe.
Clean private upstream44d44ee, Rust1.98.1, same models and fixed D384/namespace7
fixtures as the previous served pilot. Debug yesnod plus counting bridge:
correctness and traffic only, no elapsed measurement.

The full32-handle pilot passes196 complete ordered top100 comparisons in
arena/inline over both1M-row corpora. That is the previous192 normal cases
( batches1/2, workers1/8, all/tag/not, merged/cooperative64, TWO queries/corpus )
plus FOUR real capacity controls. Each capacity control reserves30 actual
server cursors first: the one-worker merged query can open HIGH/LOW but its
optional mask cursor is refused. It returns the exact filtered top100 through
addressed reads; after releasing those reservations, all normal cells open
native masks with ZERO mask fallbacks and ZERO SnapshotLoad requests. There
are only FOUR distinct query vectors. All daemon processes shut down cleanly.
This is a warm served-path pilot, not a full query/concurrent-writer sweep.

Compare matched first-query Tag/one-worker/merged cells against the frozen
previous served run; logical HIGH/LOW counts are identical in every single-
worker pair. EN requests1716 ->1127, SnapshotLoad592 ->0. Arena response wire
bytes fall20,568,906 ->1,235,426, but TOTAL response-side boundary bytes only
607,025,994 ->587,820,258 (3.16% ), because HIGH/LOW payload still dominates.
The inline totals are607,030,470 ->587,824,738. JA requests1710 ->1121 and
boundary bytes603,645,664 ->584,454,290 arena,603,650,116 ->584,458,746 inline
(3.18% ). Thus about34% fewer requests in these filtered ONE-worker examples,
not78-fold query improvement. The earlier78x result was the isolated whole-
mask read. Arena totals add descriptor-defined shared-memory payload ONCE to
response wire bytes; inline totals already include that payload. Eight-worker
HIGH traversal still has the measured4.5x amplification. Do not transfer these
traffic ratios to latency or pool parallel cells with different pruning work.
SUMMARY.json retains matched fields and each boundary definition.

Private fmt --check, strict workspace/all-target/all-feature Clippy and16 tests
pass. Sparse mask tests distinguish every prefix around65535/65536/131072,
repeat a lookahead prefix, read an absent block, retain old snapshots across
attribute/deletion changes and verify after reopen. Forced declined cursors
and native cursors match independent expected bit images. Separate opening-
expiry and mid-read expiry tests preserve errors instead of falling back.
A wrong-ATTR-lane fault passes the All case but the complete reopened query
oracle fails: [] versus unique DocId17/score999959520. This calibrates actual
returned rankings, not only a Reader unit assertion. Source and logs are
pinned in SABOTAGE.json, exit101.

Allocation guard: `./.agents-workspace/tmp/scaled12-held-masks-20261017/allocation/`
uses a BYTE-IDENTICAL Reader and the existing testkit Counting allocator,
without a new unsafe implementation. Persist/reopen96 varied sparse/range/
bitmap-shaped mask prefixes, compare8 versus96, helper versus raw reads of
identical native lanes; all mask images are checked. Two complete passes:
All raw/helper39/39 ->336/336; Tag and NotTag81/81 ->859/859. ZERO excess
prefix growth is allowed: Reader adds no heap storage per prefix. This does
NOT mean upstream reads allocate nothing. The guard's three copied helper
regressions, fmt and strict Clippy pass. Inject one black_box 8KiB Vec into
Reader::read: masks remain exact, then the guard fails at All39/47 ->336/432,
excess growth88, exit101. No existing budget is raised. Counts and code hashes
are retained with the source-frozen allocation probe.

Review catches a resource edge BEFORE promotion. Optional masks can steal slots
from a later worker's REQUIRED data cursors. A per-worker Ok(None) fallback is
insufficient: eight merged workers need16 primary handles; letting early
workers also take masks can make a later HIGH/LOW open fail at cap16.
A follow-up `.agents-workspace/tmp/scaled12-mask-budgets-20261017/` introduces
an all-or-none optional policy; final same-session version is
`.agents-workspace/tmp/scaled12-mask-session-20261017/`.
Worst-case handles = workers * (primary_per_worker + ceil(mask_keys/max_lanes)).
Merged uses2 primary handles/worker; coarse frontier1. The bound is a resource
invariant, NOT an empirically chosen threshold. Advertised limits come from
the QUERY CONNECTION'S own greeting, captured by the scratch bridge; resetting
traffic counters preserves those immutable limits. The intermediate second-
handshake probe is retained, but production must not take another connection's
limits as authoritative for an existing snapshot session.

Final17-test workspace, fmt and strict Clippy pass. A small-cap exhaustive
adversarial schedule gives an early worker all its optional slots before the
next gets data; a targeted faulty allow at cap16 fails with "primary data
starved" ( exit101 ). Real EN/e5 eight-worker Tag queries, caps16 and24,
arena and inline: all EIGHT complete ordered top100 comparisons match. At16,
merged deliberately declines all eight mask cursors and preserves its16 data
handles; cooperative fits8 HIGH+8 mask handles. At24, both use native masks.
The same Reader is byte-identical to the full pilot and allocation guard.
SOURCES/RESULTS/CHECKS and post-run hashes preserve the incremental frames:
196 checks and16 tests belong to the full32-handle pilot;8 checks and17 tests
to the final greeting-budget pilot. Do not describe them as one frozen binary.
Existing feature-selected yesno-flight dependency warnings remain; no lint or
oracle is suppressed. Private upstream and shipping-file hashes are unchanged.
These are scratch-workspace checks, not a root release gate or pin verdict.

Scope before production: this policy assumes ONE active query on its snapshot
and no unrelated held cursors. Concurrent queries sharing one session need
real reservations or safe primary-data fallback. It does not make eight
merged workers fit a default four-handle server. Current scratch workers still
unwrap errors; public retry/error integration is not supplied by this study.
No served latency result, cold result or new model/accuracy claim. Existing
phase open/scan attribution also needs review before timing new mask opens.
Next test one-pass LOW refinement versus seed/refine's two long walks, and
prepare the upstream bounded/ascending-prefix seek seam. Preserve exact fallback,
small-ID ties and the merged control. Raising server defaults is not the fix.


## 2026-10-18 -- One LOW walk reduces served bytes, but loses seed/refine's strong arithmetic cutoff

Continued the exact Scaled12 HIGH8/LOW4 experiment, not an independent Scaled8
quantizer. For the SAME stored12-bit codes, score = coarse + LOW correction;
coarse =16*sum(weight*HIGH), and upper_extra =15*sum(positive weights).
Keep the existing top-(M+1) coarse frontier, M=8*k=800 at k100. The additional
witness certifies omission only when its upper bound is STRICTLY below exact
kth; equality, partial heaps and failed certificates retain exact fallback.

Two separate frozen scratch workspaces, unchanged clean private yesno44d44ee,
rustc1.98.1, unchanged shipping source hashes:
`.agents-workspace/tmp/scaled12-low-once-20261018/` scores all M retained
candidates in ONE ascending-prefix LOW walk instead of seeding k then refining
eligible remaining candidates through a SECOND cursor.
`.agents-workspace/tmp/scaled12-low-bound-20261018/` preserves both controls and
adds a local full-exact-heap bound during that single walk. Skip a dot only if
coarse+upper_extra < current exact kth. A full local heap suffices before
merging workers' top-k sets; equal upper bounds remain eligible. This adds no
buffers. Candidate task storage was already reserved at M*query_count in the
old algorithm. No allocation budget is raised; the held-mask Reader is byte-
identical to the previous calibrated allocation guard. No new whole-query
allocation measurement is claimed.

Construction: EN/e5-small1,002,235 rows/799 queries and JA/ruri-v3-70m1,001,508/
860; D384, namespace7, k100. Reopen original co-resident packed/HIGH/LOW stores
for native validation. Production packed12 is the ordered (id, integer score)
top100 oracle. All available queries run in batches up to16, eight coarse
workers/one fine worker, under All, Term5 and Not(Term5). Add first16 queries
at one worker, first/last singles, and first16 with M=k to force fallback.
The two-pass/unbounded-one-pass frame passes10,362 complete checks,9,954 of
them main-sweep checks. The separate bounded frame passes5,589, including
4,977 main-sweep checks; its extra controls compare all THREE arms in the same
binary. All4,977 normal query/filter cases certify without fallback in each
frame; all96 forced small-budget cases invoke it. Distinct main input vectors
are799+860, not the sum of repeated checks. The baseline and bounded frames
must not be described as one binary or a joint timing run.

Logical LOW dots over the entire available-query/filter sweeps, counted inside
these private scorers, not elapsed time ( first two columns from the first
frame; bounded from the second, on identical codes/queries ):

| corpus/filter | seed/refine | one-pass all | one-pass bounded |
|---|---:|---:|---:|
| EN All | 261,420 | 639,200 | 483,086 |
| EN Term5 | 246,477 | 639,200 | 464,395 |
| EN Not(Term5) | 262,474 | 639,200 | 482,365 |
| JA All | 189,501 | 688,000 | 402,535 |
| JA Term5 | 178,262 | 688,000 | 386,090 |
| JA Not(Term5) | 189,907 | 688,000 | 401,646 |

Scoring all retained candidates costs2.44-3.86x seed/refine's LOW dots. The local
bound removes24-27% of those dots on EN and41-44% on JA, but still loses to the
strong floor obtained by scoring the coarse top-k first. This is LOW work,
not a whole-query CPU multiplier.

Separate-process served construction: actual vector-ingested standalone pairs
from `.agents-workspace/tmp/scaled12-stream-ingest-20261016/`; yesnod alone
opens split, reference alone opens packed. Frozen debug yesnod means NO latency
claim. Actual query-connection greeting advertises32 handles,2 lanes,64 blocks;
exclusive query snapshot, no unrelated held cursors. Both corpora, arena and
inline, batches1/2, coarse workers1/8, fine1, three filters, plus M=k controls.
First frame160 ordered top100 checks; three-arm frame240; all exact. Each uses
only FOUR distinct query vectors, repeated across configurations. Typed-frame
bridge counts encoded response bytes and descriptor-defined populated arena
bytes. Inline already includes payload; NEVER add it twice. Requests are
counted separately, excluded from the following response-byte totals.

Normal one-pass cells reduce response boundary bytes24.12-25.00% with one coarse
worker and8.70-9.08% with eight, in BOTH transports. Bounds do not change those
bytes: the same retained prefixes are still walked, even where dots are skipped.
For EN first TWO queries/Term5/one worker, arena response boundary783,717,633
->587,820,258 B; inline783,723,605 ->587,824,738 B. Arena totals include shared
arena writes, not that many socket bytes. The gain is smaller at eight workers
because the prior whole-key HIGH replay remains unchanged. No server default,
public API, format, model or accuracy claim changed.

Each private workspace passes fmt, strict workspace/all-target/all-feature
Clippy and17 tests. Existing feature-selected yesno-flight dependency warnings
remain; no suppression. Extended reopened mutation/filter/partial-k tests also
exercise bounded fine-worker partitions; reversed query slots retain mixed
certified/failed batches. Two calibrated faults: bypass only one-pass discarded
certification -> wrong discarded LOW-only winner, oracle fails, exit101. Use
coarse alone as a fine upper bound and prune equality -> wrong RETAINED LOW-only
winner when all100 rows fit M=128 and no discarded witness exists, oracle fails,
exit101. That latter case cannot be repaired invisibly by fallback. Both failures,
source diffs, native/served drivers, models/queries, binaries and post-run hashes
are retained in SOURCE_STATE/CHECKS/COUNTS/RESULTS/SABOTAGE artifacts.
These are private workspace gates, not a root release gate or a new upstream pin.

A new single-worker batch16 four-arm elapsed retake waits for BOTH native sweeps
and both served matrices to finish, then requires host/every pinned core>=85%
idle and bi+bo<20,000 at BOTH edges, three complete32-query passes, both full
opposite arm orders per corpus. Both initial fast-core preflights fail: host
idle6/5%, disk32,720/57,412 blocks/s; even proposed best cores are below13% idle.
ZERO timing cells launch. Do not turn the byte reductions into latency gains
or transfer earlier one-worker timings onto either new binary.

Next experiment: copy only retained candidates' LOW rows during one ordered
walk, then retain seed/refine's original two arithmetic phases in that bounded
cache. UNMEASURED idea; raw LOW row capacity at this frame is
800*16*24*8 =2,457,600 B ( excludes metadata/allocator overhead ), independent of
corpus size. It may recover the strong seed cutoff without a second transport
walk. Must calibrate its cache/ID association and allocation-growth oracle.
Bounded/ascending-prefix upstream cursors remain necessary to remove HIGH replay
and LOW gap walking; a prescription still needs its working implementation and
benchmark. Public error/retry integration, concurrent session reservations,
root gates, cold and qualified eight-worker/build measurements remain open.


## 2026-10-18 -- Retained LOW cache combines one-pass traffic with seed/refine dot counts

Implemented the previously unmeasured bounded cache in
`.agents-workspace/tmp/scaled12-low-cache-20261018/`. It copies only retained
candidates' LOW row words in ONE ascending-ID/prefix walk, addresses copies by
query/coarse rank, then scores the coarse top-k seeds and applies the original
FIXED seed cutoff to remaining candidates in memory. Unlike the previous
one-pass local bound, it recovers seed/refine's exact dot count. The terminal
M+1 discarded witness, strict certification, small-ID ties and active exact
fallback remain unchanged. Integer copies own their bytes; no borrowed container
or lane descriptor escapes a callback. The cache is per query batch, not reused
across snapshots/requests. These are still original Scaled12 codes split into
signed HIGH8/unsigned LOW4; neither quantizer nor model changed.

This is a complete private algorithm variant, not an I/O-only timing ablation:
cached fine scoring uses direct serial heap updates rather than the old fine
worker's local heap plus merge. Both have the SAME seed set, fixed admission
floor, LOW dots and final ordered results. Copy/sort/heap overhead still needs
elapsed measurement. Geometry is the D384 fixture ( 24 LOW u64s,42 rows/prefix );
this is not yet a generic public format/reader implementation.

Construction/pins: rustc1.98.1, unchanged clean private yesno44d44ee, same native
co-resident packed/HIGH/LOW stores and separate-process standalone pairs as the
preceding study. Shipping scoring-source hashes and YESNO_REVISION are unchanged.
EN/e5-small1,002,235 rows/799 prepared queries; JA/ruri-v3-70m1,001,508/860;
namespace7,k100,M=8*k, query batches up to16, coarse workers8/fine1; All, Term5,
Not(Term5). Native packed12 production scoring is the full ordered (id, integer
score) top100 oracle. ALL available queries compare seed/refine and cached arms,
with identical LOW dot counts and fallback bitmaps on EVERY batch. This passes
10,566 complete comparisons,9,954 main-sweep checks across4,977 query/filter
cases; distinct main query vectors are799+860. Add first16 at one worker,
first/last singles and M=k controls comparing also the prior local-bound arm.
All96 deliberately small-budget query/filter cases require fallback and remain
exact; normal M=8*k cases all certify. Main LOW dot totals for baseline AND
cached are EN261,420/246,477/262,474 and JA189,501/178,262/189,907 for
All/Term5/Not(Term5). No extra LOW dots remain relative to seed/refine.

Memory is bounded by retained rows, not corpus size. Observed maximum per-batch
raw cache payload is12,800*24*8 =2,457,600 B, with204,936 B of output bases and
sorted input-plan entries. These are requested row/plan bytes, NOT RSS or total
query memory; allocator overhead, stack/Vec headers, coarse state and mapped
store pages are excluded. The input plan is freed after gather. The old unused
M*query_count fine-task buffer is not allocated on the cache arm.

Independent cache association oracle: persist/reopen varied original packed
codes at IDs0/17/41/42/43/84/127/65535/65536/65539; permute ranks differently in
two queries sharing IDs, include an empty query and budgets0/1/3/10/100. Check
EVERY cached LOW word against original packed-code extraction, not against
another cache. Existing reopened mutation/filter/partial-k, discarded LOW-only
winner, discarded equality/smaller-ID and mixed fallback/query-slot tests now
include the cache. Main private workspace passes fmt, strict workspace/all-target/
all-feature Clippy and18 tests. Existing selected-feature yesno-flight dependency
warnings are unchanged; no suppression, new unsafe or production Rust edit.

Allocation probe `.agents-workspace/tmp/scaled12-low-cache-20261018/allocation/`
compiles the BYTE-IDENTICAL cache helper and existing testkit Counting allocator.
Hold192 retained rows fixed in two permuted/shared-ID query lists, spread over8
versus96 persisted bitmap prefixes; compare raw held-lane reads of identical
prefixes against cache gather. Both complete passes: raw36 ->304 allocations,
cache39 ->307. Exactly THREE extra cache allocations at both sizes; ZERO excess
per-prefix growth is allowed, no budget raised. All copied words are checked
against independently generated varied block words. Raw payload36,864 B and
plan3,096 B remain fixed. A second test verifies absent LOW keys/rows, old versus
new snapshots, copied values after the source snapshot drops, then clears and
REOPENS before checking zero rows. Probe fmt/strict workspace Clippy/two tests
pass. This measures the cache helper relative to the same provider, not all
query allocations or zero-allocation upstream traversal.

Calibrations, each failing with exit101 on its actual observable: rotate copied
output slots -> independent q/rank/ID word oracle fails ( first q0/rank0,
id65539 ). Add one black_box8KiB Vec per visited prefix -> all words still match,
then allocation guard fails: raw36 ->304, faulty cache47 ->403, extra growth88.
The latter is rerun with the final two-test probe source. An initial injection
string mismatch aborts under set-e BEFORE cargo, so no uninjected pass is used
as sabotage evidence. Hashes, exact mutations and logs are retained. No oracle
or allocation allowance is weakened.

Served construction: real separate debug yesnod, standalone vector-ingested
split pair only on server, packed reference only on client; no direct split DB
open by client. Actual snapshot-connection limits32 handles/2 lanes/64 blocks,
exclusive query snapshot/no unrelated cursors. Both corpora, arena/inline,
batches1/2, coarse workers1/8, fine1, three filters and M=k controls. All240
complete ordered top100 comparisons pass, but only FOUR distinct query vectors
are used. Across all52 matched three-arm groups, cached LOW dot counts equal
seed/refine and its request counts, request bytes, response bytes, populated
lane bytes and returned block counts equal the prior one-pass local-bound arm.
Normal response-boundary reduction versus seed/refine remains24.12-25.00% at
one coarse worker,8.70-9.08% at eight. Arena figures add populated shared-arena
writes to socket responses; they are not all socket bytes or arena resident
size. Inline payload is counted once; request bytes are excluded from these
response totals. The unchanged repeated HIGH walks still limit eight-worker
savings. No server defaults change.

After all correctness/growth/fault jobs finish, the new four-arm one-core batch16
retake ( packed, seed/refine, cached, one-pass local bound ) again launches ZERO
timing cells. Both preflights fail CPU quietness: host idle11/10%, best proposed
fast core16.2/15.4%; disk36/576 blocks/s PASSES. This differs from the preceding
frame where disk failed too. Gate still requires host AND actual pinned core
>=85% idle, disk<20,000 at both edges, three full32-query passes and BOTH complete
opposite arm orders per corpus. No elapsed, native/served speed or adoption
claim; the finding is combined dot-count/traffic behavior at bounded cache cost.

SOURCE_STATE/CHECKS/COUNTS/RESULTS/SUMMARY, the independent analysis script,
allocation state, calibrated faults and binaries are sealed with post-run
source/input/driver/artifact hashes; private upstream stays clean. These are
private gates, not the root release gate or a pin move. Next qualify complete
elapsed orders and prepare the upstream bounded/ascending-prefix seek seam to
remove HIGH replay and LOW gap walking. Public format/encoder integration,
error/retry handling, concurrent session reservations, cold behavior and root
release gates remain before promotion.


## 2026-10-18 -- Bounded lane windows and batched prefix reads remove replay in a codec prototype

Construction: `.agents-workspace/tmp/scaled12-prefix-wire-20261018/`, including
frozen source/lock/binary/input state, driver, independent analysis, raw cells,
calibrated faults and post-run `CHECKS.json`. The private clean yesno dependency
is44d44ee751a2dc5e65b47b7a83fe992900f484a4; public pin remains9ed609f.
No upstream tree, shipping Rust, server defaults or public format changed.

The access primitives already exist in core: `Snapshot::key_stream_prefix_range`
bounds index/memtable planning, and a held `KeyStream::seek` skips prefixes
without reading skipped payload. The peer lane channel does not carry either
operation. A private extension now tests Whole-key streams, bounded Window
streams, and Windows plus batched Targets. The LOW targets are sorted unique
prefixes derived from the CURRENT query's retained coarse candidates, not from
an earlier read, future query or recorded oracle. Cached seed/refine math,
discarded witness, exact fallback and tie order remain unchanged.

This is ONE PROCESS: real pinned Snapshot/KeyStream reads, followed by official
`Frame::BlocksInline` encode/decode before the scorer consumes words. New control
records are private scratch, not a frozen protocol. No socket, arena or yesnod
implementation is timed. Scalars bypass the codec; common snapshot/acquire/
release metadata is excluded from byte totals. Reported payload is encoded lane
bytes, not resident bytes, allocator traffic, full wire traffic or elapsed time.

Frame: static co-resident split fixtures EN/e5 N1,002,235 and JA/ruri N1,001,508;
D384, namespace7, k100, retained M800; FIRST TWO queries per corpus only, FOUR
distinct vectors total. Workers1/8, batches1/2, All/Tag/NotTag, three access modes:
72 cells and108 full ordered top100 comparisons versus production packed12.
All pass; matched modes have identical LOW dot counts and fallback bits, with
zero normal fallbacks or stream rewinds. The Whole controls reproduce lane
payload volumes and emitted block counts in ALL24 matching cached-arm cells of
`.agents-workspace/tmp/scaled12-low-cache-20261018/RESULTS.json`, whose INLINE
path used a REAL separate-process yesnod. This anchors VOLUMES/counts, not full
wire totals, payload hashes or a new deployment measurement.

Two-query Tag examples, B are decimal bytes of lane payload:

| Corpus | Workers | Whole B | Window B | Targets B | LOW dots, all modes |
| --- | ---: | ---: | ---: | ---: | ---: |
| EN/e5 | 1 | 586,584,832 | 586,199,808 | 403,739,392 | 687 |
| EN/e5 | 8 | 1,957,967,872 | 586,257,180 | 403,796,764 | 687 |
| JA/ruri | 1 | 586,158,666 | 586,011,210 | 403,296,842 | 431 |
| JA/ruri | 8 | 1,956,491,856 | 586,068,582 | 403,354,214 | 431 |

Across all matched cells, windows remove70.04-70.10% of lane payload at8 workers,
and Targets remove79.38-79.70% TOTAL versus Whole. At1 worker windows save only
0.0014-0.2195%, while Targets remove31.17-32.24%. These are versus the already
cached ONE-PASS LOW control, not the original two-pass control. EN Tag batch2
batch replies fall3741->1133->785 at8 workers; JA3739->1133->784. Batch reply
counts are not observed round-trip/latency improvements. Remaining HIGH traffic
is still about391MB for two queries and dominates Targets; this is no claim
that removing access replay solves the whole served scan.

Private gate: fmt, workspace/all-target/all-feature clippy with -D warnings,
and workspace tests pass23/23. Existing dependency-only yesno-flight warnings
remain visible. Tests include persisted Array/Bitmap/nonzero-start Run lanes,
empty lane slots, holes and >64-prefix batches, repeated/backward reads with
reopen under original bounds, empty end ranges, shared snapshot stability,
invalid targets and injected partial-lane failure, and whole cached searches
with mixed certified/fallback queries. Initial prototype bitmap metadata was
wrong ( count is1024 words, not set-bit cardinality ); tests caught it before
the measurement, and the final frozen source corrects it.

Two independently built faults fail at RUNTIME with exit101/full-word assertion:
raising a requested window's lower bound by one drops its first valid prefix;
emitting stored len_minus_1 as inclusive end ONLY for a start1000 Run silently
shortens an ascending interval. The latter tests actual bit loss rather than
relying on rejection of a reversed interval. Source hashes were recorded before
fault builds. Production/dependency sources, model/query inputs, driver and
release binary match frozen hashes after the run; private upstream stays clean.

Upstream prescription is now backed by working code and measured need; it has
NOT been sent or implemented upstream by this experiment:

1. Add bounded lane acquisition with validated48-bit prefix `[lo, hi)` bounds,
   preserving snapshot ownership, key order and batched lane planning. These are
   storage prefixes, not document IDs; validate endpoints before packed-key math.
   Implement windows first: they remove the eight-worker HIGH replay.
2. Add held-handle batched target-prefix reads, sorted unique and within original
   bounds, strictly advancing across batches. Reuse cursors/seek; do not reopen
   a stream per prefix. Respect negotiated max_blocks and structural payload
   limits, with capability/version negotiation and a correct older-peer fallback.
3. Return one block per requested prefix, including fully absent ones; fixed lane
   indices and atomic multi-lane resolution. Preserve error poisoning, snapshot
   expiry/generation, drain, quota and reader-lifetime rules in arena AND inline.
4. Wire Session, yesnod and the official client separately. Keep existing
   allocation budgets and batch planning, add real separate-process tests, run
   the relevant gates, then integrate the consumer and measure qualified timings.

The private target request batches64 prefixes here, bounded by the fixture's
chosen batch size; that is not a proposed deployment policy. The prototype
constructs streams individually and allocates codec buffers per batch, and LOW
planning adds a bounded M*Q prefix vector. It is NOT an allocation-certified
replacement client; prior cache-helper allocation results do not cover it. No
new unsafe, allocation-budget change, pin move or root release-gate claim.
Geometry beyond D384, concurrent sessions, both real transports and elapsed
benefit still require qualification before promotion.


## 2026-10-18 -- Standalone upstream prefix reference and the ready handoff

The preceding full-query codec study established measured need, but reproducing
it required haiiie and the large local fixtures. A second private crate now
makes the access seam independently runnable:
`.agents-workspace/tmp/scaled12-peer-prefix-reference-20261018/`.
It depends only on yesno-core, yesno-plugin, serde_json and tempfile; NO haiiie
crate, MIRACL data, model, Python, socket or server binary is needed. Frozen
private yesno44d44ee stays clean. This is reference code under haiiie's scratch,
not an edit to upstream. Production code and the9ed609f public pin are unchanged.

Read-only audit of ORIGINAL upstream2d9243641b773fc337b4f99f0e63ccfd4bb2a7c5:
wire/client now live in yesno-channel and are re-exported by yesno-plugin.
Protocol is still strict version3. `LanesAcquire` carries snapshot+keys only;
`BlockAdvanceMany` carries handle+count only. Host Session owns a KeyLanes;
KeyLanes::new uses KeyStream::batch to share per-shard planning. Neither bounded
KeyLanes construction nor targeted advancement exists. Per-key range/seek in
core already provides the necessary lower-level operations. This audit is NOT
an upstream gate verdict, clean integration verdict or request to move the pin.

Reproduction from haiiie's root, explicit toolchain and isolated Cargo workspace:

```
RUSTUP_TOOLCHAIN=1.98 cargo fmt --manifest-path .agents-workspace/tmp/scaled12-peer-prefix-reference-20261018/Cargo.toml --all --check
RUSTUP_TOOLCHAIN=1.98 cargo clippy --manifest-path .agents-workspace/tmp/scaled12-peer-prefix-reference-20261018/Cargo.toml --workspace --all-targets --all-features -- -D warnings
RUSTUP_TOOLCHAIN=1.98 cargo test --manifest-path .agents-workspace/tmp/scaled12-peer-prefix-reference-20261018/Cargo.toml --workspace
RUSTUP_TOOLCHAIN=1.98 cargo run --manifest-path .agents-workspace/tmp/scaled12-peer-prefix-reference-20261018/Cargo.toml --release
```

The manifest names the existing private clean upstream path; a recipient can
substitute its own dependency paths. The run recorded here used the shared
scratch CARGO_TARGET_DIR, frozen source/lock before build, then a hashed release
binary and driver before measurement. Fixtures are created under the scratch
crate's own directory, checkpointed and REOPENED before reads. SOURCE_STATE,
RESULTS, SUMMARY, CHECKS, gate logs, fault driver and fault sources are sealed.

Synthetic construction:512 low prefix positions with holes, independently
shaped persisted sets at keys11/22, a separate maximum-prefix sentinel at
2^48-1, and requested lanes[11,22,999,11]. Key999 is absent and duplicate11
checks that lane order/cardinality is preserved. Reopened census asserts all
THREE actual container kinds, rather than inferring Run storage from a range
insert recipe. Dense requests name every low prefix; sparse requests name
relative offsets0,17,34,51,... per partition. All modes use the actual inline
Session greeting to get a batch cap: at4 lanes it advertises32, not64.
Whole uses upstream KeyLanes; Window/Targets use the private range/seek reference.

IMPORTANT frame limit: the output calls the partition count `workers`, but
this DATA-FREE control exercises the1/8 independent reader partitions SERIALly
in one process. It tests bytes/word equality, NOT concurrent execution, thread
scaling or deployment speed. Four groups,12 aggregate arms and13,044 complete
1024-word mask comparisons pass against snapshot.load().iter() bit construction.
No top100/recall claim comes from this fixture; that evidence remains the
preceding108 full-query comparisons over FOUR distinct MIRACL vectors.

| Reader partitions | Requests | Whole payload B | Window B | Targets B |
| --- | --- | ---: | ---: | ---: |
| 1 | dense | 3,591,910 | 3,591,892 | 3,591,892 |
| 1 | sparse | 3,591,910 | 3,591,892 | 196,842 |
| 8 | dense | 17,024,524 | 3,591,892 | 3,591,892 |
| 8 | sparse | 16,458,738 | 3,591,892 | 196,860 |

Do not transfer these synthetic reduction ratios to MIRACL. The practical NEW
qualification is that dense Targets need16 response batches versus14 for a
one-reader bounded sequential walk, despite identical payload. Requested holes
consume response entries; a sequential walk emits only actual prefixes. Keep
dense sequential windows AND sparse target reads, not one replacing the other.
No automatic density threshold is measured or proposed.

The eight-test private gate passes fmt/clippy/tests. Tests cover legal/illegal
48-bit endpoints, the actual highest stored prefix, empty ranges, nonzero-start
Runs, bitmap/array lanes, fixed absent/duplicate lane slots, same-snapshot
visibility across writes, and partial-failure poisoning. A dedicated empty-key
handle test uses live_readers(): dropping the original Snapshot leaves1 reader
until the empty handle drops, then0. A four-bitmap-lane batch at the actual
inline greeting limit encodes/decodes a FULL1MiB payload; limit+1 is refused
before any stream advances. Sequential and target calls share a forward
position, so a target at/before the last sequential prefix is refused.

Four independently built sabotage variants each fail at RUNTIME with exit101:
drop the first requested prefix; silently truncate a start1000 Run; omit the
terminal poison latch; forget the sequential position before a target request.
Full-word/equality, terminal-error and typed-result assertions respectively
catch them. A compiler exit alone is not accepted. No unsafe or budget change;
no root release gate or upstream gate is claimed.

Ready handoff to upstream, NOT sent in this turn:

* First implement bounded acquisition in KeyLanes while PRESERVING its existing
  KeyStream::batch planning. Add the bounded batch-plan constructor underneath
  it rather than shipping the reference's per-key setup. Validate48-bit bounds
  before packing, allow empty END..END, and retain the held snapshot even with
  zero keys. Use this for disjoint coarse HIGH windows.
* Then add batched exact-prefix reads on a held handle for sparse LOW gathers.
  Validate the ENTIRE nonempty batch before state/arena mutation: sorted unique,
  in original window, within negotiated batch/payload limits, strictly above
  the last emitted/requested prefix across sequential AND targeted operations.
  Alternatively make the two cursor modes exclusive explicitly; do not leave
  mixing undefined. A valid target beyond the last stored chunk is an absent
  block, not an error or implicit end-of-walk.
* Return every requested prefix, even if ALL lanes are absent; preserve key
  indices and duplicate keys. Operational seek/read failure poisons the whole
  handle and clears partial lanes; a prevalidated caller-input fault need not
  advance/poison it. No partial successful batch may escape after a read error.
* Keep existing arena strides, implicit batch-release lifetime, generation,
  disconnect/drain and snapshot/handle quotas. Target count is bounded by what
  the SAME greeting's max_blocks can encode in either transport. No raised
  server defaults, per-prefix new stream, callback or similarity math is needed.
* Decide compatibility explicitly: today's VERSION3 decoder refuses trailing
  bytes, and the client checks an exact version. Appending optional fields to
  existing requests/greetings is NOT backward compatible. Negotiate a new
  capability/version coherently or require matched deployments; do not probe
  unsupported frames on a live pinned request stream and silently continue.
* Wire the protocol through Session, yesnod and the official client. Add real
  separate-process arena/inline tests, malformed/later-record/partial-failure,
  old/new snapshot and generation-disconnect cases; preserve allocation guards
  and batched-planning cost, run relevant upstream/consumer gates, THEN measure
  complete qualified elapsed orders against the unchanged whole-key control.

Working measured large-query need remains the preceding codec frame: windows
remove70.0-70.1% and sparse Targets79.4-79.7% of eight-worker lane payload versus
cached Whole, with unchanged LOW dots. This smaller artifact is an integration
reference, not a second query-performance measurement. Its test collector
materializes decoded blocks for comparison and is NOT a bounded-memory client
or allocation-certified adapter. Original upstream source was only read.


## 2026-10-18 -- Batch16 prefix qualification reaches64 vectors; elapsed retake still fails quietness

A fresh elapsed retake of the frozen four-arm LOW-cache study again launches
ZERO timing cells. Construction:
`.agents-workspace/tmp/scaled12-cache-elapsed-retake-20261018/`.
It reuses the unchanged release binary/source of the preceding cached study,
with a separately hashed driver and existing bench host gate. Both selection
samples fail CPU: host idle1/13%, best proposed fast-core idle1.5/7.5%; disk
488/12 blocks/s PASSES. Own sampler CPU is0 jiffies. The unchanged requirement
is host AND actual fixed core>=85% idle plus disk<20,000 at both edges, three
complete32-query passes and both complete opposite arm orders. No native
latency, speedup, served latency or adoption claim follows from this attempt.
Old evidence and frozen artifacts were not overwritten.

Instead, expanded correctness/traffic qualification in a NEW frozen crate:
`.agents-workspace/tmp/scaled12-prefix-batch-qualification-20261018/`.
Private clean yesno44d44ee; public9ed609f pin and shipping Rust unchanged.
Same co-resident packed12/HIGH/LOW fixtures: EN/e5 N1,002,235, JA/ruri N1,001,508,
D384, namespace7, k100, retained M800. FIRST32 queries per corpus,64 distinct
raw-vector hashes total; two disjoint batches of16. Actual coarse workers1/8,
LOW cache/gather/refinement stillONE worker, All/Tag/NotTag. This is not the
standalone reference's serial partition simulation.

First Window/Targets pass:48 cells,768 full ordered top100 comparisons against
production packed12. Then add Whole as a matched third arm using the SAME
binary's explicit --whole-control flag:72 cells,1,152 comparisons. All pass.
These are repeated comparisons over the SAME64 vectors, not1,920 distinct
queries. The48 repeated Window/Targets cells have IDENTICAL complete traffic
counters, coarse/fine dot counts and fallback bits. All matched three-arm
groups preserve LOW dot counts; all normal fallback bits remain0. No new
real-socket anchor is claimed; the earlier24 volume anchors belong to the
four-vector small-batch frame.

The only Rust change from the frozen23-test codec parent is its qualification
run function and package identity/lock entry. Access/codec implementation,
kernels, cache helper and test bodies are BYTE-IDENTICAL. Private fmt, strict
workspace/all-target/all-feature clippy and23 tests pass. Parent calibrated
fault evidence transfers by that source identity; it was not counted as a new
fault run. The slow Whole control remains callable; no warning suppression,
oracle weakening, allocation-budget change or new unsafe was introduced.
Correctness jobs run at nice10, with no elapsed interpretation on the busy host.

Tag examples, decimal lane-payload bytes PER16-QUERY batch:

| Corpus | Coarse workers | Query offset | Whole B | Window B | Targets B | LOW dots, all modes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| EN/e5 | 1 | 0 | 586,584,832 | 586,535,680 | 467,088,128 | 5,602 |
| EN/e5 | 8 | 0 | 1,957,967,872 | 586,593,052 | 467,145,500 | 5,602 |
| EN/e5 | 8 | 16 | 1,957,967,872 | 586,634,012 | 465,498,908 | 4,562 |
| JA/ruri | 1 | 0 | 586,158,666 | 586,142,282 | 463,409,738 | 3,339 |
| JA/ruri | 8 | 0 | 1,956,491,856 | 586,199,654 | 463,467,110 | 3,339 |
| JA/ruri | 8 | 16 | 1,956,491,856 | 586,175,078 | 467,374,694 | 3,451 |

Across all matched batch16 cells, windows remove70.03-70.04% of eight-coarse-
worker lane payload; Targets remove75.97-76.31% TOTAL versus cached Whole.
Targets remove19.81-20.94% versus already bounded Window at1/8 coarse workers.
One-worker windows save0-0.0084%; Targets save19.81-20.94% versus Whole.
Larger batches share a LOW prefix union and touch more of that stream: the
Tag plans here request8,862-9,339 LOW prefixes per batch, versus about1,500 for
the earlier two-query examples. The small-batch79.4-79.7% total reduction MUST
NOT be presented as batch16's result. Batch16 retains a useful, smaller byte
reduction without additional fine dots; that is the finding, not a speed ratio.

All these payload numbers come from ONE-PROCESS actual snapshot streams and
official inline response encode/decode, with private proposed bounds/target
controls. Scalars and common snapshot/acquire/release metadata bypass the
codec or are excluded as in the parent study. No yesnod wiring, socket, arena,
allocation-growth certification, cold result or deployed performance claim.
The unchanged upstream prescription remains bounded acquisition first, sparse
batched target reads second, preserving batch planning/quotas/version/poisoning,
then official-client and separate-process integration before timing/promotion.

SOURCE_STATE/WHOLE_STATE freeze source, lock, driver, binary, model and full
query-file hashes around each run; independent analysis drivers were hashed
before analysis. CHECKS seals all results/logs and verifies sampled vector
identity, unchanged parent evidence, copied dependencies and shipping sources.
WHOLE_STATE's inherited two-arm scope wording was explicitly refined at sealing;
the pre-run-hashed whole.py had already recorded the actual --whole-control
argument. No code or driver changed under a measurement. A clean private
upstream dependency is still not an upstream gate verdict or root release gate.


## 2026-10-18 -- Stream target batches from retained tasks instead of owning a second prefix plan

The owned-plan prototype reserved a second Vec<u64> for EVERY retained task,
then deduplicated prefixes into it. At batch16, M800, that Vec reserves12,800
entries/102,400 B despite the existing sorted ( id, output-slot ) task array
already describing the order. No scoring/runtime need requires a whole second
plan. A NEW private branch streams bounded prefix slices from those tasks:
`.agents-workspace/tmp/scaled12-prefix-streamed-plan-20261018/`.
The old owned-plan path remains as its slow/exact control. No production Rust,
public API/format, server default, upstream source or9ed609f pin changed.

The helper fills one stack prefix array, scans through at most the advertised
batch limit's distinct prefixes, prepares that batch on the held cursor, and
copies exactly those rows before preparing the next. The prototype's structural
ceiling is the existing MAX_BATCH64; native helper tests advertise1/7/64 and the
helper honors each. It does not allocate a Vec per batch. The adapter reuses a
64-entry owned Vec, consuming the borrowed input slice within prepare; no
reference to caller scratch survives. All LOW rows remain copied integer words,
not container leases or descriptors. The existing discarded bound, certification,
fallback and fine-dot cutoff are unchanged.

A separate PRIVATE PrefixBatches interface names only explicitly prepared
prefixes; it does not weaken ordinary Lanes' general repeat/backward-read
contract. Complete sorted/unique/in-window/forward batches are validated before
state changes, the previous batch must have been visited through its last
prefix, and a partial seek/read failure remains terminally poisoned with no
callback. Ordinary bounded/sequential cursors and the owned-plan control stay
available. Batching is a client scheduling change, not another proposed server
operation: the earlier bounded-acquire + batched-target request is sufficient.
The official client should accept a bounded borrowed prefix slice, not require
ownership of an unbounded query-wide Vec.

Full-query frame: same frozen co-resident packed12/HIGH/LOW stores, EN/e5
N1,002,235 and JA/ruri N1,001,508, D384, namespace7, k100, M800. FIRST32 queries
per corpus,64 distinct vectors, two disjoint batches16, actual coarse workers1/8,
LOW gather/refinement1, All/Tag/NotTag. Owned Targets versus streamed Batches:
48 cells/768 complete ORDERED top100 comparisons against production packed12,
all exact. All24 matched groups have IDENTICAL existing traffic counters,
coarse/fine dots, fallback bits, copied-row payload and task metadata. Zero
normal fallback bits or cursor rewinds. All24 owned-control cells also match
the frozen preceding batch16 study, excluding only the new plan-capacity metric.
This is ONE-PROCESS real snapshot streams and official inline response codec;
no new socket/arena/server measurement or elapsed claim.

At every full-size batch here, retained target-vector capacity is102,400 B
owned versus512 B streamed, with up to512 B additional caller stack prefix
scratch. This is per LOW-gather cursor/batch, not a process-wide bound. Common
copied-row payload2,457,600 B and bases+task bytes204,936 B remain. Those are
controlled buffer sizes/capacities, NOT allocator-resident bytes, RSS, whole
query peak heap or a200x whole-engine memory reduction. Stream/frame encode,
decode and descriptor buffers still allocate in this research adapter and have
NOT acquired a production allocation certificate.

Private study gate passes fmt, strict workspace/all-target/all-feature clippy
and25 tests. Existing selected-feature dependency warnings remain visible.
New tests cover fixed plan capacity across batches, unconsumed/backward/duplicate/
out-of-range prepare refusal, all-absent prefixes, and partial-lane error with
no callback and persistent poison. Complete synthetic query tests now force
the streamed path too, including mixed certified/fallback queries, partial
heaps, k0/1/200, filters, workers1/8 and budget factors1/8.

Independent allocation guard under the SAME root's allocation/ uses the
BYTE-IDENTICAL helper, persisted/reopened native YesnoSnapshot lanes, and the
existing testkit Counting allocator ( no new unsafe ). Fixed16*800 retained
rows, unique IDs per query, span32 versus768 prefixes, limits1/7/64, two passes.
32 prefixes allow800 distinct rows because42 rows/prefix gives1,344 available;
768 spans force many batches while retaining the SAME row count. Cross-query
rotations preserve rank identity and deliberately share IDs/prefixes. Every
copied24-word row is independently reconstructed from its ID, not merely
checked for cardinality or a checksum. The empty-row test opens no target plan.

| Distinct prefixes | Raw bounded | Cached bounded | Cached owned plan | Cached streamed plan |
| ---: | ---: | ---: | ---: | ---: |
| 32 | 113 | 116 | 118 | 118 |
| 768 | 2,370 | 2,373 | 2,375 | 2,375 |

These ALLOCATION COUNTS repeat identically at all three batch limits and both
passes. The unchanged ZERO excess-growth budget holds: helper extras are3 for
bounded and5 for owned/streamed at either spread. This does NOT hide/cure the
native backing's own growing allocation count. The streamed plan's held Vec
capacity is512 B at both spreads, versus102,400 B for owned. With limit1,
768 separate prepare calls still add no per-batch helper allocation. Two-test
private guard gate passes fmt/clippy/tests.

Two calibrated, prehashed isolated faults each fail at RUNTIME with exit101:
an8KiB temporary per prepare makes streamed counts150/3,143 versus raw113/2,370,
failing the zero-growth assertion; copying the adjacent row instead of the
requested row fails the full-word oracle. Neither failure is a compiler exit,
and no budget/oracle was loosened. A separate faults.py records these builds.

Main/allocation source and lockfiles were frozen BEFORE final gates/builds;
binaries/drivers and independent analysis were hashed before running. CHECKS
seals result/counter/gate/fault artifacts and verifies unchanged model/query
inputs, parent control evidence, copied dependencies and shipping sources.
Private yesno44d44ee remains clean. This is25+2 private tests, not a root release
gate or an upstream gate verdict. No native/served latency, cold behavior,
concurrent-session memory, allocation-free protocol client or adoption claim.
Upstream integration still needs its bounded/targeted lane seam, preserved
batch planning/quotas/generation/drain, official-client and real-process tests,
then qualified elapsed orders before promotion.

The research gather helper still unwraps store/prepare/read errors. It proves
normal-path exactness and memory shape, not production error/retry behavior.
Result propagation, safe snapshot restart and concurrent-session reservation
must be integrated before exposing this helper through a public caller.


## 2026-10-18 -- Fallible cached queries restart only on expiry and discard the whole prior version

The preceding streamed helper still unwrapped read errors. A NEW private branch
now adds a fallible cache gather and cached-query executor, retaining the old
infallible study path as its oracle:
`.agents-workspace/tmp/scaled12-fallible-query-20261018/`.
`safe.rs` specializes the already measured cached path; coarse scoring,
certificates, LOW refinement, tie order and exact fallback math are unchanged.
No shipping Rust, public API/consistency policy, format, default, original
upstream source or9ed609f pin changed. Private dependency44d44ee stays clean.

`Rows::try_gather` propagates opening, prefix-prepare and block-read errors;
missing required data cursors, a zero batch limit and retained-count overflow
become errors too. `safe::execute` propagates the LIVE max, mask open/read,
coarse lane open/read, gather and fallback failures. Its scoped join drains all
workers before an error leaves the attempt. The old `Rows::gather` wrapper and
old research executor still unwrap intentionally as retained study controls;
they are NOT the new error-safe entry point. Heap/mutex/programmer invariant
panics are not caught and relabelled as retryable store failures.

The separate `retry_execute` accepts an explicit caller retry budget, with NO
new production default. Only Error::SnapshotExpired and wrapped core
SnapshotTooOld qualify. Every failure discards the entire attempt: cooperative
frontier/floors, ranked candidates, partially copied cache, exact heaps, failed
query mask, masks/cursors and snapshot. The next factory call happens only
after all prior ownership drops. A retry repeats the WHOLE batch from empty
state, never just the failed query/block. The successful outcome names its
actual snapshot version and retry count. Direct execution on a supplied
snapshot never reacquires; qualification uses budget0. No write is retried.

Five new tests within the30-test private study gate inject typed failures at
REAL executor read boundaries on a generated, checkpointed/reopened600-doc
D384 fixture. Two prepared queries deliberately mix one exact-fallback query
and one certified query ( fallback bits1 asserted before mutation ). Eight
spaced HIGH witnesses feed the retained cache; LOW winners lie outside it.
Requested coarse workers1/8 both run8 actual workers in the eight-worker case.
FAULT_MATRIX.json records the construction and case counts, not a test-count
inflation:

* 72 strict cases:12 points x3 error spellings x2 worker counts. Points are
  snapshot acquisition, LIVE max, HIGH open, mask open, HIGH read, LIVE read,
  ATTR read, LOW batch open, prepare, LOW read, fallback LOW open/read.
  Returned variants are asserted, not just is_err(). Prepare/LOW failure on
  matching call2 follows an earlier copied prefix; ATTR failure follows LIVE.
  The fallback LOW fault on call14 follows reading the old winning prefix.
* 20 version-changing cases:5 read phases x2 expiry spellings x2 worker counts.
  Only BETWEEN failed/completed attempts, the factory negates all old HIGH
  witnesses and old full winners and installs a LOWER-scoring new winner.
  Complete ordered hits equal the new-version packed oracle, both new winning
  scores are below their old scores, result version changes, retry count1.
  Thus larger new scores cannot hide stale hits or an old pruning floor.
* 72 limit/classification cases: permanent errors acquire once despite a
  configured retry budget2; persistent expiry in either spelling stops after
  exactly3 acquisitions. Two unsupported-cursor/zero-limit cases return errors
  without panic or retry. Two no-op and three invalid-policy cases never call
  the snapshot factory at all.

Before EVERY acquisition/reacquisition the tests assert wrapped cursor count0,
wrapped snapshot-view count0, and independently Db::live_readers()==0. They
assert the same on return. This is local ownership/drop evidence over injected
expiry errors, NOT an actual reader eviction, peer generation cutover,
rebootstrap, hostile process or concurrent-session quota test.

Normal-path qualification is re-run through the NEW fallible executor: same
co-resident packed12/HIGH/LOW EN/e5 N1,002,235 and JA/ruri N1,001,508 fixtures;
first32 queries per corpus,64 distinct vectors, batch16, k100, M800, All/Tag/
NotTag, coarse workers1/8 and LOW gather/refinement1. Owned versus streamed
prefix plans:768 complete ordered top100 comparisons pass against production
packed12. All24 matched groups preserve existing traffic counters, coarse/fine
dots, fallback bits, row payload and task metadata; all24 owned cells match
the preceding frozen streamed study. Normal fallback bits0, no rewinds. The
retained plan vector remains102,400 versus512 B plus512 B caller scratch.
This is ONE-PROCESS actual snapshot streams and official inline response codec,
with private proposed controls; no new real-socket/arena/server result.

The byte-identical fallible helper also re-runs the separate native allocation
oracle. Its two-test gate passes; at fixed12,800 rows and32->768 prefixes,
raw/bounded-cache/owned-cache/streamed-cache counts remain113/116/118/118 and
2,370/2,373/2,375/2,375 for limits1/7/64 in both passes. ZERO excess helper
allocation growth is unchanged. This certifies neither error-path allocations
nor the whole query/transport/frame client, and it is not RSS or peak heap.

Three prehashed isolated faults each fail at RUNTIME with exit101:
suppress prepare failure and return a partial successful cache ( typed-error
expectation fails ); retry hard errors ( unexpected acquisition success fails );
retain the old snapshot across retry ( reacquisition-count assertion sees1
instead of2 ). The suppressed-cache fault could evade a top-k-only oracle:
the retained witnesses' LOW rows are zero in this fixture, so skipped zero
copies can look correct and the exact fallback can repair ranking. The typed
failure assertion is load-bearing independently of numerical exactness.

Main fmt/clippy/workspace gate passes30 tests, helper gate2. Existing selected-
feature dependency warnings remain visible; no lint suppression, oracle/budget
weakening or new unsafe. Main/guard source and locks are frozen before final
gates/builds; binaries/drivers and analysis are hashed before use. CHECKS seals
all normal/fault/gate artifacts and verifies shared-helper identity, unchanged
parent evidence, model/query inputs, copied dependencies and shipping source.
These are private gates, not a root release gate, upstream verdict or pin move.

Next remains the actual upstream bounded/targeted lane seam and official-client
integration, advertised handle reservation across concurrent sessions, real
arena/inline disconnect/generation/replica scenarios, production Result wiring,
and qualified full elapsed orders. This private policy does not change existing
public RowSearch consistency semantics and establishes no latency benefit.


## 2026-10-18 -- Reserve mandatory lane capacity per shared session before opening optional masks

The next cached-query integration study is private native admission control,
not a server change. Source review of `haiiie-peer/src/lib.rs` establishes the
accounting domain: `PeerStore::snapshot()` opens a new upstream Client and
snapshot, while clones of that `PeerSnapshot` share `Shared.active_handles`.
Independent acquired snapshots therefore have independent connection quotas.
A process-global query quota would describe the wrong resource.

Construction: `.agents-workspace/tmp/scaled12-session-reservation-20261018/`
copies the previous fallible-query study, retains its original scorers and
30 tests, and adds a test-only broker around real native snapshot cursors.
It compiles against the unchanged private clean yesno44d44ee dependency and
Rust1.98.1; shipping scorer, Python binding and peer adapter hashes are unchanged.
The broker's handle caps are SIMULATED session limits over native cursors,
not negotiated greetings or live yesnod enforcement. All opens in one domain,
including foreign cursors, must pass through this same broker from creation.
Wrapping a PeerSnapshot while leaving another uncoordinated open path would
not establish this property. Production adoption needs the broker integrated
with `Shared`, rather than a second independent accounting layer.

The mandatory peak for this cached executor is `max(workers, 2)` handles:
the coarse phase holds one HIGH cursor per worker; cached LOW gathering later
holds one; an uncertified query's full exact fallback later holds HIGH and LOW
together. Coarse/cache cursors have dropped before the fallback starts.
Reserving only the coarse phase is insufficient even with ONE worker. This
is a derivation from cursor lifetimes, not a tuned scheduling constant.
Admission atomically reserves that complete peak or returns private typed
`Admission::Busy` before any scan. It never waits holding partial reservations,
changes worker counts, raises limits or treats capacity refusal as expiry.
Optional LIVE/ATTR opens use only capacity left after ALL reservations and
other optional/foreign cursors; declining them preserves exact addressed reads.
A grouped open charges `ceil(keys / max_lanes)` before its first real acquire.
Acquisition errors propagate, and earlier groups drop before their permit is
reusable. No broker mutex is held across store I/O. Cursor-owned permits keep
the reservation alive even if the query view drops first, and the underlying
cursor drops before its capacity becomes reusable. This supplies neither a
waiting/fairness policy nor a public error/API contract.

The generated, checkpointed and REOPENED fixture has600 D384 rows and TWO
distinct synthetic queries, k1 and retained budget8. One query needs the full
fallback, while the other certifies. Twelve concurrent cells cover two queries
sharing one view domain, workers1/8, All/Tag/NotTag and max_lanes1/2. Their
simulated caps are4/16, respectively. Start AND completion barriers retain
both complete reservations throughout both queries, forcing optional masks
to decline. Full ordered `(id,score)` results match the packed12 oracle in
48 top1 query checks. Four additional single-worker cells at cap2 cover
All/Tag and max_lanes1/2: all eight ordered top1 checks are exact, the mixed
fallback bit is asserted, and peak active permits are2. These56 checks are
NOT the earlier64-vector/top100 frame. Actual `Db.live_readers()` is zero
after each concurrent session drops.

Seven new tests also cover an early optional opener versus late mandatory
opens; held foreign cursors; real splitting of two mask keys at max_lanes1;
rollback after a real first group and a failing/unsupported second group;
open/read expiry through the fallible executor; unwind after real acquisition;
query-view drop before cursor drop; independent domains; and eight simultaneous
admission contenders held behind a barrier, of which exactly one fits cap2.
The concurrency test initially allowed a completed query to drop its view,
legitimately freeing capacity for the other query's masks. Its completion
barrier now explicitly retains both reservations to test the intended overlap;
zero optional opens is a property of THAT construction, not all interleavings.

The final private study gate is green: fmt, workspace/all-target/all-feature
clippy with warnings denied, and37 tests. Three source-hashed runtime sabotage
arms fail their selected tests with exit101: ignore outstanding reservations
when admitting optional masks; omit the exact fallback's second mandatory
handle; and release a permit before dropping its underlying cursor. The last
is observed at the native-cursor destruction boundary, not merely by a final
zero counter. Cargo's initial sorting of one sabotage package's renamed lockfile
was detected by the frozen-source check; the final gate/fault run freezes and
verifies the normalized lockfiles. `SOURCE_STATE.json`, `SABOTAGE.json`,
`CHECKS.json` and per-arm logs carry the construction and final evidence.
The retained LOW helper is byte-identical to the previous study; no allocation
budget was raised. This run does NOT certify whole-client allocations, actual
socket quotas, live generation cutover or latency. No root release gate,
upstream gate, upstream edit, public pin move or external handoff occurred.
The bounded/targeted official client and real-server seam remains outstanding.


## 2026-10-18 -- Real peer reservations drain stale sessions before exact changed-version retry

The private reservation broker now has a real-socket consumer check in
`.agents-workspace/tmp/scaled12-live-reservation-20261018/`. This is a successor
to the native37-test study, not a production adapter or a newly implemented
bounded/targeted protocol. The scorer runs through today's production
`haiiie-peer` and official upstream client against a SEPARATE debug yesnod
process. Both the compiled dependency checkout and prebuilt server are the
same private clean yesno44d44ee used by the previous served controls. The server
binary is checked against the earlier recorded SHA before launch. No upstream
source, gate, shipping source or published pin changed.

The fixture is600 synthetic D384 rows and TWO distinct queries, k1/M8, retaining
the mixed certified/fallback construction from the previous study. Initial
split keys are copied from the packed control into a separate store, checkpointed,
REOPENED for verification, then closed before only yesnod opens that directory.
The packed oracle stays in its independent local store. A private serial frame
bridge forwards the actual ServerHello and the actual SCM_RIGHTS arena descriptor;
the production client owns its mapping and lane decoding. Inline is also exercised.
The broker takes its cap and lane width from this greeting, with no transport
special case or hidden quota increase. These tests use existing whole-key lane
reads; their prefix-window arguments do not create an RPC that upstream lacks.

The passing gate launches18 daemon processes. Twelve configurations cover arena/
inline, advertised caps2/4/16, and max_lanes1/2. At cap2 one single-worker query
runs; at cap4 two single-worker queries share one snapshot; cap16 admits two
queries of eight workers each. The non-default16-handle setting belongs only to
this explicit concurrency experiment. Every configuration runs All/Tag/NotTag,
giving36 cells and120 complete ordered `(id,score)` top1 comparisons against
the reopened packed scorer. Start/completion barriers hold both reservations
throughout overlapping queries, so optional masks must decline and addressed
mask reads must occur. Server-observed acquire/release counts balance, no lane
handles remain at EOF, and the wire peak never exceeds the greeting cap. This
is correctness evidence, not a claim that the small sparse fixture saturates
all workers or all16 server handles concurrently.

Twelve additional direct official-client controls bypass PeerSnapshot's local
handle counter: acquire exactly the advertised number, observe the server's
InvalidArgument on the next acquire, verify that the snapshot is still readable,
release one handle, and acquire it again. Thus refusal and slot reuse are tested
on the actual server, rather than inferred from the client declining an open.
The live-reader gauge is asserted to observe ONE held snapshot before checking
its eventual ZERO value; a permanently-zero observer would fail this test.

Six failure cells cover both transports at cap4/max_lanes1. The bridge injects
an Internal fault at the second mask group's acquire (after a real first mask
handle); SnapshotTooOld at that same boundary; or disconnects after the server
has acquired the fallback HIGH handle but BEFORE its reply reaches the peer.
These are deliberate wire faults, NOT actual eviction or follower rebootstrap.
The permanent fault returns InvalidData with ONE attempt, and both real handles
are released. Each expiry scenario takes exactly two attempts: drop the entire
old view/cursors/session, wait for the old yesnod reader count to reach zero,
then atomically delete the old winning LIVE IDs504/511 through the served writer
and perform a fresh read. Store version advances1->2. All eight complete top1
comparisons in these four retry cells match the changed packed oracle; the new
first query's winning score is lower, exposing reuse of old hits or heap floors.
This checks live visibility, not persistence of those later deletions after reopen.

The socket experiment distinguishes two cleanup mechanisms that a local zero
counter hides. SnapshotTooOld makes the official client latch stale, so subsequent
release RPCs are suppressed: two already acquired server handles remain until
connection close. Losing the fallback acquire reply leaves one server handle
unknown to the client. In each case the broker's local reservations/active
permits drain, but proof of server cleanup is the actual live-reader gauge
returning to zero after the entire connection drops. Do not reuse the stale
session merely because its local budget is empty. There is no new public
admission-error, waiting/fairness or shared-session integration contract here.

Final private gate: fmt; workspace/all-target/all-feature clippy with warnings
denied;39 tests (the previous37 plus two socket tests). Two source-hashed wire
sabotage variants fail at runtime with exit101: replace the served LIVE deletions
with an unrelated version-bumping write, leaving old winning rows in place;
and retry a permanent Internal fault. The former preserves a new version but
fails the complete ranking oracle; the latter violates the one-attempt hard-error
assertion. The driver hashes source, driver, normalized lockfiles, test binaries,
server and dependency anchors before execution and verifies them afterward.
Cargo metadata must perform full resolution to normalize a renamed sabotage
package's lockfile BEFORE freezing it; `--no-deps` did not, and the initial
post-check correctly rejected that drift. The final run uses full offline
metadata resolution. `SOURCE_STATE.json`, `BINARY_STATE.json`, `RESULTS.json`,
`CHECKS.json`, the driver and the fault logs preserve the final construction.
The three known selected-feature upstream Flight warnings remain unchanged.
No allocation budget was raised; no new unsafe block was added.

These are128 live ordered top1 checks over TWO synthetic vectors, not a new
MIRACL/top100 or latency qualification. The earlier64-vector full-query codec
results retain their separate frame. Actual bounded/targeted official-client
and yesnod wiring, their real-transport volume/timing qualification, existing
allocation budgets, and a public integration backed by the relevant gates
remain necessary before promotion. No upstream handoff was sent in this turn.


## 2026-10-18 -- Cached exact fallback survives actual follower WAL-gap rebootstrap

The next integration study replaces synthetic disconnects with an actual
leader/follower recovery while a cached query holds its old frontier, LOW cache
and exact-heap floor. Construction:
`.agents-workspace/tmp/scaled12-replica-retry-20261018/`. It extends the previous
39-test private broker/socket study without changing its scorer or expiry-only
retry policy. A read-only check of current upstream3b143ac still finds only
whole-key lane acquisition in the official channel. This new test therefore
uses that existing API, not a fabricated bounded/targeted RPC. Compiled dependencies
remain private clean yesno44d44ee, Rust1.98.1 and the same SHA-checked debug yesnod.
No shipping source, upstream source, upstream gate or published pin changed.

Two transports each use a separate two-shard leader/follower pair, a checkpointed
and REOPENED seed, and the same600-row D384/TWO-query synthetic construction,
k1/M8. Only the daemons open their respective split-layout directories once
serving starts; the packed scorer owns its independent oracle directory.
The test configures two lane handles, four lanes and two response blocks per
connection, one query worker, and the existing supported64KiB per-shard WAL
soft/hard retention settings. These are correctness-fixture settings, not new
production defaults. A greeting/descriptor relay forwards real SCM_RIGHTS and
then raw bytes bidirectionally, allowing unsolicited notices and EOF through.
It creates no Fault, notice or edited response in this new recovery test.

The query pauses immediately before acquiring HIGH for its full exact fallback.
This is the SECOND HIGH open on that attempt: its coarse workers have joined,
retained LOW words have already been copied, result heaps/floors exist, and
the strict discarded-witness certificate has failed for one query. The broker
still reserves2 mandatory slots with0 active cursors. An independent connection
holds a snapshot and a marker lane, already read at prefix0. Its two-block
buffer covers prefixes0/1; requesting prefix2 after recovery forces a remote
request rather than testing locally copied bytes. Both old snapshot connections
remain alive while the controller performs replacement.

The controller sends SIGSTOP to its own follower and verifies State:T in that
child's `/proc` status. One atomic leader Apply deletes the old winning LIVE
IDs504/511, replaces the marker ordinals7/65543/131079 with9/65545/131081, and
inserts12,000 auxiliary key/value pairs. The leader's authorized Checkpoint RPC
completes before SIGCONT. No WAL truncation, file deletion, injected generation
or manual database replacement manufactures the gap. The follower's own logs
identify both out-of-retention shard cursors and ordinary rebootstrap; e.g. the
arena run sees shard1 cursor1256 below retained start436312, and shard0 cursor464
below430120. Readiness AND two completed shard rebootstraps AND an actual served
snapshot at least at the committed version are required before resuming the query.

In both transports, store version advances1->2 and greeting generation2->4.
The independently held lane's next remote batch returns SnapshotExpired naming
the old version. The paused query's actual fallback open independently returns
that same typed expiry. The ordinary executor drops the WHOLE prior attempt,
checks its broker counters have drained, and reacquires once. The fresh ordered
results agree with the changed packed oracle; the old first query's winning
score7326720 is replaced by20352, making reuse of the old heap floor observable.
The second query stays certified. There are four new complete ordered top1
comparisons over the TWO vectors, plus eight complete top1 comparisons after
gracefully stopping and reopening each leader and follower. The served follower
and both reopened stores also verify all12,000 auxiliary key/value pairs and the
replaced marker in both transports (72,000 auxiliary checks in this frame).
This is not a MIRACL/top100, TLS, Kubernetes, latency or allocation qualification.

Two instrument assumptions were wrong in the first development attempts, and
were corrected rather than treated as server failure. First, the follower role
exports no `yesnod_live_readers`; the earlier leader gauge's1->0 assertion does
not transfer. This frame asserts the metric is absent and uses actual completed
replacement, generation advancement and expiry of both independent old sessions
as its recovery evidence; it claims no measured follower reader count. Second,
`yesnod_follower_visible_version` is a STATUS lower bound: in the private pin it
can remain0 after a bootstrap has installed DB version2, as its documentation
permits. Requiring that metric to reach2 timed out after both real shard rebuilds
had already completed. The revised condition asks an actual served snapshot
for its version. The complete result, marker and auxiliary-value oracles remain
unchanged. A controller-unwind guard now unblocks a paused query, and paused
child cleanup always sends SIGCONT before stopping its processes.

Final private gate: fmt, workspace/all-target/all-feature clippy with warnings
denied, and40 tests, retaining all previous native and live-socket controls.
One source-hashed sabotage omits only the served LIVE deletions: auxiliary writes
still advance the version and force real follower rebootstrap, while the packed
oracle receives the deletions. It fails at runtime with exit101 on the complete
ranked answer (old doc504/score7326720 versus expected doc0/score20352), so neither
successful replacement nor a new version can satisfy the ranking oracle alone.
The test and server binaries, all research source/lockfiles, driver, production
anchors and private dependency anchors are frozen before execution and rechecked
afterward. `SOURCE_STATE.json`, `BINARY_STATE.json`, `RESULTS.json`, `CHECKS.json`,
the driver, calibrated-fault log, and both nodes' configurations/logs/metrics
under `evidence/` preserve the final frame. The three known dependency Flight
warnings are unchanged. No new unsafe block or raised allocation budget.

This closes actual follower-cutover coverage for the private cached executor
on today's whole-key channel. The bounded/targeted official-client and yesnod
access seam, maintained deployment integration, appropriate release gates and
qualified elapsed measurements remain separate work. No upstream handoff was sent.


## 2026-10-18 -- Certified full-query caller allocations stay fixed while native traversal grows

The next private study extends the retained-row helper's allocation evidence to
a COMPLETE successful cached query, including snapshot acquisition, the quota
broker, coarse workers, retained-row gathering, refinement, result construction
and cleanup. It does not certify allocations on full-fallback/retry branches,
the peer channel, frame buffers or RSS. Construction:
`.agents-workspace/tmp/scaled12-query-allocation-20261018/`. Shipping sources,
public pin, upstream source and existing allocation budgets remain unchanged;
the compiled dependency is the same private clean yesno44d44ee with Rust1.98.1.

The deterministic fixture has D384, batch16, k100/M800, and16 distinct prepared
integer-weight vectors ( uniqueness asserted ). Grow LOW prefixes192->1536,
with HIGH prefixes384->3072 and documents8064->64512. The smaller corpus already
has more than800 candidates after the1-in8 Term5 filter; both stay below one
65536-document LIVE/ATTR prefix. Thus all filters retain16*800 rows at both
sizes: cache payload2,457,600 B and bases/task metadata204,936 B, excluding
allocator overhead and all other query/store state. First800 codes have all
coordinates16+(id mod16); the rest have -2048+(id mod16). Positive query weights
make the coarse gap certify the retained result, with fallback_bits0 asserted.
Varying LOW values exercises score/rank/ID association instead of all-zero rows.
Stores are checkpointed and REOPENED before assertions.

An independent integer oracle multiplies each known source row value by the
prepared weight sum and fully sorts by descending score/ascending ID after
All/Tag/NotTag admission. Production packed12 scoring matches it for all192
query/filter/worker/size comparisons; another192 traced warm-query comparisons
match. Forty-eight measured cells cover both sizes, workers1/8, all three
predicates, two passes and BOTH raw/query arm orders. All768 complete ordered
top100 comparisons are exact. These are repeated comparisons over16 SYNTHETIC
vectors, not new MIRACL/recall or elapsed results.

Capture the actual snapshot max, cursor opens/closes, addressed mask reads and
borrow callbacks outside the count. Replay the same operations and full-block
word checksums, preserving the original coarse worker topology and the serial
LOW phase. Every measured query and raw replay has the same operation-count/
checksum signature as that capture. The allocator runs in a separate child
process, so libtest fixture threads cannot enter its armed window. Broker
reservations/cursors and actual native reader slots are zero after each query.

An initial SERIAL replay was not a matched parallel control. Preserving worker
topology still left query-minus-replay counts variable at eight workers, so its
strict zero-excess assertion was not a valid caller allocation oracle. That
initial observer was wrong; no allocation budget was raised to accept it.
Instead, a research-only allocator attributes every allocation INSIDE the same
query to caller, native provider, or unlabelled runtime. Provider labels surround
actual snapshot/cursor operations and drops; borrowed-block scoring callbacks
explicitly restore the caller label. Worker startup/teardown is distinguished
from the worker body. All categories and their sums, the raw control totals,
and the old diagnostic query-minus-raw difference remain in the results.
This is a ZERO-CALLER-GROWTH guard, not a zero-total-allocation certificate.

Result: caller allocation count is EXACTLY153 at one worker and315 at eight,
for both corpus sizes, all filters, both passes and both arm orders. These are
counts for this INSTRUMENTED private prototype, including tracing/broker wrappers,
not public production budgets. The variation belongs to the provider calls.
For example, one-worker All totals1443->9678 consist of caller153->153 and
provider1290->9525. Eight-worker All totals1791-1798 at the smaller corpus and
10038-10051 at the larger have caller315 throughout; the provider category
contains the remaining variation. Runtime is0 in these measured queries.
Allocation COUNT does not imply allocated bytes, CPU cost or resident memory.
No native provider performance fix is claimed from this attribution.

**Research unsafe note:** the category counter adds a scratch-only GlobalAlloc
implementation with the same System pointer/Layout forwarding as the existing
testkit counter. Its two unsafe calls and unsafe impl state that invariant;
const destructor-free TLS Cells plus atomics cannot allocate in the allocator.
No production allocator or testkit API changes. A property test checks256 varied
allocation/growth cases for u8/u64 and64-byte-aligned values, preserved contents
and alignment, nested labels and label restoration on panic. Each isolated
measurement process also calibrates five explicit allocations, requiring exactly
runtime1/caller2/provider2. This verifies the armed attribution path instead of
assuming the observer itself adds nothing.

A source-hashed sabotage allocates one8KiB Vec INSIDE every coarse HIGH borrow
callback. All48 cells still have exact ranked results and identical I/O counts/
checksums, but caller allocations rise by EXACTLY2*LOW_prefixes per query.
The strict growth guard fails at runtime with exit101: extra growth is2688
when prefixes grow192->1536. Putting the injection inside the callback calibrates
the critical provider-to-caller label restoration; misattributing scoring work
to the store must not make that regression invisible. The unmodified counter's
zero caller-growth allowance is unchanged.

Final private gate is green: fmt, workspace/all-target/all-feature clippy with
warnings denied,31 unit tests ( previous30 plus the counter property ) and one
isolated integration test. The known three dependency-only Flight warnings
remain. Source/lockfiles, the driver, all normal/test/fault binaries, production
and private dependency anchors are frozen before execution and verified after.
`SOURCE_STATE.json`, `BINARY_STATE.json`, `RESULTS.json`, `CHECKS.json`,
`SABOTAGE_RESULT.json` and logs preserve the frame; the exploratory serial and
threaded replay logs retain the rejected observer frames separately.

This closes the native CERTIFIED-path caller-growth check for this fixed-width
prototype. Whole-peer/client buffers, actual bounded/targeted RPC integration,
allocation coverage of retries/fallback, and qualified elapsed measurements
remain separate work. No root release gate, upstream gate, pin move or external
handoff occurred.


## 2026-10-18 -- Scaled8 progressive bands are exact, but do not reproduce Scaled12's read savings

At the user's request, tried the SAME exact coarse-frontier, cached LOW
refinement and strict discarded-witness certificate on actual Scaled8 codes.
These are fitted Scaled8 rows and their own prepared integer query weights,
not the HIGH8 portion of a Scaled12 row. No quantizer, stored-code ranking,
production source, upstream source, public pin or allocation budget changed.

Two separate frozen private studies:
`.agents-workspace/tmp/scaled8-progressive-20261018/` builds and checks the
persisted fixture and uses its co-resident packed8 control for exact fallback.
`.agents-workspace/tmp/scaled8-progressive-bands-20261018/` reopens that SAME
fixture and performs fallback solely through held HIGH and LOW cursors. The
second is the final split-only result below; it requires no packed8 copy for
fallback. Its complete full-query comparisons are independently repeated,
not extra distinct input vectors. The first frame's optimistic packed fallback
is retained separately, not described as a split-only implementation.

Construction: harness-prepared MIRACL EN/e5-small1,002,235 documents and
JA/ruri-v3-70m1,001,508 documents, D384. Fit production Scaled8 from each
corpus's complete fit matrix; encode every document in its original source
order. Build namespace7/32shards with packed8 plus HIGH4/LOW4 and HIGH6/LOW2
controls, LIVE and Term5 ( ID divisible by8 ). Every tile commits all bands,
control and memberships atomically. Tile7,140 is the LCM of all row capacities,
so tile patches never overwrite the previous tile's partial chunk. Checkpoint,
close and reopen before querying. This co-resident three-representation fixture
is diagnostic storage, not a proposed three-copy shipping format.

For D384: packed8 is48words/21rows per chunk; HIGH4 and LOW4 each24words/42rows;
HIGH6 is36words/28rows, LOW2 is12words/85rows. Signed HIGH uses arithmetic
right shift ( floor for negative codes ); LOW is unsigned. Reconstruct
code=(HIGH<<low_bits)+LOW. All769,716,480 EN and769,158,144 JA coordinate/band
reconstructions match persisted packed8. Another1,024 source-ID checks per
corpus seek the ORIGINAL vector file at first/last row and band boundaries,
re-encode with production Scaled8 and compare reopened packed rows. Source
vectors, fits, query files and serialized models are hashed in SOURCE_STATE.

Query frame: first32 queries/corpus, k100, batch16 plus the first TWO single
queries under All, Term5 and Not(Term5). Sweep retained M800/3,200/12,800.
The diagnostic coarse scan shares a max-(M+1)=12,801 frontier across these
retention trials; its heap CPU/capacity must not be attributed to a production
M800 executor. Gather the retained union once in ascending ID/prefix order,
copy integer LOW rows only, then restore coarse order for seeded exact heaps.
A candidate is skipped only when its upper bound is STRICTLY below kth;
equality remains eligible. The discarded witness must likewise be strictly
below exact kth, otherwise re-scan BOTH bands and return the full exact answer.
No future/oracle score drives selection, refinement, certification or fallback.

For low width r: coarse=2^r*sum(weight*HIGH),
upper_extra=(2^r-1)*sum(positive weights). An explicitly diagnostic counter
counts how many coarse+upper_extra bounds reach the independent true kth.
This uses the oracle floor only to describe the strict certificate's required
retention, never as an execution cutoff. For unfiltered HIGH4/LOW4, required
retention min/median/max is941,655/996,763.5/1,002,120 in EN, and
177,661/320,494/603,285 in JA. Four lost bits are a much larger uncertainty
under Scaled8 than under Scaled12; the four-bit frontier is not selective here.

Final split-only batch16 results, EACH row32 queries, requested forward bitmap
word-image bytes ( coarse+LOW gather+actual split fallback ) divided by one
exhaustive packed8 pass. These are not codec payloads, socket bytes, physical
reads, RSS or elapsed time. The scalar research helper materializes LIVE/ATTR;
that metadata and its allocations are excluded, not certified constant. Each
coarse pass still multiplies all384 coordinates per admitted row, so fewer
LOW dots alone are NOT fewer total dot products or an elapsed-speed claim.

| corpus/filter | HIGH4/LOW4, M800: certificates; read ratio | HIGH6/LOW2, M3,200: certificates; read ratio | HIGH6/LOW2, M12,800: certificates; read ratio |
|---|---|---|---|
| EN All | 0/32;1.7012x | 16/32;1.9901x | 32/32;0.9971x |
| EN Term5 | 0/32;1.6881x | 22/32;1.9857x | 32/32;0.9971x |
| EN Not Term5 | 0/32;1.7007x | 16/32;1.9897x | 32/32;0.9971x |
| JA All | 0/32;1.6929x | 32/32;0.9917x | 32/32;0.9971x |
| JA Term5 | 0/32;1.6768x | 32/32;0.9898x | 32/32;0.9971x |
| JA Not Term5 | 0/32;1.6928x | 32/32;0.9911x | 32/32;0.9971x |

HIGH4/LOW4 certifies NONE of the192 batch queries at ANY of the three M values.
Its M12,800 ratio is1.9951-1.9994x across those six groups. HIGH6/LOW2 M800
certifies50/192; at M3,200 it certifies150/192, and at M12,800 all192/192.
The last trial touches99.996-100% of the LOW prefixes: query batching makes the
retained union dense. Its roughly0.3% read saving largely reflects chunk
padding ( LOW2 packs1,020 words versus1,008 for the other widths ), not useful
coarse pruning. Single-query behavior is narrower evidence: JA query0/All at
M800 certifies with0.7661x reads, while query1 fails and requires fallback.
Do not extend that one-query saving to the batch or all queries.

Correctness:1,368 complete ordered (id, integer score) top100 comparisons in
EACH study, over64 distinct source vectors. Per study:192 control-versus-
production checks,1,152 split batch checks and24 split single checks. Production
batch Scaled8 is the unfiltered oracle; production same-snapshot filtered row
search is the filtered oracle. Final native gate: fmt, workspace/all-target/
all-feature clippy with warnings denied, and FIVE tests pass. Tests include all
256 signed byte values and positive/negative/zero weights, six-bit cross-word
sign extension, strict bound equality/small-ID ties, and a reopened filtered/
deleted-row fixture. No new unsafe code.

Three calibrated fault copies fail at runtime: remove HIGH sign extension,
allow equal discarded bounds to certify, or remove fallback. The first
fallback sabotage initially PASSED the original query fixture: it invoked
fallback conservatively but the retained candidates happened to contain the
true answer. Kept that log as `dev-fallback-sabotage-passed.log`; strengthened
the observer with a reopened two-row witness whose coarse codes tie but the
DISCARDED row has the larger exact LOW score. Removing fallback now returns
id0 instead of the independently checked id1. No oracle/property was weakened.

Both drivers resolve locks, freeze study sources/driver/fault plan and compiled
normal/test/fault binaries before running, then verify them afterward, along
with production/dependency anchors, input files and models. The dependency is
unchanged clean private yesno44d44ee751a2dc5e65b47b7a83fe992900f484a4,
rustc1.98.1. The final study hashes the original fixture-build provenance.
SOURCE_STATE/BINARY_STATE/RESULTS/CHECKS, logs and SUMMARY/ANALYSIS_STATE retain
all counters; the summary checks identical coarse/fine/cache/certification
counters across both fallback frames in all96 cells. No root release gate,
upstream gate, real peer/bounded RPC test, qualified timing or external handoff
is claimed.

Decision: do not promote HIGH4/LOW4 for Scaled8. HIGH6/LOW2 gives sound tighter
bounds and can help an individual query, but the tested batch policy does not
reproduce Scaled12's large read reduction. Keep the current Scaled8 format.
A production-quality SIMD/time A/B would be required before claiming an
arithmetic win for HIGH6; changing format on these counters alone is unwarranted.


## 2026-10-19 -- Current-source prefix reference is ready; native timing still lacks a quiet host

Resumed Scaled12 after the negative Scaled8 transfer result. Original upstream
was READ ONLY at clean c0801445d02f17038c071e9cda253b4c29835b7b. The channel
still has only whole-key LanesAcquire(snapshot, keys) and sequential
BlockAdvanceMany. Snapshot::lanes in yesno-channel/src/client.rs supplies no
prefix bounds or targets. Core's db/lanes.rs KeyLanes::new still uses
KeyStream::batch and has no bounded constructor; db/mod.rs exposes the useful
lower-level key_stream_prefix_range. ipc.rs remains strict VERSION3. Therefore
neither bounded/targeted served integration nor its latency measurement is
unblocked by the intervening upstream backup changes.

Retried the existing four-arm native elapsed driver, without changing its Rust
source/binary, query/control construction or qualification rules:
`.agents-workspace/tmp/scaled12-cache-elapsed-retake-20261019/`.
The candidate fast-core preflights observe host idle79% and80%, below85%.
Disk bi+bo40 and364 blocks/s pass the20,000 ceiling. Some eligible fast cores
are97-99% idle, but selecting one does not satisfy the HOST-wide rule; no
threshold/affinity exception is made. ZERO timing cells and zero timed queries
are launched. The unchanged binary remains
5f2a4137c9237ca209c58205f2ec4613a5080168eec348aa803c1fa50192f2eb.
The wrapper verifies source/driver/binary/production anchors and the earlier
clean private44d44ee dependency after the attempt. SOURCE_STATE/ELAPSED/CHECKS
and logs retain both preflights. No new speed or root release verdict.

Rather than add another synthetic algorithm, revalidated the EXISTING data-free
upstream access reference against a new clean PRIVATE clone of currentc080144:
`.agents-workspace/tmp/scaled12-prefix-current-20261019/`.
The clone is a sibling at
`.agents-workspace/tmp/scaled12-prefix-upstream-c080144-20261019/`;
no source in it or ORIGINAL ../yesno was edited, and no upstream gate was run.
The reference src/main.rs is BYTE-IDENTICAL to the earlier
`.agents-workspace/tmp/scaled12-peer-prefix-reference-20261018/` source. Only
its own package name/dependency paths change. Use a sibling clone: nesting the
path-dependency workspace inside this reference initially made Cargo attempt
to inherit workspace.package.edition from the reference manifest. The retained
`dev-nested-workspace-resolution.log` describes that packaging failure; moving
our own clean clone outside the crate resolved it without touching upstream.

The current-source private gate passes fmt, workspace/all-target/all-feature
clippy with warnings denied and all EIGHT tests; the release executable also
passes. All FOUR generated-fixture result groups, twelve aggregate arms and
13,044 full1024-word mask comparisons produce EXACTLY the previous RESULTS
and raw output ( byte-identical hashes ), including lane bytes/frame counts.
This is native held snapshots/streams plus the official INLINE codec, with
reader partitions exercised SERIALLY. It is not a real socket/arena/new-RPC,
MIRACL-query, concurrency, allocation or timing result on currentc080144.
The four calibrated faults remain the earlier reference's evidence; this
revalidation does not claim to rerun them. Study source/lock, driver,
normal/test binaries and clean private revision are frozen and verified.
SOURCE_STATE/BINARY_STATE/RESULTS/CHECKS and gate logs retain the frame.

Prepared the exact implementation request at the current reference's
`HANDOFF.txt`: preserve shared batch planning for bounded acquisition, then
held ascending target batches, fixed absent/duplicate slots, atomic validation
and poison semantics, existing quotas/borrow lifetimes and explicit VERSION3
compatibility. It names the runnable reference, prior64-vector/batch16 consumer
need and exact applicable limits, without presenting byte savings as speed.
No message was sent; the tmux destination is pending the user's reply. No
production Rust, on-disk format, public pin or upstream branch was changed.
Next progress is the upstream access-method implementation, real server/client
integration and qualified elapsed orders; further synthetic refinement checks
are not a substitute for that integration.


## 2026-10-19 -- Prefix access implementation handed to the current yesno session

The user explicitly requested delivery. tmux discovery finds no%664; the only
active yesno-working-directory pane is%2 ( session1:0.0, Claude ). Its composer
was empty. Sent the prepared request pointing to
`.agents-workspace/tmp/scaled12-prefix-current-20261019/HANDOFF.txt`, with the
current-source reference/gate frame, implementation order, explicit protocol
compatibility and acceptance requirements. Asked for acknowledgement, exact
revision/dirty state and applicable upstream gates, with no haiiie edits.
The recipient can queue it after its existing work.

Used bracketed paste then an EXPLICIT Enter. A second capture verifies the
complete submitted USER MESSAGE in the transcript and an empty composer;
this is delivery evidence, not acknowledgement or completed implementation.
`DELIVERY.txt`, `DELIVERY.log` and updated `HANDOFF_STATE.json` in that scratch
reference retain the text, destination, UTC time and hashes. The old pending-
destination entry above describes its earlier state and is not rewritten.
No upstream files/gates/pins were changed. Next: review their implementation
and applicable verdict, integrate the actual client/server seam and measure.


## 2026-10-19 -- Handoff receipt confirmed after recipient compaction

The user did not see the message. Re-inspected all visible tmux panes and the
same-user sockets under /tmp/tmux-*: only the default server is present, and
its sole yesno-working-directory session is Claude in%2, not the historical
Codex%664. Its conversation has since compacted. The visible context explicitly
lists the prepared HANDOFF.txt as read and shows partial KeyLanes range/target
edits; the recipient reports THREE uncompiled core files and is awaiting Bash
permission to compile/gate or an instruction to revert. This is receipt and
reported partial implementation, NOT a build/gate or completion verdict.

Saved `RECEIPT.log` and updated HANDOFF_STATE in the existing current-prefix
scratch reference. The input area shows "revert the three files". I initially
misidentified that as an unsent draft; the user subsequently confirmed it is
only a PLACEHOLDER, not typed text or a revert instruction. Corrected this
never-true draft claim in place. No keys were sent during that inspection.
The user also confirmed%2 is the intended recipient; no other yesno pane or
same-user default-directory tmux socket is visible here.


## 2026-10-19 -- Placeholder clarified; visible handoff follow-up is being handled

User confirms%2 is correct and "revert the three files" is a placeholder.
Sent a SHORT follow-up there, with explicit Enter, pointing to the same
HANDOFF.txt and asking for a visible acknowledgement/current blocker. Explicitly
stated that the placeholder is not a revert request. The submitted message is
visible and the recipient has resumed actual Bash calls ( read-only revision,
status and process checks, allowed by its own tool review ); it has not yet
reported a gate/completion verdict. FOLLOWUP.txt and FOLLOWUP-RECEIPT.log in the
current-prefix reference retain this delivery. Corrected the earlier false
unsent-draft account in place as allowed by AGENTS.md, without rewriting the
historical reports of the recipient's claimed Bash-permission blocker.


## 2026-10-19 -- Yesno explicitly acknowledges and resumes implementation

The follow-up now has a visible response in%2: "Bash is working again — the
classifier denials that blocked me have cleared. Acknowledging the handoff and
continuing." It ran its own yesno-core cargo check and is reviewing its pending
range/target changes. This supersedes the reported permission blocker; it is
not a completed implementation or gate verdict. Saved that actual response in
the current-prefix reference's FOLLOWUP-RECEIPT.log and marked acknowledgement
confirmed in HANDOFF_STATE.json. No additional instruction, revert or upstream
source change was made by this session.


## 2026-10-19 -- Shipped prefix API passes an independent official-client process test

User reports upstream completion. Read-only review first observed13 dirty
files on c080144 while the owner was committing; HEAD then became clean
c5b3696a59dca077ca7f4ececedf20145f184b5b. It implements the requested seam:
KeyLanes::in_prefix_range, shared batched range planning, check_targets and
seek_block, LanesAcquireRange/BlockSeekMany, and official-client
lanes_in_prefix_range/seek_many. VERSION is now FOUR; an old daemon/client
pair must be upgraded together rather than probing the strict old stream.

Source review confirms bounds are checked before packing48-bit endpoints;
END..END exits with a shared empty plan; range construction keeps batch
planning; sequential and target moves share last; complete caller-input
validation precedes mutations; operational errors poison/drop partial lanes.
The client takes a borrowed prefix slice and validates positional replies.
Its advance consumes a target batch then STOPS: it does not silently resume
sequential scanning beyond targets; the next seek_many supplies another batch.
SDK requests still encode an owned frame internally, so the borrowed API is
not evidence of allocation-free IPC.

Upstream owner reports gate.sh and gate-pg.sh green, including two PostgreSQL
regressions. Read the actual final success markers in its scratch gate2.log
and gatepg.log, WITHOUT running an upstream gate or editing its tree. The
logs do not carry a SHA; the owner ran them on the pre-commit working tree,
then added comment-only reasoning/a calibrated restoration before committing.
Record that exact evidence level, not a clean-commit upstream rerun.
UPSTREAM_VERDICT.json under the new consumer study records their paths,
hashes, tails, claimed revision and committed tree. The known upstream gap
lane-handle-poisoning-is-untested-above-the-engine remains: source looks right,
but no Session seek/read failure is injected by this validation either.

Independent consumer study:
`.agents-workspace/tmp/scaled12-prefix-live-20261019/`, with an untouched clean
PRIVATE source clone at
`.agents-workspace/tmp/scaled12-prefix-upstream-c5b3696-20261019/`.
No dependency/pin or shipping Rust change. Keep the earlier standalone
RangeLanes reference as a native oracle; add a real-process host using upstream
Host/Session and the actual official client. This host runs the public frame
dispatcher and real SCM_RIGHTS/memfd arena, not yesnod's listener lifecycle,
credentials, follower cutover or shutdown machinery. Do not call it a yesnod
E2E test.

Fixture is the same generated/checkpointed/reopened two-shard512-prefix
construction: nonzero-start Runs, Arrays, Bitmaps, holes, keys11/22/999/11
( absent and duplicate lanes ), plus the2^48-1 sentinel. Independent load/iter
bit construction supplies every expected1024-word mask. Shipping native
KeyLanes::in_prefix_range is additionally checked against the retained
RangeLanes oracle before the parent releases the DB and the child opens it.
The child's actual Db readers must return toZERO after every closed session.

Four child hosts: arena/inline, configured max_blocks1/64, max_lanes4,
max_handles2, max_snapshots2. Client reads the actual greeting: arena advertises
1/64, inline1/32. For each host: twelve sessions for Whole/Window/Targets x
one/eight SERIAL reader partitions x dense/sparse targets, then an edge session.
Eight partitions are NOT eight simultaneous workers. Sparse targets are every
17th relative prefix. The parent consumes only the requested targets even if
Whole prefetched farther; host counters include that produced payload.

Total48 main cells,52 sessions,52,272 full1024-word mask comparisons exact.
The52,176 main comparisons repeat the same generated shapes across four host
configurations; another96 compare current block/highest-prefix and old/new
snapshot masks. They are NOT vector queries or top100 comparisons. Edge cells
also test invalid/empty/END ranges, zero keys, two-handle exhaustion/reuse,
local and SERVER rejected target batches preserving the existing payload,
maximum-prefix reads, and old/new snapshots after one atomic two-entry Apply.
Mutation version and changed-entry count are distinct fields and checked as
such. After graceful host exit, reopen the DB and check both committed edits.

Actual measured sparse payload bytes ( configured64, four lanes; descriptor-
defined arena bytes written or inline bytes, includes prefetch ):

| transport | serial reader partitions | Whole | Window | Targets |
|---|---:|---:|---:|---:|
| arena | 1 | 3,591,910 | 3,591,892 | 196,842 |
| arena | 8 | 17,221,454 | 3,591,892 | 196,860 |
| inline | 1 | 3,591,910 | 3,591,892 | 196,842 |
| inline | 8 | 16,458,738 | 3,591,892 | 196,860 |

All twelve actual inline/configured64 payload AND response-block counters
match the preceding native inline-codec reference at the SAME advertised32
limit. Arena's64-block prefetch has a different Whole count; do not merge it
with the32-block frame. Socket request/response bytes are separately retained
in RESULTS, not folded into these payload figures. These are GENERATED-fixture
savings, not the earlier64-vector MIRACL76% result or any latency improvement.

Final private gate: fmt, workspace/all-target/all-feature clippy -D warnings,
eight reference unit tests plus ONE subprocess integration test all pass.
The default release/reference output remains byte-identical to the prior
four-group output. A calibrated fault changes Run decoding from inclusive
lo..=hi to lo..hi in the CONSUMER ONLY; the separate-process integration test
fails at prefix3/lane0, proving the full-word check sees the transport boundary
rather than only counts. No upstream source was sabotaged or changed.

The development native-overlap check initially inferred32-bit scratch arrays
because it only compared them with each other, and panicked on a shift above31.
Explicit Mask/u64 typing fixed that observer; it was not an upstream defect or
an oracle relaxation. Kept the failed dev-test.log separately. Final source/
normalized locks/driver and normal/test/fault binaries were frozen before
execution and verified afterward with the clean private revision and shipping
anchors. No new unsafe code. SOURCE_STATE/BINARY_STATE/RESULTS/CHECKS, logs and
the separately recorded upstream verdict preserve the construction.

Conclusion: the real v4 access seam is independently validated for consumer
integration. Next wire the cached Scaled12 executor and its shared reservation/
retry policy to it, then validate actual yesnod and measure qualified elapsed
orders. No public pin move, production format/scorer promotion, MIRACL query,
allocation, actual yesnod/follower or latency verdict is claimed here.


### 2026-10-19 -- Live validation also rejects an invalid later target atomically

Hardened the same live integration before final reporting: when the negotiated
cap permits two targets, send ASCENDING [5,512] to a [0,512) handle whose current
block is2. This passes SDK order/length checks and reaches the actual SERVER;
only the LATER target is illegal. Its Fault must preserve block2 and its full
arena/inline payload, and a subsequent target3 must still work. This catches a
server that validates/executes the first target before inspecting the second.
Re-froze and reran the whole private fmt/Clippy/eight-unit/one-integration gate,
release native counter check and calibrated real-boundary Run fault: all pass
or fail as intended, with the SAME48 main cells and52,272 counted masks. More
payload-preservation/native-overlap assertions exist outside that named counter;
it is not a census of every assertion. RESULTS is byte-identical to the earlier
successful run. VALIDATION_BUNDLE records the final study/upstream-verdict hashes;
source, binaries and clean private revision verify after the final run.


### 2026-10-19 -- Cached Scaled12 executes exact v4 prefix queries through real yesnod

Integrated the official v4 client from clean private yesno
c5b3696a59dca077ca7f4ececedf20145f184b5b with the existing PRIVATE fallible
cached executor and shared-session reservation broker. Construction and frozen
inputs/driver/binaries/counters are under
`.agents-workspace/tmp/scaled12-v4-executor-20261019/`. This is an actual child
**yesnod**, not the preceding public-Session host. Both arena/SCM_RIGHTS and
inline paths use the same snapshot. General lanes retain repeated/backward
reads by releasing and reopening before a backward seek; prepared LOW targets
use their own forward-only interface, borrowed slices and fixed64-prefix
scratch. Optional mask groups and mandatory HIGH/LOW handles all pass through
one broker; no quota or worker limit was raised. No bare borrowed row is cached
across an RPC. This remains research code, not a shipped SetStore/scorer.

Cargo cannot encode two same-version/path yesno-channel packages in one lock.
The study therefore copies the earlier private haiiie core/embed/peer/testkit
sources, changes ONLY their research manifests/workspace paths to the clean
c5b3696 clone, and builds one coherent dependency graph. No source in the
original yesno tree or private upstream clone was edited; no upstream gate was
run. The original owner's two green gate markers remain non-SHA-bound evidence
as recorded in the preceding entry. Public YESNO_REVISION, shipping Scaled12,
Python and peer sources remain unchanged by this work.

Data: private copies of the existing independently built EN/JA e5-small paired
packed/split fixtures, respectively1,002,235/1,001,508 rows, D384, namespace7.
The packed store supplies the unmodified production exhaustive Scaled12 oracle;
yesnod alone opens the separate split HIGH8/LOW4 store, which has no META or
FWD. Verify its format/model marker, LIVE cardinality and absent META/FWD before
querying. Query inputs are the FIRST16 vectors from each harness-prepared MIRACL
corpus,32 distinct vectors total, not the older64-vector sweep. Model/query and
BUILD hashes are in FIXTURE_STATE. Batch16, k100, M800, filters All/Term5/Not5,
workers1/8, Whole/Window/Targets and both transports produce72 cells and1,152
complete ordered top100 (ID AND integer score) comparisons. All are exact and
certify without fallback. Eight additional cells use M100 on the first TWO
vectors: all16 queries require full exact fallback and also match the oracle.
Total:80 cells,1,168 full top100 comparisons, zero mismatches.

The byte/operation frame is the QUERY BODY after connection/snapshot setup;
release frames are included, snapshot teardown is excluded. Lane payload counts
are descriptor-defined bytes written into the shared arena, or inline bytes,
including prefetch; they are NOT arena socket bytes, resident storage, latency
or kernel arithmetic. An independent transparent bridge forwards the real
frames and descriptor. At8 workers, unfiltered batch16:

| corpus | Whole lane bytes | Window lane bytes | Targets lane bytes | request/reply pairs, Whole / Window / Targets |
|---|---:|---:|---:|---|
| EN | 1,956,946,432 | 586,448,988 | 470,286,428 | 3776 / 1168 / 947 |
| JA | 1,955,471,872 | 585,990,236 | 435,970,140 | 3774 / 1168 / 882 |

Both transports give those same payload counts. Across all filters/corpora,
windows remove70.03-70.04% versus Whole; targets remove75.97-78.18%, or a further
19.81-27.17% versus windows. At ONE worker windows remove at most0.019%; targets
remove19.81-27.18%. These are actual real-server counts on this32-vector frame,
not a transfer of the earlier codec estimate. Coarse/fine score counts, observed
HIGH/LOW chunks, cache rows and fallback flags remain identical between the
three access arms in every matched cell. ANALYSIS asserts these invariants.

The final private fmt/workspace-all-target-all-feature Clippy/test gate passes
38 tests. The new actual-server test has144 complete TOP1 comparisons over TWO
synthetic vectors (48 certified/96 fallback), configured handles2/16 and lanes1/2,
workers1/8 and both transports. Tight quotas decline optional masks rather than
steal fallback capacity. Active/reserved/extra counters return to zero; measured
server reader slots drain1->0 before each next connection, and normal shutdown
is graceful. Every observed peak stays within the advertised cap. Backward and
repeated general-lane reads match native masks. The earlier typed-error/retry
and broker tests are retained; actual v4 follower-cutover and whole-client
allocation coverage are still OPEN, not inferred from the old v3 tests.

A separate frozen fault package flips LOW word0 bit0 after the real target RPC.
The actual-server test fails on the certified query's score (423810 instead of
398880), while the fallback query's result remains unchanged. This tests the
query-level observable rather than counts. Normal, test, server, fault and
analyzer source/binary hashes verify afterward; upstream stays clean. No new
unsafe code. VALIDATION_BUNDLE binds logs/results/manifests/normalized locks and
the separately recorded upstream verdict.

No elapsed benchmark was launched or claimed. A post-run rest preflight records
host idle76.27% and bi+bo180,935 512-byte blocks/s: BOTH quiet gates fail. The
server here is a debug correctness binary. Next: a release-server timing study
with both complete orders and quiet edges, actual v4 cutover/retry and allocation
qualification, then a separately gated production/pin decision. The scalar
pager was copied from today's peer; its full-domain last-block endpoint still
needs a dedicated conformance check before treating this research adapter as a
complete SetSnapshot replacement.


### 2026-10-19 -- Integrate the named progressive Scaled12 format, bounded peer cursors and exact fallback

On the user's explicit request to integrate the sound prototype, implemented
**peer-bounded-and-targeted-lanes** in production and closed its research-only
integration backlog. Remaining timing/provider/deployment qualification is now
**progressive-scaled12-qualification** in TODO. This is an OPT-IN format, not a
silent replacement of packed Scaled12 or an approximate search mode.

Runtime surface: `haiiie_embed::ProgressiveScaled12<S>` accepts the measured
384-coordinate Scaled12 geometry and works over YesnoStore or PeerStore.
Python `Scaled12Index.open_local(..., progressive=True)` is a real runtime
caller; the option must repeat on reopen. The separate50-byte META header has
its own magic/version, canonical model identity and geometry. Disjoint FWD_HIGH
and FWD_LOW kinds0x22/0x23 contain signed high-byte and unsigned low-nibble rows;
there is no full FWD duplicate or source float. Ordinary packed Index open and
compaction reject this header. Packed creation now reserves the new kinds too,
so a foreign band key cannot be mistaken for an unused namespace. Other
geometries, implicit conversion and ordinary compaction are explicitly not
supported for this format. Atomic put/overwrite/delete/re-add/term operations
keep both bands and LIVE in one transaction. Point/range fallback remains
available when a backend cannot commit native patches.

Soundness: every signed12-bit coordinate decomposes EXACTLY as16*h+l, with
0<=l<=15, including negative values. Coarse scores use the existing signed-byte
SIMD/scalar implementation and the SAME prepared i64 weights as packed Scaled12.
The omitted contribution is at most15*sum(max(weight,0)). Parallel disjoint
windows submit each ID once into shared per-query top-(M+1) heaps. Relaxed
atomic score floors only reject STRICTLY smaller coarse scores; stale floors
do extra work. The M+1th row bounds EVERY discarded row. Final certification
also requires a STRICT bound below the exact kth score; equality refines for
external-ID ties. Queries not certified run the complete split-row scan,
deduplicating already scored seed IDs. The slow exhaustive selector and the
ordinary packed scorer remain reachable. LOW tasks are sorted by ID/prefix,
batched through bounded scratch, and copied into request-owned rank slots;
no borrowed descriptor or slice escapes an RPC. Tiles hold at most16 queries;
frontier allocation is also capped by LIVE cardinality. Coarse workers are
capped at eight; LOW refinement and fallback are serial. Work counters describe
the successful attempt, not discarded retries.

Storage interface: core exposes PrefixBatches, a quota reservation hook and a
reused FilterCursor over the EXISTING full Boolean/term/ID algebra. Native
sparse reads use upstream KeyLanes validation/seek; ordinary native lanes retain
their repeated/backward contract. PeerStore uses official-client bounded opens
and seek_many, advertised limits and a SINGLE Shared budget across snapshot
clones. Mandatory data capacity is reserved before optional mask opens. A
cursor-owned ticket drops server cursors before releasing capacity; partial
acquisition rolls back. When reservation or optional lanes are unavailable,
exact addressed reads remain. General peer lanes release/reopen on backward
reads, while prefix batches have their separate forward-only contract. Every
store error drains all workers and drops the whole attempt/cache/heaps; only
typed expiry permits bounded fresh-snapshot retry. This avoids importing the
prototype's fixed namespace/Term5 predicate, profiling clocks or research API.
No new unsafe block was introduced; peer bitmap borrowing uses bytemuck.

Pin and build: YESNO_REVISION and all four CI checkouts move9ed609f -> clean
c5b3696a59dca077ca7f4ececedf20145f184b5b, which supplies protocol4. Client and
server must upgrade together. The consumed upstream verdict is the original
owner's two reported green gates, whose observed final markers/hashes remain
in scaled12-prefix-live-20261019/UPSTREAM_VERDICT.json. Those logs do not
self-bind a SHA; no new clean-clone upstream gate verdict is claimed or run by
haiiie. The original upstream checkout remains clean. Building yesnod for our
own E2E gate is an integration build, not an upstream gate.

Production gates and calibrated evidence ( source/results/log hashes under
`.agents-workspace/tmp/progressive-integration-20261019/` ):

| gate / audit | verdict | actual frame |
|---|---|---|
| QG baseline and structure | PASS | final gate.sh reaches11/11 steps;239 Rust tests defined; workspace fmt, all-target/all-feature Clippy -D warnings, workspace tests and every structural check green |
| QG exactness / durability | PASS | new reopened independent signed-coordinate dots, both forced paths, negative extremes, row/block seams, all filter forms, mixed certification/fallback, equal discarded bounds, stable-ID mutations, old snapshots, oversized k and batch tails; existing forced binary paths stay green |
| QG failure isolation | PASS | second LOW-prefix read fails after partial cache fill; expiry deletes the old winner and retries onto the measured next version only after native reader count0; permanent failure acquires once and returns error |
| QG caller allocations | PASS | allocation-free in-memory provider,192->1536 prefixes,16 queries/k4: certified73->73 calls at1 worker and249->249 at8; forced full29->29 at both settings; ZERO growth permitted, no existing budget raised |
| QG socket boundary | PASS |19 real channel tests, arena/inline, production progressive versus native, cap4/threads8 reservation clipping and optional-mask decline, foreign-handle addressed fallback, cursor-owned reservation lifetime, scalar last storable ordinal and the retained Run/container/partial-acquire regressions |
| QG real-process scenarios | PASS |6/6 Monty scenarios, including two new progressive scenarios: separate yesnod, leader arena/inline, follower bootstrap/catch-up after stopped writes, changed code/deletion, owner restart and independently computed complete ordered signed dots; k1 forces full fallback, k4 checks complete small sets |
| QG Python | PASS | fresh rebuilt extension, protobuf generator check,34/34 pytest cases including exact NumPy dots,17-query tails, filters, mutations/reopen, wrong-format refusal and unsupported geometry |
| QG boundary / unsafe / docs | PASS | core remains2/2 direct dependencies, unstable Arrow confined to yesno_store, no new unsafe, all public runtime types documented and source layout/current pin/CLI/slug/self-contained-doc checks green; bench untouched |

Sabotages were applied to a PRIVATE copied workspace only. Changing the
certificate < to <= fails the equality regression ( healthy fallback count1,
fault0; the fixture's discarded ID0 ties retained ID100 ). Adding one
black_box(Vec<1024 words>) per data visit preserves the independent complete-hit
oracle but fails allocation growth at265->1609 calls (+1344); the allowed
growth is0. Restoring the private source hashes makes both test binaries green.
The calibration table is recorded in the allocation test itself. No test or
budget was loosened to pass.

The gates exposed observer/build defects worth retaining. The first new endpoint
fixture tried u64::MAX, but upstream reserves that value; the true maximum is
ORDINAL_MAX=u64::MAX-1. The corrected fixture asserts exact last-word bits in
both transports, not a relaxed cardinality check. The changed-version test
initially hardcoded2, overlooking the metadata-creation commit; it now measures
the pre-fault version and requires EXACTLY +1. The partial-acquire wire injection
initially matched only LanesAcquire and therefore missed the new Range frame;
it now injects on both forms and still requires one actual rollback release.

A shared Cargo target across the two workspaces produced a stale yesno_core
identity mismatch while building yesnod; the graph contained one source and a
fresh isolated server target built successfully. gate-e2e.sh now isolates the
yesnod workspace artifacts when CARGO_TARGET_DIR is set and resolves the binaries
accordingly. The Python environment also retained an old editable native .so:
the first new cases correctly failed ImportError. A forced uv reinstall rebuilt
the extension; all34 tests then passed. The Python gate instructions AND CI now
force that rebuild before generator/pytest, rather than silently testing stale
Rust code. No upstream source or lockfile was edited to clear either issue.

No production elapsed-time improvement is claimed here. The earlier prototype's
1,168 exact MIRACL comparisons and75.97-78.18% eight-worker payload reduction
motivate this integration; they are not a fresh timing of the shipped runtime.
Release-server quiet-host timings in both complete orders, build/cold frames,
provider allocation attribution and mid-query follower-rebootstrap qualification
remain in the new TODO. Packed remains the default until that evidence exists.

Post-gate documentation audit: public result-field docs now state that coarse
rows are per tile, LOW visits can repeat or resolve absence, and counters exclude
discarded attempts. This was a comment-only source change after the full gate;
workspace fmt/Clippy and both progressive test binaries were rerun successfully.
VERIFICATION binds the final source/pin/lock hashes and all gate/calibration logs.


## 2026-10-20 -- Qualify production progressive rows and retain native lane lookahead

Continued **progressive-scaled12-qualification** on the integrated D384 HIGH8/LOW4
runtime. Research and provenance are under
`.agents-workspace/tmp/progressive-qualification-20261020/` and its `-fixed-`
follow-up. These are release native calls, not Python or yesnod elapsed timings.
The source is current haiiie HEAD c2946e4 plus the recorded working-tree code,
Rust1.98.1, yesno c5b3696. The original sibling acquired an unrelated channel.rs
edit during preparation; the driver refused its dirty status before any query
or timing run. Experiments then used a private archive of the recorded pin,
and the final integration gate uses a separate clean local clone at that pin.
No upstream file, gate or commit was changed or run.

Fixture construction copies the validated2026-10-16 harness-prepared EN/e5-small
and JA/ruri-v3-70m paired indexes. A new production `ProgressiveScaled12` creates
its own header, then native chunk batches rekey the old research HIGH/LOW
containers and copy LIVE/ATTR5. This is a search fixture conversion, NOT a
ProgressiveWriter ingest/build benchmark or a public migration facility. After
checkpoint/drop/reopen, complete prefix/container sets agree, LIVE and ATTR
agree with packed, and independent unpacking checks all384 coordinates of
1,002,235 EN and1,001,508 JA rows:769,437,312 coordinates, zero differences.
Original inputs remain untouched. Model and full query-file hashes are bound.

For each corpus, prepare the first32 queries, batch32 (two tiles16), k100,
frontier factor8. Complete ordered scores and IDs match current packed Scaled12
for both1/8 workers; two queries each also cover Term5, Not(Term5), and forced
full split scans. Each final corpus run checks74 full top-100 lists,148 total;
the pre-fix run and post-fix run each pass, with the same unfiltered fingerprints.
All32 unfiltered queries certify at both worker settings. EN counts2,004,470
coarse rows across the two tiles,9,501 exact LOW scores and19,330 LOW prefix
visits; JA2,003,016/6,540/18,877. These counters are not total arithmetic or
physical-byte reductions: HIGH still scores all admitted rows against the tile.

No timing cell was launched: fixed eight-core rest samples failed both the
host and participating-core CPU tests, and disk also failed at the query-stage
samples. Before the fix EN was68% host idle,26,176 blocks/s and only3/8 pinned
cores >=85% idle; JA62%,107,496 blocks/s,3/8. The driver requires all selected
cores and host >=85% idle, disk <20,000 512-byte blocks/s at BOTH edges, three
repeats in BOTH complete arm orders. Failed preflight is a held measurement,
not a slow result. The final post-fix samples are retained separately. Served,
cold, build/checkpoint and peak-memory qualification remain open; packed remains
the default. No prototype payload ratio is promoted into a production speedup.

A useful allocation finding did not depend on host quietness. A second release
instrument reproduces the shipped in-memory guard's exact sparse fixture on
native YesnoStore AFTER flush/drop/reopen: one live row per42 IDs,192/1536 LOW
prefixes,16 queries, k4, complete independent signed-dot top-k, three repetitions
per1/8-worker and certified/forced-full cell. Setup and snapshot acquisition are
outside the allocator interval; native ownership/planning is INSIDE it. Separate
binaries and source/lock hashes bind before and after. Results:

| prefixes | path | before calls, three repeats | after calls, three repeats |
|---|---|---|---|
|192| certified,1 worker |790/711/711|788/709/709|
|1536| certified,1 worker |5178/4830/4830|5176/4828/4828|
|192| forced full, serial |5625/5625/5625|656/656/656|
|1536| forced full, serial |178233/178233/178233|4775/4775/4775|

The forced full path remains serial even with threads8 requested; both settings
produce the same full-scan counts. All24 cells in each arm return complete exact
hits. First-call certificate counts include cold provider bookkeeping; the raw
rows preserve that difference. These are allocation CALLS, not bytes, peak memory
or latency. Persisted ownership wrappers still allocate linearly; this does not
replace the caller-only zero-growth proof with a whole-provider constant claim.
Artifacts: `progressive-native-allocation-20261020/` and
`progressive-native-allocation-fixed-20261020/`.

The cause was haiiie's `YesnoLanes::chunk`, not yesno set arithmetic. A missing
requested prefix consumed the next populated chunk and set its `next` after that
chunk. A subsequent forward read then satisfied `block < next`, reopening and
rebuilding the original stream plan. Sparse full refinement asks for both HIGH
halves even when one is absent, repeating this pattern. The adapter now holds
one consumed chunk per lane, tracks the last REQUEST separately, reuses the
lookahead for absent/repeated forward reads, and reopens only on a truly backward
request with the original bounds. Single/all-lane visitors borrow those stored
containers directly. An intermediate version cloned owned Array payloads and
was rejected by the unchanged new budget (539->667 calls at128 chunks).
Every cached read checks snapshot eviction first. No unsafe or public API added.

New native allocation guard warms a reopened key with128/512 odd singleton
prefixes, then compares the exact same present reads with extra absent probes,
repeated present reads, and EOF. Every mask word and visitor count is asserted;
ZERO extra calls are permitted. Healthy410/410 and1588/1588; the original adapter
in a PRIVATE copied workspace gives411/6811 at128 and fails (6400 extra calls).
The larger faulty case is not run after that failure. A second test checks bounded
Array/Run/Bitmap visits, gaps, repeats, genuine rewinds, EOF, and snapshot eviction
with both cached-present and cached-lookahead handles. Removing only the explicit
eviction check in another private copy fails the typed-expiry assertion. Live
source was never sabotaged. Calibrations: `progressive-gap-calibration-20261020/`;
clean controls and workspace gate: `progressive-gap-gate-20261020/`.

The final gate result and final source binding follow below. The existing239
Rust tests remain; the two targeted regressions bring the declared total to241.

Typographic correction in place above: the disk threshold is20,000 blocks/s,
with512 bytes per block; the initially concatenated unit was not a number.


Final quality-gate verdict for this continuation: PASS on the final isolated
haiiie source with a clean c5b3696 sibling. All92 Rust/manifest/pin file hashes
match the main worktree byte-for-byte. `gate-final.log` reaches11/11 steps:
workspace fmt, all-target/all-feature Clippy -D warnings, all241 executed Rust
tests, and every structural check pass. No oracle or existing allocation budget
was loosened. The first gate correctly failed on a redundant `ref` (the visitor
now borrows a container rather than receiving one) and on missing Git discovery
in the copied workspace, not missing Dockerfile bytes. The former was removed;
initializing the private copy's Git boundary lets the unchanged discovery script
see its untracked Dockerfile. The complete gate was rerun, not bypassed.

The final release native allocation instrument was rebuilt after that Clippy
cleanup and reproduces656/656/656 and4775/4775/4775 forced-full calls at192 and
1536 prefixes, all24 cells exact. Its source, lock, binary and consumed dependency
hashes were checked before/after execution under
`progressive-native-allocation-final-20261020/`. The million-row post-fix comparisons
precede only the redundant-reference cleanup and calibration doc comments; no
scoring, bound, storage or traversal logic changed afterward. Final source and
artifact/log bindings are in `progressive-gap-gate-20261020/VERIFICATION.json`.
Post-fix quiet samples still refuse timing: EN60% idle/58,384 blocks/s/4 of8
pinned cores idle; JA59%/11,340/4 of8. These are failed preflights, not elapsed
performance results.

| quality-gate section | verdict | evidence / scope |
|---|---|---|
|1 baseline/structure|PASS|final full gate11/11 on matching source and clean pinned sibling;241 tests executed|
|4 exactness|PASS|forced kernels, scalar oracles, full stored-coordinate/corpus comparisons; bounds unchanged|
|5 coverage|PASS|reopened native full-word/bounds/eviction tests and two private calibrated faults|
|6 allocation|PASS|zero extra calls for gaps/repeats, existing budgets intact; whole-provider counts retain their separate frame|
|7 boundary|PASS|core2 dependencies, unstable Arrow in one module; no upstream edits or upstream gate runs|
|8 research/constants|PASS|instruments stay in scratch; no new public API or tuning constant|
|9 unsafe|PASS|none added|
|10 documentation|PASS|module rationale, architecture, test layer, count and backlog updated; no docs/ source-path leak|
|11 journal/backlog|PASS|construction, failed gates, corrections and remaining qualification recorded|

Conditional Python/frontend, bench-harness and deployment/startup scenario reruns
are out of scope for this native cursor change; no files on those surfaces were
changed in this continuation. The full Rust gate does include the19 socket
conformance tests. Earlier integration Python/E2E verdicts are retained as dated
history, not recast as new executions. No discretionary commit was made.


## 2026-10-20 -- Qualified progressive Scaled12 native batch throughput

Continued **progressive-scaled12-qualification** without changing production
Rust or the published pin. All92 Rust/manifests/pin hashes match the earlier
241-test green isolated gate. Measurements use its clean private yesno
c5b3696a59dca077ca7f4ececedf20145f184b5b clone and matching haiiie source
( HEAD c2946e4 plus the recorded working-tree implementation ). The original
sibling is now d88a754; it is NOT the source of these binaries, and no pin move
or upstream gate verdict is inferred. Native/peer clients and yesnod are release
builds with Rust1.98.1. yesnod was built in the separate server-workspace target,
then copied to a frozen artifact; building this private server is not running
an upstream gate. No upstream source was edited.

Evaluation frame: the reopened harness-prepared EN/e5-small1,002,235-row and
JA/ruri-v3-70m1,001,508-row D384 fixtures verified in the preceding entry.
Use the first32 query vectors per corpus, k100, frontier M800, and a32-query
batch ( two fused tiles16 ). Both packed Scaled12 and progressive return the
complete ordered integer-score/ID top-100. Models/query preparation, opens and
snapshot acquisition are outside the timer. The public batch call includes
weights/heap/cursor setup, worker launch/join, LOW caching and top-k; construction
of the four small diagnostic fields is also inside the progressive interval.
Hit equality checks and output serialization are outside. One/eight-worker
comparisons are separate. Every process inherits the SAME fixed CPU set
6,7,9,10,14,15,18,19; no source or binary was rebuilt during timing.

These are **median batch elapsed /32**, not single-query latency or Python/gRPC
end-to-end time. Each qualified group contains three COMPLETE packed/progressive
pairs followed by three COMPLETE progressive/packed pairs, six measurements
PER ARM. Every cell passes host idle >=85%, disk <20,000 blocks/s (512-byte
blocks), ALL8 selected cores >=85% idle, and the canonical own-process-idle
retake check, at BOTH edges. An interrupted attempt is discarded as a whole;
passing fragments never fill another attempt's holes.

| corpus / workers | packed median ms/q (min-max) | progressive median ms/q (min-max) | ratio of medians |
|---|---|---|---|
|EN /1|19.306 (19.263-19.448)|8.566 (8.272-8.639)|2.254x|
|EN /8|4.997 (4.648-5.700)|2.839 (2.606-3.052)|1.760x|
|JA /8|5.178 (4.681-5.610)|2.911 (2.683-3.116)|1.779x|

The per-order medians retain the gain ( eight-worker ratios1.755-1.800 across
both corpora/orders ); this is not one favorable engine ordering. Median native
process CPU ms/query: EN1 packed19.303/progressive8.561; EN8 25.449/11.584;
JA8 25.306/12.259. Those are total process CPU, NOT wall time. All timed
progressive queries certify without full fallback; complete score/ID equality
is asserted in the timed binary after each API call. There are64 distinct input
queries. Initial conformance contributes148 full top-100 comparisons; the
additional JA retry process contributes74. All executed timing attempts,
including failed groups, add2,016 complete comparisons (1,152 of these in the
three qualified groups), zero mismatches. Repeated checks are not additional
independent query coverage.

EN1's first attempt failed on disk activity and its fresh second attempt
qualified. EN8 and JA8 qualify. JA1 does NOT: both original whole attempts and
three further whole retakes failed CPU/disk/core edge checks. Its partial
numbers are retained but excluded, with no comparative timing published.
No quietness threshold was raised and no co-tenant was stopped. The native
source/lock/driver/binary hashes were frozen before execution and checked after;
inputs were post-checked against the earlier frozen model/query hashes, and
filesystem ctimes precede this frame's source freeze. No model/query input was
rewritten. Raw attempts and computed ranges/order medians:
`.agents-workspace/tmp/progressive-latency-qualification-20261020/`, especially
`SOURCE_STATE.json`, `RESULTS.json`, `ja-serial-retake/` and `ANALYSIS.json`.

A release served follow-up uses the ACTUAL production PeerStore, not a protocol
simulator, in arena and inline modes over separate yesnod processes. For an
A/B within a served deployment, copy the packed fixture and rekey the verified
progressive HIGH/LOW/LIVE/ATTR containers into namespace8, leaving packed in7.
Both representations share one DB and ONE pinned peer snapshot ( no mutations
while querying ). This intentional duplicate representation is a benchmark
fixture, not a progressive storage requirement or public migration API. Before
experiments, the final client reopens and compares ALL copied container bits
with the original progressive namespace; model-bound opens reject wrong headers.
The client-side native reference opens only the separate original fixture,
never the served database directory.

Measured server routing is packed FWD shard2, progressive HIGH10 and LOW14;
progressive LIVE is also14, so the compared large data keys do not collide in
one shard's verification cache. Actual HIGH/LOW container census: EN47,726/
23,863 Bitmaps; JA47,691/23,846 Bitmaps. Both LIVE sets have16 Runs, ATTR5 has
one Array and15 Bitmaps. No containers were excluded, but there are no HIGH/LOW
Run payloads in THESE corpora; this does not replace the synthetic Run tests.
Both transports advertise/confirm protocol4,32 shards,16 handles,1 lane per
handle and64 blocks per batch. Arena reports8,388,608 bytes; inline reports0.
These are supported explicit test settings, NOT upstream defaults. Sixteen
handles lets eight mandatory data cursors and eight optional admission cursors
coexist; the production adapter still obeys the actual greeting.

For each corpus/transport, native-reference checks exercise packed and
progressive at1/8 workers, the full32-query batches, two queries under Term5 and
Not(Term5), and a forced full split scan. All146 full top-100 comparisons per
cell pass:584 total, across64 distinct query vectors. Greeting and mixed-format
source bits are recorded. Client and yesnod share the same8-core affinity
budget; a1-client-worker served cell also has server CPU and must not be called
an equal-total-CPU comparison against native1 worker. Snapshot/open/oracle setup
is excluded from the proposed timed surface.

There is **NO served latency finding**: background compilation made all16
served whole-attempt preflights fail, and ZERO served timing cells launched.
Observed failures span host idle28-72%, participating-core minima well below
85%, and disk traffic as high as1,085,992 blocks/s. The daemon's peers drain
and processes exit cleanly after every arena/inline cell. Do not turn the native
speed ratios or the earlier wire-volume prototype into a served speed claim.
The matching source/lock/binary/driver/fixture-inspection hashes are frozen and
verified in `progressive-served-qualification-20261020/`; model/query identity
is post-checked against the native frozen inputs with ctimes preceding its
source freeze. All four returned unfiltered fingerprints also agree with the
native reference. Only this bounded frame is claimed.

Remaining work is explicit in TODO: served timing and JA1 completion in a quiet
window; single-query/short-batch behavior; build/checkpoint/cold/peak memory;
provider allocations beyond the native controls; mid-query follower rebootstrap.
A source review also identifies a short-tile question: progressive always uses
Scaled8TileKernel, whose dotprod/scalar paths compute all16 lanes, even when
fewer queries are supplied. Ordinary packed Python single-query dispatch uses
row search. No single-query regression or improvement has been MEASURED here;
a fair next sweep must compare those actual caller paths before changing the
kernel/dispatch. The batch figures do not establish that result. Packed stays
the default. No runtime change or discretionary commit in this continuation.


Final binding: `progressive-latency-qualification-20261020/VERIFICATION.json`
records the hashes of both research crates, locks, binaries/source manifests,
drivers, raw attempts, greeting/config/inspection logs and analysis. All runtime
Rust/manifests still match the241-test green source; this was a research/docs
continuation, so no new full Rust gate was run or claimed. Research clients pass
fmt/Clippy, and structural/layout/dependency/slug/count/CLI/CI-doc checks pass.
The pinned upstream source stays clean. Original upstream was read only, never
gated or edited. An in-place range correction in the entry above replaces the
initially quoted37-72% served subset with the full observed28-72% idle range.


## 2026-10-20 -- Progressive Scaled12 single and short calls versus packed frontend dispatch
Continued the native qualification rather than enabling the new format by
default. This frame compares release public Rust scoring calls following the
CURRENT packed Python dispatch with production ProgressiveScaled12, on the
same independently verified original Scaled12 codes and weights. This is NOT
a timing of the Python extension or a new FAISS comparison. Both arms exclude
model/index open, query preparation and snapshot acquisition; the choice of
packed branch and its live-cardinality lookup are outside the timer. The
original Python source and the selected branch are recorded, so this is a
caller-path comparison, not a forced-fused baseline at every request size.

Construction: EN/e5-small 1,002,235 rows and JA/ruri-v3-70m 1,001,508 rows,
D=384, k=100, default progressive M=800. Reuse the owned, reopened paired
production fixtures from the preceding qualification. Verify model/query
input hashes BEFORE running and again after, along with source/lock/driver/
binary hashes and clean private yesno c5b3696. All 92 runtime Rust/manifests/
pin files match the previously green 241-test source before and after this
study. Original sibling yesno is neither modified nor consumed for compilation.
This continuation changes no runtime code and claims no newly executed full
gate.

Each timing cell executes the FIRST EIGHT corpus queries, partitioned into
successive requests of size 1, 4 or 8, at threads(1) or threads(8). Reported
ms/query is the whole cell elapsed divided by eight. For size 1 it is mean
single-call elapsed over those eight distinct queries; for sizes 4/8 it is
request throughput, not single-query response latency. Individual request
nanoseconds and process CPU are also retained. Every group's six samples per
arm consist of three COMPLETE packed/progressive pairs and three COMPLETE
progressive/packed pairs. Affinity is fixed at cores 6,7,9,10,14,15,18,19.
Every cell passes BOTH-edge host idle >=85%, disk bi+bo <20,000 blocks/s,
ALL eight participating cores >=85% idle, and the canonical own-process-idle
retake rule. Across qualified edges, host idle is at least98%, participating
core minimum94.4%, and maximum disk traffic1,696 blocks/s. One initial EN
one-worker batch-eight attempt failed after its first packed cell ( core7
68.5% idle ), is retained/excluded as a WHOLE attempt, and is followed by a
fresh complete qualification. No fragments were pooled and no threshold raised.

Packed dispatch is row search for size1 at both worker counts and for size4
with one worker. Size4/eight workers and size8/both worker counts use fused
Scaled12. This is the production frontend's policy at these dimensions/live
counts with NEON available. Progressive always calls its production builder.

| corpus | workers | request size | packed median ms/q (range) | progressive median ms/q (range) | ratio of medians |
|---|---:|---:|---|---|---|
|EN|1|1|133.396 (129.125-135.635)|114.891 (114.764-125.660)|1.161x|
|EN|8|1|36.356 (35.776-37.133)|39.676 (36.626-41.274)|0.916x|
|EN|1|4|133.475 (129.373-135.519)|29.685 (29.514-31.410)|4.496x|
|EN|8|4|11.749 (11.078-12.510)|10.689 (9.387-11.012)|1.099x|
|EN|1|8|32.038 (31.694-32.223)|15.577 (15.297-17.172)|2.057x|
|EN|8|8|7.510 (7.225-8.432)|5.613 (4.999-5.900)|1.338x|
|JA|1|1|133.182 (132.164-135.753)|114.869 (114.770-116.432)|1.159x|
|JA|8|1|36.743 (36.056-37.717)|40.173 (38.128-41.708)|0.915x|
|JA|1|4|132.481 (131.558-134.934)|29.605 (29.454-30.102)|4.475x|
|JA|8|4|11.396 (10.922-12.616)|10.031 (9.729-10.746)|1.136x|
|JA|1|8|32.160 (32.006-32.473)|15.659 (15.596-15.688)|2.054x|
|JA|8|8|7.433 (7.247-8.327)|5.262 (5.243-6.647)|1.412x|

The single-query eight-worker regression is real in this frame: progressive
is9.1% slower on EN and9.3% slower on JA by medians. Both engine orders keep
the direction ( packed/progressive ratios0.873-0.942 ), though EN's full
sample ranges overlap. Single-worker single calls improve about16%; the
4.47-4.50x one-worker size4 gain includes the packed frontend's repeated-row
choice and must NOT be presented as superiority over a fused size4 kernel.
With both arms fused, size4/eight workers improves1.10-1.14x; size8 improves
2.05-2.06x with one worker and1.34-1.41x with eight. The earlier batch32 result
cannot stand in for any of these caller shapes.

Correctness: before timing, ALL first32 queries per corpus are compared at
request sizes1/4/8 and one/eight workers with the ordinary packed fused
reference (384 complete ordered top-100 checks). Every executed timing cell
checks all eight returned ordered hit vectors after stopping its timer,
including the excluded attempt (1,160 checks). Total1,544 checks across64
distinct reference queries; only16 distinct queries are timed. Zero
mismatches. All timed progressive requests certify with ZERO fallback queries.
For the eight-query workload, exact LOW dots are2,295 EN /1,568 JA, unchanged
by request size and worker count. HIGH row visits decline from8N to2N toN
for request sizes1/4/8; these are scoring visits, not measured I/O bytes.

Next optimization candidate is bounded and source-derived: Scaled8TileKernel
currently performs all16 HIGH query lanes even for a single active query.
Specializing the physical SDOT query groups may reduce that wasted work, but
THIS study did not isolate it and does not establish it as the cause of the
regression. Measure an ablation before changing production. Preserve scalar
oracles, exact complete hits, inactive-lane behavior, overflow bounds and
allocation guards. Packed remains the default. JA one-worker batch32 and
served latency remain unqualified in their separate earlier frames; this
short-call result does not clear either item. Build/cold/peak-memory and
mid-query follower cutover are also not measured here.

Artifacts: `.agents-workspace/tmp/progressive-short-calls-20261020/`, including
SOURCE_STATE.json, INPUTS.json, per-cell raw JSON and quiet edges, RESULTS.json,
ANALYSIS.json and VERIFICATION.json. The standalone research crate passes
fmt and Clippy with warnings denied; production Rust was unchanged. No unsafe
code, production API, threshold, dependency or allocation budget was added.

Final verification for this short-call continuation: root runtime hashes still
match the 241-test gate copy; research fmt/Clippy and root fmt check pass.
All seven applicable structural/document checks pass ( layout, dependencies,
self-contained docs, slug citations, CI/toolchain, test count and CLI docs ).
The strict root upstream-revision gate is not rerun against the floating
sibling: compilation consumed only the recorded clean private c5b3696 tree.
No upstream gate is claimed from this integration study.


## 2026-10-20 -- Active HIGH8 SIMD query groups integrated after exact A/B
The preceding short-call study identified wasted HIGH8 query groups. A private
variant now specializes the SDOT accumulator for one/two/three/four physical
four-query groups, rounded UP from the actual progressive tile query count.
The same prepared three-limb weights and i64 reconstruction are used. Ordinary
Scaled8 fused scans continue selecting all sixteen lanes; their dispatch is
not retuned. Scalar fallback remains the original full-tile arithmetic. There
is no stored-code, metadata, public API, pruning bound, frontier, worker-limit
or Python dispatch change. Packed remains the default.

Safety: the existing target-feature intrinsic function is now generic over
QUADS with explicit1..=4 checking. Each weight group still owns twelve in-bounds
16-byte tiles, indexed by limb*4+query group. Nested fixed-size vector arrays
hold only the selected accumulators; no per-row heap buffer is introduced.
At8192 coordinates every i32 limb sum is bounded by8192*128*128=134,217,728;
three signed limbs reconstruct exact i64 scores. Tail coordinates update only
the selected physical groups. Every production caller pads other weights with
zero. Each changed unsafe call/block carries its SAFETY invariant; no transmute
or borrowed lifetime conversion was introduced ( bytemuck is not applicable to
these arithmetic intrinsics ).

Independent property coverage extends the existing Scaled8 test rather than
replacing its scalar oracle: calculate the expected dot while constructing
signed codes, retain the scalar comparison, check every active width1..16,
all four SIMD widths with NONZERO ignored suffix weights/initial scores,
partial four-coordinate groups and maximum8192-coordinate all-extreme sums
without cancellation. The original full-width cases remain. A private fault
replacing div_ceil(4) with max(4)/4 FAILS at D1/query5: actual fifth score-59
versus the correct16453. Good controls pass. No main-tree sabotage is applied.

Research construction: release native production calls, the same million-row
EN/e5-small and JA/ruri-v3-70m D384 fixtures/canonical models and first32
queries used by the prior qualification, k100/M800, held snapshots and prepared
queries. Old/new research binaries have IDENTICAL driver Rust source and differ
in the private dependency implementation. The candidate uses separate sparse
fixture copies because two live Db instances cannot own one directory lock.
Initial reflink-only copying is unsupported on this filesystem; it fails before
any measurement, its incomplete owned copies are discarded, and successful
sparse cp copies are used. No ingest/copy/cold timing is included or claimed.
All first32 queries in each binary are checked at request sizes1/4/8/16 and
one/eight workers against packed Scaled12. Timed sizes1/8 use first8 queries;
size16 uses first16. Cell elapsed/query count is ms/q throughput; only size1
represents the mean of individual scoring calls. Python, preparation/open and
snapshot acquisition are excluded. Single-call groups additionally measure the
actual packed row-search frontend branch on the same query subset.

Each qualified group has six samples per arm: three complete forward orders
and three complete reverse orders, with host idle>=85%, disk bi+bo<20,000
blocks/s, ALL eight pinned cores>=85% idle and canonical own-process-idle
retakes at BOTH edges of every cell. Failed attempts are discarded WHOLE.
The first pass on cores6,7,9,10,14,15,18,19 qualifies ZERO of12 groups as GPU/
other workloads saturate participating cores or spike disk. A fresh pass of
the SAME frozen binaries/source uses fixed cores0,1,2,3,4,5,8,9, chosen/recorded
before that pass. It qualifies seven groups; the five EN short/serial-control
groups remain unqualified. No fragments or samples cross these frames.

| corpus | workers | request size | old progressive median ms/q (range) | active groups median ms/q (range) | ratio of medians |
|---|---:|---:|---|---|---|
|EN|8|16|2.842 (2.817-2.850)|2.857 (2.854-2.885)|0.995x|
|JA|1|1|122.136 (114.376-124.793)|89.322 (87.846-89.693)|1.367x|
|JA|8|1|41.313 (38.116-41.548)|22.429 (22.413-22.449)|1.842x|
|JA|1|8|17.352 (15.444-17.465)|12.933 (12.905-13.089)|1.342x|
|JA|8|8|5.608 (5.580-5.645)|3.726 (3.722-3.732)|1.505x|
|JA|1|16|9.118 (9.086-9.199)|9.203 (9.127-9.503)|0.991x|
|JA|8|16|2.987 (2.786-3.207)|2.820 (2.809-2.834)|1.059x|

The JA single-call gain survives both orders:1.327-1.376x at1 worker and
1.839-1.852x at8. Matched packed single-call controls are132.867 ms/q
(132.629-134.587) at1 worker and36.784 (35.834-37.844) at8, each six samples;
active progressive is1.488x/1.640x faster respectively. This clears the earlier
single-call regression on THIS corpus/frame, not on unqualified EN. JA batch8
improves1.342x/1.505x at1/8. Full16 controls have slight median costs on EN8
(0.5%) and JA1 (0.9%); JA8 median improves5.9% with overlapping ranges. Treat
them as controls, not a broad claim that full tiles speed up. No FAISS/HNSW,
float recall, served, non-AArch64, ingest or cold result is established here.

Actual release disassembly, bounded to nm symbol extents, confirms3/6/9/12
SDOT instructions per four-coordinate group for the new1/2/3/4 variants versus
12 before. The full4-group symbol has the same716 bytes/179 instructions;
its accumulation loop is byte-identical. Nine full-symbol machine-instruction
differences address literal pools/panic metadata/targets; this is NOT a claim
that the whole linked function is byte-identical. All versions keep SIMD
accumulators in registers, with only frame-pointer/link-register stack saves.
The first scratch mnemonic counter read operands and reported zero SDOTs;
it was discarded and replaced by parsing actual bounded instructions. The
static counts are instruction counts, not a timing ratio.

The first pass performs1224 and the fresh pass2312 complete ordered top-100
checks, INCLUDING controls and excluded timing cells:3536 total across64
distinct reference queries,32 distinct timed queries. Zero mismatches. Old/new
progressive stats agree within each group and every timed progressive query
certifies with no fallback. Model/query hashes are checked before and after;
source/locks/drivers/binaries are frozen before each pass and post-verified.
Artifacts and complete rejected attempts remain in
`.agents-workspace/tmp/progressive-active-groups-20261020/` and
`progressive-active-retake-20261020/`; ANALYSIS.json, SOURCE_STATE.json,
ASSEMBLY.json and bounded .asm files carry the construction. The integrated
runtime bytes are identical to the measured candidate, recorded in PROMOTION.json.

Production tests now close/reopen and compare ALL query counts0..33 at one/
eight workers against independently packed-coordinate top-k. The allocation
guard is extended to1/8/16 queries, certified and forced-full, at one/eight
workers, over192->1536 prefixes; its ZERO-growth inequality is unchanged.
Measured certified counts at1/8 workers: query1 28->28 /99->99; query8
49->49 /169->169; query16 73->73 /249->249. Forced-full counts are14->14,
21->21,29->29 respectively, independent of requested coarse workers because
full scans remain serial. All12 cells preserve complete hit oracles. The
allocation test's module comment records these values; no budget is raised.
Narrow kernel, reopened-tail and allocation tests pass. The full pinned-source
workspace gate is run next; its verdict will be appended below.


Quality-gate result for active HIGH8 groups: PASS. The complete11/11-step
`gate.sh` succeeds against the clean pinned c5b3696 sibling in a private haiiie
copy, with Rust1.98.1, fmt, all-target/all-feature workspace Clippy -D warnings,
all241 executed Rust tests and every structural check. Root runtime/tests are
byte-equal to that gated copy; all other runtime files/manifests match the
previous gate source. Original `../yesno` remains untouched and is not used by
this build. This is a haiiie integration verdict, NOT a new upstream gate verdict.

| quality check | verdict |
|---|---|
|QG1 baseline/pin/structural|PASS,11/11 steps, clean pinned dependency|
|QG4 exactness/oracles/ties|PASS, unchanged scalar and full scan, independent signed dots and full top-k|
|QG5 coverage|PASS, physical group boundaries, round-down sabotage, reopened0..33 tails, no weakened oracle|
|QG6 allocation|PASS, zero-growth controls extended to1/8/16 queries; provider frame retained|
|QG7 upstream boundary|PASS, no upstream edit, dependency or Arrow quarantine change|
|QG8 production/API/constants|PASS, private math only, no new public item or tuning threshold|
|QG9 unsafe|PASS, explicit intrinsic bounds/CPU invariants plus independent suffix/max-width properties|
|QG10 documentation|PASS, module rationale, TESTING and current-state TODO updated, no docs/ source paths|
|QG11 history/backlog|PASS, journal appended, interrupted EN and deployment frames still open|

Conditional Python/frontend, replica/startup/served-write/chart E2E, and bench
harness gates are out of scope for this private arithmetic change: those APIs,
protocols, dispatch policies and harnesses are not edited. Existing workspace
channel/forced-path/filter/retry/durability/allocation tests all run in the full
gate. No allocation budget, worker limit or quietness threshold was raised;
no discretionary commit was made. The older short-call frame stays in the
append-only journal; TODO now labels it historical rather than presenting its
old regression as current behavior after this optimization.


## 2026-10-21 -- EN active-HIGH8 qualification adds single and batched controls
Continued the held EN measurements on the INTEGRATED active-query-group
kernel. No production Rust changed. The release candidate binary is the exact
one measured before integration on2026-10-20; its two runtime source files
still match the root, and all recorded root Rust/manifests/tests still match
the pinned-source241-test gate. Old/new binaries, source, locks, model/query
inputs and the clean private yesno c5b3696 are verified before and after. No
source in the floating original sibling is built, changed or gated.

Frame: native warm production scoring calls, EN/e5-small1,002,235 rows, D384,
k100/M800. Both binaries verify the first32 query vectors against complete
packed Scaled12 results, at request sizes1/4/8/16 and threads1/8. Timed short
calls cover the first8 queries; full16 controls cover first16. Each group
requires six samples per arm: three COMPLETE forward orders and three
COMPLETE reverse orders. Single-query groups additionally time the packed
frontend's row-search branch. Open, model/query preparation and snapshot
acquisition are excluded. Table ms/q is median cell elapsed/query count
with min-max across six samples; size1 is mean single-call time over eight
queries, size8 is batched throughput, NOT single-call response latency.

All timing cells must pass host idle>=85%, disk bi+bo<20,000 blocks/s,
ALL eight selected cores>=85% idle and the canonical own-process-idle retake
check at BOTH edges. First fresh frame uses fixed cores0,1,2,3,4,5,8,9; its
one-worker/single group qualifies. The other five groups fail whole attempts.
Second fresh frame uses fixed cores0,1,2,3,4,5,6,7; only its eight-worker/
batch8 group qualifies. Whole attempts never borrow passing cells from
another attempt or frame. These are separate eight-core windows; do not
interpret cross-window rows as a matched thread-scaling experiment.

| frame | workers | request size | old progressive median ms/q (range) | integrated median ms/q (range) | ratio of medians |
|---|---:|---:|---|---|---|
|1|1|1|119.293 (114.842-125.258)|84.290 (78.306-88.510)|1.415x|
|2|8|8|5.584 (5.307-5.648)|3.759 (3.730-3.845)|1.485x|

The one-worker packed control is133.779 ms/q
(133.109-136.445), also six samples;
integrated progressive is1.587x faster in that
matched frame. Both engine orders retain the old/new gains:1.396-1.409x for
single/one worker and1.480-1.489x for batch8/eight workers. This extends the
JA evidence to these EN cases; it does not qualify the EN single/eight-worker,
batch8/one-worker or full16/one-worker cases. The previous2026-10-20 EN full16/
eight-worker control remains a separate historical window.

CPU/disk interference is substantial, not waived: the first frame includes a
rejected edge with host idle4%, I/O1,673,900 blocks/s and zero quiet selected
cores. A final FOCUSED eight-worker/single frame waits for an initial quiet
window and ABORTS before freezing source or opening either binary. Its last
sample after121.0 seconds is host idle9%,
I/O340,124 blocks/s and participating-core minimum
7.0%. It executes ZERO timing cells or conformance
queries. Its four-attempt policy is never reached, so do not count four
failed query runs. No co-tenant is stopped; no quietness threshold is raised.

First frame:944 complete ordered top-100 checks. Second frame:776. Total1720
checks, including initial controls and excluded timing attempts, across32
distinct reference queries; sixteen distinct queries appear in executed timing
cells. Zero mismatches. Old/new stats are identical in every compared cell;
no timed progressive query falls back. For eight-query workloads, fine dots
are2295 in either request shape; LOW prefix visits are6261 for single calls
and5509 for batch8. Coarse visits are8N andN respectively. These are scoring/
visit counters, NOT physical I/O bytes. No float recall, FAISS/HNSW, served,
cold or build-performance result is inferred.

Evidence: `.agents-workspace/tmp/progressive-active-en-20261021/`,
`progressive-active-en-retake-20261021/` and
`progressive-active-en-single8-20261021/`. SOURCE_STATE.json records frozen
inputs/binaries/source, raw JSON includes actual per-cell quiet edges,
ANALYSIS.json records sample ranges/orders and rejected attempts, and the last
frame's PREFLIGHT.json/driver.log records the preflight-only stop. Each initial
frame's all-file post-check passes. No new full Rust gate is needed or claimed
for this research/docs-only continuation; the previous executed241-test gate
still matches all runtime bytes. Packed remains the default.

A source-derived next prototype targets the remaining one-query SIMD waste.
The current short kernel rounds to FOUR query lanes: at one active query,
weights in the other three lanes are zero, and each SDOT receives four code
bytes broadcast across those four lanes. Instead, a SINGLE-query arm could
pack sixteen consecutive coordinates per vector, accumulate three exact signed
weight limbs, horizontally sum the four coordinate-group accumulators and
reconstruct the i64 score. At D384, the current arithmetic body issues
3*96=288 SDOT instructions/row; that proposed body would issue3*24=72, before
tail/reconstruction work. This is a source/ISA operation count, NOT a4x timing
prediction. Stored HIGH8 rows already contain those contiguous bytes, so the
idea needs no format change. The prototype must preserve the original scalar/
full-tile paths, exact tails/signs/max-width overflow bounds, byte ordering,
nonzero inactive-score suffixes and zero caller-allocation growth. It has NOT
been implemented or measured here; it is queued explicitly rather than added
as unused production API.

## 2026-10-22 -- Single-query progressive HIGH8 uses all SDOT coordinate lanes

The dedicated one-query prototype is integrated after independent exactness,
allocation and two native A/B frames. The complete workspace gate is pending
at this entry; its verdict is appended separately. Scope is
`haiiie-embed/src/scaled.rs` and `progressive/search.rs`, plus TESTING/TODO.
No yesno edit, pin move, Python dispatch, stored format, pruning rule, threshold
or public API changed. The packed format remains the default/oracle.

**Construction and safety.** A private `prepare_single` selects a distinct
`DotprodSingle` layout only for little-endian AArch64 with runtime dotprod.
Each group contains three signed-byte weight-limb vectors for sixteen
consecutive coordinates of query0. A stored HIGH8 row already has these bytes
in order. Three SDOT accumulators are horizontally summed, then reconstructed
in i64 base256; incomplete final groups use scalar dots. Other targets and
unrepresentable complete groups use the existing scalar fallback. Full query
tiles retain the original prepared groups and scorer.

New unsafe loads use initialized contiguous u64 row storage, raw byte pointers,
and AArch64's unaligned vector-load intrinsic; no transmute or typed reference
is formed, so a bytemuck transmute would add no invariant. The specialization
is explicitly little-endian. Row coverage and at-most8192 coordinates are
checked; every weight tile contains16 bytes. Each i32 lane has at most2048
products of magnitude128*128; even its horizontal sum is bounded by
8192*128*128=134,217,728. Signed-limb reconstruction and the model's integer
score fit i64. Each unsafe block carries these invariants locally. Preparation
allocates per query, never per row/prefix. Only score0 changes, preserving
nonzero inactive score suffixes.

**Independent oracle and calibration.** The existing Scaled8 property builds
expected dots while generating signed codes/weights, independently of packing
and the SIMD kernel. It now includes widths15/16/17/31/32/33, partial groups,
positive/negative limb carries and limits, nonzero inactive weights, initial
score suffixes, zero codes and non-cancelling8192-coordinate accumulation.
Unsupported weights must decline. In a separate private source copy, replacing
`vaddvq_s32` by lane0 fails at D16:1,016,196,865 versus expected-70,208,331.
The healthy property passes. Reopened progressive tests cover every tail0..33
at one/eight workers and independent complete integer hits; all pass. The
unchanged allocation guard passes for query counts1/8/16, certified and forced
full scans, one/eight workers,192->1536 prefixes with ZERO allowed growth.
It measures caller allocations with its in-memory provider, not total native
or peer allocations.

**Native measurement frame.** Scratch root `progressive-single-sdot-20261022/`
contains the private prototype, deliberate-fault copy, exact-test logs, unique
Cargo benchmark and frozen baseline/candidate binaries. Baseline is the CURRENT
integrated active-four-query-group kernel, not the earlier full16-HIGH prototype.
Its two runtime files were checked byte-for-byte against the root. Both arms use
clean pinned yesno c5b3696a59dca077ca7f4ececedf20145f184b5b, rustc1.98.1,
AArch64 runtime dotprod and identical caller source. No upstream gates run here.

Input is the already reopened and all-coordinate-verified production fixture
pairs in `progressive-qualification-20261020/` and their separate sparse copies
in `progressive-active-groups-20261020/candidate-fixtures/`. EN has1,002,235 rows,
JA1,001,508; D384, namespace7, k100, frontier800, unfiltered. The model and first32
prepared queries bind to harness-prepared EN/e5-small and JA/ruri-v3-70m vectors
via INPUTS hashes. Store opening, model/query preparation and snapshot acquisition
are outside timing. Each process checks32 reference queries at sizes1/4/8/16
and both worker counts against packed Scaled12 full hits before READY.
Single-query cells time the first8 calls sequentially; full16 controls time one
16-query call. Reported ms/query is wall time divided by that cell's query
count, not a Python, served, cold, original-float-recall or tail-latency result.

Each frame fixes cores0,1,2,3,4,5,8,9 for both arms, including one-worker cells.
Every cell passes canonical host>=85% idle, disk bi+bo<20,000 blocks/s and
EVERY selected core>=85% idle at both edges; no own-thread crediting. Six
samples/arm come from three complete forward A/B and three reverse B/A pairs.
Source, lock, binary, model and query-input hashes are frozen before timing
and rechecked after. No build/test runs concurrently with timing.

Initial scratch preflight fails at60% host idle,139,456 blocks/s and83% worst
selected-core idle: ZERO queries/timing cells launched. Its evidence is retained.
The separate `progressive-single-retake-20261022/` frame qualifies all six groups:

| Dataset | Workers | Batch | Current ms/query median ( range, six runs ) | Single-SDOT variant ms/query median ( range, six runs ) | Ratio |
|---|---|---|---|---|---|
| en/e5-small | 1 | 1 | 78.123 ( 74.361-88.597 ) | 42.069 ( 34.530-42.599 ) | 1.857x |
| en/e5-small | 8 | 1 | 23.059 ( 23.016-23.460 ) | 11.670 ( 11.595-13.008 ) | 1.976x |
| en/e5-small | 8 | 16 | 3.045 ( 3.025-3.064 ) | 3.003 ( 2.984-3.020 ) | 1.014x |
| ja/ruri-v3-70m | 1 | 1 | 87.339 ( 82.208-88.328 ) | 42.082 ( 41.612-42.399 ) | 2.075x |
| ja/ruri-v3-70m | 8 | 1 | 22.991 ( 22.944-23.040 ) | 14.324 ( 14.303-14.369 ) | 1.605x |
| ja/ruri-v3-70m | 8 | 16 | 2.845 ( 2.807-3.576 ) | 3.126 ( 2.983-3.258 ) | 0.910x |

All four single-query ranges are disjoint:1.61-2.08x median gains. The first JA
full16 control has a~10% slower median and overlapping broad ranges, so it
cannot be described as a no-regression result from that frame. A predeclared
full16-only repeat, `progressive-single-full-control-20261022/`, keeps the same
binaries, inputs, fixed cores, both orders and six samples/arm. No samples are
pooled with the first frame:

| Dataset | Workers | Batch | Current ms/query median ( range, six runs ) | Single-SDOT variant ms/query median ( range, six runs ) | Ratio |
|---|---|---|---|---|---|
| en/e5-small | 8 | 16 | 3.039 ( 3.002-3.312 ) | 3.014 ( 2.861-3.532 ) | 1.008x |
| ja/ruri-v3-70m | 8 | 16 | 2.935 ( 2.866-2.985 ) | 2.950 ( 2.810-3.068 ) | 0.995x |

The repeat's medians differ by<1%, with overlapping ranges. This supports no
consistent full16 penalty at the precision of these controls; it is not proof
of zero overhead. Bounded disassembly in ASSEMBLY.json shows the same179
instructions in both full16 scorer symbols. Eleven opcode differences are
linked literal/panic addresses; both literal-vector contents also match. The
single-query body is188 bytes and its loop issues three SDOTs per16 coordinates:
72 at D384 versus288 previously. That instruction count is not a4x end-to-end
speed prediction.

Across both frames,3200 complete ordered top-100 ID/score comparisons pass:
1792 in the first,1408 in the repeat. These are repeated checks across64 distinct
reference queries (32 per corpus),32 distinct timed queries, not3200 independent
queries. Fine-score/prefix-visit counts agree between arms in every group;
all timed queries certify with zero full fallbacks. Full fallback exactness and
allocation checks remain the separate test-suite controls. Both frames complete
with no excluded timing attempts; the initial rejected preflight is separate.

**Decision and remaining scope.** Integrate only the dedicated one-query arm;
keep packed default and full/scalar oracles. Single-query benefit is measured
under the current exact policy, not inferred from SDOT count. Served arena/
inline latency, cold/build/memory frames, full16/one-worker and batch8/one-worker
qualification remain queued. Nothing here makes a deployment-wide speed claim.

## 2026-10-22 -- Quality Gate: dedicated one-query progressive HIGH8 SDOT

### Result: PASS

`progressive-single-gate-20261022/gate.log` records exit0, all11 steps and241
executed workspace tests,0 failed/ignored. Formatting, workspace all-target/
all-feature Clippy with `-D warnings`, workspace tests and every structural
check pass. Seven yesno path dependencies resolve to the clean pinned
c5b3696a59dca077ca7f4ececedf20145f184b5b source; no upstream gate was run.
GATE_VERDICT.json binds every root Rust/manifests/pin input to the tested copy.
Only the two authorized runtime/property files differ from the previous gate's
root-source map; they also match the measured private prototype byte-for-byte.

| Check | Verdict | Evidence / scope |
|---|---|---|
| QG1 baseline, structural, pin | PASS | 11/11 steps;241 tests; exact clean pinned source |
| QG4 exactness and forced paths | PASS | integer-dot oracle, persisted mixed/tail/filter/full paths, complete native comparisons, ties and thread determinism |
| QG5 test layers | PASS | reopened independent dots, all tails0..33, max-width/nonzero-suffix SIMD property; horizontal-sum sabotage fails at D16 |
| QG6 allocation | PASS | existing queries1/8/16, workers1/8, certified/full192->1536-prefix guard; zero allowed growth |
| QG7 upstream boundary | PASS | no upstream edit, no new dependency, no Arrow boundary change |
| QG8 research / constants | PASS | research and frozen artifacts stay in ignored scratch; new helpers private and runtime-used;16-byte SIMD width and8192-coordinate safety bound have local derivations |
| QG9 unsafe | PASS | CPU/endian/coverage/overflow invariants beside new raw-byte loads and horizontal sum; independent property and deliberate-fault calibration |
| QG10 documentation | PASS | module rationale, ARCHITECTURE and TESTING updated; native frames, ranges and repeated controls recorded; no public API added |
| QG11 journal / backlog | PASS | append-only findings; completed prototype removed from remaining TODO scope; qualification gaps retained |
| QG1.6/1.7/1.8 conditional gates | PASS ( outside scope ) | no peer startup/write/replica/chart, Python/proto or shipped bench changes in this turn |

### Findings and remediation

No gate failure required remediation. The private arithmetic sabotage did fail
as intended; its recorded D16 integers include initial score0=-127 ( all initial
scores are17*lane-127 ). The native benchmark's first JA full16 median was
ambiguous, so a separate, fully qualified repeat was run with unchanged binaries
and retained independently. Its medians differ by<1%, with overlapping ranges;
no samples or partial attempts were pooled. ARCHITECTURE now states the actual
single-query coordinate layout and distinguishes qualified native warm frames
from still-unqualified deployment/cold/build costs.

### Deferred items

The active progressive qualification TODO retains served latency, cold/build/
memory costs, full16/one-worker and batch8/one-worker frames. These are performance
and deployment qualification work, not failed gate steps. No allocation budget,
mathematical property, oracle, threshold or test expectation was raised/loosened.
No discretionary commit was made.

## 2026-10-22 -- Progressive follow-up: coarse phase dominates; native HIGH reads allocate three times per chunk

No production Rust, test, manifest or pin changed in this investigation. The
root still matches the241-test clean-pin gate from `progressive-single-gate-20261022/`.
All instruments live in separate scratch crates/copies. Findings are native
warm-library observations at pinned yesno c5b3696a59dca077ca7f4ececedf20145f184b5b,
rustc1.98.1, D384, k100/M800; no Python/served/cold/original-float claim follows.

**Broad phase attribution.** `progressive-phase-profile-20261022/` compares the
CURRENT single-query SDOT binary with a private copy timed at coordinator phase
boundaries and once per coarse worker. There is no per-row/prefix clock in this
first instrument. Both binaries check full ordered top-100 scores/IDs against
packed Scaled12 for32 reference queries at sizes1/4/8/16 and workers1/8 before
READY. The fixture pairs and model/query hashes are the same validated EN/JA
production-format study copies used above. Source/lock/input/binary hashes are
captured before and verified after; no compile runs concurrently with timing.
Store/model/query setup and snapshot acquisition are outside timing.

Only EN single-query/eight-worker qualifies. Each cell executes the first8
prepared queries sequentially, with fixed cores1,2,4,5,11,13,17,19. Every edge
passes host idle>=85%, disk bi+bo<20,000 blocks/s and EVERY selected core>=85%
idle, using the canonical own-process-retake sampler. Six samples per arm come
from three complete forward A/B and three reverse B/A pairs; a preceding partial
10-cell attempt is excluded in its entirety. The other five dataset/request
shapes fail their quiet gates and remain held. No passing fragments are pooled.

| Surface, EN1,002,235 rows, eight workers | Median ms/query | Six-run range |
|---|---|---|
| Current uninstrumented native caller | 18.298 | 17.784-18.905 |
| Broad-phase instrumented native caller | 18.045 | 17.886-18.494 |
| Instrumented coarse spawn/join, including HIGH scan | 16.510 | 16.403-17.036 |
| Instrumented LOW gather | 1.341 | 1.269-1.690 |
| Instrumented integer refinement/certification | 0.069 | 0.069-0.119 |

The instrument/control ranges overlap, and instrumented coarse work accounts
for89.66-92.32% of caller wall time across those six samples. This is evidence
to investigate coarse work, not to prioritize LOW-dot SIMD. The coarse phase
includes frontier setup, worker launch/join, stream opening, admission, storage
visits, scoring and frontier updates; it is NOT a pure arithmetic timing.
Unattributed caller time is0.032-0.067 ms/query. Longest-worker/mean-worker wall
ratio is1.094-1.122; neither this ratio nor the phase split identifies allocator,
memory, lock or arithmetic cost. This frame uses a different fixed core set from
the earlier11.67 ms result, so18.30 is not a source-regression comparison.
All1264 complete top-100 comparisons pass, including checks in rejected cells.

**Finer clocks did not calibrate.** A separate private copy adds per-prefix
admission/cuts/visit/callback/submit clocks in
`progressive-coarse-profile-20261022/`. Its initial preflight rejects a1%-idle,
483,916-blocks/s window, launching zero queries. The separate
`progressive-coarse-retake-20261022/` also launches zero queries after121 seconds:
73% host idle and25,112 blocks/s, despite quiet selected cores. A final focused
`progressive-coarse-quiet-profile-20261022/` eventually qualifies EN/eight-worker
with cores0,1,2,3,4,5,8,9, the same six-run forward/reverse protocol and unchanged
binaries. One earlier single-cell attempt is retained/excluded.

The uninstrumented control is14.049 ms/query (14.026-14.307), but the prefix-clock
binary is12.716 (12.637-12.782), six samples per arm. The disjoint~9.5% speed
change means the finer instrumentation changes execution, despite exact scores.
It fails calibration as a faithful production cost model. Do not promote its
per-prefix component times or subtract them from production latency. This is
NOT an integrated optimization and is not a reason to ship timing calls. Its
616 complete comparisons pass; those are exactness evidence only. The raw clock
breakdown remains in scratch, with this limitation stated. Further disassembly
or a less invasive observer is needed before using that breakdown.

**Allocation counts are a separate frame, without latency claims.**
`progressive-native-alloc-profile-20261022/` uses the EXISTING testkit Counting
allocator, adding it only to private-copy dependencies. The normal source and
manifests are unchanged. The single-process harness holds the allocator lock;
coarse worker-scope and LOW-gather counters are separate and not nested. Counts
include native allocations on all this process's worker threads. They exclude
other processes, not native ownership wrappers. An empty closure counts0 and a
retained8-KiB Vec counts1; six100-ms idle intervals before DB open and six after
open count0 on each corpus. Atomic counting perturbs timing, especially with
eight workers; ALL emitted wall/process/call timing fields are ignored. Counts
need no quiet-host claim, and no latency figure is inferred from them.

After the same32-query full-hit conformance warmup, a held bounded native HIGH
cursor walks192 or1536 persisted bitmap chunks. Reference words are read before
counting; every1024-word mask is compared during the counted borrow walk, and
four addressed reads per width separately cross-check the references. Opening
and walking are counted separately. Cursor payload owners are dropped between
repetitions, so the previous final head does not pin one measured chunk.
Both corpora give IDENTICAL counts in all six repetitions:

| Native HIGH cursor surface | 192 prefixes | 1536 prefixes |
|---|---|---|
| Opening/planning allocation calls | 33 (33-33) | 114 (114-114) |
| Held-cursor walking allocation calls | 576 (576-576) | 4608 (4608-4608) |

This is exactly3 allocation calls per visited bitmap chunk, with opening/planning
excluded. At most1536 sequential prefixes of the measured warm native HIGH key
are covered by this direct slope probe; no Array/Run or peer count is claimed.
The query probe additionally covers each full million-row coarse traversal.
Six repetitions per corpus/request shape, first8 sequential queries for singleton
requests and first16 for one full batch, give these mean-per-query call counts
( each singleton sample averages8 calls; fractional values are these averages,
not fractional allocations in an individual search ):

| Corpus | Workers | Request size | Coarse calls/query median ( six-run range ) | LOW gather calls/query median ( six-run range ) |
|---|---|---|---|---|
| en-pair | 1 | 1 | 146226.000 ( 146226.000-146226.000 ) | 3850.875 ( 3850.875-3850.875 ) |
| en-pair | 8 | 1 | 146551.062 ( 146549.375-146553.125 ) | 3850.875 ( 3850.875-3850.875 ) |
| en-pair | 8 | 16 | 9166.562 ( 9166.375-9167.000 ) | 1909.500 ( 1909.500-1909.500 ) |
| ja-pair | 1 | 1 | 146115.000 ( 146115.000-146115.000 ) | 3803.375 ( 3803.375-3803.375 ) |
| ja-pair | 8 | 1 | 146438.438 ( 146432.750-146442.000 ) | 3803.375 ( 3803.375-3803.375 ) |
| ja-pair | 8 | 16 | 9159.844 ( 9159.188-9160.125 ) | 1843.312 ( 1843.312-1843.312 ) |

Thus the native coarse traversal has about146,000 allocation calls per single
query under this pin. Batching amortizes the same traversal over16 queries;
that is an allocation observation, not an inferred speed ratio. All896 full
ordered top-100 comparisons in this allocation-only probe pass. Across the three
executed studies,2776 complete comparisons pass (1264+616+896); these are repeated
comparisons over shared reference queries, not2776 independent queries. No
correctness check failed and no allocation budget was changed.

**Source attribution and boundary.** In pinned yesno, `db/store.rs` routes a warm
extent through `read_container_for_in` and `read_container_in`.
`store/segment.rs::read_at_in` copies the small trailer to a Vec;
`buffer_from` creates an ExtentGuard Arc when the previous weak owner has expired;
Arrow59.3.1 `Buffer::from_custom_allocation` builds an Arc for its Bytes owner.
These three allocation sites agree with the direct warm-walk count. They do
NOT copy the8-KiB bitmap payload; bytes remain mapped. The ExtentGuard/pinning
contract is safety-relevant and must not be bypassed on the haiiie side.
Opening/planning has its own measured growth above and is not part of the3/chunk.
No claim about current floating upstream HEAD is made from the pinned source.

**Next work.** Investigate a cursor-scoped borrowed native path that preserves
extent pins and eviction safety while avoiding transient ownership construction;
that storage mechanism belongs upstream. First obtain a faithful storage-versus-
scoring cost comparison or a private implementation with a matched A/B. The
allocation slope alone does not prove the cost of allocator calls or a promised
latency gain. Also investigate why prefix clocks change code performance before
using their fine-grained timings. Keep the existing exact path, allocation guards,
source pin and unqualified deployment/worker frames unchanged.

## 2026-10-22 -- A stack extent trailer removes one allocation, but no repeatable parallel speedup

This is a PRIVATE upstream-storage experiment, not an integrated haiiie change.
No production Rust, manifest or pin changed. All92 root gate-source hashes still
match `progressive-single-gate-20261022/` (241 executed tests,11 steps). The
upstream base is clean c5b3696a59dca077ca7f4ececedf20145f184b5b,
rustc1.98.1. Nothing in the actual sibling yesno checkout was edited or gated.
Benchmark provenance code and its README changed after all timing completed.

**Construction and allocation result.**
`progressive-trailer-ab-20261022/variant/yesno/` is a fresh private archive of
C5. Only `yesno-core/src/store/segment.rs` and `yesno-core/src/db/store.rs`
differ across315 compared Rust/manifest/lock files. A safe private
`read_array_at_in::<8>` copies the checked extent trailer into a stack array
instead of `read_at_in`'s Vec; the mapped segment Arc stays held through the
copy. The trailer is EIGHT bytes. The payload Buffer, per-cell ExtentGuard,
key-tag check, CRC verification and file format are unchanged. There is no new
unsafe block. Packed-page headers and Run-length reads are deliberately outside
this narrow experiment. `upstream-prototype.patch` captures both changes;
`AUDIT.json` verifies the native caller and all30 core/embed Rust files match
the unmodified control and external lock versions/checksums agree. This is not
an upstream gate verdict or an eviction/concurrent-writer qualification.

A separate counting executable uses the existing testkit Counting allocator,
with the lock held throughout, empty closure0 and retained8-KiB Vec1 controls.
Its private runtime switch selects original/stack trailer methods only between
joined queries. Both corpora compare every1024-word native HIGH mask with
references read outside counting, over192 and1536 persisted Bitmap prefixes,
six repetitions per method/width. Previous head owners are dropped before each
walk. Original traversal allocates576/4608 calls, stack traversal384/3072:
exactly3 ->2 calls per visited chunk. Opening remains33/114 calls. All1024
complete top-100 conformance comparisons also pass over32 reference queries per
corpus, sizes1/4/8/16 and workers1/8. All counting-executable timing fields are
ignored; no speed ratio follows from this slope. `COUNT_RESULTS.json`,
`COUNT_SOURCE_STATE.json` and `run-count.py` preserve the construction.

**Why the first timing frame is not a deployment result.** The System-allocator
runtime-switch executable runs Vec and stack methods in ONE process/Db/snapshot
and additionally compares an unmodified binary on a separate identical fixture.
All six EN/JA worker/request groups pass both-edge CPU/disk quiet gates with
six samples per arm and both complete opposite orders;2688 full-hit comparisons
match. At EN/eight workers stack13.672 (13.616-13.714) beats switch-Vec14.382
(14.337-14.415), but unmodified11.500 (11.340-11.933) is much faster than BOTH.
The corresponding JA medians are13.420,14.201 and11.289. These are warm native
ms/query, D384~1M rows, k100/M800, first8 prepared queries, not an IPC/Python or
original-float recall result. The switch control does not calibrate against the
unmodified binary, so its apparent~5% improvement cannot be promoted. Source,
lock, input and binary hashes were frozen and verified after the complete run.

A branch-free direct frame in `progressive-trailer-direct-ab-20261022/` was
then deliberately stopped and retained with `STOPPED.json`: its fixed affinity
0,1,2,3,4,5,8,9 mixes Cortex-A725 (max2.808GHz) with Cortex-X925 (max3.9GHz).
Quiet gates do not reveal this placement confound. Frozen hashes were verified
after stopping. Neither this stopped frame nor the preceding mixed-core switch
frame establishes a source-only latency gain or regression. Earlier mixed-core
prefix-clock/control differences likewise must not be attributed specifically
to code layout or timing-call overhead without controlling placement.

**Homogeneous-core retake.**
`progressive-trailer-x925-ab-20261022/` uses unchanged frozen branch-free/healthy
binaries on cores5,6,7,8,9,15,16,17, all MIDR0x410fd851 and configured max3.9GHz.
Topology/capacity/frequency ceilings are recorded, not inferred from CPU idle.
Normal assignment is healthy on the original reopened fixture and prototype on
its separate sparse copy; swapped assignment reverses these, with NEW processes
and full warmup. Models and actual input-vector hashes are frozen. Each process
holds its own Db and snapshot. First32 queries are checked against packed12 at
sizes1/4/8/16 and workers1/8; timed singleton samples execute the first8 prepared
queries sequentially, batch16 uses the first16. Opening, query preparation and
snapshot acquisition are outside timing; complete ordered hit checks occur
after timing. Both arms use System, never Counting.

Each group has three complete forward A/B pairs and three complete reverse B/A
pairs, six samples PER ARM. All eight groups pass on their first attempt; all96
cells pass host>=85% idle, disk bi+bo<20,000 blocks/s and EVERY selected core>=85%
at both edges under the canonical own-process-retake sampler. All3008 complete
ordered top-100 comparisons pass; all per-shape work statistics match and every
timed query certifies without full fallback. Source hashes verify at the end.
These are repeated checks over64 distinct reference queries, not3008 independent
queries. The table gives median (six-run range), native warm ms/query:

| Corpus | Fixture assignment | Workers | Request size | Healthy | Stack trailer |
|---|---|---|---|---|---|
| EN | normal | 1 | 1 | 29.021 ( 28.625-30.596 ) | 28.632 ( 27.813-29.538 ) |
| EN | normal | 8 | 1 | 14.818 ( 14.403-15.370 ) | 14.783 ( 13.962-14.876 ) |
| EN | normal | 8 | 16 | 1.620 ( 1.614-1.623 ) | 1.613 ( 1.609-1.814 ) |
| JA | normal | 1 | 1 | 29.308 ( 28.585-30.074 ) | 28.199 ( 27.940-29.556 ) |
| JA | normal | 8 | 1 | 14.513 ( 14.317-15.327 ) | 14.463 ( 14.090-14.857 ) |
| JA | normal | 8 | 16 | 1.594 ( 1.580-1.925 ) | 1.585 ( 1.569-1.592 ) |
| EN | swapped | 8 | 1 | 12.146 ( 11.776-12.366 ) | 14.882 ( 14.062-15.259 ) |
| JA | swapped | 8 | 1 | 15.035 ( 14.276-15.251 ) | 14.898 ( 14.578-15.142 ) |

The one-worker median improvements are1.3% EN and3.8% JA with overlapping ranges.
Normal eight-worker singleton medians differ by<0.4%, batch16 by<0.6%. Swapped
EN instead REGRESSES22.5%, with disjoint ranges, while swapped JA differs by<1%.
Homogeneous model/ceiling selection removes one confound; it does not measure
actual per-thread placement, operating clocks or explain cross-launch effects.
Do not pool fixture assignments or attribute the swapped result to an allocator,
cache, lock or code-generation cause without further evidence. There is no
repeatable parallel latency improvement to ship. Keep the stack method private;
removing one allocation is established, a useful performance win is not.

**Provenance repair and next work.** `bench/vecbench/host.py` now records optional
per-affinity-CPU MIDR, capacity, frequency ceiling and topology fields; unavailable
fields stay absent. Quiet sampling and CPU selection behavior did not change.
`bench/README.md` distinguishes load qualification from processor equivalence.
Real provenance verification exposed an existing `_untracked_digest` crash on
the untracked `.claude/skills` directory symlink. Hashing now uses a file/link
type tag and the link's literal target, never follows it. The digest encoding
has therefore changed; old digests remain records of the old construction.
The scratch `verify-provenance.py` passes on actual mixed/homogeneous topology,
missing sysfs, complete JSON provenance, directory links, target-content
independence, changed targets and file-versus-link distinction. Strict mypy
passes for `vecbench/host.py`; document checks are recorded below. No Rust gate
rerun is needed for unchanged Rust; its existing exact-source verdict remains.
No allocation budget or exactness oracle was raised, and no commit was made.

The two remaining native walking allocations construct the ExtentGuard and
Arrow ownership wrapper. They protect escaped buffers against reclamation and
cannot simply be removed on the haiiie side. The next storage experiment needs
a lifetime-bounded borrow that preserves the independent cell pin, corruption
checks and eviction safety, plus a calibrated A/B with topology/launch controls.
That mechanism belongs upstream. Allocation counts alone neither justify a pin
move nor establish that ownership work dominates native wall time. Deployment,
cold, mutation and original-float accuracy frames remain outside this study.

Post-timing verification: actual/missing-sysfs and symlink provenance smoke
checks pass; `uv run --no-sync --extra test mypy vecbench/host.py` passes;
self-contained docs and all18 slug citations pass; changed-file whitespace
checks pass. All92 root gate-source files still match and the C5 base clone is
clean. `progressive-trailer-x925-ab-20261022/POST_TIMING_VERIFICATION.json`
records these commands and the intentional post-timing benchmark-helper hash
change; all other frozen frame files remain unchanged. The private trailer
prototype is not promoted, and the production pin is unchanged.

## 2026-10-23 -- Native owner caches reach zero warm bitmap-walk allocations; launch calibration still matters

The study began on October22; scratch names retain that date. All backend edits
are in new PRIVATE C5 archives under haiiie's scratch directory, never in the
actual sibling yesno. No production Rust, manifest, dependency pin, oracle or
allocation budget changed. The research base remains
c5b3696a59dca077ca7f4ececedf20145f184b5b, rustc1.98.1. Read-only inspection of
floating upstream44752dc still finds Weak ExtentGuard entries, not either of
these caches; that is a source observation, NOT a gate verdict for that SHA.

**First isolate the guard allocation.**
`progressive-pinowner-cache-20261022/` changes only the private backend's
`store/segment.rs`: its registry holds one Arc<ExtentGuard> per cell instead of
a Weak. A cache reference is NOT a pin. Under the same stripe mutex used to
clone it, only strong_count>1 identifies an independent caller/Arrow owner.
Reclamation and diagnostic sweeps remove cache-only owners before reporting
pins. Returned Buffers still independently own their mapping and pin their cell;
trailer Vecs, tag/CRC checks and data format are unchanged. This reuses an
existing guard without a new borrowing API. Private segment tests18/18 and
consumer-lock zero-copy/MVCC cases19/19 pass. Two deliberate predicates,
count>2 (miss active Buffer) and count>0 (cache alone pins), fail the EXISTING
independent buffer-lifetime unit test; sources are restored and rebuilt.

The counting probe uses the existing testkit Counting allocator, holds its
serial lock and checks empty0/retained8-KiB Vec1 controls. Both EN/JA million-row
D384 fixtures use native persisted HIGH Bitmaps. At192/1536 prefixes all1024
words are compared with references read outside counting; four addressed reads
also cross-check them. Opening and walking are separate. Six warm repetitions
per width/corpus yield576/4608 calls for C5 versus384/3072 for guard reuse:
3 ->2 calls/chunk. Warm opening changes33/114 ->23/65, because buffer_from also
serves index pages. All1024 full ordered top-100 conformance comparisons match,
covering32 vectors per corpus, request sizes1/4/8/16 and workers1/8.

**A mistaken cold prediction was corrected, not a budget raised.** The initial
research probe expected exactly3*prefixes immediately after a diagnostic sweep.
On EN1536 the unchanged C5 control gave4805, not4608: the sweep also removes pin
registry B-tree nodes, and rebuilding them allocates. The initial failed source,
binary, stdout/stderr and hash manifest remain. A separate `count2-*` retake
records the sweep-empty total with a derived per-payload lower bound and retains
EXACT warm3/2 assertions. Cold ownership totals are576 at192 and4805 EN/4806 JA
at1536 for BOTH methods, including after another sweep. These are warm pages and
warm CRC state with an empty ownership registry, NOT disk-cold reads. No existing
production test or budget was changed. Construction: `COUNT_RETAKE_*`,
`COUNT_ANALYSIS.json`, `INITIAL_COUNT_FAILURE.json`, `pinowner-cache.patch`.

**Caching the Buffer removes the other owner allocation.** Arrow59.3.1 exposes
Buffer::strong_count over its private Arc<Bytes>. Its data Arc/Bytes type and
deallocation accessor are private; no public Weak export was found. A safe
external clone requires an already-live view, while cache-only -> externally
held transitions happen under the registry mutex. This is why the count can
answer reclamation, despite the public method's concurrency warning: the last
external reference cannot be resurrected from a cache-only state outside that
lock through the reviewed safe API. This reasoning must be reviewed again on an
Arrow API change; checking a count without controlling that transition is not a
safe general recipe.

`progressive-buffer-owner-cache-20261022/` changes only segment.rs. Each cell
caches a Buffer whose custom owner is an Arc<MmapSegment>, eliminating the
separate guard construction. A same/shorter read returns a slice sharing its
Bytes owner. When a LONGER read replaces the primary, the old Buffer stays in
a retired list while any external view holds it. A cell is pinned if EITHER
the primary OR any retired owner has count>1. Cache-only primary/retired owners
are removed by the existing reclamation/diagnostic sweep. Public storage return
types, mapped payload bytes, snapshot checks, file format, key tags and CRC
verification stay unchanged. This is an owner cache, not a cached decoded
Container or a way to skip integrity checks.

The existing custom-allocation UNSAFE SITE is rewritten to retain the mapping
Arc directly, with its SAFETY argument beside it; the number of unsafe sites
does not increase. Segment bounds still check the exact requested byte range.
The registry covers primary and retired owners before unlocking, and every
returned slice retains its own mapping independently of Db/Snapshot/cache.
Private properties exercise shared Bytes, held short slices after a larger
replacement, and all7986 combinations of three lengths from
1/7/8/15/16/31/32/63/64/127/128 and six drop orders, checking independently
constructed bytes and pin release. All20 segment tests pass; ignoring retired
owners, missing active owners and treating cache-only refs as pins each fail a
calibrated test. Private consumer-lock19 MVCC/mapping/reuse cases also pass,
including escaped containers after Db drop/reopen, eviction and real freed
extents. These are evidence for the reviewed invariants, not an upstream release
gate or a proof of all storage concurrency.

This Buffer cache alone reduces warm native walking3 ->1 call/chunk. Its eight
separate counter runs (two launches/arm/corpus in AB then BA order) pass2048
complete top-100 comparisons plus every mask word. Counter artifacts use the
consumer's Arrow59.3.1 lock; private upstream segment unit tests use that
archive's Arrow59.2.0 lock, recorded separately. Standalone candidate workspace
fmt, all-target/all-feature Clippy -Dwarnings and19 tests pass; private backend
library Clippy passes. None of these is an upstream whole-workspace gate.

**Combine with the checked eight-byte stack trailer.**
`progressive-buffer-trailer-cache-20261022/` adds the previous safe array reader
to the Buffer cache, changing only segment.rs and db/store.rs. It checks the
same mapping span and copies the8-byte trailer to a stack array instead of a
Vec. The combined patch, frozen binaries, source/lock/input hashes, native caller
and exact checks are retained. Both methods' native timed-caller source is
identical; no scorer, query weights, frontier, pruning or stored code changes.
Six warm walks PER width PER launch, two independent launches/corpus, now give:

| Warm HIGH native surface | 192 prefixes | 1536 prefixes |
|---|---|---|
| C5 walking allocation calls | 576 | 4608 |
| Guard cache only | 384 | 3072 |
| Buffer cache only | 192 | 1536 |
| Buffer cache plus stack trailer | 0 | 0 |
| C5 opening calls | 33 | 114 |
| Buffer-cache opening calls (with/without stack trailer) | 13 | 16 |

The combined registry-empty walk still allocates:192 at192,1733 EN/1734 JA at1536,
including after a second sweep. It creates new Bytes owners and B-tree metadata;
all pages/CRC state are warm. A retained/black-boxed8-KiB Vec injected per prefix
fails the unchanged zero warm expectation at192 versus0, AFTER256 complete
ordered top-100 comparisons and all mask comparisons pass. Thus the observation
is neither a disabled counter nor merely a correctness check. All2048 full-hit
checks in the combined memory/count frame match. Its20 segment properties,
consumer-lock19 MVCC tests, private library Clippy and standalone candidate
workspace fmt/Clippy/tests pass. The combined .patch matches formatted source.

Zero here means these held-cursor warm NATIVE BITMAP walks only. It does not
mean zero whole-query allocations, no opening/frontier/thread allocations,
zero Array/Run/import/overlay work, or a constant memory footprint. Run-length
reads and packed-page headers retain their original paths. No root allocation
budget was raised or silently extended to certify this private provider.

**Memory is a measured tradeoff.** The two counting executables block on stdin
AFTER identical256 full-hit conformance checks, BEFORE any diagnostic sweep.
A parent reads six /proc status/smaps observations from each idle child, two
independent launches per arm/corpus, AB then BA. Twelve observations are NOT
twelve independent launches. These are WHOLE-PROCESS post-warmup anonymous RSS,
including prepared state, allocator/thread arenas and BOTH packed/progressive
DBs, not isolated cache live bytes, peak RSS or bytes/document for one index:

| Combined experiment | C5 launch medians, KiB | Buffer+stack launch medians, KiB |
|---|---|---|
| EN | 41352 / 41124 | 52272 / 52132 |
| JA | 41452 / 41472 | 52128 / 52076 |

This is about10.4-10.9 MiB extra in this frame. The Buffer-only experiment gave
similar~10.5 MiB increases in its own launches. Kernel memory samples, host memory
availability, all raw observations and source/binary manifests are in
`COUNT_MEMORY_*`. Struct-size observations are Buffer24, CachedBuffers48 versus
the old Weak value8 bytes; those exclude B-tree/allocator/Bytes overhead and must
not substitute for resident-memory measurements. The primary owner is retained
until a sweep. Retired references with no external view are removed on the next
visit/sweep, not at the instant the last view drops; the Vec can retain its
previous high-water capacity until the whole cell entry is removed. This is not
a bound in terms of currently live views or constant resident memory.
There is NO explicit idle-cache capacity policy in this prototype. A production
proposal needs one that may discard idle owners but NEVER drops an active pin.
Prometheus's pinned-extents rendering and reclamation sweeps clear idle owners,
so benefits under metrics scrapes/checkpoints/churn still need measuring.

**Latency qualification and calibration.** Guard-cache timing preflights fail
at81% host idle/101016 blocks/s after70s, then59%/46844 after53s, launching ZERO
queries in both directories (the second is `progressive-pinowner-cache-retake-20261022/`).
Buffer-only timing also launches zero after53s: host87%/32 but only five of eight
selected cores idle enough, worst34%. The rule is unchanged: host>=85%, disk
bi+bo<20000, EVERY selected core>=85%, both edges, own-process-retake sampling.
Do not turn count or memory-probe wall times into latency results.

The combined study finally selects8 idle Cortex-X925 cores from the10 matching
MIDR/max-frequency cores, then FIXES6,7,9,15,16,17,18,19 for the entire run.
Native warm D384~1M, k100/M800, eight workers, first8 prepared queries per sample;
query preparation/open/snapshot work excluded, System allocator, no compilation
or tests during timing. There are six samples/arm/group (three complete forward
and three reverse timed pairs). New processes/full reference warmup are used for
each assignment/corpus. All six groups eventually qualify; failed whole
attempts are retained/excluded, never pooled. Sources verify after the run;
3704 full-hit comparisons pass, INCLUDING rejected cells and3072 pre-READY checks.
Normal assignment gives EN15.706 ->13.191 and JA15.565 ->13.444 ms/query; swapping
fixture assignments gives15.516 ->11.270 and17.568 ->13.229. These initially look
like a replicated gain. HOWEVER the A/A control (the EXACT SAME healthy binary
on both sides) gives EN15.400 versus12.407 and JA15.405 versus13.464. The
second-launched process is faster even when no optimization exists. That is a
FAILED attribution calibration; do not claim the whole15-27% change as a source
speedup. Corpus/launches are not pooled and original-float recall, Python/IPC,
batches, cold storage or concurrent writes are outside this frame.
A focused reverse-LAUNCH-order frame follows with unchanged source/binaries and
the SAME fixed core set; its result is appended below.

**Completed launch-order control.**
`progressive-buffer-cache-launch-order-20261023/` launches the cache-labelled
process FIRST and healthy SECOND, unlike the preceding frame. It uses EN only,
the SAME eight fixed X925 cores, unchanged frozen binaries/source/inputs and the
same six-sample opposite-timed-order protocol. Normal and swapped fixture
assignments are followed by A/A and A/A-swapped assignments, with both A/A
processes using the exact healthy binary. All four groups qualify with zero
excluded attempts; all2432 complete ordered top-100 comparisons match, with
source hashes verified after execution. The following are six-run medians
( ranges ), warm native ms/query. In A/A rows the cache label is a process label,
NOT a different implementation:

| Corpus | Assignment, cache-labelled child launched first | Healthy label | Cache label |
|---|---|---|---|
| EN | normal | 15.524 ( 14.889-15.640 ) | 10.476 ( 9.934-11.175 ) |
| EN | swapped | 15.350 ( 14.788-16.159 ) | 10.630 ( 9.856-11.088 ) |
| EN | aa | 12.732 ( 11.750-13.164 ) | 15.043 ( 14.609-15.543 ) |
| EN | aa-swapped | 15.305 ( 14.968-15.807 ) | 15.618 ( 15.417-16.006 ) |

For completeness, the prior healthy-first frame's ranges are retained here in
its own frame ( do not pool these with the reverse-launch samples ):

| Corpus | Assignment, healthy child launched first | Healthy label | Cache label |
|---|---|---|---|
| EN | normal | 15.706 ( 15.200-16.352 ) | 13.191 ( 12.748-14.240 ) |
| JA | normal | 15.565 ( 15.101-16.139 ) | 13.444 ( 12.983-13.729 ) |
| EN | swapped | 15.516 ( 14.650-16.084 ) | 11.270 ( 10.378-11.707 ) |
| JA | swapped | 17.568 ( 16.516-18.251 ) | 13.229 ( 12.372-13.627 ) |
| EN | aa | 15.400 ( 14.972-16.250 ) | 12.407 ( 12.102-13.021 ) |
| JA | aa | 15.405 ( 15.180-15.667 ) | 13.464 ( 13.162-13.895 ) |

The candidate wins all actual A/B groups, including reverse launch order, so
launch position alone is not an adequate explanation. HOWEVER an identical-code
A/A comparison is about15% different in one reverse-launch assignment and
nearly tied in the other, alongside the earlier13-19% discrepancies. No fixed
A/A correction can be subtracted from a treatment figure. Both source and
process CPU summaries are retained in ANALYSIS.json; CPU time is not an
independent attribution oracle if identical-code controls also differ. Treat
the latency as promising OBSERVATIONS with unresolved process/placement
sensitivity, not one calibrated source speed ratio or an engine-level win.
A focused one-worker trial on an EXACT CPU ( including the spawned worker's
inherited affinity ), with both fixture/launch directions and A/A controls, is
a smaller next attribution test than more per-prefix clocks. Multi-worker
placement needs measurement before changing the production scheduler.

**Upstream prescription, held for review rather than integrated.** Both working
cache patches and calibrated probes exist; the combined native bitmap path
eliminates its measured per-chunk heap calls without exposing a new bare borrow.
The storage mechanism belongs upstream. Before landing it: review the
Arrow-owner/refcount transition argument; preserve every retired live owner;
choose/measure a bounded IDLE-owner admission policy that NEVER evicts active
pins; test larger/Array/Run/overlay workloads and cache clearing under metrics,
checkpoints and mutations; obtain a faithful latency comparison and the
upstream's own full gate verdict. The count result alone does not choose an
idle-byte cap or justify a pin move. No new tuning constant is proposed.

All92 root Rust/manifest/pin hashes still match the existing241-test clean-pin
gate, and the clean C5 clone remains clean. Production code and YESNO_REVISION
are unchanged. Work is recorded in this entry and the existing qualification
TODO, not shipped as a haiiie-side storage fork. No discretionary commit or
external session message was sent.

While reviewing this new entry, corrected its retired-cache memory bound in
place: the original sentence claimed a bound by currently live owners, which
was never true between sweeps and ignored Vec capacity retention. The corrected
paragraph states the actual cleanup points and high-water retention. This is a
document correction, not a runtime change or a relaxed allocation expectation.

Final verification: self-contained docs, all18 slug citations, exact repository
layout and changed-document whitespace checks pass. Both latency frames' frozen
source/binary/lock/input hashes and both Buffer/count-memory frames verify
again; all92 root gate-source hashes remain unchanged. Commands and scope are
in `progressive-buffer-trailer-cache-20261022/FINAL_VERIFICATION.json`. Neither
the own upstream gate nor a production integration/pin move is claimed.

## 2026-10-23 -- Exact-CPU serial owner-cache comparison narrows the gain; reverse-launch controls held

Continued the private Buffer-owner-cache plus stack-trailer attribution from
above without modifying any runtime source, fixture, scoring rule or pin.
The deliverable here is the finding; neither private upstream patch is shipped.
The production92 Rust/manifest/pin inputs remain those of the241-test C5 gate.

**Construction.** New research drivers and raw records are under
`.agents-workspace/tmp/progressive-buffer-cache-singlecpu-20261023/` and the
separate missing-control retake
`progressive-buffer-cache-singlecpu-controls-20261023/`. Both reuse the frozen
System-allocator native timers, not the Counting probes: healthy SHA256
`7a2cc5bfb7a7eb7f3caafc60d587c7c249912e035cd0657e1819d9decbe2ab16`,
combined-candidate SHA256
`8fe24dec9dfe1376ba00e41c04d60dc8426fd8f6e55604d2f0c5e4f98fa286af`.
The only private backend differences remain segment.rs and db/store.rs in the
C5 archive; core/embed callers and models are identical. Rust1.98.1, native
AArch64 SDOT. The workload is warm native EN/e5-small, D384,1,002,235 rows,
k100/M800, eight sequential prepared single-query calls per cell with ONE
search worker. Opening, preparing queries, truth construction and conformance
warmup precede the timer. The first32 queries are checked at startup; timed
cells reuse the first8. No Python, IPC, cold read, original-float recall or
public-engine speed comparison is made.

The parent keeps the fixed homogeneous X925 cohort6,7,9,15,16,17,18,19.
Each child runs through `taskset -c 19` BEFORE exec/open/query preparation and
warmup, including its startup eight-worker conformance calls. Thus all child
threads, including subsequently spawned search workers, inherit EXACT CPU19;
/proc task affinities are recorded and checked after readiness and cells.
This differs from the preceding eight-worker frame in both worker budget and
startup placement; it does NOT identify which factor caused that frame's A/A
variation. Every timed cell retains the canonical host>=85% idle, disk<20,000
blocks/s and ALL8 selected cores>=85% idle at BOTH edges, including own-process
CPU retakes. No threshold was relaxed just because only CPU19 does the search.

The first driver attempts the full eight-group launch/fixture/code factorial:
healthy-first or cache-first launch; normal or swapped independent byte-equivalent
fixture directories; actual A/B or identical healthy-binary A/A. Each qualified
group contains six samples/arm: three complete healthy/cache timed pairs and
three complete cache/healthy pairs. Launch order and timed order are separate.
New processes perform256 complete ordered top-100 reference checks EACH before
READY. A/A's cache label is only a process label and has the SAME executable
hash as healthy. Store handles remain open and snapshots held throughout.

**Qualified original-frame results**, warm native ms/query, median ( range ),
six cell means per arm. Each cell mean covers eight sequential queries; these
are repeated samples within a process pair, not six independent process launches.

| Launch/assignment | Healthy-labelled process | Cache-labelled process |
|---|---|---|
| healthy-first-normal | 28.280 ( 27.826-28.314 ) | 25.326 ( 24.999-25.420 ) |
| healthy-first-swapped | 28.236 ( 27.977-28.416 ) | 24.860 ( 24.766-25.516 ) |
| healthy-first-aa | 28.327 ( 28.098-28.534 ) | 28.419 ( 28.257-28.947 ) |
| healthy-first-aa-swapped | 27.993 ( 27.879-28.443 ) | 28.502 ( 28.096-29.116 ) |
| cache-first-normal | 28.389 ( 28.261-29.237 ) | 25.382 ( 25.230-25.434 ) |
| cache-first-swapped | 28.938 ( 28.425-28.973 ) | 24.878 ( 24.504-25.154 ) |

Actual A/B median wall reductions are10.44%,11.95%,10.59%,14.03% respectively
in normal/swapped healthy-first then normal/swapped cache-first assignments.
Thus all four quiet A/B groups favor the candidate even after fixture and
launch reversal. The two qualified healthy-first A/A groups differ0.33% and
1.82%, much closer than the old eight-worker A/A frame. Process CPU summaries
are preserved independently in ANALYSIS.json; no fixed A/A subtraction or
cross-frame pooling is applied. This is a cleaner, modest serial signal, not
validation of the larger multi-worker speed ratios.

**Missing controls and exclusions.** The first frame qualifies6/8 groups;
both cache-first A/A groups fail BOTH complete attempts on disk bursts and/or
selected-core load. The dedicated two-group retake passes its initial quiet
preflight but qualifies0/2 groups, again failing both attempts each. All eight
failed attempts are kept and excluded WHOLE; their quiet fragments are never
pooled or quoted as control latency. Examples include348,976 blocks/s combined
I/O and selected-core idle55.2%. There were no builds/tests of ours during
either latency frame. The full reverse-launch control factorial remains
unqualified; do not describe the attribution as complete or turn the observed
A/B range into a calibrated engine speed claim. Stop here rather than treating
repeated failed retakes as evidence that the host is quiet.

**Exactness and source identity.** Both drivers finish their frozen-source,
lock, binary and actual model/query-file hash verification. The first frame
checks4,784 complete ordered top-100 results, the control retake1,168:5,952
comparisons in total, including conformance and rejected timed cells, across
32 distinct queries. The72 qualified timed cells alone check576 results;
32 rejected timed cells check256; startup checks account for5,120. All match
packed exact truth. Qualified cells have identical work counters over eight
queries:8,017,880 coarse rows,2,295 fine scores,6,261 LOW-prefix visits, zero
fallbacks, and identical full-hit fingerprints. No candidate admission,
refinement, fallback or oracle threshold changed.

The prior zero-warm-allocation finding and~10.5 MiB whole-process anonymous-RSS
cost remain in their OWN count/memory frame; this timing does not remeasure
isolated cache bytes or justify an idle-cap constant. The private cache still
has no bounded idle-owner admission policy. Upstream must review the owner
transition argument, preserve all active/retired pins, bound idle retention and
check cache sweeps under churn/metrics/checkpoints before any integration.
Next latency work is ONLY the missing cache-first exact-CPU A/A controls in a
quiet window, then measured multi-worker placement. No production scheduler,
source, YESNO_REVISION, actual upstream file or external-session message changed.

While reviewing this new entry, corrected "disk output" to combined I/O:
the saved gate field is bi+bo, and does not distinguish output from input.
Documentation checks ( self-contained docs,18 defined slug citations,92-path
layout and changed-document whitespace ) pass. FINAL_VERIFICATION.json records
all92 root inputs and both frames' frozen hashes unchanged; the prior241-test
runtime gate is retained, not rerun or claimed as new scratch-test coverage.

## 2026-10-23 -- Bounded strong-owner cache keeps full-HIGH warm walking allocation-free

Continued with the missing exact-CPU reverse-launch A/A controls first. The new
`progressive-buffer-cache-singlecpu-controls-retake-20261023/` frame verifies
the prior frozen inputs, then fails its INITIAL quiet wait (53 seconds,
host idle88%, disk24 blocks/s, selected-core minimum44.3% on CPU16,6/8 cores
idle enough ). It launches NO query processes and runs ZERO queries. This
adds no latency samples; the preceding reverse-launch controls remain held.
No quiet thresholds changed and no rejected fragments were pooled.

Rather than keep retrying that busy host, addressed the independent unbounded
owner-retention gap in a PRIVATE C5 archive. Research code, logs, calibrated
faults and working `bounded-owner-cache.patch` are under
`.agents-workspace/tmp/progressive-bounded-owner-cache-20261023/`. The patch
applies cleanly to c5b3696 and changes only segment.rs and db/store.rs; the
latter is the existing checked eight-byte stack-trailer helper. The actual
sibling yesno tree, root runtime and YESNO_REVISION are untouched. This is a
reviewable storage prototype, not a haiiie-side fork to ship.

**Bounded mechanism.** Keep the original Weak<ExtentGuard> registry and share
ONE guard among ALL Bytes owners for a cell. Separately retain at most C strong
Buffer owners per registry stripe in a FIFO (64 stripes per SegmentedMmap ).
A shorter read shares the cached Bytes allocation; a longer read creates a new
Bytes owner sharing that SAME guard. The old Bytes allocation is NOT retained
by the cache: its escaped views keep the guard alive themselves. There is no
retired-buffer Vec and no retired-capacity high-water retention.

FIFO eviction drops only the cache's Buffer reference. It never forgets a
still-live weak guard, even if an external view still shares the evicted Bytes
owner. Therefore cache admission/eviction is independent of the number and
lifetime of active pins. This refines the earlier "never evict active pins"
requirement: a reusable strong cache reference CAN be evicted while a view is
active; its independent pin record CANNOT be erased.

Under the same stripe mutex, pin checks distinguish two cases. With a cached
primary owner, Buffer strong_count>1 means an external view of that primary,
while guard strong_count>1 means an additional older Bytes owner still exists.
Without a cached primary, any live weak guard names an external owner. These
counts exclude temporary guard upgrades, since creation/publication and pin
checks use the SAME mutex. The implementation relies on the reviewed Arrow
owner boundary; changes exposing additional guard ownership require re-review.
Cached references alone are never live readers. Version watermarks still
protect entitled-but-unread extents independently of this condition.

Unlike the previous capless prototype, diagnostics discount idle cached owners
without purging them. The cache stores OWNERSHIP of byte addresses, not decoded
containers, CRC verdicts, key tags or snapshot versions; all original checks
remain. A slot-reuse test drops every loan, verifies that nothing is pinned,
overwrites the bytes, and sees the NEW payload through the cached address.
Existing reopened MVCC cases additionally check real allocator reuse and
escaped containers. No pointer is exposed without a Buffer owner; no new
unsafe site was introduced. The existing custom-allocation site still uses
ExtentGuard's mapping Arc, with its SAFETY argument updated and checked by the
lifetime/property tests below.

The strict bound is C cached owners per stripe, or64*C per SegmentedMmap.
It is NOT a Db-wide byte cap, an RSS guarantee or a limit on required external
pins. As in C5, dead weak records can await the existing reclamation/diagnostic
sweeps; cached idle weak records are bounded by cached owners. Metadata sweep
cost with a full idle cache and a production global capacity policy still need
measurement. This research uses an explicit capacity parameter (default0,
reuse disabled), NOT a proposed deployment option or new production constant.
The native count experiments use0 as disabled control,2 as eviction pressure,
and2048 as a fit hypothesis (next power of two above the earlier1536-prefix
window, subsequently tested on the FULL HIGH spans below ). Do not infer that
2048 is the right capacity for another corpus, shard count or memory budget.

**Allocation construction and results.** A separate Counting-allocator binary
checks the0/1 calibration, opens packed and progressive namespace7 stores,
prepares the same first32 EN/e5-small or JA/ruri-v3-70m query vectors, and checks
all256 query/worker/batch-shape top-100 results against packed exact truth.
Only then does it count walking held native HIGH lanes. All1024 words at EVERY
visited prefix are compared with independently materialized expected masks.
Opening is counted SEPARATELY; no query preparation/opening is called free.
These are allocation counts, NOT latency, RSS or a foreground/background
throughput comparison. CRC/tag/expiry validation remains in the walked path.

First count frame: one launch per corpus/capacity,192 and1536 prefixes, six
warm repetitions per width. Both corpora give the same warm walking counts:

| Cache capacity per stripe |192 prefixes |1536 prefixes |
|---|---|---|
|0 |384 calls |3072 calls |
|2 |364 calls |3072 calls |
|2048 |0 calls |0 calls |

The tiny FIFO demonstrates that bounded retention alone does not ensure a
useful hit rate: at the larger window its sequential scans miss completely.
Capacity selection and stripe distribution must be measured, not assumed.
With2048, opening costs13/16 calls for the two widths; zero applies ONLY to
walking. A pin-count sweep reports0 live pins and preserves the same zero-call
warm walk. With reuse disabled, that sweep rebuilds weak-registry B-tree nodes
on the next walk (3269/3270 calls at1536 in EN/JA), so those cold-after-sweep
values are NOT exactly two calls/chunk. Strict warm expectations were retained;
no production allocation budget or prior frozen probe was loosened.

A SECOND, independent count frame extends the probe to EVERY native HIGH prefix
in each contiguous~1M-row fixture. Only the requested prefix span and package
name differ from the small-window probe. It retains all word-by-word checks
and all count assertions. Six complete warm walks per launch:

| Fixture, full HIGH span |Prefixes |Reuse disabled |Capacity2048/stripe |
|---|---|---|---|
|EN/e5-small,1,002,235 rows |47,726 |95,452 calls/walk |0 calls/walk |
|JA/ruri-v3-70m,1,001,508 rows |47,691 |95,382 calls/walk |0 calls/walk |

Both enabled full-span openings still allocate21 times, separately counted.
After diagnostics, enabled walking stays0; disabled walking rebuilds registry
metadata (103,425/103,347 calls respectively ). Thus the fit result now covers
the actual full HIGH working set on these two fixtures, rather than extrapolating
from1536 prefixes. LOW gathers, complete-query allocations, another corpus and
an arbitrary live-view workload have NOT been declared allocation-free.
The old capless cache's10-14% one-worker latency signal and~10.5 MiB whole-process
RSS cost do NOT transfer to this different bounded implementation; it has no
qualified latency or RSS frame yet.

**Safety, exactness and lint evidence.** All23 segment tests pass with reuse
disabled and again at capacity2:17 unchanged C5 tests plus6 new tests. The new
cases include23,958 length-triple/drop-order/capacity combinations (11 lengths,
6 drop orders, capacities0/1/2), forced cache eviction while old slices live,
129 colliding-cell escaped views against a two-owner FIFO, concurrent escaped
owners at capacity1, mapping drop and address reuse. The cached owner/FIFO bound
is checked after admissions, including the external-view pressure cases.

All19 consumer-lock zero-copy MVCC cases pass at capacities0,2,2048 (same tests,
not57 distinct cases). Four production oracle files are copied BYTE-FOR-BYTE
into a standalone research test package: progressive exact independent signed
coordinate scoring and forced-full equivalence; unchanged caller-allocation
growth; Scaled12; Scaled8. All16 tests pass at BOTH capacities2 and2048, including
reopen, filters and mutation/old-snapshot cases. The caller allocation test uses
an in-memory provider and is NOT the oracle for native owner-cache retention;
that frame remains explicitly separate.

Three deliberately wrong pin policies each fail the intended assertion with
exit101 (not a compile failure): ignore older Bytes owners; erase an evicted
active owner's weak guard; treat idle cache references as active pins. The
healthy source is restored byte-for-byte, then all23 segment tests pass again.
Both count frames' frozen source/lock/binary/model/vector hashes verify AFTER
that restoration. The small/full frames check1536+1024=2560 complete top-100
results across64 distinct corpus queries, with the same fingerprints as the
previous frozen healthy controls. Word masks also match throughout every walk.

Standalone candidate/counter/oracle workspaces pass fmt checks, workspace
all-target/all-feature Clippy with warnings denied and workspace tests. The
private backend additionally passes all-target/all-feature core Clippy.
Upstream's own lock uses Arrow59.2.0 for its segment tests; the native counters,
consumer MVCC and copied oracles use the consumer lock's59.3.1. Commands and
scope are in STANDALONE_CHECKS.json, CACHED_PATH_CHECKS.json, ORACLE_CHECKS.json
and FULL_COUNT_BUILD_CHECKS.json. These are private research checks, NOT the
upstream's own whole-workspace gate verdict.

**Next.** The storage prescription now has a bounded working alternative with
full-working-set allocation evidence and calibrated lifetime tests. Upstream
must review the shared-guard/refcount argument and idle-owner behavior on slot
reuse, choose an aggregate memory policy, measure hot reads/misses plus full
idle-cache metrics/reclamation cost, and run its own full gates before a pin
move. Resume missing launch controls and multi-worker placement in a quiet
window; no larger parallel speed claim follows from deterministic allocation
counts. Source audit confirms only the two intended private backend files
differ from clean C5 and all92 root gate-source inputs are unchanged. The
existing241-test production gate remains its prior verdict, not a new run.

Final verification: both count frames' frozen hashes, all four copied oracle
identities, restored healthy pin-policy source and all92 root inputs verify.
The patch applies cleanly to the still-clean C5 clone. Self-contained docs,
all18 slug citations,92-path layout and changed-document whitespace checks pass.
FINAL_VERIFICATION.json records the private-check scope and the still-unqualified
latency, aggregate-memory policy and upstream-gate work.

## 2026-10-23 -- First bounded-cache timing and anonymous-memory frame

Measured the FIRST bounded weak-pin/strong-owner FIFO variant (the one above,
with cached cells also present in its weak map). Sources and records are under
`.agents-workspace/tmp/progressive-bounded-native-ab-20261023/`. This frame does
NOT evaluate the subsequent range-aware representation. No old capless timing
or memory number was transferred to it.

The original clean-C5 System-allocator timer is SHA256
`7a2cc5bfb7a7eb7f3caafc60d587c7c249912e035cd0657e1819d9decbe2ab16`;
the byte-identical timer caller rebuilt against the bounded backend is
`5444dc1274d3950b0babae6c35b0232ead999ab36d537f17dfd62d26d61146f5`.
Rust1.98.1, no RUSTFLAGS override. Candidate capacity2048/stripe, baseline
production provider unchanged. This compares the COMBINATION of owner reuse
and the eight-byte stack-trailer change, not the isolated price of one heap call.

Warm native EN/e5-small, D384,1,002,235 rows, k100/M800. One worker, mean wall
per query over the same first8 prepared sequential queries in each cell. Each
child is pinned to EXACT CPU19 BEFORE startup/conformance; spawned workers
inherit it. Parent checks the same fixed8 X925 cores6,7,9,15,16,17,18,19, host
idle>=85%, disk<20,000 blocks/s and every selected core>=85% at BOTH edges.
Full factorial: both child launch directions, normal/swapped independent
fixture copies, and A/A controls using the identical healthy executable twice.
Six samples/arm per qualified group,3 complete forward plus3 reverse timed pairs.
Prep/open/truth/conformance precede timing, no builds/tests overlap latency.

Only3/8 groups qualify. All11 failed attempts are kept and excluded WHOLE;
none of their passing fragments enter latency summaries. Qualified medians
( ranges ), ms/query:

| Launch/fixture/code assignment |Healthy label |Cache label |
|---|---|---|
| healthy-first-swapped | 27.213 ( 27.096-27.676 ) | 25.137 ( 25.091-25.413 ) |
| healthy-first-aa | 28.208 ( 27.871-28.467 ) | 27.920 ( 27.854-28.377 ) |
| cache-first-normal | 28.204 ( 27.976-28.451 ) | 25.260 ( 25.052-25.337 ) |

Both qualified actual A/B pairs favor this first bounded variant (about7.6%
and10.4% lower wall time). The one qualified A/A control differs about1.0%.
The other A/B/control groups remain held, so the full factorial attribution
is STILL incomplete. No multi-worker, served, cold, Python, per-query tail or
original-float recall result is claimed. All4,688 complete ordered top-100
checks pass (4,096 startup plus592 timed, including rejected cells), across32
distinct reference queries. Qualified work counts and full-hit fingerprints
match exactly:8,017,880 coarse rows,2,295 fine scores,6,261 LOW-prefix visits,
zero fallbacks per eight-query cell. All frozen hashes verify afterward.

**Separate static memory observation.** After BOTH children complete256 startup
checks, take six /proc status+smaps_rollup observations per idle child. Every
process holds BOTH packed/progressive Db/snapshots plus32 prepared queries and
allocator/thread arenas. These are six observations of one child, NOT six
independent launches. Across the four actual A/B process pairs, post-warmup
anonymous memory is29,464-30,068 KiB baseline versus47,164-47,336 KiB candidate;
paired increase16.855-17.285 MiB. The four A/A memory differences range
-0.773..+0.867 MiB. All sampled VmSwap values are0. RssFile and host availability
are retained separately. Memory observations do not inherit latency qualification
and are not mixed into latency statistics. This is whole-process anonymous
RSS, NOT isolated cache bytes, peak memory, bytes/doc or a global capacity bound.
The old unbounded prototype's~10.5 MiB figure has a different construction and
must not be subtracted from these numbers.

**Source-audit finding, NOT a measured checkpoint regression.** In this first
bounded variant, every any_pinned_in call invokes sweep() over ALL retained
weak-map entries, including idle cached owners, on each visited stripe. An
empty-result range query visits all64 stripes, so it can scan the full cache
for EACH reclamation candidate. That O(cached entries) cost is derived from the
code, not a timed result; no checkpoint-rate claim was measured. Keeping cached
owners out of the uncached weak registry permits owner-map RANGE lookups instead.
A separate `progressive-range-owner-cache-20261023/` variant is being validated;
this frame stays frozen and none of its figures describe that revision.

## 2026-10-23 -- Range-aware bounded ownership avoids a full idle-cache sweep per reclamation candidate

The first bounded variant above had a derived O(cached entries) range-check
cost: its weak registry retained all idle cached cells, so each range test
swept that whole registry. Addressed this in a NEW private C5 archive,
`.agents-workspace/tmp/progressive-range-owner-cache-20261023/`. Its working
`range-owner-cache.patch` supersedes the previous bounded patch as the REVIEW
candidate. Neither actual upstream nor production haiiie is modified. The
previous timing/memory frame and every earlier source snapshot stay frozen.

**Representation and publication.** Cached cells live only in an ordered
owner map, whose values hold Buffer plus Weak<ExtentGuard>. Uncached cells
live only in the weak-pin map. The key sets are DISJOINT. Each cell still has
ONE shared guard covering its current and all older externally held Bytes
owners. On cache eviction, drop the cache's Buffer reference, then move the
weak guard into the uncached registry IF an external owner remains. On later
admission, move tracking into the cached owner and remove the uncached record.
Both transitions and all loans/pin queries use the SAME stripe mutex, so there
is no untracked interval visible to reclamation. Shorter views share the cached
Bytes owner; longer owners share the same guard. No retired-buffer Vec.

A reclamation range check sweeps only the uncached weak map (the C5 cleanup
pattern), then performs ordered RANGE lookups in BOTH maps. It examines cached
owners ONLY inside the requested address range. With1024 idle owners all in
one stripe and no uncached pins, the test-only predicate counter observes ONE
cached-owner check for a one-cell range and ZERO for a missing range, while a
held view in that cell is still correctly reported pinned. This is deterministic
work attribution, NOT a1024x latency or checkpoint speed claim. Ranges covering
many cached cells must still inspect those cells, and sweeping many uncached
weak records can still cost O(uncached records). The GLOBAL pinned_count
metric still walks all cached owners, because it counts across the whole file.
Its cost and real checkpoint/write throughput are not measured here.

The same strict C cached-owner limit per stripe remains (64*C/SegmentedMmap,
NOT a Db-wide byte/RSS cap). Active/escaped views may exceed the cache budget
and remain independently tracked. Cache-only references still do not pin slots.
Cached values own byte ADDRESSES, not decoded contents, CRC/key-tag verdicts or
snapshot versions, and all original validations/version-watermark conditions
remain. The existing custom-allocation unsafe site's argument was updated for
the two disjoint tracking locations; the number of unsafe sites did not grow.
There is no new public research API; the work counter is private cfg(test).

**Oracles preserved and strengthened.** All25 segment tests pass, including
the original17 C5 tests, the previous6 bounded-ownership tests (23,958
length/drop-order/capacity cases) and two additions: narrow-range work, and an
UNCACHED-to-CACHED transition while an older view remains live. Existing live
pin counts, byte comparisons, mapping-drop cases and cache bounds are unchanged.
Two PRIVATE structural assertions were updated for the deliberately changed
representation: cached keys must now be ABSENT from the uncached pin map (and
have a live embedded weak guard), and cache-only cells leave0 uncached records
rather than2. This changes no semantic oracle or allocation allowance; the
new disjointness/transition checks are stricter about where tracking resides.

All19 consumer-lock zero-copy MVCC cases pass at BOTH capacities2 and2048.
All16 unchanged copied production tests (progressive independent signed dots,
forced-full equivalence, caller allocation growth, Scaled12, Scaled8) also pass
at BOTH capacities, with the four source files byte-identical to the production
oracle copies. The caller allocation guard is still an in-memory-provider
check; it is not presented as coverage of native owner retention.

Four private saboteurs fail their intended assertion with exit101: ignore an
older owner; lose the evicted owner's weak pin; treat idle cache references as
pins; replace the owner RANGE iteration with a full owner-map iteration. The
last returns the SAME boolean result but fails the work oracle at1024 versus1,
so the observable survives the boolean summary that previously hid the cost.
Source is restored byte-for-byte, then all25 segment tests pass at capacity2.

One lint failure was real: a documentation comment on the test-only thread_local
macro was unused. Changed it to an ordinary comment (no allow/suppression),
retained the initial failure log and re-ran the warning-denying check. All four
standalone workspaces now pass fmt, workspace all-target/all-feature Clippy
and workspace tests; the private core additionally passes all-target/all-feature
Clippy. This is PRIVATE research validation, not an upstream whole-workspace
or production integration gate verdict.

**Native allocation evidence re-run on THIS revision.** Separate Counting
binaries retain the same0/1 calibration, full-hit oracle, EVERY-word masks and
all previous count assertions. Small windows at192/1536 prefixes, six warm
repeats/launch on both corpora, give the same walking calls as the earlier
bounded design: capacity0 ->384/3072; capacity2 ->364/3072; capacity2048 ->0/0.
A separate FULL HIGH-span frame again gives capacity2048 ZERO warm walking
calls over ALL47,726 EN or47,691 JA native bitmap prefixes, six complete warm
walks per launch. Disabled reuse gives exactly2 calls/prefix. Opening allocations
are counted separately, and global pin-count diagnostics preserve the zero-call
warm walks. No whole-query or LOW-gather allocation-free claim is made.

The small/full native frames compare2560 complete ordered top-100 results
across64 distinct corpus query vectors; all match, and fingerprints match the
prior healthy and bounded controls. Both frames' source/lock/binary/model/vector
hashes verify after restoration. Only segment.rs and db/store.rs differ among
private backend Rust sources versus clean C5, and the new patch applies there
cleanly. Commands, oracle identities, count logs and four calibrated faults are
under the new scratch directory. The previous revision's7.6-10.4% qualified
A/B latency observations and16.9-17.3 MiB process-RSS cost DO NOT describe this
range-aware revision: it still needs its OWN latency and RSS measurements.

**Next.** Upstream review must cover cached/uncached tracking transitions,
Arrow owner/refcount and byte-address-reuse arguments, aggregate cache capacity,
miss behavior, global diagnostic/uncached-sweep costs and its own full gates.
Then a haiiie integration/pin check can be considered. No stored format, scorer,
query dispatch, root Rust source, dependency pin or actual upstream tree changed.
All92 root gate-source hashes retain the previous241-test production verdict.

Final verification: the frozen first-bounded timing/memory frame, original
bounded inputs and both range-aware native count frames still verify all hashes.
All four oracle identities and restored fault-free source match; the latest
patch applies to the still-clean C5 clone. Self-contained docs,18 defined slug
citations,92-path layout and changed-document whitespace checks pass.
`progressive-range-owner-cache-20261023/FINAL_VERIFICATION.json` records the
private scope, unchanged92 root inputs and remaining qualification work.

## 2026-10-23 -- Range-aware cache has a measured one-index memory cost; no latest latency cell qualifies

Measured the latest RANGE-AWARE private C5 revision without changing it.
`.agents-workspace/tmp/progressive-range-native-ab-20261023/` contains the first
fresh System-timer frame for this revision. Caller source is byte-identical to
the earlier native timers; latest binary SHA256
`06abda4dd3dcdb41a81494e0a087bdcbc312a9de72a1191ce25d6591b031fea5`,
healthy C5 binary still
`7a2cc5bfb7a7eb7f3caafc60d587c7c249912e035cd0657e1819d9decbe2ab16`.
Rust1.98.1 explicitly overrides the ambient1.97.1 toolchain; no RUSTFLAGS
changes. Model, actual query vectors, root gate inputs and private code verify
against their frozen identities before/after the work.

**No latency result.** Native warm EN/e5-small, D384,1,002,235 rows, k100/M800,
one worker, first8 sequential prepared queries per cell. Exact CPU19 BEFORE
startup/warmup; same fixed8 X925 parent cohort6,7,9,15,16,17,18,19 checks host
idle>=85%, disk<20,000 blocks/s and every selected core>=85% at BOTH edges.
Both launch directions, normal/swapped independent fixtures, and same healthy
binary A/A controls; each group requests3 complete forward and3 reverse pairs,
six samples/arm. Initial quiet preflight passes, but ALL8 groups fail BOTH
complete attempts on CPU and/or I/O activity. All16 attempts are retained and
excluded WHOLE. There are0 qualified groups and NO speedup claim; neither
passing fragments nor the earlier revision's numbers substitute for this frame.
No builds/tests overlap its timing attempts.

All4440 complete ordered top-100 checks still pass (4096 startup plus344 timed,
including rejected cells), across32 distinct reference queries. Every timed
cell also has identical work counts and full-hit fingerprints:8,017,880 coarse
rows,2295 fine scores,6261 LOW-prefix visits, zero fallbacks over eight queries.
This is correctness evidence, not admissible latency.

**Two-index memory remains a separate construction.** Six static observations
per idle child after BOTH finish256 startup checks, while holding BOTH packed
and progressive stores/snapshots. The four actual A/B process pairs show
29,480-30,780 KiB anonymous RSS baseline versus44,408-44,572 KiB candidate;
paired increase13.461-14.738 MiB. The four identical-code A/A differences are
0.359-0.473 MiB. All sampled VmSwap values are0; RssFile and host availability
are separate raw fields. The six observations are NOT six independent launches.
This is whole warmed-process anonymous memory, not isolated cache bytes, peak
memory or a Db-wide limit. No reduction versus the older variant is attributed
across these different frames.

**One-index follow-up removes the oracle store from the measured process.**
Added standalone research callers under
`.agents-workspace/tmp/progressive-one-index-memory-20261023/`, with exactly
identical Rust caller source for baseline C5 and range-aware dependencies.
First a SEPARATE baseline process opens packed and saves all32x100 ordered
(id,score) reference pairs to JSON for each corpus. JSON integers remain i64/u64,
and its fingerprint matches the prior frozen healthy control. That process
exits before memory children start. A measured child takes the MEMORY branch,
loads this small reference, opens ONLY progressive, prepares the same32 queries,
and compares256 results across workers1/8 and query batches1/4/8/16. It then
blocks on stdin while sampled. The source branch never opens packed, and each
child's actual file descriptors AND mappings are checked: progressive present,
packed absent. Thus there is no earlier packed-open allocator history in that
process. No malloc trimming or heap-counter instrumentation is used.

Both children inherit CPU19 from exec onward, including startup workers.
Two independent launches per arm/corpus (baseline/cache then cache/baseline),
six /proc status+smaps_rollup observations per idle child. Cache uses the SAME
experimental2048-owner/stripe setting. After conformance, observed per-child
median anonymous RSS and paired difference are:

| Corpus, launch order |Baseline KiB |Range-aware KiB |Difference MiB |
|---|---|---|---|
|EN/e5-small, baseline/cache |20,916 |28,188 |7.102 |
|EN/e5-small, cache/baseline |21,784 |28,188 |6.254 |
|JA/ruri-v3-70m, baseline/cache |21,300 |28,212 |6.750 |
|JA/ruri-v3-70m, cache/baseline |21,296 |28,212 |6.754 |

The measured range is therefore6.25-7.10 MiB EXTRA anonymous memory for this
one-index process, on these two~1M-row D384 fixtures. All eight children have
VmSwap0. This includes32 prepared queries, saved truth/serde objects, mapping
metadata, allocator/thread arenas and one progressive Db/snapshot. It is NOT
isolated cache allocation size, peak RSS, bytes/doc, a capacity guarantee or the
footprint of Python/haiiied. Resident file-backed pages are retained separately,
not counted as anonymous-cache overhead. There is no latency sampling or
CPU-quiet claim in this static-memory follow-up. Broader query diversity,
other corpora, capacities, dimensions and multi-index processes are unmeasured.

All2048 complete ordered top-100 comparisons pass in these eight one-index
children, across64 distinct EN/JA queries. Their serialized references,
source/dependency locks, actual model/vector files and binaries are frozen and
verify after the run. Source shows and /proc confirms the single-store scope.
Both standalone packages pass fmt, workspace all-target/all-feature Clippy with
warnings denied, workspace tests and release builds; functional probe assertions
supply the actual256-check coverage per child (the packages add no test-count
claims to the production gate). All92 root gate inputs remain unchanged.

Corrected the commentary's preliminary6.3-6.8 MiB range after complete
aggregation: it had been read from a partial log view that omitted the first
EN baseline process. The full four-pair range is6.25-7.10 MiB; no sample was
dropped or changed to obtain it.

**Scoped owner-boundary review.** Re-read the ACTUAL consumer Arrow59.3.1
source: Buffer's Arc<Bytes> is private, Bytes/deallocation access is crate-private,
strong_count counts that Arc and slices clone it. Custom-allocation mutation/
Vec conversion is refused, and the pool callback gets a capacity, not the
ownership Arc. No safe public internal-Bytes Weak exposure was found in the
reviewed Buffer API. Raw pointers still require caller-owned unsafe lifetime
obligations. The local file hashes and concrete facts are in
ARROW_OWNER_AUDIT.json; this is a scoped source review, not a promise about
future Arrow releases or a replacement for upstream's lifetime review.

**Next.** Latest-code latency remains unqualified; do not keep rebuilding source
or loosen the quiet rule to fill it. The one-index memory measurement is now
available to the aggregate-capacity discussion. Miss behavior, uncached-pin
sweeps, global diagnostics and actual checkpoint/write performance still need
qualification, alongside upstream review/full gates and a later integration
verdict. No production Rust source, stored format, scorer, dependency pin or
actual upstream tree changed. The existing241-test production gate retains its
prior unchanged-source verdict; it was not rerun for research callers/docs.

Final verification: both new frames and the existing range-aware native count
frames verify their frozen hashes; the clean C5 base, all92 root gate inputs
and byte-identical memory callers remain unchanged. Self-contained docs,18
slug citations,92-path layout and changed-document whitespace checks pass.
`progressive-one-index-memory-20261023/FINAL_VERIFICATION.json` records the
single-index scope,2048 complete comparisons, corrected full memory range and
zero qualified latest latency groups.

## 2026-10-24 -- All eight range-aware cache latency/control groups qualify

The current range-aware private cache now has a COMPLETE one-worker EN native
A/B/control frame. Reused the EXACT frozen Oct23 binaries, sources, dependency
locks, prepared model and actual query vectors; no rebuild or runtime change.
New raw records and driver:
`.agents-workspace/tmp/progressive-range-native-retake-20261024/`. The rejected
Oct23 frame stays separate; none of its samples are pooled into this one.

**Construction.** Warm native EN/e5-small, D384,1,002,235 rows, k100/M800;
mean wall/query over the first8 sequential prepared single-query calls per
cell, one worker. The harness holds BOTH packed oracle and progressive stores/
snapshots. Every new process first checks256 complete ordered top-100 results
across32 reference queries at workers1/8 and batches1/4/8/16. All child threads
inherit EXACT CPU19 from exec, including startup workers. Parent affinity stays
on the SAME8 homogeneous X925 cores6,7,9,15,16,17,18,19. Host idle>=85%, disk
bi+bo<20,000 blocks/s and EVERY selected core>=85% at BOTH edges of EVERY cell,
including canonical own-process retakes. No builds/tests overlap timing.

Healthy is the clean-C5 System provider, binary SHA256
`7a2cc5bfb7a7eb7f3caafc60d587c7c249912e035cd0657e1819d9decbe2ab16`;
candidate is the range-aware cache PLUS checked eight-byte stack trailer,
SHA256 `06abda4dd3dcdb41a81494e0a087bdcbc312a9de72a1191ce25d6591b031fea5`.
Identical caller source; experimental2048 owners/stripe (64 stripes per
SegmentedMmap), NOT a production default/global memory bound. This compares
the combined storage changes, not the price of an isolated allocation.

Both launch directions crossed with normal/swapped independent fixtures and
actual A/B versus identical-healthy-binary A/A. SIX samples per arm/group:
3 complete forward and3 reverse timed pairs; launch order is a separate factor.
These are repeated observations within one process pair, not six independent
process launches. Median ( range ), warm native ms/query. In A/A the cache
column is only a PROCESS LABEL:

| Launch/fixture/code assignment |Healthy label |Cache label |
|---|---|---|
| healthy-first-normal | 28.103 ( 27.878-28.471 ) | 25.201 ( 24.749-25.368 ) |
| healthy-first-swapped | 27.724 ( 27.281-27.813 ) | 24.746 ( 24.680-25.208 ) |
| healthy-first-aa | 28.032 ( 27.976-28.202 ) | 27.891 ( 27.807-27.972 ) |
| healthy-first-aa-swapped | 27.889 ( 27.869-28.112 ) | 28.879 ( 28.790-29.037 ) |
| cache-first-normal | 28.109 ( 27.874-28.520 ) | 24.696 ( 24.530-25.119 ) |
| cache-first-swapped | 28.311 ( 27.793-28.403 ) | 25.163 ( 24.734-25.294 ) |
| cache-first-aa | 28.000 ( 27.824-28.388 ) | 28.155 ( 27.911-28.409 ) |
| cache-first-aa-swapped | 28.289 ( 28.126-28.421 ) | 28.238 ( 28.128-28.850 ) |

ALL8 groups qualify. Four actual A/B cases show10.325%,10.744%,12.142%,11.121%
LOWER measured latency (source ordering as in the table). Identical-code
controls differ in magnitude0.502%,3.552%,0.555%,0.181%. Treatment consistently
favors the candidate under both fixture and launch reversal, supporting a
modest native serial benefit. The3.552% A/A displacement limits precision:
report the cases and controls, not one universal speedup, a confidence interval
from six non-independent launches, or a fixed A/A correction. No multi-worker,
served, Python, cold, original-float recall or production-single-index latency
claim follows. The SAME unchanged code's one-index memory result is a SEPARATE
construction:6.25-7.10 MiB extra anonymous memory on EN/JA~1M D384 with only
progressive open, not isolated cache bytes or a capacity guarantee.

Exactly ONE failed attempt: cache-first-aa-swapped attempt0 hits53,584 blocks/s
aggregate I/O after6 cells. It is retained and excluded WHOLE; those six cells
are not reused in the completed replacement attempt. No thresholds changed.
All4912 complete ordered top-100 comparisons pass:4096 startup,768 qualified
timed,48 rejected timed. Distinct reference queries32, timed queries first8.
All qualified work counters and hit fingerprints match:8,017,880 coarse rows,
2295 fine scores,6261 LOW-prefix visits, zero fallbacks per eight-query cell.
Frozen source/lock/binary/model/vector hashes verify after completion; all92
root gate inputs remain unchanged.

**Upstream review packet, now with a qualified native comparison.** Review
candidate `progressive-range-owner-cache-20261023/range-owner-cache.patch`,
SHA256 `c679a3be65f8cd4556604fb3ed1514bfd2cede96b1ad2a7e33a3d8f4417aaab0`,
changes only segment.rs and db/store.rs versus clean C5. Prior SAME-source
checks remain valid:25 segment tests (23,958 length/drop/capacity cases plus
the narrow-range work oracle),19 consumer MVCC cases and16 byte-identical
production oracles at capacities2/2048, four caught/restored sabotages, and
zero warm full-HIGH walking calls over47,726 EN/47,691 JA native bitmap prefixes.
Openings/LOW/whole-query work are not called free. The preceding Arrow59.3.1
source review still does not substitute for upstream lifetime review.

A READ-ONLY context check against ACTUAL upstream main
`98deff47c6bc86c0b4528d8615b5834ece499c38` sees stable HEAD and clean tracked
tree; `git apply --check` succeeds. Source there still uses the Weak guard
registry. This is applicability ONLY: no upstream source/index mutation,
compilation, gate run/verdict or pin recommendation. Exact scope and HEAD are
in UPSTREAM_CONTEXT_CHECK.json.

Before landing upstream: review shared-guard/publication and cached-address
reuse; replace the private research knob with a production aggregate admission/
capacity policy; measure misses, uncached sweeps, global diagnostics and actual
checkpoint/write behavior; run its OWN full gates. Cache ownership must stay
separate from required live pins; per-file/per-stripe capacity is not a Db-wide
RSS limit. No bare-borrow API is needed; cache no CRC/container/snapshot verdict,
and preserve all validation, reader-floor and escaped-view rules. After a
reviewed/gated upstream revision lands, haiiie needs its own integration/pin
check. Do not ship the private archive as a backing-store fork. Production Rust,
stored format, pin and actual upstream tree remain untouched; the prior
unchanged-source241-test haiiie gate is retained, not newly run.

Final verification: all8 completed groups satisfy the unchanged per-edge host,
disk and8-core rules;96 qualified cells have the prescribed orders and counts.
The6 rejected cells remain excluded. All4912 exact comparisons, full work/hit
identities, both old allocation frames, the separate one-index memory frame and
all92 root inputs verify. The C5 clone stays clean. Self-contained docs,18 slug
citations,92-path layout and changed-document whitespace checks pass.
`progressive-range-native-retake-20261024/FINAL_VERIFICATION.json` records the
scope, AA precision limit and unchanged production/upstream status.

## 2026-10-24 -- Cached owners survive changing checkpoints; miss allocations recover after one walk

Continued the SAME private range-aware backend candidate from the qualified
native read comparison; no production change or actual upstream mutation.
The new experiment asks whether its benefit survives real updates and whether
escaped containers and reclamation still agree with the original provider.
Sources, logs, inputs and assertions:
`.agents-workspace/tmp/progressive-checkpoint-cache-20261024/`.
The patch remains SHA256
`c679a3be65f8cd4556604fb3ed1514bfd2cede96b1ad2a7e33a3d8f4417aaab0`.

**Construction, not a vector-query timing.** Synthetic persisted native
Bitmap data: one key, one shard,4096 chunks of8192 bytes (32 MiB payload).
Every bitmap has16,384 isolated bits; all1024 words are compared with a scalar
prefix/generation construction. Build with original clean C5, checkpoint and
REOPEN before native reads. Each child gets a fresh copy of that initial
fixture; this is not a mutated database reused for the next arm. Single CPU19,
no concurrent writer/query/metrics thread. Evacuation is disabled, and the
research options disable the time-triggered checkpoint so every changing
checkpoint is explicit. No production policy or threshold changes.

The protocol holds256 persisted containers (every16th prefix), then DROPS the
snapshot/stream that produced them. Eight commits each REALLY change256
chunks via patch_chunk; assert_ne rejects an identical re-put. Round0 changes
all held chunks. After each commit: checkpoint, prune, full checked native
walk and pin diagnostics. Held chunks retain their ORIGINAL words through
four changing checkpoints, are then released, and the last four checkpoints
continue reclaiming. Finally close and REOPEN before comparing every current
word with its expected generation. Read timers in the instrument include
snapshot/stream construction and all-word assertions; they are not search
latency. Commit excludes constructing the patch masks; checkpoint and prune
have separate instrument fields.

**Correctness and reclamation.** Four initial System smoke runs compare the
original C5 provider with the candidate at capacities0,2,2048 per stripe.
Twelve additional Counting runs (two protocols, each in opposite capacity
orders) exercise the candidate at those same capacities. All16 fresh runs
pass eight changing checkpoints apiece:128 changing checkpoints. Pin counts
are256 while the old containers live and0 after release, even when the tiny
strong cache cannot retain all256. All modes have the IDENTICAL per-round
freed/deferred/used/allocated counter trajectory: freed43 by round2,342 by
round3,897 after release and round4,1794 by round7. Reopen sees4139 used
extents in every mode and exact current contents. Allocator counters are not
filesystem returned-space measurements. All1,011,712 full1024-word chunk
comparisons pass (including initial template verification), plus63,488 held
old-chunk comparisons. These are repeated checks of4096 prefixes per fixture,
not a million distinct chunks or a million queries. No top-k/original-float
recall result is added by this synthetic probe.

**Allocation frame, independent of latency.** Reused the existing counting
allocator with its process-wide serialization and empty0/one-Vec1 calibration;
no new unsafe site or production budget adjustment. Each count includes a
new snapshot, one public KeyStream plan/open and a complete4096-chunk walk with
all words checked. It is a different interface from the previous held-lane
allocation frame, so its whole-walk counts are not per-chunk provider counts.
Two complete schedules,0/2/2048 then2048/2/0, give IDENTICAL allocation sequences.
A separate follow-up performs TWO immediate walks after every checkpoint,
without changing the frozen executable or pooling the earlier results:

| Research owners/stripe | First walk after a changing checkpoint | Immediate second complete walk |
|---|---|---|
|0, reuse disabled |9555-9648 allocations |8461 allocations |
|2, mostly-miss FIFO |8330-8390 allocations |8295 allocations |
|2048, fitting this fixture |573-749 allocations |15 allocations |

The fit arm also needs15 allocations for the initial already-warmed full
walk. New persisted extents incur misses, then reuse recovers on the next
walk. Snapshot/stream planning remains included; neither the complete walk
nor the complete query is called allocation-free. All pin-diagnostic calls
allocate0, including each batch of128 repetitions, with and without held
views. Checkpoint allocation sequences also repeat exactly in reverse order;
there is no inference from fewer allocations to faster checkpoints.
The tiny-cache case still allocates proportional to the walked data, and the
experimental2048/stripe setting remains a fit example, NOT a deployment
recommendation, global capacity or RSS limit. Global pinned_count still
walks cached owners; zero allocations do not mean zero CPU/lock cost.

**No qualified new latency.** The intended System timer schedule includes
original/identical-code-control/cache0/cache2/cache2048 in both orders, but
INITIAL preflight fails: host idle59%, only1 of8 selected X925 cores quiet,
core6 idle0%, I/O3992 blocks/s. Zero timing children/protocols are launched.
PREFLIGHT.json and driver.log retain that failure. A later canonical sample
is still59% host idle and only1 quiet selected core. No quiet rule is loosened,
no smoke or Counting times are promoted, and the earlier qualified EN serial
read result is neither rerun nor pooled with this frame. Checkpoint/write,
miss and global-diagnostic LATENCY remain unqualified, including interactions
with a concurrent reader/writer and global diagnostic polling.

**Checks and boundary.** Rust1.98.1 explicit. All three standalone research
packages pass fmt, workspace all-target/all-feature Clippy with warnings
denied, workspace tests and release builds. Their functional assertions are
the coverage above; they introduce no new production test count. The initial
private-method compile failure and collapsible-if lint failure are preserved;
used public try_words and collapsed the conditional without a suppression.
No gates are run in actual upstream. Frozen sources/locks/binaries verify,
System callers remain byte-identical, clean C5 matches YESNO_REVISION and all92
root gate inputs remain unchanged. The prior241-test root gate retains its
unchanged-source verdict; not newly executed. ALLOC_SOURCE_STATE,
ALLOC_RESULTS, ALLOC_WARM_SOURCE_STATE, ALLOC_WARM_RESULTS, ALLOC_ANALYSIS and
FINAL_VERIFICATION.json retain the constructions and checks; run-counts.py
reproduces the protocols only in a fresh experiment copy and refuses to
overwrite recorded outputs.

Next: qualify System checkpoint/miss/diagnostic latency when the host allows,
review aggregate capacity and ownership upstream, then obtain upstream's own
full gate plus a haiiie integration verdict before any pin or shipping change.

## 2026-10-24 -- Checkpoint/miss timing qualifies; tiny-cache and diagnostic costs depend on the read pattern

Completed the pending System timing follow-up on the SAME private range-aware
owner-cache patch. A fresh frame reuses the frozen original/candidate binaries
from `progressive-checkpoint-cache-20261024/`, with byte-identical Rust callers
and no rebuild. Failed original preflight and all smoke/Counting results stay
separate. New driver, raw records, frozen provenance, analysis and final audit:
`.agents-workspace/tmp/progressive-checkpoint-native-retake-20261024/`.

**Construction and qualification.** SAME synthetic one-key/one-shard4096
native Bitmap chunks (32 MiB payload), independent fresh copy of the initial
persisted fixture per process, all1024 words checked against the scalar
prefix/generation construction. Each child inherits EXACT CPU19 before opening.
Parent remains on cores6,7,9,15,16,17,18,19. BOTH edges of each WHOLE protocol
cell meet host idle>=85%, disk bi+bo<20,000 blocks/s, ALL8 selected X925 cores
idle>=85%, canonical own-process retake limit4 jiffies. The complete protocol,
not each separately timed sub-operation, is the gated cell. No build/test
runs overlap. Opening and native verification before READY are not timed.

Five arms in forward order: original, IDENTICAL original-binary control,
candidate reuse disabled0, tiny FIFO2/stripe, fitting FIFO2048/stripe; then
reverse the entire order with fresh processes/fixtures. These are TWO
schedules, not eight independent launches per arm. Each child holds256 old
containers after dropping their source snapshot/stream; eight real changing
commits/checkpoints, releasing those views after round3. Evacuation remains0,
manual checkpoint interval override remains research-only. Each checkpoint is
followed by TWO immediate complete checked walks to separate first-after-write
from warm reuse. Pin diagnostics retain first-call timing separately from a
batch of128 repeated calls. Eight rounds are DIFFERENT database states, and
128 repeated diagnostics are not128 independent process launches.

ALL10 whole protocol groups qualify on attempt0; no exclusions or pooled
fragments. Protocol wall spans374-419 ms, including command communication,
checks, repeated diagnostics, commit, checkpoint, prune and reopen. Do not turn
that artificial diagnostic-heavy protocol into an ingest throughput figure.

**Qualified component results.** Each table entry is the median across the
eight changing rounds WITHIN that process. Walks include snapshot/KeyStream
planning, native payload reads and all-word assertions: NOT vector-query
latency or an isolated provider microkernel. Commit mask construction is
excluded from its instrument; checkpoint and prune remain separate. Last
column is the FINAL batch's warmed repeated pin-count time per call, not the
first call after a walk:

| Schedule/arm | Checkpoint ms | First post-write checked walk ms | Immediate warm checked walk ms | Final repeated pin count us/call |
|---|---|---|---|---|
|forward original |30.395 |2.538 |2.183 |0.656 |
|forward identical-code control |31.451 |2.492 |2.157 |0.660 |
|forward reuse0 |28.897 |2.550 |2.193 |0.672 |
|forward tiny2 |30.073 |2.502 |2.263 |0.757 |
|forward fit2048 |30.709 |2.263 |1.930 |11.917 |
|reverse fit2048 |29.941 |2.237 |1.896 |11.577 |
|reverse tiny2 |30.952 |2.517 |2.277 |0.744 |
|reverse reuse0 |30.590 |2.509 |2.168 |0.697 |
|reverse identical-code control |31.041 |2.502 |2.157 |0.648 |
|reverse original |31.527 |2.518 |2.175 |0.635 |

The fitting cache's immediate warm walk is11.580%/12.816% LOWER than the
corresponding original process, first post-write walk10.818%/11.141% LOWER.
This supports a read benefit under this changing synthetic workload; it is
independent of the preceding EN vector-query timing and is not pooled with it.
Checkpoint medians change+1.031%/-5.031% across the two schedules, while
identical-code checkpoint controls change+3.474%/-1.544%. There is NO consistent
checkpoint penalty direction in this frame, and no universal regression-free
or faster-write claim. State-varying rounds must not be treated as independent
repetitions to manufacture a confidence interval or corrected speedup.

The mostly-miss tiny cache's warm walks are3.623%/4.675% HIGHER than original;
identical-code warm-walk controls differ-1.216%/-0.818%. Its first post-write
walk does not show that same penalty. This is a measured warning against
assuming that a bounded cache helps regardless of capacity/locality, not a
new tuning threshold. Disabled reuse changes warm walks+0.439%/-0.333% in
these schedules. Keep an explicit no-reuse path available in a production
capacity/admission design; do not turn experimental2048/stripe into a default
or infer a Db-wide/RSS bound from this small single-shard fit.

**Diagnostic frame distinction.** Repeated warm global pin counts do become
more expensive with retained cached owners: initial6.67-6.80 us/call, final
11.58-11.92 us/call, versus original final0.635-0.656 us/call. That supports
the source-derived O(cached owners) concern for repeated polling. It is NOT
the whole cost of an ordinary first metric poll after a scan. The FIRST final
pin-count call is51.974/66.452 us with the fit cache versus123.877/154.758 us
with original, where that call also removes dead weak registry entries.
Tiny-cache first final calls are1.392/1.280 us. Preserve all first-call samples
in SEPARATED_ANALYSIS.json: some intermediate fit first calls are slower than
its own final call. Thus neither one warm repetition nor one first call is a
universal metrics cost. Concurrent polling/store-mutex interaction and larger
cached sets/shard counts remain unmeasured. Zero diagnostic allocations from
the separate count frame never implied zero CPU or lock cost. The commentary's
rough0.65->12 us comparison is explicitly the REPEATED-warm case, not the first
poll after a walk; this qualification was sent as soon as both were compared.

**Semantics and verification.** All80 changing checkpoints preserve old held
bytes and reproduce the same freed/deferred/used/allocated trajectory as
original. Release returns pin counts256->0; all10 closes/reopens verify every
current chunk with4139 used extents and0 pins. All860,160 complete1024-word
chunk comparisons plus46,080 old-held-chunk comparisons pass in THIS frame;
these repeat4096 prefixes per fixture, not distinct million-row queries. No
new ranking/recall claim. Source/lock/binary hashes verify, including the prior
Counting frame's frozen sources. Clean C5 matches YESNO_REVISION; all92 root
gate inputs remain unchanged. Same patch SHA256
`c679a3be65f8cd4556604fb3ed1514bfd2cede96b1ad2a7e33a3d8f4417aaab0`.
No Rust change/build was needed: prior standalone fmt/Clippy/workspace tests
remain the verdict for these exact probes. The root241-test gate retains its
unchanged-source verdict, not newly run. No actual upstream mutation, gate,
pin or shipping change. Production source, scorer and stored format unchanged.

This closes ONLY the small synthetic single-threaded checkpoint/miss/diagnostic
latency gap. Next upstream review still must settle ownership/publication and
cached-address reuse, choose an aggregate capacity/admission policy accounting
for the tiny-cache penalty, qualify concurrency and operational polling at
representative scale, and obtain its OWN full gate before a haiiie integration
pin. Multi-worker, served/cold and production-like single-index query timing
remain separate open questions. Do not rerun the completed EN serial read
factorial to substitute for those questions.

## 2026-10-24 -- Aggregate owner budget prototype spans files while preserving live pins

Advanced the outstanding capacity policy beyond the earlier per-stripe bound.
NEW private backend revision, based on the range-aware variant, in
`.agents-workspace/tmp/progressive-aggregate-owner-cache-20261024/`.
It implements ONE aggregate owner-entry FIFO shared across all files, shards
and Db instances in the consumer process. The PRIVATE OnceLock selects that
shared budget for the linked core instance; this is a research construction,
not a frozen production configuration/API or a claim across independently
loaded core copies. Actual upstream and production haiiie remain untouched.

**Mechanism and bound.** Stripe owner maps and independent uncached weak-pin
maps stay DISJOINT. The coordinator holds at most C descriptors, each a Weak
stripe reference plus cell, and all cached entries have exactly one live
descriptor. Dead-file weak descriptors can remain until later admissions pop
them, still within C; they retain no cached Buffer or mapping. Closing a file
therefore does not keep its cache alive merely through the coordinator.
Unlike reserving a fixed share per stripe/shard, a new hot file can evict the
old file and consume the whole available budget. FIFO has no frequency or
hit-ratio admission heuristic; selecting such a policy remains upstream work.

A cached hit takes ONLY its existing stripe mutex, clones/slices the current
Buffer owner and returns. Disabled reuse also takes NO coordinator lock.
Enabled misses release the initial stripe guard BEFORE waiting on the global
coordinator, then recheck the hit. Lock order is coordinator -> ONE stripe at
a time; release the target before evicting a victim (which can be that same
stripe), then reacquire the target before publishing. No stripe->coordinator
edge is kept, and reclamation/diagnostics never acquire the coordinator.
Longer owners replace the current Bytes owner under the same shared guard and
keep the SAME FIFO descriptor. Eviction drops cached ownership and moves any
still-live guard into weak pin tracking under the same stripe lock.

C is a bound on CACHED OWNER ENTRIES and their FIFO descriptors, NOT a byte/RSS
limit, total store memory limit, required-live-pin limit or uncached-dead-weak
registry bound. Required pins are never dropped to satisfy C. Existing weak
sweeps/global diagnostic costs remain distinct operations. The prototype
adds Arc stripe control blocks and a global miss coordinator; their opening,
memory and contention costs require measurement. The constructor's private
process capacity defaults to0/no reuse and refuses a different value at later
opens. No default capacity is proposed. Test-only budget injection/resizing
isolates parallel unit fixtures; actual consumers exercise the non-test
OnceLock constructor path.

**Ownership and tests.** The existing custom-allocation unsafe SITE is moved
into a locked new_owner helper, with a SAFETY argument: checked mapping Arc
lifetime, shared guards across current/older owners, weak/cache registration
before publication and atomic eviction transitions. No new unsafe site,
raw-borrow API, payload/CRC/snapshot-verdict cache or relaxation of version
floors. Existing25 segment tests remain, including23,958 length/drop-order/
capacity cases and the narrow-range work oracle. The PRIVATE budget helper
now checks the stronger aggregate cap and exact FIFO correspondence instead
of the old per-stripe FIFO representation; byte/pin assertions remain intact.

Four new segment tests bring the total to29:

- Eight files/stripes retain128 external short views under a THREE-entry cache;
  total cached entries stay<=3 while pin counts reach128. Every held byte stays
  right, and pins return to0 only after external views drop.
- A FOUR-entry budget moves entirely from fileA to fileB; A's externally held
  views remain pinned, and B's hits do not coordinate. Dropping both files
  leaves only dead weak descriptors; fileC can take all four entries.
- Disabled reuse and warmed hits do not enter the coordinator, asserted through
  a private per-budget work counter (not a timing claim).
- Eight concurrent threads across two files make2048 short/long borrow pairs
  under a TWO-entry budget, interleaving pin/range checks; they join, preserve
  bytes and finish with0 external pins. This exercises contention/liveness,
  not a proof of every schedule or a throughput benchmark.

All29 segment tests pass. The19 unchanged consumer MVCC cases pass with TOTAL
process capacities2 and131072;16 byte-identical production progressive/scaled
oracles pass at both. The unchanged YesnoStore tiled width allocation guard
passes at0 and131072; no budget was raised. All four standalone packages pass
fmt, workspace all-target/all-feature Clippy with warnings denied, workspace
tests and release builds. Private core all-target/all-feature Clippy and
specific rustfmt check pass. These are PRIVATE checks, not upstream's full
gate or a new production integration verdict.

**Actual runtime constructor check.** An independent normal-library consumer
(counting allocator calibrated empty0/one-Vec1) creates/checkpoints/closes and
reopens TWO separate one-shard Dbs,128 native Bitmap chunks/file, distinct
payload tags. Its six complete checked stream walks are A-cold, A-warm,
B-cold, B-warm, A-after-B, A-rewarm. Two opposite capacity schedules produce
IDENTICAL allocation counts (snapshot/KeyStream planning included):

| TOTAL process entry budget |A-warm |B-warm |A-after-B |A-rewarm |
|---|---|---|---|---|
|0/no reuse |280 |280 |280 |280 |
|192, only one working set fits |10 |16 |272 |10 |
|512, both fit |10 |10 |10 |10 |

These are allocation counts, NOT times. The192 arm demonstrates that opening
another Db consumes the SAME budget, and the first hot file can subsequently
recapture it. Snapshot/stream metadata owners also consume entries; do not
mistake128 chunks for an exact128-entry whole working set or the B-warm16 for
permanent allocation-free planning. This test covers the runtime selector
that injected shared-budget unit fixtures structurally cannot check.

**Calibrated faults.** Four intentional mutations each fail with assertion
exit101: erase an evicted escaped pin; overfill C by one entry; coordinate
warm hits; and allocate a fresh budget PER FILE in the REAL non-test selector.
The last fault leaves the injected-budget unit mechanism untouched but makes
the actual consumer fail "a second Db must consume the SAME aggregate budget".
Healthy source is restored BYTE-FOR-BYTE after each. Final segment tests,
consumer rebuild and core Clippy pass again. SABOTAGE.json pins source hashes
and logs. No fault remains in the saved healthy artifacts.

**Full native allocation/exactness frame.** Same D384 paired EN/e5-small
1,002,235-row and JA/ruri1,001,508-row fixtures/models/vectors as the previous
study. First32 queries/corpus, k100, complete ordered top100 versus packed
exhaustive scoring, workers1/8 and batches1/4/8/16:256 checks per process,
FOUR processes at capacities0/131072,1024 checks total across64 distinct
queries. All hits match, including the parent range-aware frame's saved
fingerprints. The consumer/scorer Rust sources are byte-identical to that
parent; only backend segment ownership changed.

Experimental C131072 is now TOTAL across both Db handles and every file in
one process. Its derivation is the old64*2048 ONE-file ceiling, for this
comparison only, NOT a suggested production constant. Six warm full-HIGH
walks read47,726 EN or47,691 JA native Bitmap prefixes, checking every1024-word
mask. Fit capacity allocates0 walking calls in both corpora, including after
global pin diagnostics. Disabled reuse allocates95,452/95,382 walking calls
(two per prefix). Held-lane opening stays21 calls, counted separately. Full
walk/snapshot planning, LOW and complete-query allocations are not called0.
This is a Counting frame with no quiet/timing/RSS claim.

**Review packet and limits.** New patch `aggregate-owner-cache.patch`, SHA256
`b9892bfb4f0f2f8786f5e8652dd7ecbeb4f5a19c345dc2c09e6781d764245432`,
changes only segment.rs plus the same checked stack-trailer db/store.rs helper
versus clean C5. READ-ONLY git apply --check succeeds on that clean base.
Native source/dependency lock/input/artifact hashes verify after completion;
all92 root gate inputs and YESNO_REVISION remain unchanged. The production
241-test gate retains its prior unchanged-source verdict, not newly run.
Actual upstream is neither edited nor gated; no pin or stored-format change.

The previous local/per-stripe cache's qualified latency and one-index memory
numbers DO NOT TRANSFER to this revision. Global miss serialization may make
cold/undersized/multi-worker workloads worse despite the entry bound; warmed
hit work-counter and allocation results do not settle that. Next: matched
System timing versus the range-aware local-budget parent, including disabled,
undersized and warm/fitting modes, then shared-writer/metrics and memory/open
costs. Upstream still must review publication/guard/address-reuse safety,
choose host/Db/process capacity and admission semantics and run its own full
gates before any haiiie integration or shipping decision. Do not ship this
private backing-store fork.

## 2026-10-25 -- Aggregate owner budget costs 0.78-0.86 MiB more anonymous memory in the one-index frame

Measured the NEW aggregate prototype against its range-aware PER-STRIPE parent,
using the existing one-index static-memory construction. Source and raw data:
`.agents-workspace/tmp/progressive-aggregate-memory-20261025/`. This comparison
has no latency or host-quiet claim. The earlier local-versus-original-C5 memory
figures are NOT pooled or added to this new delta.

Both Rust callers are BYTE-IDENTICAL. Reused the parent's frozen local System
binary; built the aggregate caller with Rust1.98.1 explicitly. Local capacity
is2048 owners/stripe,64 stripes (131072 one-file ceiling); aggregate capacity
is131072 cached owners TOTAL across its process. Neither number is a proposed
production default or RSS limit. Each measured PID opens PROGRESSIVE ONLY,
D384, EN/e5-small1,002,235 rows or JA/ruri1,001,508 rows, namespace7. Complete
32x100 integer (id,score) truth is REUSED from the saved reference produced by
a separate clean-C5 packed-only PID in the prior study; unchanged reference,
model/vector hashes and fingerprints are checked. No measured child opens
packed or carries allocator history from a packed scan.

Before READY each child checks256 complete ordered top100 results at1/8workers
and batches1/4/8/16 across its corpus's first32 queries. All threads inherit
EXACT CPU19 before startup, as in the prior memory study. After conformance,
child blocks on stdin while the parent samples /proc/status and smaps_rollup
six times. File descriptors AND mappings prove progressive present/packed
absent. No heap trim or allocator flush. Six observations per child are NOT
six process launches. Only one measured PID exists at a time; it closes before
the next open. Actual local/aggregate and reversed launch order, then SAME-local-
BINARY A/A controls in both orders, for EACH corpus:16 fresh children total.
In A/A, the aggregate column is only a label; both run local capacity2048.

Post-conformance median RssAnon, KiB; delta in MiB:

|Corpus/codes/order |Local label KiB |Aggregate label KiB |Delta MiB |
|---|---|---|---|
|EN actual/local first |28192 |29064 |0.8515625 |
|EN actual/aggregate first |28188 |29072 |0.86328125 |
|EN identical-code/local first |28184 |28196 |0.01171875 |
|EN identical-code/aggregate first |28196 |28184 |-0.01171875 |
|JA actual/local first |28204 |29008 |0.78515625 |
|JA actual/aggregate first |28192 |28992 |0.78125 |
|JA identical-code/local first |28196 |28196 |0 |
|JA identical-code/aggregate first |28196 |28204 |0.0078125 |

The four actual pairs therefore show0.78-0.86 MiB EXTRA anonymous memory for
aggregate versus local in this ONE-index warm-conformance frame. Identical-
code differences are at most12 KiB. This is whole-process anonymous resident
memory INCLUDING prepared queries, truth/serde, model/mapping metadata,
allocator arenas and thread history. It is NOT isolated FIFO metadata size,
peak RSS, bytes/doc, a memory cap or a Python/haiiied/server footprint. Do not
attribute the entire delta to descriptor widths without allocator attribution.
Resident file pages are recorded separately; VmSwap is0 in all observations.
Other capacities, query diversity, dimensions and simultaneous indexes are
unmeasured. In particular, this does not quantify the global policy's possible
memory saving when many file caches would otherwise each reach their own cap.

All4096 complete ordered top100 comparisons pass, across64 distinct EN/JA
queries; reference integer scores are parsed without float conversion. The
new standalone package passes fmt, workspace all-target/all-feature Clippy
with warnings denied, workspace tests and release build. Its functional
probe supplies the comparisons; there is no new production test count. Source,
locks, binary and actual inputs are frozen in SOURCE_STATE.json; RESULTS,
ANALYSIS and CHECKS retain samples and construction.

The separate System provider-timing attempt first fails INITIAL preflight
(host idle79%, only4/8 selected cores quiet, core6 idle0%, disk0): zero
measurement children, no qualified timing cells. Count/functional smoke times
are not promoted. That rejected frame stays in
`progressive-aggregate-provider-ab-20261024/`; after memory completed and a
fresh host sample returned100% idle/all8cores>=99.5%, an independent SAME-
BINARY retake starts under `progressive-aggregate-provider-retake-20261025/`.
Its latency verdict will be recorded separately; nothing is inferred from
these static memory observations. Production Rust, pin and actual upstream
remain unchanged.

## 2026-10-25 -- Blocking aggregate owner admission regresses under cache pressure

The aggregate cached-owner ENTRY bound is correct, but its BLOCKING shared
miss coordinator is not suitable as the next backing-store optimization.
Matched native provider measurements now qualify all20 groups/240 cells:
with an undersized cache, the aggregate path is4.704-4.991x slower at8 workers
and14.5-15.1% slower at1 worker than the per-stripe parent. Fitting1-worker
reads are essentially unchanged;8-worker fitting results change direction
with launch/fixture reversal. Do NOT land the blocking aggregate design or
transfer the parent's vector-query speedups to it.

Raw records, sources, binaries, acceptance audit and analysis:
`.agents-workspace/tmp/progressive-aggregate-provider-retake-20261025/`.
The initial attempt under `progressive-aggregate-provider-ab-20261024/`
fails INITIAL quiet preflight (79%idle,4/8 selected cores quiet) with zero
measurement children; its separate count/functional-smoke times are not used.
The retake uses the SAME frozen System binaries/caller, no old timing pooled.
All builds/tests finish before measurement. Actual upstream and production
haiiie are unchanged.

**Surface and construction.** This is public KeyStream provider throughput
with ALL bitmap words checked, NOT vector-query latency, raw SIMD/kernel
speed, a served scan or storage-cold I/O. One persisted ordinary Db, one key17,
one shard,4096 native Bitmap chunks (32 MiB payload). Every chunk has16,384
isolated bits; compare all1024 words with a scalar prefix-rotation construction.
Reopened through normal writer-mode Db::open_with, then only snapshot reads.
The one Snapshot is shared across workers; each worker holds a bounded cursor
for its whole prefix range, opening once per PASS, never per prefix.

Before every cell, one complete checked prewarm pass runs outside the timer.
Owner-cache pressure modes:0/no reuse; tiny LOCAL2/stripe*64 ceiling128 versus
AGGREGATE128 total; fit LOCAL128/stripe*64 ceiling8192 versus AGGREGATE8192 total.
The fit comparison's8192 headroom is2*4096, for THIS fixture only, not a default
or RSS limit. A separate0/1-calibrated Counting probe verifies both backends
allocate8192 WALKING calls at off/tiny (two per chunk),0 at fit. Cursor-opening
counts are separate:267 off,101 local-tiny/99 aggregate-tiny,13 fit in both.
No counting allocator is linked into either timed System artifact. These are
owner-cache misses over a prefetched workload, not a cold-page/CRC-cache study.

A timed cell is16 complete passes. At1 worker it walks all4096 prefixes each
pass; at8 workers each walks its own disjoint512-prefix range16 times without
per-pass barriers. Thus ms/pass is amortized checked-pass throughput, not a
single-query response time. Threads are prepared and pinned before a ready
barrier using safe rustix affinity APIs: CPU19 at1 worker; exact CPU assignment
6,7,9,15,16,17,18,19 at8 workers, homogeneous X925 MIDR verified/recorded. Main
wall covers start/finish barriers around prepared workers, excluding thread
creation, affinity and /proc sampling; each worker also reports loop-only wall
and ThreadCPUTime. Switch counts span the worker's before-ready through
post-finish interval, including barriers; they are NOT per-lock wait counts.

Each cell's BOTH edges satisfy hostidle>=85%, bi+bo<20,000 blocks/s, EVERY one
of the SAME8 selected cores>=85%idle, canonical own-process retakes<=4jiffies.
Parent keeps that8-core check even for1 worker. Six samples/arm/group,3 complete
forward and3 reverse timed pairs. Two fresh launch directions WITH fixture
swap as ONE combined reversal factor; not an independent factorial for both.
The A/A controls use the IDENTICAL local binary/capacity twice, including the
process labelled aggregate. Twenty groups total:12 actual source comparisons,
8 same-code controls; all qualify on attempt0, no discarded fragments.
Repeated samples and the16 unsynchronised passes are not independent launches.

Median caller ms per32 MiB checked pass (aggregate is a LABEL only in A/A):

|Workers |Mode |Codes |Launch first |Local label ms |Aggregate label ms |Ratio |
|---|---|---|---|---|---|---|
|8 |tiny |actual |local |1.1220 |5.2782 |4.704 |
|8 |tiny |actual |aggregate |1.0659 |5.3198 |4.991 |
|8 |fit |actual |local |0.8215 |0.7439 |0.906 |
|8 |fit |actual |aggregate |0.7610 |0.7690 |1.010 |
|8 |off |actual |local |1.0379 |1.0144 |0.977 |
|8 |off |actual |aggregate |1.0523 |0.9594 |0.912 |
|8 |tiny |A/A |local |1.1229 |1.0715 |0.954 |
|8 |tiny |A/A |aggregate |1.1927 |1.0871 |0.911 |
|8 |fit |A/A |local |0.7831 |0.7889 |1.007 |
|8 |fit |A/A |aggregate |0.7750 |0.7881 |1.017 |
|1 |tiny |actual |local |1.9944 |2.2835 |1.145 |
|1 |tiny |actual |aggregate |1.9791 |2.2775 |1.151 |
|1 |fit |actual |local |1.5862 |1.5862 |1.000 |
|1 |fit |actual |aggregate |1.5825 |1.5807 |0.999 |
|1 |off |actual |local |1.9354 |1.9173 |0.991 |
|1 |off |actual |aggregate |1.9330 |1.9208 |0.994 |
|1 |tiny |A/A |local |1.9855 |1.9952 |1.005 |
|1 |tiny |A/A |aggregate |1.9965 |1.9944 |0.999 |
|1 |fit |A/A |local |1.5761 |1.5757 |1.000 |
|1 |fit |A/A |aggregate |1.5823 |1.5845 |1.001 |

**Finding.** Eight-worker undersized caller medians1.066-1.122 ->5.278-5.320
ms/pass; loop-only critical-worker medians1.046-1.077 ->5.263-5.293. The delay
is in the workers, not thread creation or result framing. Median voluntary
switches per16-pass cell across all workers rise66.0/67.5 ->42,404/42,424.5;
summed worker CPU rises8.16-8.35 ->23.14-24.21 CPU-ms/pass. One-worker tiny
medians1.979-1.994 ->2.277-2.284 ms/pass with0 voluntary switches, so there is
uncontended miss-bookkeeping overhead as well as the concurrent penalty.
These measurements are consistent with the shared coordinator's serialization
on misses. Store/allocator locks also exist; we did not attribute individual
switches or exact nanoseconds to one lock, nor isolate every layout effect.

A/A tiny8 differences reach8.9%, which limits small effect claims but does not
explain4.7-5.0x. Fitting8 actual ratios0.906 and1.010 do NOT establish a repeatable
gain. Fitting1 actual ratios1.000 and0.999 are at the scale of its controls.
Off cases show no comparable catastrophic regression; they are source
comparisons without dedicated off-mode A/A controls, not a new general speedup.
Do not subtract a fixed A/A offset, pool launches or manufacture confidence
intervals from repeated passes. Worker1/8 groups run in different windows;
this is not a separately matched parallel scaling curve.

**Input-audit correction, explicitly recorded.** The frozen driver completes
all20 groups, then exits1 on its FINAL overbroad assertion that EVERY file in
the opened fixture directory is byte-immutable. The assertion was WRONG for
this surface. acquire_lock increments the eight-byte LOCK epoch; normal
(non-replica, non-reader) open appends and syncs one EpochFence per shard,
commit_version0. Both happen before READY/timers. My initial PID-bookkeeping
hypothesis was wrong: LOCK is an epoch counter, not a PID file.

The only changed files are LOCK and shard-0000.wal, and they are not merely
ignored. A new audit reads WITHOUT opening any Db and requires:

- Exact original file-name set; MANIFEST and the COMPLETE1GiB shard image
  byte-identical to the pre-run hashes. Original WAL prefix also byte-identical.
- Twenty opens per directory derived from the actual process records; LOCK2
  ->22, exactly20 appended fences, epochs3..22, body8, flags0, CV0, unchanged
  term0. No other record type, missing/trailing bytes or changed prefix allowed.
- Clean-C5's actual Record decoder verifies EVERY frame's CRC and contiguous
  LSN. That decoder/open/recovery source is byte-identical in both measured
  backends; recovery skips EpochFence. No logical data update is accepted.

All requirements hold for BOTH directories: each WAL grows from one48-byte
fence to21 records of48 bytes each (1008 bytes), not a logical update log. Four standalone auditor tests include a positive
case and reject a valid-CRC logical ChunkDelta, a valid-CRC wrong epoch and
corrupt CRC. This CORRECTS a genuinely wrong input invariant; no row/mask
oracle or allocation budget is weakened. Original run.py, SOURCE_STATE and
failed driver log are preserved. ACCEPTANCE_AUDIT.json explicitly records
all_original_fixture_files_byte_unchanged=false and accepted=true only after
the strict phase-aware checks. Derived analysis requires that accepted audit;
run-corrected.py carries the corrected check for a FRESH reproduction copy.
No CHECKS.json pretending the original driver exited0 was fabricated.

**Verification and status.** All17,039,360 complete1024-word chunk checks pass:
15,728,640 timed,983,040 warmup,327,680 startup. These repeat4096 prefixes in
two identical fixtures; they are NOT millions of distinct documents/queries
or a new ranking/recall result. All worker affinities, disjoint ranges,
visited counts and zero final external pins are checked. Frozen Rust, locks,
artifacts and all92 root gate inputs remain unchanged; clean C5 stays clean.
Both standalone probes pass fmt, workspace all-target/all-feature Clippy with
warnings denied, workspace tests, System and optional count builds. Initial
range-loop/assigned-variable lint failures are fixed without suppression and
retained. The later auditor passes the same checks plus its4 tests, AFTER
timing ended. No production241-test gate rerun, integration verdict, upstream
mutation/gate, dependency pin, stored format or scorer change.

**Next design, held for implementation/measurement.** A hard aggregate ENTRY
bound must not force an ordinary uncached read to wait for global admission.
Try nonblocking admission: when coordination is busy, return an uncached view
under the SAME mapping guard/weak-pin registration rules. Keep cache hits and
required pins untouched; an existing shorter cached owner must still track
any longer uncached owner's shared guard. Add a structural test that a miss
finishes while an unrelated coordinator lock is deliberately held, retain
all cap/lifetime/eviction and allocation oracles, and measure1-worker overhead
as well as8-worker contention and warmup convergence. This is a proposed next
prototype, NOT an implemented fix or an upstream API prescription ready to
land. The aggregate metadata bound and the separate0.78-0.86 MiB one-index
memory delta do not rescue a blocking miss path. Keep production and pin
unchanged; do not ship either private backing-store fork on these findings.

## 2026-10-25 -- Nonblocking owner admission preserves guards and aggregate bounds; timing held

Implemented the proposed nonblocking admission in a NEW private copy, leaving
all previous source/artifact frames frozen:
`.agents-workspace/tmp/progressive-nonblocking-owner-cache-20261025/`.
The compiled caller/scorer Rust remains byte-identical to the parent. No
production Rust, stored format, public API, dependency pin or actual upstream
source is changed.

**Runtime change.** Cache hits and disabled reuse retain their fast paths.
An enabled miss releases its initial stripe lock, then TRY-locks the aggregate
coordinator. If busy, it reacquires ONLY the target stripe, rechecks for a
concurrent hit and returns an UNCACHED Buffer under the same guard/publication
rules. No retry, admission spin or wait on the coordinator. If the cell is
uncached, register its Weak guard before returning. If a smaller cached owner
already exists, reuse that SAME guard and let the cached owner's Weak track
this longer uncached Bytes owner; do not create a second pin-map entry.
Successful admission keeps the prior coordinator -> ONE stripe ordering.
FIFO limit stays exact; bypass changes no cached entries/descriptors. Required
pins are never discarded for capacity. A poisoned coordinator still panics,
rather than being treated as ordinary contention.

This is NONBLOCKING ADMISSION, not a lock-free or wait-free read. The local
stripe mutex and ordinary data/allocator work may still wait. The cached-entry
bound is NOT a byte/RSS, uncached-weak-registry or required-live-view bound.
Uncontended misses still use the parent's additional recheck/bookkeeping;
the prior1-worker penalty is not claimed fixed merely by changing lock() to
try_lock(). No new unsafe site: the existing new_owner SAFETY comment now
also states the bypass registration/shared-guard argument. No bare borrow or
payload/CRC/snapshot-verdict cache is introduced.

**Structural safety tests.** All29 prior segment tests remain, including the
23,958 length/drop/capacity cases, cross-file aggregate bound,128 live views
under3 cached entries, hot-file transfer, concurrent read/range checks and
narrow-range work oracle. Three new tests bring the total to32:

- A fresh-cell read returns while the coordinator is deliberately held, leaves
  zero cached entries/FIFO descriptors, stays pinned and keeps its bytes after
  the producing mmap owner drops.
- A128-byte read bypasses a busy coordinator while a16-byte cached owner
  exists. The cache stays16 bytes with ONE descriptor and no duplicate weak
  pin entry; the longer external view remains pinned across total cache
  eviction, then unpins only on its own drop.
- Coordinator poisoning is distinct from contention and fails loudly on miss.

The held-lock tests use a5-second receive deadline ONLY to break the deliberate
old-code blocking cycle. Release the held lock even on timeout before joining
the worker. The test asserts a successful correctly tracked Buffer, not merely
a quick error; it is not a benchmark/performance threshold.

Seven intentional faults are caught with assertion exit101 and restored
BYTE-FOR-BYTE: erase an evicted pin; overfill capacity by1; coordinate hits;
use a per-file runtime budget; restore BLOCKING coordination; omit a bypassed
view's weak pin; detach a longer bypassed view from the cached short guard.
The blocking fault makes the held-lock progress test time out as intended;
the per-file fault fails the normal-library two-Db constructor consumer.
SABOTAGE.json and individual logs preserve each fault/source hash. Final32
segment tests and private all-target/all-feature core Clippy pass again.

**Unchanged consumers.** The19 copied MVCC cases and16 byte-identical
production progressive/scaled oracles pass with TOTAL process budgets2 and
131072. The unchanged YesnoStore tiled width allocation guard passes at0 and
131072; no budget raised. Six normal-library shared-budget count processes
(two opposite0/192/512 schedules) retain the parent's exact count sequences,
including A-warm10 -> A-after-B272 -> A-rewarm10 at192, and10 throughout when
both native working sets fit at512. This uses the actual process selector,
not the isolated unit-test injection path.

Full native EN/e5-small1,002,235-row and JA/ruri1,001,508-row D384 paired
fixtures/models/vectors: first32 queries/corpus, k100,1/8workers and
batches1/4/8/16,256 complete ordered top100 comparisons/process, capacities
0/131072:1024 checks total across64 distinct queries. All match packed
exhaustive truth AND the blocking parent's saved fingerprints. SIX warm
full-HIGH walks over47,726/47,691 native Bitmap prefixes allocate0 WALKING
calls at131072 TOTAL/process, including after pin diagnostics; disabled reuse
still allocates2/prefix. Openings21 are counted separately. Every1024-word
mask is checked. LOW, setup, whole-query and whole-process allocations are
not called0. No old timing/RSS figures transfer to this revision.

All five standalone consumers (including the new provider executable) pass
fmt, workspace all-target/all-feature Clippy with warnings denied, workspace
tests and release builds; the provider also builds its separate count feature.
The private core has specific rustfmt,32 segment tests and all-target/all-
feature Clippy, not an upstream full-gate verdict. A separate warmup consumer
below passes the same standalone checks. Functional probe assertions supply
native comparisons; production test count remains the prior unchanged241.

**Prepared System timing frame, currently ZERO measured cells.** Same frozen
provider Rust as the previous accepted study; exact worker-core assignment,
4096 native Bitmap chunks/32 MiB,16 checked passes/cell, main/worker wall and
ThreadCPUTime, six samples/arm in both orders, launch+fixture reversal,
identical-local controls. New source selection includes direct blockingV3 vs
nonblockingV4 eight-worker tiny pairs plus localV2 vsV4 all three modes at1/8
workers:22 planned groups. Fresh fsynced left/right images, strict corrected
open-epoch/WAL audit from the prior study (not whole-directory byte immutability).
Separate0/1-calibrated smoke confirms all three backends: off/tiny8192
walking calls, fit0; openings separate. These count/functional times are NOT
latency evidence.

Driver/probe records: `progressive-nonblocking-provider-ab-20261025/`.
INITIAL timing preflight fails at64% host idle,0/8 selected cores quiet,
core16 idle26.1%, I/O15032 blocks/s: no measurement children/cells. A later
canonical sample after the warmup study is still68%idle,0/8 quiet, I/O153144
blocks/s (also above the disk limit). The user is not asked to approve weaker
thresholds; no failed fragments or busy-host clock values are promoted.
The22-case runner and SAME System binaries remain ready for a fresh quiet
attempt; preserve this failed frame separately.

**Fitting-cache admission warmup, ALLOCATION ONLY.** While timing is held,
a separate standalone consumer skips both serial payload-prefill walks in
unprimed mode. Metadata initialization at open remains; the first wave also
populates CRC verification tracking. Compare primed mode's two full serial
payload walks, then16 waves of fresh1/8-worker complete range walks. Total
entry budget8192 (=2*4096 for this fixture, NOT a default). Exact CPU19 or the
same8 X925 CPUs, every1024-word mask checked,0/1 allocator calibration. Two
opposite mode/worker schedules,8 fresh processes. Whole-wave counts INCLUDE
thread/barrier, /proc/status, JSON and cursor work, not isolated payload
owners. All clock fields are explicitly unqualified; foreign load/scheduling
can affect admission opportunities and these counts are not a deterministic
count gate or fairness/convergence proof.

Observed whole-wave allocation sequences:

|Mode |Observed calls |
|---|---|
|8-worker primed, both launches |403 at every wave |
|8-worker unprimed, first |14896,4122,2323,1286,657,419,403, then403 |
|8-worker unprimed, reverse |16022,5655,3026,1497,742,456,405,403, then403 |
|1-worker primed, both |62 at every wave |
|1-worker unprimed, both |9529,62, then62 |

Thus these8-worker observations reach the primed allocation baseline at wave7
and8;1-worker reaches it at wave2. This does NOT promise all schedules or
latency warmup. There are524,288 wave chunk checks plus32,768 primed-startup
chunk checks, all exact (4096 distinct prefixes repeated). Construction,
frozen input/source/artifact identities and sequences are in run-warmup.py,
WARMUP_SOURCE_STATE, WARMUP_RESULTS and WARMUP_CHECKS. No production cache
policy threshold is derived from this16-wave observation window.

**Review status.** Patch `nonblocking-owner-cache.patch`, SHA256
`7df758a948def71357cd0607c91aae15786f0fe5698258dc0d36a7e91c224d11`,
changes only segment.rs plus the same checked stack-trailer db/store.rs
helper versus clean C5. READ-ONLY apply check succeeds on the clean base.
Frozen sources/locks/models/vectors/artifacts verify, all consumer/scorer Rust
matches the parent and all92 root gate inputs remain unchanged. No actual
upstream mutation/gate, root pin movement or production integration verdict.
Do not infer the previous blocking coordinator's measured5x penalty is now
quantitatively removed without a matched System retake. Next: qualify that
retake, specifically single-worker miss overhead,8-worker contention, warm
hits and disabled mode; then representative writer/metrics/memory behavior
and upstream ownership/capacity review/own full gates before integration.

## 2026-10-25 -- Nonblocking cache survives concurrent dirty checkpoints and metrics; retake held

**Timing retry remains unqualified.** Fresh frozen-artifact copy
`.agents-workspace/tmp/progressive-nonblocking-provider-retake-20261025/`
uses the SAME localV2/blockingV3/nonblockingV4 System binaries, caller and
22-group plan described above. Initial canonical wait fails after53 seconds:
61% host idle,1/8 selected X925 cores quiet, core15 idle26%, I/O0 blocks/s.
No measurement children or timed cells launch. A later pre-stress sample
also fails63% idle,0/8 cores quiet and396144 blocks/s. After the functional
work below finishes, another sample fails82% idle,4/8 cores quiet, core16
idle39.8%, I/O0. Preserve this fresh failure separately from the prior failed
AB frame; no fragments, smoke clocks or allocation sequences substitute for
qualified throughput. PREFLIGHT.json, driver.log, PROVENANCE.json and
PREFLIGHT_VERDICT.json preserve the attempt. The previously measured blocking
coordinator regression is still NOT quantitatively cleared by nonblocking
admission.

**Correction in place.** The first wording of this entry said that fresh
post-checkpoint streams necessarily reached disk. That was never established:
the checkpoint's live snapshots pin older roots, so a durable memtable overlay
can survive. The original `progressive-nonblocking-writer-stress-20261025/`
source,12-process results and hashes remain frozen as concurrency/escaped-view
conformance only. Its count is not pooled into the corrected frame below.

**New safety coverage while timing is held.** Corrected standalone consumer
`.agents-workspace/tmp/progressive-nonblocking-writer-disk-stress-20261025/`
links the SAME frozen nonblocking backend. No backend/scorer/production source
change. The caller creates a fresh one-shard Db with8 keys x32 native Bitmap
prefixes (256 chunks,2 MiB payload per generation). Whole1024-word masks use
an epoch/key/prefix-derived64-bit pattern; cardinalities are derived from its
popcount, and the read checks every word and ordered prefix, not just counts.
All dependency package identities/checksums/dependency records match the
frozen provider lock for the packages this consumer uses.

Eight reader threads initially read persisted chunks and each retain2 real
Containers. They drop ALL initial snapshots/streams before the writer proceeds;
live_readers()==0 and pinned_extents()==16 distinguish bare Buffer ownership
from a reader-version floor. Twelve rounds atomically replace all keys. At each
round a barrier first admits8 current snapshots, then releases their scans
and a dirty checkpoint/prune attempt together. Scheduling need not overlap
individual read instructions with the checkpoint body. After that checkpoint
AND all current reader slots drain, the writer commits a separate marker and
performs a SECOND dirty checkpoint with no readers. This evicts the durable
overlay under the new floor. Only then release the fresh streams, which assert
Paged backing before checking every current bitmap. No further write occurs
until these scans finish. The16 original Containers are checked after BOTH
scans, and remain extent-pinned. A separate thread repeatedly exercises
pinned_extents, deferred_bytes and live_readers during the scenario. The
metrics are not asserted stable while other threads change them; assertions
about reader/pin counts occur at quiescent barriers.

After all readers return, their old Containers survive dropping the producing
Db, reopening, and4 MORE dirty replacement/checkpoints. Drop those Containers,
assert0 pins, close, reopen AGAIN and check every latest persisted bitmap.
This is concurrent read/checkpoint/diagnostic and reopen conformance, NOT a
proof that a particular held physical extent was handed to the allocator for
reuse. The existing calibrated guard/reclamation tests remain the evidence
for that stronger boundary. A120-second process watchdog catches a deadlock;
it is not a performance budget.

Run disabled0, tiny2 and moderate512 TOTAL/process entry capacities, each with
slab evacuation0/2; repeat all6 combinations in reverse launch order using
fresh directories/PIDs. These are test parameters, not deployment thresholds;
512 is not claimed to fit every historical generation. All12 processes pass:
88,704 full-word chunk checks over repeated256 key/prefix positions,144 dirty
concurrent checkpoint rounds,144 additional post-reader dirty checkpoints and
48 post-reopen dirty rounds. Each process
has16 retained original Containers; all final pins/readers are0. No forced
reader eviction, ignored error or raised allocation budget. Diagnostic sweeps
make progress in every process, but their counts are NOT a throughput/latency
result. The standalone checker also rejects a one-word two-bit corruption
that preserves cardinality (the assertion is caught by its unit test).

**Validation and scope.** This standalone consumer passes cargo fmt --check,
workspace all-target/all-feature Clippy with warnings denied, workspace tests
(1 checker test) and release build under explicit Rust1.98 (rustc1.98.1).
BUILD_CHECKS, SOURCE_STATE, RESULTS, CHECKS and raw process stdout/stderr
record construction and frozen identities. All parent source/artifact hashes
and all92 root Rust/manifest/pin inputs still match their earlier gate frame;
the clean C5 archive remains clean. Retain that unchanged production241-test
verdict; no new root gate or actual-upstream gate is claimed. No actual
upstream edits, pin movement, new unsafe block, allocation-policy change or
shipping integration. Concurrent writer/metrics COST, opening cost, memory
and the matched nonblocking throughput retake remain open, followed by
upstream ownership/capacity review and its own gates before any adoption.

## 2026-10-25 -- Nonblocking matched retake reaches all22 groups; none qualifies

Continue the frozen localV2/blockingV3/nonblockingV4 provider experiment.
No source, binary, backend patch, scorer, stored format, capacity, selected
worker cores or qualification threshold changes. One pre-run sample passes
94% host idle, I/O0, all8 selected X925 cores quiet (minimum98%). A fresh
fsynced fixture copy in `progressive-nonblocking-provider-quiet-20261025/`
nevertheless fails its FINAL initial wait:89% host idle,7/8 selected cores
quiet, core6 idle20%, I/O4032 blocks/s,53seconds waited. No timing children.
Both alternative homogeneous8-core sets sampled afterward also fail; no
new core assignment or recompiled caller is used.

A separate fresh frame,
`.agents-workspace/tmp/progressive-nonblocking-provider-wait-20261025/`,
allows600seconds for INITIAL quiet waiting instead of40; edge thresholds
and the22-case plan remain identical. Its initial sample passes after2seconds
(88% idle, I/O0,8/8 cores quiet, minimum92%). The full runner then finishes,
but ALL22 groups fail BOTH whole attempts:44 excluded attempts,0 qualified
groups. Only2 timed cells execute; their enclosing attempts fail, so neither
clock is evidence of relative throughput. The other attempts generally fail
the pre-cell edge immediately after untimed warmup. Many rejected edges have
host-average idle87-89% and disk below threshold while a selected core fails;
this is why host-average idle alone cannot qualify the comparison. No partial
pair is pooled, no failed cell promoted, and no old revision's timing copied.

All44 fresh backend processes start and verify their fixture. Raw event audit
counts44 ready events (two4096-prefix startup walks each),44 warm4096-prefix
walks and2 timed65536-prefix cells:671,744 COMPLETE1024-word mask checks over
4096 distinct fixture prefixes, repeated. These are provider conformance
checks, not distinct vectors/queries, top-k comparisons or a latency result.
Each completed timed cell releases all extent pins. COUNT_SMOKE_RESULTS stays
separate from the System-allocator timing frame.

The strict input audit passes after all processes exit. Each of the2 fixture
directories is opened22 times: LOCK epoch2->24 and exactly22 added EpochFence
records, term0/CV0, valid CRC/contiguous LSN, unchanged original WAL prefix.
All shard/manifest bytes and the filename set stay unchanged. Open-time
housekeeping occurs before READY/timers; no logical WAL record is exempted.
All frozen source, lock and artifact hashes and all92 production gate inputs
verify again. RESULTS, ANALYSIS, RAW_CONFORMANCE_CHECKS, ACCEPTANCE_AUDIT,
CHECKS and raw stdout/stderr retain the failed frame and exact construction.

**Conclusion/next step.** The nonblocking prototype's measured throughput
remains UNKNOWN. Its previously passed32 structural tests,1024 native top100
comparisons and corrected concurrent checkpoint/reopen conformance are not
substitutes for clocks. The blocking version's measured regression is not
quantitatively cleared. A sustained quiet window is needed for the same
matched provider study, followed by current-source query/writer/metrics/memory
measurements and upstream ownership review/own gates. Avoid repeating builds
or a source revision simply to fill these excluded cells. No production or
actual-upstream source edit/gate, pin change or adoption verdict. This turn
runs research executables and documentation checks only; retain the unchanged
pinned-source241-test production verdict rather than claim a new root gate.

## 2026-10-25 -- Qualified nonblocking admission recovers contended throughput; serial miss cost remains

**Construction/source.** New frozen-artifact frame
`.agents-workspace/tmp/progressive-nonblocking-provider-settled-20261025/`
retains the SAME localV2, blockingV3 and nonblockingV4 System binaries/caller,
4096 native Bitmap prefixes/32 MiB payload, one key/shard, shared Snapshot,
16 complete checked passes/cell, exact1/8-worker assignment and capacity modes
from the prior studies. No backend/scorer/format/API/pin change. Three
consecutive canonical initial samples pass99% host idle, all8 selected X925
cores quiet, minimum97-98%, I/O0/0/2712 blocks/s; the runner's own final sample
also passes. Every accepted cell still passes CPU/disk/all-selected-core checks
at BOTH edges. Main timing excludes spawn/affinity and includes start/finish
barriers; held range cursor per pass, not a new cursor per prefix. All times
below are CHECKED PROVIDER ms/pass over32 MiB, NOT vector-query, served or
storage-cold latency. Tiny mode is128 aggregate entries versus2 per64 local
stripes; fitting mode8192 entries, disabled0. No deployment default inferred.

The22 planned groups finish,9 qualify and28 WHOLE attempts are excluded.
Six complete samples/arm/group (three each timed order) are retained only when
all12 cells qualify. Launch direction ALSO swaps fixture assignment as one
combined reversal factor. The frame has44 ready,181 warm and158 timed events,
including rejected attempts:11,456,512 repeated full1024-word chunk checks.
These are4096 distinct fixture prefixes, not millions of distinct queries.
Do not pool rejected fragments or interpret them as qualified performance.

Accepted medians, rounded ms/pass; forward/reverse are separate launch groups:

|Workers/mode/comparison |Launch |Left |Right |Right/left |
|---|---|---:|---:|---:|
|8 tiny, blocking -> nonblocking |blocking first |5.2945 |1.1662 |0.2203 |
|8 tiny, blocking -> nonblocking |nonblocking first |5.2848 |1.1580 |0.2191 |
|8 tiny, local -> nonblocking |local first |1.1641 |1.1809 |1.0145 |
|8 tiny, local -> nonblocking |nonblocking first |1.1803 |1.1913 |1.0093 |
|8 disabled, local -> nonblocking |local first |1.0490 |1.0285 |0.9805 |
|8 disabled, local -> nonblocking |nonblocking first |1.0505 |1.0276 |0.9782 |
|8 tiny, identical local -> local |left first |1.1695 |1.1906 |1.0181 |
|8 fitting, identical local -> local |left first |0.7771 |0.8395 |1.0803 |
|1 tiny, local -> nonblocking |local first |1.9928 |2.2662 |1.1372 |

The direct contended comparison gives4.54-4.56x higher throughput with
nonblocking admission. Qualified sample ranges: blocking5.2554-5.3536 and
5.2477-5.3519; nonblocking1.1583-1.1976 and1.1549-1.1775. Voluntary context
switches/16-pass cell fall42369->51.5 and43016->58.5 (medians). Critical-worker
loop wall falls5.2817->1.1476 and5.2695->1.1426 ms/pass; summed worker CPU
falls24.1794->8.8899 and23.6689->8.8454 CPU-ms/pass. This is not merely timer,
spawn or result-collection overhead. Switch counts include barrier activity;
no claim that each switch identifies a particular mutex.

Against localV2, tiny eight-worker differences are+0.9-1.45%, inside the ONE
available tiny identical-binary control's1.8% difference. This is evidence of
recovered baseline throughput in this window, not a formal equivalence bound.
Reverse tiny AA is HELD. Both actual fitting-cache comparisons and their
reverse AA are HELD; do not claim fitting-cache improvement. Its one healthy
identical-code control differs8%, a warning against attributing small hot-cache
changes. Disabled eight-worker cases are close; no claimed2% source speedup
without a matched disabled AA. Single-worker fitting/disabled cases and tiny
reverse/AA also fail this frame. Earlier live progress messages described the
reverse single-worker samples and reverse tiny AA too strongly: their FINAL
whole attempts do not qualify. The table, not those provisional messages,
is the accepted evidence.

**Independent focused single-worker retake.**
`.agents-workspace/tmp/progressive-nonblocking-single-miss-20261025/`
keeps the SAME binaries/caller/cores/capacities and edge thresholds. Fresh
fsynced images, four explicit groups: tiny1-worker actual and identical-local
controls, both launch/fixture directions. The focused SOURCE_STATE description
prefix specifies4 groups; its inherited parent prose afterward still describes
the old22-case plan. The actual four-case schedule, process records and strict
four-open audit define this frame. FRAME_SCOPE.json states the correction
without changing the frozen source/state. No timing samples pool across frames.

Two groups qualify;4 whole attempts are excluded. Actual local-first is held
after disk activity rises as high as585792 blocks/s despite quiet CPUs.
Actual NONBLOCKING-first qualifies: local1.9914 (range1.9871-1.9943),
nonblocking2.2726 (2.2667-2.2767) ms/pass,14.12% slower. The qualified
identical-local left-first control is1.9847 vs1.9925,0.39% difference, with
overlapping ranges; its reverse remains held. Worker CPU medians1.9889 vs
2.2696 match the actual loop wall, voluntary-switch medians0 on both sides.
Thus this independent reversal supports the first frame's13.72% miss-cost
finding, while incomplete reverse controls remain explicit. Raw8 ready,35
warm and31 timed events give2,240,512 complete mask checks including rejected
attempts, not extra query/latency evidence.

**Input audit/validation.** Both strict audits pass: settled left/right LOCK
2->24 with exactly22 CRC/LSN-checked EpochFence additions each; focused2->6
with exactly4 each. Original WAL prefixes, all data/manifest bytes and filename
sets unchanged. No ignored logical WAL writes or broad WAL exemption. All
frozen source/lock/artifact identities and92 production gate inputs verify.
No root Rust changes/builds/tests during timing; retain the earlier unchanged
pinned-source241-test gate, not a new root/upstream verdict. Documentation
self-contained/slug/layout/whitespace checks pass. No actual upstream mutation,
new unsafe block, capacity policy adoption or pin movement.

**Decision/next experiment.** The blocking admission regression is NOW
quantitatively removed for this qualified contended provider workload; the
nonblocking prototype still has~14% serial miss overhead. Do not call all
modes faster or transfer these clocks to native queries/RSS. Source review:
localV2 takes the target stripe once; an uncontended enabled miss inV4 takes
it for the initial lookup, again after try-coordination, then again for final
admission. This is an actionable source difference, NOT a measured split of
that14%. Next private experiment: try the coordinator nonblockingly while
holding the initial stripe; bypass immediately under that same stripe if
busy, handle shorter-owner/no-eviction admission there, and release it before
any cross-stripe victim locking. Never wait on the coordinator with a stripe
held, never hold two stripes, retain exact FIFO/entry limits, cached-short/
long-view guard sharing and live weak-pin publication. This is a proposed
next revision, not implemented or proven byV4's tests/timings. It needs all
lifetime/cap/progress/poison, allocation, real two-Db and native oracles plus a
new matched timing frame. Upstream owns storage policy and its own gates.

## 2026-10-25 -- Single-stripe admission prototype preserves bounds and guards; timing pending

Implement the proposed V5 optimization in a NEW private copy:
`.agents-workspace/tmp/progressive-singlelock-owner-cache-20261025/`.
ParentV4, all older artifacts and actual upstream remain untouched. This
changes only the private owner-admission path and its tests/docs; consumer
and archived haiiie/scorer Rust are BYTE-IDENTICAL toV4. No public API,
production Rust, stored format, source pin or new unsafe site.

**Locking argument.** Keep the initial target stripe through a NONBLOCKING
try-lock of the coordinator. A busy coordinator returns an uncached Buffer
with the SAME existing guard/weak registration under that stripe; no release,
relock or repeat lookup is needed. A successful longer-owner replacement or
admission with free budget also completes under that initial stripe. When
capacity requires eviction, release the target BEFORE any victim lock, evict
under the coordinator one stripe at a time, then reacquire only the target.
The coordinator excludes other admissions while the target is released;
other readers may bypass, and final new_owner upgrades their latest weak pin.

This deliberately changes the old structural order: a stripe may now be held
while TRYING the coordinator, but NEVER while WAITING for it. If the current
coordinator owner waits on this stripe, try_lock fails and the stripe holder
bypasses/returns; there is no reverse wait edge. Blocking cross-stripe waits
remain coordinator -> ONE stripe. Never hold two stripes. Preserve poisoned-
coordinator failure, disabled/hit fast paths, FIFO/aggregate-entry limits,
cached-short/escaped-long shared guards and registration before publication.
Admission is nonblocking; stripe/allocator/data work can still wait. No byte,
RSS, required-live-pin or dead-uncached-weak-registry bound is claimed.

**Structural proof, not a clock result.** A TEST-ONLY counter surrounds actual
target-stripe acquisitions; its field and atomic increments do not exist in
normal/count/timing library builds. New test asserts1 acquisition for spare-
budget miss, hit, longer-owner replacement, busy bypass and disabled reuse;
2 for full-budget eviction. Both victim/target cells deliberately map to the
SAME stripe, exercising release-before-victim-lock. Retain all32 prior tests,
including23,958 length/drop/capacity inner cases; all33 pass. A calibrated fault
restoresV4's actual old function with equivalent test-only counters: the new
assertion fails at3 versus1 for the first spare-budget miss. This does not
prove every part of the measured~14% miss penalty was stripe acquisition.

All8 deliberate faults fail assertions (exit101), then the source restores
BYTE-FOR-BYTE: omit evicted pin, overfill by1, coordinate hits, use per-file
runtime budget, block on coordinator, omit bypass pin, detach longer bypass
from cached-short guard, restore the three-target-lock path. Final33 segment
tests and private all-target/all-feature core Clippy pass again. No existing
oracle loosened or allocation budget raised.

**Consumers.** All5 standalone workspaces pass fmt, workspace all-target/all-
feature Clippy with warnings denied, workspace tests and release builds;
provider also builds its separate count feature. The19 copied MVCC tests and
16 byte-identical scoring/allocation oracles pass again at TOTAL capacities2
and131072; the unchanged tiled width guard passes at0/131072. Six normal-
library two-Db runs (opposite0/192/512 schedules) retain the parent's counts:
192 A-warm10 -> A-after-B272 -> A-rewarm10, and512 A-warm/after-B/rewarm10.
This tests the actual runtime shared selector, not only injected unit budgets.

Native EN1,002,235 rows/JA1,001,508 rows, D384, first32 queries/corpus, k100,
1/8workers and batches1/4/8/16:1024 complete ordered top100 comparisons match
packed truth and parent fingerprints across64 distinct queries. Six warm
full-HIGH walks over47,726/47,691 prefixes allocate0 at TOTAL131072, including
after diagnostics; disabled reuse still2 calls/prefix. Every1024-word mask
checked, lane openings21 counted separately. No LOW/whole-query zero claim.

The corrected concurrent writer/diagnostic/reopen caller is also BYTE-IDENTICAL
toV4, newly linked in `progressive-singlelock-writer-disk-stress-20261025/`.
All12 fresh-process cases pass:8 readers,16 escaped original disk Containers,
144 dirty concurrent snapshot/checkpoint rounds,144 additional dirty checkpoints
AFTER reader roots drain,48 dirty rounds after producer Db drop/reopen.
Fresh post-reader streams assert Paged backing after the second checkpoint;
final reopen checks latest durable values.88,704 complete bitmap checks,
0 pins/readers after release. Total caps0/2/512 and evacuation0/2, opposite
schedules. It does not force reuse of a particular held physical extent or
measure writer/diagnostic cost. Its standalone fmt/Clippy/test/build pass.

**Allocation-smoke construction correction.** The first attempted tiny-provider
smoke actually begins with DISABLED mode and issues count immediately after
READY. READY's pinned_extents diagnostic sweeps dead weak-map entries. Thus
first walking count is8772, then8192/8192, versus the asserted WARM8192. Keep
that failed smoke in COUNT_SMOKE_INITIAL_FAILURE. Reproduce the EXACT command
sequence with the frozenV4 count binary: ALSO8772,8192,8192. This is metadata
repopulation after the diagnostic, not a newV5 allocation regression or
storage-cold read. POST_DIAGNOSTIC_COUNTS preserves both raw sequences.

For the SAME warm construction the timing runner actually uses, explicitly
send warm before three count commands. V5 off/tiny counts are8192 each, fit
8192-total entry mode0 each; openings267/99/13 separate, calibration0/1. No
budget increased or first count silently dropped. Warmup and post-diagnostic
counts have different constructions and remain separate records.

**Review/next.** Patch `singlelock-owner-cache.patch`, SHA256
`5c054ca87ba605a7630d9ea5c50e4e23b7a773cb5c334b1e3df601cbfab1cafd`,
changes segment.rs plus the parent's checked stack-trailer db/store.rs versus
clean C5. Read-only apply check passes. All frozen source/lock/artifact/input
hashes verify;92 root gate inputs/pin unchanged. Retain the earlier unchanged
production241-test verdict, not a new root/actual-upstream gate. PRE_TIMING_CHECKS,
SABOTAGE, NATIVE_COUNT/SHARED/REPEATED/WIDTH/STANDALONE results and raw logs carry
construction. No V4 timing/RSS transferred toV5.

The System-allocator timing frame is prepared in
`progressive-singlelock-provider-ab-20261025/`:10 groups, V4/V5 tiny1/8-worker
comparisons in both launch/fixture directions, localV2/V5 serial comparisons,
identical-local serial and identicalV4 parallel controls. SAME frozen caller,
selected8 X925 cores and every-cell host/disk/per-core checks; six samples/arm,
whole attempts only. Fresh fsynced images and strict10-open epoch/WAL audit.
Currently waiting for INITIAL quiet (up to600seconds); no V5 clocks qualified.
Next qualify its miss-cost/parallel behavior, then representative native query,
writer/metrics/memory behavior and upstream policy/ownership review/own gates.
The prototype is experimental and is not a shipping change.

## 2026-10-25 -- Single-stripe prototype timing attempted; all10 groups held

The prepared `progressive-singlelock-provider-ab-20261025/` runner completes.
Initial quiet allowance600seconds; it passes after461.1seconds at94% host
idle, I/O0, all8 selected X925 cores quiet, minimum97%. No builds/tests run
during the subsequent latency study. Same System binaries/caller, ten planned
tiny-cache groups, strict both-edge host/disk/selected-core checks and whole
attempt rejection as recorded in the preceding entry.

ALL10 groups fail both attempts:0 qualified groups,20 excluded whole attempts.
20 ready,21 warm and1 timed event give315,392 COMPLETE1024-word bitmap checks
over repeated4096 fixture prefixes. The lone timed event belongs to the local
baseline, notV5, and its enclosing attempt is rejected. NoV5 speedup, recovered
serial penalty or parallel equivalence is established; neither allocation
counts nor target-lock counts substitute for this missing clock evidence.
Keep the recorded V4~14% miss penalty scoped toV4. All masks/pass counts and
completed pin-release assertions pass, but these are provider conformance,
not distinct-query or native-ranking comparisons.

Strict input audit accepts both directories: exactly10 Db opens each,
LOCK2->12,10 new EpochFence records per WAL with validCRC/contiguousLSN,
term0/CV0 and original prefix unchanged. Every shard/manifest byte and filename
set remains unchanged. No blanket WAL exemption. Frozen source/lock/artifact
hashes and92 production gate inputs verify again. Original raw logs, RESULTS,
ANALYSIS, RAW_CONFORMANCE_CHECKS, ACCEPTANCE_AUDIT and FINAL_VERIFICATION keep
the whole held frame. No partial samples or older-source clocks pooled.

The new source is implemented and privately checked (33 segment tests,8 caught
faults, unchanged MVCC/allocation/scoring consumers,1024 native orderedtop100
checks and the corrected12-process concurrent checkpoint/reopen probe), but
its performance remains UNKNOWN. The next action is a fresh quiet matched
retake using THESE frozen artifacts; no rebuild or broader test repetition
is needed absent a source change/failure. Representative native-query and
writer/metrics/memory costs and upstream capacity/API review/own gates still
follow. No production or actual-upstream edits/gates/pin movement. The earlier
unchanged production241-test verdict is retained, not rerun. Documentation
self-contained/slug/layout/whitespace checks pass.

## 2026-10-25 -- Single-stripe retake qualifies one serial pair; controls held

Fresh frame `progressive-singlelock-provider-retake-20261025/` uses the SAME
frozen V2/V4/V5 System/count binaries and compiled caller Rust as the preceding
10-group attempt. Fresh fsynced fixture images; same tiny entry capacities,
1/8-worker assignments, both timed orders, launch+fixture reversal and strict
both-edge CPU/disk/all8 selected X925 gates. No rebuild, source or pin change,
no old timing samples pooled. Three consecutive preflights pass98-99% host
idle, minimum97.5% selected-core idle, disk316/0/144 blocks/s; the runner's own
final initial sample also passes (99%, minimum98%, I/O4).

Only1/10 groups qualifies;18 whole failed attempts are excluded. Accepted:
ONE-worker, tiny128-total-entry cache, newV5 launched first versus parentV4,
six samples/arm (three each timed order). Values are CHECKED PROVIDER
ms/pass over4096 native Bitmap prefixes/32 MiB,16 passes/cell, not vector
query, served or storage-cold latency:

|Surface |V4 |V5 |
|---|---:|---:|
|Caller median ms/pass |2.28174 |2.23687 |
|Range ms/pass |2.27150-2.29401 |2.23332-2.24902 |
|Critical worker median ms/pass |2.28034 |2.23573 |
|Worker CPU median ms/pass |2.27769 |2.23477 |
|Voluntary switches per cell, median |0 |0 |

Observed median latency is1.97% lower in this pair. This is NOT an established
source speedup: reverse actual, same-binary serial/parallel controls, direct
V2 comparisons and both parallel V4/V5 groups ALL remain held. Sample ranges
do not turn six repetitions in one process into independent launch evidence.
No earlier frame's AA spread is borrowed as this frame's noise floor. Do not
subtract this2% from V4's separately measured14% penalty or claim V5 removes
that penalty, preserves parallel throughput, or improves native query time.
The clock difference is small enough that controls are load-bearing.

After this accepted window, core17 is observed fully busy during several
rejected gates (host-average idle94% still passes); later an alternative
fixed8-X925 set [6,7,8,9,15,16,18,19] is checked before any caller rebuild.
It ALSO fails: host idle19%,0/8 cores quiet, I/O0. No alternative assignment,
weaker threshold or new executable is used. ALTERNATIVE_AFFINITY_CHECK keeps
that diagnostic. The original whole attempts remain excluded.

All actual process bitmap assertions pass, including rejected attempts;
RAW_CONFORMANCE_CHECKS records exact ready/warm/timed counts separately from
query correctness. Strict post-run input audit passes: ten opens each fixture,
LOCK2->12 and exactly10 CRC/LSN-checked EpochFence additions, term0/CV0,
original WAL prefix and every shard/manifest byte unchanged; no filename
changes or logical-WAL exemption. All frozen source/lock/artifact hashes and
92 root gate inputs verify again. RESULTS, ANALYSIS, raw transcripts,
ACCEPTANCE_AUDIT and FINAL_VERIFICATION preserve this PARTIAL frame.

**Next.** KeepV5 private. Complete a separate qualified reversal/control frame
before attributing its small observed difference; use the SAME frozen binaries
unless a concrete source concern requires a change. No more redesign or broader
safety repetition is justified merely by this noisy result. The33 segment
checks,8 calibrated faults,1024 native orderedtop100 comparisons and corrected
concurrent checkpoint/reopen evidence remain scoped to the unchangedV5 source.
No production/actual-upstream edits/gates or pin movement. Retain the unchanged
241-test production verdict; this is executable research plus documentation,
not a new root gate. Documentation self-contained/slug/layout/whitespace checks
pass. V5 performance, native query/writer/metrics/memory costs and upstream
capacity/API/gate decisions remain open.

## 2026-10-25 -- Identify host contention before repeating serial controls

First focused frame `progressive-singlelock-serial-controls-20261025/`
keeps the SAME frozenV4/V5 binaries/caller/cap128/CPU19, brackets both actual
launch/fixture directions with identicalV4 controls, and checks the same8
selected X925 cores+host+disk at both edges. All4 groups fail BOTH attempts:
0 qualify,8 whole attempts excluded. First control begins with passing cells,
then a54772-block/s disk edge fails; the retry later fails a selected-core
edge. Never treat its partial control samples as an AA noise bound. Ready8,
warm19, timed13 events account for995,328 complete bitmap checks including
rejected attempts, not query comparisons. Strict4-open audit/hash checks pass.

Instead of immediately spending another whole run, perform6 read-only host
samples with per-process CPU-tick deltas around the canonical vmstat interval.
The later samples show host idle58-59%, selected minimum0%, multiple processes
named clean at about99-100% of ONE core each. The samples record stable/new
PIDs, start times and ended-process counts; exited processes cannot be
attributed, and last_cpu is not where an entire interval ran. This diagnoses
THOSE later intervals, not the earlier disk burst's exact cause.

Three observed processes survive long enough for executable symlink checks:
`/home/moriyoshi/src/yesno/.agents-workspace/tmp/canon-sabotage/clean`.
Other observed clean PIDs exit before executable checks; their executable
identity is not inferred from the name alone. HOST_CONTENTION_DIAGNOSIS and
CONTENDER_ANCESTRY/raw tool observations preserve the scope. No process is
stopped or message sent; no upstream source/gate run. Wait until all8 observed
PIDs disappear, then record absence in the retake provenance and recheck the
host. An alternative8-X925 set checked meanwhile also fails (59% host idle,
2/8 quiet); no binary rebuild or CPU assignment change is used. Both accepted
frames below still use the ORIGINAL selected set and CPU19 serial worker.

## 2026-10-25 -- Single-stripe admission has a modest serial gain; remaining gap measured directly

V5 source/patch remain unchanged at SHA256
`5c054ca87ba605a7630d9ea5c50e4e23b7a773cb5c334b1e3df601cbfab1cafd`.
Two NEW experiments complete after the host contention above clears, using
SAME frozen System binaries and caller, fresh fsynced left/right images,
4096 native Bitmap prefixes/32 MiB PAYLOAD per checked pass,16 passes/cell,
1-worker CPU19 or8 fixed X925 workers. Both-edge host>=85%, disk<20000blocks/s,
ALL8 selected-core>=85% and own-jiffy checks apply even to serial groups. Each
group has6 samples/arm (three each timed order). Launch reversal also swaps
fixture assignment as ONE combined factor. No samples/noise floor pool across
experiments or older failed runs. All clocks below are PROVIDER ms/pass,
including range-cursor planning, mask assertions and main barriers; thread
creation/affinity excluded. No native-query/served/cold/RSS inference.

**SerialV4/V5 with matched controls.**
`progressive-singlelock-serial-controls-retake-20261025/`: ALL4 groups qualify,
0 attempts excluded. IdenticalV4 controls bracket actual comparisons. Both
use128 TOTAL process-global cache entries, far smaller than4096 prefixes.

|Comparison |Launch |Left median (range) |Right median (range) |Right change |
|---|---|---|---|---:|
|IdenticalV4 -> V4 |left first |2.27926 (2.27441-2.28330) |2.28522 (2.28309-2.29291) |+0.261% |
|V4 -> V5 |V4 first |2.27890 (2.27009-2.28374) |2.23628 (2.23247-2.24310) |-1.870% |
|V4 -> V5 |V5 first |2.27337 (2.26815-2.28045) |2.23477 (2.22759-2.24729) |-1.698% |
|IdenticalV4 -> V4 |right first |2.27523 (2.26800-2.27996) |2.27332 (2.26757-2.27853) |-0.084% |

Both actual launch directions favorV5 beyond these matched identical-code
median differences. This supports a MODEST serial-miss gain for THIS build/
fixture; AA spreads are descriptive, not a confidence interval. Critical loop
medians track caller wall:2.27769->2.23511 and2.27209->2.23336; worker CPU
2.27565->2.23348 and2.26988->2.23115 CPU-ms/pass; voluntary-switch medians0.
No claim that this1.7-1.9% fixes the prior aggregate-vs-local gap.

**Separate parallel/baseline experiment.**
`progressive-singlelock-parallel-baseline-20261025/`: earlier failed sustained
preflight launches ZERO workers and remains in SUSTAINED_INITIAL. A bounded
wrapper requires3 consecutive canonical quiet samples before launching; its
successful SUSTAINED_RETRY, wrapper source and original failed preflight are
frozen alongside the driver. No edge threshold change. ALL8 groups then
qualify with0 whole attempts excluded:4 eight-workerV4/V5/AA groups, followed
by4 serial localV2/V5/AA groups. The families are separate comparisons, with
controls bracketing each; no source gain inferred by subtracting their clocks.

Eight-worker medians/ranges:

|Comparison |Launch |Left median (range) |Right median (range) |Right change |
|---|---|---|---|---:|
|IdenticalV4 -> V4 |left first |1.08082 (1.05783-1.09776) |1.11944 (1.08731-1.20274) |+3.573% |
|V4 -> V5 |V4 first |1.15506 (1.06599-1.18345) |1.22696 (1.21235-1.30003) |+6.225% |
|V4 -> V5 |V5 first |1.20074 (1.09583-1.22051) |1.13942 (1.12150-1.24415) |-5.106% |
|IdenticalV4 -> V4 |right first |1.09003 (1.06648-1.14682) |1.19760 (1.11469-1.22659) |+9.868% |

The actual direction flips with launch/fixture reversal while IDENTICAL code
already differs up to9.9%. Thus no repeatable parallel speedup/regression or
formal equivalence is established. Every cell is host-qualified, which is
necessary and NOT sufficient for attributing a small effect. Worker-loop/CPU
also vary (actual critical1.13702->1.19974 and1.17617->1.10198); this is not
only parent result-collection time. Do not invent a fixed AA correction,
borrow serial AA as a parallel noise floor, or diagnose the cause from these
few launch groups. These do not transferV4's older blocking-comparison ratio
toV5 or quantify native-query performance.

Direct one-worker local baseline:V2 uses2 owners/stripe x64 stripes (one-file
ceiling128);V5 uses128 TOTAL/process. Other format/query/guard rules identical.

|Comparison |Launch |Left median (range) |Right median (range) |Right change |
|---|---|---|---|---:|
|Identical localV2 -> V2 |left first |1.98648 (1.98059-1.99505) |1.98563 (1.97811-1.99180) |-0.043% |
|LocalV2 -> V5 |V2 first |1.98703 (1.98163-1.99157) |2.22723 (2.22519-2.22968) |+12.088% |
|LocalV2 -> V5 |V5 first |1.98906 (1.97676-1.99853) |2.22849 (2.21877-2.23533) |+12.037% |
|Identical localV2 -> V2 |right first |1.97571 (1.97168-1.98626) |1.98059 (1.97609-1.99510) |+0.247% |

The remaining~12% miss penalty is measured DIRECTLY, not computed by subtracting
percentages from older frames. Critical/CPU medians track wall, switch medians0.
This compares two complete cache policies; it does not attribute that12% only
to a coordinator, FIFO, victim stripe or a particular instruction. The scope
is intentionally a non-fitting cache, not hot fitting-owner hits or disabled
reuse. No production capacity/default derived from128.

**Conformance/input accounting.** Accepted serial frame:8 ready,48 warm,
48 timed events,3,407,872 full1024-word checks. Accepted parallel/baseline:
16 ready,96 warm,96 timed,6,815,744 checks. These repeat4096 fixture prefixes;
not that many unique vectors/queries. Every timed cell releases pins. Strict
input audits pass: serial4 opens/side,LOCK2->6,4 EpochFence additions;
parallel/baseline8 opens/side,LOCK2->10,8 additions. ValidCRC/contiguousLSN,
term0/CV0, unchanged original WAL prefixes, shard/manifest bytes and filename
sets. No logical-WAL exemption. All frozen source/lock/artifact hashes and92
root gate inputs verify. RAW_CONFORMANCE_CHECKS, ANALYSIS, ACCEPTANCE_AUDIT,
FINAL_VERIFICATION and the source's QUALIFIED_TIMING_LINKS preserve the frames.
No source rebuild, root/actual-upstream gate, pin change or private-fork
shipping this turn. Retain the unchanged241-test root verdict; V5's earlier33
segment tests/8 faults/1024 native top100 and checkpoint checks still match
THIS exact source. Documentation structural/whitespace checks pass.

**Decision/next.** The target-lock change has measured modest serial value,
while aggregate admission still costs~12% on the tiny-cache serial workload.
KeepV5 experimental; do not report it as a broad engine speedup or a parallel
optimization. The next useful qualification is an END-TO-END NATIVE-query A/B
with representative fitting capacities, since the current changes affect
misses and production-like scans may mostly hit. Attribute remaining admission/
eviction costs only if that application frame justifies more work. Native
writer/metrics/memory and upstream ownership/capacity/API review/own gates
remain open. A quiet gate and exact results do not by themselves decide that
a private storage-policy fork should ship.


## 2026-10-25 - OOM report pauses native cache timing; guarded single-process memory qualification

The user reported an OOM kill after the native fitting-cache experiment's fixture
preparation. No native latency driver or timed cell had started. Preparation
completed, and no preparation worker was alive on inspection. This does NOT
identify what caused the incident. The user cgroup records10 descendant
`oom_kill` events since boot; this session scope records0. The available counters
have no victim/time attribution. `dmesg` is denied, the system journal is not
readable, and noninteractive sudo requires a password. Do not claim that the
cache, fixture copying, a compiler or another session caused the kill.
Evidence: `progressive-singlelock-native-20261025/OOM_INCIDENT.json` under the
scratch workspace. Current available memory is not evidence about the incident's
peak. The cgroup hierarchy is not writable and the user service bus refuses
connections, so hard cgroup memory containment was not established here.

A private `memory_guard.py` now supervises ONE owned child process group. It
sets kernel-enforced RLIMIT_AS/RLIMIT_DATA before exec, refuses low host
headroom before launch, and polls RSS/headroom/deadline, killing its own child
group on violation or guard failure. This is a qualification tool, not a change
to engine policy and not silently inserted into a latency frame. RLIMIT_DATA
does not bound file-backed mapped pages; polling is NOT a hard RSS bound and
cannot prevent every concurrent host OOM. Commands must not daemonize or create
other process sessions. Six small Python tests pass, including kernel refusal
of a256MiB anonymous allocation under a64MiB data limit, no launch on failed
headroom, and own-child RSS/deadline termination. Disabling the RSS check makes
the RSS integration test fail; restoring it passes all6. No production budget
was changed. Sources, healthy/fault/restored logs and hashes are retained in
`MEMORY_GUARD_CHECKS.json`.

One guarded native CANDIDATE V5 conformance process then ran, never two arms
concurrently: fitting131072 TOTAL owner entries, EN e5 D384/1,002,235 rows,
both packed/progressive stores held, startup32 queries at1/8 workers and
batch1/4/8/16, pinned CPU19, then `quit`. All256 complete ordered top100 checks
match the packed oracle. ZERO timed commands requested. Limits were80GiB
address space (64GiB logical Db mappings plus16GiB allowance),2GiB anonymous
data,4GiB sampled-RSS abort threshold,32GiB host reserve,50ms polling and180s
deadline. These are safety ceilings, not measured engine requirements or tuning
constants. Across144 samples, maximum sampled RSS was1,232,486,400 bytes
(1.148GiB), minimum available host memory88,125,202,432 bytes (82.073GiB).
The7.258s whole guarded run includes startup/conformance and is NOT query
latency. A50ms sample maximum is not a true peak. OOM counter remains10 at the
post-pilot check; this successful run neither reconstructs nor explains the
reported incident. Frame/limits/raw output: `NATIVE_MEMORY_PILOT_FRAME.json`,
`NATIVE_MEMORY_PILOT.json`, `memory-pilot.stdout` and stderr in the same scratch.

Post-pilot input audit verifies all400 fixture files, including192 WALs with
CRC/contiguous-LSN/original-prefix and exact EpochFence checks. Shard canonical
sparse logical images and other metadata match preparation. ONLY left/packed
and left/progressive gain one LOCK epoch and one fence per shard; right and
unused split stores gain zero opens. Future timing audits MUST include this
extra pilot open, rather than expecting the original pre-pilot baseline. All92
production gate source hashes still match the retained pinned-source241-test
verdict. No production Rust, pin or actual upstream edits/gates this turn.

Native A/B timing remains HELD. Next adapt it to sequential fresh-process arms
under explicit memory limits/headroom monitoring, with a memory qualification
for each arm and matching warmup/launch controls. Do not resume the earlier
concurrent two-process design or transfer this startup RSS sample into a
steady-state memory saving or native speedup claim. The prior provider findings
stand in their own frames; no new latency finding follows from this incident.


## 2026-10-26 - OOM attribution supplied by the user

The user clarified that the Oct25 OOM was induced by ANOTHER session, not
this experiment. This supersedes the unknown-attribution status in the
preceding incident account; it is user-supplied attribution, not a new kernel
log diagnosis by this session. The prior guard/pilot results and strict input
audit remain valid. Resume native-query cache qualification with sequential
processes and matching memory safeguards to limit our shared-host footprint.
No cache memory defect follows from the reported incident.


## 2026-10-26 - Sequential native owner-cache frame is exact and memory-qualified; timing entirely excluded

Following the user's clarification that another session induced the OOM, resume
qualification without treating that event as a cache defect. Research frame:
`progressive-singlelock-native-sequential-20261026/` in the scratch workspace;
no production or actual upstream source/pin edit. The three already-built,
formatted/Clippy-checked/tested native callers remain byte-identical Rust at the
caller/scorer level: cleanC5, aggregate try-admissionV4 and single-stripeV5.
The full pinned-source241-test gate is retained, not newly claimed from a
floating sibling checkout. Before/after all92 root gate source hashes and
1,025 frozen source/manifest/lock/artifact/input hashes match. Caller binaries
use Rust1.98.1, unchanged release settings and existing paired EN fixture/model.

**Construction.** Warm native EN e5 D384,1,002,235 rows,k100; both packed and
progressive stores stay open in EACH child. At startup the packed scorer
computes truth on32 queries and the progressive caller checks all ordered
(id,integer-score) top100 across1/8 workers and batch1/4/8/16:256 checks/launch.
Then one untimed first8-query progressive warm cell. Timing requests first8
sequential queries at1 worker,batch1. Six CONTIGUOUS samples were planned per
fresh arm launch, NOT six independent process launches. Only ONE native child
lives at a time; each arm fully exits before the next. Parent affinity is the
same8 X925 cores[6,7,9,15,16,17,18,19]; taskset pins the child and all its
startup workers to CPU19 before opening/preparing. Every measured cell verifies
all task affinities, full exact results, identical coarse/fine/prefix/fallback
work and fingerprints. Startup/query preparation/snapshots/oracle/warmup remain
outside query clocks. No Counting allocator or rebuild inside the run.

Two families:V4->V5 at131072 TOTAL cached-owner entries/process, and cleanC5
(no owner cache)->V5 at131072. These are ENTRY ceilings, not bytes/live pins/RSS.
The prior HIGH-only fitting-walk proof does not prove that both stores' combined
native working set always fits; there is no native hit/eviction census in this
frame. Each family schedules same-baseline AA, baseline-first AB, reversed AB,
reversed AA. First launched arm takes left fixture, second right, so reversal
also swaps assignments. At most2 WHOLE attempts/pair; no accepted partial-cell
pool. This differs from the older concurrent-process/per-stripe-cache frames;
none of their timings or AA floors transfer.

**Safeguards/conformance.** All three builds first pass independent guarded
startup+warm memory qualification, then13 timing-arm launches pass the same
conformance and warmup.16 processes total, all exit0; no memory-guard failure.
Same explicit bounds per arm:80GiB RLIMIT_AS,2GiB RLIMIT_DATA,4GiB RSS abort,
32GiB available host reserve,180s deadline;50ms RSS/headroom polling while
waiting for native replies, also around host edge samples. No hard cgroup/RSS
containment is claimed. The maximum across all sampled whole-process RSS is
1,240,846,336 bytes (1.156GiB), minimum sampled available host memory
123,116,044,288 bytes (114.661GiB). These include both stores, allocator state
and borrowed mapped file pages, are not cache-only memory or true extrema,
and say nothing new about the unrelated OOM's cause. The3 initial pilot maxima
are clean1.139GiB,V4 1.152GiB,V5 1.155GiB: single launches, not a measured
steady-state memory difference. Thirteen scratch tests cover guard refusal/
termination/anonymous allocation limits, sparse image fingerprints and workload
signature/exactness validation. No production allocation budget is raised.

**Timing decision.** Initial canonical quiet preflight passes after36s, but
NONE of8 groups qualifies. All16 whole attempts excluded:13 fail during their
first arm block,3 fail before launch. Across those16 failed edges, disk exceeds
the20,000blocks/s ceiling10 times, a selected CPU falls below85% idle9 times,
and host idle falls below85%5 times (overlapping categories). Failed-edge disk
ranges40..1,429,184blocks/s; some failures are CPU-only. No second arm block is
reached. All27 attempted timed cells still pass exactness, but incomplete pairs
cannot provide a latency comparison even when individual cells have quiet
edges. No speedup/regression/equivalence or AA correction follows. Preserve
all exclusions and stop at the planned retry bound; do not publish tentative
raw latency differences or call zero qualified groups a green performance run.

Total4,440 complete ordered top100 checks:16*256 startup,16*8 untimed warm,
27*8 attempted timed. These repeat32 distinct reference queries,8 timed. Final
strict audit verifies400 files/192 WALs, original WAL prefixes,CRC/LSN/fence
semantics, canonical sparse logical shard images and filename sets. Compared
with the original Oct25 baseline, left/packed and left/progressive each have17
opens (the earlier pilot1 plus this frame16); right and unused split stores0.
Exactly1,088 appended EpochFences and corresponding LOCK increments permitted,
no blanket WAL exemption. AFTER_AUDIT,ANALYSIS,FINAL_VERIFICATION and raw
per-launch JSON/stderr retain the construction. Documentation checks pass.

**Next.** Native cache timing remains unqualified for host-activity reasons,
not OOM, correctness or an allocation guard. Retake in an independent sustained
quiet window with the same thresholds, explicit warmup/launch controls and
sequential safeguards; do not combine this frame's incomplete blocks. The
prior qualified provider result (modest serialV4->V5 gain, tiny-cache penalty
versus localV2, parallel inconclusive) remains in its own frame. Production
integration/upstream handoff still requires native qualification and upstream
ownership/capacity/API review plus its own gate verdict.


## 2026-10-26 - Sustained-quiet native retake remains unqualified; post-run CPU interference identified

Independent scratch frame `progressive-singlelock-native-sustained-20261026/`.
Reuse the SAME three frozen caller binaries, native scoring sources, paired
EN fixture and32-query exactness oracle; no old latency samples, partial blocks
or AA floors imported. Before proceeding, verify all1,025 preceding frame
hashes and400 fixture files/192 WALs. Starting metadata counts come from that
frame's audited manifest (left packed/progressive17 opens each, others0),
whose SHA is checked. New source/manifest/artifact/input freeze covers1,028
files; all92 root gate source hashes remain unchanged. No production Rust,
actual upstream edits/gates, pin move or new public API.

The retake adds THREE consecutive canonical quiet samples before initial and
pair launches, with90s/30s bounded waits. A busy sample resets the streak.
This is extra launch screening, not a relaxed threshold: each timed cell still
requires host idle>=85%,disk<20,000blocks/s,every original selected X925 idle>=85%
and own jiffies<=4 at both edges. Six CONTIGUOUS samples/fresh arm block,
one native process at a time, both launch/fixture orders and identical-baseline
AA controls, max2 whole attempts/pair, as before.16 scratch tests pass,
including three sustained-screen tests (3 consecutive required, busy resets,
2 quiet at deadline refuses). A relative-path bug in the copied audit's
manifest reference was fixed before launch; failed log preserved, integration
audit then passes. No oracle/budget or source/scorer threshold changed.

Initial sustained preflight passes after8.01s, with3 quiet samples. All three
builds independently pass memory/startup/warm qualification. But ALL8 comparison
groups remain unqualified;16 whole attempts excluded:11 cannot sustain quiet
before launch,5 fail their first arm block. These11 failed preflight windows
plus5 block failures contain126 nonquiet samples:126 have a selected-core
failure,120 also host-CPU failure,19 also disk failure (overlapping categories,
SAMPLES not attempts). No second arm block reached. Thus no AA comparison,
native speedup/regression/equivalence or meaningful raw latency ratio follows.
An unchanged clean binary also has a large runtime shift in excluded raw
cells with identical work counters and CPU-time tracking wall time. This is
an unresolved repeatability observation, not a cache effect or proof that any
specific later-observed process caused it. No raw latency headline published.

Eight native launches total (3 pilots,5 timing arms), all exit0, no guard
failure.2,144 complete ordered top100 checks:8*256 startup across32 queries,
8*8 untimed warm,4*8 attempted timed. Only8 distinct queries timed. Same80GiB
virtual/2GiB anonymous data limits and4GiB RSS/32GiB available-memory abort
thresholds as the prior frame;50ms polled safeguards, not hard RSS containment.
Maximum sampled whole-process RSS1,240,944,640 bytes; minimum sampled available
host memory75,279,409,152 bytes. These are not true extrema or cache-only memory.
Final400-file/192-WAL audit passes: exactly1,600 added EpochFences versus the
original Oct25 baseline; left packed/progressive now25 opens each (previous17
plus8), right and unused split0. Canonical sparse logical shard images, all
non-open metadata and original WAL prefixes unchanged;CRC/LSN/LOCK/fence checks
retained. Source freeze verifies. ANALYSIS/AFTER_AUDIT/FINAL_VERIFICATION and
all raw per-process outputs preserve this failed frame.

**Current interference, separately measured AFTER all native children exit.**
Capture6 process snapshots around canonical vmstat calls (~2.024s/process
window). Per PID read `/proc/PID/stat`,io,comm and exe symlink; require matching
PID start time across endpoints to reject PID reuse. Store both raw endpoints
and per-process counter deltas. HZ=100; process CPU equivalents are delta
(utime+stime)/HZ/elapsed. Do NOT assign thread credit from last-run CPU, subtract
that credit from the gate, or align this~2s process window with vmstat's final
~1s I/O row as if they were identical. Probe inherits exec affinity, not the
native driver's8-core pin; the host mean alone fails in every interval.

Observed PID1583872 `next-varfuzz.test`, executable under
`/tmp/claude-1000/-home-moriyoshi-src-nyanjit/.../scratchpad/d/bin/`, uses7.49-7.67
CPU equivalents throughout the6 intervals. PID1584005, Go1.27.2's compile tool,
uses1.003-1.013. Host idle46-55% fails all6 samples. I/O4..15,740blocks/s is
BELOW the disk ceiling during this probe; visible processes do not identify
the earlier I/O bursts.346 permission-denied process reads/interval, and
processes exiting between snapshots, limit attribution. This identifies a
current CPU impediment, NOT the cause of every earlier failed edge, the
clean-binary runtime shift or the unrelated OOM. Both endpoints/deltas/exes
are in POST_RUN_IO_OBSERVATIONS.json. No external process stopped or message
sent to another session.

**Next.** Stop blind latency retries. Before another native retake, confirm
these foreign CPU workloads have ended AND obtain the same sustained quiet
screen. If the screen fails again, defer without cycling all comparison
cases. Keep cache integration/upstream API review held on the unqualified
native finding, not on OOM or exactness. The earlier independently qualified
provider findings are unchanged; no new broad engine performance claim.


## 2026-10-26 - Evening quiet screen rejects launches; split upstream review patches reproduce validated sources

Scratch `progressive-singlelock-native-evening-20261026/`. Checked the earlier
post-run interference PIDs against their recorded process identities:1583872
and1584005 are no longer present. This does not make the machine quiet. A fresh
screen on the SAME8 X925 cores requires3 consecutive canonical quiet samples
within60s. It returns false after62.081s/21 samples; only5 individual samples
pass, no quiet streak reaches3. All host-wide mean-idle readings are94%, yet
16 samples fail selected-core or disk criteria;6 exceed20,000blocks/s. No
benchmark process launches, no timing cells, no new fixture opens. Do not
reuse the former fuzzer attribution for these new observations. HOST_SCREEN
and PRIOR_WORKLOAD_STATUS preserve this independent window. No new latency or
memory/performance claim; no blind all-case retries on this host.

**Useful work while timing is held.** Read-only current-upstream review at
65995de2f7d363b3889a18535a707d263c985808 finds no owner-cache implementation.
The live upstream tree is dirty in unrelated paths and has not been gated by
this session. Extract ONLY the two relevant files from the immutable HEAD
object into our scratch; no edit, gate, commit or message in upstream. Those
files still accept the prototype. This is source applicability, not a verdict
about the new upstream tree/dependencies or its dirty working state.

Separate the existing combined proposal into two review stages WITHOUT writing
new runtime code:

1. `01-checked-eight-byte-trailer.patch` is a BYTE-IDENTICAL copy of the prior
   measured/tested trailer-only patch, SHA256
   8a52a5ee3fe26877230e2f2e3328439b44160f124e0bb9d009cee87a0d66e185.
   It adds the existing checked stack-array helper and replaces the8-byte
   extent-trailer Vec read. Key tags,CRC validation,payload ownership and stored
   format are unchanged. Earlier isolated allocation/timing evidence stays in
   its Oct22 frame; do not promote its allocation slope into a latency ratio.
2. `02-owner-reuse-after-trailer.patch` is a source diff from that EXACT prior
   trailer-only backend to the current validated V5 backend, SHA256
   4cf8ce31e3d5cc216fce0037911e3147e665ec3afe46d3d09e19a6d79ba4e8f2.
   It changes ONLY segment.rs; the db/store trailer change is wholly in01.
   This stage is tested in sequence on top of01. An owner-only variant without
   stage01 has NOT been independently compiled or measured; no isolated owner
   latency claim follows from splitting the artifacts.

In two distinct private git roots, replay01 then02 against clean pinnedC5 and
against the immutable current HEAD's two files. Verify bytes after EACH stage:
01 reconstructs the existing trailer-only source exactly,01+02 reconstructs
V5 exactly. Reverse02 then01 and compare original bytes again. Verify each git
toplevel is its own scratch directory, so a successful apply cannot be a
silently skipped subdirectory patch. Nothing is applied to actual upstream.
Across315 Rust/manifest/lock files, both trailer-only and combined backends
differ from cleanC5 in exactly the same2 paths; all remaining313 files match.
All1,028 frozen preceding-frame inputs and92 root gate inputs still verify.
PATCH_SPLIT and REVIEW_VERIFICATION retain stages,source hashes,HEAD and
working-tree provenance plus replay checks. This reuses existing exact-source
standalone verdicts; it is NOT a build/gate on65995de, a pin move or adoption.

**Ownership/capacity review boundaries, now explicit for the staged review.**
The cache stores Buffer ownership, not decoded answers,CRC/tag verdicts or
snapshot permissions. Registration/moves/eviction remain under ONE stripe;
required escaped guards survive eviction and longer owners share their guard.
Hits still take a stripe mutex; only enabled-miss coordinator admission is
try-only, so do not describe the proposal as lock-free. Entry capacity spans a
single linked core instance and bounds FIFO/cache entries, not bytes,RSS,live
pins or all independently loaded copies in one OS process. Private immutable
first-open environment configuration is a RESEARCH selector, not a proposed
public production API/default; test-only resizing is not runtime reconfiguration.
Dead-file weak FIFO descriptors can consume budget until later admissions, but
do not retain mapping/Buffer owners. Cached-owner diagnostics remain scans,
with representative-scale concurrent polling/writer costs still unqualified.

A mapping owner does not replace a Snapshot/reader floor or database-generation
contract. The existing Snapshot-backed haiiie lanes and native query lifetimes
remain required; cache reuse adds no promise for bare containers across database
replacement. This restates the established served ownership boundary, not a
new vulnerability finding. Upstream still must review publication/reuse and
choose its capacity/API policy. Latest global-V5 native timing remains entirely
unqualified. Prior local-V2 native gains and V4->V5 provider effects belong to
THEIR own revisions/frames and cannot justify shipping01+02 by substitution.
The prepared patches have not been sent or integrated. Documentation structural
and whitespace checks pass; production/pin/actual upstream unchanged.


## 2026-10-27 - Native retake yields two controls; paired redesign retains both edges but A/B remains held

Three INDEPENDENT research frames; no latency/control samples pooled. No
production Rust, stored format, scorer, pin or actual upstream edit/gate. All
92 root gate source hashes still match the retained pinned-source241-test
verdict. Existing frozen native caller binaries are reused without rebuild.

**Sequential retake.** `progressive-singlelock-native-retake-20261027/` copies
the preceding frozen harness and adds a bounded deferral: after two failed
sustained preflights, do not cycle the remaining cases.19 scratch tests pass,
including3 deferral cases. Same host85/disk20,000/all8 X925 idle85/own-jiffy4
checks, same CPU19 child pin,32 reference queries and first8 timed,1 worker,
batch1,k100; six contiguous samples/fresh arm block. All8 planned groups are
attempted. The DEFERRED flag fires on the LAST group; there are no unattempted
groups in this frame despite its generic deferred_remaining status label.

Two SAME-CODE controls qualify with6 samples/arm:V4/V4 medians25.44677 vs
25.39738ms/q (-0.194%), C5/C5 28.81385 vs29.37397 (+1.944%). The latter is a
process/fixture/control difference, NOT a cache regression. No actual A/B
pair qualifies.12 whole attempts excluded; do not use the controls' clocks or
AA drift as a floor for another frame.17 native launches exit0,4,848 complete
ordered top100 checks pass:17*256 startup,17*8 warm,45*8 attempted timed.
These repeat32 reference queries,8 timed.1,028 frozen hashes and400-file/
192-WAL audit verify. Original-fixture-baseline opens:left packed/progressive
39 each,right3 each,unused split0; exact2,688 EpochFence additions allowed.
ANALYSIS/AFTER_AUDIT/FINAL_VERIFICATION preserve the complete result.

**Resident paired design.** `progressive-singlelock-native-paired-20261027/`
addresses measurement construction without relaxing the gate. Two native
processes stay resident; only ONE computes at a time. They open independent
fixture copies. Both retain packed/progressive stores. After constructor
startup256-check conformance and one warm cell/child, warm in ABBA order,
adding2 untimed cells/arm. Schedule3 AB pairs then3 BA pairs:12 cells,6/arm.
Use13 canonical quiet observations, with each intermediate observation serving
as BOTH the preceding cell's end and next cell's start. No query computes
during observation; only small metadata/memory checks occur before the next
command. Every cell STILL needs TWO quiet endpoints. One failed edge rejects
the WHOLE attempt; no partial pooling. The reduction from24 to13 edge samples
is construction arithmetic, not an engine speedup. This is a fresh frame,
not a continuation of the sequential clocks or old concurrent-cache timings.

Same kernel-enforced per-child80GiB virtual/2GiB anonymous limits and32GiB
host reserve, plus a4GiB sampled COMBINED RSS abort. Only the sum is guarded,
not inferred from one child; no hard RSS/cgroup containment claimed. Normal
polling while waiting for replies is unchanged.24 harness tests pass. Separate
`progressive-paired-guard-review-20261027/` exercises the ACTUAL frozen paired
monitor's call site with synthetic per-PID RSS:3GiB+3GiB must abort although
each fits the4GiB per-child RSS ceiling;2GiB+2GiB must not count self twice;
an exited peer must not count. Three tests pass, an omitted-live-peer fault
fails, then all3 pass after restoration. No multi-GiB allocation or frozen
source edit used for this calibration. The later renewed frame includes these
same3 integration checks directly,27 tests total.

The initial paired frame runs5 attempts across4 planned cases:2 fail before
launch,3 launch both arms but fail quiet checks.0 qualified pairs. Six native
processes exit0;1,768 full top100 checks pass (1,536 startup,48 constructor
warm,96 extra warm,88 attempted timed). Maximum sampled combined RSS
2,454,671,360bytes includes TWO processes/FOUR Db mappings, not isolated cache
memory or a true peak. C5 andV5 coexist within the guard. One whole attempt is
orchestrated per tool step to avoid per-cell polling, but the final aa-reversed
step exceeds its60s outer wait; a diagnostic read occurs before completion.
DO NOT claim that attempt was polling-free. It fails quiet-edge checks
independently; no timing gain is published.1,030 frozen input hashes and the
400-file/192-WAL audit verify; left42/right6 opens per used Db since original
baseline,exact3,072 fence additions. Source and dependencies remain identical.

**User pause and renewed quiet check.** After the user says to hold, all native
processes are stopped. The user later indicates the machine may be quiet.
A fresh initial screen passes3 consecutive samples at99% host idle, selected
minimum97.5..98.5%,I/O0..64blocks/s. That is a preflight observation, not a
promise about the subsequent window. Fresh frame
`progressive-singlelock-native-paired-quiet-20261027/` verifies all prior frozen
sources and starts from the preceding audited metadata counts; no old clocks
or controls carried over. All27 harness checks and input audit pass.

The two forward-control attempts are interrupted; the actual forward A/B
attempt is held BEFORE launch. No reversed attempts launched after renewed
interference is identified. Thus0 qualified pairs,3 excluded attempts,
2 cases attempted of4 planned. Four C5 native processes exit0;1,144 ordered
full top100 checks pass (1,024 startup,32 constructor warm,64 extra warm,
24 attempted timed), over32 reference queries/8 timed. No V5 process launches
in THIS renewed frame; V5 co-residency was proved in the separate frame above.
1,031 frozen inputs and400-file/192-WAL audit verify; left44/right8 opens per
used Db,unused split0,exact3,328 fence additions since original baseline.

Corrected a user-facing misattribution: I initially called the renewed first
control failure a disk spike. Its actual failing edge is core9 idle56.3%,
I/O0,host98%. The later control has BOTH CPU and disk failures. This correction
was sent immediately after inspecting the samples; the first failure must
not be cited as an I/O finding. Native children are pinned to19, so the core9
load is outside their computation; no unsupported per-PID/core attribution.

**Current interference, separately measured with native children STOPPED.**
Three~2s process snapshots bracket canonical samples on the original8-core
parent affinity. Record every readable /proc/PID/stat, matching process start
time to guard reuse; exe lookup failure does not discard root/kernel CPU stats.
CPU equivalents are delta(utime+stime)/HZ/elapsed,HZ100. Last-run CPU is retained
ONLY as a hint, never attributed CPU time or gate credit. CPU_INTERFERENCE
records PID3578021 `php2gotest-before`, executable
`/home/moriyoshi/src/php2go/.agents-workspace/tmp/name-intern-20261026/stage2/php2gotest-before`,
using0.990..0.995 cores in all3 intervals. Host idle92/85/94%; selected minima
20.7/10/37.7%. Disk68,916/36,948/444blocks/s; the probe does NOT identify those
I/O writers or retroactively prove this PID caused earlier failures. It does
show another active benchmark while no native benchmark is running. The user
was informed of its PID/path; no process was stopped or message sent elsewhere.

**Current state.** Both staged upstream patches remain prepared,unsent and
unintegrated. Latest global-V5 native speedup remains unqualified; two valid
same-code controls do not substitute for missing A/B. A usable quiet CPU/disk
window is still required. Stop further launches while the observed php2go
workload is active; retain all three frames and their separate metadata
baselines. All three audits and frozen checks pass; documentation checks pass.

## 2026-10-27: Resumed native A/B held before launch by renewed CPU/disk activity

User asks to continue. The previously observed php2gotest-before PID3578021
is absent; no external process stopped or message sent. Three consecutive
initial canonical samples pass: host idle94..98%, selected minimum94.8..97.5%,
disk0..10,652blocks/s. This is only a preflight observation. Fresh independent
`progressive-singlelock-native-paired-resume-20261027/` copies the existing
paired harness, passes all27 tests and freezes1,031 inputs. Metadata baseline
is the preceding audit (left44/right8 opens per used Db); no old clocks,
controls or partial attempts are imported. Same C5/V5 binaries, CPU19/native
threads, original8 X925 parent cores, exact oracles and memory limits.

Both permitted first-control preflights fail after~32s each, before launching
ANY native process. Each records2 quiet samples out of11 but never3 in a row.
Attempt0: selected minimum55.8%, host minimum84%, disk maximum183,656blocks/s.
Attempt1: selected minimum0%, host minimum86%, disk maximum173,732blocks/s.
No attribution of these new loads to the absent PHP process or any other PID.
Defer the other3 cases after those two failures; no additional matrix cycling,
no threshold changes. Zero new oracle comparisons, zero timed queries, zero
qualified groups. ANALYSIS query counts32/8 describe the PLANNED workload only;
FINAL_VERIFICATION explicitly records actual checked/timed query counts0.

After-audit verifies all400 files,192 WALs and the same3,328 exact epoch-fence
additions since the original fixture baseline: left44/right8 per used Db,
unused split0. All1,031 frozen hashes and92 root gate hashes still match.
No Rust changes, new Rust gate, actual-upstream edits/gates or pin move. The
prepared trailer/owner patches remain unintegrated; global-V5 native gain
is still unqualified. No benchmark process was launched or remains running.

## 2026-11-05: Global owner-cache native A/B qualifies in both launch orders

**Finding.** The private combined checked-trailer + global nonblocking
single-stripe owner-cache V5 prototype reduces warm progressive single-query
latency11.45..15.21% against pinned C5 in a new native frame. Both launch/fixture
orders and both bracketing same-code controls qualify on their FIRST attempts.
This fills the missing native timing evidence for THIS single-worker surface;
it does not qualify parallel, cold or concurrent-writer performance.

Construction: `progressive-singlelock-native-paired-20261105/`, unchanged frozen
Oct25 native callers/scorers and independent left/right EN e5-small stores,
1,002,235 rows,D384,k100,M800,progressive,one worker,batch1,CPU19. Parent retains
the original8 homogeneous X925 cores. Both native processes are resident, each
opening packed+progressive; only one computes at a time. Each constructor checks
32 reference queries over modes/workers against packed exact ranking, then
warms. Additional ABBA warmups precede the12 alternating timed cells (3AB+3BA),
6 observations/arm within ONE fresh process pair, not6 independent launches.
Each timed cell is8 sequential calls over the same first8 queries.13 canonical
shared end/start observations per group; BOTH endpoints of EVERY cell must
pass. No partial attempt, older timing or older AA noise imported. No caller
Counting allocator. Input opening/model/snapshot/oracle/warming/host sampling
remain outside query clocks.

Candidate cap131,072 cached ENTRIES across Db/files per linked yesno-core
instance; baseline disabled. This is a cache-entry/FIFO bound, not a byte/RSS
bound, and does not establish that every combined working set fits. Both arms
use identical caller/scorer bytes. V5 includes the checked8-byte trailer as
well as owner reuse; this A/B MUST NOT be called an owner-only ablation. The
previous isolated trailer study found allocation reduction without repeatable
latency gain; that result does not algebraically isolate this native gain.

| Case | Baseline median ms/q ( range ) | Candidate median ms/q ( range ) | Change |
|---|---:|---:|---:|
| Same-code, first | 28.488 ( 28.445..28.522 ) | 28.118 ( 28.029..28.541 ) | -1.302% |
| C5 then V5 | 29.730 ( 29.708..29.841 ) | 25.209 ( 25.143..25.310 ) | -15.209% |
| V5 then C5 | 28.366 ( 28.037..28.406 ) | 25.118 ( 25.059..25.230 ) | -11.450% |
| Same-code, reversed | 27.576 ( 27.533..27.604 ) | 28.329 ( 28.301..28.338 ) | +2.731% |

All52 canonical timed-boundary samples pass unchanged rules: host idle>=85%,
disk<20,000blocks/s, EVERY selected core idle>=85%, own jiffies<=4. Observed
minima96% host/85.6% selected; disk maximum3,276blocks/s, own maximum1. The
initial3-sample screen also passes. No retries or excluded attempts. Both
real A/B reductions exceed the two observed same-code shifts; AA is not a
confidence interval and no distributional/significance claim is made.

Exactness: all2,624 full ORDERED ( id, integer score ) top100 checks match:
2,048 startup,64 constructor warm,128 additional resident warm,384 timed.
32 distinct reference queries,8 timed, not2,624 distinct queries. Every timed
cell has identical work/fingerprint ( coarse8,017,880; fine2,295; low-prefix6,261;
fallback0 ). Eight native processes exit0, none left running. Maximum sampled
combined RSS2,467,799,040bytes under the4GiB abort; includes two processes and
FOUR Db mappings, not isolated cache RAM or a true peak. Original per-child
80GiB address/2GiB data bounds and32GiB host reserve unchanged; RSS polling is
not a hard resident-memory limit.

All27 Python harness checks pass before freezing. After-audit validates400
files/192 WALs, logical sparse images, original WAL prefixes, CRC/LSN/fence
semantics, LOCK epochs and filenames. Exact3,840 fence additions since original
fixture baseline; left48/right12 opens per used packed/progressive Db,split0.
All1,031 frozen input hashes and92 root gate hashes match. This retains the
previous pinned-source241-test verdict; no new Rust gate or production Rust
change occurred. FINAL_VERIFICATION and raw arm clocks/oracles/process records
are retained with the construction.

The two staged patch SHA256 values still verify: trailer
8a52a5ee3fe26877230e2f2e3328439b44160f124e0bb9d009cee87a0d66e185; owner reuse
4cf8ce31e3d5cc216fce0037911e3147e665ec3afe46d3d09e19a6d79ba4e8f2. They remain
prepared,unsent and unintegrated. Actual upstream HEAD observed read-only is
83304dfbd38dc1d38bb2fd11973332fb8e5c60a7; prior text replay against65995de
does not qualify this newer HEAD. No actual-upstream edits/gates or pin move.
Upstream ownership/capacity/API review, its own gate verdict, and representative
writer/metrics costs remain required before adoption.

## 2026-11-05: Eight-worker owner-cache cells pass; same-code drift still limits the claim

Independent `progressive-singlelock-native-parallel-20261105/` uses the SAME
frozen C5/V5 callers and EN e5-small1,002,235-row D384,k100/M800 fixtures as the
preceding serial frame. Only harness shape changes: `progressive 8 1`, both
native and parent inherit CPUs6,7,9,15,16,17,18,19 ( homogeneous X925 ),8
sequential queries/cell.32 harness tests pass. Five new checks exercise the
actual command/launch/affinity boundaries; in-memory mutations to request1
worker and restrict the child toCPU19 are EACH caught, then all5 restored
checks pass. No native launch during calibration. No Rust source/build changes.

Both processes stay resident,one computes; constructor+ABBA warmups,6 samples
per arm,3AB+3BA,13 canonical both-end checks and4GiB sampled combined RSS guard
unchanged. All4 groups qualify FIRST try,52 boundary checks pass. No old clocks
or controls imported;6 samples/arm are within one launch, not6 independent
launches. All2,624 ordered full top100 checks match over32 reference queries,8
timed. Both A/B groups use the combined trailer+global-V5 cache,131072 entries
per linked-core candidate instance, not an owner-only experiment.

| Case | Baseline median ms/q ( range ) | Candidate median ms/q ( range ) | Difference |
|---|---:|---:|---:|
| Same-code, first | 13.987 ( 13.755..14.617 ) | 15.757 ( 15.464..16.344 ) | +12.660% |
| C5 then V5 | 13.930 ( 13.613..14.765 ) | 11.154 ( 10.964..11.543 ) | -19.926% |
| V5 then C5 | 10.402 ( 10.226..10.546 ) | 8.061 ( 7.992..8.682 ) | -22.508% |
| Same-code, reversed | 13.602 ( 13.407..14.536 ) | 13.877 ( 13.792..14.601 ) | +2.024% |

**Interpretation:** quiet-gate-qualified cells do not make the first same-code
12.66% disparity go away. These A/B observations are promising, but a stable
native parallel source ratio remains UNCALIBRATED. Do not report20..23% as an
established speedup, combine these clocks with the qualified serial frame, or
attribute drift to scheduler/allocator/frequency without a measurement. Batch8
is a separate next frame, not a retake of these controls.

After-audit passes400 files/192 WALs and exact4,352 epoch-fence additions since
the original baseline: left52/right16 opens per used Db,split0. All1,033 frozen
hashes and92 root gate hashes match; all8 processes exit0, none remain running.
Detailed minima/RSS are in FINAL_VERIFICATION. No production/actual-upstream
edits, upstream gates or pin move; no new full Rust gate claimed.

## 2026-11-05: Batch8 owner-cache A/B has no repeatable direction; review inputs prepared

Independent `progressive-singlelock-native-batch8-20261105/` keeps frozen C5/V5
Rust callers,model,queries and fixtures unchanged. It requests `progressive 8 8`:
each timed cell is ONE batch of8 queries using8 workers. Both native and parent
affinity remain the same8 X925 cores.33 harness checks pass before freeze,
including explicit rejection of eight separate calls masquerading as one batch.
The real command/launch boundary mutations (1worker;CPU19-only) are each caught
and restored. No Rust build/source change. No clock or noise floor from the
serial or single-query parallel frame is imported.

Both processes resident,one computes; constructors+ABBA warming,12 alternating
cells/6samples per arm,13 canonical boundaries,unchanged quiet/memory rules and
combined trailer+global-V5 cap131072-entry construction. All4 groups pass FIRST
attempt with no exclusions;52 timed boundaries pass. Each arm's6 samples share
a fresh process pair, not6 independent launches. Per-query figures below are
batch wall/8, not single-query response latency.

| Case | Baseline median ms/q ( range ) | Candidate median ms/q ( range ) | Difference |
|---|---:|---:|---:|
| Same-code, first | 2.276 ( 2.236..2.294 ) | 2.223 ( 2.202..2.280 ) | -2.330% |
| C5 then V5 | 2.231 ( 2.222..2.249 ) | 2.254 ( 2.231..2.295 ) | +1.016% |
| V5 then C5 | 2.566 ( 2.545..2.605 ) | 2.106 ( 2.085..2.799 ) | -17.933% |
| Same-code, reversed | 2.242 ( 2.201..2.258 ) | 2.453 ( 2.430..2.494 ) | +9.425% |

**Interpretation:** no repeatable batch8 direction or calibrated source ratio.
Do not promote the favorable reversed arm, call the+1% arm a regression, or
attribute the drift to a mechanism not measured. Parallel single-query A/B
also remains uncalibrated because its first same-code control differs12.66%.
The earlier single-worker11.45..15.21% finding remains a separate qualified
result, not a general parallel deployment claim. More loops over these same
pairs would not give independent process samples.

All2,624 ordered full top100 checks match:2,048 startup,64 constructor warm,
128 resident warm and384 timed;32 distinct reference queries,8 timed. Eight
native processes exit0 and none remain running. FINAL_VERIFICATION retains
52-edge minima and sampled combined RSS ( includes two processes/four Db
mappings, not isolated cache bytes or a true peak ). After-audit passes400
files/192 WALs and exact4,864 epoch-fence additions since original baseline:
left56/right20 opens per used Db,unused split0. All1,033 frozen input hashes
and92 root gate hashes still match. Both new frames together add5,248 exact
checks over the same32 queries, not5,248 independent queries.

**Concrete upstream review inputs, prepared only.** Existing staged patches
remain byte-verified in `progressive-singlelock-native-evening-20261026/`.
CURRENT_REVIEW_INPUTS.json indexes their SHA256 values and all3 Nov5 native
frame verdict hashes. The source protocol/safety/provider test evidence stays
in the earlier entries; no source/performance property is silently expanded by
these timings. Requested review: mapping ownership versus Snapshot/reader-floor
rights; publication/range eviction; bounded capacity and scope API (131072 is
a research entry cap, not a production byte budget); representative concurrent
writer and diagnostics costs. The serial result justifies upstream considering
an opt-in mechanism. It does not justify an unconditional default. Upstream
must replay/build/gate its selected clean source before a haiiie pin/integration
check. No actual-upstream files, gates, pin changes or tmux messages in this
continuation. No new Rust gate claimed for unchanged production source.

## 2026-11-05: Authorized incremental-cache cleanup recovers disk headroom

User warns of disk pressure. Initial df shows99% used/~65GiB available. Read-only
du finds~189GiB in haiiie,~171GiB scratch; peer-client-pin accounts~85GiB, mostly
build output. The two newly created parallel/batch8 measurement directories
occupy only1.16MiB allocated together. No new builds/fixture copies launched.

User explicitly authorizes deleting ONLY
`.agents-workspace/tmp/peer-client-pin/haiiie/target/debug/incremental`. Verified
its real path stays in scratch, is not a symlink and contains no frozen input
of any Nov5 native frame. Removed this directory only:28,587,118,592 allocated
bytes (26.62GiB). Retained benchmark executables,source snapshots,fixtures,raw
measurements and verdicts;1,075 unique protected input/verdict hashes verify
before AND after deletion. No other file cleanup,actual-upstream edit or pin
change. Machine-readable record: `disk-cleanup-20261105/INCREMENTAL_CLEANUP.json`.

Final df shows96% used/~154GiB available. Other filesystem changes occurred
during inspection (available space was already~125GiB immediately before our
deletion); do not attribute the full65->154GiB increase to this cleanup. The
removed tree's26.62GiB allocated size is the bounded cleanup claim. Future
research builds should avoid regenerating this large incremental cache when
not needed; no persistent Cargo configuration was changed.

## 2026-11-07: Add OSV-Scanner dependency scans to CI

Added `.github/workflows/osv-scanner.yml` using the official reusable PR/full
workflows from google/osv-scanner-action. The v2.7.0 annotated tag was peeled
through GitHub's API to commit b1d267aea5211fa648d9d442fa64b90dbdcbdd36, which
both job references pin. This is the reusable-workflow commit, distinct from
the nested scanner-action commit cited inside those workflows. Official guide:
https://google.github.io/osv-scanner/github-action/ .

PR runs compare existing/new vulnerability results and fail on introductions.
Pushes to main,weekly Monday12:30UTC and manual runs perform full scans and
fail on findings. The recursive default covers repository lockfiles including
Cargo.lock,python/uv.lock and bench/uv.lock; no project build or sibling yesno
checkout. Each calling job grants contents/actions read and security-events
write for the official SARIF upload. No pull_request_target,secrets forwarding
or advisory suppressions added. Existing build workflow is untouched by this
change. QUALITY_GATE describes this independent CI check.

Validation: actionlint1.7.12 checks BOTH workflow files; its Linux/aarch64
release archive SHA256325e971b6ba9bfa504672e29be93c24981eeb1c07576d730e9f7c8805afff0c6
was checked against release metadata. Local YAML/input checks verify trigger
routing,permissions,fail-on-vuln and recursive/SARIF defaults against the
actual pinned remote workflow definitions. check-ci-workflow,docs self-contained,
slug citations,layout and git diff whitespace checks pass. Tool provenance
and fetched contracts are retained in `osv-ci-20261107/` scratch. No Rust
changes/builds or full Rust gate; no GitHub Actions execution or vulnerability
cleanliness verdict claimed from local workflow validation.

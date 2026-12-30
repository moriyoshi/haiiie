# Engineering Gates and Evidence

## Summary

Reliable verification distinguishes a check's subject from its scaffolding,
and a measured number from its evaluation frame. Structural checks can
re-derive counts, paths and exact revisions; they cannot decide whether a
semantic conclusion still follows from an old experiment.

## Key Facts

- A gate counts completed steps; success without executing them is not success.
- A sabotage is calibrated against both the healthy and faulty observable.
  Its assertion threshold must separate those outcomes.
- Every copied number carries the surface, construction, source state,
  statistic and qualification that produced it.
- Discovery follows Cargo workspace membership and tracked/new files,
  rather than assuming every Rust crate is named `haiiie-*`.
- Quiet-host qualification includes disk and the participating cores; host
  CPU idle alone cannot establish a quiet storage benchmark.

## Details

### What calibration proves

A passing sabotage can mean a weak injection or a weak assertion. An
upstream segmentation test accepted allocations >=800, while healthy and
sabotaged builds allocated 1,038 and 910 respectively: the injection was
sound and the threshold saw no difference. Conversely, a small injected
fault can disappear inside an occupancy or block-statistics summary.

Haiiie's durable generators assert that named shapes are actually distinct.
An early scratch balanced generator used `next_u64() % 2` on a low bit
that alternated predictably, so it repeatedly generated the same vector
and benchmarked the wrong corpus. Controls must inspect known inputs and
known outputs independently. A stand-in store is useful for equivalence
but can misattribute a real store's latency profile.

Research sabotages live in isolated copies. Signal termination can skip
`finally` restoration; injecting into the shared source and planning to
undo it later once left a day of green gates over broken behavior.
The fault and its restoration need construction-level isolation, not merely
careful sequencing. Temporary coverage instrumentation belongs outside src.

### Mechanical scope versus semantic judgement

The layout checker verifies listed and actual Rust sources in both
directions. The dependency checker enforces core's two-dependency budget.
The static test-count check re-derives the OVERVIEW count, and the slug
checker catches references to removed backlog/journal definitions. A CLI
flag mention check proves discoverability, not that the explanation is right.

Two semantic detectors were withdrawn: a retracted-comment detector had
16 flags with eight false positives; a vanished-identifier backlog detector
had fourteen flags, all false, and missed the three actual stale claims.
Those are historical bounded audits, not general failure rates. Restating
reasoning at a citation site is often stronger than pointing at a newly
resolving slug whose claim has not been rechecked.

The workspace discovery repair uses `scripts/workspace_members.py`. The
previous `haiiie-*` glob excluded the Python Rust member from layout,
revision, test-count and citation discovery. Synthetic temporary workspaces
made an unlisted Python Rust source and a hidden test fail the repaired
checks. Dockerfile discovery separately includes prefixed/case-insensitive
names such as `build.Dockerfile`; exact-basename discovery had hidden stale
upstream release compilers.

### Measurement boundaries

"Zero-copy container" does not mean no resident pages. A copied-lane kernel
timing does not price container lookup or copying. A scored-document ratio
is not a latency ratio. Query and build thread budgets must be reported
separately: a FAISS build with twenty threads can still search at one thread.
Throughput divided by a harness-controlled flush rate is not a per-event
stall. Historical tight repetitions do not repair an incorrect construction.

`bench/` owns corpora preparation and cross-engine comparison. The later
batch frame fetches pinned MIRACL and encoder revisions itself rather than
borrowing another repository's artifacts. Quiet samples are taken around
the participating work; a method that credits its own threads can create an
always-pass hole. A quiet-edge pair and full result oracle establish bounded
facts for that frame, not universal performance or a production deployment.

The historical claim that CI had never executed closed with GitHub run
`37102156793` on haiiie `e63c35bc5418dff3a4e1763c9b2ba3938dff4509`
as recorded in the source journal. A configured workflow and an actual run
are different evidence; this dated closure does not assert that every later
release candidate passed its applicable upstream matrix.

### Skills and the test-layer correction

The adopted skill set lives under `.agents/skills/` and is linked from
`.claude/skills`. Memory skills preserve numeric frames and backlog slugs;
the testing/gate skills were rewritten for haiiie's exact scorers rather than
copied from upstream container/ABI rules.

TESTING's former layer table named `differential.rs`, `durability.rs` and
`determinism.rs`, which never existed, and described an unbuilt counter-array
kernel. Its same-day repair names actual files and the five forced choices:
Gather, DenseScan, and Inverted with Tiled/CarrySave/Ripple. There is still
no automatic checker for that semantic table; its repair is a completed
finding, not a new backlog item.

## Files

- `scripts/gate.sh` and `scripts/check-*.py`: executed checks and discoveries.
- `scripts/workspace_members.py`: canonical member discovery for the scripts.
- `haiiie-testkit/tests/generators.rs`: durable generator controls.
- `bench/vecbench/host.py`: benchmark host qualification.
- `.agents/docs/TESTING.md`: canonical verification layers.

## Test Coverage

The journal records positive controls for missing/extra layout paths, added
core dependencies, incomplete gate steps, source paths in docs, undocumented
flags, hidden Python-member tests and stale prefixed Rust image recipes.
These were run in scratch; they are not new production tests. For a docs-only
consolidation, the structural/slug checks validate the edited tree; a previous
Rust gate is not represented as freshly rerun.

## Pitfalls

A green control can accompany a mislabeled subject. Read the noun attached
to an output count and its exclusions. A null measurement is a bound only
when the experiment could have observed the effect. Past-tense dated facts
survive better than comments asserting another tree's current posture.

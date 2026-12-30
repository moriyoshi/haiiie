---
name: quality-gate
description: Check a change ( or a crate ) against the quality gate in .agents/docs/QUALITY_GATE.md, then fix every failure. Runs the gate script, audits exactness, test-layer coverage, allocation discipline, the yesnodb boundary, unsafe usage and documentation, reports pass/fail per check, and works through the failures until it passes.
argument-hint: "[crate-or-scope]"
user-invocable: true
allowed-tools: Bash, Read, Write, Edit, Grep, Glob
---

# Quality Gate Check and Fix

Evaluate work against the gate defined in `.agents/docs/QUALITY_GATE.md`, then fix every failure until it passes.

Adopted from yesnodb's skill of the same name, with its checks replaced by haiiie's.

## Arguments

- `$0` ( optional ) -- Scope to audit. Either a crate or path ( `haiiie-core`, `haiiie-embed`, `haiiie-peer`, `python`, `bench` ) or omitted, in which case the scope is the current uncommitted change set ( `git status --short` and `git diff` ), falling back to the whole workspace if the tree is clean.

---

## Procedure

Work through the steps below in order. For each check, emit a verdict line:

```
PASS QG-{N}.{M}: {short description}
WARN QG-{N}.{M}: {short description} -- {reason}
FAIL QG-{N}.{M}: {short description} -- {reason}
```

`WARN` is a non-blocking observation, `FAIL` a failure. Print a summary table at the end.

---

### Step 1: Read the gate documents

Read `.agents/docs/QUALITY_GATE.md` and `.agents/docs/TESTING.md` in full. Read the `## Policies That Constrain Changes` section of `.agents/docs/ARCHITECTURE.md` too. If the scope touches `haiiie-core/src/`, read the whole of `ARCHITECTURE.md` ( `AGENTS.md` requires it ). Do not work from memory of them.

### Step 2: Determine scope

```bash
git status --short
git diff --stat
```

The working tree is shared with other agents, so not every change in it is yours. List the files in scope. If the tree is clean and no argument was given, say so and audit the whole workspace.

### Step 3: Baseline ( QG section 1 and section 2 )

```bash
cargo fmt --all
./scripts/gate.sh
```

`gate.sh` runs the yesno revision check, `cargo fmt --check`, clippy with `--workspace --all-targets --all-features -D warnings`, `cargo test --workspace`, and every structural check in QG section 2. It counts its own steps ( QG section 3 ): an `INCOMPLETE` line is a `FAIL` even when no individual step failed.

- **QG-1.1** `gate.sh` passed, with every step reached.
- **QG-1.2** For any `#[allow(...)]` introduced in scope, there is a comment explaining why the lint is wrong there.
- **QG-1.3** If a gate step was added or removed, `EXPECT_STEPS` was updated, and so was QG section 2's table.
- **QG-1.4** Nothing was added to a structural check's baseline to make it pass ( QG section 2: a list can only shrink ).
- **QG-1.5** The yesno check ran against the clean pinned sibling ( `YESNO_REVISION` ). A green gate on a floating `../yesnodb` is not a pinned verdict, and a green haiiie gate is never an upstream verdict.

Conditional gates. Run them when the scope reaches their surface, and record `PASS` for each one skipped as out of scope, with the reason:

- **QG-1.6** Peer startup, served writes, replica behaviour or the charts: `./scripts/gate-e2e.sh`.
- **QG-1.7** `python/`, its proto generator or the client-facing proto: the Python frontend commands in QG ( generator `--check` and `pytest` with `HAIIIED_BIN` ).
- **QG-1.8** `bench/`: `uv run --extra test mypy` and `uv run --extra test pytest` in `bench/`. Benchmarks are not a gate, but the harness's own exactness tests are.

### Step 4: Exactness ( QG section 4, `AGENTS.md`, ARCHITECTURE P1 and P3 )

Read the changed code and check, explicitly:

- **QG-4.1** No kernel, bound or planner change made a result approximate. A threshold that skips work is admissible only if it provably cannot change the top-k. Otherwise it is a different product and needs `OVERVIEW.md` amended ( `AGENTS.md` ).
- **QG-4.2** A change touching a kernel, a bound or the planner leaves path equivalence green **with every path forced** ( `PathHint` ), not merely with the planner's choice.
- **QG-4.3** A pruning change leaves `top_k(filter=F) == oracle_all().filter(F).take(k)` green.
- **QG-4.4** The slow generic path and the brute-force oracle still exist and are still reachable ( P3 ). Nothing was deleted because a faster arm exists.
- **QG-4.5** Tie-breaking is still total and deterministic ( score, then id ). A thread-count-dependent result is a failure.

### Step 5: Test-layer coverage ( TESTING.md )

For each behavioural change in scope, name the layer that would catch its failure, using the table at the top of `TESTING.md`. Then verify that coverage actually exists: open the test file and find it. The file names in that table may have drifted, so find the layer's tests by what they assert ( `grep -ln PathHint::`, `reopen`, `count_allocs` under `haiiie-testkit/tests/` ), not by the name alone. A change with no covering test in the right layer is a `FAIL`, not a `WARN`.

- **QG-5.1** A durability claim is asserted after a **reopen**, not on a live handle ( `AGENTS.md` ).
- **QG-5.2** A new generator is boundary-biased ( TESTING section 4 ): clustered, runny, or at the representation ceiling. A uniform generator is a `WARN` at best.
- **QG-5.3** A new sabotage-verified test records both measured values, with and without the fault, and its threshold sits strictly between them ( TESTING section 5 and section 6b ).
- **QG-5.4** `tests/*.proptest-regressions` has not lost entries. Check `git diff` for deletions.
- **QG-5.5** No oracle was weakened, no property loosened, no allocation budget raised. Any such diff is an automatic `FAIL` unless the change explicitly justifies it and records the reasoning in `JOURNAL.md`.
- **QG-5.6** No test asserts on cardinality alone, and no test reimplements a kernel and checks its own answer ( TESTING section 7 ).

### Step 6: Allocation discipline ( QG section 5, ARCHITECTURE P2 )

Skip with a note if no scoring path changed. Otherwise:

- **QG-6.1** Scoring `C` Blocks still allocates `O(L)` buffers in total, not `O(C)` and never `O(C * |Q|)`. The allocation test covers the changed path.
- **QG-6.2** Accumulators are plain arrays, not yesnodb `Container`s ( P2 ).

### Step 7: The yesnodb boundary ( `AGENTS.md`, ARCHITECTURE P4 and P5 )

```bash
grep -rn "unstable_arrow" --include=*.rs haiiie-*/src
python3 scripts/check-deps.py
```

- **QG-7.1** `unstable_arrow` is named in one quarantine module only ( P4 ).
- **QG-7.2** `haiiie-core`'s direct dependencies are still `yesno-core` and `thiserror`, with no `tokio`, `tonic` or `arrow-flight`.
- **QG-7.3** Nothing in scope is set algebra that belongs upstream ( P5 ). Nothing edits `../yesnodb`.

### Step 8: Research code and constants ( `AGENTS.md` )

- **QG-8.1** No instrument, cost model or encoding simulation was added to `haiiie-core/src/`. Research lives under `.agents-workspace/tmp/`, gate measurements under `tests/`, kernel timings under `benches/`.
- **QG-8.2** No new `pub` item exists only for its own test ( one test is not a caller ).
- **QG-8.3** Every new tuning constant carries its derivation in a comment beside it: the measurement that produced it.
- **QG-8.4** No built binaries, flamegraphs or `perf.data` in the version-controlled tree.

### Step 9: Unsafe code ( `AGENTS.md`, Unsafe Code )

```bash
grep -rn "unsafe" --include=*.rs haiiie-*/src python/src
```

For each new `unsafe` block in scope: is there a `// SAFETY:` comment naming the invariant, a `JOURNAL.md` note, and a property test that would fail if the invariant were violated? Was `bytemuck` considered before a hand-written transmute?

### Step 10: Documentation ( QG section 6, `AGENTS.md` )

- **QG-10.1** Module `//!` comments still describe actual behaviour. If the change altered something a `//!` block explains, the block was updated in the same change.
- **QG-10.2** A comment carrying a figure or a complexity class, on code the change touched, was re-read and is still true ( TESTING section 5c ).
- **QG-10.3** New public items have doc comments.
- **QG-10.4** No source path was written into `docs/` ( the gate checks this ), and every new CLI long flag is mentioned in `docs/`.
- **QG-10.5** Repo-authored docs use half-width parentheses with the prescribed spacing, and contain no emoji. Grep the changed docs for `（` and `）`.
- **QG-10.6** Every number in the change's report or docs carries its frame: which surface produced it and which consumes it ( `AGENTS.md`, Numbers That Cross A Boundary ). Timings quote a range and a run count ( TESTING section 6 ).

### Step 11: Journal and backlog hygiene

- **QG-11.1** A `JOURNAL.md` entry exists for anything a future agent would want to know, with the construction that produced each number.
- **QG-11.2** No existing `JOURNAL.md` entry was edited, except an entry that was never true, corrected in place with a note saying so.
- **QG-11.3** Follow-ups are in `TODO.md`, not only as `// TODO` comments, and finished items were moved out of it.

---

## Phase A Output: Initial Report

```markdown
# Quality Gate Report: {scope}

## Summary

| Section | Result |
|---------|--------|
| 1 Baseline and structural | PASS / FAIL |
| 4 Exactness | ... |
| ... | ... |

## Verdict: PASS / FAIL

## Details

{verdict lines with reasons}
```

---

## Phase B: Remediation

### Step 12: Build a work list

Turn every `FAIL` into a concrete task. Order them: exactness and correctness first, then test gaps, then discipline and documentation. Present the list.

Do not fix production source the user did not ask you to change. If a `FAIL` lies in code outside the change, report it and ask.

### Step 13: Work through it

Fix each item. After each fix, re-run the narrowest command that proves it ( a single test by name while iterating ). Do not batch-fix and re-run once at the end -- a fix that breaks an earlier fix is much cheaper to find immediately.

Never close a test-gap item by changing the test's expectations. If a test looks wrong, stop and say so.

### Step 14: Re-run the whole gate

Re-run every check from Phase A, not only the ones you touched.

### Step 15: Final verification

```bash
./scripts/gate.sh
```

Clean with every step reached, or the verdict is `FAIL` and you say so plainly.

---

## Phase C: Record to JOURNAL.md

Append:

```markdown
## {YYYY-MM-DD} -- Quality Gate: {scope}

### Result: {PASS / FAIL ( with N deferred )}

### Findings

{what the gate caught, and which check caught it}

### Remediation

{what changed}

### Deferred Items

{anything left, with the reason -- also add these to TODO.md}
```

If the gate caught a failure class the test suite structurally could not have caught, that is the most valuable thing in the entry. Say what it was, and consider whether a check belongs in `QUALITY_GATE.md`. Mechanize only arithmetic, never judgement ( QG section 2 ).

---

## Recurring failure modes

Keep this list current as the gate finds things repeatedly:

- A fast path that quietly materializes: it passes every correctness test and only an allocation budget catches it.
- A pruning bound that is wrong only for a filtered query, or only past a chunk boundary: a missing result, not a crash.
- A durability claim checked on a live handle, which answers from the memtable.
- A sabotage that passed because a summary ( per-Block statistics, a bucketed count, the planner ) swallowed it.
- A gate step added to `gate.sh` but not to QG section 2's table, or without bumping `EXPECT_STEPS`.
- A figure in a comment that a later change in the same day made false.

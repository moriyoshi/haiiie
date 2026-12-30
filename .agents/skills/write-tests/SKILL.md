---
name: write-tests
description: "Plan and write tests for a module or behaviour in haiiie, choosing the layer that could structurally catch the failure -- brute-force oracle, forced-path equivalence, allocation budget, durability after reopen, or determinism across thread counts -- rather than defaulting to a hand-written unit test."
argument-hint: "<module-or-behaviour>"
user-invocable: true
allowed-tools: Bash, Read, Write, Edit, Grep, Glob
---

# Write Tests

Plan and implement tests for a module or behaviour in haiiie. The point of this skill is layer selection: `.agents/docs/TESTING.md` names layers that each catch a failure class the others structurally cannot, and picking the wrong one produces a green suite that proves nothing.

Adopted from yesnodb's skill of the same name, with its layers replaced by haiiie's.

## Arguments

- `$0` -- A module path ( `haiiie-core::search`, `haiiie-embed::scaled`, `haiiie-peer` ) or a behaviour description ( "centroid-and-radius pruning under a filter", "Scaled12 tile scoring", "follower catch-up after missed writes" ).

---

## Step 0: Orient

Read, in this order:

1. `.agents/docs/TESTING.md` in full -- the layers, and the lessons about test power in sections 5 to 6e
2. The section of `.agents/docs/ARCHITECTURE.md` covering the target, and its `## Policies That Constrain Changes`
3. The module's own `//!` comment -- it usually states the property that matters
4. The existing tests for the area, and the shared helpers in `haiiie-testkit/src/` ( `oracle.rs`, `corpus.rs`, `counting_alloc.rs`, `memstore.rs`, `evicting.rs`, `rng.rs` )

```bash
grep -rln "{symbol}" haiiie-*/tests haiiie-testkit/src python/tests | head -40
```

## Step 1: Identify the Failure Classes

Before writing anything, list what could actually go wrong. For haiiie the recurring classes are:

| Class | What it looks like | Layer that catches it |
|-------|--------------------|-----------------------|
| **Wrong answer** | The top-k differs from the true top-k under the metric | brute-force oracle ( `haiiie-testkit/src/oracle.rs` ) |
| **Path divergence** | One kernel disagrees with another: gather, dense scan, the inverted variants, the counter array | path equivalence with every path **forced** ( `PathHint` ) |
| **Bad bound** | Pruning drops a document that belongs in the result -- a missing result, not a crash | `top_k(filter=F) == oracle_all().filter(F).take(k)` |
| **Silent decay** | A non-materializing path starts allocating per Block or per query dimension | allocation budget ( `haiiie-testkit/tests/allocation.rs` ) |
| **Lost on reopen** | Works on a live handle, gone after close and reopen | durability: assert after a reopen, never on the live handle |
| **Thread dependence** | Results or tie order change with the thread count | determinism across thread counts |
| **Stale derived state** | Stored `z` planes or Block statistics disagree with the forward rows | the `z = D - row_weights(forward)` property, statistics checks |
| **Boundary only** | Fails only past a 65,536-ordinal chunk, at `|Q|` of `2^j` or `2^j - 1`, or at width 0 or D | chunk-boundary invariance and degenerate widths ( TESTING section 3 ) |
| **Sequence only** | Fails only across processes: a socket owner, a follower, a restart | real-process E2E scenarios ( `./scripts/gate-e2e.sh` ) |
| **Wire mismatch** | The Python client or the served proto disagrees with the embedded index | Python wire conformance ( `python/tests/` ) |
| **Untested by construction** | The generator never produces the shape the code handles | generator design, not a new test |

The last row is the one people miss. A test whose corpus starts at ordinal 0, or whose codes are uniform, cannot fail on a chunk-boundary bug or a container-expansion bug, no matter how many cases it runs.

## Step 2: Choose the Layer

Map each failure class to its layer. Prefer *extending an existing property* over adding a new standalone test: a new arm on a forced-path equivalence property is worth more than a new `#[test]` with three hand-picked inputs.

Add a plain `#[test]` only for:

- A specific regression with a known reproducer ( put the reproducer in the test name )
- A boundary the generators cannot reliably hit ( the last ordinal of a chunk, `|Q| = 2^13 - 1`, an empty index, k larger than the corpus )
- A documented refusal or limit ( see `refusals.rs` and `documented_limits.rs` )

Before adding a test, ask the admission question from TESTING section 7: *does a change to `haiiie-core` fail this test in the way its assertion is phrased?* A test that reimplements a kernel and checks its own answer does not pass it.

## Step 3: Design the Generator

If the work needs a new generator, make it **boundary-biased** ( TESTING section 4 ): clustered into few chunks, runny, and at the representation ceiling. Uniform random codes never fill an array container and never produce a run container.

Extend `haiiie-testkit` rather than writing a private generator, so that other tests can reuse it. State in a comment what shape it exists to produce and what would go untested without it. Then prove it reaches that shape: temporarily assert the shape, run it, and remove the scaffold.

## Step 4: Write the Test Plan to JOURNAL.md

Append a plan before implementing:

```markdown
## {YYYY-MM-DD} -- Test plan: {module or behaviour}

### Failure classes

| Class | Concrete failure | Layer |
|-------|------------------|-------|
| ... | ... | ... |

### Planned tests

- `{crate}/tests/{file}.rs::{name}` -- {what it asserts, and what it would catch}

### Generators

{new or modified generators, and the shape each exists to produce}

### Deliberately not covered

{what this pass leaves alone, and why}
```

The "deliberately not covered" section matters. Silent gaps read as coverage.

## Step 5: Implement

### Oracle and path-equivalence tests

- Assert against the oracle, never against a hand-computed expectation.
- Compare the **complete** ordered result ( score and id ), not the count and not the set. Two different wrong answers have the same cardinality.
- Force each path explicitly. A planner-chosen path tests one arm and reports on all of them.
- Keep the property statement in the test name: `filtered_top_k_equals_filtered_oracle`, not `test_filter_2`.
- Set proptest case counts deliberately; large corpora make the default slow.

### Allocation tests

- Wrap only the measured region in the counting allocator; setup inside the region makes the budget meaningless.
- **A budget must vary the axis it is accusing** ( the header of `allocation.rs` ): measure at two Block counts or two query widths, and assert on the difference.
- Comment what the bound represents ( "one buffer per Block would be C; this asserts O(L)" ).

### Durability tests

- Write, checkpoint, close, **reopen**, then assert. A live handle answers from the memtable and hides a persistence bug.

### Unit tests in `src/`

- Only for module-internal helpers not reachable from the public API.
- Anything reachable from `Index`, the writer, search or the encoders belongs in `tests/`, exercised the way a caller would reach it.

## Step 6: Verify the Test Can Fail

A test that has never failed is a hypothesis, not a test. Break the code deliberately and confirm the new test catches it:

- For an oracle or equivalence property: invert a comparison, drop the last candidate of a merge, or offset a bound by one.
- For a pruning bound: tighten the bound by one so it prunes a document it should keep.
- For an allocation budget: allocate once per Block in the measured path.
- For durability: skip the write of one key on checkpoint.

Follow TESTING sections 5, 6b and 6c while doing it:

- **Calibrate the injection to survive the summarization** between it and the observable: per-Block statistics, the cardinality-only descent, the planner, any bucketed count.
- **Record both numbers**, with and without the fault, and place any threshold strictly between them.
- **Patch a copy, or restore first**, and diff against the pristine copy when the loop ends. A sabotage left in an uncovered site is invisible to every later gate.
- If the fix lives in `../yesnodb`, vendor a copy under `.agents-workspace/tmp/` and sabotage that. Never edit the sibling checkout.

Undo the break. Note in your report what you broke and what the test read under it. If it did not catch it, the test is measuring the wrong thing -- redesign it.

## Step 7: Run the Gate

```bash
cargo fmt --all
./scripts/gate.sh
```

Or the three baseline commands with `--workspace`, which is load-bearing. A new test changes the workspace test count, so `check-test-count.py` will ask for `OVERVIEW.md` to be updated. Update the count; do not suppress the check.

If a new property found a real bug, the bug fix and the test land together, and the `JOURNAL.md` entry records which layer caught it -- that data is what keeps the layer table in `TESTING.md` honest.

## Step 8: Report

- Tests added, and the failure class each covers
- Generators added or changed, and the shape each produces
- The deliberate break used to verify each test can fail, and what the test read with and without it
- Any bug the new tests found
- Anything left uncovered, added to `.agents/docs/TODO.md`

## Notes

- New proptest failures write seeds into `tests/*.proptest-regressions`. Commit them; never delete them to go green.
- `--maxfail` is a pytest flag. For `cargo test`, use `--no-fail-fast` or a name filter.
- Never adjust an oracle, a property, or a budget to make a test pass. If the test is genuinely wrong, say so explicitly and record the reasoning in `JOURNAL.md`.
- Benchmarks are not tests. A timing belongs in `benches/` or under `.agents-workspace/tmp/`, and a regression in one is a `JOURNAL.md` finding.

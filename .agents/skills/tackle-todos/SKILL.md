---
name: tackle-todos
description: "Read TODO.md and scan source code for TODO/FIXME comments, build a consolidated list, then work through as many items as possible, dispatching parallel agents for independent units."
argument-hint: "[filter]"
user-invocable: true
allowed-tools: Bash, Read, Write, Edit, Grep, Glob, Agent
---

# Tackle TODOs: Consolidate and Resolve Open Items

This skill scans the project for outstanding work items -- both from `.agents/docs/TODO.md` and from `// TODO` / `// FIXME` comments in source -- builds a consolidated, deduplicated, prioritized list, and then works through as many items as possible.

**Use this skill when:** you want to make a focused sweep of outstanding TODOs and fix them in bulk.

Adopted from yesnodb's skill of the same name.

## Arguments

- `[filter]` ( optional ): a crate, module or keyword to restrict which TODOs to tackle ( e.g., `haiiie-peer`, `planner`, `residual` ). If omitted, all TODOs are considered.

## Step 0: Collect TODOs from TODO.md

Read `.agents/docs/TODO.md` and extract every unchecked `- [ ]` item. Record its slug ( the bold `**kebab-slug**` ), date, and description.

Many haiiie items are **gated on upstream** ( a yesno verdict, a yesno API, a pin move ) or on a measurement. Note the gate; an item whose gate has not opened is not dispatchable however small its code change looks.

## Step 1: Scan Source Code for TODO/FIXME Comments

Use Grep to search every workspace crate ( `haiiie-*/` ), `python/` and `scripts/` for `TODO` and `FIXME`, including `tests/` and `benches/`. Skip `.agents-workspace/`.

Group and deduplicate the results. Comments that are informational-only ( noting a known limitation that cannot be fixed without a design change ) should be flagged but deprioritized rather than dispatched.

## Step 2: Build a Consolidated TODO List

Merge the two sources into a single list. Deduplicate items that appear in both `TODO.md` and as code comments.

For each item, assign a category:

| Category | Description | Priority |
|----------|-------------|----------|
| **exactness** | A path that can return something other than the true top-k under its metric ( `AGENTS.md`: haiiie's promise is exactness ) | High |
| **correctness** | A wrong result, a violated key-space invariant, a durability or reopen bug | High |
| **test-gap** | A behaviour with no coverage in the layer that could catch its failure ( `TESTING.md` ) | High |
| **upstream** | Needs a yesno API, verdict or pin move. Never fixed here: `nothing in ../yesnodb is ours to change` | Blocked -- report the gate |
| **performance** | A known slow path with a measurement to prove it; constants need their derivation ( `AGENTS.md` ) | Medium |
| **ergonomics** | API shape, naming, doc comments, `docs/` pages | Low |
| **design** | Requires a real design decision ( new abstraction, scope change, dependency, approximation ) | Deferred -- flag for the user |

Write the consolidated list to `.agents-workspace/tmp/consolidated-todos.md` for reference.

## Step 2b: Verify stale items before dispatch

Before working any `TODO.md` entry that is more than a few days old, verify it is still applicable: grep for the symptom ( the missing check, the materializing call, the absent test ), and check later `JOURNAL.md` entries for a resolution. Close stale entries instead of dispatching work on them.

## Step 3: Filter ( if argument provided )

If the user passed a `[filter]` argument, restrict the work list to items matching that filter ( crate, module path, symbol, or keyword ).

## Step 4: Plan Work Units

Group the consolidated TODOs into independent work units. Each work unit should:

- Be self-contained ( one module, or one cross-cutting concern )
- Not conflict with other units -- **no two units may edit the same file**

Shared files are the binding constraint. `ARCHITECTURE.md`'s layout block, `TODO.md`, `JOURNAL.md`, `OVERVIEW.md`'s test count and the `Cargo.toml`s are touched by many changes. Assign each to exactly one unit, or update them yourself after the units return. Sequential is often correct; do not manufacture parallelism.

Present the plan to the user and get confirmation before dispatching.

## Step 5: Dispatch

For each approved work unit that is genuinely independent, launch an Agent ( `subagent_type: general-purpose` ) with a prompt containing:

1. The specific TODO(s) to address
2. The files it owns, and an explicit instruction not to touch any other file
3. The expected behaviour, with the relevant `ARCHITECTURE.md` section or `P`-policy quoted
4. Which test layer must cover the change ( `TESTING.md` ), and the instruction to run the full gate before returning:
   `./scripts/gate.sh` ( or `cargo fmt --check && cargo clippy --workspace --all-targets --all-features -- -D warnings && cargo test --workspace` -- `--workspace` is load-bearing )
5. The instruction to include the gate result in its final report
6. `AGENTS.md`'s constraints, restated: no `git checkout`, no `git restore`, no commits, nothing in `../yesnodb`, no research code in `haiiie-core/src/`

Launch independent units in a single batch so they run concurrently.

Never use `isolation: worktree` for parallel agents here. The gate checks the yesno sibling at a fixed relative path, so a worktree's gate does not see the same tree. Batch file-disjoint tasks instead.

## Step 6: Collect Results and Update TODO.md

After all units complete:

1. Review each result -- did clippy, fmt, the tests and the structural checks actually pass? Do not take "done" at face value; re-run `./scripts/gate.sh` yourself once at the end.
2. For resolved items, move the work summary into `.agents/docs/JOURNAL.md` and remove the item from `.agents/docs/TODO.md` ( that file's own rule ), and delete the corresponding `// TODO` comments from source. A removed slug can still be cited; run `python3 scripts/check-slug-citations.py`.
3. For unresolved items, add a note about what was attempted and why it stalled.
4. Append a summary to `.agents/docs/JOURNAL.md` documenting what was tackled and the outcomes.

## Notes

- **Do not attempt design-category items** without user approval. Those need an architectural decision. Anything that would trade exactness for speed is a design item by definition.
- `--maxfail` is a pytest flag, not a Rust libtest flag. Use `--no-fail-fast` or a name filter with `cargo test`.
- Never resolve a `test-gap` item by weakening the oracle or the property that exposed it.

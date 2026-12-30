---
name: distill-memories
description: Read `.agents/docs/LTM/` documents, find durable knowledge that belongs in `.agents/docs/OVERVIEW.md`, `.agents/docs/ARCHITECTURE.md`, `.agents/docs/QUALITY_GATE.md` or `.agents/docs/TESTING.md`, and update those core documents with concise synthesized findings. Use when long-term memory notes have accumulated implementation or system knowledge that should be promoted into the project's canonical docs.
user-invocable: true
allowed-tools: Bash, Read, Write, Edit, Grep, Glob
---

# Distill Memories

Adopted from yesnodb's skill of the same name.

## Overview

Promote durable facts from `.agents/docs/LTM/` into the project's canonical documentation. Use it to keep the following documents up to date:

a. `.agents/docs/OVERVIEW.md` ... high-level system understanding, scope, and milestone gates.
b. `.agents/docs/ARCHITECTURE.md` ... structure, key space, scoring paths, and the policies that constrain changes.
c. `.agents/docs/QUALITY_GATE.md` ... the checklist a change must pass, and project conventions.
d. `.agents/docs/TESTING.md` ... the test layers and the lessons about what a test can and cannot see.

`README.md` owns the human-facing description of haiiie ( `AGENTS.md` ). Do not restate it here, and do not edit it from this skill; flag a README-level fact for the user instead.

## Read in This Order

1. Read the four target documents first.
2. Read `.agents/docs/LTM/INDEX.md`.
3. Open only the LTM documents that look relevant to the gaps, stale sections, or missing detail you identified in the target docs.

Do not bulk-load every LTM file unless the set is still small enough that selective reading costs more than reading them all.

## Classify Findings Before Editing

For each candidate fact, decide whether it belongs in:

- `OVERVIEW.md`: product scope, what haiiie deliberately is not, the yesnodb relationship, deployment model, and milestone-level status.
- `ARCHITECTURE.md`: repository layout, key space, scoring paths, the planner, the served-store boundary, interface contracts, and the `P`-numbered policies.
- `QUALITY_GATE.md`: gate checks and implementation conventions every change must meet.
- `TESTING.md`: test-layer selection, generator rules, sabotage and calibration lessons, measurement rules.
- Neither document: narrow bug history, one-off migrations, temporary workarounds, or details that are too fine-grained for canonical docs.

Prefer durable knowledge over incident history. Convert timelines into timeless guidance.

## Update Strategy

When updating the target docs:

- Synthesize; do not copy LTM prose verbatim.
- Merge into existing sections when possible instead of appending random new sections.
- Add a new section only when the information represents a stable topic that the current document truly lacks.
- Keep summaries compact. Core docs should stay easier to scan than the underlying LTM notes.
- Preserve exact file paths, component names, and architecture terms when they help precision.
- A number promoted into a canonical doc carries its frame: what produced it and what it measures ( "Numbers That Cross A Boundary" in `AGENTS.md` ).
- If multiple LTM docs disagree, call out the ambiguity or stop and ask the user before cementing one interpretation.

## Editing Heuristics

- Favor architectural patterns over patch-level history.
- Favor current subsystem boundaries over implementation anecdotes.
- Omit test names unless they explain an architectural guarantee or an important invariant.
- Omit details that are already covered well in the target document.
- Before promoting a fact, check it against the current tree. LTM records what was true when it was written; a renamed module or a removed path is a stale fact, not a durable one.
- Fix obvious typos or stale wording in the touched sections if doing so improves clarity.

## Validation

Before finishing:

1. Re-read the edited sections of the target documents.
2. Check that each added fact is supported by one or more LTM documents and by the current tree.
3. Check that overview-level material did not leak into architecture detail sections and vice versa.
4. Run the structural checks the edits can affect:

   ```bash
   python3 scripts/check-layout.py
   python3 scripts/check-slug-citations.py
   python3 scripts/check-test-count.py
   ```

   `check-layout.py` verifies `ARCHITECTURE.md`'s layout block against the tree in both directions, and `check-test-count.py` verifies the test count `OVERVIEW.md` claims.
5. Keep repo-authored documentation style rules: half-width parentheses with the spacing `AGENTS.md` prescribes, and no emoji.

---
name: good-sleep
description: "Read JOURNAL.md and reorganize its contents into semantically separate long-term memory documents under .agents/docs/LTM/. Use when you want to consolidate accumulated journal entries into reusable, topic-organised reference files."
user-invocable: true
allowed-tools: Bash, Read, Write, Edit, Grep, Glob
---

# Good Sleep: Reorganize JOURNAL.md into Long-Term Memory

This skill reads `.agents/docs/JOURNAL.md`, identifies semantically related sections, and reorganizes them into topic-based documents under `.agents/docs/LTM/`. This mirrors how the brain consolidates episodic memories into structured long-term knowledge during sleep.

**Use this skill when:** JOURNAL.md has accumulated multiple entries and you want to distill them into organised, reusable reference documents.

Adopted from yesnodb's skill of the same name.

## Overview

JOURNAL.md is an append-only chronological log. Over time it grows unwieldy. This skill extracts knowledge from it and organises it by **topic** ( not by date ) into separate files under `.agents/docs/LTM/`.

haiiie's journal is large ( over ten thousand lines ). Read it in ranges by section heading rather than in one pass, and keep a running list of which headings you have classified.

## Step 1: Read and Analyze JOURNAL.md

Read `.agents/docs/JOURNAL.md`, starting with its `## LTM Consolidation Record` section near the top: sections already listed there are consolidated and only need re-reading if the record looks wrong.

**First, identify and extract any to-do items** ( tasks, action items, follow-ups, open issues, "TODO", "FIXME", "next steps", etc. ) from all journal entries. These must NOT go into LTM -- they go into `.agents/docs/TODO.md` ( see Step 3 below ).

Identify semantically distinct topics. A "topic" is a cohesive area of knowledge that an agent would want to look up as a unit. Examples of good topic boundaries in this project:

- A scoring path or kernel ( e.g., "carry-save inverted accumulation", "the gather path and borrowed forward rows" )
- A key-space or storage concern ( e.g., "the forward row as one key", "the compaction handoff" )
- An encoder family ( e.g., "residual codes and their fitter", "Scaled8 and Scaled12 integer scoring" )
- The yesnodb boundary ( e.g., "the served yesnod peer and its channel", "pinning and gating the yesno revision" )
- A category of findings sharing a mechanism ( e.g., "instruments that reported their inputs instead of their results" )
- A performance investigation and its outcome ( e.g., "batched queries and the Scaled tile threshold" )

Do NOT split by date. Multiple journal entries about the same topic should be **merged** into a single LTM document.

## Step 2: Plan the LTM Documents

Before writing, list out the planned documents with:
- Filename ( kebab-case, descriptive, e.g., `forward-row-and-gather-path.md` )
- One-line summary of what knowledge it captures
- Which JOURNAL.md sections ( by heading ) feed into it

Check `.agents/docs/LTM/INDEX.md` first and extend an existing document where the topic already has one.

Present this plan to the user for confirmation before proceeding.

## Step 3: Extract To-Dos to TODO.md

Before writing LTM documents, collect all to-do items found in JOURNAL.md entries:

- Items explicitly marked as TODO, FIXME, or "next steps"
- Action items or follow-ups described as pending work
- Open issues or unresolved investigations flagged for future attention

Verify each one is still open before adding it: a journal entry's "next step" is often done by a later entry. Grep later sections and the tree for the outcome.

Append surviving items under `## Open Items` in `.agents/docs/TODO.md`, in that file's existing form: `- [ ] **<kebab-slug>** ( <date> ): <description>`. The slug matters: `scripts/check-slug-citations.py` resolves citations against the slugs defined in `TODO.md` and `JOURNAL.md`. Do not duplicate items already listed.

## Step 4: Create LTM Documents

For each planned document, create `.agents/docs/LTM/<filename>.md` with:

### Document Structure

```markdown
# <Topic Title>

## Summary

<2-3 sentence overview of the topic -- what it is, why it matters>

## Key Facts

<Bulleted list of the most important facts an agent needs to know>

## Details

<Reorganized, deduplicated content from JOURNAL.md entries>
<Merge overlapping sections, remove redundant context>
<Keep tables, code snippets, and file path references intact>

## Files

<List of relevant source files with brief descriptions>

## Test Coverage

<Summary of test cases and how to run them, if applicable>

## Pitfalls

<Known gotchas, edge cases, and warnings>
```

### Writing Guidelines

- **Merge, don't copy-paste.** If multiple journal entries cover the same topic, synthesize them into a coherent narrative. Remove chronological framing ( "On 2026-09-15 we discovered..." ) and write in a timeless reference style.
- **Preserve precision.** Keep exact file paths, constants, commands, table data, and code snippets. These are high-value reference material.
- **Keep the frame with every number.** A figure moved out of its journal entry loses the context that said what produced it. Carry the construction with it: which surface measured it, on what corpus, how many runs, and the range. See "Numbers That Cross A Boundary" in `AGENTS.md`.
- **Keep tables.** Tables from JOURNAL.md should be preserved or consolidated.
- **Keep corrections.** Where a later entry overturned an earlier one, LTM states the corrected fact, and says what the wrong version was when that is a trap someone could fall into again.
- **Use half-width parentheses** with a half-width space before an open and after a close parenthesis when adjacent to non-whitespace ( per `AGENTS.md` ). Never `（` `）`. No emoji.

## Step 5: Update the Index

Add each new document to the **Source Topic Documents** table in `.agents/docs/LTM/INDEX.md`:

```markdown
| [forward-row-and-gather-path.md](forward-row-and-gather-path.md) | Why the forward row is one key, and how gather borrows it |
```

Preserve the index's two tables ( synthesis documents and source topic documents ). `good-sleep` writes into the **source topic documents** table; `deep-sleep` owns the synthesis table.

## Step 6: Record the Consolidation in JOURNAL.md

Do **not** delete existing JOURNAL.md content: the journal is append-only ( `AGENTS.md` ). haiiie's journal keeps one canonical `## LTM Consolidation Record` section near the top. Update that section's mapping table, rather than appending a second record:

```markdown
## LTM Consolidation Record

The following sections have been consolidated into long-term memory documents under `.agents/docs/LTM/`:

| Section | LTM Document |
|---------|-------------|
| <original heading> | <LTM filename> |

See `.agents/docs/LTM/INDEX.md` for the full index.
```

This record is the one place the append-only rule is relaxed: it is metadata about the journal, not an entry in it.

## Step 7: Check

```bash
python3 scripts/check-slug-citations.py
```

It must still pass: a slug moved out of JOURNAL.md without being defined in TODO.md breaks every citation of it.

## Notes

- This skill is idempotent: running it again should detect already-consolidated sections and only process new JOURNAL.md entries added since the last consolidation.
- LTM documents are meant to be **edited and refined** over time, unlike JOURNAL.md which is append-only.
- An external proposal or a one-off report does not belong in LTM ( see `LTM/INDEX.md` ). Leave it in the journal or under `.agents/docs/DESIGN/`.
- If a JOURNAL.md section doesn't fit neatly into any topic, ask the user rather than creating a catch-all.

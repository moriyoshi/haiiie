# Auditing Quiet Paths

## Summary

Answer equivalence does not establish that refusals, fallbacks, recovery and
statistics have ever left their quiet state. Temporary whole-workspace surveys
identify such gaps; targeted assertions and calibrated sabotage preserve the
finding after the instruments are removed.

## Key Facts

- A mechanism observed only at rest is untested until a construction makes it
  speak and checks the result.
- Branch/error counts are arithmetic; deciding untested versus unreachable is
  a separate source-reading step.
- A temporary Drop probe is a survey, not a standing API or gate.
- Keep the survey's crate/process scope with its counts. Historical counts
  are not current coverage claims.
- A control that works cannot detect a mislabeled output sentence.

## Details

The original synthesis covered the 2026-09-15/16 haiiie and yesnodb audits;
the extended source mapping is in JOURNAL's consolidation record. Distinct
outcomes from the two trees remain distinct.

### The problem

A differential suite compares answers. It naturally exercises answer-producing
paths, but does not establish that every branch ran. Refusals, fallbacks,
recovery paths and reported statistics need constructions that make those
paths observable rather than silently accepting their quiet state.

Five findings in two days lived there, and none was reachable by reading the diff that
introduced it:

* a fallback that clears a document's row blindly, which no test had ever entered,
  leaving a silently wrong row on a plain sequence of public API calls;
* a reported statistic that had never been non-zero, with two suites asserting it equals
  zero and nothing asserting it could move;
* a public filter variant with no test anywhere, reachable over the wire;
* five of eight error variants never constructed, one of which was hiding an arithmetic
  overflow that panics in debug and corrupts data in release;
* a baseline mechanism that could not work, whose set had always been empty.

### The rule

**Any mechanism whose quiet state is the only one ever observed is untested by
construction, and the passing case is identical whether it works or not.** The test is to
make the quiet state noisy on purpose and check that the number moves. Upstream's
formulation; it found the worst defect on either side.

### The method

1. **Enumerate.** Prefer a bounded, enumerable set over hand-placed counters. An error
   enum is the ideal case: a temporary `impl Drop` counts every instance at one point,
   whatever happens to it.
2. **Run everything and read the zeros.** Instrumentation is temporary and reverted --
   research does not ship.
3. **Classify by reading.** This is the step that does not automate.
4. **Close the gaps, then re-run the instrument.** "The test passes" and "the branch ran"
   are different claims and only the second was ever in question.

#### The four outcomes, and only the first is work

| outcome | what to do |
|---|---|
| untested by accident | write the test |
| unreachable by construction | write nothing -- a fixture would assert what the code forbids |
| not provokable on this host | record it; a `cfg`-gated guard has no test on this target |
| no producer anywhere | a semver question, not a testing one |

The sweep produces the arithmetic for all four and distinguishes none of them.

#### Two constraints on the instrument

**Scope is part of the result.** A variant with no producer in one crate can have an
ordinary producer one crate over. Both sides made this error on different axes: upstream
too narrow by process ( four variants covered by integration binaries with their own
counters ), here too narrow by crate ( the historical `Io` survey omitted an ordinary
producer in the then-existing float store, later removed with retained floats ). State the scope in the sentence reporting the number.

**The `Drop` probe is a survey, not a standing check.** `Drop` forbids moving out of the
type, so the probe stops compiling as soon as any code destructures a variant by value.
Its job is to generate the list and then be deleted. Re-verification comes from the test
asserting the variant, which is better evidence than a counter and survives the probe
being removed.

### The companion rule: mechanize the arithmetic, read the judgement

Three detectors in three days settled where mechanization pays. Two were withdrawn: one
for retracted doc comments ( 16 flagged, 8 false ) and one for backlog entries naming
vanished identifiers ( 14 flagged, 14 false, none of the three real cases ). Both were
strictly worse than reading, because "does this claim still follow" is semantic. A count
is arithmetic, has exactly one correct value, and re-deriving it is cheaper than reading
the sentence that states it -- so the static test-count check re-derives that number without a semantic heuristic.
Its historical step number is not an enduring part of the contract.

The two failures were not evidence against mechanizing. They were evidence about which
half is mechanizable, and it took a third case to see the split.

### Read the instrument's output as a sentence

A separate axis from whether the check is sound and whether the subject is checkable, and
**no control catches it, because the control passes**. Four instances in one week, none a
wrong computation: a gate-step audit matching labels rather than the scripts they invoke
( 13 of 20, all false ); a sabotage harness printing `CAUGHT` for its control arm; a
counter printing `12 fn across 6 files` where the 6 counted files holding *blocks*; a
gate step printing `54 lines checked` against a 77-line file. Name the noun the number
attaches to, name what was excluded, and give a control a label sharing no word with a
caught arm.

### What the week says about attention

Every catch came from a mechanism -- clippy, the slug checker, an injected counter, a
sabotage arm, a duplicate-attribute warning. Every miss came from someone who had just
finished thinking carefully about that exact failure: a doc-comment insertion bug
committed hours after sweeping 200 items for it; a backticked script stem written into
the paragraph explaining that backticked script stems fail; twice.

The common shape is that attention was on the **subject** and the error was in the
**scaffolding** -- doc placement, a control label, a backtick, a comment's example. Both
sessions observed the direction; neither dataset supports the mechanism, and upstream's
caveat stands: nearly everything written that week was scaffolding, so the denominator is
unknown.

The conclusion is not that judgement is unreliable. It is that a documented trap does not
prevent its own recurrence, and that the cheapest thing to mechanize is the part nobody
is looking at.

### Boundary and non-vacuity witnesses

The historical seven-branch linked-library survey printed the following
counts after the workspace suite. These are probe hits, not source lines,
current test counts or independent process totals:

| Branch | Initial probe hits |
|---|---:|
| fwd_lane_absent | 285 |
| no_lanes_load_block | 16,183 |
| block_skipped | 0 |
| filter_none | 0 |
| serial_retry_reopen | 25 |
| run_container | 374 |
| blind_clear_within_batch | 92 |

The two zero branches were reachable. Re-running after targeted tests moved
them to 18 and 6. Those tests also include a zero-skips control, so a counter
that increments everywhere cannot pass. Missing/filtered-out LIVE blocks
exercise different sites; testing one cannot prove the other.

The within-batch sequence `put(0,a); put(70000,b); put(0,c)` exposed a
cache that remembered only the current block and left `a | c` instead of c.
Randomized last-write-wins tests cross blocks and repeat IDs; either original
cache sabotage fails them. This is a sequence failure below a search oracle
that would correctly score the wrong stored row.

Error refusals test the largest accepted neighbor beside the first rejected
one, then actually use the accepted value. Accepting index creation with
zero usable rows was not a successful boundary test. The full ID must be
valid in posting space, forward address space and STAT key space; naming the
upstream ordinal bound alone once allowed release arithmetic wrap.

The docs exception baseline originally included a line number in its key,
so an unrelated inserted paragraph made a valid exception stale. The repaired
identity is `docfile:sourcepath`, with line numbers only in diagnostics. A
control actually made the previously constant-zero baseline count become
one. The checker also scans its own scripts: its examples contained the same
bad script-stem/slug form its prose warned against.

Historical `Error::Io` classification from the removed float store is not
current API coverage. Current inventories must enumerate current producers.
A coverage survey finding zero cfg-gated cases on its original host does not
prove today's AArch64/scalar dispatch branches are all covered.

Container coverage must assert the actual stored Array/Bitmap/Run kind,
including after checkpoint, rather than trust a comment naming the intended
kind. Upstream's size-class policy once made the old "array" and "run"
fixtures exercise a different decoder. An exhaustive match without a
catch-all makes a new container kind a compile-time inventory change.
Likewise, documented-limit checks locate a bound from the engine while
edge tests exercise that accepted value. Halving a bound with unchanged
prose is a mechanical mismatch; prose containing the same number cannot
prove that its surrounding explanation is right.

## Files

- `haiiie-testkit/tests/reput.rs`: cross-block repeated puts against last write wins.
- `haiiie-testkit/tests/skips.rs`: both skipping causes and the no-skip control.
- `haiiie-testkit/tests/refusals.rs` and `documented_limits.rs`: accepted/rejected
  boundary use rather than only construction.
- `scripts/check-docs-selfcontained.py` and `check-slug-citations.py`: baseline
  identity, diagnostics and self-scanning tooling.

## Test Coverage

Run `cargo test -p haiiie-testkit --test reput`, `--test skips`, `--test refusals`
and `--test documented_limits`. Private scratch sabotages established that
both repeated-put fixes and boundary mistakes fail their intended properties.
Temporary branch/Error Drop counters were removed; the resulting regressions,
not permanent research instrumentation, are the durable coverage.

## Pitfalls

Do not manufacture a public API caller just to make a usage audit green.
A failed or passing aggregate counter can hide the intended fault. Distinguish
control failure, subject assertion failure and a compile/setup failure before
reporting that a sabotage was caught. Broader evidence discipline is in
`engineering-gates-and-evidence.md`.

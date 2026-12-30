# Yesno Pins and Toolchain

## Summary

Sibling path dependencies compile the sibling source, not a revision stored
in Cargo.lock. Release evidence therefore binds a full SHA, clean upstream
tree, applicable upstream verdict and haiiie integration check. The upstream
tree shipped by a pin determines required gates, not merely its last commit.

## Key Facts

- `YESNO_REVISION` and CI checkout references identify the consumed source;
  the local checker rejects a differing or dirty sibling.
- Published pin remains `9ed609ffa7931712a4631bf723d6406f6cb65da8` at this
  consolidation. Clean `44d44ee` is an integration candidate, not the pin.
- Haiiie's Rust floor is 1.98. `RUSTUP_TOOLCHAIN` overrides the toolchain
  file and can silently select an older host compiler.
- A gate log needs its SHA/source state. Unstamped exit codes once transferred
  the parent's verdict to a later untested commit.
- A green haiiie integration gate cannot replace missing upstream gates.

## Details

### The demonstrated provenance failures

Four exit codes stamped 05:37:06 were reported for `f7f9daf`, committed at
05:45:07. They actually described `e706465`. Performance measured against
the later source remained performance evidence, but its gate status was
wrong. Upstream subsequently supplied the exact `COMMIT=f7f9daf` clean
four-gate result. The correction is not that the earlier exit codes became
valid retroactively; new source-bound evidence closed the gap.

The retired C ABI's `29ec07e` Run fix was validated as a dirty diff before
being committed. Byte-identical diff hashes transferred that exact source
validation to its commit. A later docs-only revision can preserve a compiled
result, but its code equivalence must be checked rather than inherited by
an unqualified report.

Channel `8370c99` remained a candidate and contained a cutover race; the
clean `5b3613b` follow-up closed the channel-hardening pin with both
upstream gates and a clean haiiie eleven-step integration. Its final commit
alone did not touch core, but its inherited core change made the external
gate applicable. The earlier `c2c8811` encoder candidate was additionally
held until upstream publication made CI able to fetch it.

### Published reader adoption

The `9ed609f` reader change shares class/segment views rather than copying
them per stream, passes the unchanged lane-width allocation guard and the
clean whole haiiie integration gate. Its commit records upstream Cargo and
PostgreSQL gates. It reserves class zero and changes the size-class ladder:
older fixture files fail equality at open and must be rebuilt. Fitting and
querying one old fixture under a new binary is not a fair comparison.

### Shared-client candidate evidence

| Candidate | Evidence recorded | Remaining distinction |
|---|---|---|
| `d0c021dc87f369450ed0bf561a7bea016e4d1450` | Upstream real-channel arena client test, eleven CI code jobs, clean haiiie gate and four real-process scenarios | Release images still Rust 1.95; external gate verdicts absent |
| `7f712317c655a1dea0a319ac7d03cb2e0228ac10` | Same client Rust, fixed image/compiler discovery, clean haiiie integration | Included core/Flight delta still needs external verdicts |
| `44d44ee751a2dc5e65b47b7a83fe992900f484a4` | Clean haiiie gate, four process scenarios, all published CI/image jobs, matched 7,600-hit peer-client A/B | PostgreSQL/MySQL/Search verdicts absent from that recorded CI run |

The upstream rule read for this delta requires PostgreSQL, MySQL and Search
for core changes and PostgreSQL/Search for Flight changes. The candidate
CI release run's eleven code jobs and successful images do not supply those
separate verdicts. The surviving action is in
`adopt-upstream-channel-client-before-release`, not a new adapter task.
The old/new adapter A/B is complete and has no consistent latency verdict;
see `served-peer-protocol-and-ownership.md`.

The isolated `44d44ee` E2E run initially failed before exercising either
adapter because its absolute scratch socket pathname exceeded SUN_LEN.
Workspace-relative child paths fixed it, then the full process and routine
gates passed. An environment/setup failure is not a protocol regression.

### Toolchain discovery

Rust 1.98 is needed for the used AArch64 intrinsics. The manifest, toolchain
file, MSRV CI job and Rust image recipes must agree. A host environment
override can defeat that agreement at execution time, so benchmark provenance
records actual `rustc --version`.

Upstream's exact `Dockerfile` glob missed prefixed recipes left on 1.95.
Haiiie's check now enumerates Git-visible tracked/new, non-ignored files and
selects Dockerfile-containing basenames case-insensitively. A synthetic
stale `dist/build.Dockerfile` failed the control. Rust workspace discovery
likewise comes from Cargo membership, including `python/`, rather than a
`haiiie-*` naming convention.

## Files

- `YESNO_REVISION` and `.github/workflows/ci.yml`: published dependency source.
- `scripts/check-yesno-revision.py`: local cleanliness and path enforcement.
- `scripts/check-ci-workflow.py`: pin/toolchain/image consistency.
- `scripts/workspace_members.py`: shared workspace-member discovery.
- `rust-toolchain.toml`, `Cargo.toml` and `dist/Dockerfile`: Rust floor.

## Test Coverage

Clean isolated sibling pairs establish the recorded integration verdicts.
Positive controls exercise wrong/missing pins, unlisted Python-member source
and stale prefixed image compilers. This consolidation does not run or edit
upstream gates, replace a pin, or reinterpret a dirty-tree build as release
evidence.

## Pitfalls

"Comments only" must be source-checked before evidence transfers. A clean
source gate and an image publication verdict are different requirements.
An upstream gate applicable to a cumulative tree does not disappear because
the last commit only edits a header or script. Keep old failed-source
measurements labeled rather than erasing their provenance.

#!/usr/bin/env python3
"""Check CI checkout layout and every versioned Rust build toolchain.

Why this is a gate step rather than something CI would tell us
--------------------------------------------------------------

CI cannot tell us. The workflow has never executed, and both of the defects
this check encodes were found by reading it rather than by running it:

* ``path: ../yesnodb`` on ``actions/checkout``. The action refuses a path that
  escapes the workspace, so *both jobs* would have failed at their second step,
  every time, for as long as the file existed.
* a global ``RUSTFLAGS: -D warnings``. ``RUSTFLAGS`` reaches path dependencies --
  verified, not assumed: building ``haiiie-core`` under ``-D missing_docs``
  fails inside ``yesno-core``. So it made this repository's CI depend on another
  repository staying warning-free, while adding nothing for our own code, which
  ``cargo clippy --workspace -- -D warnings`` already covers.

The second is the more interesting failure mode, because it would not have
announced itself as a mistake: CI would simply have gone red one day for a
reason nobody here could fix.

What is actually checked
------------------------

The load-bearing invariants are that **the manifest's path dependency and the
workflow's checkout paths have to agree** and that every build job checks out the
exact SHA in `YESNO_REVISION`. The script checks both rather than trusting
the copied values to stay synchronized. A crate at
``haiiie/haiiie-core/`` reaching ``../../yesnodb/yesno-core`` requires this
repository checked out one level down and the storage engine beside it under
that exact directory name. Rename either and the build breaks in CI only.

The workspace Rust floor must also agree with rust-toolchain.toml, CI's MSRV
job and every Dockerfile that builds from a Rust image. Discover image recipes
by case-insensitive basename, not just the exact name `Dockerfile`: yesno's
MSRV check missed `build.Dockerfile` and two other prefixed recipes when its
floor moved to 1.98. Git supplies tracked and new, non-ignored files so this
check avoids generated benchmark trees without overlooking a new recipe.

Deliberately no YAML parser: the checks are simple enough for text, and a gate
step that needs a library the runner might not have is a step that can fail for
reasons unrelated to what it checks.
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOW = ROOT / ".github/workflows/ci.yml"
MANIFEST = ROOT / "haiiie-core/Cargo.toml"
PIN = ROOT / "YESNO_REVISION"


def version(value: str) -> tuple[int, ...]:
    parts = tuple(int(part) for part in value.split("."))
    return parts + (0,) * (3 - len(parts))


def dockerfiles() -> list[pathlib.Path]:
    result = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
        cwd=ROOT,
        capture_output=True,
        check=True,
    )
    return sorted(
        ROOT / name.decode()
        for name in result.stdout.split(b"\0")
        if name and "dockerfile" in pathlib.PurePath(name.decode()).name.lower()
    )


def check_rust_floor(jobs_by_name: dict[str, str], problems: list[str]) -> None:
    with (ROOT / "Cargo.toml").open("rb") as file:
        floor = tomllib.load(file)["workspace"]["package"]["rust-version"]
    with (ROOT / "rust-toolchain.toml").open("rb") as file:
        channel = tomllib.load(file)["toolchain"]["channel"]
    if version(channel) != version(floor):
        problems.append(f"rust-toolchain.toml selects {channel}, workspace floor is {floor}")

    msrv = jobs_by_name.get("msrv")
    if msrv is None:
        problems.append("CI has no msrv job to check against the workspace Rust floor")
    else:
        channels = re.findall(r"uses:\s*dtolnay/rust-toolchain@(\S+)", msrv)
        if (
            len(channels) != 1
            or re.fullmatch(r"\d+(?:\.\d+){1,2}", channels[0]) is None
            or version(channels[0]) != version(floor)
        ):
            problems.append(
                f"CI msrv job selects {channels or 'no numeric toolchain'}, "
                f"workspace floor is {floor}"
            )

    recipes = dockerfiles()
    if not recipes:
        problems.append("no Dockerfile was discovered; inspect the image-build check")
    for path in recipes:
        rel = path.relative_to(ROOT)
        recipe = path.read_text()
        args = re.findall(r"^\s*ARG\s+RUST_VERSION\s*=\s*([\d.]+)\s*$", recipe, re.M)
        for found in args:
            if version(found) != version(floor):
                problems.append(f"{rel}: RUST_VERSION={found}, workspace floor is {floor}")
        images = re.findall(
            r"^\s*FROM\s+(?:--platform=\S+\s+)?rust:([^\s]+)", recipe, re.M | re.I
        )
        for image in images:
            if image.startswith("${RUST_VERSION}"):
                if len(args) != 1:
                    problems.append(f"{rel}: Rust image uses RUST_VERSION without one numeric ARG")
            else:
                found = re.match(r"([\d]+(?:\.[\d]+){1,2})(?:-|$)", image)
                if found is None:
                    problems.append(f"{rel}: cannot verify Rust image tag {image!r}")
                elif version(found.group(1)) != version(floor):
                    problems.append(
                        f"{rel}: Rust image tag {found.group(1)}, workspace floor is {floor}"
                    )


def main() -> int:
    problems: list[str] = []
    text = WORKFLOW.read_text()
    pinned_rev = PIN.read_text().strip()
    # Comments carry the reasoning for these very rules; checking them would
    # make the explanation trip the check it explains.
    raw = text
    body = "\n".join(l for l in text.splitlines() if not l.lstrip().startswith("#"))

    dep = re.search(r'yesno-core\s*=\s*\{\s*path\s*=\s*"([^"]+)"', MANIFEST.read_text())
    if dep is None:
        return fail(["haiiie-core/Cargo.toml has no yesno-core path dependency"])
    parts = dep.group(1).split("/")
    if parts[:2] != ["..", ".."]:
        problems.append(
            f"the path dependency is {dep.group(1)!r}; this check understands only "
            "the '../../<sibling>/...' form and must be updated with it"
        )
    else:
        sibling = parts[2]
        # **Per job, not per file.** Checking that the layout appears *somewhere*
        # passes a workflow where one job has it and another does not, which a
        # sabotage found: renaming the checkout in a single job left the other
        # job's copy to satisfy a whole-file substring search. Every job that
        # builds has to stand up the layout for itself.
        for name, block in jobs(body).items():
            if "cargo " not in block and "gate.sh" not in block and "gate-e2e.sh" not in block:
                continue
            # **Exact values, not substrings.** `path: haiiie` is a substring of
            # `path: haiiie-renamed`, and `path: yesnodb` of `path: yesnodb-old`, so a
            # containment test silently accepts exactly the renames this exists
            # to catch. A sabotage found it twice before the third form stuck.
            have = set(re.findall(r"^\s*path:\s*(\S+)\s*$", block, re.M))
            for want, why in (
                (sibling, f"the manifest depends on a sibling checkout named {sibling!r}"),
                (ROOT.name, "the manifest's '../..' requires this repository one level down"),
            ):
                if want not in have:
                    problems.append(
                        f"job {name!r}: {why}, and this job checks out to "
                        f"{sorted(have) or 'nothing'} instead of including {want!r}"
                    )

            # The checkout step, not just the job, must carry the exact pin.
            # A stray matching SHA elsewhere in a job must not certify yesno.
            checkout_steps = [
                step
                for step in re.split(r"(?m)^      - ", block)
                if re.search(r"^\s*repository:\s*moriyoshi/yesnodb\s*$", step, re.M)
            ]
            if len(checkout_steps) != 1:
                problems.append(
                    f"job {name!r}: expected one yesnodb checkout step, "
                    f"found {len(checkout_steps)}"
                )
            else:
                refs = re.findall(r"^\s*ref:\s*(\S+)\s*$", checkout_steps[0], re.M)
                if refs != [pinned_rev]:
                    problems.append(
                        f"job {name!r}: yesnodb checkout ref is {refs or 'absent'}, "
                        f"expected {pinned_rev}"
                    )

    for n, line in enumerate(body.splitlines(), 1):
        if re.search(r"path:\s*\.\.", line):
            problems.append(
                f"line {n}: a checkout path escaping the workspace "
                "(actions/checkout refuses these, so the job cannot run)"
            )

    if re.search(r"^\s*RUSTFLAGS\s*:", body, re.M):
        problems.append(
            "a global RUSTFLAGS is set; it reaches path dependencies, so it makes "
            "this repository's CI depend on yesnodb staying warning-free. Lint our "
            "own crates through clippy in the gate instead"
        )

    check_rust_floor(jobs(body), problems)

    # Every cargo or gate invocation runs from the repository's subdirectory.
    for block in re.split(r"\n\s*-\s", body):
        if re.search(r"run:.*(cargo |gate(?:-e2e)?\.sh)", block) and "working-directory:" not in block:
            what = re.search(r"run:\s*(.+)", block)
            problems.append(
                f"step {what.group(1).strip() if what else '?'!r} runs from the "
                "workspace root, where there is no manifest"
            )

    if problems:
        return fail(problems)
    # Say which lines, not just how many. `body` has comment lines stripped, so
    # "54 lines checked" against a 77-line file invites reading it as full
    # coverage when 23 lines were never examined -- and a commented-out step or
    # a `# yamllint disable` directive lives precisely there. The number was
    # always true; the sentence let a reader infer something it did not check.
    total = len(raw.splitlines())
    print(
        f"  CI workflow, Rust floor and image recipes agree with the manifest; "
        f"{len(body.splitlines())} of {total} lines checked (comments not examined)"
    )
    return 0


def jobs(body: str) -> dict[str, str]:
    """Split the `jobs:` mapping into one text block per job.

    A two-space-indented `name:` under `jobs:` starts a job; anything more
    indented belongs to it. Crude, and adequate: the alternative is a YAML
    parser, and a gate step that needs a library the runner might not ship is a
    step that can fail for reasons unrelated to what it checks.
    """
    out: dict[str, list[str]] = {}
    current: str | None = None
    in_jobs = False
    for line in body.splitlines():
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if not in_jobs:
            continue
        if line.strip() and not line.startswith(" "):
            break
        m = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if m:
            current = m.group(1)
            out[current] = []
        elif current is not None:
            out[current].append(line)
    return {k: "\n".join(v) for k, v in out.items()}


def fail(problems: list[str]) -> int:
    for p in problems:
        print(f"  {p}")
    print(f"{len(problems)} problem(s) in .github/workflows/ci.yml")
    return 1


if __name__ == "__main__":
    sys.exit(main())

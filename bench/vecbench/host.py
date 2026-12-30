"""Host discipline and provenance.

A timing cell is qualified only when the host was quiet at its start and its
end, on CPU ( idle >= 85% ) and on disk ( vmstat bi + bo < 20 000 blocks/s ).
Idle CPU alone has failed before: a disk-bound background writer doubled an
ingest measurement while the CPU looked idle. Every record carries both samples.
"""

from __future__ import annotations

import hashlib
import importlib.metadata as md
import os
import platform
import socket
import subprocess
import time
from pathlib import Path
from typing import Any, TypedDict

REPO = Path(__file__).resolve().parents[2]
BENCH = Path(__file__).resolve().parents[1]
IDLE_MIN = 85
IO_MAX = 20_000
# An unpinned run may land on any core, so it needs this many idle ones rather
# than all of them: eight is the largest search worker budget any suite uses.
UNPINNED_IDLE_CORES = 8


class HostSample(TypedDict):
    idle: int
    io: int
    quiet: bool
    host_quiet: bool
    pinned_min_idle: float
    pinned_min_cpu: int
    idle_cores: int
    idle_cores_required: int
    own_jiffies: int
    sample_attempts: int
    waited_s: float


def _cpu_times() -> dict[int, tuple[int, int]]:
    """Per-cpu ( idle + iowait, total ) jiffies from /proc/stat."""
    out: dict[int, tuple[int, int]] = {}
    for line in Path("/proc/stat").read_text().splitlines():
        name, *fields = line.split()
        if name.startswith("cpu") and name != "cpu":
            v = [int(x) for x in fields]
            out[int(name[3:])] = (v[3] + v[4], sum(v[:8]))
    return out


def _cpu_topology() -> dict[int, dict[str, str]]:
    """Record optional sysfs identifiers for every allowed logical CPU.

    A quiet affinity set can mix processor models: edge load samples alone
    cannot make two processes' assignments comparable. These are identifiers
    and configured ceilings, not observations of worker placement or clocks.
    Missing fields stay absent rather than implying identical processors.
    """
    fields = {
        "capacity": "cpu_capacity",
        "max_freq_khz": "cpufreq/cpuinfo_max_freq",
        "midr_el1": "regs/identification/midr_el1",
        "core_type": "topology/core_type",
        "package_id": "topology/physical_package_id",
        "core_id": "topology/core_id",
        "thread_siblings": "topology/thread_siblings_list",
    }
    out: dict[int, dict[str, str]] = {}
    for cpu in sorted(os.sched_getaffinity(0)):
        info = {}
        for name, relative in fields.items():
            try:
                info[name] = (Path(f"/sys/devices/system/cpu/cpu{cpu}") / relative).read_text().strip()
            except OSError:
                pass
        out[cpu] = info
    return out


def _own_jiffies() -> int:
    """This process's utime + stime, which keeps the time of threads that have
    already exited ( a per-thread sum would lose them )."""
    text = Path("/proc/self/stat").read_text()
    f = text[text.rindex(")") + 2 :].split()
    return int(f[11]) + int(f[12])


# Own-process CPU allowed during an edge sample before it is retaken: 2% of one
# core over the ~2 s vmstat interval at 100 Hz. Above it, the sample would mix
# this run's own threads into the per-core reading.
OWN_JIFFIES_MAX = 4


def vmstat() -> HostSample:
    """One edge sample. Host-wide idle is a mean over every core, including cores
    this run does not use: a co-tenant saturating one of eight pinned cores moves
    a 20-core host's idle by only five points. So the sample also reads every
    core of this process's affinity set over the same interval, and `quiet`
    requires both ( see the per-core rule below ).

    The per-core reading must not count this process's own threads ( row workers
    winding down, an OpenMP pool still spinning ). They are not subtracted: a
    thread's last-run core is not where it spent the interval, and crediting by it
    can cancel a co-tenant's real load, a gate that always passes. Instead the
    sample is retaken until this process's own threads were idle throughout it,
    and the attempts are recorded."""
    attempts = 0
    while True:
        attempts += 1
        before, own0 = _cpu_times(), _own_jiffies()
        out = subprocess.run(["vmstat", "1", "3"], capture_output=True, text=True).stdout.strip().splitlines()[-1].split()
        after, own = _cpu_times(), _own_jiffies() - own0
        if own <= OWN_JIFFIES_MAX or attempts >= 10:
            break
        time.sleep(1)
    idle, io = int(out[14]), int(out[8]) + int(out[9])
    pinned = {}
    for cpu in sorted(os.sched_getaffinity(0)):
        if cpu in before and cpu in after:
            di, dt = after[cpu][0] - before[cpu][0], after[cpu][1] - before[cpu][1]
            pinned[cpu] = 100.0 * di / dt if dt > 0 else 100.0
    worst = min(pinned, key=lambda c: pinned[c])
    host_quiet = idle >= IDLE_MIN and io < IO_MAX
    # Pinned ( affinity smaller than the host ): every pinned core must be idle,
    # because even a one-worker cell shares cache and memory bandwidth with a
    # co-tenant on its set, and strictness costs only waiting. Unpinned: enough
    # idle cores for the largest worker budget, since the scheduler can move.
    idle_cores = sum(1 for v in pinned.values() if v >= IDLE_MIN)
    required = len(pinned) if len(pinned) < len(before) else min(UNPINNED_IDLE_CORES, len(pinned))
    own_quiet = own <= OWN_JIFFIES_MAX
    return {"idle": idle, "io": io, "quiet": host_quiet and idle_cores >= required and own_quiet, "host_quiet": host_quiet,
            "pinned_min_idle": round(pinned[worst], 1), "pinned_min_cpu": worst,
            "idle_cores": idle_cores, "idle_cores_required": required,
            "own_jiffies": own, "sample_attempts": attempts, "waited_s": 0.0}


def wait_quiet(max_s: float = 1200) -> HostSample:
    start = time.time()
    while True:
        s = vmstat()
        if s["quiet"] or time.time() - start > max_s:
            s["waited_s"] = round(time.time() - start, 1)
            return s
        time.sleep(15)


def _git(*args: str, cwd: Path) -> str:
    r = subprocess.run(["git", *args], cwd=cwd, capture_output=True)
    return r.stdout.decode().strip() if r.returncode == 0 else ""


def _untracked_digest() -> str:
    """Digest of the untracked, non-ignored files outside bench/, which the dirty
    diff does not cover ( new source files show up only here )."""
    names = _git("ls-files", "-o", "--exclude-standard", cwd=REPO).splitlines()
    h = hashlib.sha256()
    for name in sorted(n for n in names if n and not n.startswith("bench/")):
        path = REPO / name
        h.update(name.encode() + b"\0")
        # Git stores a symlink's target string, not the target's contents.
        # Following an untracked directory link also makes read_bytes fail.
        if path.is_symlink():
            h.update(b"symlink\0" + os.fsencode(os.readlink(path)))
        else:
            h.update(b"file\0" + path.read_bytes())
    return h.hexdigest()


def provenance() -> dict[str, Any]:
    diff = subprocess.run(["git", "diff", "--binary", "HEAD"], cwd=REPO, capture_output=True).stdout
    yesno = (REPO / "YESNO_REVISION").read_text().strip() if (REPO / "YESNO_REVISION").exists() else None
    sibling = REPO.parent / "yesnodb"
    yesno_head = _git("rev-parse", "HEAD", cwd=sibling) if sibling.exists() else None
    yesno_dirty = bool(_git("status", "--porcelain", "--untracked-files=no", cwd=sibling)) if sibling.exists() else None
    versions: dict[str, str | None] = {}
    for dist in ("numpy", "faiss-cpu", "sqlite-vec", "sqliteai-vector", "psycopg", "haiiie-python", "h5py"):
        try:
            versions[dist] = md.version(dist)
        except md.PackageNotFoundError:
            versions[dist] = None
    import sqlite3

    return {
        "haiiie_head": _git("rev-parse", "HEAD", cwd=REPO),
        "haiiie_dirty_diff_sha256": hashlib.sha256(diff).hexdigest() if diff else None,
        "yesno_revision_pinned": yesno,
        "yesno_sibling_head": yesno_head,
        "yesno_sibling_dirty": yesno_dirty,
        "packages": versions,
        "sqlite_library": sqlite3.sqlite_version,
        "python": platform.python_version(),
        "machine": platform.machine(),
        "cpu_count": os.cpu_count(),
        "kernel": platform.release(),
        "cpu_affinity": sorted(os.sched_getaffinity(0)),
        "cpu_topology": _cpu_topology(),
        "haiiie_untracked_sha256": _untracked_digest(),
    }


def free_port() -> int:
    """A loopback TCP port free at the time of asking, for engines that run a server."""
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port: int = s.getsockname()[1]
        return port

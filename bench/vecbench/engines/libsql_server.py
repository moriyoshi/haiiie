"""libSQL ( Turso, github.com/tursodatabase/libsql ) as its official server, sqld.

The adapter downloads the pinned `libsql-server` release binary for this platform
( sha256-checked ), starts its own sqld on a free loopback port with a fresh data
directory inside the work directory, and stops it on close. It speaks the server's
HTTP pipeline API ( `/v2/pipeline` ) with the standard library over one keep-alive
connection, so no Python binding is involved: the PyPI `libsql` package is stale.

Vectors live in an `F32_BLOB(d)` column and travel as raw little-endian float32
blobs, never as text, so no float round-off enters through the client.

- `index: none` is the exact scan: `order by vector_distance_cos(...) limit k`.
- `index: diskann` creates `libsql_vector_idx` before ingest and searches with
  `vector_top_k`. Its `search_l` is fixed when the index is created, so each
  search_l is its own build. Candidates are re-ordered by exact distance before
  returning, because the runner reads recall@10 from the first ten of a k=100
  result.

Search is one query per HTTP round trip over loopback. As with pgvector, the round
trip is part of what a served deployment pays; it is reported, not subtracted.
"""

from __future__ import annotations

import base64
import hashlib
import http.client
import json
import os
import platform
import shutil
import subprocess
import tarfile
import time
import urllib.request
from pathlib import Path
from typing import Any

import numpy as np

from ..host import REPO, free_port
from .base import Engine, FloatMatrix, FloatVector, IdVector, Params, Phases, Unsupported

RELEASE = "v0.24.32"
# sha256 of the release tarballs, from the release's own .sha256 assets.
ASSETS = {
    "aarch64": ("libsql-server-aarch64-unknown-linux-gnu",
                "37f9eee45b388a30192907ecf4565b93df945c079331657073b5b3caf8bb1cd0"),
}
URL = "https://github.com/tursodatabase/libsql/releases/download/libsql-server-{rel}/{name}.tar.xz"


def local_sqld() -> Path | None:
    """The sqld this run would use without downloading, if there is one."""
    override = os.environ.get("VECBENCH_SQLD")
    if override:
        return Path(override)
    asset = ASSETS.get(platform.machine())
    if asset is None:
        return None
    exe = REPO / "bench" / "work" / "libsql-server" / RELEASE / asset[0] / "sqld"
    return exe if exe.exists() else None


def sqld_binary() -> Path:
    exe = local_sqld()
    if exe is not None:
        return exe
    arch = platform.machine()
    if arch not in ASSETS:
        raise Unsupported(f"no pinned libsql-server release asset for {arch}")
    name, digest = ASSETS[arch]
    root = REPO / "bench" / "work" / "libsql-server" / RELEASE
    exe = root / name / "sqld"
    root.mkdir(parents=True, exist_ok=True)
    tarball = root / f"{name}.tar.xz"
    with urllib.request.urlopen(URL.format(rel=RELEASE, name=name)) as r:
        data = r.read()
    if hashlib.sha256(data).hexdigest() != digest:
        raise RuntimeError("libsql-server release tarball does not match its pinned sha256")
    tarball.write_bytes(data)
    with tarfile.open(tarball) as tf:
        tf.extractall(root, filter="data")
    return exe


def blob(row: FloatVector) -> dict[str, str]:
    raw = np.ascontiguousarray(row, dtype="<f4").tobytes()
    return {"type": "blob", "base64": base64.b64encode(raw).decode()}


class LibsqlServer(Engine):
    name = "libsql"
    conn: http.client.HTTPConnection | None = None
    proc: subprocess.Popen[bytes] | None = None
    data: Path | None = None
    version: str = ""
    fn: str = "vector_distance_cos"

    def _start(self) -> None:
        root = Path(self.workdir)
        if root.exists():
            shutil.rmtree(root)
        root.mkdir(parents=True)
        self.data = root / "data"
        port = free_port()
        log = open(root / "sqld.log", "wb")
        self.proc = subprocess.Popen(
            [str(sqld_binary()), "--db-path", str(self.data), "--http-listen-addr", f"127.0.0.1:{port}",
             "--no-welcome", "--disable-metrics"],
            stdout=log, stderr=subprocess.STDOUT,
        )
        # No read timeout: index builds over a million rows run for a long time.
        self.conn = http.client.HTTPConnection("127.0.0.1", port, timeout=None)
        deadline = time.time() + 60
        while True:
            try:
                self.conn.request("GET", "/version")
                self.version = self.conn.getresponse().read().decode().strip()
                return
            except OSError:
                self.conn.close()
                if time.time() > deadline or self.proc.poll() is not None:
                    raise RuntimeError(f"sqld did not start; see {root / 'sqld.log'}")
                time.sleep(0.1)

    def _pipeline(self, stmts: list[tuple[str, list[dict[str, str]]]]) -> list[Any]:
        if self.conn is None:
            raise RuntimeError("server not started")
        reqs: list[dict[str, Any]] = [{"type": "execute", "stmt": {"sql": s, "args": a}} for s, a in stmts]
        reqs.append({"type": "close"})
        self.conn.request("POST", "/v2/pipeline", json.dumps({"requests": reqs}),
                          {"Content-Type": "application/json"})
        resp = self.conn.getresponse()
        body = json.loads(resp.read())
        if resp.status != 200:
            raise RuntimeError(f"sqld HTTP {resp.status}: {body}")
        out = []
        for r in body["results"][:-1]:
            if r["type"] != "ok":
                raise RuntimeError(f"sqld error: {r.get('error')}")
            out.append(r["response"]["result"])
        return out

    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        if self.metric == "angular":
            self.fn, metric = "vector_distance_cos", "cosine"
        else:
            self.fn, metric = "vector_distance_l2", "l2"
        self.exact = self.params.get("index", "none") == "none"
        self._start()
        phases: Phases = {}
        self._pipeline([(f"create table t(id integer primary key, e F32_BLOB({self.dims}))", [])])
        index_sql = None
        if self.params.get("index", "none") == "diskann":
            opts = [f"'metric={metric}'"]
            for key in ("max_neighbors", "compress_neighbors", "search_l", "insert_l", "alpha"):
                if key in self.params:
                    opts.append(f"'{key}={self.params[key]}'")
            index_sql = f"create index ti on t(libsql_vector_idx(e, {', '.join(opts)}))"
        # The index is created before ingest and maintained per insert, the way
        # libSQL's DiskANN is meant to grow. Creating it over a filled table is
        # one transaction, and sqld's replication log ( which cannot be turned
        # off, and is compacted only between transactions ) reached 139 GB on
        # 100,000 x 384 rows before that build finished.
        if index_sql is not None:
            self._pipeline([(index_sql, [])])
        rows = int(self.params.get("rows_per_statement", 400))
        per_txn = int(self.params.get("statements_per_txn", 25))
        t = time.perf_counter()
        step = rows * per_txn
        for s in range(0, len(base), step):
            stmts: list[tuple[str, list[dict[str, str]]]] = [("begin", [])]
            for lo in range(s, min(s + step, len(base)), rows):
                hi = min(lo + rows, len(base))
                args: list[dict[str, str]] = []
                for i in range(lo, hi):
                    args.append({"type": "integer", "value": str(i)})
                    args.append(blob(base[i]))
                stmts.append(("insert into t(id, e) values " + ",".join(["(?, ?)"] * (hi - lo)), args))
            stmts.append(("commit", []))
            self._pipeline(stmts)
        phases["ingest_s" if index_sql is None else "ingest_and_index_s"] = time.perf_counter() - t
        # No checkpoint phase: sqld refuses `pragma wal_checkpoint` and checkpoints
        # on its own schedule, so bytes on disk include whatever WAL it holds.
        return phases

    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        q = blob(query)
        if self.params.get("index", "none") == "diskann":
            sql = (f"select t.id from vector_top_k('ti', vector32(?), {int(k)}) as v "
                   f"join t on t.rowid = v.id order by {self.fn}(t.e, vector32(?)), t.id")
            args = [q, q]
        else:
            sql = f"select id from t order by {self.fn}(e, vector32(?)), id limit {int(k)}"
            args = [q]
        rows = self._pipeline([(sql, args)])[0]["rows"]
        return np.array([int(r[0]["value"]) for r in rows], dtype=np.int64)

    def bytes_on_disk(self) -> int | None:
        if self.data is None:
            return None
        return sum(f.stat().st_blocks * 512 for f in self.data.rglob("*") if f.is_file())

    def describe(self) -> dict[str, Any]:
        return {"server": self.version, "release": RELEASE, "transport": "HTTP /v2/pipeline, loopback"}

    def close(self) -> None:
        if self.conn is not None:
            self.conn.close()
            self.conn = None
        if self.proc is not None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=60)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
            self.proc = None

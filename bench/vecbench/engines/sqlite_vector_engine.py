"""sqlite-vector ( SQLite AI, github.com/sqliteai/sqlite-vector; PyPI
`sqliteai-vector` ): vectors stored as BLOB columns of an ordinary table, with
an exact full scan and an approximate quantized scan. A separate project from
asg017's sqlite-vec, which has its own adapter.

In-process, one connection over a file database in the work directory, so
search is single-threaded by construction.
"""

from __future__ import annotations

import os
import sqlite3
import time
from pathlib import Path
from typing import Any

import numpy as np

from .base import Engine, FloatMatrix, FloatVector, IdVector, Params, Phases
from .sqlite_vec_engine import fresh_db


class SqliteVector(Engine):
    name = "sqlite-vector"
    conn: sqlite3.Connection | None = None
    path: Path | None = None
    version: str = ""
    mode: str = "full"

    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        import sqlite_vector

        self.path = fresh_db(self.workdir)
        conn = sqlite3.connect(self.path)
        conn.enable_load_extension(True)
        conn.load_extension(os.path.join(os.path.dirname(sqlite_vector.__file__), "binaries", "vector"))
        distance = "COSINE" if self.metric == "angular" else "L2"
        t = time.perf_counter()
        conn.execute("create table t(id integer primary key, v blob)")
        batch = int(self.params.get("batch", 10_000))
        for s in range(0, len(base), batch):
            conn.executemany(
                "insert into t(id, v) values (?, ?)",
                ((s + i + 1, row.tobytes()) for i, row in enumerate(base[s : s + batch])),
            )
        conn.commit()
        phases: Phases = {"ingest_s": time.perf_counter() - t}
        conn.execute(f"select vector_init('t', 'v', 'type=FLOAT32,dimension={self.dims},distance={distance}')")
        self.mode = str(self.params.get("mode", "full"))
        self.exact = self.mode == "full"
        if self.mode == "quantize":
            t = time.perf_counter()
            options = self.params.get("quantize_options")
            if options:
                conn.execute("select vector_quantize('t', 'v', ?)", (str(options),))
            else:
                conn.execute("select vector_quantize('t', 'v')")
            conn.commit()
            phases["quantize_s"] = time.perf_counter() - t
            if self.params.get("preload", True):
                t = time.perf_counter()
                conn.execute("select vector_quantize_preload('t', 'v')")
                phases["preload_s"] = time.perf_counter() - t
        elif self.mode != "full":
            raise ValueError(f"unknown sqlite-vector mode {self.mode}")
        self.conn = conn
        self.version = str(conn.execute("select vector_version()").fetchone()[0])
        return phases

    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        if self.conn is None:
            raise RuntimeError("search before build")
        fn = "vector_full_scan" if self.mode == "full" else "vector_quantize_scan"
        rows = self.conn.execute(
            f"select rowid from {fn}('t', 'v', ?, ?)",
            (np.ascontiguousarray(query, dtype=np.float32).tobytes(), k),
        ).fetchall()
        return np.array([int(r[0]) - 1 for r in rows], dtype=np.int64)

    def bytes_on_disk(self) -> int | None:
        return os.path.getsize(self.path) if self.path is not None else None

    def describe(self) -> dict[str, Any]:
        return {"vector_version": self.version, "mode": self.mode}

    def close(self) -> None:
        if self.conn is not None:
            self.conn.close()
            self.conn = None

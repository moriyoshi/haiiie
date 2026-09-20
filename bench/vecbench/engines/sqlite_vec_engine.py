"""sqlite-vec ( Alex Garcia, github.com/asg017/sqlite-vec; PyPI `sqlite-vec` ):
the vec0 virtual table with brute-force exact KNN. A separate project from
sqliteai's sqlite-vector, which has its own adapter.

In-process, one connection over a file database in the work directory, so
search is single-threaded by construction.
"""

from __future__ import annotations

import os
import shutil
import sqlite3
import time
from pathlib import Path
from typing import Any

import numpy as np

from .base import Engine, FloatMatrix, FloatVector, IdVector, Params, Phases


def fresh_db(workdir: Path) -> Path:
    if workdir.exists():
        shutil.rmtree(workdir)
    workdir.mkdir(parents=True)
    return workdir / "db.sqlite"


class SqliteVec(Engine):
    name = "sqlite-vec"
    exact = True
    conn: sqlite3.Connection | None = None
    path: Path | None = None
    version: str = ""

    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        import sqlite_vec

        self.path = fresh_db(self.workdir)
        conn = sqlite3.connect(self.path)
        conn.enable_load_extension(True)
        sqlite_vec.load(conn)
        metric = "cosine" if self.metric == "angular" else "l2"
        t = time.perf_counter()
        conn.execute(f"create virtual table v using vec0(embedding float[{self.dims}] distance_metric={metric})")
        batch = int(self.params.get("batch", 10_000))
        for s in range(0, len(base), batch):
            conn.executemany(
                "insert into v(rowid, embedding) values (?, ?)",
                ((s + i, row.tobytes()) for i, row in enumerate(base[s : s + batch])),
            )
        conn.commit()
        phases: Phases = {"ingest_s": time.perf_counter() - t}
        self.conn = conn
        self.version = str(conn.execute("select vec_version()").fetchone()[0])
        return phases

    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        if self.conn is None:
            raise RuntimeError("search before build")
        rows = self.conn.execute(
            "select rowid from v where embedding match ? and k = ? order by distance",
            (np.ascontiguousarray(query, dtype=np.float32).tobytes(), k),
        ).fetchall()
        return np.array([int(r[0]) for r in rows], dtype=np.int64)

    def bytes_on_disk(self) -> int | None:
        return os.path.getsize(self.path) if self.path is not None else None

    def describe(self) -> dict[str, Any]:
        return {"vec_version": self.version}

    def close(self) -> None:
        if self.conn is not None:
            self.conn.close()
            self.conn = None

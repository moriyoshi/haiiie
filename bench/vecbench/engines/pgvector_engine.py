"""pgvector in the official container: exact scan, IVFFlat, HNSW.

The adapter starts its own container ( image recorded by id ), stores data on a
bind mount inside the work directory so disk is real, and removes the
container on close. Search runs with parallel workers disabled, one query per
round trip over loopback TCP; the round trip is part of what a pgvector
deployment pays and is reported, not subtracted.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import time
from pathlib import Path
from typing import Any

import numpy as np
import psycopg

from ..host import free_port
from .base import Engine, FloatMatrix, FloatVector, IdVector, Params, Phases

IMAGE = os.environ.get("VECBENCH_PGVECTOR_IMAGE", "pgvector/pgvector:pg17")


def literal(row: FloatVector) -> str:
    return "[" + ",".join(repr(float(x)) for x in row) + "]"


def clear_pgdata(root: Path) -> None:
    # postgres writes as its own uid, so only a container can remove what it wrote
    subprocess.run(["docker", "run", "--rm", "-v", f"{root}:/w", "alpine", "rm", "-rf", "/w/pgdata"], capture_output=True)


class PgVector(Engine):
    name = "pgvector"
    conn: psycopg.Connection[Any] | None = None
    container: str | None = None
    image_id: str = ""
    version: str = ""
    op: str = "<=>"

    def _start(self) -> psycopg.Connection[Any]:
        root = self.workdir
        if root.exists():
            clear_pgdata(root)
            shutil.rmtree(root, ignore_errors=True)
        (root / "pgdata").mkdir(parents=True)
        port = free_port()
        self.container = f"vecbench-pg-{os.getpid()}-{port}"
        subprocess.run(
            ["docker", "run", "-d", "--rm", "--name", self.container, "-e", "POSTGRES_PASSWORD=bench",
             "-p", f"127.0.0.1:{port}:5432", "-v", f"{root / 'pgdata'}:/var/lib/postgresql/data", "--shm-size", "12g",
             IMAGE, "-c", f"shared_buffers={self.params.get('shared_buffers', '4GB')}", "-c", "maintenance_work_mem=8GB",
             "-c", "max_parallel_maintenance_workers=8", "-c", "max_parallel_workers_per_gather=0",
             "-c", "synchronous_commit=off"],
            check=True, capture_output=True,
        )
        self.image_id = subprocess.run(["docker", "inspect", "--format", "{{.Image}}", self.container],
                                       capture_output=True, text=True).stdout.strip()
        deadline = time.time() + 120
        while True:
            try:
                conn: psycopg.Connection[Any] = psycopg.connect(
                    f"host=127.0.0.1 port={port} user=postgres password=bench dbname=postgres", autocommit=True)
                conn.execute("select 1")
                return conn
            except psycopg.OperationalError:
                if time.time() > deadline:
                    raise
                time.sleep(1)

    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        c = self._start()
        self.conn = c
        c.execute("create extension if not exists vector")
        row = c.execute("select extversion from pg_extension where extname = 'vector'").fetchone()
        self.version = str(row[0]) if row else ""
        phases: Phases = {}
        t = time.perf_counter()
        c.execute(f"create table items (id integer primary key, v vector({self.dims}))")
        with c.cursor() as cur, cur.copy("copy items (id, v) from stdin") as copy:
            for i, vec in enumerate(base):
                copy.write_row((i, literal(vec)))
        phases["ingest_s"] = time.perf_counter() - t
        self.op = "<=>" if self.metric == "angular" else "<->"
        opclass = "vector_cosine_ops" if self.metric == "angular" else "vector_l2_ops"
        kind = str(self.params.get("index", "none"))
        self.exact = kind == "none"
        t = time.perf_counter()
        if kind == "ivfflat":
            c.execute(f"create index on items using ivfflat (v {opclass}) with (lists = {int(self.params['lists'])})")
        elif kind == "hnsw":
            c.execute(f"create index on items using hnsw (v {opclass}) with (m = {int(self.params.get('m', 16))}, "
                      f"ef_construction = {int(self.params.get('ef_construction', 64))})")
        elif kind != "none":
            raise ValueError(f"unknown pgvector index {kind}")
        phases["index_s"] = time.perf_counter() - t
        c.execute("vacuum analyze items")
        if self.exact:
            c.execute("set enable_indexscan = off")
        return phases

    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        if self.conn is None:
            raise RuntimeError("search before build")
        if "probes" in search_params:
            self.conn.execute(f"set ivfflat.probes = {int(search_params['probes'])}")
        if "ef_search" in search_params:
            self.conn.execute(f"set hnsw.ef_search = {int(search_params['ef_search'])}")
        rows = self.conn.execute(f"select id from items order by v {self.op} %s::vector limit %s", (literal(query), k)).fetchall()
        return np.array([int(r[0]) for r in rows], dtype=np.int64)

    def bytes_on_disk(self) -> int | None:
        if self.conn is None:
            return None
        row = self.conn.execute("select pg_total_relation_size('items')").fetchone()
        return int(row[0]) if row else None

    def describe(self) -> dict[str, Any]:
        return {"pgvector": self.version, "image": IMAGE, "image_id": self.image_id, "transport": "TCP loopback"}

    def close(self) -> None:
        if self.conn is not None:
            self.conn.close()
            self.conn = None
        if self.container is not None:
            subprocess.run(["docker", "rm", "-f", self.container], capture_output=True)
            self.container = None
            # Size was recorded after build; leaving container-owned files behind
            # only makes the work directory undeletable by the user.
            clear_pgdata(self.workdir)

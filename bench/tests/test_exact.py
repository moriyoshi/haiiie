"""Harness self-check on tiny data: every exact engine must reproduce numpy
brute force, and haiiie's stored-code engines must return k distinct valid ids.
pgvector is skipped when Docker is unavailable; libsql is skipped unless its
pinned server binary is already in work/ ( or VECBENCH_SQLD is set ), so the
self-check never downloads."""

import shutil
import subprocess
from pathlib import Path
from typing import Any

import numpy as np
import pytest

from vecbench import datasets
from vecbench.datasets import Dataset, IdMatrix
from vecbench.engines import ENGINES


def brute(ds: Dataset, k: int) -> IdMatrix:
    order: IdMatrix = np.argsort(-(ds.base @ ds.queries.T).T, axis=1, kind="stable")[:, :k].astype(np.int64)
    return order


@pytest.fixture(scope="module")
def ds() -> Dataset:
    return datasets.synthetic(n=3000, nq=20, dims=32)


def sqld_ok() -> bool:
    from vecbench.engines.libsql_server import local_sqld

    return local_sqld() is not None


def docker_ok() -> bool:
    return shutil.which("docker") is not None and subprocess.run(["docker", "info"], capture_output=True).returncode == 0


@pytest.mark.parametrize("name,params", [
    ("faiss", {"index": "flat"}), ("sqlite-vec", {}), ("sqlite-vector", {"mode": "full"}),
    pytest.param("pgvector", {"index": "none"}, marks=pytest.mark.skipif(not docker_ok(), reason="no docker")),
    pytest.param("libsql", {"index": "none"}, marks=pytest.mark.skipif(not sqld_ok(), reason="no sqld binary")),
])
def test_exact_engines_match_brute_force(tmp_path: Path, ds: Dataset, name: str, params: dict[str, Any]) -> None:
    e = ENGINES[name](tmp_path / name, ds.metric, ds.dims, params)
    try:
        e.build(ds.base, ds.fit)
        want = brute(ds, 10)
        for i, q in enumerate(ds.queries):
            got = e.search(q, 10, {})
            assert set(got.tolist()) == set(want[i].tolist()), (name, i)
    finally:
        e.close()


@pytest.mark.parametrize("name,params", [
    ("haiiie-residual", {}), ("haiiie-scaled", {"bits": 8}), ("haiiie-scaled", {"bits": 12}),
])
def test_haiiie_engines_return_valid_ids(tmp_path: Path, ds: Dataset, name: str, params: dict[str, Any]) -> None:
    e = ENGINES[name](tmp_path / "h", ds.metric, ds.dims, params)
    try:
        e.build(ds.base, ds.fit)
        for q in ds.queries[:5]:
            got = e.search(q, 10, {})
            assert len(set(got.tolist())) == 10 and got.min() >= 0 and got.max() < len(ds.base)
    finally:
        e.close()


@pytest.mark.parametrize("bits", [8, 12])
def test_batched_stored_code_matches_single_query(tmp_path: Path, ds: Dataset, bits: int) -> None:
    from vecbench import runner

    e = ENGINES["haiiie-scaled"](tmp_path / "s", ds.metric, ds.dims, {"bits": bits})
    try:
        e.build(ds.base, ds.fit)
        reference = []
        for q in ds.queries:
            one = e.stored_code_scores(q[None, :], 10, {"threads": 1})
            assert one is not None
            reference.append((one[0][0], one[1][0]))
        for params in ({"batch": 8, "threads": 8}, {"batch": 16, "threads": 1}):
            parity = runner.stored_code_parity(e, ds, len(ds.queries), 10, params, reference)
            assert parity is not None and parity["mismatched_queries"] == 0, (bits, params, parity)
    finally:
        e.close()


def test_faiss_batch_matches_single_query(tmp_path: Path, ds: Dataset) -> None:
    e = ENGINES["faiss"](tmp_path / "f", ds.metric, ds.dims, {"index": "flat"})
    try:
        e.build(ds.base, ds.fit)
        got = e.search_batch(ds.queries, 10, {"batch": len(ds.queries), "threads": 4})
        for i, q in enumerate(ds.queries):
            assert got[i].tolist() == e.search(q, 10, {}).tolist()
    finally:
        e.close()


def test_miracl_sample_is_deterministic_and_keeps_positives(tmp_path: Path) -> None:
    import gzip
    import json as _json

    from vecbench import miracl

    shards = []
    for s in range(3):
        p = tmp_path / f"docs-{s}.jsonl.gz"
        with gzip.open(p, "wb") as f:
            for i in range(200):
                f.write(_json.dumps({"docid": f"{s}#{i}", "title": "t", "text": "x"}).encode() + b"\n")
        shards.append(p)
    positives = {"0#3", "2#199", "1#50"}
    a, ca = miracl.sample(shards, positives, 50, 7)
    b, _ = miracl.sample(shards, positives, 50, 7)
    c, _ = miracl.sample(shards, positives, 50, 8)
    assert a == b and a != c
    ids = [_json.loads(r)["docid"] for r in a]
    assert positives <= set(ids) and len(ids) == len(set(ids)) == 50 + ca["positives_added"]
    assert ca["corpus_passages"] == 600

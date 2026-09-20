"""Real gRPC and WAL round trip, enabled with HAIIIED_BIN."""

from __future__ import annotations

import os
import socket
import subprocess
import time
from pathlib import Path

import grpc
import numpy as np
import pytest

from haiiie import BinaryIndex, term


def _free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def _start(binary: str, data: Path, port: int, *, create: bool) -> subprocess.Popen[bytes]:
    command = [binary, "--data-dir", str(data), "--namespace", "1", "--listen", f"127.0.0.1:{port}"]
    if create:
        command += ["--create-dims", "72"]
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    target = f"127.0.0.1:{port}"
    for _ in range(100):
        if process.poll() is not None:
            raise AssertionError(f"haiiied exited: {process.stderr.read().decode()}")
        try:
            with BinaryIndex.connect(target, timeout=0.2):
                return process
        except grpc.RpcError:
            time.sleep(0.05)
    process.terminate()
    raise AssertionError("haiiied did not become ready")


def _stop(process: subprocess.Popen[bytes]) -> None:
    process.terminate()
    try:
        process.communicate(timeout=10)
    except subprocess.TimeoutExpired:
        process.kill()
        process.communicate(timeout=10)


@pytest.mark.skipif(not os.environ.get("HAIIIED_BIN"), reason="set HAIIIED_BIN for real server test")
def test_real_server_matches_faiss_and_reopens(tmp_path: Path) -> None:
    faiss = pytest.importorskip("faiss")
    binary = os.environ["HAIIIED_BIN"]
    data = tmp_path / "db"
    port = _free_port()
    process = _start(binary, data, port, create=True)
    codes = np.array(
        [
            [0] * 9,
            [1] + [0] * 8,
            [255] * 9,
            [0] * 8 + [1],
            [0] * 8 + [128],
        ],
        dtype=np.uint8,
    )
    queries = np.array([[3] + [0] * 8, [0] * 8 + [3]], dtype=np.uint8)
    try:
        with BinaryIndex.connect(f"127.0.0.1:{port}") as index:
            index.add_with_ids(codes, np.arange(len(codes), dtype=np.int64), terms=[(7,), (), (), (), ()])
            assert index.ntotal == 5
            actual_distance, actual_ids = index.search(queries, 8)
            faiss_index = faiss.IndexBinaryFlat(72)
            faiss_index.add(codes)
            expected_distance, expected_ids = faiss_index.search(queries, 8)
            np.testing.assert_array_equal(actual_distance, expected_distance)
            np.testing.assert_array_equal(actual_ids, expected_ids)
            filtered_distance, filtered_ids = index.search(queries[:1], 3, filter=term(7))
            assert filtered_ids.tolist() == [[0, -1, -1]]
            assert filtered_distance[0, 0] == int.from_bytes(bytes([3]), "little").bit_count()
            # Stable IDs are not renumbered on deletion, and a fresh re-put
            # restores the original full result set.
            index.delete(np.array([4], dtype=np.int64))
            assert index.ntotal == 4
            assert 4 not in index.search(queries[:1], 5)[1][0]
            index.add_with_ids(codes[4:5], np.array([4], dtype=np.int64))
            assert index.ntotal == 5
    finally:
        _stop(process)
    port = _free_port()
    process = _start(binary, data, port, create=False)
    try:
        with BinaryIndex.connect(f"127.0.0.1:{port}") as index:
            assert index.ntotal == 5
            reopened_distance, reopened_ids = index.search(queries, 8)
            np.testing.assert_array_equal(reopened_distance, expected_distance)
            np.testing.assert_array_equal(reopened_ids, expected_ids)
    finally:
        _stop(process)

"""Embedded residual ingest/search through the public Python boundary."""

from __future__ import annotations

import hashlib
from pathlib import Path
import struct

import numpy as np
import pytest

from haiiie import ResidualIndex, id_range, term
from haiiie.client import PartialIngestError


_DIMS = 4
_SIGNS = 500
_OFFSET = 5000
_STEP = 1e-7


def _model(path: Path, *, tweak: bool = False, dims: int = _DIMS) -> None:
    encoder = np.zeros((_SIGNS, dims), dtype="<f4")
    for sign in range(_SIGNS):
        encoder[sign, sign % dims] = np.float32(0.001 + (sign % 7) * 0.0001)
    if tweak:
        encoder[0, 0] = np.float32(0.002)
    decoder = np.zeros((_SIGNS, dims), dtype="<i2")
    decoder[0, 0] = 1
    decoder[1:, 0] = 2
    prefix = struct.pack("<8sHHHHI", b"haiir500", 1, _SIGNS, 12, 0, dims)
    suffix = struct.pack("<qd", _OFFSET, _STEP)
    coefficients = encoder.tobytes() + decoder.tobytes()
    identity = hashlib.sha256(prefix + suffix + coefficients).digest()
    path.write_bytes(prefix + identity + suffix + coefficients)


def _score(document: np.ndarray, query: np.ndarray) -> int:
    """Slow scalar construction of the fixed model's signs, norm and query key."""
    residual = (document.astype(np.float64) / np.linalg.norm(document.astype(np.float64))).astype(
        np.float32
    )
    signs = []
    for sign in range(_SIGNS):
        component = sign % _DIMS
        coefficient = np.float32(0.001 + (sign % 7) * 0.0001)
        positive = bool(np.float32(residual[component] * coefficient) >= 0)
        signs.append(positive)
        residual[component] = np.float32(
            residual[component] - np.float32((1 if positive else -1) * coefficient)
        )
    decoded_first = sum((1 if positive else -1) * (1 if sign == 0 else 2)
                        for sign, positive in enumerate(signs))
    norm_code = int(np.clip(np.rint(1.0 / abs(decoded_first) / _STEP - _OFFSET), 0, 4095))
    normalized_query = (query.astype(np.float64) / np.linalg.norm(query.astype(np.float64))).astype(
        np.float32
    )
    quantized_first = int(np.rint(float(normalized_query[0]) * 32767.0))
    dot = sum((1 if positive else -1) * quantized_first * (1 if sign == 0 else 2)
              for sign, positive in enumerate(signs))
    return dot * (_OFFSET + norm_code)


def test_residual_exact_scores_filters_and_reopen(tmp_path: Path) -> None:
    path = tmp_path / "db"
    model = tmp_path / "model.bin"
    _model(model)
    vectors = np.array([
        [1, 0, 0, 0],
        [-1, 0, 0, 0],
        [0, 1, 0, 0],
        [0, 0, 1, 0],
        [1, 1, 0, 0],
    ], dtype=np.float32)
    ids = np.array([10, 20, 30, 40, 50], dtype=np.int64)
    queries = np.array([[1, 0, 0, 0], [-1, 0, 0, 0]], dtype=np.float32)
    expected = [
        sorted(((doc_id, _score(document, query)) for doc_id, document in zip(ids, vectors)),
               key=lambda pair: (-pair[1], pair[0]))
        for query in queries
    ]
    with ResidualIndex.open_local(path, model, create=True) as index:
        assert index.d == _DIMS and index.code_size == 64 and index.ntotal == 0
        index.add_with_ids(vectors, ids, terms=[(7,), (8,), (7, 8), (), (7,)], chunk_size=2)
        assert index.ntotal == len(ids)
        scores, labels = index.search(queries, 6)
        for row, ordered in enumerate(expected):
            assert labels[row, :5].tolist() == [doc_id for doc_id, _ in ordered]
            assert scores[row, :5].tolist() == [score for _, score in ordered]
            assert labels[row, 5] == -1
            assert scores[row, 5] == np.iinfo(np.int64).min
        selected = term(7) & id_range(0, 50)
        filtered_scores, filtered_ids = index.search(queries[[0]], 5, filter=selected)
        want = [pair for pair in expected[0] if pair[0] in {10, 30}]
        assert filtered_ids[0, :2].tolist() == [doc_id for doc_id, _ in want]
        assert filtered_scores[0, :2].tolist() == [score for _, score in want]
        index.delete(np.array([10], dtype=np.int64))
        index.checkpoint()
    with ResidualIndex.open_local(path, model) as reopened:
        assert reopened.ntotal == 4
        scores, labels = reopened.search(queries[[0]], 5)
        assert labels[0, :4].tolist() == [doc_id for doc_id, _ in expected[0] if doc_id != 10]
        assert scores[0, :4].tolist() == [score for doc_id, score in expected[0] if doc_id != 10]
        assert labels[0, 4] == -1
        with pytest.raises(PartialIngestError):
            reopened.add_with_ids(np.zeros((1, _DIMS), dtype=np.float32), np.array([80]))
        assert reopened.ntotal == 4
    wrong_model = tmp_path / "wrong.bin"
    _model(wrong_model, tweak=True)
    with pytest.raises(ValueError, match="model"):
        ResidualIndex.open_local(path, wrong_model)
    with pytest.raises(RuntimeError):
        ResidualIndex.open_local(path, model, create=True)


def test_residual_rejects_wrong_dtype_width_and_duplicate_ids(tmp_path: Path) -> None:
    model = tmp_path / "model.bin"
    _model(model)
    with ResidualIndex.open_local(tmp_path / "db", model, create=True) as index:
        with pytest.raises(TypeError, match="float32"):
            index.add_with_ids(np.ones((1, _DIMS), dtype=np.float64), np.array([1]))
        with pytest.raises(ValueError, match="shape"):
            index.search(np.ones((1, _DIMS + 1), dtype=np.float32), 1)
        with pytest.raises(ValueError, match="duplicate"):
            index.add_with_ids(np.ones((2, _DIMS), dtype=np.float32), np.array([1, 1]))
        assert index.ntotal == 0


def test_residual_parallel_search_preserves_exact_rankings(tmp_path: Path) -> None:
    model = tmp_path / "model.bin"
    _model(model)
    rows = 32_768
    rng = np.random.default_rng(8021)
    vectors = rng.standard_normal((rows, _DIMS), dtype=np.float32)
    ids = np.arange(rows, dtype=np.int64)
    queries = np.array([[1, 0, 0, 0], [0, -1, 0, 0]], dtype=np.float32)
    with ResidualIndex.open_local(tmp_path / "db", model, create=True) as index:
        index.add_with_ids(vectors, ids, chunk_size=1024)
        serial = index.search(queries, 64, threads=1)
        parallel = index.search(queries, 64, threads=8)
        np.testing.assert_array_equal(parallel[0], serial[0])
        np.testing.assert_array_equal(parallel[1], serial[1])


def test_residual_search_validates_thread_count(tmp_path: Path) -> None:
    model = tmp_path / "model.bin"
    _model(model)
    with ResidualIndex.open_local(tmp_path / "db", model, create=True) as index:
        query = np.array([[1, 0, 0, 0]], dtype=np.float32)
        for invalid in (0, -1, True, 1.5):
            with pytest.raises(ValueError, match="threads"):
                index.search(query, 1, threads=invalid)


def test_residual_aligned_tile_and_point_overwrite(tmp_path: Path) -> None:
    model = tmp_path / "model.bin"
    _model(model)
    path = tmp_path / "db"
    inputs = np.tile(np.array([[1, 0, 0, 0], [-1, 0, 0, 0]], dtype=np.float32), (64, 1))
    ids = np.arange(128, dtype=np.int64)
    query = np.array([[1, 0, 0, 0]], dtype=np.float32)
    with ResidualIndex.open_local(path, model, create=True) as index:
        # A fresh aligned 128-row run is one complete forward chunk and takes
        # the native packed-tile path. The overwrite takes the point path.
        index.add_with_ids(inputs, ids, chunk_size=128)
        index.add_with_ids(np.array([[-1, 0, 0, 0]], dtype=np.float32), np.array([0]))
        index.checkpoint()
    with ResidualIndex.open_local(path, model) as index:
        assert index.ntotal == 128
        scores, labels = index.search(query, 128)
        replacement = np.array([-1, 0, 0, 0], dtype=np.float32)
        want = sorted(
            ((int(doc_id), _score(replacement if doc_id == 0 else vector, query[0]))
             for doc_id, vector in zip(ids, inputs)),
            key=lambda pair: (-pair[1], pair[0]),
        )
        assert labels[0].tolist() == [doc_id for doc_id, _ in want]
        assert scores[0].tolist() == [score for _, score in want]


def test_residual_failed_later_chunk_keeps_only_committed_prefix(tmp_path: Path) -> None:
    model = tmp_path / "model.bin"
    _model(model)
    vectors = np.array([[1, 0, 0, 0], [0, 0, 0, 0], [-1, 0, 0, 0]], dtype=np.float32)
    with ResidualIndex.open_local(tmp_path / "db", model, create=True) as index:
        with pytest.raises(PartialIngestError):
            index.add_with_ids(vectors, np.array([1, 2, 3]), chunk_size=1)
        assert index.ntotal == 1
        assert index.search(vectors[[0]], 3)[1][0].tolist() == [1, -1, -1]


def test_residual_512_dimension_codec_round_trips(tmp_path: Path) -> None:
    model = tmp_path / "model.bin"
    _model(model, dims=512)
    path = tmp_path / "db"
    vectors = np.zeros((2, 512), dtype=np.float32)
    vectors[0, 0] = 1
    vectors[1, 0] = -1
    with ResidualIndex.open_local(path, model, create=True) as index:
        assert index.d == 512
        index.add_with_ids(vectors, np.array([4, 8], dtype=np.int64))
        before = index.search(vectors, 3)
        index.checkpoint()
    with ResidualIndex.open_local(path, model) as index:
        after = index.search(vectors, 3)
        assert np.array_equal(after[0], before[0])
        assert np.array_equal(after[1], before[1])
        assert set(after[1][0, :2]) == {4, 8}

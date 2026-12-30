"""Fitted signed-byte rows against an independent integer-score oracle."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest

from haiiie import Scaled8Index, term


def _expected(vectors: np.ndarray, queries: np.ndarray, model: Path) -> np.ndarray:
    data = model.read_bytes()
    dims = int.from_bytes(data[8:12], "little")
    ranges = np.frombuffer(data, dtype="<u8", offset=12, count=dims).astype(np.float64) / 2**32
    x = vectors.astype(np.float64)
    q = queries.astype(np.float64)
    x /= np.linalg.norm(x, axis=1)[:, None]
    q /= np.linalg.norm(q, axis=1)[:, None]
    codes = np.rint(np.clip(x / ranges, -1, 1) * 127).astype(np.int64)
    weights = np.rint(q * ranges / 127 * 1_000_000_000).astype(np.int64)
    return weights @ codes.T


def test_scaled8_fit_reopen_filter_and_exact_scores(tmp_path: Path) -> None:
    db = tmp_path / "db"
    model = tmp_path / "scale.s8"
    vectors = np.array(
        [[1, 2, 3, 4, 5, 6, 7], [-4, 2, 1, -3, 5, 2, 6],
         [7, 6, 5, 4, 3, 2, 1], [0, 0, 0, 0, 0, 0, 1]],
        dtype=np.float32,
    )
    queries = np.array([[1, 2, 3, 4, 5, 6, 7], [7, 6, 5, 4, 3, 2, 1]], dtype=np.float32)
    ids = np.array([10, 20, 30, 40], dtype=np.int64)
    Scaled8Index.fit_model(vectors, model)
    expected = _expected(vectors, queries, model)
    with Scaled8Index.open_local(db, model, create=True) as index:
        assert index.code_size == 7
        index.add_with_ids(vectors, ids, terms=[[5], [], [5], []])
        scores, labels = index.search(queries, 4)
        for qi in range(2):
            order = sorted(range(4), key=lambda j: (-expected[qi, j], ids[j]))
            np.testing.assert_array_equal(labels[qi], ids[order])
            np.testing.assert_array_equal(scores[qi], expected[qi, order])
        filtered_scores, filtered_labels = index.search(queries[:1], 2, filter=term(5))
        assert set(filtered_labels[0]) == {10, 30}
        for score, doc_id in zip(filtered_scores[0], filtered_labels[0]):
            assert score == expected[0, np.where(ids == doc_id)[0][0]]
        index.checkpoint()

    with Scaled8Index.open_local(db, model) as reopened:
        scores_again, labels_again = reopened.search(queries, 4)
        np.testing.assert_array_equal(scores_again, scores)
        np.testing.assert_array_equal(labels_again, labels)
        assert reopened.ntotal == 4

    other = tmp_path / "other.s8"
    Scaled8Index.fit_model(vectors[1:], other)
    with pytest.raises(ValueError, match="different scaled model"):
        Scaled8Index.open_local(db, other)


@pytest.mark.parametrize("count", [1, 15, 16, 17, 32])
def test_scaled8_batch_workers_match_serial_and_integer_oracle(tmp_path: Path, count: int) -> None:
    docs = np.array(
        [[(i * 17 + j * 29) % 43 - 21 for j in range(17)] for i in range(129)],
        dtype=np.float32,
    )
    queries = docs[(np.arange(count) * 7) % len(docs)].copy()
    ids = np.arange(len(docs), dtype=np.int64)
    model = tmp_path / "scale.s8"
    Scaled8Index.fit_model(docs, model)
    with Scaled8Index.open_local(tmp_path / "db", model, create=True) as index:
        index.add_with_ids(docs, ids, terms=[[5] if i % 5 == 0 else [] for i in ids])
        serial_scores, serial_ids = index.search(queries, 20, threads=1)
        batch_scores, batch_ids = index.search(queries, 20, threads=8)
        np.testing.assert_array_equal(batch_scores, serial_scores)
        np.testing.assert_array_equal(batch_ids, serial_ids)
        expected = _expected(docs, queries, model)
        for qi in range(len(queries)):
            order = sorted(range(len(ids)), key=lambda j: (-expected[qi, j], ids[j]))[:20]
            np.testing.assert_array_equal(batch_ids[qi], ids[order])
            np.testing.assert_array_equal(batch_scores[qi], expected[qi, order])
        filtered_serial = index.search(queries, 8, filter=term(5), threads=1)
        filtered_parallel = index.search(queries, 8, filter=term(5), threads=8)
        for serial, parallel in zip(filtered_serial, filtered_parallel):
            np.testing.assert_array_equal(parallel, serial)
        index.delete(np.array([0, 43, 86], dtype=np.int64))
        index.checkpoint()
    with Scaled8Index.open_local(tmp_path / "db", model) as reopened:
        scores, labels = reopened.search(queries, 20)
        remaining = [j for j in range(len(ids)) if j not in {0, 43, 86}]
        for qi in range(len(queries)):
            order = sorted(remaining, key=lambda j: (-expected[qi, j], ids[j]))[:20]
            np.testing.assert_array_equal(labels[qi], ids[order])
            np.testing.assert_array_equal(scores[qi], expected[qi, order])

"""Fitted signed twelve-bit rows against an independent integer-score oracle."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest

from haiiie import Scaled12Index, term


def _expected(vectors: np.ndarray, queries: np.ndarray, model: Path) -> np.ndarray:
    data = model.read_bytes()
    dims = int.from_bytes(data[8:12], "little")
    ranges = np.frombuffer(data, dtype="<u8", offset=12, count=dims).astype(np.float64) / 2**32
    x = vectors.astype(np.float64)
    q = queries.astype(np.float64)
    x /= np.linalg.norm(x, axis=1)[:, None]
    q /= np.linalg.norm(q, axis=1)[:, None]
    codes = np.rint(np.clip(x / ranges, -1, 1) * 2047).astype(np.int64)
    weights = np.rint(q * ranges / 2047 * 1_000_000_000).astype(np.int64)
    return weights @ codes.T


def test_scaled12_fit_reopen_filter_and_exact_scores(tmp_path: Path) -> None:
    db = tmp_path / "db"
    model = tmp_path / "scale.s8"
    vectors = np.array(
        [[1, 2, 3, 4, 5, 6, 7], [-4, 2, 1, -3, 5, 2, 6],
         [7, 6, 5, 4, 3, 2, 1], [0, 0, 0, 0, 0, 0, 1]],
        dtype=np.float32,
    )
    queries = np.array([[1, 2, 3, 4, 5, 6, 7], [7, 6, 5, 4, 3, 2, 1]], dtype=np.float32)
    ids = np.array([10, 20, 30, 40], dtype=np.int64)
    Scaled12Index.fit_model(vectors, model)
    expected = _expected(vectors, queries, model)
    with Scaled12Index.open_local(db, model, create=True) as index:
        assert index.code_size == 11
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

    with Scaled12Index.open_local(db, model) as reopened:
        scores_again, labels_again = reopened.search(queries, 4)
        np.testing.assert_array_equal(scores_again, scores)
        np.testing.assert_array_equal(labels_again, labels)
        assert reopened.ntotal == 4

    other = tmp_path / "other.s8"
    Scaled12Index.fit_model(vectors[1:], other)
    with pytest.raises(ValueError, match="different scaled model"):
        Scaled12Index.open_local(db, other)


@pytest.mark.parametrize("count", [1, 7, 8, 15, 16, 17, 32])
def test_scaled12_batch_workers_match_serial_and_integer_oracle(tmp_path: Path, count: int) -> None:
    docs = np.array(
        [[(i * 17 + j * 29) % 43 - 21 for j in range(17)] for i in range(129)],
        dtype=np.float32,
    )
    queries = docs[(np.arange(count) * 7) % len(docs)].copy()
    ids = np.arange(len(docs), dtype=np.int64)
    model = tmp_path / "scale.s12"
    Scaled12Index.fit_model(docs, model)
    with Scaled12Index.open_local(tmp_path / "db", model, create=True) as index:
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
    with Scaled12Index.open_local(tmp_path / "db", model) as reopened:
        scores, labels = reopened.search(queries, 20)
        remaining = [j for j in range(len(ids)) if j not in {0, 43, 86}]
        for qi in range(len(queries)):
            order = sorted(remaining, key=lambda j: (-expected[qi, j], ids[j]))[:20]
            np.testing.assert_array_equal(labels[qi], ids[order])
            np.testing.assert_array_equal(scores[qi], expected[qi, order])


def test_scaled12_wide_short_batches_survive_reopen_and_live_row_deletion(tmp_path: Path) -> None:
    # Cross the measured one-worker geometry and live-row boundary. Sparse IDs
    # make highest-ID an invalid substitute for live cardinality; repeated rows
    # also require stable ID ordering for ties.
    rng = np.random.default_rng(20261015)
    base = rng.normal(size=(257, 384)).astype(np.float32)
    docs = base[np.arange(8193) % len(base)]
    queries = base[:16].copy()
    ids = np.arange(len(docs), dtype=np.int64) * 3 + 65000
    model = tmp_path / "scale.s12"
    Scaled12Index.fit_model(base, model)
    expected = _expected(docs, queries, model)
    terms = [[5] if i % 5 == 0 else [] for i in range(len(ids))]
    db = tmp_path / "db"
    with Scaled12Index.open_local(db, model, create=True) as index:
        index.add_with_ids(docs, ids, terms=terms)
        index.checkpoint()

    def assert_hits(index: Scaled12Index, remaining: list[int]) -> None:
        for count in (7, 8, 15, 16):
            oracle_order = np.array([
                sorted(remaining, key=lambda j: (-expected[qi, j], ids[j]))[:20]
                for qi in range(count)
            ])
            oracle_scores = np.take_along_axis(expected[:count], oracle_order, axis=1)
            for workers in (1, 8):
                scores, labels = index.search(queries[:count], 20, threads=workers)
                np.testing.assert_array_equal(scores, oracle_scores)
                np.testing.assert_array_equal(labels, ids[oracle_order])
        admitted = [j for j in remaining if j % 5 == 0]
        order = np.array([
            sorted(admitted, key=lambda j: (-expected[qi, j], ids[j]))[:20]
            for qi in range(8)
        ])
        for workers in (1, 8):
            scores, labels = index.search(queries[:8], 20, filter=term(5), threads=workers)
            np.testing.assert_array_equal(labels, ids[order])
            np.testing.assert_array_equal(scores, np.take_along_axis(expected[:8], order, axis=1))

    with Scaled12Index.open_local(db, model) as index:
        assert index.ntotal == 8193
        assert_hits(index, list(range(len(ids))))
        index.delete(ids[:2])
        index.checkpoint()
    with Scaled12Index.open_local(db, model) as reopened:
        assert reopened.ntotal == 8191
        assert_hits(reopened, list(range(2, len(ids))))


@pytest.mark.parametrize("threads", [1, 8])
def test_progressive_format_exact_scores_filters_mutations_and_reopen(tmp_path: Path, threads: int) -> None:
    rng = np.random.default_rng(907)
    docs = rng.normal(size=(129, 384)).astype(np.float32)
    queries = docs[:17].copy()
    ids = np.arange(129, dtype=np.int64) * 43
    ids[-2:] = [65535, 65536]
    model = tmp_path / "progressive.model"
    Scaled12Index.fit_model(docs, model)
    expected = _expected(docs, queries, model)
    db = tmp_path / "progressive"
    with Scaled12Index.open_local(db, model, create=True, progressive=True) as index:
        index.add_with_ids(docs, ids, terms=[[5] if i % 8 == 0 else [] for i in range(len(ids))])
        scores, labels = index.search(queries, 20, threads=threads)
        for qi in range(len(queries)):
            order = sorted(range(len(ids)), key=lambda j: (-expected[qi, j], ids[j]))[:20]
            np.testing.assert_array_equal(labels[qi], ids[order])
            np.testing.assert_array_equal(scores[qi], expected[qi, order])
        fs, fi = index.search(queries, 20, filter=~term(5), threads=threads)
        for qi in range(len(queries)):
            order = sorted((j for j in range(len(ids)) if j % 8), key=lambda j: (-expected[qi, j], ids[j]))[:20]
            np.testing.assert_array_equal(fi[qi], ids[order])
            np.testing.assert_array_equal(fs[qi], expected[qi, order])
        index.delete(ids[:2])
        index.add_with_ids(docs[2:3], ids[:1])
        index.checkpoint()
        final_scores, final_ids = index.search(queries, 20, threads=threads)
        assert not np.any(final_ids == ids[1])
        assert index.ntotal == 128
    with Scaled12Index.open_local(db, model, progressive=True) as reopened:
        again_scores, again_ids = reopened.search(queries, 20, threads=threads)
        np.testing.assert_array_equal(again_ids, final_ids)
        np.testing.assert_array_equal(again_scores, final_scores)
    with pytest.raises(RuntimeError):
        Scaled12Index.open_local(db, model)
    packed = tmp_path / "packed"
    with Scaled12Index.open_local(packed, model, create=True):
        pass
    with pytest.raises(RuntimeError):
        Scaled12Index.open_local(packed, model, progressive=True)


def test_progressive_requires_384_coordinates(tmp_path: Path) -> None:
    model = tmp_path / "small.s12"
    Scaled12Index.fit_model(np.ones((2, 17), dtype=np.float32), model)
    with pytest.raises(ValueError, match="17 coordinates"):
        Scaled12Index.open_local(tmp_path / "small", model, create=True, progressive=True)

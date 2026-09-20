"""Embedded Python boundary: native write, strict search, and reopen."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest

from haiiie import BinaryIndex, id_range, ids, match_all, match_none, term


def test_embedded_exact_search_filters_and_reopen(tmp_path: Path) -> None:
    path = tmp_path
    codes = np.array(
        [
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0, 0, 128],
            [255, 0, 0, 0, 0, 0, 0, 0, 0],
        ],
        dtype=np.uint8,
    )
    doc_ids = np.array([4, 8, 12, 16], dtype=np.int64)
    with BinaryIndex.open_local(path, create_dims=72) as index:
        assert index.d == 72 and index.ntotal == 0
        index.add_with_ids(codes, doc_ids, terms=[(7,), (8,), (7, 8), ()], chunk_size=2)
        assert index.ntotal == 4
        queries = codes[[0, 2]]
        distances, labels = index.search(queries, 5)
        for row, query in enumerate(queries):
            scores = np.unpackbits(np.bitwise_xor(codes, query), axis=1).sum(axis=1)
            order = sorted(range(4), key=lambda i: (int(scores[i]), int(doc_ids[i])))
            assert labels[row, :4].tolist() == doc_ids[order].tolist()
            assert distances[row, :4].tolist() == scores[order].tolist()
            assert labels[row, 4] == -1
            assert distances[row, 4] == np.iinfo(np.int32).max
        selected = (term(7) & ids([4, 12])) | ~id_range(0, 17)
        assert index.search(codes[[0]], 4, filter=selected)[1][0].tolist() == [4, 12, -1, -1]
        assert index.search(codes[[0]], 1, filter=match_none())[1][0, 0] == -1
        assert index.search(codes[[0]], 1, filter=match_all())[1][0, 0] == 4
        index.delete(np.array([4], dtype=np.int64))
        index.checkpoint()
    with BinaryIndex.open_local(path) as reopened:
        assert reopened.ntotal == 3
        assert reopened.search(codes[[0]], 2, filter=term(7))[1][0].tolist() == [12, -1]
        reopened.add_with_ids(codes[[0]], np.array([4], dtype=np.int64))
        assert reopened.ntotal == 4
    with pytest.raises(Exception):
        BinaryIndex.open_local(path, create_dims=72)


def test_embedded_rejects_invalid_namespace_and_width(tmp_path: Path) -> None:
    with pytest.raises(ValueError, match="namespace"):
        BinaryIndex.open_local(tmp_path, namespace=256)
    with pytest.raises(ValueError, match="create_dims"):
        BinaryIndex.open_local(tmp_path, create_dims=7)

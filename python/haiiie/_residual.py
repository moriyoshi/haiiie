"""Embedded exact search over a model-bound 64-byte residual code."""

from __future__ import annotations

from collections.abc import Iterable, Sequence
import json
from operator import index as integer_index
from os import PathLike, fspath

import numpy as np

from ._filters import Filter, MAX_DOC_ID, MAX_TERM, _id
from ._local import _LocalRpcError, _filter_spec
from .client import PartialIngestError, _INGEST_CHUNK, _MAX_K

_MISSING_SCORE = np.iinfo(np.int64).min
# A 1,024-row D=512 float batch is 2 MiB; twice that bounds extra terms and
# copies while preserving the 95-commit tile shape measured on 96,903 rows.
_MAX_LOCAL_BATCH = 4 << 20


class ResidualIndex:
    """Exact integer top-k over float32 embeddings encoded by a fitted model.

    One stored row is 64 bytes; source floats are discarded. Larger scores
    rank first, followed by smaller IDs on ties. This is an embedded-only
    index and holds the database directory lock until closed.
    """

    def __init__(self, native: object) -> None:
        self._native = native
        self.d = int(native.embedding_dims)
        self.code_size = 64
        self.is_trained = True

    @classmethod
    def open_local(
        cls,
        path: str | PathLike[str],
        model_path: str | PathLike[str],
        *,
        namespace: int = 1,
        create: bool = False,
    ) -> ResidualIndex:
        """Open an index bound to ``model_path``, or create one when requested."""
        from ._native import LocalIndex

        if not 0 <= namespace <= 255:
            raise ValueError("namespace must be in [0, 255]")
        native = LocalIndex(fspath(path), namespace, 512 if create else None, fspath(model_path))
        return cls(native)

    def close(self) -> None:
        self._native.close()

    def __enter__(self) -> ResidualIndex:
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    @property
    def ntotal(self) -> int:
        return int(self._native.live_count())

    def checkpoint(self) -> None:
        """Persist all committed rows and release checkpointable WAL space."""
        self._native.checkpoint()

    def _put_encoded_batch(
        self, ids: list[int], vectors_le: bytes, terms: Sequence[Iterable[int]]
    ) -> None:
        self._native.put_residual_batch(ids, vectors_le, terms)

    def _search_encoded_batch(
        self, vectors_le: bytes, count: int, k: int, filter_json: str, threads: int
    ) -> list[list[tuple[int, int]]]:
        return self._native.search_residual_batch(vectors_le, count, k, filter_json, threads)

    def _rows_per_chunk(self, limit: int) -> int:
        return limit

    def _vectors(self, x: np.ndarray) -> np.ndarray:
        if not isinstance(x, np.ndarray) or x.dtype != np.float32:
            raise TypeError("embeddings must be a NumPy array of dtype float32")
        if x.ndim != 2 or x.shape[1] != self.d:
            raise ValueError(f"embeddings must have shape (n, {self.d})")
        return np.ascontiguousarray(x, dtype="<f4")

    def add(self, x: np.ndarray) -> None:
        raise NotImplementedError("use add_with_ids; ntotal is not an ID allocator")

    def add_with_ids(
        self,
        x: np.ndarray,
        ids: np.ndarray,
        *,
        terms: Sequence[Iterable[int]] | None = None,
        chunk_size: int = _INGEST_CHUNK,
    ) -> None:
        """Encode and upsert stable IDs in bounded, ordered atomic chunks.

        A failed call may leave earlier chunks committed. Terms are additive,
        as for ``BinaryIndex.add_with_ids``.
        """
        vectors = self._vectors(x)
        if not isinstance(ids, np.ndarray) or ids.dtype != np.int64:
            raise TypeError("ids must be a NumPy array of dtype int64")
        if ids.shape != (len(vectors),):
            raise ValueError("ids must have shape (n,)")
        values = tuple(_id(value) for value in ids)
        if len(set(values)) != len(values):
            raise ValueError("duplicate IDs in one add_with_ids call")
        if not 1 <= chunk_size <= _INGEST_CHUNK:
            raise ValueError(f"chunk_size must be in [1, {_INGEST_CHUNK}]")
        if terms is None:
            row_terms = [()] * len(vectors)
        else:
            if len(terms) != len(vectors):
                raise ValueError("terms must have one iterable per embedding")
            row_terms = []
            for selected in terms:
                checked = tuple(integer_index(term) for term in selected)
                if any(not 0 <= term <= MAX_TERM for term in checked):
                    raise ValueError(f"term must be in [0, {MAX_TERM}]")
                row_terms.append(checked)
        if not values:
            return
        row_bound = 32 + 4 * self.d + 4 * max(map(len, row_terms))
        if row_bound > _MAX_LOCAL_BATCH:
            raise ValueError("one embedding exceeds the ingest chunk budget")
        rows_per_chunk = self._rows_per_chunk(min(chunk_size, _MAX_LOCAL_BATCH // row_bound))
        try:
            for start in range(0, len(values), rows_per_chunk):
                end = min(start + rows_per_chunk, len(values))
                self._put_encoded_batch(
                    list(values[start:end]),
                    vectors[start:end].tobytes(),
                    row_terms[start:end],
                )
        except Exception as error:
            raise PartialIngestError(values, _LocalRpcError(error)) from error

    def delete(self, ids: np.ndarray, *, chunk_size: int = _INGEST_CHUNK) -> None:
        """Delete stable IDs without renumbering surviving rows."""
        if not isinstance(ids, np.ndarray) or ids.dtype != np.int64 or ids.ndim != 1:
            raise TypeError("ids must be a one-dimensional int64 NumPy array")
        values = tuple(_id(value) for value in ids)
        if not 1 <= chunk_size <= _INGEST_CHUNK:
            raise ValueError(f"chunk_size must be in [1, {_INGEST_CHUNK}]")
        try:
            for start in range(0, len(values), chunk_size):
                self._native.delete_batch(list(values[start : start + chunk_size]))
        except Exception as error:
            raise PartialIngestError(values, _LocalRpcError(error)) from error

    def search(
        self,
        x: np.ndarray,
        k: int,
        *,
        filter: Filter | None = None,
        threads: int = 1,
    ) -> tuple[np.ndarray, np.ndarray]:
        """Return exact signed ``(scores, ids)`` int64 arrays of shape ``(n, k)``.

        ``threads`` requests up to eight native workers. On AArch64 with the
        matching SIMD support, unfiltered Scaled8 and Scaled12 batches of at
        least sixteen queries share a scan even with the default one worker.
        Scaled12 also shares batches of at least eight queries when there are
        at least 384 dimensions and 8,192 live rows, or multiple queries when
        multiple workers are requested. Other row scans use parallel workers
        only above 32,768 live rows; filtered scans remain serial.
        """
        vectors = self._vectors(x)
        try:
            k = integer_index(k)
        except TypeError as error:
            raise ValueError("k must be an integer") from error
        if not 1 <= k <= _MAX_K:
            raise ValueError(f"k must be in [1, {_MAX_K}]")
        if isinstance(threads, bool):
            raise ValueError("threads must be a positive integer")
        try:
            threads = integer_index(threads)
        except TypeError as error:
            raise ValueError("threads must be a positive integer") from error
        if threads < 1:
            raise ValueError("threads must be a positive integer")
        if filter is not None and not isinstance(filter, Filter):
            raise TypeError("filter must be a haiiie Filter")
        scores = np.full((len(vectors), k), _MISSING_SCORE, dtype=np.int64)
        labels = np.full((len(vectors), k), -1, dtype=np.int64)
        selected = json.dumps(
            _filter_spec(filter.to_wire() if filter is not None else None), separators=(",", ":")
        )
        batches = self._search_encoded_batch(
            vectors.tobytes(), len(vectors), k, selected, threads
        )
        for row_index, hits in enumerate(batches):
            if len(hits) > k:
                raise ValueError("backend returned more than k hits")
            for hit_index, (doc_id, score) in enumerate(hits):
                if doc_id > min(MAX_DOC_ID, np.iinfo(np.int64).max):
                    raise ValueError("backend returned an ID outside the Python contract")
                scores[row_index, hit_index] = score
                labels[row_index, hit_index] = doc_id
        return scores, labels

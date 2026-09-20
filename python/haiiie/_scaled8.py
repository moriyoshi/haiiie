"""Embedded exact integer-dot search over fitted signed 8-bit vectors."""

from __future__ import annotations

from collections.abc import Iterable, Sequence
from os import PathLike, fspath

import numpy as np

from ._residual import ResidualIndex


class Scaled8Index(ResidualIndex):
    """Exact stored-code top-k using a shared per-coordinate scale model.

    Fit the model on representative float32 documents before creating the
    index. Rows retain only signed bytes; the scale model is a separate small
    integer file whose identity is bound to the index metadata.
    """

    def __init__(self, native: object) -> None:
        super().__init__(native)
        self.code_size = self.d

    @staticmethod
    def fit_model(vectors: np.ndarray, model_path: str | PathLike[str]) -> None:
        """Write a fitted scale model from a representative document sample."""
        from ._native import fit_scaled8_model

        if not isinstance(vectors, np.ndarray) or vectors.dtype != np.float32:
            raise TypeError("embeddings must be a NumPy array of dtype float32")
        if vectors.ndim != 2 or not 1 <= vectors.shape[1] <= 8192:
            raise ValueError("embeddings must have shape (n, d) with 1 <= d <= 8192")
        if len(vectors) == 0:
            raise ValueError("scale fit needs at least one vector")
        from pathlib import Path

        data = np.ascontiguousarray(vectors, dtype="<f4")
        model = bytes(fit_scaled8_model(data.tobytes(), len(data), data.shape[1]))
        Path(model_path).write_bytes(model)

    @classmethod
    def open_local(
        cls,
        path: str | PathLike[str],
        model_path: str | PathLike[str],
        *,
        namespace: int = 1,
        create: bool = False,
    ) -> Scaled8Index:
        """Open or create an index bound to the fitted scale model."""
        from ._native import LocalIndex

        if not 0 <= namespace <= 255:
            raise ValueError("namespace must be in [0, 255]")
        create_bits = None
        if create:
            # The native constructor needs the code width at creation. Read
            # the canonical header only; native validates the complete model.
            from pathlib import Path

            model = Path(model_path).read_bytes()
            if len(model) < 12 or model[:8] != b"haiis8q1":
                raise ValueError("invalid scaled8 model bytes")
            dims = int.from_bytes(model[8:12], "little")
            create_bits = dims * 8
        native = LocalIndex(fspath(path), namespace, create_bits, None, None, fspath(model_path))
        return cls(native)

    def _put_encoded_batch(
        self, ids: list[int], vectors_le: bytes, terms: Sequence[Iterable[int]]
    ) -> None:
        self._native.put_scaled8_batch(ids, vectors_le, terms)

    def _rows_per_chunk(self, limit: int) -> int:
        row_bits = ((self.d * 8 + 63) // 64) * 64
        rows_per_block = 65_536 // row_bits
        return (limit // rows_per_block) * rows_per_block if limit >= rows_per_block else limit

    def _search_encoded_batch(
        self, vectors_le: bytes, count: int, k: int, filter_json: str, threads: int
    ) -> list[list[tuple[int, int]]]:
        return self._native.search_scaled8_batch(vectors_le, count, k, filter_json, threads)

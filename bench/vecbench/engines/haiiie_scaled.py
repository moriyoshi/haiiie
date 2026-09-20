"""haiiie embedded scaled indexes: exact integer-dot top-k over fitted 8- or 12-bit codes.

Build phases: fit ( a shared per-coordinate scale model over the dataset's fit rows ),
ingest, checkpoint, reopen. Rows keep only the signed integer coordinates; the score is
the exact int64 dot with the integerized query, so recall against float ground truth is
the quantization's cost, and results are exact with respect to that score. Angular only.
"""

from __future__ import annotations

import hashlib
import shutil
import time
from pathlib import Path
from typing import TYPE_CHECKING, Any

import numpy as np

from .base import Engine, FloatMatrix, FloatVector, IdMatrix, IdVector, Phases, Params, Unsupported

if TYPE_CHECKING:
    from haiiie import ResidualIndex


class HaiiieScaled(Engine):
    name = "haiiie-scaled"
    exact = True
    scores_float_metric = False
    index: ResidualIndex | None = None
    model: Path | None = None
    db: Path | None = None

    def _bits(self) -> int:
        bits = int(self.params.get("bits", 8))
        if bits not in (8, 12):
            raise Unsupported(f"scaled codes come in 8 or 12 bits, not {bits}")
        return bits

    def _cls(self) -> Any:
        from haiiie import Scaled8Index, Scaled12Index

        return Scaled8Index if self._bits() == 8 else Scaled12Index

    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        if self.metric != "angular":
            raise Unsupported("the scaled codecs target normalized embeddings ( angular )")
        cls = self._cls()
        root = Path(self.workdir)
        if root.exists():
            shutil.rmtree(root)
        root.mkdir(parents=True)
        phases: Phases = {}
        self.model, self.db = root / f"scaled{self._bits()}.model", root / "db"
        t = time.perf_counter()
        cls.fit_model(np.ascontiguousarray(fit if fit is not None else base, dtype=np.float32), self.model)
        phases["fit_s"] = time.perf_counter() - t
        t = time.perf_counter()
        index = cls.open_local(self.db, self.model, create=True)
        index.add_with_ids(base, np.arange(len(base), dtype=np.int64))
        phases["ingest_s"] = time.perf_counter() - t
        t = time.perf_counter()
        index.checkpoint()
        phases["checkpoint_s"] = time.perf_counter() - t
        index.close()
        t = time.perf_counter()
        self.index = cls.open_local(self.db, self.model)
        phases["reopen_s"] = time.perf_counter() - t
        if self.index.ntotal != len(base):
            raise RuntimeError("reopened index lost rows")
        return phases

    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        if self.index is None:
            raise RuntimeError("search before build")
        _, ids = self.index.search(query[None, :], k, threads=int(search_params.get("threads", 1)))
        result: IdVector = ids[0]
        return result

    def search_batch(self, queries: FloatMatrix, k: int, search_params: Params) -> list[IdVector]:
        scored = self.stored_code_scores(queries, k, search_params)
        assert scored is not None
        return list(scored[1])

    def stored_code_scores(self, queries: FloatMatrix, k: int, search_params: Params) -> tuple[IdMatrix, IdMatrix] | None:
        if self.index is None:
            raise RuntimeError("search before build")
        # The binding takes the fused batch path for unfiltered multi-query calls
        # with threads > 1 ( Scaled12 ); otherwise it scores the queries in turn.
        scores, ids = self.index.search(np.ascontiguousarray(queries), k, threads=int(search_params.get("threads", 1)))
        return np.asarray(scores, dtype=np.int64), np.asarray(ids, dtype=np.int64)

    def bytes_on_disk(self) -> int | None:
        if self.db is None:
            return None
        return sum(f.stat().st_blocks * 512 for f in self.db.rglob("*") if f.is_file())

    def describe(self) -> dict[str, Any]:
        return {"code_bytes_per_doc": (self.dims * self._bits() + 7) // 8, "model": str(self.model),
                "model_sha256": hashlib.sha256(self.model.read_bytes()).hexdigest() if self.model else None}

    def close(self) -> None:
        if self.index is not None:
            self.index.close()
            self.index = None

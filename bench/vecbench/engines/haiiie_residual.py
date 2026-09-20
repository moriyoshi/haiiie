"""haiiie embedded residual index: exact integer top-k over 64-byte codes.

Build phases: fit ( `haiiie-fit` over the dataset's fit rows ), ingest, checkpoint,
reopen. haiiie ranks by its residual score, which approximates cosine; its
recall against float ground truth is the encoding's quality cost, and it is
exact with respect to its own score. Angular datasets only.
"""

from __future__ import annotations

import hashlib
import os
import shutil
import subprocess
import time
from pathlib import Path
from typing import TYPE_CHECKING, Any

import numpy as np

from ..host import REPO
from .base import Engine, FloatMatrix, FloatVector, IdMatrix, IdVector, Params, Phases, Unsupported

if TYPE_CHECKING:
    from haiiie import ResidualIndex


def fit_binary() -> Path:
    exe = Path(os.environ.get("HAIIIE_FIT", str(REPO / "target" / "release" / "haiiie-fit")))
    if not exe.exists():
        subprocess.run(["cargo", "build", "--release", "-p", "haiiie-cli", "--bin", "haiiie-fit"], cwd=REPO, check=True)
    return exe


class HaiiieResidual(Engine):
    name = "haiiie-residual"
    exact = True
    scores_float_metric = False
    index: ResidualIndex | None = None
    model: Path | None = None
    db: Path | None = None

    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        if self.metric != "angular":
            raise Unsupported("the residual codec targets normalized embeddings ( angular )")
        from haiiie import ResidualIndex

        root = Path(self.workdir)
        if root.exists():
            shutil.rmtree(root)
        root.mkdir(parents=True)
        phases: Phases = {}
        fit_path, model = root / "fit.f32", root / "residual.model"
        np.ascontiguousarray(fit if fit is not None else base, dtype=np.float32).tofile(fit_path)
        t = time.perf_counter()
        subprocess.run(
            [str(fit_binary()), "--input", str(fit_path), "--dims", str(self.dims), "--output", str(model),
             "--seed", str(self.params.get("seed", 7)), "--threads", str(self.params.get("fit_threads", 4))],
            check=True, capture_output=True,
        )
        phases["fit_s"] = time.perf_counter() - t
        fit_path.unlink()
        self.model, self.db = model, root / "db"
        t = time.perf_counter()
        index = ResidualIndex.open_local(self.db, model, create=True)
        index.add_with_ids(base, np.arange(len(base), dtype=np.int64))
        phases["ingest_s"] = time.perf_counter() - t
        t = time.perf_counter()
        index.checkpoint()
        phases["checkpoint_s"] = time.perf_counter() - t
        index.close()
        t = time.perf_counter()
        self.index = ResidualIndex.open_local(self.db, model)
        phases["reopen_s"] = time.perf_counter() - t
        if self.index.ntotal != len(base):
            raise RuntimeError("reopened index lost rows")
        return phases

    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        if self.index is None:
            raise RuntimeError("search before build")
        # Single-threaded by default ( the binding's default ); `threads` is passed
        # only when a suite asks for it, so older bindings without it still run.
        if "threads" in search_params:
            _, ids = self.index.search(query[None, :], k, threads=int(search_params["threads"]))
        else:
            _, ids = self.index.search(query[None, :], k)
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
        return {"code_bytes_per_doc": 64, "model": str(self.model),
                "model_sha256": hashlib.sha256(self.model.read_bytes()).hexdigest() if self.model else None}

    def close(self) -> None:
        if self.index is not None:
            self.index.close()
            self.index = None

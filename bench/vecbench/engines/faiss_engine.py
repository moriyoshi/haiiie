"""FAISS in-process indexes: flat ( exact ), IVF-Flat, IVF-PQ, HNSW.

Build uses all cores ( how FAISS is built in practice ). Search uses one OpenMP
thread unless a cell sets `threads`; a `batch` cell passes the whole query matrix
to one `search` call, which is where FAISS parallelizes most.
"""

from __future__ import annotations

import os
import tempfile
import time
from typing import Any

import faiss
import numpy as np

from .base import Engine, FloatMatrix, FloatVector, IdVector, Params, Phases


class Faiss(Engine):
    name = "faiss"
    index: Any = None  # faiss.Index; the SWIG module ships no stubs

    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        kind = str(self.params.get("index", "flat"))
        ip = self.metric == "angular"
        metric = faiss.METRIC_INNER_PRODUCT if ip else faiss.METRIC_L2
        d = self.dims

        def quantizer() -> Any:
            return faiss.IndexFlatIP(d) if ip else faiss.IndexFlatL2(d)

        faiss.omp_set_num_threads(int(self.params.get("build_threads", os.cpu_count() or 1)))
        if kind == "flat":
            index = quantizer()
            self.exact = True
        elif kind == "ivfflat":
            index = faiss.IndexIVFFlat(quantizer(), d, int(self.params["nlist"]), metric)
        elif kind == "ivfpq":
            index = faiss.IndexIVFPQ(quantizer(), d, int(self.params["nlist"]), int(self.params["m"]),
                                     int(self.params.get("nbits", 8)), metric)
        elif kind == "hnsw":
            index = faiss.IndexHNSWFlat(d, int(self.params.get("M", 32)), metric)
            index.hnsw.efConstruction = int(self.params.get("efConstruction", 40))
        else:
            raise ValueError(f"unknown faiss index {kind}")
        phases: Phases = {}
        t = time.perf_counter()
        if not index.is_trained:
            index.train(fit if fit is not None else base)
        phases["train_s"] = time.perf_counter() - t
        t = time.perf_counter()
        index.add(base)
        phases["add_s"] = time.perf_counter() - t
        self.index = index
        faiss.omp_set_num_threads(1)
        return phases

    def _configure(self, search_params: Params) -> None:
        if "nprobe" in search_params:
            self.index.nprobe = int(search_params["nprobe"])
        if "efSearch" in search_params:
            self.index.hnsw.efSearch = int(search_params["efSearch"])
        # One OpenMP thread unless the cell asks for more; FAISS flat does use
        # them on a single query ( measured CPU/wall 6.7 at eight threads ).
        faiss.omp_set_num_threads(int(search_params.get("threads", 1)))

    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        self._configure(search_params)
        _, ids = self.index.search(query[None, :], k)
        result: IdVector = ids[0]
        return result

    def search_batch(self, queries: FloatMatrix, k: int, search_params: Params) -> list[IdVector]:
        self._configure(search_params)
        _, ids = self.index.search(np.ascontiguousarray(queries), k)
        return list(ids)

    def bytes_on_disk(self) -> int | None:
        with tempfile.NamedTemporaryFile() as f:
            faiss.write_index(self.index, f.name)
            return os.path.getsize(f.name)

    def describe(self) -> dict[str, Any]:
        out: dict[str, Any] = {"faiss": str(faiss.__version__), "note": "serialized index size; FAISS serves from memory"}
        if self.params.get("index", "flat") == "flat":
            # Flat keeps every FP32 coordinate resident; this is its memory frame.
            out["resident_vector_bytes"] = int(self.index.ntotal) * self.dims * 4
        return out

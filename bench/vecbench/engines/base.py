"""The engine contract every adapter implements.

An engine is built once per ( dataset, build parameters ) and then searched
with one or more search parameter settings. Build phases are reported
separately; search submits one query per call. An engine may use multiple
workers for that query, so latency is not automatically single-thread latency.

Search parameters the runner itself interprets: `batch` ( queries per call, default
1; a batched cell reports wall time per query, which is throughput, not the latency
of one request ) and `threads` ( the engine's search worker budget, where it has one ).

`exact` declares that the engine claims the true top-k under its own scoring.
The runner verifies that claim before timing: an exact engine scoring the
dataset's float metric must reproduce the float ground truth ( up to ties ),
and an exact engine with a different scoring ( haiiie's residual code ) is
reported against float ground truth as a quality cost, not as an error.
"""

from __future__ import annotations

from abc import ABC, abstractmethod
from pathlib import Path
from typing import Any, Literal

import numpy as np
import numpy.typing as npt

Metric = Literal["angular", "euclidean"]
FloatMatrix = npt.NDArray[np.float32]
FloatVector = npt.NDArray[np.float32]
IdVector = npt.NDArray[np.int64]
IdMatrix = npt.NDArray[np.int64]
Params = dict[str, Any]
Phases = dict[str, float]


class Unsupported(Exception):
    """The engine cannot run this dataset or configuration; recorded, not hidden."""


class Engine(ABC):
    name: str = "engine"
    exact: bool = False
    scores_float_metric: bool = True  # False when ranking uses a different score

    def __init__(self, workdir: Path, metric: Metric, dims: int, params: Params) -> None:
        self.workdir = workdir
        self.metric = metric
        self.dims = dims
        self.params = params

    @abstractmethod
    def build(self, base: FloatMatrix, fit: FloatMatrix | None) -> Phases:
        """Ingest `base` ( ids are row numbers ). Returns build phase seconds."""

    @abstractmethod
    def search(self, query: FloatVector, k: int, search_params: Params) -> IdVector:
        """One query, ids of the top k, best first."""

    def search_batch(self, queries: FloatMatrix, k: int, search_params: Params) -> list[IdVector]:
        """Several queries in one call. The default issues them one by one; engines
        with a native batch path override it."""
        return [self.search(q, k, search_params) for q in queries]

    def stored_code_scores(self, queries: FloatMatrix, k: int, search_params: Params) -> tuple[IdMatrix, IdMatrix] | None:
        """( integer scores, ids ) for engines that rank by an exact stored-code score,
        so the runner can check a batched path against the single-query path before
        timing it. None for engines without such a score."""
        return None

    def bytes_on_disk(self) -> int | None:
        return None

    def describe(self) -> dict[str, Any]:
        return {}

    def close(self) -> None:
        pass

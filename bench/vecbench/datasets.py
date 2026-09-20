"""Datasets: public ann-benchmarks HDF5 files, local MIRACL corpora, synthetic.

Every dataset resolves to the same shape: float32 base and query matrices, a
metric ( "angular" or "euclidean" ), exact float ground truth ( top-100 ids per
query ), optional relevance judgements, and a provenance record ( source, file
digests ). Angular data is normalized once here, so every engine sees the same
vectors and inner product on them is cosine similarity.
"""

from __future__ import annotations

import hashlib
import json
import os
import urllib.request
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np
import numpy.typing as npt

from .engines.base import FloatMatrix, Metric

DATA = Path(os.environ.get("VECBENCH_DATA", str(Path(__file__).resolve().parent.parent / "data")))
IdMatrix = npt.NDArray[np.int64]

# Published ann-benchmarks files. Ground truth ( "neighbors" ) ships in the file.
ANN_BENCHMARKS = {
    "glove-25-angular": "http://ann-benchmarks.com/glove-25-angular.hdf5",
    "glove-100-angular": "http://ann-benchmarks.com/glove-100-angular.hdf5",
    "nytimes-256-angular": "http://ann-benchmarks.com/nytimes-256-angular.hdf5",
    "sift-128-euclidean": "http://ann-benchmarks.com/sift-128-euclidean.hdf5",
    "fashion-mnist-784-euclidean": "http://ann-benchmarks.com/fashion-mnist-784-euclidean.hdf5",
}


@dataclass
class Dataset:
    name: str
    metric: Metric  # "angular" ( normalized, inner product ) or "euclidean"
    base: FloatMatrix
    queries: FloatMatrix
    ground_truth: IdMatrix  # ( nq, >= 100 ) exact float neighbor ids
    qrels: list[set[int]] | None = None
    fit: FloatMatrix | None = None  # rows a trained index may learn from ( never queries )
    provenance: dict[str, Any] = field(default_factory=dict)

    @property
    def dims(self) -> int:
        return int(self.base.shape[1])


def _sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _normalize(x: npt.NDArray[np.floating[Any]]) -> FloatMatrix:
    x64 = x.astype(np.float64)
    n = np.linalg.norm(x64, axis=1, keepdims=True)
    if np.any(n == 0):
        raise ValueError("zero vector in an angular dataset")
    return np.ascontiguousarray((x64 / n).astype(np.float32))


def exact_ground_truth(base: FloatMatrix, queries: FloatMatrix, metric: Metric, k: int = 100) -> IdMatrix:
    import faiss

    index = faiss.IndexFlatIP(base.shape[1]) if metric == "angular" else faiss.IndexFlatL2(base.shape[1])
    index.add(base)
    _, ids = index.search(queries, k)
    out: IdMatrix = np.asarray(ids, dtype=np.int64)
    return out


def fetch(name: str) -> Path:
    url = ANN_BENCHMARKS[name]
    DATA.mkdir(parents=True, exist_ok=True)
    path = DATA / f"{name}.hdf5"
    if not path.exists():
        tmp = path.with_suffix(".part")
        urllib.request.urlretrieve(url, tmp)
        tmp.rename(path)
    return path


def ann_benchmarks(name: str, limit_base: int | None = None, limit_queries: int | None = None, fit_rows: int = 50_000, seed: int = 7) -> Dataset:
    import h5py

    path = fetch(name)
    with h5py.File(path, "r") as f:
        distance = str(f.attrs.get("distance", "angular"))
        metric: Metric = "angular" if distance in ("angular", "cosine") else "euclidean"
        base = np.asarray(f["train"], dtype=np.float32)
        queries = np.asarray(f["test"], dtype=np.float32)
        gt = np.asarray(f["neighbors"], dtype=np.int64)
    if metric == "angular":
        base, queries = _normalize(base), _normalize(queries)
    sub = limit_base is not None and limit_base < len(base)
    if sub:
        base = base[:limit_base]
    if limit_queries is not None:
        queries, gt = queries[:limit_queries], gt[:limit_queries]
    if sub:
        gt = exact_ground_truth(base, queries, metric)  # published ground truth is for the full base
    rng = np.random.default_rng(seed)
    fit = base[rng.choice(len(base), size=min(fit_rows, len(base)), replace=False)]
    return Dataset(name, metric, base, queries, gt, None, fit, {
        "source": ANN_BENCHMARKS[name], "file_sha256": _sha256(path), "base_rows": len(base),
        "queries": len(queries), "ground_truth": "recomputed exact ( FAISS flat )" if sub else "published neighbors",
        "fit_rows": f"{len(fit)} sampled from base, seed {seed}",
    })


def miracl(lang: str, model: str, limit_queries: int | None = None) -> Dataset:
    """A MIRACL dev corpus prepared by this harness ( `python -m vecbench
    prepare-miracl` ) under data/miracl/<lang>/. Read-only; no other project's
    files are consulted. Queries are the dev topics with at least one judged
    positive, in topic-file order, as `vecbench.miracl` encoded them."""
    from . import miracl as prep

    if model not in prep.MODELS:
        raise ValueError(f"unknown MIRACL model {model}; one of {sorted(prep.MODELS)}")
    d = prep.root(lang)
    emb = d / model
    manifest_path = emb / "manifest.json"
    if not manifest_path.exists():
        raise FileNotFoundError(f"{emb} is not prepared; run: python -m vecbench prepare-miracl --lang {lang} --model {model}")
    manifest = json.loads(manifest_path.read_text())
    dims = int(manifest["dims"])
    base = _normalize(np.fromfile(emb / "document-vectors.f32", dtype=np.float32).reshape(-1, dims))
    queries = _normalize(np.fromfile(emb / "query-vectors.f32", dtype=np.float32).reshape(-1, dims))
    fit = _normalize(np.fromfile(emb / "fit-vectors.f32", dtype=np.float32).reshape(-1, dims))
    topic_ids, _, positives = prep.load_judgements(lang)
    if len(topic_ids) != len(queries):
        raise ValueError("judged topics and query vectors disagree")
    row = {docid: i for i, docid in enumerate((d / "document-ids.txt").read_text(encoding="utf-8").splitlines())}
    if len(row) != len(base):
        raise ValueError("document ids and document vectors disagree")
    qrels = [{row[docid] for docid in positives[t]} for t in topic_ids]
    if limit_queries is not None:
        queries, qrels = queries[:limit_queries], qrels[:limit_queries]
    gt = exact_ground_truth(base, queries, "angular")
    sample = json.loads((d / "sample.json").read_text())
    return Dataset(f"miracl-{lang}-{model}", "angular", base, queries, gt, qrels, fit, {
        "source": "prepared by vecbench.miracl", "corpus": f"{prep.CORPUS_REPO}@{prep.CORPUS_REVISION}",
        "judgements": f"{prep.TOPICS_REPO}@{prep.TOPICS_REVISION} dev", "sample": sample,
        "embedding": {k: manifest[k] for k in ("model", "revision", "query_prefix", "document_prefix", "dtype", "nonfinite_reencoded", "fit_rows", "fit_seed", "sha256")},
        "base_rows": len(base), "queries": len(queries),
        "ground_truth": "exact cosine ( FAISS flat over normalized vectors )",
    })


def synthetic(n: int = 20_000, nq: int = 50, dims: int = 64, metric: Metric = "angular", seed: int = 1) -> Dataset:
    """Clustered Gaussian data; for smoke tests and harness self-checks only."""
    rng = np.random.default_rng(seed)
    centers = rng.standard_normal((32, dims)).astype(np.float32)
    base = centers[rng.integers(0, 32, n)] + 0.3 * rng.standard_normal((n, dims)).astype(np.float32)
    queries = centers[rng.integers(0, 32, nq)] + 0.3 * rng.standard_normal((nq, dims)).astype(np.float32)
    if metric == "angular":
        base, queries = _normalize(base), _normalize(queries)
    gt = exact_ground_truth(base, queries, metric)
    fit = base[rng.choice(n, size=min(5_000, n), replace=False)]
    return Dataset(f"synthetic-{n}x{dims}-{metric}", metric, base, queries, gt, None, fit, {"source": f"synthetic seed {seed}"})


def load(spec: dict[str, Any]) -> Dataset:
    kind = spec["kind"]
    if kind == "ann-benchmarks":
        return ann_benchmarks(spec["name"], spec.get("limit_base"), spec.get("limit_queries"))
    if kind == "miracl":
        return miracl(spec["lang"], spec["model"], spec.get("limit_queries"))
    if kind == "synthetic":
        return synthetic(spec.get("n", 20_000), spec.get("nq", 50), spec.get("dims", 64), spec.get("metric", "angular"))
    raise ValueError(f"unknown dataset kind {kind}")

"""MIRACL corpora prepared by the harness itself, from pinned upstream sources.

  python -m vecbench prepare-miracl --lang en --model e5-small

Nothing here reads another project's artefacts. Every input is fetched from
Hugging Face at a pinned revision and recorded with its sha256; every
output lands under `data/miracl/<lang>/` with a manifest that carries its
construction. Steps, each skipped when its output and manifest already exist:

1. **Topics and qrels**: the MIRACL v1.0 dev split ( `miracl/miracl` ).
2. **Corpus shards**: every `docs-N.jsonl.gz` of `miracl/miracl-corpus`.
3. **Sample**: a seeded reservoir of `SAMPLE_SIZE` passages over the whole corpus
   in shard order, then every judged-positive passage the reservoir missed,
   appended in ascending docid order, so qrels recall is measurable. Row i of
   every vector file is line i of `document-ids.txt`.
4. **Embeddings** ( needs the `embed` extra and a CUDA device ): documents as
   `"{title}\\n{text}"` and queries with the model's own prefixes, fp16,
   L2-normalized. A row that comes back non-finite in fp16 is re-encoded in
   fp32, and the count is recorded. Fit rows are a seeded draw of `FIT_ROWS`
   document vectors, never queries.

Ground truth is not stored: the dataset loader computes exact cosine neighbours
from these vectors every time it loads them.
"""

from __future__ import annotations

import gzip
import hashlib
import json
import random
import time
import urllib.request
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Iterable

import numpy as np

from .host import BENCH

CORPUS_REPO = "miracl/miracl-corpus"
CORPUS_REVISION = "d921ec7e349ce0d28daf30b2da9da5ee698bef0d"
TOPICS_REPO = "miracl/miracl"
TOPICS_REVISION = "5be20db9509754dadad47689368639fcec739c00"
SHARDS = {"en": 66, "ja": 14}
SAMPLE_SIZE = 1_000_000
SEED = 73_021  # the per-language reservoir seed is SEED + LANG_OFFSET[lang]
LANG_OFFSET = {"en": 0, "ja": 1}
FIT_ROWS = 50_000
FIT_SEED = 20_261_007
ENCODE_BATCH = 128


@dataclass(frozen=True)
class Model:
    name: str
    repo: str
    revision: str
    query_prefix: str
    document_prefix: str
    dims: int


MODELS = {
    "e5-small": Model("e5-small", "intfloat/multilingual-e5-small", "614241f622f53c4eeff9890bdc4f31cfecc418b3",
                      "query: ", "passage: ", 384),
    "ruri-v3-70m": Model("ruri-v3-70m", "cl-nagoya/ruri-v3-70m", "07a8b0aba47d29d2ca21f89b915c1efe2c23d1cc",
                         "検索クエリ: ", "検索文書: ", 384),
}


def root(lang: str) -> Path:
    return BENCH / "data" / "miracl" / lang


def _sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while block := f.read(1 << 22):
            h.update(block)
    return h.hexdigest()


def _fetch(repo: str, revision: str, path: str, target: Path) -> dict[str, Any]:
    if not (target.exists() and target.stat().st_size):
        target.parent.mkdir(parents=True, exist_ok=True)
        url = f"https://huggingface.co/datasets/{repo}/resolve/{revision}/{path}"
        partial = target.with_name(target.name + ".partial")
        req = urllib.request.Request(url, headers={"User-Agent": "haiiie-vecbench"})
        with urllib.request.urlopen(req, timeout=300) as r, open(partial, "wb") as out:
            while block := r.read(1 << 22):
                out.write(block)
        partial.replace(target)
    return {"repo": repo, "revision": revision, "path": path, "bytes": target.stat().st_size, "sha256": _sha256(target)}


def fetch_judgements(lang: str) -> dict[str, Any]:
    d = root(lang)
    base = f"miracl-v1.0-{lang}"
    return {
        "topics": _fetch(TOPICS_REPO, TOPICS_REVISION, f"{base}/topics/topics.miracl-v1.0-{lang}-dev.tsv", d / "topics.tsv"),
        "qrels": _fetch(TOPICS_REPO, TOPICS_REVISION, f"{base}/qrels/qrels.miracl-v1.0-{lang}-dev.tsv", d / "qrels.tsv"),
    }


def fetch_corpus(lang: str) -> list[dict[str, Any]]:
    d = root(lang) / "corpus"
    return [_fetch(CORPUS_REPO, CORPUS_REVISION, f"miracl-corpus-v1.0-{lang}/docs-{i}.jsonl.gz", d / f"docs-{i}.jsonl.gz")
            for i in range(SHARDS[lang])]


def load_judgements(lang: str) -> tuple[list[str], list[str], dict[str, set[str]]]:
    """( topic ids, query texts, positive docids per topic ) for topics with a positive."""
    d = root(lang)
    topics = [line.split("\t", 1) for line in (d / "topics.tsv").read_text(encoding="utf-8").splitlines() if line]
    positives: dict[str, set[str]] = {}
    for line in (d / "qrels.tsv").read_text(encoding="utf-8").splitlines():
        if line:
            qid, _, docid, grade = line.split("\t")
            if int(grade) > 0:
                positives.setdefault(qid, set()).add(docid)
    kept = [(qid, text) for qid, text in topics if positives.get(qid)]
    return [q for q, _ in kept], [t for _, t in kept], positives


def sample(shards: Iterable[Path], positive_ids: set[str], size: int, seed: int) -> tuple[list[bytes], dict[str, int]]:
    """Seeded reservoir over every passage in order, plus missed positives.

    Depends only on its arguments, so its determinism is testable on tiny shards.
    Returns the raw JSON lines and counts."""
    rng = random.Random(seed)
    reservoir: list[bytes] = []
    found: dict[str, bytes] = {}
    seen = 0
    for shard in shards:
        with gzip.open(shard, "rb") as stream:
            for raw in stream:
                raw = raw.rstrip(b"\r\n")
                docid = json.loads(raw)["docid"]
                if docid in positive_ids:
                    found[docid] = raw
                if seen < size:
                    reservoir.append(raw)
                else:
                    j = rng.randrange(seen + 1)
                    if j < size:
                        reservoir[j] = raw
                seen += 1
    missing = positive_ids - found.keys()
    if missing:
        raise RuntimeError(f"{len(missing)} judged-positive passages are not in the corpus")
    in_sample = {json.loads(r)["docid"] for r in reservoir}
    added = [found[d] for d in sorted(positive_ids - in_sample)]
    return reservoir + added, {"corpus_passages": seen, "reservoir": len(reservoir), "positives_added": len(added)}


def build_sample(lang: str) -> dict[str, Any]:
    d = root(lang)
    manifest = d / "sample.json"
    if manifest.exists():
        loaded: dict[str, Any] = json.loads(manifest.read_text())
        return loaded
    _, _, positives = load_judgements(lang)
    shards = [d / "corpus" / f"docs-{i}.jsonl.gz" for i in range(SHARDS[lang])]
    t = time.perf_counter()
    rows, counts = sample(shards, set().union(*positives.values()), SAMPLE_SIZE, SEED + LANG_OFFSET[lang])
    with open(d / "sample.jsonl", "wb") as out:
        for r in rows:
            out.write(r + b"\n")
    (d / "document-ids.txt").write_text("\n".join(json.loads(r)["docid"] for r in rows) + "\n", encoding="utf-8")
    info = {**counts, "documents": len(rows), "seed": SEED + LANG_OFFSET[lang], "sample_size": SAMPLE_SIZE,
            "order": "reservoir slots, then missed positives by ascending docid", "seconds": time.perf_counter() - t,
            "sample_sha256": _sha256(d / "sample.jsonl"), "document_ids_sha256": _sha256(d / "document-ids.txt")}
    manifest.write_text(json.dumps(info, indent=1))
    return info


def embed(lang: str, model: Model) -> dict[str, Any]:
    """Encode the sample and the judged queries. Needs the `embed` extra."""
    import torch
    from sentence_transformers import SentenceTransformer

    out = root(lang) / model.name
    manifest = out / "manifest.json"
    if manifest.exists():
        loaded: dict[str, Any] = json.loads(manifest.read_text())
        return loaded
    out.mkdir(parents=True, exist_ok=True)
    if not torch.cuda.is_available():
        raise RuntimeError("embedding needs a CUDA device ( fp16 on CPU is not this frame )")
    _, queries, _ = load_judgements(lang)
    texts = []
    with open(root(lang) / "sample.jsonl", encoding="utf-8") as f:
        for line in f:
            row = json.loads(line)
            texts.append(f'{row["title"]}\n{row["text"]}')

    def encoder(dtype: Any) -> Any:
        return SentenceTransformer(model.repo, revision=model.revision, device="cuda", model_kwargs={"torch_dtype": dtype})

    def encode(m: Any, items: list[str], prefix: str) -> np.ndarray:
        v = m.encode([prefix + s for s in items], batch_size=ENCODE_BATCH, normalize_embeddings=True,
                     convert_to_numpy=True, show_progress_bar=False)
        return np.asarray(v, dtype=np.float32)

    t = time.perf_counter()
    fp16 = encoder(torch.float16)
    docs = encode(fp16, texts, model.document_prefix)
    qv = encode(fp16, queries, model.query_prefix)
    encode_s = time.perf_counter() - t
    bad_docs = np.flatnonzero(~np.isfinite(docs).all(axis=1))
    bad_queries = np.flatnonzero(~np.isfinite(qv).all(axis=1))
    if len(bad_docs) or len(bad_queries):
        fp32 = encoder(torch.float32)
        if len(bad_docs):
            docs[bad_docs] = encode(fp32, [texts[i] for i in bad_docs], model.document_prefix)
        if len(bad_queries):
            qv[bad_queries] = encode(fp32, [queries[i] for i in bad_queries], model.query_prefix)
        if not (np.isfinite(docs).all() and np.isfinite(qv).all()):
            raise RuntimeError("fp32 re-encode still returned non-finite vectors")
    if docs.shape[1] != model.dims:
        raise RuntimeError(f"{model.repo} returned {docs.shape[1]} dims, expected {model.dims}")
    fit_rows = np.sort(np.random.default_rng(FIT_SEED).choice(len(docs), FIT_ROWS, replace=False))
    files = {"document-vectors.f32": docs, "query-vectors.f32": qv, "fit-vectors.f32": docs[fit_rows]}
    for name, arr in files.items():
        np.ascontiguousarray(arr, dtype="<f4").tofile(out / name)
    import sentence_transformers
    import transformers

    info = {
        "model": model.repo, "revision": model.revision, "dims": model.dims,
        "query_prefix": model.query_prefix, "document_prefix": model.document_prefix,
        "document_text": "{title}\\n{text}", "dtype": "float16, non-finite rows re-encoded in float32",
        "normalized": True, "batch_size": ENCODE_BATCH,
        "nonfinite_reencoded": {"documents": int(len(bad_docs)), "queries": int(len(bad_queries))},
        "fit_rows": FIT_ROWS, "fit_seed": FIT_SEED, "documents": len(docs), "queries": len(qv),
        "encode_s": encode_s, "device": torch.cuda.get_device_name(0),
        "versions": {"torch": torch.__version__, "cuda": torch.version.cuda,
                     "transformers": transformers.__version__, "sentence_transformers": sentence_transformers.__version__},
        "sha256": {name: _sha256(out / name) for name in files},
    }
    manifest.write_text(json.dumps(info, indent=1, ensure_ascii=False))
    return info


def prepare(lang: str, model_name: str) -> dict[str, Any]:
    if lang not in SHARDS or model_name not in MODELS:
        raise SystemExit(f"--lang is one of {sorted(SHARDS)}, --model one of {sorted(MODELS)}")
    d = root(lang)
    d.mkdir(parents=True, exist_ok=True)
    sources = {"judgements": fetch_judgements(lang), "corpus_shards": fetch_corpus(lang)}
    (d / "sources.json").write_text(json.dumps(sources, indent=1))
    return {"sources": "sources.json", "sample": build_sample(lang), "embedding": embed(lang, MODELS[model_name])}

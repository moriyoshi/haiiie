"""Suite execution.

For each dataset and engine configuration: build ( phases timed, gated ),
verify, then time each search setting. A cell is one ( dataset, engine, build
params, search params ); its record carries recall against float ground truth
at each k, qrels recall when the dataset has judgements, latency percentiles
over every query of every round, bytes on disk, build phases, and the host
samples at both edges. Records are appended to results.jsonl as they complete,
so an interrupted run keeps what it measured.

Verification before timing: an engine that declares itself exact and ranks by
the dataset's float metric must reach recall 1.0 against the float ground truth,
except where its k-th distance ties the ground truth's ( checked by distance,
not by id ). Failure stops that configuration; it is never timed.
"""

from __future__ import annotations

import json
import time
import traceback
from pathlib import Path
from typing import Any

import numpy as np
import numpy.typing as npt

from . import datasets, host
from .datasets import Dataset, IdMatrix
from .engines import ENGINES, Engine, Unsupported
from .engines.base import FloatVector, IdVector

from .host import BENCH


def recall(ids: IdVector, truth: IdVector, k: int) -> float:
    return len(set(ids[:k].tolist()) & set(truth[:k].tolist())) / k


def _distances(ds: Dataset, q: FloatVector, ids: IdVector) -> npt.NDArray[np.float32]:
    v = ds.base[ids[ids >= 0]]
    d: npt.NDArray[np.float32] = -(v @ q) if ds.metric == "angular" else ((v - q) ** 2).sum(axis=1)
    return d


def verify_exact(engine: Engine, ds: Dataset, k: int, nq: int) -> dict[str, Any]:
    bad: list[int] = []
    for qi in range(nq):
        got = engine.search(ds.queries[qi], k, {})
        truth: IdVector = ds.ground_truth[qi]
        if recall(got, truth, k) == 1.0:
            continue
        # tolerate only differences at the k-th distance ( ties )
        dg = np.sort(_distances(ds, ds.queries[qi], got))
        dt = np.sort(_distances(ds, ds.queries[qi], truth[:k]))
        if len(dg) != k or not np.allclose(dg, dt, rtol=1e-5, atol=1e-6):
            bad.append(qi)
    return {"checked_queries": nq, "k": k, "mismatches": len(bad), "first_bad": bad[:5]}


def _append(path: Path, record: dict[str, Any]) -> None:
    with open(path, "a") as f:
        f.write(json.dumps(record) + "\n")


def _time_cell(engine: Engine, ds: Dataset, nq: int, kmax: int, rounds: int, sparams: dict[str, Any]) -> tuple[list[float], list[float], list[IdVector]]:
    """Returns ( per-call ms per query, per-round total ms per query, ids ).

    With `batch` > 1 each call carries that many queries ( a short final call keeps
    the remainder ), and a call's wall time divided by its query count is a
    throughput figure, not the latency of one request."""
    batch = int(sparams.get("batch", 1))
    for lo in range(0, min(batch * 2, nq), batch):  # two warm calls
        if batch > 1:
            engine.search_batch(ds.queries[lo : min(lo + batch, nq)], kmax, sparams)
        else:
            engine.search(ds.queries[lo], kmax, sparams)
    per_call: list[float] = []
    per_round: list[float] = []
    ids: list[IdVector] = []
    for _ in range(rounds):
        ids = []
        t_round = time.perf_counter()
        for lo in range(0, nq, batch):
            hi = min(lo + batch, nq)
            t = time.perf_counter()
            if batch > 1:
                got = engine.search_batch(ds.queries[lo:hi], kmax, sparams)
            else:
                got = [engine.search(ds.queries[lo], kmax, sparams)]
            per_call.append((time.perf_counter() - t) * 1e3 / (hi - lo))
            ids.extend(got)
        per_round.append((time.perf_counter() - t_round) * 1e3 / nq)
    return per_call, per_round, ids


def stored_code_parity(engine: Engine, ds: Dataset, nq: int, kmax: int, sparams: dict[str, Any],
                       reference: list[tuple[IdMatrix, IdMatrix]]) -> dict[str, Any] | None:
    """Complete top-k ( integer score, id ) lists from this cell's batch and worker
    settings against the single-query, one-worker path. Engines without a stored-code
    score return None."""
    batch = int(sparams.get("batch", 1))
    bad: list[int] = []
    for lo in range(0, nq, batch):
        hi = min(lo + batch, nq)
        got = engine.stored_code_scores(ds.queries[lo:hi], kmax, sparams)
        if got is None:
            return None
        for j in range(hi - lo):
            want_s, want_i = reference[lo + j]
            if not (np.array_equal(got[0][j], want_s) and np.array_equal(got[1][j], want_i)):
                bad.append(lo + j)
    return {"against": "single query, threads=1", "queries": nq, "k": kmax, "mismatched_queries": len(bad), "first_bad": bad[:5]}


def _quality(ds: Dataset, ids: list[IdVector], ks: list[int]) -> dict[str, float | None]:
    gt: IdMatrix = ds.ground_truth
    out: dict[str, float | None] = {f"recall_at_{k}": float(np.mean([recall(ids[i], gt[i], k) for i in range(len(ids))])) for k in ks}
    if ds.qrels is not None:
        qrels = ds.qrels
        for k in ks:
            vals = [len(set(ids[i][:k].tolist()) & qrels[i]) / len(qrels[i]) for i in range(len(ids)) if qrels[i]]
            out[f"qrels_recall_at_{k}"] = float(np.mean(vals)) if vals else None
    return out


def run(suite_path: str, out_dir: str | None = None, only: list[str] | None = None, reverse: bool = False) -> Path:
    """Run a suite. `only` keeps the engine entries with these labels, so a single
    cell can be rerun from the canonical suite instead of a copied one."""
    suite: dict[str, Any] = json.loads(Path(suite_path).read_text())
    if only:
        unknown = set(only) - {e.get("label", e["engine"]) for e in suite["engines"]}
        if unknown:
            raise SystemExit(f"--only names labels not in {suite_path}: {sorted(unknown)}")
        suite["engines"] = [e for e in suite["engines"] if e.get("label", e["engine"]) in only]
        suite["only"] = sorted(only)
    if reverse:
        # A repetition in the opposite engine order, so drift does not favour one engine.
        suite["engines"] = suite["engines"][::-1]
        suite["reversed"] = True
    stamp = time.strftime("%Y%m%dT%H%M%S")
    run_name = suite["name"] + ("-only-" + "+".join(sorted(only)) if only else "") + ("-reversed" if reverse else "")
    out = Path(out_dir) if out_dir else BENCH / "results" / f"{run_name}-{stamp}"
    out.mkdir(parents=True, exist_ok=True)
    work = BENCH / "work"
    manifest: dict[str, Any] = {"suite": suite, "suite_path": str(suite_path), "provenance": host.provenance(), "started": stamp, "datasets": {}}
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1))
    results = out / "results.jsonl"
    rounds = int(suite.get("rounds", 3))
    # How long a cell waits for a quiet host. Measurement suites wait; a smoke
    # suite sets 0 and still records both samples, so its cells read unqualified
    # whenever the host was busy rather than pretending otherwise.
    gate_wait = float(suite.get("gate_wait_s", 1200))
    ks: list[int] = [int(k) for k in suite.get("k", [10, 100])]
    kmax = max(ks)
    for dspec in suite["datasets"]:
        ds = datasets.load(dspec)
        manifest["datasets"][ds.name] = {**ds.provenance, "metric": ds.metric, "dims": ds.dims}
        (out / "manifest.json").write_text(json.dumps(manifest, indent=1))
        nq = min(len(ds.queries), int(suite.get("queries") or len(ds.queries)))
        for espec in suite["engines"]:
            name: str = espec["engine"]
            params: dict[str, Any] = espec.get("build", {})
            label: str = espec.get("label", name)
            engine = ENGINES[name](work / f"{ds.name}-{label}", ds.metric, ds.dims, params)
            base_record: dict[str, Any] = {"dataset": ds.name, "engine": name, "label": label, "build_params": params}
            try:
                gate0 = host.wait_quiet(gate_wait)
                phases = engine.build(ds.base, ds.fit)
                size = engine.bytes_on_disk()
                build = {"phases_s": phases, "gate_start": gate0, "gate_end": host.vmstat(), "bytes_on_disk": size, "describe": engine.describe()}
                verification = None
                if engine.exact and engine.scores_float_metric:
                    verification = verify_exact(engine, ds, kmax, min(nq, int(suite.get("verify_queries", 50))))
                    if verification["mismatches"]:
                        raise RuntimeError(f"exact engine disagrees with float ground truth: {verification}")
                reference: list[tuple[IdMatrix, IdMatrix]] | None = None
                for sparams in espec.get("search", [{}]):
                    parity = None
                    if engine.stored_code_scores(ds.queries[:1], kmax, {"threads": 1}) is not None and (
                            int(sparams.get("batch", 1)) > 1 or int(sparams.get("threads", 1)) > 1):
                        if reference is None:
                            reference = []
                            for qi in range(nq):
                                one = engine.stored_code_scores(ds.queries[qi : qi + 1], kmax, {"threads": 1})
                                assert one is not None
                                reference.append((one[0][0], one[1][0]))
                        parity = stored_code_parity(engine, ds, nq, kmax, sparams, reference)
                        if parity and parity["mismatched_queries"]:
                            raise RuntimeError(f"batched stored-code results differ from the single-query path: {parity}")
                    gate_start = host.wait_quiet(gate_wait)
                    # Wall-clock edges, so a cell can be matched against another workload's window.
                    started = time.strftime("%Y-%m-%dT%H:%M:%S%z")
                    per_call, per_round, ids = _time_cell(engine, ds, nq, kmax, rounds, sparams)
                    ended = time.strftime("%Y-%m-%dT%H:%M:%S%z")
                    gate_end = host.vmstat()
                    quality = _quality(ds, ids, ks)
                    # Some engines return fewer than k rows ( pgvector HNSW returns at
                    # most ef_search ); recall@k then measures truncation, not search.
                    returned = float(np.mean([len(r) for r in ids]))
                    lat_a = np.array(per_call)
                    batch = int(sparams.get("batch", 1))
                    record = {**base_record, "search_params": sparams, "queries": nq, "rounds": rounds, "k_searched": kmax,
                              "batch": batch, "timing": "latency per query" if batch == 1 else f"wall per query in calls of {batch} ( throughput )",
                              "latency_ms": {p: float(np.percentile(lat_a, q)) for p, q in (("p50", 50), ("p95", 95), ("p99", 99))} | {"mean": float(lat_a.mean())},
                              "round_ms_per_query": per_round,
                              **quality, "returned_mean": returned, "short_results": returned < kmax,
                              "build": build, "verification": verification, "stored_code_parity": parity,
                              "bytes_per_doc": (size / len(ds.base)) if size else None,
                              "timed_from": started, "timed_to": ended,
                              "gate_start": gate_start, "gate_end": gate_end, "qualified": gate_start["quiet"] and gate_end["quiet"]}
                    _append(results, record)
                    r10 = quality.get("recall_at_10")
                    print(f"{ds.name} {label} {sparams}: p50 {record['latency_ms']['p50']:.3f} ms  r@10 {r10 if r10 is None else round(r10, 3)}"
                          f"{'' if record['qualified'] else '  ( not quiet )'}", flush=True)
            except Unsupported as e:
                _append(results, {**base_record, "unsupported": str(e)})
                print(f"{ds.name} {label}: unsupported ( {e} )", flush=True)
            except Exception as e:  # recorded; the suite continues with the next configuration
                _append(results, {**base_record, "error": str(e), "traceback": traceback.format_exc()})
                print(f"{ds.name} {label}: ERROR {e}", flush=True)
            finally:
                engine.close()
    manifest["finished"] = time.strftime("%Y%m%dT%H%M%S")
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1))
    return out

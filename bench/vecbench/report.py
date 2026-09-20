"""Markdown report: every cell, then the fastest qualified cell per recall band.

Unqualified cells are listed but never chosen, and a recall band an engine
never reaches is shown as such rather than interpolated.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

BANDS: list[tuple[float, float]] = [(0.80, 0.90), (0.90, 0.95), (0.95, 0.98), (0.98, 0.995), (0.995, 1.01)]


def _fmt(value: float | None, digits: int = 3) -> str:
    return "-" if value is None else f"{value:.{digits}f}"


def _cell_row(r: dict[str, Any]) -> str:
    if "error" in r or "unsupported" in r:
        why = f"unsupported: {r['unsupported']}" if "unsupported" in r else f"ERROR: {str(r['error'])[:80]}"
        return f"| {r['label']} | `{json.dumps(r['build_params'])}` | - | {why} | | | | | | | |"
    build_s = sum(float(v) for v in r["build"]["phases_s"].values())
    return (f"| {r['label']} | `{json.dumps(r['build_params'])}` | `{json.dumps(r['search_params'])}` | {_fmt(r.get('recall_at_10'))} | "
            f"{_fmt(r.get('recall_at_100'))} | {_fmt(r.get('qrels_recall_at_10'))} | {_fmt(r['latency_ms']['p50'])} | "
            f"{_fmt(r['latency_ms']['p95'])} | {_fmt(r.get('bytes_per_doc'), 0)} | {build_s:.1f} | {'yes' if r['qualified'] else 'no'}"
            f"{' ( returned ' + _fmt(r.get('returned_mean'), 1) + ' < k )' if r.get('short_results') else ''} |")


def render(result_dir: str) -> str:
    d = Path(result_dir)
    manifest: dict[str, Any] = json.loads((d / "manifest.json").read_text())
    rows: list[dict[str, Any]] = [json.loads(line) for line in (d / "results.jsonl").read_text().splitlines() if line.strip()]
    out = [f"# {manifest['suite']['name']} ( {manifest['started']} )", "", "## Provenance", "", "```json",
           json.dumps(manifest["provenance"], indent=1), "```", "",
           "Each latency is one query per call. FAISS search uses one OpenMP thread; haiiie uses",
           "the `threads` search parameter ( default 1 ). Served engines may use server-side",
           "CPU beyond the calling connection. Build parallelism differs by engine. The fastest",
           "qualified cells below are grouped by recall, not by worker budget; compare resources",
           "and build settings before interpreting a cross-engine latency difference.", ""]
    for name, meta in manifest["datasets"].items():
        cells = [r for r in rows if r.get("dataset") == name]
        out += [f"## {name}", "", f"`{json.dumps(meta)}`", "",
                "| engine | build | search | r@10 | r@100 | qrels@10 | p50 ms | p95 ms | B/doc | build s | qualified |",
                "|---|---|---|---|---|---|---|---|---|---|---|"]
        out += [_cell_row(r) for r in cells]
        out += ["", "### Fastest qualified cell per recall@10 band", "",
                "| engine | " + " | ".join(f"[{a:.3f}, {b:.3f})" for a, b in BANDS) + " |", "|---|" + "---|" * len(BANDS)]
        # Batched cells measure throughput, not request latency; they get their own table.
        timed = [r for r in cells if "latency_ms" in r and int(r.get("batch", 1)) == 1]
        for label in sorted({str(r["label"]) for r in timed}):
            line = [label]
            for a, b in BANDS:
                ok = [r for r in timed if r["label"] == label and r["qualified"] and a <= float(r["recall_at_10"]) < b]
                best = min(ok, key=lambda r: float(r["latency_ms"]["p50"])) if ok else None
                line.append(f"{best['latency_ms']['p50']:.2f} ms" if best else "-")
            out.append("| " + " | ".join(line) + " |")
        batched = [r for r in cells if "latency_ms" in r and int(r.get("batch", 1)) > 1]
        if batched:
            out += ["", "### Batched calls ( wall ms per query = throughput, not request latency )", "",
                    "| engine | search | r@10 | median call ms/query | rounds ms/query | stored-code parity | qualified |",
                    "|---|---|---|---|---|---|---|"]
            for r in batched:
                par = r.get("stored_code_parity")
                par_s = "-" if par is None else f"{par['queries'] - par['mismatched_queries']}/{par['queries']}"
                rounds_s = ", ".join(f"{x:.2f}" for x in r.get("round_ms_per_query", []))
                out.append(f"| {r['label']} | `{json.dumps(r['search_params'])}` | {_fmt(r.get('recall_at_10'))} | "
                           f"{_fmt(r['latency_ms']['p50'])} | {rounds_s} | {par_s} | {'yes' if r['qualified'] else 'no'} |")
        out.append("")
    return "\n".join(out)

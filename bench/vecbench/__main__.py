"""CLI.

  python -m vecbench run <suite.json> [--out DIR] [--only LABEL[,LABEL...]] [--reverse]
  python -m vecbench report <results-dir>      writes report.md beside the results
  python -m vecbench fetch <ann-benchmarks-name>
  python -m vecbench prepare-miracl --lang {en,ja} --model {e5-small,ruri-v3-70m}
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

from . import datasets, report, runner


def main() -> None:
    p = argparse.ArgumentParser(prog="vecbench")
    sub = p.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("suite")
    r.add_argument("--out")
    r.add_argument("--only", help="comma-separated engine labels to run from the suite")
    r.add_argument("--reverse", action="store_true", help="run the engines in reverse suite order")
    rp = sub.add_parser("report")
    rp.add_argument("results")
    pm = sub.add_parser("prepare-miracl", help="fetch, sample and embed a MIRACL corpus into data/miracl/")
    pm.add_argument("--lang", required=True)
    pm.add_argument("--model", required=True)
    f = sub.add_parser("fetch")
    f.add_argument("name", choices=sorted(datasets.ANN_BENCHMARKS))
    a = p.parse_args()
    if a.cmd == "run":
        out = runner.run(a.suite, a.out, a.only.split(",") if a.only else None, a.reverse)
        (out / "report.md").write_text(report.render(str(out)))
        print(f"results: {out}")
    elif a.cmd == "report":
        text = report.render(a.results)
        (Path(a.results) / "report.md").write_text(text)
        print(text)
    elif a.cmd == "prepare-miracl":
        from . import miracl

        print(json.dumps(miracl.prepare(a.lang, a.model), indent=1, ensure_ascii=False))
    else:
        print(datasets.fetch(a.name))


if __name__ == "__main__":
    main()

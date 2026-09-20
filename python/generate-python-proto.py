#!/usr/bin/env python3
"""Regenerate and verify Python stubs from the sole haiiie v1 proto source."""

from __future__ import annotations

import argparse
import difflib
import tempfile
from pathlib import Path

from grpc_tools import protoc

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "haiiie-proto/proto/haiiie.v1.proto"
OUTPUT = Path(__file__).resolve().parent / "haiiie/_generated"
FILES = ("haiiie_v1_pb2.py", "haiiie_v1_pb2_grpc.py")


def generate(directory: Path) -> None:
    # The wire package keeps its dotted name. The temporary filename uses an
    # underscore because protoc derives Python import names from filenames.
    source = directory / "haiiie_v1.proto"
    source.write_bytes(SOURCE.read_bytes())
    status = protoc.main(
        [
            "grpc_tools.protoc",
            f"-I{directory}",
            f"--python_out={directory}",
            f"--grpc_python_out={directory}",
            str(source),
        ]
    )
    if status != 0:
        raise SystemExit(status)
    grpc = directory / FILES[1]
    code = grpc.read_text()
    original = "import haiiie_v1_pb2 as haiiie__v1__pb2"
    if code.count(original) != 1:
        raise RuntimeError("generated gRPC import changed; review generator")
    grpc.write_text(code.replace(original, "from . import haiiie_v1_pb2 as haiiie__v1__pb2"))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if stubs differ")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temporary:
        directory = Path(temporary)
        generate(directory)
        for name in FILES:
            expected = (directory / name).read_text()
            target = OUTPUT / name
            if args.check:
                actual = target.read_text() if target.exists() else ""
                if actual != expected:
                    print("".join(difflib.unified_diff(
                        actual.splitlines(keepends=True),
                        expected.splitlines(keepends=True),
                        fromfile=str(target),
                        tofile="regenerated",
                    )))
                    raise SystemExit(f"{target} is stale; regenerate it")
            else:
                target.write_text(expected)


if __name__ == "__main__":
    main()

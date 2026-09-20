"""Discover first-party Rust crates from Cargo's workspace declaration."""

from __future__ import annotations

import tomllib
from pathlib import Path


def member_paths(root: Path) -> list[Path]:
    with (root / "Cargo.toml").open("rb") as file:
        members = tomllib.load(file)["workspace"]["members"]
    found: set[Path] = set()
    for member in members:
        matches = list(root.glob(member))
        if not matches:
            raise ValueError(f"workspace member pattern {member!r} matches no crate")
        for path in matches:
            if not (path / "Cargo.toml").is_file():
                raise ValueError(f"workspace member {path} has no Cargo.toml")
            found.add(path)
    return sorted(found)

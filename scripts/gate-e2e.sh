#!/usr/bin/env bash
# Rust-hosted Monty scenarios over real yesnod and haiiied processes.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --bin haiiied
cargo build --manifest-path ../yesno/Cargo.toml -p yesno-server --bin yesnod
cargo run -p haiiie-e2e -- "$@"

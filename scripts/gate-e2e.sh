#!/usr/bin/env bash
# Rust-hosted Monty scenarios over real yesnod and haiiied processes.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --bin haiiied
# These are distinct Cargo workspaces. Do not reuse the same artifact directory:
# a dependency of haiiie and a primary yesno workspace crate can otherwise retain
# conflicting crate identities under a shared CARGO_TARGET_DIR.
if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
    e2e_target=$(realpath "$CARGO_TARGET_DIR")
    yesnod_target="$e2e_target/yesnod-workspace"
    cargo build --locked --manifest-path ../yesnodb/Cargo.toml --target-dir "$yesnod_target" -p yesno-server --bin yesnod
    export YESNOD_BIN="${YESNOD_BIN:-$yesnod_target/debug/yesnod}"
    export HAIIIED_BIN="${HAIIIED_BIN:-$e2e_target/debug/haiiied}"
else
    cargo build --locked --manifest-path ../yesnodb/Cargo.toml -p yesno-server --bin yesnod
fi
cargo run -p haiiie-e2e -- "$@"

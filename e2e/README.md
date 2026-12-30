# Real-process E2E scenarios

This harness follows yesno's Rust-hosted Monty model. Checked-in `.py` files
script operational sequences, but run inside the Monty interpreter; CPython,
`uv`, NumPy and the Python binding are not involved. Monty grants them no
filesystem, process, environment or network access. Rust host verbs manage
separate `haiiied` and `yesnod` processes, call haiiie's gRPC API, and compute
an independent full-sort Hamming oracle.

From the repository root:

```console
./scripts/gate-e2e.sh
./scripts/gate-e2e.sh --list
./scripts/gate-e2e.sh --show-output follower_replica
./scripts/gate-e2e.sh --timeout 180 follower_restart
```

The script builds both binaries before running the scenarios. With a custom
`CARGO_TARGET_DIR`, it isolates yesnod artifacts in a child workspace directory. For direct
iteration after a build, use `cargo run -p haiiie-e2e -- follower_replica`.
`HAIIIED_BIN` and `YESNOD_BIN` can select existing binaries. Every scenario
gets fresh data directories and ports; its child processes are reaped on
completion or failure. Logs and configs remain in `.agents-workspace/tmp/e2e/`
for review. The default limit is 120 seconds per scenario. A scenario with no
`assert` or no host-verb call fails rather than passing vacuously.

The scenarios cover embedded mutation/reopen, socket commits and owner
restart, follower bootstrap/catch-up/write refusal, and follower restart after
missing a leader write. The follower can report `/readyz` before bootstrap
opens the database; the replica scenario starts haiiied in that gap and checks
its retry behavior. Each replica comparison waits for catch-up before checking
exact hits, so it makes no read-after-write claim.

The local fixture uses loopback HTTP with yesno's explicit insecure replication
option. It does not install either Helm chart, exercise mTLS, perform operator
promotion, or validate PVC/Secret behavior in Kubernetes. Those remain live
cluster acceptance work.

The progressive arena/inline scenarios call the production Scaled12 codec and
peer directly from the Rust host against a separate yesnod. They compare full
ordered integer dots from explicit signed fields, then check follower bootstrap,
changed rows, deletion, catch-up and owner restart. They need no Python runtime.

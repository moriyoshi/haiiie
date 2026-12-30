# Python, Service and Replica Boundaries

## Summary

Python and gRPC preserve exact stored-code meanings while adapting inputs,
errors and index lifecycle. Replica deployments delegate directory ownership,
replication and promotion to yesnod/operator rather than recreating that
orchestration. Process scenarios and live chart smokes establish different
parts of this boundary.

## Key Facts

- Python projects, native binding, generated stubs and tests all live under
  `python/`; the native crate is a Cargo workspace member.
- BinaryIndex uses stable caller IDs and exact Hamming distances; it does
  not implicitly allocate IDs from `ntotal`.
- Embedded mode owns its directory lock in-process and does not inherit
  yesnod replication/PITR/operator behavior.
- Replica reads can lag the leader. A follower write is ReadOnlyReplica /
  gRPC FAILED_PRECONDITION, not a generic INTERNAL error.
- Monty scenario files execute in a Rust host, without a CPython dependency.
- Local insecure cluster smoke is not cross-cluster TLS or recovery proof.

## Details

### Python and typed service semantics

BinaryIndex accepts `numpy.uint8` matrices `(n, d/8)` and returns int32
Hamming distances plus int64 IDs, padding with max int32 and -1. The service
client derives distance from the exact wire integer score, not the display
float. `add_with_ids` and `delete` preserve caller identity; term updates are
additive. Implicit add refuses because a live count cannot reserve unique
IDs through deletes and concurrent writers. Legal binary IDs are bounded
by geometry and the 20-bit STAT block field; ATTR terms have their own bound.

Local `open_local` creates or reopens the same score contract, owns
Index<YesnoStore>, supports checkpoint and releases the lock on close.
Model-bound ResidualIndex/Scaled8Index/Scaled12Index bind canonical models,
consume transient embeddings and return named exact integer scores. Wrong
models or interpreting a model-bound index as binary refuse. Residual and
scaled batches use one snapshot; a mid-batch failure cannot silently switch
versions. Unfiltered full scaled tiles additionally share reads/decode;
current feature dispatch and its numeric evidence are in
`scaled-batching-and-simd.md`.

The single protobuf source uses explicit query/document variants. Generated
Python output is checked for drift. Frontend ingest uses bounded row and
byte budgets; service streaming failures disclose that a committed prefix
may exist. Full array comparisons and exact status checks are stronger than
ID-only or generic `is_err` conformance.

### Logging without hot-core dependencies

`haiiied` installs tracing-subscriber with `RUST_LOG`, default info. Request
spans are debug; search completion records query kind, counts, block work,
retries and versions, without logging codes/embeddings/terms. Ingest logs
completion at info, committed prefixes at debug and failures at warn.
Core keeps its two direct dependencies and allocation-sensitive scorer
without tracing. The original tracing change passed its gate but did not
measure logging overhead; no overhead ratio is inferred here.

### Two supported sidecar constructions

| Shape | Database/orchestration owner | Haiiie rendezvous | Routing limitation |
|---|---|---|---|
| Operator-managed cluster | yesno operator and one yesnod per Pod | `spec.plugin`, shared local socket in every instance | Follower Service can temporarily lose its endpoint during promotion |
| Standalone external follower | yesnod follower in a Recreate Pod with retained PVC | Socket shared with haiiied; only yesnod mounts data | No promotion/discovery loop; external leader must authorize replica |

The replica-only operator values serve existing data and omit create/Flight/
control writers. Plugin spec applies to every Pod, so the leader still gets
a haiiie container. A follower Service needs at least two instances; negative
renders reject the single-instance profile. The standalone chart requires
explicit opt-in for HTTP, or a leader-authorized certificate Secret for HTTPS.

Socket existence and `/readyz` once preceded actual follower DB availability.
The startup adapter maps only wire Unavailable to a retryable connection
condition; malformed data remains hard failure. A local loopback HTTP
leader/follower smoke verified bootstrap, exact filtered reads, refused
writes and catch-up; it was not Kubernetes or secure-profile validation.

### Process and cluster evidence

`haiiie-e2e` owns subprocesses, bounded readiness/RPCs and a full-sort
XOR/Hamming oracle. Monty grants only fixture verbs; each scenario has fresh
directories and retained configs/logs. Scenarios cover embedded reopen,
peer owner restart, follower catch-up/write refusal and restart after missed
writes. A script-shaped test must actually assert and touch its fixture.
The CPython prototype was replaced, not retained as the harness entry point.
Clean `44d44ee` integration later passed all four scenarios; path length
setup failures were fixed before claiming protocol exercise.

The local k3d smoke used Kubernetes v1.35.5, haiiie `b29114d` worktree,
dirty yesno `b6973dc`, local operator/images and local-path PVCs. Two
operator-managed instances reached Ready, replicated exact filtered data,
and recovered after leader Pod deletion with term-1 promotion and Service
movement. A standalone follower in another namespace joined through
explicitly insecure HTTP and caught up a later write. Both charts passed
Helm lint. This proves that evaluation path, not pinned published images,
external-network TLS, Secret rotation, PVC recovery or upgrade replacement.

Secure sidecar on-demand checkpoint still lacks operator client mTLS support
in the control worker. Operator authorization for arbitrary external replica
certificates is also absent from the reviewed deployment. These surviving
actions remain in TODO; an insecure test cannot close them. Haiiie's public
gRPC authentication/TLS is separately unbuilt and recorded there.

## Files

- `python/pyproject.toml`, `python/src/lib.rs` and `python/haiiie/`: frontend.
- `python/generate-python-proto.py`: generated-stub verification.
- `haiiie-grpc/src/convert.rs` and `service.rs`: typed errors and request spans.
- `haiiie-cli/src/bin/haiiied.rs`: ownership/startup/tracing.
- `charts/haiiie-sidecar/` and `charts/haiiie-external-replica/`: deployment shapes.
- `haiiie-e2e/src/world.rs`, `e2e/` and `scripts/gate-e2e.sh`: process scenarios.

## Test Coverage

The Python CI-equivalent checks build haiiied, check generated stubs and run
`uv run --extra test pytest -q tests` from python with HAIIIED_BIN set.
Local tests compare independent NumPy scores through checkpoint/close/reopen;
real-server tests compare full FAISS BinaryFlat arrays. Final scaled caller
source passed all 28 Python tests on clean `44d44ee` integration. Routine
Rust, real-process and live Kubernetes evidence remain separate layers.

## Pitfalls

Rebuilding Rust source does not ensure Python loaded a fresh native extension;
explicit Maturin/uv reinstall and module provenance matter. `.py` suffix does
not imply CPython for Monty. A lock released in one process does not grant
two independent embedded opens. Operator-managed promotion is not a feature
implemented by the external-replica chart.

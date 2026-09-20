# haiiie with an external yesno read replica

This chart runs one haiiied container beside one read-serving yesnod follower.
The follower owns its own persistent data directory, pulls from an external
leader's replication endpoint, and serves haiiie over a Unix socket shared only
inside the Pod. Haiiie never mounts the database PVC. Clients reach haiiie
through one ClusterIP Service.

This is a static read replica, not another cluster controller. The chart does
not elect or promote a leader, create a replication identity, authorize that
identity on the leader, or redirect the follower after leader failover. Give it
a stable leader Service URL, or update the chart when the leader URL changes.
Install several releases, each with its own PVC and identity, for several
independent read replicas.

## Prerequisites

Build or supply the yesnod and haiiie images at the revisions your leader and
this repository require. The provided images run as UID 10001; both containers
in this chart use that UID so the peer can open the owner-only plugin socket.
Use a **local filesystem** StorageClass for yesnod's mmap-backed data. The
chart retains its PVC when uninstalled; remove it separately only after
confirming that the replica data is no longer needed.

Create the haiiie index on the leader first. The follower copies it; haiiied
opens it without `--create-dims`. The `haiiie.namespace` value must name that
existing index. A model-bound residual index also requires its exact model in
the haiiie image, named by `haiiie.residualModelPath`.

For HTTPS, create one Secret containing `ca.crt` (leader trust), `tls.crt`
(replica client certificate) and `tls.key` (its key). The **leader must
explicitly authorize this certificate for replication**. yesno-operator's
current cert-manager configuration authorizes only certificates it creates for
its own cluster instances, so an arbitrary external replica cannot join that
secure topology by installing this chart alone. Use a leader configured to
admit the replica, or add external-replica identity support upstream. The
Secret is mounted only in yesnod, not in haiiie.

## Render and install

The chart requires a leader URL and a local StorageClass. HTTPS additionally
requires an existing Secret:

```console
helm lint charts/haiiie-external-replica \
  --set leader.endpoint=https://leader-rw.example:50052 \
  --set leader.tls.secretName=haiiie-replica-tls
helm install search charts/haiiie-external-replica --namespace search \
  --set leader.endpoint=https://leader-rw.example:50052 \
  --set leader.tls.secretName=haiiie-replica-tls \
  --set yesno.image=registry.example/yesnod:tag \
  --set haiiie.image=registry.example/haiiie:tag \
  --set yesno.storage.storageClassName=local-storage
```

An HTTP endpoint is only available with the explicit
`--set leader.allowInsecure=true` evaluation option. The chart does not expose
yesnod's Flight port or the follower's metrics port through a Service.
`/readyz` reports that yesnod is connected and following, but may succeed
before bootstrap opens the database. Haiiied retries that temporary gap, and
`haiiie describe` makes its container ready only when the replicated index can
be read. Both must be ready before the Pod enters the Service. Readiness does
not bound replication lag: a follower can return exact results for an older
version, and read-after-write is not guaranteed.

The deployment is fixed at one Pod with `Recreate` updates so two yesnod
processes never open its PVC together. The mounted config changes trigger a
replacement Pod. Rotate a TLS Secret with a rollout restart because yesnod
reads the certificate at startup. Haiiie's public gRPC listener has no TLS or
authentication; place its Service behind a trusted boundary. Ingest requests
to this read replica fail because yesnod refuses writes on a follower. Route
writes to the leader separately.

The chart has been rendered, its generated follower config passed
`yesnod --check-config`, and it was installed in a local k3d cluster against an
operator-managed leader using the explicit insecure HTTP evaluation option.
The follower bootstrapped, returned an exact filtered result, and caught up a
later leader write. This was an integration smoke with locally built images,
not release evidence for a pinned operator or a test across a network boundary.
The chart has not joined an authorized HTTPS leader. Secret rotation, PVC
recovery, upgrade replacement, and readiness through a forced rebootstrap still
need testing before using it as an availability guarantee.

# haiiie sidecar chart

This chart creates one `YesnoCluster` and a Service for the haiiie peer in the
operator-managed Pods. It does not create a second Deployment or mount yesnod's
data PVC in haiiie. The operator creates the shared `/run/yesno/plugin.sock`
volume, gives both containers uid 10001, and restarts the peer with its instance
on promotion. The chart's default Service selects the **current leader** by the
operator's role label; set `service.followers.enabled=true` only when potentially
stale reads are acceptable.

## Prerequisites and image

Install yesno's `yesno-operator` CRD and controller first. Provide a local
filesystem StorageClass suitable for yesnodb's mmap-backed data, and build the
yesnod image as described by the operator. Neither upstream nor this chart
publishes an image. The haiiie image must contain `/usr/local/bin/haiiied` as
its entrypoint and `/usr/local/bin/haiiie` for the query-aware readiness probe.
The supplied build uses the exact public yesno commit in `YESNO_REVISION`:

```console
docker build -f dist/Dockerfile -t haiiie:local .
helm lint charts/haiiie-sidecar
helm template search charts/haiiie-sidecar
```

Load or push both images so the cluster can pull them. Replace `yesnod:local`
and `haiiie:local` with those image names. The operator's `storageClassName`
and the chart's cert-manager names are cluster-specific.

## Evaluation install

The default values are an **unauthenticated evaluation profile** for a trusted
namespace. yesnod's control listener uses plaintext, and haiiie's
gRPC listener has no authentication or TLS. The sidecar uses Flight on Pod loopback for bulk commits and control for
checkpoints while creating a 256-bit binary index in namespace 1. Socket
writes work without Flight, up to yesnod's advertised per-frame write limit
( 16,384 operations by default ). Flight remains enabled here for larger
atomic batches. There are two yesnod instances, one leader and one asynchronous
follower. Query traffic goes to the leader Service unless the follower Service
is explicitly enabled.

```console
helm install search charts/haiiie-sidecar --namespace search --create-namespace \
  --set yesno.image=registry.example/yesnod:tag \
  --set plugin.image=registry.example/haiiie:tag \
  --set yesno.storage.storageClassName=local-storage
kubectl get yesnocluster search -n search
kubectl get service search-haiiie-rw -n search
```

The Service is `ClusterIP`; expose it only through a boundary that supplies
client authentication and transport protection. There is no chart-managed
Ingress. A follower can lag an acknowledged leader write, and yesno replication
is asynchronous, so failover alone is not a zero-data-loss guarantee.

`haiiied` retries only missing, refused or temporarily unavailable peer opens
while yesnod starts or reboots. Invalid index metadata, a wrong residual model
and malformed channel frames fail rather than looping. Readiness executes
`haiiie describe`, which performs a snapshot-backed read; checking only the
socket would report ready before yesnod has opened its database. Liveness
checks the local gRPC port so a temporarily unavailable snapshot does not
restart a live process.

## Read-serving replica profile

`values-replica.yaml` routes the haiiie Service only to follower Pods. Each
follower yesnod pulls the leader's WAL, serves a read-only local database, and
answers its colocated haiiied over `/run/yesno/plugin.sock`. Haiiied never
mounts the data PVC. The operator still owns the yesno leader, replication,
PVCs, Pod replacement and promotion; this profile does not add a second
orchestrator. Create the index on the leader before enabling replica reads:

```console
helm template search charts/haiiie-sidecar -f charts/haiiie-sidecar/values-replica.yaml
# For the cert-manager topology, put the replica overlay last:
helm template search charts/haiiie-sidecar \
  -f charts/haiiie-sidecar/values-secure.yaml \
  -f charts/haiiie-sidecar/values-replica.yaml
```

The rendered `-haiiie-ro` Service selects `yesnodb.io/role: follower` and
tracks role changes without a Helm upgrade. It sends no haiiie traffic to the
leader. There is still a haiiie container in the leader Pod because the
operator's `spec.plugin` applies to every instance. The gRPC service still has
an Ingest method, but yesnod refuses writes on a follower; clients should use
a leader endpoint for writes. Follower queries see a locally consistent
snapshot that may lag an acknowledged leader commit. There is no
read-after-write guarantee. With only two yesno instances, promotion of the
sole follower temporarily leaves no follower endpoint until another instance
returns; use three instances when continued replica reads after one failure
are required.

This profile follows the leader of **the same `YesnoCluster`**. The operator
currently generates each follower's leader URL from the cluster's own `-rw`
Service and has no external-leader field. A yesnod follower can be configured
manually to follow an external leader, but that is a separate deployment shape;
secure replication also requires that leader to authorize the follower's
certificate. This chart does not claim to attach to an external cluster.

## Secure socket-write profile

`values-secure.yaml` selects the operator's cert-manager mTLS topology and
turns off the peer's Flight and control connections. It opens an existing
index and can commit through the operator-owned Unix socket. Explicit
checkpoint requests are unavailable in this profile. Fresh-cluster creation
with both leader and follower sidecars still needs a live operator test. Set the Issuer and CA Secret
names to resources in the same namespace, then render with:

```console
helm template search charts/haiiie-sidecar -f charts/haiiie-sidecar/values-secure.yaml
```

The operator does not mount client credentials or arbitrary Secret volumes into
`spec.plugin`, and haiiie's peer Flight/control workers do not use client mTLS.
The template therefore rejects enabling those workers in secure mode. The
socket accepts bounded atomic point/range batches; larger single batches and
explicit checkpoint requests still need those interfaces.
Even in this profile, haiiie's **client-facing** gRPC port has no TLS or auth;
keep its Service behind a trusted boundary. A model-bound residual index can be
served if the matching model file is baked into the plugin image and
`plugin.index.residualModelPath` names it.

The chart supports one haiiie namespace per `YesnoCluster`. Its Service
selectors use the operator's stable `app.kubernetes.io/instance` and
`yesnodb.io/role` labels, so leader promotion updates routing without a Helm
upgrade. Keep the release/cluster name to a simple DNS label of at most 48
characters; longer names are rewritten by the operator and would break a
selector copied verbatim from the chart.

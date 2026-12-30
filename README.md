# haiiie

Haiiie is an exact stored-code vector search engine built on
[yesnodb](https://github.com/moriyoshi/yesnodb). It ranks bit-packed codes and
combines ranking with boolean filters. The server can embed yesnodb or run beside
yesnod as a peer, leaving yesnod in charge of the database directory.

> **Pre-release:** haiiie has not served a production workload. The measurements
> below come from one machine and named corpora or fixtures. They establish
> correctness and specific trade-offs, not a latency, recall or availability
> guarantee for another deployment.

## What a result means

An ordinary index returns the true top-k under one of four stored-code scores:
binary inner product, Hamming, Jaccard or cosine. A model-bound residual index
stores a 64-byte code per document and returns the true top-k under its named
signed-integer residual score. The embedded `Scaled8Index` and
`Scaled12Index` fit one integer range per coordinate, store packed signed
coordinates, and rank by exact integer dot product. All modes
admit arbitrary boolean filters, and ties are resolved deterministically.
Query embeddings are transient; neither embedding mode retains document floats.

**Exact refers to the stored-code score, not the original float embedding.**
Encoding can change which float neighbours rank highest. Embedding-mode recall must
be measured against exhaustive float search on the intended corpus and query
set; [the recall guide](docs/recall.md) explains the split and rank-boundary
measurements needed to interpret it. Filters do not introduce additional
search error: haiiie ranks the admitted documents exactly under the same code
score.

## Where it fits

Haiiie is aimed at exact top-k under selective filters, such as searching within
a tenant and a set of tags. Binary indexes keep both forward codes and inverted
posting lists. The planner chooses a scoring path per block from filter
selectivity; callers can force a path for comparison. Model-bound residual
indexes, `Scaled8Index` and `Scaled12Index` use the forward codes without binary postings. The default inverted
scorer uses a word-tiled bit-sliced accumulator; the slower carry-save and
ripple implementations remain exact oracles.

Unfiltered search still scales with corpus size. On matched queries, FAISS
BinaryFlat is **2.51x** faster than haiiie's embedded Auto path. FAISS is a
vector-index library, not a transactional OLTP store. It can [save and load indexes](https://github.com/facebookresearch/faiss/wiki/Index-IO,-cloning-and-hyper-parameter-tuning),
but the benchmark times in-memory index operations. Haiiie stores codes,
attributes and postings in yesnodb's transactional database; a yesnod-backed
deployment can use server-managed replication and recovery. Search latency
compares the ranking paths, not the capabilities of complete serving systems.

## Performance snapshot

The binary baseline measurements use yesno `b712a03`, haiiie `ed930ae`
code, and FAISS CPU 1.15.1 where named. The planner retake below compares that
baseline with the revised threshold. The current MIRACL batch frame uses clean
yesno `9ed609f` and a recorded haiiie working-tree snapshot. Its timings
passed CPU and disk quiet gates; historical exploratory cells are labelled.
The [journal](.agents/docs/JOURNAL.md) records construction, excluded cells
and source revisions.

| Workload | Result |
|---|---|
| Exact binary, 1,048,576 GloVe-derived D=256 codes | Haiiie and FAISS BinaryFlat returned identical distances and ID sets on **1,000/1,000** Hamming top-10 queries. On the same first 100 queries, five-pass one-thread medians were **2.314 ms** haiiie versus **0.921 ms** BinaryFlat. |
| Filtered, one in 1,024 IDs admitted | On those first 100 queries, haiiie took **0.380 ms** at **0.604 recall@10** against exact float-cosine truth. HNSW ef256 took **0.323 ms** at **0.342** recall; ef1024 took **1.557 ms** at **0.698** recall. |
| Residual code, held-out COCO | A fixed **64-byte** code averaged **0.7631 recall@10** across three fits, versus **0.7671** for a 72-byte stored-norm control. |
| Scaled8 and Scaled12, MIRACL EN/JA with e5 and ruri, about 1M documents each | With eight workers and batches of sixteen, Scaled8 took **7.3-7.9 ms/query** and Scaled12 **7.9-8.5**, versus FAISS Flat **14.3-14.5** at the same worker budget. These are warm throughput figures over 400 queries per cell, not request latency. Scaled8 float-neighbor recall@10 was **0.944-0.984**, Scaled12 **0.996-0.999**; 125 complete stored-code top-100 parity checks had zero mismatches. Build and ingest are excluded. |
| Separate-process peer, 262,144 D=256 documents | **0 full-hit mismatches** in 19,200 original comparisons and 4,800 bitmap-heavy rerun comparisons. On natural one-thread queries, Run-shaped lanes took **0.38-0.40 ms** embedded, **2.39-2.64 ms** arena and **1.72-1.89 ms** inline; bitmap-heavy lanes took **0.40-0.48**, **2.95-3.25** and **3.79-4.90 ms**, respectively. |

At one worker and one query per call, Scaled8 and Scaled12 remain **2.7-3.8x
slower** than in-memory FAISS Flat on those MIRACL corpora, while beating the
tested float-exact SQL scans. The tested sqlite-vector quantized scan took
about **30 ms/query** at **0.962-0.986** recall@10, also ahead of haiiie's
single-worker path. FAISS HNSW ef512 remains much faster at eight
workers and batch sixteen ( **0.43-0.52 ms/query** ) with **0.988-0.998**
float-neighbor recall@10. The batched haiiie result is an embedded path; a
served Scaled8/12 batch path has not been measured.

On the same 1M-document D=256 fixture, the revised wide-query planner now
tracks Gather at one-in-12, one-in-16 and one-in-24 filters. A quiet paired
old/new rerun at one in 24 measured **2.21-2.49 ms** per query before versus
**1.65-1.67 ms** after, with identical hits across paths. Narrower-query
thresholds are unchanged pending a qualified width sweep.

Ingest has a different frame from FAISS's in-memory `add`. One qualified
embedded binary point-write run reached **28,546 documents/s** and then spent
**1.40 s** checkpointing. On 96,903 COCO residual documents, the peer's Flight
container path reduced writer time from **8.24-8.73 s** point-wise to
**0.116-0.199 s** across two quiet runs per arm; 95 aligned tiles were accepted
and none declined. Encoding and checkpoint were separate, and peer top-10 IDs
matched the embedded baseline byte-for-byte. This applies to Flight; socket
`Apply` and servers without the container feature still use point writes. In a
separate 2026-10-04 run on yesno `52ab729`, the served socket point writer took
**0.835-0.847 s** for 8,192 COCO documents and 131 commits; checkpoint time was
separate.

Concurrent updates affect query tails. On a 2,097,152-document synthetic
binary index, changed-code writes with policy checkpoints yielded **21.97 ms p99**
at eight query threads, versus **5.40 ms p99** without a writer in the
qualified cells. The old same-code writer harness now emits no bit changes
and is only an idempotent-write control. Four of eight current timing cells
failed quiet-host gates; qualified cells still had background compile load.

## Running it

Embedded mode opens a local yesnodb directory. A simple binary index can be
created and served with Rust 1.98 or newer ( `rust-toolchain.toml` selects
1.98 for rustup users ):

```console
cargo build --release
./target/release/haiiied --data-dir ./data --namespace 1 --create-dims 256 &
./target/release/haiiie describe
```

The data directory is exclusively opened by the storage engine. For a
server-owned directory, run yesnod as the sole owner and start haiiied with
`--peer-socket`; it reads snapshots and container lanes and commits bounded
atomic batches over yesnod's local Unix channel. Optional Flight permits
larger atomic batches; the control endpoint enables checkpoint requests.
The [operations guide](docs/operations.md#what-runs) has
the exact flags, version pin and cutover behavior. The channel is local, not a
remote posting-list service; shipping posting lists over the network was a
separate, much more expensive experiment.

A [Rust-hosted real-process E2E harness](e2e/README.md) exercises embedded reopen,
peer writes and restarts, and follower bootstrap, catch-up and write refusal.
Its local process scenarios do not validate Kubernetes installation or mTLS.

The [sidecar Helm chart](charts/haiiie-sidecar/README.md) drafts this shape for
yesno's Kubernetes operator. Its replica-read profile sends queries to a
yesno follower colocated with haiiie while that follower replicates from the
operator-managed leader. A separate [external-replica chart](charts/haiiie-external-replica/README.md)
runs a single yesnod follower beside haiiie and follows a leader that admits
that follower's replication identity. Its default profile is an unauthenticated
evaluation cluster. Its cert-manager profile can read and commit through the socket, but explicit
checkpoint control still needs client credentials that the operator does not
project into the plugin. The chart has been rendered against
the operator CRD but has not been installed on a live cluster. Haiiie's
client-facing gRPC service has no authentication or TLS; keep it behind a
trusted boundary.

### Python client

The source tree includes a FAISS-shaped binary client and an embedded residual
client. The binary client accepts packed `uint8` matrices and returns exact
Hamming `(distances, ids)` arrays with `int32` and `int64` dtypes. Install
them from the Python project directory:

```console
cd python
uv sync
```

The binary client can connect to haiiied over gRPC or open an embedded
yesno directory in the Python process. Embedded mode holds the directory's exclusive lock, so yesnod
cannot open the same directory concurrently. It does not provide yesnod's
replication, PITR recovery or operator lifecycle.

```python
import numpy as np
from haiiie import BinaryIndex, term

codes = np.array([[1] + [0] * 31], dtype=np.uint8)  # one 256-bit code
with BinaryIndex.connect("127.0.0.1:50071") as index:
    index.add_with_ids(codes, np.array([42], dtype=np.int64), terms=[(7,)])
    distances, ids = index.search(codes, 10, filter=term(7))

# For an embedded index, create once, then reopen without create_dims.
with BinaryIndex.open_local("./data", create_dims=256) as index:
    index.add_with_ids(codes, np.array([42], dtype=np.int64), terms=[(7,)])
    index.checkpoint()
with BinaryIndex.open_local("./data") as index:
    distances, ids = index.search(codes, 10, filter=term(7))
```

A fitted residual model can also be used in the embedded process. The model
file is the same format accepted by `haiiied --residual-model`; the index binds
its identity at creation and refuses a different model on reopen. Input rows
are `float32` embeddings, which are encoded to 64-byte codes and not retained.
`search` returns the exact signed integer stored-code `(scores, ids)` in
`int64` arrays, sorted by decreasing score and ascending ID on ties. Empty
slots contain the minimum `int64` score and ID `-1`. This score is not the
original floating-point similarity.

```python
import numpy as np
from haiiie import ResidualIndex

with ResidualIndex.open_local("./residual-data", "./model.bin", create=True) as index:
    embeddings = np.zeros((2, index.d), dtype=np.float32)
    embeddings[:, 0] = [1.0, -1.0]
    index.add_with_ids(embeddings, np.array([42, 43], dtype=np.int64))
    scores, ids = index.search(embeddings[:1], 10)
    index.checkpoint()
with ResidualIndex.open_local("./residual-data", "./model.bin") as index:
    scores, ids = index.search(embeddings[:1], 10)
```

Residual Python search and ingest currently use the embedded store; the Python
client does not expose the server's residual gRPC interface. A failed ingest
may leave earlier bounded chunks committed. IDs are caller-assigned,
`add_with_ids` upserts, and supplied `terms` are additive. Each query row uses a
strict snapshot.

For a wider full-coordinate code, `Scaled12Index` fits the same kind of
shared integer scale model as `Scaled8Index`. It packs signed 12-bit
coordinates and discards source floats. Its signed `int64` score is the exact
dot product of stored codes and prepared integer query weights, not float
cosine. It shares stable IDs, filters, batch snapshots and checkpoints with
the residual Python index.

```python
import numpy as np
from haiiie import Scaled12Index

embeddings = np.zeros((2, 384), dtype=np.float32)
embeddings[:, 0] = [1.0, -1.0]
document_ids = np.array([42, 43], dtype=np.int64)
queries = embeddings[:1]
Scaled12Index.fit_model(embeddings, "./scale.s12")
with Scaled12Index.open_local("./scaled12-data", "./scale.s12", create=True) as index:
    index.add_with_ids(embeddings, document_ids)
    scores, ids = index.search(queries, 10, threads=8)
    index.checkpoint()
```

At 384 coordinates, `progressive=True` selects the separate exact HIGH8/LOW4
format. It scans high bytes, refines retained candidates using low nibbles, and
falls back to a complete scan whenever the discarded-score bound cannot prove
the answer. Ranking and tie-breaking are identical to packed Scaled12; this
changes storage and work, not accuracy.

```python
with Scaled12Index.open_local(
    "./progressive-data", "./scale.s12", create=True, progressive=True
) as index:
    index.add_with_ids(embeddings, document_ids)
    scores, ids = index.search(queries, 10, threads=8)
    index.checkpoint()
```

Supply `progressive=True` again on reopen. Existing packed indexes are not
converted, and ordinary compaction does not support this format. Packed remains
the default while elapsed-time qualification continues. Rust callers can use
`haiiie_embed::ProgressiveScaled12` with either the embedded or served store;
served peers require protocol4 yesnod and the matching client revision.

For a smaller full-coordinate code, fit `Scaled8Index` on representative
documents before creating the index. The model file contains one fixed-point
integer range per coordinate; the index stores its identity and refuses a
different model when reopened. It retains one signed byte per document
coordinate and ranks exactly under the resulting integer dot score.

```python
import numpy as np
from haiiie import Scaled8Index

fit_vectors = np.load("fit-vectors.npy").astype(np.float32)
Scaled8Index.fit_model(fit_vectors, "./scale.s8")
with Scaled8Index.open_local("./scaled8-data", "./scale.s8", create=True) as index:
    index.add_with_ids(fit_vectors, np.arange(len(fit_vectors), dtype=np.int64))
    scores, ids = index.search(fit_vectors[:1], 10, threads=8)
    index.checkpoint()
```

The binary array and result contract matches FAISS `IndexBinaryFlat.search`,
including `-1` IDs and maximum `int32` distances for missing hits. Haiiie IDs
are stable and caller-assigned: `add()` cannot safely infer them from `ntotal`,
and `delete(ids)` does not renumber them. `add_with_ids` upserts; its `terms`
argument adds attributes but does not remove older ones on an overwrite.
A failed ingest stream may have committed a prefix. Each row of a matrix search
uses a strict snapshot, but different rows may see different commits. The
client is not a FAISS subclass and does not implement reconstruction, reset,
range search or float `IndexFlat` scores. The server's gRPC listener has no
built-in authentication or TLS; use a trusted endpoint or a TLS-terminating proxy ( the Python client accepts channel
credentials ).

For embedded library use, the index owns the code and attribute operations:

```rust
use haiiie_core::{CodeRef, DocId, Filter, Index, Metric, YesnoStore};

let index = Index::create(YesnoStore::open("./data")?, 1, 256)?;
let mut writer = index.writer();
writer.put(DocId(0), CodeRef::Dense(&code))?;
writer.attr(DocId(0), 7);
writer.commit()?;

let hits = index.search()
    .code(CodeRef::Dense(&query))
    .metric(Metric::Hamming)
    .k(10)
    .filter(Filter::Term(7))
    .execute()?;
```

An embedded caller with a large ingest must periodically flush its writer;
`flush_if_large` bounds the pending batch. Each committed document remains
atomic, but a failed stream can leave an already committed prefix. See
[getting started](docs/getting-started.md) for the full ingest and query flow.

## Current limits

* **No production operation or Kubernetes proof.** The operator sidecar chart
  has not been exercised through follower catch-up, leader promotion and
  rebootstrap in a live cluster. Haiiie does not implement its own cluster
  coordinator; yesnod owns storage replication and recovery in peer mode.
* **No secure peer checkpoint control yet.** The socket can commit in the mTLS
  chart profile, but the control worker cannot use the operator's client
  certificates. Haiiie's public gRPC listener has no authentication or TLS.
* **No approximate search mode.** Centroid-and-radius pruning was measured,
  found ineffective on the tested codes and removed. The product keeps an
  exact solver for its stored-code score.
* **No float side-store or rerank.** Residual and scaled integer codes are durable
  integer representations. Each trades float-oracle recall for compact storage.
* **No online compaction API.** Offline weight-order compaction returns an ID
  remapping the application must durably acknowledge. Disk return depends on
  the yesnodb revision and fresh-process checkpoint conditions described in
  [operations](docs/operations.md#deletes-and-compaction).
* **No end-to-end capacity claim.** Embedded and peer queries now have
  single-corpus measurements, but no real workload has a matched capacity
  measurement. The planner needs a wider query-width crossover grid; peer
  latency needs broader block-count and concurrent-query measurements, and
  write-time tails need a current measurement, before they become deployment
  sizing numbers.

## Documentation

* [Getting started](docs/getting-started.md)
* [Data modeling](docs/data-modeling.md)
* [Query language](docs/query-language.md)
* [Recall and codec measurements](docs/recall.md)
* [Operations](docs/operations.md)
* [Sidecar chart](charts/haiiie-sidecar/README.md)
* [Research and implementation journal](.agents/docs/JOURNAL.md)

## Licence

Either of [Apache 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.

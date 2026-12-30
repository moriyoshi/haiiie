# vecbench: haiiie against FAISS, sqlite-vec, sqlite-vector, pgvector and libSQL

A persistent, reproducible cross-engine benchmark. The harness and its frame
rules are versioned here; results, datasets and engine scratch directories are
local ( see `.gitignore` ).

## Engines

| adapter | project | modes |
|---|---|---|
| `haiiie-residual` | this repository, embedded `ResidualIndex` | exact top-k over 64-byte residual codes ( angular only ) |
| `haiiie-scaled` | this repository, embedded `Scaled8Index` / `Scaled12Index` | exact top-k over fitted 8- or 12-bit integer codes ( angular only ) |
| `faiss` | faiss-cpu | flat ( exact ), IVF-Flat, IVF-PQ, HNSW |
| `sqlite-vec` | asg017/sqlite-vec ( PyPI `sqlite-vec` ) | `vec0` brute-force exact KNN |
| `sqlite-vector` | sqliteai/sqlite-vector ( PyPI `sqliteai-vector` ) | full scan ( exact ), quantized scan |
| `pgvector` | pgvector/pgvector, official container | exact scan, IVFFlat, HNSW |
| `libsql` | tursodatabase/libsql, official `libsql-server` ( sqld ) release binary, HTTP pipeline API | exact scan, DiskANN ( `libsql_vector_idx` ) |

sqlite-vec and sqlite-vector are unrelated projects with different storage and
search models. They have separate adapters and must not be reported as one.

## Running

```sh
cd bench
uv sync --extra test             # rebuilds haiiie's Python binding from ../python
uv run --extra embed python -m vecbench prepare-miracl --lang en --model e5-small   # once per corpus
uv run mypy                      # strict; third-party modules without types are listed in pyproject.toml
uv run pytest                    # exact engines must match brute force
uv run python -m vecbench run suites/smoke.json
uv run python -m vecbench run suites/glove-100.json
uv run python -m vecbench run suites/miracl-en-e5.json --only pgvector-hnsw-16,libsql-exact
uv run python -m vecbench report results/<dir>
```

`--only` reruns selected engine labels from a canonical suite, for example a cell
that failed its host gate; the results directory and manifest record the
selection. Keep one suite per corpus rather than copying suites for reruns.
Results, run logs ( `results/logs/` ), datasets and engine scratch directories
are all local and gitignored.

`haiiie-fit` is built from this repository on first use ( or set `HAIIIE_FIT` ).
pgvector needs Docker; its adapter starts and removes its own container, and
clears the container-owned data directory on close.
libsql downloads its pinned server release ( sha256-checked ) into `work/` on
first use ( or set `VECBENCH_SQLD` ), and starts and stops its own sqld.

libSQL DiskANN is not in the full-corpus suites. sqld keeps a replication log
that cannot be turned off and is compacted only between transactions. Building
the index over a filled table is one transaction, and its log reached 139 GB on
100,000 x 384 rows before the build finished. Creating the index first and
inserting in small transactions bounds the log. At 20,000 x 384 that build
still took 718 s and peaked at 13.6 GB on disk. The smoke suite keeps a small
DiskANN cell.

## Frame rules

These are what make a number from this harness mean something. They are not
optional, and the harness enforces most of them.

- **One frame per record.** Every result line carries the dataset provenance
  ( source, file digest ), the engine build and search parameters, and the
  engine's own version. The run manifest carries haiiie's HEAD and dirty-diff
  digest, the pinned and sibling yesno revisions, and every package version.
  A number without these is not comparable with anything.
- **One query per call; record the worker budget.** FAISS search pins one OpenMP
  thread after building, while its build defaults to the host CPU count.
  Haiiie search defaults to one worker, but suites may request more with
  `threads` in the search parameters. pgvector disables parallel query workers;
  the SQLite adapters use one connection, and libSQL runs in a separate server
  process. One connection does not establish a one-thread server CPU budget.
  Compare haiiie's one-worker cells with FAISS's one-thread query cells;
  report haiiie's multi-worker cells separately. Build parallelism also differs
  by engine, so compare build phases with their configurations attached.
- **Quiet host at both edges, CPU and disk.** Each build and each search cell
  waits for CPU idle >= 85% and vmstat bi+bo < 20 000 blocks/s, then samples
  again at its end. A cell that is not quiet at both edges is marked
  `qualified: false`; the report never selects it. Idle CPU alone is not
  enough: a disk-bound background writer once doubled an ingest figure while
  the CPU looked idle. A pinned run also requires every allowed logical CPU
  to be idle. These checks measure foreign load, not processor equivalence:
  on heterogeneous hosts, use cores of one model and maximum frequency for
  comparative kernel trials, or label mixed-core placement as a confound.
  Provenance records per-CPU identifiers and frequency ceilings where sysfs
  exposes them. These fields do not establish actual worker placement or
  operating frequency; missing fields mean unknown, not homogeneous.
- **Exactness before timing.** An engine that claims exact results under the
  dataset's float metric must reproduce the float ground truth before it is
  timed; differences are tolerated only at a tied k-th distance. haiiie ranks
  by its stored-code score ( residual, scaled8 or scaled12 ), so its recall
  against float ground truth is reported as the encoding's quality cost, not
  checked as an error.
- **Recall is matched before latency is compared.** The report compares the
  fastest qualified cell per recall@10 band; it never compares two engines at
  different recall. Datasets with relevance judgements ( MIRACL ) also report
  qrels recall, which is the shared quality measure when engines rank by
  different scores.
- **Short result sets are flagged.** Some engines return fewer than k rows by
  design ( pgvector HNSW returns at most `ef_search` ). Each record stores the
  mean number returned, and the report marks any cell that returned fewer than
  k, because its recall@k then measures truncation, not search.
- **Bytes are reported per document, with what they mean.** For SQLite, haiiie
  and pgvector this is file size on disk. For FAISS it is serialized index size,
  and FAISS serves from memory.
- **Infeasible is recorded, not omitted.** An unsupported dataset or engine
  combination ( for example haiiie's residual codec on a euclidean dataset ) is
  written as `unsupported`; an exception is written as `error` with its
  traceback.

## Datasets

- `ann-benchmarks`: downloaded on first use into `data/` with its digest
  recorded. The published neighbors are used unless the base is truncated, in
  which case ground truth is recomputed exactly.
- `miracl`: MIRACL v1.0 dev, prepared by the harness itself with
  `uv run --extra embed python -m vecbench prepare-miracl --lang {en,ja} --model {e5-small,ruri-v3-70m}`.
  It fetches the corpus shards ( `miracl/miracl-corpus` ) and the dev topics and
  qrels ( `miracl/miracl` ) from Hugging Face at pinned revisions, draws a seeded
  1,000,000-passage reservoir plus every judged positive it missed, and embeds them
  with the pinned model revision on a CUDA device ( fp16, normalized, non-finite
  rows re-encoded in fp32 ). Everything lands in `data/miracl/<lang>/` with
  `sources.json`, `sample.json` and a per-model `manifest.json` carrying revisions,
  seeds, counts, versions and file digests. No other project's files are read, and
  a suite names a corpus only by `lang` and `model`. Downloads are 5.1 GB ( en ) and
  1.1 GB ( ja ); embedding is GPU work, so prepare before measuring, never during.
- `synthetic`: clustered Gaussian data for smoke tests only.

Angular datasets are normalized once, so every engine sees identical vectors.
Trained indexes ( IVF, PQ, haiiie's residual and scale models ) learn from the dataset's
fit rows, never from queries.

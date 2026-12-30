# Haiiie Python client

FAISS-shaped binary Hamming frontend for haiiied over gRPC or an embedded
index, plus embedded residual, scaled8 or scaled12 ingest and exact integer search.
See the [project README](../README.md#python-client) for result contracts and
usage examples.

From this directory, run `uv sync` to build the native extension and install the
client. Run `uv run --extra test pytest -q tests` to check it. The
embedded mode opens its database directory exclusively; close it before a
server or another process opens the same directory.

`ResidualIndex.search` accepts a matrix of queries and returns exact integer
scores and IDs. An embedded search batch reads its filters and rows from one
snapshot; if that snapshot expires, the batch fails rather than mixing versions.
The optional `threads` argument controls the row scan for each query; its
default is one. The current exact residual scan has no IVF
`nlist`/`nprobe` controls because probing only some lists could omit globally
top-ranked rows. Approximate IVF search would need a separate, explicitly
approximate API.

`Scaled12Index.fit_model(vectors, model_path)` fits a wider full-coordinate
model. `Scaled12Index.open_local(path, model_path, create=True)` stores signed
12-bit rows (576 raw bytes at 384 dimensions) and ranks by the exact integer
dot score. It replaces the former model-free fixed12 codec.

`Scaled8Index.fit_model(vectors, model_path)` fits one integer range per
coordinate from representative `float32` documents. Pass that model path to
`Scaled8Index.open_local(path, model_path, create=True)`. Its signed-byte rows
use one byte per coordinate, retain no source floats, and rank exactly under
the fitted integer-dot score. Reopening requires the same model file.

On AArch64 with dot-product support for Scaled8 or NEON for Scaled12,
unfiltered batches of at least sixteen queries use the fused scorer even
with the default `threads=1`. Scaled12 also fuses batches of eight or more
queries when the index has at least 384 dimensions and 8,192 live rows.
Scaled12 batches with multiple queries can request up to eight workers.
Other short one-worker batches and filtered searches use per-query scans.

For a 384-coordinate Scaled12 model, pass `progressive=True` to
`Scaled12Index.open_local` to select exact HIGH8/LOW4 storage. Repeat the option
on reopen. It preserves the same integer scores and stable-ID ties, with
certified candidate refinement and full-scan fallback. Packed indexes remain
the default and are never implicitly converted. Ordinary offline compaction
does not support the progressive format.

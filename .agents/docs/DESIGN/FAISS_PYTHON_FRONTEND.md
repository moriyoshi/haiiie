# Full FAISS lifecycle compatibility ( not built or scheduled )

The Python `haiiie.BinaryIndex` frontend now accepts FAISS binary `uint8`
matrices and returns exact Hamming `( int32 distances, int64 IDs )` arrays.
It implements `add_with_ids`, strict-snapshot `search`, stable-ID `delete`,
`ntotal`, `d`, `code_size`, `is_trained`, and an explicit filter extension.
The implementation and its limits are described in `README.md`; the dated
implementation record is in `JOURNAL.md`.

This note retains only the unbuilt work needed for a genuine drop-in
`faiss.IndexBinaryFlat` lifecycle. FAISS assigns sequential IDs on `add` and
compacts flat-index IDs after deletion. Haiiie stores stable caller-owned IDs,
and `Describe.live_documents` is a count, not an allocation watermark. An
`add()` that reads `ntotal` to choose IDs would collide under concurrent
clients and after deletion. A compatible implicit-ID mode needs server-side
atomic ID reservation in the index namespace, followed by a deliberate answer
for FAISS deletion's renumbering semantics. It cannot be a Python-only counter.

Other missing operations have separate server requirements: reconstructing a
stored code needs a read-code RPC; range search needs a result stream or paged
radius query; reset needs an authorization and isolation model for destroying a
shared durable index. FAISS index-file serialization is not a representation of
the transactional store. A `SearchBatch` RPC could pin one snapshot for all
query rows and reduce per-query transport overhead, but single-query results
are already exact without it. Residual indexes require their own native Python
API because their integer ranking score is neither FAISS float L2 nor IP.

Build one of these extensions only when a consumer needs that specific
contract and its concurrency semantics are tested. Do not rename the current
frontend as a FAISS subclass merely to make an import line look compatible.

"""FAISS-shaped NumPy frontend for exact binary Hamming search."""

from __future__ import annotations

from collections.abc import Iterable, Sequence
from operator import index as integer_index
from os import PathLike
from typing import Any

import grpc
import numpy as np

from ._filters import Filter, MAX_DOC_ID, MAX_TERM, _id
from ._proto import service, wire

_MAX_K = (1 << 32) - 1  # SearchRequest.limit is uint32.
# The server breaks streamed messages into chunks of at most 1,024 mutations.
_INGEST_CHUNK = 1024
# Keep a stream message below a quarter of gRPC's default 4 MiB receive cap.
_MAX_INGEST_MESSAGE = 1 << 20
_MISSING_DISTANCE = np.iinfo(np.int32).max


class PartialIngestError(RuntimeError):
    """An ingest failed; an unknown prefix of the attempted IDs may be committed."""

    def __init__(self, attempted_ids: tuple[int, ...], cause: grpc.RpcError):
        self.attempted_ids = attempted_ids
        self.status = cause.code()
        super().__init__(
            f"ingest failed for IDs {attempted_ids[:8]}"
            f"{'...' if len(attempted_ids) > 8 else ''}; "
            f"a prefix may have committed: {cause.code().name}: {cause.details()}"
        )


class BinaryIndex:
    """Exact Hamming search with FAISS binary matrix inputs and result arrays.

    IDs are caller-owned and stable. This is not a ``faiss.Index`` subclass.
    Each query row uses its own strict snapshot; a matrix search is not atomic
    across concurrent commits.
    """

    def __init__(
        self,
        stub: Any,
        *,
        timeout: float | None = None,
        channel: grpc.Channel | None = None,
        own_stub: bool = False,
    ) -> None:
        self._stub = stub
        self._channel = channel
        self._own_stub = own_stub
        self._timeout = timeout
        description = self._stub.Describe(wire.DescribeRequest(), timeout=timeout)
        if description.WhichOneof("index") != "binary":
            raise ValueError("the backend does not host an ordinary binary index")
        self.d = int(description.binary.code_bits)
        if self.d == 0 or self.d % 8 or self.d > np.iinfo(np.int32).max:
            raise ValueError("binary index width must be a nonzero multiple of 8 within int32")
        self.code_size = self.d // 8
        self.is_trained = True

    @classmethod
    def connect(
        cls,
        target: str,
        *,
        credentials: grpc.ChannelCredentials | None = None,
        timeout: float | None = None,
    ) -> BinaryIndex:
        """Connect to haiiied. Supply credentials for a TLS endpoint."""
        channel = (
            grpc.secure_channel(target, credentials)
            if credentials is not None
            else grpc.insecure_channel(target)
        )
        try:
            return cls(service.HaiiieStub(channel), timeout=timeout, channel=channel)
        except BaseException:
            channel.close()
            raise

    @classmethod
    def open_local(
        cls,
        path: str | PathLike[str],
        *,
        namespace: int = 1,
        create_dims: int | None = None,
    ) -> BinaryIndex:
        """Open an embedded index, or create one when ``create_dims`` is given.

        The database directory is exclusively locked while this object is open.
        A yesnod process cannot open that directory at the same time.
        """
        from ._local import LocalStub

        if not 0 <= namespace <= 255:
            raise ValueError("namespace must be in [0, 255]")
        if create_dims is not None and (
            create_dims <= 0 or create_dims % 8 or create_dims > np.iinfo(np.int32).max
        ):
            raise ValueError("create_dims must be a positive multiple of 8 within int32")
        stub = LocalStub(path, namespace, create_dims)
        try:
            return cls(stub, own_stub=True)
        except BaseException:
            stub.close()
            raise

    def checkpoint(self) -> None:
        """Checkpoint an embedded index; unavailable for gRPC connections."""
        if not self._own_stub:
            raise NotImplementedError("checkpoint requires an embedded index")
        self._stub.checkpoint()

    def close(self) -> None:
        """Release a connection or embedded database lock owned by this object."""
        if self._channel is not None:
            self._channel.close()
            self._channel = None
        if self._own_stub:
            self._stub.close()
            self._own_stub = False

    def __enter__(self) -> BinaryIndex:
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    @property
    def ntotal(self) -> int:
        """Current live count from the backing store, including other writers."""
        return int(self._stub.Describe(wire.DescribeRequest(), timeout=self._timeout).live_documents)

    def _codes(self, x: np.ndarray) -> np.ndarray:
        if not isinstance(x, np.ndarray) or x.dtype != np.uint8:
            raise TypeError("codes must be a NumPy array of dtype uint8")
        if x.ndim != 2 or x.shape[1] != self.code_size:
            raise ValueError(f"codes must have shape (n, {self.code_size})")
        return np.ascontiguousarray(x)

    @staticmethod
    def _code(row: np.ndarray) -> wire.Code:
        data = row.tobytes()
        words = [
            int.from_bytes(data[start : start + 8], "little")
            for start in range(0, len(data), 8)
        ]
        return wire.Code(dense=wire.DenseCode(words=words))

    def train(self, x: np.ndarray) -> None:
        """Validate binary training input; a flat binary index needs no training."""
        self._codes(x)

    def add(self, x: np.ndarray) -> None:
        """Implicit IDs require an atomic shared allocator, which is absent."""
        raise NotImplementedError("use add_with_ids; ntotal is not an ID allocator")

    def add_with_ids(
        self,
        x: np.ndarray,
        ids: np.ndarray,
        *,
        terms: Sequence[Iterable[int]] | None = None,
        chunk_size: int = _INGEST_CHUNK,
    ) -> None:
        """Upsert codes under stable IDs; a failed call may commit a prefix.

        Terms are additive: an upsert does not remove terms previously attached
        to an ID, and a deleted ID can regain old terms if re-added. A retry is
        safe only while this writer owns the IDs and no concurrent writer has
        changed them. Duplicate IDs within one call are refused.
        """
        codes = self._codes(x)
        if not isinstance(ids, np.ndarray) or ids.dtype != np.int64:
            raise TypeError("ids must be a NumPy array of dtype int64")
        if ids.shape != (len(codes),):
            raise ValueError("ids must have shape (n,)")
        values = tuple(_id(value) for value in ids)
        if len(set(values)) != len(values):
            raise ValueError("duplicate IDs in one add_with_ids call")
        if not 1 <= chunk_size <= _INGEST_CHUNK:
            raise ValueError(f"chunk_size must be in [1, {_INGEST_CHUNK}]")
        if terms is None:
            row_terms = [()] * len(codes)
        else:
            if len(terms) != len(codes):
                raise ValueError("terms must have one iterable per code")
            row_terms = []
            for selected in terms:
                checked = tuple(integer_index(term) for term in selected)
                if any(not 0 <= term <= MAX_TERM for term in checked):
                    raise ValueError(f"term must be in [0, {MAX_TERM}]")
                row_terms.append(checked)
        if not values:
            return
        # A 65,536-bit index can put 8 MiB of fixed64 words in a nominal
        # 1,024-row message. Bound bytes as well as rows before opening the
        # stream. Each term needs at most three varint bytes at MAX_TERM;
        # 32 bytes cover nested message tags, lengths and the document ID.
        row_bound = 32 + ((self.d + 63) // 64) * 8 + 3 * max(map(len, row_terms))
        if row_bound > _MAX_INGEST_MESSAGE:
            raise ValueError("one document exceeds the ingest message budget")
        rows_per_message = min(chunk_size, _MAX_INGEST_MESSAGE // row_bound)

        def requests() -> Iterable[wire.IngestRequest]:
            for start in range(0, len(codes), rows_per_message):
                mutations = [
                    wire.Mutation(
                        put=wire.Document(
                            id=values[i],
                            binary_code=self._code(codes[i]),
                            terms=row_terms[i],
                        )
                    )
                    for i in range(start, min(start + rows_per_message, len(codes)))
                ]
                yield wire.IngestRequest(mutations=mutations)

        try:
            response = self._stub.Ingest(requests(), timeout=self._timeout)
        except grpc.RpcError as error:
            raise PartialIngestError(values, error) from error
        if response.documents_written != len(values):
            raise RuntimeError("backend acknowledged fewer documents than submitted")

    def delete(self, ids: np.ndarray, *, chunk_size: int = _INGEST_CHUNK) -> None:
        """Delete stable IDs without FAISS flat-index renumbering."""
        if not isinstance(ids, np.ndarray) or ids.dtype != np.int64 or ids.ndim != 1:
            raise TypeError("ids must be a one-dimensional int64 NumPy array")
        values = tuple(_id(value) for value in ids)
        if not 1 <= chunk_size <= _INGEST_CHUNK:
            raise ValueError(f"chunk_size must be in [1, {_INGEST_CHUNK}]")
        if not values:
            return

        def requests() -> Iterable[wire.IngestRequest]:
            for start in range(0, len(values), chunk_size):
                yield wire.IngestRequest(
                    mutations=[
                        wire.Mutation(delete=value)
                        for value in values[start : start + chunk_size]
                    ]
                )

        try:
            response = self._stub.Ingest(requests(), timeout=self._timeout)
        except grpc.RpcError as error:
            raise PartialIngestError(values, error) from error
        if response.documents_deleted != len(values):
            raise RuntimeError("backend acknowledged fewer deletes than submitted")

    def search(
        self, x: np.ndarray, k: int, *, filter: Filter | None = None
    ) -> tuple[np.ndarray, np.ndarray]:
        """Return exact Hamming ``(distances, ids)`` arrays of shape ``(n, k)``."""
        codes = self._codes(x)
        try:
            k = integer_index(k)
        except TypeError as error:
            raise ValueError("k must be an integer") from error
        if not 1 <= k <= _MAX_K:
            raise ValueError(f"k must be in [1, {_MAX_K}]")
        if filter is not None and not isinstance(filter, Filter):
            raise TypeError("filter must be a haiiie Filter")
        distances = np.full((len(codes), k), _MISSING_DISTANCE, dtype=np.int32)
        labels = np.full((len(codes), k), -1, dtype=np.int64)
        wire_filter = filter.to_wire() if filter is not None else None
        for query_index, code in enumerate(codes):
            result = self._stub.Search(
                wire.SearchRequest(
                    query=wire.Query(
                        binary=wire.BinaryQuery(
                            code=self._code(code), metric=wire.METRIC_HAMMING
                        )
                    ),
                    limit=k,
                    filter=wire_filter,
                    scan=wire.ScanPolicy(consistency=wire.CONSISTENCY_STRICT),
                ),
                timeout=self._timeout,
            )
            if len(result.hits) > k:
                raise ValueError("backend returned more than k hits")
            for hit_index, hit in enumerate(result.hits):
                if hit.WhichOneof("score") != "binary" or not hit.binary.HasField("exact"):
                    raise ValueError("backend returned a non-binary or missing score")
                score = hit.binary.exact
                distance = -score.numerator
                if score.denominator != 1 or score.square_root or not 0 <= distance <= self.d:
                    raise ValueError("backend returned an invalid Hamming score")
                if hit.id > min(MAX_DOC_ID, np.iinfo(np.int64).max):
                    raise ValueError("backend returned an ID outside the Python contract")
                distances[query_index, hit_index] = distance
                labels[query_index, hit_index] = hit.id
        return distances, labels

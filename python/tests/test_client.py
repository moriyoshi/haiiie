"""Frontend invariants that do not require a running server."""

from __future__ import annotations

import grpc
import numpy as np
import pytest

from haiiie import BinaryIndex, id_range, ids, match_all, match_none, term
from haiiie._proto import wire


class Stub:
    def __init__(self, *, dims: int = 72) -> None:
        self.dims = dims
        self.requests: list[wire.SearchRequest] = []
        self.ingested: list[wire.IngestRequest] = []
        self.response = wire.SearchResponse()

    def Describe(self, _request: wire.DescribeRequest, **_kwargs: object) -> wire.DescribeResponse:
        return wire.DescribeResponse(binary=wire.BinaryIndex(code_bits=self.dims))

    def Search(self, request: wire.SearchRequest, **_kwargs: object) -> wire.SearchResponse:
        self.requests.append(request)
        return self.response

    def Ingest(self, requests: object, **_kwargs: object) -> wire.IngestResponse:
        self.ingested = list(requests)
        return wire.IngestResponse(
            documents_written=sum(
                mutation.WhichOneof("operation") == "put"
                for request in self.ingested
                for mutation in request.mutations
            ),
            documents_deleted=sum(
                mutation.WhichOneof("operation") == "delete"
                for request in self.ingested
                for mutation in request.mutations
            ),
        )


def test_word_boundary_and_strict_search() -> None:
    stub = Stub()
    index = BinaryIndex(stub)
    row = np.zeros((1, 9), dtype=np.uint8)
    row[0, [0, 7, 8]] = [1, 128, 1]
    stub.response.hits.extend(
        [wire.SearchHit(
            id=42,
            binary=wire.BinaryScore(exact=wire.ExactScore(numerator=-3, denominator=1)),
        )]
    )
    distances, labels = index.search(row, np.int64(3), filter=term(7))
    assert distances.dtype == np.int32 and labels.dtype == np.int64
    assert distances.tolist() == [[3, np.iinfo(np.int32).max, np.iinfo(np.int32).max]]
    assert labels.tolist() == [[42, -1, -1]]
    request = stub.requests[0]
    assert request.query.binary.code.dense.words == [(1 << 63) | 1, 1]
    assert request.query.binary.metric == wire.METRIC_HAMMING
    assert request.scan.consistency == wire.CONSISTENCY_STRICT
    assert request.filter.term == 7


def test_ingest_validates_id_and_preserves_bit_order() -> None:
    stub = Stub()
    index = BinaryIndex(stub)
    codes = np.zeros((3, 9), dtype=np.uint8)
    codes[:, 8] = [1, 2, 4]
    index.add_with_ids(codes, np.array([5, 6, 7], dtype=np.int64), chunk_size=2)
    assert [len(request.mutations) for request in stub.ingested] == [2, 1]
    assert [
        mutation.put.binary_code.dense.words[1]
        for request in stub.ingested
        for mutation in request.mutations
    ] == [1, 2, 4]
    with pytest.raises(ValueError, match="duplicate"):
        index.add_with_ids(codes[:2], np.array([5, 5], dtype=np.int64))
    with pytest.raises(ValueError, match="document ID"):
        index.add_with_ids(codes[:1], np.array([1 << 36], dtype=np.int64))
    with pytest.raises(TypeError, match="uint8"):
        index.search(codes.astype(np.int32), 1)
    with pytest.raises(NotImplementedError, match="add_with_ids"):
        index.add(codes)


def test_filters_map_to_wire_and_check_bounds() -> None:
    selected = (term(3) & ids([5, 6])) | ~id_range(7, 9)
    message = selected.to_wire()
    assert message.WhichOneof("kind") == "or"
    assert getattr(message, "or").clauses[0].WhichOneof("kind") == "and"
    assert getattr(message, "or").clauses[1].WhichOneof("kind") == "not"
    assert match_all().to_wire().WhichOneof("kind") == "all"
    assert match_none().to_wire().WhichOneof("kind") == "none"
    with pytest.raises(ValueError, match="term"):
        term(1 << 20)
    with pytest.raises(TypeError):
        term(3.5)
    with pytest.raises(ValueError, match="ID range"):
        id_range(10, 9)


def test_invalid_server_score_fails_loudly() -> None:
    stub = Stub()
    stub.response.hits.extend(
        [wire.SearchHit(
            id=1,
            binary=wire.BinaryScore(exact=wire.ExactScore(numerator=-1, denominator=2)),
        )]
    )
    with pytest.raises(ValueError, match="Hamming score"):
        BinaryIndex(stub).search(np.zeros((1, 9), dtype=np.uint8), 1)


class _FailedCall(grpc.RpcError):
    def code(self) -> grpc.StatusCode:
        return grpc.StatusCode.UNAVAILABLE

    def details(self) -> str:
        return "connection lost"


def test_partial_ingest_error_keeps_attempted_ids() -> None:
    from haiiie import PartialIngestError

    class FailingStub(Stub):
        def Ingest(self, requests: object, **_kwargs: object) -> wire.IngestResponse:
            next(iter(requests))
            raise _FailedCall()

    index = BinaryIndex(FailingStub())
    with pytest.raises(PartialIngestError) as caught:
        index.add_with_ids(np.zeros((2, 9), dtype=np.uint8), np.array([9, 10]))
    assert caught.value.attempted_ids == (9, 10)
    assert caught.value.status == grpc.StatusCode.UNAVAILABLE


def test_maximum_width_ingest_stays_below_grpc_receive_limit() -> None:
    stub = Stub(dims=65536)
    index = BinaryIndex(stub)
    index.add_with_ids(
        np.zeros((130, 8192), dtype=np.uint8),
        np.arange(130, dtype=np.int64),
    )
    assert len(stub.ingested) == 2
    assert all(request.ByteSize() <= 1 << 20 for request in stub.ingested)

"""Embedded adapter for the binary frontend. No socket or server is involved."""

from __future__ import annotations

from collections.abc import Iterable
import json
import os

import grpc

from ._proto import wire


def _filter_spec(value: wire.Filter | None) -> list[object]:
    if value is None:
        return ["all"]
    kind = value.WhichOneof("kind")
    if kind in (None, "all"):
        return ["all"]
    if kind == "none":
        return ["none"]
    if kind == "term":
        return ["term", int(value.term)]
    if kind == "ids":
        return ["ids", list(value.ids.ids)]
    if kind == "id_range":
        return ["range", int(value.id_range.lo), int(value.id_range.hi)]
    if kind in ("and", "or"):
        return [kind, [_filter_spec(child) for child in getattr(value, kind).clauses]]
    if kind == "not":
        return ["not", _filter_spec(getattr(value, "not"))]
    raise ValueError(f"unknown filter variant: {kind}")


class _LocalRpcError(grpc.RpcError):
    def __init__(self, cause: Exception) -> None:
        self._cause = cause

    def code(self) -> grpc.StatusCode:
        return grpc.StatusCode.UNKNOWN

    def details(self) -> str:
        return str(self._cause)


class LocalStub:
    """Match the small stub surface consumed by BinaryIndex."""

    def __init__(self, path: str | os.PathLike[str], namespace: int, create_dims: int | None) -> None:
        from ._native import LocalIndex

        self._index = LocalIndex(os.fspath(path), namespace, create_dims)

    def close(self) -> None:
        self._index.close()

    def checkpoint(self) -> None:
        self._index.checkpoint()

    def Describe(self, _request: wire.DescribeRequest, **_kwargs: object) -> wire.DescribeResponse:
        return wire.DescribeResponse(
            binary=wire.BinaryIndex(code_bits=self._index.dims),
            live_documents=self._index.live_count(),
        )

    def Search(self, request: wire.SearchRequest, **_kwargs: object) -> wire.SearchResponse:
        if request.query.WhichOneof("kind") != "binary":
            raise ValueError("embedded adapter only supports binary queries")
        if request.query.binary.metric != wire.METRIC_HAMMING:
            raise ValueError("embedded adapter only supports Hamming distance")
        selected = json.dumps(_filter_spec(request.filter), separators=(",", ":"))
        results = self._index.search(
            list(request.query.binary.code.dense.words), request.limit, selected
        )
        return wire.SearchResponse(hits=[
            wire.SearchHit(
                id=doc_id,
                binary=wire.BinaryScore(exact=wire.ExactScore(numerator=score, denominator=1)),
            )
            for doc_id, score in results
        ])

    def Ingest(
        self, requests: Iterable[wire.IngestRequest], **_kwargs: object
    ) -> wire.IngestResponse:
        written = deleted = 0
        try:
            for request in requests:
                kinds = {mutation.WhichOneof("operation") for mutation in request.mutations}
                if kinds == {"put"}:
                    rows = [
                        (
                            mutation.put.id,
                            list(mutation.put.binary_code.dense.words),
                            list(mutation.put.terms),
                        )
                        for mutation in request.mutations
                    ]
                    written += self._index.put_batch(rows)
                elif kinds == {"delete"}:
                    deleted += self._index.delete_batch(
                        [mutation.delete for mutation in request.mutations]
                    )
                elif kinds:
                    raise ValueError("one local ingest batch must contain only puts or deletes")
        except Exception as error:
            raise _LocalRpcError(error) from error
        return wire.IngestResponse(documents_written=written, documents_deleted=deleted)

"""Typed boolean filters for haiiie's exact admission step."""

from __future__ import annotations

from dataclasses import dataclass
from operator import index
from typing import Iterable

from ._proto import wire

# Index statistics use a 20-bit block number over 65,536 ordinals.
MAX_DOC_ID = (1 << 36) - 1
# Attribute keys use a 20-bit term index.
MAX_TERM = (1 << 20) - 1


def _id(value: int) -> int:
    value = index(value)
    if not 0 <= value <= MAX_DOC_ID:
        raise ValueError(f"document ID must be in [0, {MAX_DOC_ID}]")
    return value


class Filter:
    """A server-side filter, composed before scoring."""

    def to_wire(self) -> wire.Filter:
        raise NotImplementedError

    def __and__(self, other: Filter) -> Filter:
        if not isinstance(other, Filter):
            return NotImplemented
        return _Composite("and", (self, other))

    def __or__(self, other: Filter) -> Filter:
        if not isinstance(other, Filter):
            return NotImplemented
        return _Composite("or", (self, other))

    def __invert__(self) -> Filter:
        return _Negated(self)


@dataclass(frozen=True)
class _Term(Filter):
    value: int

    def to_wire(self) -> wire.Filter:
        return wire.Filter(term=self.value)


@dataclass(frozen=True)
class _Ids(Filter):
    values: tuple[int, ...]

    def to_wire(self) -> wire.Filter:
        return wire.Filter(ids=wire.Filter.IdList(ids=self.values))


@dataclass(frozen=True)
class _IdRange(Filter):
    lo: int
    hi: int

    def to_wire(self) -> wire.Filter:
        return wire.Filter(id_range=wire.Filter.IdRange(lo=self.lo, hi=self.hi))


@dataclass(frozen=True)
class _Composite(Filter):
    kind: str
    children: tuple[Filter, ...]

    def to_wire(self) -> wire.Filter:
        clauses = wire.Filter.Clauses(clauses=[x.to_wire() for x in self.children])
        if self.kind == "and":
            return wire.Filter(**{"and": clauses})
        return wire.Filter(**{"or": clauses})


@dataclass(frozen=True)
class _Negated(Filter):
    inner: Filter

    def to_wire(self) -> wire.Filter:
        return wire.Filter(**{"not": self.inner.to_wire()})


def term(value: int) -> Filter:
    """Match a stored term in `[0, 2**20 - 1]`."""
    value = index(value)
    if not 0 <= value <= MAX_TERM:
        raise ValueError(f"term must be in [0, {MAX_TERM}]")
    return _Term(value)


def ids(values: Iterable[int]) -> Filter:
    """Match any of the given stable document IDs."""
    return _Ids(tuple(_id(value) for value in values))


def id_range(lo: int, hi: int) -> Filter:
    """Match IDs in the half-open interval `[lo, hi)`."""
    lo, hi = _id(lo), index(hi)
    if not lo <= hi <= MAX_DOC_ID + 1:
        raise ValueError(f"ID range must satisfy 0 <= lo <= hi <= {MAX_DOC_ID + 1}")
    return _IdRange(lo, hi)


def match_all() -> Filter:
    """Match every live document."""
    return _All()


@dataclass(frozen=True)
class _All(Filter):
    def to_wire(self) -> wire.Filter:
        return wire.Filter(all=wire.MatchAll())


def match_none() -> Filter:
    """Match no documents."""
    return _None()


@dataclass(frozen=True)
class _None(Filter):
    def to_wire(self) -> wire.Filter:
        return wire.Filter(none=wire.MatchNone())

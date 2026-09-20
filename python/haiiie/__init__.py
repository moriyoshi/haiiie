"""Python clients for exact binary and residual stored-code search."""

from ._filters import Filter, id_range, ids, match_all, match_none, term
from .client import BinaryIndex, PartialIngestError
from ._residual import ResidualIndex
from ._scaled12 import Scaled12Index
from ._scaled8 import Scaled8Index

__all__ = [
    "BinaryIndex",
    "Filter",
    "Scaled12Index",
    "PartialIngestError",
    "ResidualIndex",
    "Scaled8Index",
    "id_range",
    "ids",
    "match_all",
    "match_none",
    "term",
]

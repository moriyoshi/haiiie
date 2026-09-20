"""Engine registry."""

from .base import Engine, Unsupported
from .faiss_engine import Faiss
from .haiiie_residual import HaiiieResidual
from .haiiie_scaled import HaiiieScaled
from .libsql_server import LibsqlServer
from .pgvector_engine import PgVector
from .sqlite_vec_engine import SqliteVec
from .sqlite_vector_engine import SqliteVector

ENGINES: dict[str, type[Engine]] = {
    "haiiie-residual": HaiiieResidual,
    "haiiie-scaled": HaiiieScaled,
    "faiss": Faiss,
    "sqlite-vec": SqliteVec,
    "sqlite-vector": SqliteVector,
    "pgvector": PgVector,
    "libsql": LibsqlServer,
}

__all__ = ["ENGINES", "Engine", "Unsupported"]

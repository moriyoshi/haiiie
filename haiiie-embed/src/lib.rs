//! Float-to-code support for haiiie's named integer scoring modes.
//!
//! Layered above `haiiie-core` on purpose. The engine is binary-only and knows
//! nothing about floats. Residual and fixed-point ingest retain only their
//! integer code per document and no source embedding.

pub mod residual;
pub mod rng;
pub mod scaled;

pub use residual::{
    CodecError, MAX_NORM_CODE, ModelId, NORM_BITS, PACKED_CODE_BYTES, PackedCode, PreparedQuery,
    RESIDUAL_SIGNS, ResidualHit, ResidualModel,
};
pub use rng::Rng;
pub use scaled::{
    Scaled8, Scaled8Error, Scaled8Query, Scaled12, Scaled12Error, Scaled12Query, ScaledBatchError,
};

pub use scaled::progressive::{
    ProgressiveHits, ProgressiveScaled12, ProgressiveSearch, ProgressiveStats, ProgressiveWriter,
};

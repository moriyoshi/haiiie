//! Fitted per-coordinate ranges for exact scoring of signed 8- or 12-bit rows.
//!
//! Every document uses the same coordinate scales and a fixed-width row.
//! Queries use integer weights, so ranking is exact for the stored code.
//! The canonical integer model file is required on reopen; its hash is checked
//! against index metadata before reading rows. Source floats are discarded.
//! Scaled8 and Scaled12 batches share each forward-row read and signed-code
//! decode across queries. The same pinned snapshot and integer weights preserve
//! single-query ranking, including score ties and deleted rows.
//! Scaled8 batches use exact signed-byte weight limbs on AArch64 CPUs with
//! dot-product instructions. Selecting the kernel once per forward block keeps
//! the scalar fallback's accumulator loop independent of SIMD dispatch.
//! Scaled12 batches likewise select per block, using checked i32 weights and
//! widening NEON multiplication into i64 accumulators on supported CPUs.
//! Progressive HIGH8 scans and partial Scaled12 tiles omit unused four-query
//! SIMD groups. A single progressive query instead packs sixteen consecutive
//! coordinates per SDOT operand and horizontally sums exact signed limbs.
//! Active scores and the scalar fallback retain the same integer ranking.
//! Each NEON group explicitly enumerates the sixteen coordinates packed into
//! three words, preserving coordinate order without a per-coordinate loop.

#[path = "progressive/mod.rs"]
pub mod progressive;

use haiiie_core::{
    BLOCK_ORDINALS, BLOCK_WORDS, DocId, Index, IndexMeta, RowHit, RowScorer, RowSearch,
    SetSnapshot, SetStore,
};
use sha2::{Digest, Sha256};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const MAGIC8: &[u8; 8] = b"haiis8q1";
const MAGIC12: &[u8; 8] = b"haiis12q";
const Q32: f64 = 4_294_967_296.0;
// At the maximum 8,192 coordinates for 8-bit rows, or 5,461 for 12-bit,
// product magnitudes are bounded by 128 * round(QUERY_SCALE / 127) or
// 2,048 * round(QUERY_SCALE / 2,047). Full sums stay below 8.3 * 10^12.
const QUERY_SCALE: f64 = 1_000_000_000.0;

/// A malformed fit, vector, or incompatible stored index.
#[derive(Debug, PartialEq, Eq)]
pub enum ScaledError {
    EmptyFit,
    Dimensions { want: usize, got: usize },
    UnsupportedDimensions(usize),
    NonFinite,
    ZeroNorm,
    CorruptModel,
    IndexMismatch,
}

impl std::fmt::Display for ScaledError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyFit => write!(f, "scale fit needs at least one vector"),
            Self::Dimensions { want, got } => write!(f, "expected {want} coordinates, got {got}"),
            Self::UnsupportedDimensions(dims) => {
                write!(
                    f,
                    "{dims} coordinates do not fit one 65,536-bit forward row"
                )
            }
            Self::NonFinite => write!(f, "embedding contains a non-finite coordinate"),
            Self::ZeroNorm => write!(f, "embedding has zero norm"),
            Self::CorruptModel => write!(f, "invalid scaled model bytes"),
            Self::IndexMismatch => write!(f, "index was created for a different scaled model"),
        }
    }
}

impl std::error::Error for ScaledError {}

/// Error type for the fitted eight-bit mode.
pub type Scaled8Error = ScaledError;
/// Error type for the fitted twelve-bit mode.
pub type Scaled12Error = ScaledError;

/// A model mismatch or a store failure during a pinned scaled batch scan.
#[derive(Debug)]
pub enum ScaledBatchError {
    Model(ScaledError),
    Store(haiiie_core::Error),
}

impl std::fmt::Display for ScaledBatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Model(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ScaledBatchError {}

impl From<haiiie_core::Error> for ScaledBatchError {
    fn from(error: haiiie_core::Error) -> Self {
        Self::Store(error)
    }
}

fn check_dims<const BITS: usize>(dims: usize) -> Result<(), ScaledError> {
    if !matches!(BITS, 8 | 12)
        || dims == 0
        || dims.checked_mul(BITS).is_none_or(|bits| bits > 65_536)
    {
        Err(ScaledError::UnsupportedDimensions(dims))
    } else {
        Ok(())
    }
}

fn norm(vector: &[f32], dims: usize) -> Result<f64, ScaledError> {
    if vector.len() != dims {
        return Err(ScaledError::Dimensions {
            want: dims,
            got: vector.len(),
        });
    }
    let mut squared = 0.0f64;
    for &value in vector {
        if !value.is_finite() {
            return Err(ScaledError::NonFinite);
        }
        squared += f64::from(value) * f64::from(value);
    }
    if squared == 0.0 {
        return Err(ScaledError::ZeroNorm);
    }
    Ok(squared.sqrt())
}

/// Shared per-coordinate ranges serialized as unsigned Q0.32 integers.
#[derive(Clone, Debug)]
pub struct Scaled<const BITS: usize> {
    ranges: Vec<u64>,
    model_id: [u8; 32],
}

/// Fitted eight-bit model with fixed-width rows.
pub type Scaled8 = Scaled<8>;
/// Fitted twelve-bit model with fixed-width rows.
pub type Scaled12 = Scaled<12>;

impl<const BITS: usize> Scaled<BITS> {
    fn magic() -> &'static [u8; 8] {
        if BITS == 8 { MAGIC8 } else { MAGIC12 }
    }

    fn max_code() -> f64 {
        ((1u64 << (BITS - 1)) - 1) as f64
    }

    /// Fit maximum absolute normalized coordinates from representative vectors.
    pub fn fit<'a>(
        dims: usize,
        vectors: impl IntoIterator<Item = &'a [f32]>,
    ) -> Result<Self, ScaledError> {
        check_dims::<BITS>(dims)?;
        let mut maxima = vec![0.0f64; dims];
        let mut count = 0usize;
        for vector in vectors {
            let length = norm(vector, dims)?;
            for (maximum, &value) in maxima.iter_mut().zip(vector) {
                *maximum = maximum.max((f64::from(value) / length).abs());
            }
            count += 1;
        }
        if count == 0 {
            return Err(ScaledError::EmptyFit);
        }
        // Round upward so fit examples cannot clip due to model rounding.
        // An unseen coordinate receives the smallest nonzero Q0.32 range.
        let ranges = maxima
            .into_iter()
            .map(|maximum| (maximum * Q32).ceil().max(1.0) as u64)
            .collect();
        Self::from_ranges(ranges)
    }

    fn from_ranges(ranges: Vec<u64>) -> Result<Self, ScaledError> {
        check_dims::<BITS>(ranges.len())?;
        if ranges
            .iter()
            .any(|&range| range == 0 || range > (1u64 << 32))
        {
            return Err(ScaledError::CorruptModel);
        }
        let mut hash = Sha256::new();
        hash.update(Self::magic());
        hash.update((ranges.len() as u32).to_le_bytes());
        for &range in &ranges {
            hash.update(range.to_le_bytes());
        }
        Ok(Self {
            ranges,
            model_id: hash.finalize().into(),
        })
    }

    /// Canonical integer-only model file.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(12 + self.ranges.len() * 8);
        bytes.extend_from_slice(Self::magic());
        bytes.extend_from_slice(&(self.ranges.len() as u32).to_le_bytes());
        for &range in &self.ranges {
            bytes.extend_from_slice(&range.to_le_bytes());
        }
        bytes
    }

    /// Parse and revalidate a canonical model file.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ScaledError> {
        if bytes.len() < 12 || &bytes[..8] != Self::magic() {
            return Err(ScaledError::CorruptModel);
        }
        let dims =
            u32::from_le_bytes(bytes[8..12].try_into().expect("four checked bytes")) as usize;
        check_dims::<BITS>(dims)?;
        if bytes.len() != 12 + dims * 8 {
            return Err(ScaledError::CorruptModel);
        }
        let ranges = bytes[12..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|word| u64::from_le_bytes(*word))
            .collect();
        Self::from_ranges(ranges)
    }

    /// Source embedding width.
    #[must_use]
    pub fn dims(&self) -> usize {
        self.ranges.len()
    }

    /// Complete forward row width in bits.
    #[must_use]
    pub fn code_bits(&self) -> u32 {
        (self.dims() * BITS) as u32
    }

    /// Identity of the scale model and score rule.
    #[must_use]
    pub const fn model_id(&self) -> [u8; 32] {
        self.model_id
    }

    /// Reject a different model before using stored rows.
    pub fn require_index_meta(&self, meta: IndexMeta) -> Result<(), ScaledError> {
        if meta.dims == self.code_bits() && meta.model_id == Some(self.model_id) {
            Ok(())
        } else {
            Err(ScaledError::IndexMismatch)
        }
    }

    /// Encode one normalized embedding as packed signed coordinates.
    pub fn encode_document(&self, vector: &[f32]) -> Result<Vec<u64>, ScaledError> {
        let length = norm(vector, self.dims())?;
        let mut words = vec![0u64; (self.dims() * BITS).div_ceil(64)];
        for (i, (&value, &range)) in vector.iter().zip(&self.ranges).enumerate() {
            let scaled = (f64::from(value) / length / (range as f64 / Q32)).clamp(-1.0, 1.0)
                * Self::max_code();
            let code = scaled.round_ties_even() as i16;
            let bit = i * BITS;
            let word = bit / 64;
            let shift = bit % 64;
            let raw = (i64::from(code) as u64) & ((1u64 << BITS) - 1);
            words[word] |= raw << shift;
            if shift > 64 - BITS {
                words[word + 1] |= raw >> (64 - shift);
            }
        }
        Ok(words)
    }

    /// Prepare integer query weights once for exact stored-code ranking.
    pub fn prepare_query(&self, vector: &[f32]) -> Result<ScaledQuery<BITS>, ScaledError> {
        let length = norm(vector, self.dims())?;
        let weights = vector
            .iter()
            .zip(&self.ranges)
            .map(|(&value, &range)| {
                (f64::from(value) / length * (range as f64 / Q32) / Self::max_code() * QUERY_SCALE)
                    .round_ties_even() as i64
            })
            .collect();
        Ok(ScaledQuery {
            model_id: self.model_id,
            code_bits: self.code_bits(),
            weights,
        })
    }
}

/// Exact signed integer-dot scorer for one scaled 8-bit index.
#[derive(Debug)]
pub struct ScaledQuery<const BITS: usize> {
    model_id: [u8; 32],
    code_bits: u32,
    weights: Vec<i64>,
}

/// Query against a fitted eight-bit model.
pub type Scaled8Query = ScaledQuery<8>;
/// Query against a fitted twelve-bit model.
pub type Scaled12Query = ScaledQuery<12>;

impl<const BITS: usize> ScaledQuery<BITS> {
    /// Prepared signed integer weights in stored-coordinate order.
    ///
    /// A served scorer receives these exact integers. Recomputing them from
    /// source floats can change ties because preparation rounds to even.
    #[must_use]
    pub fn weights(&self) -> &[i64] {
        &self.weights
    }

    /// Bind this query to its model's index.
    pub fn search<'i, 'q, S: SetStore>(
        &'q self,
        index: &'i Index<S>,
    ) -> Result<RowSearch<'i, 'q, S, Self>, ScaledError> {
        if index.meta().model_id != Some(self.model_id) || index.meta().dims != self.code_bits {
            return Err(ScaledError::IndexMismatch);
        }
        Ok(index.row_search(self))
    }
}

// First-64-query MIRACL EN e5, 1,002,235 documents, D=384, top-100, eight
// workers on yesno 9ed609f: tile 2/4/8/16/32/64 took 16.200/11.221/
// 8.810/7.785/8.516/13.653 ms per query. Sixteen was the measured minimum.
const SCALED12_BATCH_TILE: usize = 16;
// The same corpus improved through eight row workers; counts above eight were
// not measured. Match the established RowSearch cap.
const SCALED12_BATCH_MAX_WORKERS: usize = 8;
// Scaled12's first-64-query, 1M-row D=384 sweep had its measured minimum at
// sixteen lanes, and the release AArch64 scorer keeps sixteen accumulators in
// registers. A same-corpus Scaled8 scratch sweep also found sixteen promising
// but its tile-16 timing failed the quiet-host gate; this is a register-sized
// starting point, not a claimed Scaled8 optimum.
const SCALED8_BATCH_TILE: usize = 16;
// The eight-worker Scaled8 row scorer improved on the same 1M-row corpus;
// counts above eight were not measured. Match the established RowSearch cap.
const SCALED8_BATCH_MAX_WORKERS: usize = 8;

impl Scaled<12> {
    /// Exact top-k for an unfiltered batch on one pinned snapshot.
    ///
    /// The caller must keep `snap` alive for the whole call. Unlike independent
    /// searches, one forward block is read and each signed code is decoded once
    /// per query tile. A store without a forward cursor uses addressed reads.
    pub fn search_batch_on_snapshot<S: SetStore>(
        &self,
        index: &Index<S>,
        snap: &S::Snap,
        queries: &[Scaled12Query],
        k: usize,
        threads: usize,
    ) -> Result<Vec<Vec<RowHit>>, ScaledBatchError> {
        self.require_index_meta(index.meta())
            .map_err(ScaledBatchError::Model)?;
        if queries
            .iter()
            .any(|query| query.model_id != self.model_id || query.code_bits != self.code_bits())
        {
            return Err(ScaledBatchError::Model(ScaledError::IndexMismatch));
        }
        if queries.is_empty() || k == 0 {
            return Ok(vec![Vec::new(); queries.len()]);
        }
        let keys = index.keys();
        let Some(last) = snap.max(keys.live())? else {
            return Ok(vec![Vec::new(); queries.len()]);
        };
        let n = last + 1;
        let rows_per = u64::from(index.meta().rows_per_block);
        let prefixes = n.div_ceil(rows_per);
        let workers = threads
            .clamp(1, SCALED12_BATCH_MAX_WORKERS)
            .min(usize::try_from(prefixes).unwrap_or(usize::MAX));
        let width = prefixes.div_ceil(workers as u64);
        let row_words = (index.meta().row_bits / 64) as usize;
        let mut output = Vec::with_capacity(queries.len());

        for tile in queries.chunks(SCALED12_BATCH_TILE) {
            let weights: Vec<[i64; SCALED12_BATCH_TILE]> = (0..self.dims())
                .map(|dim| {
                    std::array::from_fn(|lane| tile.get(lane).map_or(0, |query| query.weights[dim]))
                })
                .collect();
            let kernel = Scaled12TileKernel::prepare(&weights);
            let parts = std::thread::scope(|scope| {
                let handles: Vec<_> = (0..workers)
                    .filter_map(|worker| {
                        let lo = worker as u64 * width;
                        let hi = (lo + width).min(prefixes);
                        let weights = &weights;
                        let kernel = &kernel;
                        (lo < hi).then(|| {
                            scope.spawn(move || -> haiiie_core::Result<_> {
                                let mut lanes =
                                    snap.open_lanes_prefix_range(&[keys.forward()], lo, hi)?;
                                let mut heaps: Vec<BinaryHeap<(Reverse<i64>, DocId)>> =
                                    (0..tile.len()).map(|_| BinaryHeap::new()).collect();
                                let mut live = [0u64; BLOCK_WORDS];
                                let mut next_live = [0u64; BLOCK_WORDS];
                                let mut live_block = u64::MAX;
                                let mut forward = [0u64; BLOCK_WORDS];
                                for prefix in lo..hi {
                                    let first = prefix * rows_per;
                                    let end = (first + rows_per).min(n);
                                    let block = first / BLOCK_ORDINALS;
                                    if block != live_block {
                                        snap.load_block(keys.live(), block, &mut live)?;
                                        live_block = block;
                                    }
                                    let crosses = (end - 1) / BLOCK_ORDINALS != block;
                                    if crosses {
                                        snap.load_block(keys.live(), block + 1, &mut next_live)?;
                                    }
                                    let mut visit = |mask: &haiiie_core::BlockMask| {
                                        kernel.visit_rows(
                                            ScaledRows {
                                                mask,
                                                live: &live,
                                                next_live: &next_live,
                                                first,
                                                end,
                                                row_words,
                                            },
                                            weights,
                                            &mut heaps,
                                            k,
                                        );
                                    };
                                    if let Some(lanes) = lanes.as_mut() {
                                        lanes.with_block(0, prefix, &mut visit)?;
                                    } else {
                                        snap.load_block(keys.forward(), prefix, &mut forward)?;
                                        visit(&forward);
                                    }
                                }
                                Ok(heaps)
                            })
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| handle.join().expect("scaled batch worker panicked"))
                    .collect::<haiiie_core::Result<Vec<_>>>()
            })?;
            for lane in 0..tile.len() {
                let mut hits: Vec<_> = parts
                    .iter()
                    .flat_map(|heaps| heaps[lane].iter())
                    .map(|&(score, id)| RowHit { id, score: score.0 })
                    .collect();
                hits.sort_by_key(|hit| (Reverse(hit.score), hit.id));
                hits.truncate(k);
                output.push(hits);
            }
        }
        Ok(output)
    }
}

impl Scaled<8> {
    /// Exact top-k for an unfiltered batch on one pinned snapshot.
    ///
    /// Each forward block and signed byte is read once per query tile. The
    /// caller keeps `snap` alive throughout; a failed read fails the batch.
    pub fn search_batch_on_snapshot<S: SetStore>(
        &self,
        index: &Index<S>,
        snap: &S::Snap,
        queries: &[Scaled8Query],
        k: usize,
        threads: usize,
    ) -> Result<Vec<Vec<RowHit>>, ScaledBatchError> {
        self.require_index_meta(index.meta())
            .map_err(ScaledBatchError::Model)?;
        if queries
            .iter()
            .any(|query| query.model_id != self.model_id || query.code_bits != self.code_bits())
        {
            return Err(ScaledBatchError::Model(ScaledError::IndexMismatch));
        }
        if queries.is_empty() || k == 0 {
            return Ok(vec![Vec::new(); queries.len()]);
        }
        let keys = index.keys();
        let Some(last) = snap.max(keys.live())? else {
            return Ok(vec![Vec::new(); queries.len()]);
        };
        let n = last + 1;
        let rows_per = u64::from(index.meta().rows_per_block);
        let prefixes = n.div_ceil(rows_per);
        let workers = threads
            .clamp(1, SCALED8_BATCH_MAX_WORKERS)
            .min(usize::try_from(prefixes).unwrap_or(usize::MAX));
        let width = prefixes.div_ceil(workers as u64);
        let row_words = (index.meta().row_bits / 64) as usize;
        let mut output = Vec::with_capacity(queries.len());

        for tile in queries.chunks(SCALED8_BATCH_TILE) {
            let weights: Vec<[i64; SCALED8_BATCH_TILE]> = (0..self.dims())
                .map(|dim| {
                    std::array::from_fn(|lane| tile.get(lane).map_or(0, |query| query.weights[dim]))
                })
                .collect();
            let kernel = Scaled8TileKernel::prepare(&weights);
            let parts = std::thread::scope(|scope| {
                let handles: Vec<_> = (0..workers)
                    .filter_map(|worker| {
                        let lo = worker as u64 * width;
                        let hi = (lo + width).min(prefixes);
                        let weights = &weights;
                        let kernel = &kernel;
                        (lo < hi).then(|| {
                            scope.spawn(move || -> haiiie_core::Result<_> {
                                let mut lanes =
                                    snap.open_lanes_prefix_range(&[keys.forward()], lo, hi)?;
                                let mut heaps: Vec<BinaryHeap<(Reverse<i64>, DocId)>> =
                                    (0..tile.len()).map(|_| BinaryHeap::new()).collect();
                                let mut live = [0u64; BLOCK_WORDS];
                                let mut next_live = [0u64; BLOCK_WORDS];
                                let mut live_block = u64::MAX;
                                let mut forward = [0u64; BLOCK_WORDS];
                                for prefix in lo..hi {
                                    let first = prefix * rows_per;
                                    let end = (first + rows_per).min(n);
                                    let block = first / BLOCK_ORDINALS;
                                    if block != live_block {
                                        snap.load_block(keys.live(), block, &mut live)?;
                                        live_block = block;
                                    }
                                    let crosses = (end - 1) / BLOCK_ORDINALS != block;
                                    if crosses {
                                        snap.load_block(keys.live(), block + 1, &mut next_live)?;
                                    }
                                    let mut visit = |mask: &haiiie_core::BlockMask| {
                                        kernel.visit_rows(
                                            ScaledRows {
                                                mask,
                                                live: &live,
                                                next_live: &next_live,
                                                first,
                                                end,
                                                row_words,
                                            },
                                            weights,
                                            &mut heaps,
                                            k,
                                        );
                                    };
                                    if let Some(lanes) = lanes.as_mut() {
                                        lanes.with_block(0, prefix, &mut visit)?;
                                    } else {
                                        snap.load_block(keys.forward(), prefix, &mut forward)?;
                                        visit(&forward);
                                    }
                                }
                                Ok(heaps)
                            })
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| handle.join().expect("scaled8 batch worker panicked"))
                    .collect::<haiiie_core::Result<Vec<_>>>()
            })?;
            for lane in 0..tile.len() {
                let mut hits: Vec<_> = parts
                    .iter()
                    .flat_map(|heaps| heaps[lane].iter())
                    .map(|&(score, id)| RowHit { id, score: score.0 })
                    .collect();
                hits.sort_by_key(|hit| (Reverse(hit.score), hit.id));
                hits.truncate(k);
                output.push(hits);
            }
        }
        Ok(output)
    }
}

#[inline]
fn add_batch_hit(heap: &mut BinaryHeap<(Reverse<i64>, DocId)>, id: DocId, score: i64, k: usize) {
    let rank = (Reverse(score), id);
    if heap.len() < k {
        heap.push(rank);
    } else if heap.peek().is_some_and(|worst| rank < *worst) {
        heap.pop();
        heap.push(rank);
    }
}

impl<const BITS: usize> RowScorer for ScaledQuery<BITS> {
    fn score(&self, row: &[u64]) -> i64 {
        if BITS == 8 {
            score8(row, &self.weights)
        } else {
            debug_assert_eq!(BITS, 12);
            score12(row, &self.weights)
        }
    }
}

#[inline]
fn score8(row: &[u64], weights: &[i64]) -> i64 {
    let mut score = 0;
    let mut words = row.iter();
    let (full, remainder) = weights.as_chunks::<8>();
    for chunk in full {
        let bytes = words
            .next()
            .expect("one word per eight signed bytes")
            .to_le_bytes();
        for (&code, &weight) in bytes.iter().zip(chunk) {
            score += i64::from(code as i8) * weight;
        }
    }
    if !remainder.is_empty() {
        let bytes = words
            .next()
            .expect("partial signed-byte word")
            .to_le_bytes();
        for (&code, &weight) in bytes.iter().zip(remainder) {
            score += i64::from(code as i8) * weight;
        }
    }
    score
}

#[inline]
fn score8_tile(
    row: &[u64],
    weights: &[[i64; SCALED8_BATCH_TILE]],
    scores: &mut [i64; SCALED8_BATCH_TILE],
) {
    let mut words = row.iter();
    let (full, remainder) = weights.as_chunks::<8>();
    for chunk in full {
        let bytes = words
            .next()
            .expect("one word per eight signed bytes")
            .to_le_bytes();
        for (&raw, lanes) in bytes.iter().zip(chunk) {
            let code = i64::from(raw as i8);
            for (score, &weight) in scores.iter_mut().zip(lanes) {
                *score += code * weight;
            }
        }
    }
    if !remainder.is_empty() {
        let bytes = words
            .next()
            .expect("partial signed-byte word")
            .to_le_bytes();
        for (&raw, lanes) in bytes.iter().zip(remainder) {
            let code = i64::from(raw as i8);
            for (score, &weight) in scores.iter_mut().zip(lanes) {
                *score += code * weight;
            }
        }
    }
}

enum Scaled8TileKernel {
    Scalar,
    #[cfg(target_arch = "aarch64")]
    Dotprod(Vec<SdotGroup>),
    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    DotprodSingle(Vec<SdotSingleGroup>),
}

struct ScaledRows<'a, const LANES: usize> {
    mask: &'a haiiie_core::BlockMask,
    live: &'a haiiie_core::BlockMask,
    next_live: &'a haiiie_core::BlockMask,
    first: u64,
    end: u64,
    row_words: usize,
}

impl<const LANES: usize> ScaledRows<'_, LANES> {
    #[inline]
    fn visit(
        self,
        heaps: &mut [BinaryHeap<(Reverse<i64>, DocId)>],
        k: usize,
        score_row: impl Fn(&[u64], &mut [i64; LANES]),
    ) {
        let block = self.first / BLOCK_ORDINALS;
        for id in self.first..self.end {
            let bit = id % BLOCK_ORDINALS;
            let membership = if id / BLOCK_ORDINALS == block {
                self.live
            } else {
                self.next_live
            };
            if membership[(bit / 64) as usize] & (1u64 << (bit % 64)) == 0 {
                continue;
            }
            let start = (id - self.first) as usize * self.row_words;
            let row = &self.mask[start..start + self.row_words];
            let mut scores = [0i64; LANES];
            score_row(row, &mut scores);
            for (heap, score) in heaps.iter_mut().zip(scores) {
                add_batch_hit(heap, DocId(id), score, k);
            }
        }
    }
}

impl Scaled8TileKernel {
    fn prepare(weights: &[[i64; SCALED8_BATCH_TILE]]) -> Self {
        #[cfg(target_arch = "aarch64")]
        if std::arch::is_aarch64_feature_detected!("dotprod")
            && let Some(groups) = prepare_sdot_groups(weights)
        {
            return Self::Dotprod(groups);
        }
        let _ = weights;
        Self::Scalar
    }

    // A single query can use all sixteen coordinate bytes in each SDOT
    // vector, rather than broadcasting four bytes into four query lanes.
    // Only the progressive one-query caller selects this layout; ordinary
    // Scaled8 batching retains its original preparation and dispatch.
    fn prepare_single(weights: &[[i64; SCALED8_BATCH_TILE]]) -> Self {
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        if std::arch::is_aarch64_feature_detected!("dotprod")
            && let Some(groups) = prepare_sdot_single_groups(weights)
        {
            return Self::DotprodSingle(groups);
        }
        let _ = weights;
        Self::Scalar
    }

    // Select once per forward block. A match inside the row loop made the
    // scalar fallback 18% slower than the pre-SIMD tile on the qualified
    // 262,144-row D=384 control; keeping each scorer in its own loop lets
    // the compiler allocate scalar and vector accumulators independently.
    #[inline]
    fn visit_rows(
        &self,
        rows: ScaledRows<'_, SCALED8_BATCH_TILE>,
        weights: &[[i64; SCALED8_BATCH_TILE]],
        heaps: &mut [BinaryHeap<(Reverse<i64>, DocId)>],
        k: usize,
    ) {
        match self {
            Self::Scalar => rows.visit(heaps, k, |row, scores| score8_tile(row, weights, scores)),
            #[cfg(target_arch = "aarch64")]
            Self::Dotprod(groups) => rows.visit(heaps, k, |row, scores| {
                score8_tile_prepared::<SDOT_QUADS>(row, weights, groups, scores);
            }),
            #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
            Self::DotprodSingle(groups) => {
                assert_eq!(heaps.len(), 1);
                rows.visit(heaps, k, |row, scores| {
                    score8_single_prepared(row, weights, groups, scores);
                });
            }
        }
    }

    #[inline]
    fn score(
        &self,
        row: &[u64],
        weights: &[[i64; SCALED8_BATCH_TILE]],
        scores: &mut [i64; SCALED8_BATCH_TILE],
        active_lanes: usize,
    ) {
        // Callers zero-pad weights outside their requested queries. A physical
        // SDOT lane group contains four queries: round upward, never discard
        // a requested tail query. The scalar fallback retains its full tile.
        assert!((1..=SCALED8_BATCH_TILE).contains(&active_lanes));
        match self {
            Self::Scalar => score8_tile(row, weights, scores),
            #[cfg(target_arch = "aarch64")]
            Self::Dotprod(groups) => match active_lanes.div_ceil(4) {
                1 => score8_tile_prepared::<1>(row, weights, groups, scores),
                2 => score8_tile_prepared::<2>(row, weights, groups, scores),
                3 => score8_tile_prepared::<3>(row, weights, groups, scores),
                4 => score8_tile_prepared::<4>(row, weights, groups, scores),
                _ => unreachable!("one to sixteen query lanes per tile"),
            },
            #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
            Self::DotprodSingle(groups) => {
                assert_eq!(active_lanes, 1);
                score8_single_prepared(row, weights, groups, scores);
            }
        }
    }
}

enum Scaled12TileKernel {
    Scalar,
    #[cfg(target_arch = "aarch64")]
    Neon(Vec<[i32; SCALED12_BATCH_TILE]>),
}

impl Scaled12TileKernel {
    fn prepare(weights: &[[i64; SCALED12_BATCH_TILE]]) -> Self {
        #[cfg(target_arch = "aarch64")]
        if std::arch::is_aarch64_feature_detected!("neon")
            && let Some(narrowed) = narrow_scaled12_weights(weights)
        {
            return Self::Neon(narrowed);
        }
        let _ = weights;
        Self::Scalar
    }

    #[inline]
    fn visit_rows(
        &self,
        rows: ScaledRows<'_, SCALED12_BATCH_TILE>,
        weights: &[[i64; SCALED12_BATCH_TILE]],
        heaps: &mut [BinaryHeap<(Reverse<i64>, DocId)>],
        k: usize,
    ) {
        match self {
            Self::Scalar => rows.visit(heaps, k, |row, scores| score12_tile(row, weights, scores)),
            #[cfg(target_arch = "aarch64")]
            // One NEON weight load covers four queries and feeds two widening
            // accumulator pairs. Round upward so every requested query survives;
            // select once per block to keep dispatch outside the row loop.
            Self::Neon(narrowed) => match heaps.len().div_ceil(4) {
                1 => rows.visit(heaps, k, |row, scores| {
                    score12_tile_prepared::<2>(row, narrowed, scores)
                }),
                2 => rows.visit(heaps, k, |row, scores| {
                    score12_tile_prepared::<4>(row, narrowed, scores)
                }),
                3 => rows.visit(heaps, k, |row, scores| {
                    score12_tile_prepared::<6>(row, narrowed, scores)
                }),
                4 => rows.visit(heaps, k, |row, scores| {
                    score12_tile_prepared::<8>(row, narrowed, scores)
                }),
                _ => unreachable!("one to sixteen query lanes per tile"),
            },
        }
    }

    #[cfg(test)]
    fn score(
        &self,
        row: &[u64],
        weights: &[[i64; SCALED12_BATCH_TILE]],
        scores: &mut [i64; SCALED12_BATCH_TILE],
    ) {
        match self {
            Self::Scalar => score12_tile(row, weights, scores),
            #[cfg(target_arch = "aarch64")]
            Self::Neon(narrowed) => score12_tile_prepared::<8>(row, narrowed, scores),
        }
    }
}

// Fitted ranges and normalized query components are at most one, so the
// current prepared weight magnitude is round(QUERY_SCALE / 2047) = 488,520.
// Check every actual weight rather than relying on that bound remaining true
// after a future constructor change. Widened i32 products accumulate in i64.
#[cfg(target_arch = "aarch64")]
fn narrow_scaled12_weights(
    weights: &[[i64; SCALED12_BATCH_TILE]],
) -> Option<Vec<[i32; SCALED12_BATCH_TILE]>> {
    weights
        .iter()
        .map(|lanes| {
            let mut narrowed = [0i32; SCALED12_BATCH_TILE];
            for (out, &weight) in narrowed.iter_mut().zip(lanes) {
                *out = i32::try_from(weight).ok()?;
            }
            Some(narrowed)
        })
        .collect()
}

#[cfg(target_arch = "aarch64")]
#[inline]
fn score12_tile_prepared<const PAIRS: usize>(
    row: &[u64],
    weights: &[[i32; SCALED12_BATCH_TILE]],
    scores: &mut [i64; SCALED12_BATCH_TILE],
) {
    // SAFETY: the private kernel constructor checked NEON on this CPU and
    // narrowed weights exactly. The callee checks row coverage and dimensions;
    // PAIRS selects complete four-query groups within the sixteen score slots;
    // the caller supplies zeroed scores for the model's bounded row geometry.
    unsafe { score12_tile_neon::<PAIRS>(row, weights, scores) };
}

#[cfg(target_arch = "aarch64")]
#[inline]
fn score8_tile_prepared<const QUADS: usize>(
    row: &[u64],
    weights: &[[i64; SCALED8_BATCH_TILE]],
    groups: &[SdotGroup],
    scores: &mut [i64; SCALED8_BATCH_TILE],
) {
    // SAFETY: the private caller only receives groups from prepare, which
    // checked dotprod on this CPU. Their three signed limbs exactly represent
    // each four-coordinate group. QUADS selects one to four physical query
    // groups; the callee checks that range and that the row holds all groups.
    unsafe { score8_tile_dotprod::<QUADS>(row, groups, scores) };
    for (dim, lanes) in weights.iter().enumerate().skip(groups.len() * 4) {
        let byte = row[dim / 8].to_le_bytes()[dim % 8];
        for (score, &weight) in scores.iter_mut().zip(lanes).take(QUADS * 4) {
            *score += i64::from(byte as i8) * weight;
        }
    }
}

// `sdot` multiplies four signed bytes into each of four i32 lanes. Three
// balanced base-256 limbs cover the analytic Scaled8 weight bound:
// round(QUERY_SCALE / 127) = 7,874,016, below the positive three-limb
// ceiling 127 * (1 + 256 + 65,536) = 8,355,711. If a future query
// constructor exceeds that range in a complete four-coordinate group,
// preparation declines to the scalar path. A partial final group is always
// scored with the scalar kernel.
#[cfg(target_arch = "aarch64")]
const SDOT_LIMBS: usize = 3;
#[cfg(target_arch = "aarch64")]
const SDOT_QUADS: usize = SCALED8_BATCH_TILE / 4;

#[cfg(target_arch = "aarch64")]
struct SdotGroup {
    tiles: [[i8; 16]; SDOT_LIMBS * SDOT_QUADS],
}

#[cfg(target_arch = "aarch64")]
fn signed_byte_limbs(weight: i64) -> Option<[i8; SDOT_LIMBS]> {
    let mut limbs = [0i8; SDOT_LIMBS];
    let mut remaining = i128::from(weight);
    for limb in &mut limbs {
        let low = remaining.rem_euclid(256);
        let signed = if low >= 128 { low - 256 } else { low };
        *limb = signed as i8;
        remaining = (remaining - signed) / 256;
    }
    (remaining == 0).then_some(limbs)
}

#[cfg(target_arch = "aarch64")]
fn prepare_sdot_groups(weights: &[[i64; SCALED8_BATCH_TILE]]) -> Option<Vec<SdotGroup>> {
    let mut groups = Vec::with_capacity(weights.len() / 4);
    for dimensions in weights.as_chunks::<4>().0 {
        let mut tiles = [[0i8; 16]; SDOT_LIMBS * SDOT_QUADS];
        for (coord, lanes) in dimensions.iter().enumerate() {
            for (lane, &weight) in lanes.iter().enumerate() {
                let limbs = signed_byte_limbs(weight)?;
                let quad = lane / 4;
                let slot = (lane % 4) * 4 + coord;
                for (place, &limb) in limbs.iter().enumerate() {
                    tiles[place * SDOT_QUADS + quad][slot] = limb;
                }
            }
        }
        groups.push(SdotGroup { tiles });
    }
    Some(groups)
}

// Each limb vector covers sixteen consecutive coordinates of ONE query.
// This is an arithmetic width ( sixteen signed bytes per SDOT operand ),
// not a selectivity or corpus-size tuning threshold.
#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
struct SdotSingleGroup {
    tiles: [[i8; 16]; SDOT_LIMBS],
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
fn prepare_sdot_single_groups(
    weights: &[[i64; SCALED8_BATCH_TILE]],
) -> Option<Vec<SdotSingleGroup>> {
    let mut groups = Vec::with_capacity(weights.len() / 16);
    for dimensions in weights.as_chunks::<16>().0 {
        let mut tiles = [[0i8; 16]; SDOT_LIMBS];
        for (coord, lanes) in dimensions.iter().enumerate() {
            for (place, limb) in signed_byte_limbs(lanes[0])?.into_iter().enumerate() {
                tiles[place][coord] = limb;
            }
        }
        groups.push(SdotSingleGroup { tiles });
    }
    Some(groups)
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[inline]
fn score8_single_prepared(
    row: &[u64],
    weights: &[[i64; SCALED8_BATCH_TILE]],
    groups: &[SdotSingleGroup],
    scores: &mut [i64; SCALED8_BATCH_TILE],
) {
    assert!(weights.len() <= 8_192, "single SDOT coordinate bound");
    assert!(row.len() >= weights.len().div_ceil(8));
    // SAFETY: prepare_single checked dotprod, and this specialization exists
    // only on little-endian AArch64. Every group has three 16-byte arrays;
    // the row covers two u64 words per complete group. The model's 8,192
    // coordinate limit bounds each horizontal i32 sum by 134,217,728.
    scores[0] += unsafe { score8_single_dotprod(row, groups) };
    for (dim, lanes) in weights.iter().enumerate().skip(groups.len() * 16) {
        scores[0] += i64::from(row[dim / 8].to_le_bytes()[dim % 8] as i8) * lanes[0];
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "dotprod")]
unsafe fn score8_single_dotprod(row: &[u64], groups: &[SdotSingleGroup]) -> i64 {
    use std::arch::aarch64::*;

    assert!(groups.len() <= 8_192 / 16);
    assert!(row.len() / 2 >= groups.len());
    // SAFETY: the caller checked CPU support. The assertions cover every
    // unaligned 16-byte row load and bound each i32 lane and its horizontal
    // sum. A u64 slice is initialized contiguous storage; on little-endian
    // targets its bytes are in coordinate order. vld1q_s8 permits unaligned
    // addresses. No transmute or typed reference to the cast storage is used.
    unsafe {
        let mut accumulators = [vdupq_n_s32(0); SDOT_LIMBS];
        for (number, group) in groups.iter().enumerate() {
            let codes = vld1q_s8(row.as_ptr().add(number * 2).cast::<i8>());
            for (accumulator, tile) in accumulators.iter_mut().zip(&group.tiles) {
                *accumulator = vdotq_s32(*accumulator, codes, vld1q_s8(tile.as_ptr()));
            }
        }
        let mut score = 0i64;
        for accumulator in accumulators.into_iter().rev() {
            score = score * 256 + i64::from(vaddvq_s32(accumulator));
        }
        score
    }
}

/// Accumulate four coordinates per group into QUADS * 4 exact signed scores.
///
/// At the maximum 8,192 Scaled8 coordinates, each i32 lane accumulates at
/// most 8,192 * 128 * 128 = 134,217,728, well below i32::MAX. Recombining
/// the three signed limbs in i64 preserves every score exactly.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "dotprod")]
unsafe fn score8_tile_dotprod<const QUADS: usize>(
    row: &[u64],
    groups: &[SdotGroup],
    scores: &mut [i64; SCALED8_BATCH_TILE],
) {
    use std::arch::aarch64::*;

    assert!(
        row.len() * 2 >= groups.len(),
        "row shorter than sdot groups"
    );
    assert!((1..=SDOT_QUADS).contains(&QUADS));
    // SAFETY: the caller checked dotprod. QUADS is in 1..=4 and each group
    // holds all twelve 16-byte tiles, indexed by limb * 4 + query group.
    // The row holds one word per two groups. Each i32 accumulator's maximum
    // magnitude remains 134,217,728, independently of the query group count.
    unsafe {
        let mut accumulators = [[vdupq_n_s32(0); QUADS]; SDOT_LIMBS];
        for (group_number, group) in groups.iter().enumerate() {
            let packed = (row[group_number / 2] >> ((group_number % 2) * 32)) as u32;
            let codes = vreinterpretq_s8_s32(vdupq_n_s32(packed as i32));
            for (place, quads) in accumulators.iter_mut().enumerate() {
                for (quad, accumulator) in quads.iter_mut().enumerate() {
                    let limbs = vld1q_s8(group.tiles[place * SDOT_QUADS + quad].as_ptr());
                    *accumulator = vdotq_s32(*accumulator, codes, limbs);
                }
            }
        }
        let mut parts = [[[0i32; 4]; QUADS]; SDOT_LIMBS];
        for (part_quads, accumulators) in parts.iter_mut().zip(&accumulators) {
            for (part, &accumulator) in part_quads.iter_mut().zip(accumulators) {
                vst1q_s32(part.as_mut_ptr(), accumulator);
            }
        }
        for quad in 0..QUADS {
            for lane in 0..4 {
                let mut score = 0i64;
                for place in (0..SDOT_LIMBS).rev() {
                    score = score * 256 + i64::from(parts[place][quad][lane]);
                }
                scores[quad * 4 + lane] += score;
            }
        }
    }
}

#[inline]
fn signed12(raw: u64) -> i64 {
    // Shifting through the sign bit drops all but the low twelve bits and
    // sign-extends them without a per-coordinate branch.
    ((raw << 52) as i64) >> 52
}

#[inline]
fn score12(row: &[u64], weights: &[i64]) -> i64 {
    let mut score = 0;
    let (full, remainder) = weights.as_chunks::<16>();
    let mut words = row.as_chunks::<3>().0.iter();
    // Sixteen 12-bit coordinates occupy exactly three 64-bit words. Decode
    // each group once; only coordinates 5 and 10 straddle a word boundary.
    for chunk in full {
        let group = words.next().expect("three words per sixteen codes");
        let (a, b, c) = (group[0], group[1], group[2]);
        let raw = [
            a,
            a >> 12,
            a >> 24,
            a >> 36,
            a >> 48,
            (a >> 60) | (b << 4),
            b >> 8,
            b >> 20,
            b >> 32,
            b >> 44,
            (b >> 56) | (c << 8),
            c >> 4,
            c >> 16,
            c >> 28,
            c >> 40,
            c >> 52,
        ];
        for (&code, &weight) in raw.iter().zip(chunk) {
            score += signed12(code) * weight;
        }
    }
    let consumed = weights.len() - remainder.len();
    for (i, &weight) in remainder.iter().enumerate() {
        let bit = (consumed + i) * 12;
        let word = bit / 64;
        let shift = bit % 64;
        let mut raw = row[word] >> shift;
        if shift > 52 {
            raw |= row[word + 1] << (64 - shift);
        }
        score += signed12(raw) * weight;
    }
    score
}

#[inline]
fn score12_tile(
    row: &[u64],
    weights: &[[i64; SCALED12_BATCH_TILE]],
    scores: &mut [i64; SCALED12_BATCH_TILE],
) {
    let (full, remainder) = weights.as_chunks::<16>();
    for (group, chunk) in full.iter().enumerate() {
        let words = &row[group * 3..group * 3 + 3];
        let (a, b, c) = (words[0], words[1], words[2]);
        let raw = [
            a,
            a >> 12,
            a >> 24,
            a >> 36,
            a >> 48,
            (a >> 60) | (b << 4),
            b >> 8,
            b >> 20,
            b >> 32,
            b >> 44,
            (b >> 56) | (c << 8),
            c >> 4,
            c >> 16,
            c >> 28,
            c >> 40,
            c >> 52,
        ];
        for (&code, lanes) in raw.iter().zip(chunk) {
            let code = signed12(code);
            for (score, &weight) in scores.iter_mut().zip(lanes) {
                *score += code * weight;
            }
        }
    }
    let consumed = weights.len() - remainder.len();
    for (i, lanes) in remainder.iter().enumerate() {
        let bit = (consumed + i) * 12;
        let word = bit / 64;
        let shift = bit % 64;
        let mut raw = row[word] >> shift;
        if shift > 52 {
            raw |= row[word + 1] << (64 - shift);
        }
        let code = signed12(raw);
        for (score, &weight) in scores.iter_mut().zip(lanes) {
            *score += code * weight;
        }
    }
}

/// Exact packed 12-bit decode with bounded pairs of two-lane accumulators.
///
/// Even at all 5,461 coordinates and arbitrary i32 weights, the magnitude
/// is at most 5,461 * 2,048 * 2,147,483,648 < 2.41e16, below i64::MAX.
/// Model queries have the smaller 488,520 weight bound. Runtime scores start
/// at zero; the test oracle also exercises small nonzero initial sums.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn score12_tile_neon<const PAIRS: usize>(
    row: &[u64],
    weights: &[[i32; SCALED12_BATCH_TILE]],
    scores: &mut [i64; SCALED12_BATCH_TILE],
) {
    use std::arch::aarch64::*;
    const { assert!(SCALED12_BATCH_TILE == 16 && PAIRS > 0 && PAIRS <= 8 && PAIRS.is_multiple_of(2)) };
    assert!(weights.len() <= BLOCK_WORDS * 64 / 12);
    assert!(row.len() >= (weights.len() * 12).div_ceil(64));
    // SAFETY: the caller checked NEON. Each weight load reads one [i32; 4]
    // inside a [i32; 16]; score loads/stores cover disjoint [i64; 2] pairs
    // inside the exclusive [i64; 16]. PAIRS is even and at most eight,
    // so zipped loads/stores cover only the first PAIRS pairs and complete
    // four-weight groups. Safe indexing checks every row word.
    // Products widen before addition, and the row-size assertion bounds the
    // accumulated magnitude below 2.41e16 for the caller's zero initial sums.
    unsafe {
        let mut accumulators = [vdupq_n_s64(0); PAIRS];
        for (accumulator, pair) in accumulators.iter_mut().zip(scores.as_chunks::<2>().0) {
            *accumulator = vld1q_s64(pair.as_ptr());
        }
        let (full, remainder) = weights.as_chunks::<16>();
        for (group, chunk) in full.iter().enumerate() {
            let words = &row[group * 3..group * 3 + 3];
            let (a, b, c) = (words[0], words[1], words[2]);
            let raw = [
                a,
                a >> 12,
                a >> 24,
                a >> 36,
                a >> 48,
                (a >> 60) | (b << 4),
                b >> 8,
                b >> 20,
                b >> 32,
                b >> 44,
                (b >> 56) | (c << 8),
                c >> 4,
                c >> 16,
                c >> 28,
                c >> 40,
                c >> 52,
            ];
            // Sixteen 12-bit coordinates occupy three u64 words. Explicit
            // enumeration keeps the fields in registers at every active width,
            // rather than relying on the compiler's loop-unrolling threshold.
            macro_rules! coordinate {
                ($index:expr) => {{
                    let code = vdupq_n_s32(signed12(raw[$index]) as i32);
                    let lanes = &chunk[$index];
                    for (pair, quad) in accumulators
                        .as_chunks_mut::<2>()
                        .0
                        .iter_mut()
                        .zip(lanes.as_chunks::<4>().0)
                    {
                        let weight = vld1q_s32(quad.as_ptr());
                        pair[0] = vmlal_s32(pair[0], vget_low_s32(weight), vget_low_s32(code));
                        pair[1] = vmlal_high_s32(pair[1], weight, code);
                    }
                }};
            }
            coordinate!(0);
            coordinate!(1);
            coordinate!(2);
            coordinate!(3);
            coordinate!(4);
            coordinate!(5);
            coordinate!(6);
            coordinate!(7);
            coordinate!(8);
            coordinate!(9);
            coordinate!(10);
            coordinate!(11);
            coordinate!(12);
            coordinate!(13);
            coordinate!(14);
            coordinate!(15);
        }
        for (&accumulator, pair) in accumulators.iter().zip(scores.as_chunks_mut::<2>().0) {
            vst1q_s64(pair.as_mut_ptr(), accumulator);
        }
        let consumed = weights.len() - remainder.len();
        for (i, lanes) in remainder.iter().enumerate() {
            let bit = (consumed + i) * 12;
            let (word, shift) = (bit / 64, bit % 64);
            let mut raw = row[word] >> shift;
            if shift > 52 {
                raw |= row[word + 1] << (64 - shift);
            }
            let code = signed12(raw);
            for (score, &weight) in scores[..PAIRS * 2].iter_mut().zip(lanes) {
                *score += code * i64::from(weight);
            }
        }
    }
}

#[cfg(test)]
mod simd_tests {
    use super::*;

    #[test]
    fn scaled8_dotprod_matches_scalar_at_code_weight_and_width_boundaries() {
        // This is the oracle for the unsafe SIMD path: signed codes, limb
        // carries, partial groups and the maximum legal row width all vary.
        let dimensions: [usize; 15] = [1, 3, 4, 7, 8, 15, 16, 17, 31, 32, 33, 383, 384, 385, 8_192];
        let extremes = [
            -7_874_016i64,
            -8_355_712,
            -8_355_711,
            -32_768,
            -129,
            -128,
            -1,
            0,
            1,
            127,
            128,
            32_767,
            8_355_711,
            7_874_016,
        ];
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        for dims in dimensions {
            let mut row = vec![0u64; dims.div_ceil(8)];
            let mut weights = vec![[0i64; SCALED8_BATCH_TILE]; dims];
            let mut expected = std::array::from_fn(|lane| lane as i64 * 17 - 127);
            for dim in 0..dims {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let code = [i8::MIN, -1, 0, 1, i8::MAX, state as i8][dim % 6];
                row[dim / 8] |= u64::from(code as u8) << ((dim % 8) * 8);
                for lane in 0..SCALED8_BATCH_TILE {
                    weights[dim][lane] = extremes[(dim + lane) % extremes.len()];
                    expected[lane] += i64::from(code) * weights[dim][lane];
                }
            }
            let initial = std::array::from_fn(|lane| lane as i64 * 17 - 127);
            let mut scalar = initial;
            score8_tile(&row, &weights, &mut scalar);
            assert_eq!(scalar, expected, "independent scalar, {dims} coordinates");
            let mut actual = initial;
            let kernel = Scaled8TileKernel::prepare(&weights);
            #[cfg(target_arch = "aarch64")]
            if std::arch::is_aarch64_feature_detected!("dotprod") {
                assert!(matches!(kernel, Scaled8TileKernel::Dotprod(_)));
            }
            kernel.score(&row, &weights, &mut actual, SCALED8_BATCH_TILE);
            assert_eq!(actual, expected, "{dims} coordinates");
            // Every partial query width, including 5/9/13, must round up.
            // Padded zero lanes preserve their initial scores on both SIMD
            // and scalar targets. Physical-group checks also use NONZERO
            // inactive weights, so an accidental full-tile call is visible.
            for active in 1..=SCALED8_BATCH_TILE {
                let mut padded = weights.clone();
                for lanes in &mut padded {
                    lanes[active..].fill(0);
                }
                let mut actual = initial;
                Scaled8TileKernel::prepare(&padded).score(&row, &padded, &mut actual, active);
                assert_eq!(
                    &actual[..active],
                    &expected[..active],
                    "width {dims}, queries {active}"
                );
                assert_eq!(
                    &actual[active..],
                    &initial[active..],
                    "padded suffix, width {dims}, queries {active}"
                );
            }
            // The one-query layout horizontally reduces coordinate groups.
            // Nonzero weights in inactive columns must not alter their scores.
            let mut single_weights = weights.clone();
            for lanes in &mut single_weights {
                lanes[1..].fill(0);
            }
            let single = Scaled8TileKernel::prepare_single(&single_weights);
            let mut actual = initial;
            single.score(&row, &single_weights, &mut actual, 1);
            assert_eq!(actual[0], expected[0], "single-query width {dims}");
            assert_eq!(&actual[1..], &initial[1..], "single-query suffix {dims}");
            #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
            if std::arch::is_aarch64_feature_detected!("dotprod") {
                assert!(matches!(single, Scaled8TileKernel::DotprodSingle(_)));
                let mut actual = initial;
                Scaled8TileKernel::prepare_single(&weights).score(&row, &weights, &mut actual, 1);
                assert_eq!(actual[0], expected[0], "nonzero inactive weights {dims}");
                assert_eq!(
                    &actual[1..],
                    &initial[1..],
                    "nonzero inactive suffix {dims}"
                );
            }
            #[cfg(target_arch = "aarch64")]
            if let Scaled8TileKernel::Dotprod(groups) = &kernel {
                for quads in 1..=SDOT_QUADS {
                    let mut actual = initial;
                    match quads {
                        1 => score8_tile_prepared::<1>(&row, &weights, groups, &mut actual),
                        2 => score8_tile_prepared::<2>(&row, &weights, groups, &mut actual),
                        3 => score8_tile_prepared::<3>(&row, &weights, groups, &mut actual),
                        4 => score8_tile_prepared::<4>(&row, &weights, groups, &mut actual),
                        _ => unreachable!(),
                    }
                    let n = quads * 4;
                    assert_eq!(
                        &actual[..n],
                        &expected[..n],
                        "physical width {dims}, quads {quads}"
                    );
                    assert_eq!(
                        &actual[n..],
                        &initial[n..],
                        "untouched suffix, width {dims}, quads {quads}"
                    );
                }
            }
        }
        // No cancellation at maximum width: every limb accumulator approaches
        // its signed-code bound, independently of active query group count.
        for code in [i8::MIN, 0, i8::MAX] {
            let dims = 8_192usize;
            let row = vec![u64::from_le_bytes([code as u8; 8]); dims / 8];
            for active in 1..=SCALED8_BATCH_TILE {
                let lanes = std::array::from_fn(|lane| if lane < active { 8_355_711 } else { 0 });
                let weights = vec![lanes; dims];
                let expected = lanes.map(|w| i64::from(code) * w * dims as i64);
                let mut actual = [0; SCALED8_BATCH_TILE];
                Scaled8TileKernel::prepare(&weights).score(&row, &weights, &mut actual, active);
                assert_eq!(
                    actual, expected,
                    "maximum width, code {code}, queries {active}"
                );
                if active == 1 {
                    actual.fill(0);
                    Scaled8TileKernel::prepare_single(&weights).score(
                        &row,
                        &weights,
                        &mut actual,
                        1,
                    );
                    assert_eq!(actual, expected, "single maximum width, code {code}");
                }
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn scaled8_dotprod_declines_unrepresentable_weights() {
        let single_weights = [[i64::MAX; SCALED8_BATCH_TILE]; 16];
        assert!(matches!(
            Scaled8TileKernel::prepare_single(&single_weights),
            Scaled8TileKernel::Scalar
        ));
        let weights = [[i64::MAX; SCALED8_BATCH_TILE]; 4];
        assert!(matches!(
            Scaled8TileKernel::prepare(&weights),
            Scaled8TileKernel::Scalar
        ));
    }

    #[test]
    fn scaled12_neon_matches_independent_dot_at_word_and_weight_boundaries() {
        let dimensions = (1usize..=33).chain([383, 384, 385, 5_461]);
        let limits = [
            i64::from(i32::MIN),
            i64::from(i32::MAX),
            -488_520,
            488_520,
            -32_769,
            32_768,
            -1,
            0,
            1,
        ];
        let mut state = 0xd1b5_4a32_d192_ed03u64;
        for dims in dimensions {
            let mut row = vec![0u64; (dims * 12).div_ceil(64)];
            let mut weights = vec![[0i64; SCALED12_BATCH_TILE]; dims];
            let mut expected = std::array::from_fn(|lane| lane as i64 * 17 - 127);
            let mut codes = Vec::new();
            for (dim, lanes) in weights.iter_mut().enumerate() {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let code = [
                    -2_048i64,
                    -2_047,
                    -1,
                    0,
                    1,
                    2_047,
                    (state % 4_096) as i64 - 2_048,
                ][dim % 7];
                codes.push(code);
                let raw = (code as u64) & 4_095;
                let (word, shift) = (dim * 12 / 64, dim * 12 % 64);
                row[word] |= raw << shift;
                if shift > 52 {
                    row[word + 1] |= raw >> (64 - shift);
                }
                for (lane, weight) in lanes.iter_mut().enumerate() {
                    *weight = limits[(dim + lane) % limits.len()];
                    expected[lane] += code * *weight;
                }
            }
            let mut scalar = std::array::from_fn(|lane| lane as i64 * 17 - 127);
            score12_tile(&row, &weights, &mut scalar);
            assert_eq!(scalar, expected, "scalar width {dims}");
            let kernel = Scaled12TileKernel::prepare(&weights);
            #[cfg(target_arch = "aarch64")]
            if std::arch::is_aarch64_feature_detected!("neon") {
                assert!(matches!(kernel, Scaled12TileKernel::Neon(_)));
            }
            let mut actual = std::array::from_fn(|lane| lane as i64 * 17 - 127);
            kernel.score(&row, &weights, &mut actual);
            assert_eq!(actual, expected, "NEON width {dims}");
            #[cfg(target_arch = "aarch64")]
            if let Scaled12TileKernel::Neon(narrowed) = &kernel {
                for lanes in [4, 8, 12, 16] {
                    let initial = std::array::from_fn(|lane| lane as i64 * 17 - 127);
                    let mut actual = initial;
                    match lanes {
                        4 => score12_tile_prepared::<2>(&row, narrowed, &mut actual),
                        8 => score12_tile_prepared::<4>(&row, narrowed, &mut actual),
                        12 => score12_tile_prepared::<6>(&row, narrowed, &mut actual),
                        16 => score12_tile_prepared::<8>(&row, narrowed, &mut actual),
                        _ => unreachable!(),
                    }
                    assert_eq!(
                        &actual[..lanes],
                        &expected[..lanes],
                        "NEON width {dims}, lanes {lanes}"
                    );
                    assert_eq!(
                        &actual[lanes..],
                        &initial[lanes..],
                        "inactive suffix, width {dims}, lanes {lanes}"
                    );
                }
            }
            // Force one signed extreme across the maximum width so a
            // narrower accumulating type cannot hide behind cancellation.
            if dims == 5_461 {
                let weights = vec![[i64::from(i32::MIN); SCALED12_BATCH_TILE]; dims];
                let sum: i64 = codes.iter().map(|&code| code * i64::from(i32::MIN)).sum();
                let mut actual = [0; SCALED12_BATCH_TILE];
                Scaled12TileKernel::prepare(&weights).score(&row, &weights, &mut actual);
                assert_eq!(actual, [sum; SCALED12_BATCH_TILE]);
            }
        }
    }

    #[test]
    fn scaled12_neon_declines_weights_outside_i32_without_losing_the_score() {
        for weight in [i64::from(i32::MIN) - 1, i64::from(i32::MAX) + 1] {
            let row = [2_047];
            let weights = [[weight; SCALED12_BATCH_TILE]];
            let kernel = Scaled12TileKernel::prepare(&weights);
            assert!(matches!(kernel, Scaled12TileKernel::Scalar));
            let mut scores = [0; SCALED12_BATCH_TILE];
            kernel.score(&row, &weights, &mut scores);
            assert_eq!(scores, [2_047 * weight; SCALED12_BATCH_TILE]);
        }
    }
}

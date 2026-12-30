//! Opt-in exact Scaled12 HIGH8/LOW4 storage and certified refinement.
//!
//! The first supported geometry is the measured D384: signed high bytes occupy
//! 48 words/row (21 rows/chunk), low nibbles 24 words (42 rows/chunk).
//! A distinct META magic and distinct key kinds reject packed-format opens.
//! Every mutation commits HIGH, LOW, LIVE and attributes in one Batch. No full
//! FWD copy or source float is retained. Packed Scaled12 remains the oracle.
use super::{Scaled8TileKernel, Scaled12, Scaled12Query, ScaledBatchError, ScaledError};
use haiiie_core::{
    BLOCK_WORDS, Batch, BlockMask, DocId, Error, Filter, KeySpace, Kind, RowHit, SetSnapshot,
    SetStore,
};
use std::{cmp::Reverse, collections::BinaryHeap};
mod cache;
mod search;
const D: usize = 384;
const HIGH_WORDS: usize = 48;
const LOW_WORDS: usize = 24;
const LOW_ROWS: u64 = 42;
const MAX_QUERIES: usize = 16;
const MAGIC: &[u8; 8] = b"haiip12\0";
const HEADER_BYTES: usize = 50;
type Heap = BinaryHeap<(Reverse<i64>, DocId)>;
fn invalid(s: &'static str) -> Error {
    Error::CorruptMeta(s)
}
fn add(heap: &mut Heap, id: DocId, score: i64, k: usize) {
    let hit = (Reverse(score), id);
    if heap.len() < k {
        heap.push(hit)
    } else if heap.peek().is_some_and(|worst| hit < *worst) {
        heap.pop();
        heap.push(hit);
    }
}
/// A named exact Scaled12 index with separately stored high bytes and low nibbles.
/// Currently accepts only 384-coordinate models. It never opens a packed index.
pub struct ProgressiveScaled12<S: SetStore> {
    store: S,
    keys: KeySpace,
    model: Scaled12,
}
impl<S: SetStore> ProgressiveScaled12<S> {
    /// Create a new namespace, refusing every occupied haiiie key kind.
    pub fn create(store: S, namespace: u8, model: Scaled12) -> Result<Self, ScaledBatchError> {
        Self::check_model(&model)?;
        let keys = KeySpace::new(namespace);
        let snap = store.snapshot()?;
        if snap.max(keys.meta())?.is_some() {
            return Err(Error::AlreadyExists(namespace).into());
        }
        for kind in [
            Kind::Meta,
            Kind::Live,
            Kind::Dim,
            Kind::ZPlane,
            Kind::Forward,
            Kind::Stat,
            Kind::ForwardHigh,
            Kind::ForwardLow,
            Kind::Attr,
            Kind::Compaction,
            Kind::Remap,
        ] {
            let (lo, hi) = keys.kind_range(kind);
            if let Some(key) = snap.key_range(lo, hi)?.first().copied() {
                return Err(Error::KeyspaceOccupied { namespace, key }.into());
            }
        }
        let index = Self { store, keys, model };
        let bytes = index.header();
        let mut batch = Batch::new();
        for (i, b) in bytes.iter().enumerate() {
            for bit in 0..8 {
                if b >> bit & 1 != 0 {
                    batch.insert(keys.meta(), (i * 8 + bit) as u64);
                }
            }
        }
        batch.insert(keys.meta(), (HEADER_BYTES * 8) as u64);
        index.store.write(&batch)?;
        Ok(index)
    }
    /// Open the same named format and require the identical canonical model.
    pub fn open(store: S, namespace: u8, model: Scaled12) -> Result<Self, ScaledBatchError> {
        Self::check_model(&model)?;
        let index = Self {
            store,
            keys: KeySpace::new(namespace),
            model,
        };
        let snap = index.store.snapshot()?;
        let ords = snap.load(index.keys.meta())?;
        if ords.last() != Some(&((HEADER_BYTES * 8) as u64)) {
            return Err(invalid("not a progressive Scaled12 index").into());
        }
        let mut bytes = [0_u8; HEADER_BYTES];
        for &o in &ords[..ords.len() - 1] {
            if o >= (HEADER_BYTES * 8) as u64 {
                return Err(invalid("invalid progressive metadata").into());
            }
            bytes[o as usize / 8] |= 1 << (o % 8);
        }
        if bytes != index.header() {
            return Err(ScaledBatchError::Model(ScaledError::IndexMismatch));
        }
        if snap.max(index.keys.forward())?.is_some() || snap.max(index.keys.compaction())?.is_some()
        {
            return Err(invalid("progressive namespace contains incompatible packed data").into());
        }
        Ok(index)
    }
    fn check_model(model: &Scaled12) -> Result<(), ScaledBatchError> {
        if model.dims() != D {
            Err(ScaledBatchError::Model(ScaledError::UnsupportedDimensions(
                model.dims(),
            )))
        } else {
            Ok(())
        }
    }
    fn header(&self) -> [u8; HEADER_BYTES] {
        let mut b = [0; HEADER_BYTES];
        b[..8].copy_from_slice(MAGIC);
        b[8..10].copy_from_slice(&1_u16.to_le_bytes());
        b[10..12].copy_from_slice(&(D as u16).to_le_bytes());
        b[12] = 8;
        b[13] = 4;
        b[14..16].copy_from_slice(&(HIGH_WORDS as u16).to_le_bytes());
        b[16..18].copy_from_slice(&(LOW_WORDS as u16).to_le_bytes());
        b[18..].copy_from_slice(&self.model.model_id());
        b
    }
    /// Model used for encoding and query preparation.
    pub fn model(&self) -> &Scaled12 {
        &self.model
    }
    /// Underlying transactional store (also used for checkpointing).
    pub fn store(&self) -> &S {
        &self.store
    }
    /// Reserved key namespace.
    pub fn keys(&self) -> KeySpace {
        self.keys
    }
    /// Number of live rows on a fresh snapshot.
    pub fn len(&self) -> haiiie_core::Result<u64> {
        self.store.snapshot()?.cardinality(self.keys.live())
    }
    /// Whether there are no live rows.
    pub fn is_empty(&self) -> haiiie_core::Result<bool> {
        Ok(self.len()? == 0)
    }
    /// Largest ID, matching the ordinary index's conservative STAT bound.
    pub const fn max_doc_id(&self) -> u64 {
        ((KeySpace::INDEX_MAX + 1) * 65536) - 1
    }
    /// Begin one atomic, ordered multi-representation write.
    pub fn writer(&self) -> ProgressiveWriter<'_, S> {
        ProgressiveWriter {
            index: self,
            batch: Batch::new(),
        }
    }
    /// Begin a certified exact batch query. Only expiry can retry a whole attempt.
    pub fn search<'a>(&'a self, queries: &'a [Scaled12Query]) -> ProgressiveSearch<'a, S> {
        ProgressiveSearch {
            index: self,
            queries,
            k: 10,
            threads: 1,
            filter: Filter::All,
            retries: 0,
            factor: 8,
            exhaustive: false,
        }
    }
}
/// Ordered atomic writes to both bands, liveness and attributes.
pub struct ProgressiveWriter<'a, S: SetStore> {
    index: &'a ProgressiveScaled12<S>,
    batch: Batch,
}
impl<S: SetStore> ProgressiveWriter<'_, S> {
    fn check_id(&self, id: DocId) -> haiiie_core::Result<()> {
        if id.0 > self.index.max_doc_id() {
            Err(Error::DocIdTooLarge {
                id: id.0,
                dims: (D * 12) as u32,
                max: self.index.max_doc_id(),
            })
        } else {
            Ok(())
        }
    }
    fn band(&mut self, id: DocId, key: u64, words: &[u64]) {
        let per = 1024 / words.len();
        let prefix = id.0 / per as u64;
        let slot = id.0 % per as u64;
        let mut clear = [0; BLOCK_WORDS];
        let mut set = [0; BLOCK_WORDS];
        let start = slot as usize * words.len();
        clear[start..start + words.len()].fill(u64::MAX);
        set[start..start + words.len()].copy_from_slice(words);
        if self.index.store.supports_chunk_patch() {
            self.batch.patch_words(key, prefix, &clear, &set);
        } else {
            let base = prefix * 65536 + start as u64 * 64;
            self.batch
                .remove_range(key, base, base + words.len() as u64 * 64 - 1);
            for (i, &word) in words.iter().enumerate() {
                let mut bits = word;
                while bits != 0 {
                    let b = bits.trailing_zeros();
                    self.batch.insert(key, base + i as u64 * 64 + u64::from(b));
                    bits &= bits - 1;
                }
            }
        }
    }
    /// Store a canonical 72-word packed Scaled12 code at a stable ID.
    pub fn put(&mut self, id: DocId, words: &[u64]) -> haiiie_core::Result<&mut Self> {
        self.check_id(id)?;
        if words.len() != D * 12 / 64 {
            return Err(Error::DimensionMismatch {
                want: (D * 12) as u32,
                got: (words.len() * 64) as u32,
            });
        }
        let mut high = [0; HIGH_WORDS];
        let mut low = [0; LOW_WORDS];
        for d in 0..D {
            let bit = d * 12;
            let mut v = words[bit / 64] >> (bit % 64);
            if bit % 64 > 52 {
                v |= words[bit / 64 + 1] << (64 - bit % 64);
            }
            let x = v & 4095;
            high[d / 8] |= (x >> 4) << (d % 8 * 8);
            low[d / 16] |= (x & 15) << (d % 16 * 4);
        }
        self.band(id, self.index.keys.forward_high(), &high);
        self.band(id, self.index.keys.forward_low(), &low);
        self.batch.insert(self.index.keys.live(), id.0);
        Ok(self)
    }
    /// Delete without renumbering. Stale attributes remain masked by LIVE.
    pub fn delete(&mut self, id: DocId) -> haiiie_core::Result<&mut Self> {
        self.check_id(id)?;
        self.band(id, self.index.keys.forward_high(), &[0; HIGH_WORDS]);
        self.band(id, self.index.keys.forward_low(), &[0; LOW_WORDS]);
        self.batch.remove(self.index.keys.live(), id.0);
        Ok(self)
    }
    /// Add a term in the same commit as the code.
    pub fn attr(&mut self, id: DocId, term: u32) -> haiiie_core::Result<&mut Self> {
        self.term(id, term, true)
    }
    /// Remove a term in the same commit as the code.
    pub fn unattr(&mut self, id: DocId, term: u32) -> haiiie_core::Result<&mut Self> {
        self.term(id, term, false)
    }
    fn term(&mut self, id: DocId, term: u32, set: bool) -> haiiie_core::Result<&mut Self> {
        self.check_id(id)?;
        if u64::from(term) > KeySpace::INDEX_MAX {
            return Err(Error::AttrTermTooLarge {
                term,
                max: KeySpace::INDEX_MAX as u32,
            });
        }
        if set {
            self.batch.insert(self.index.keys.attr(term), id.0);
        } else {
            self.batch.remove(self.index.keys.attr(term), id.0);
        }
        Ok(self)
    }
    /// Commit every staged operation as one store transaction.
    pub fn commit(self) -> haiiie_core::Result<u64> {
        self.index.store.write(&self.batch)
    }
}
/// Exact ordered hits, one pinned version, and retry/work counters.
pub struct ProgressiveHits {
    /// One result list per input query, descending score then ascending ID.
    pub hits: Vec<Vec<RowHit>>,
    /// The single pinned version supplying every returned row and filter.
    pub version: u64,
    /// Whole-attempt expiry restarts before this successful result.
    pub retries: usize,
    /// Work performed by the successful attempt only.
    pub stats: ProgressiveStats,
}
/// Work counters for the successful attempt; discarded attempts are excluded.
/// These are logical operations, not physical bytes or elapsed times.
#[derive(Default, Clone, Debug)]
pub struct ProgressiveStats {
    /// Admitted HIGH rows scored across tiles, counted once per row per tile.
    /// Excludes the complete fallback pass; not a per-query dot-product count.
    pub coarse_rows: u64,
    /// LOW prefix visits, including repeats between cache and full fallback.
    /// A visit can resolve an absent chunk and does not imply a physical read.
    pub low_prefixes: u64,
    /// Exact LOW dot products evaluated, summed over query lanes and tiles.
    pub fine_scores: u64,
    /// Queries resolved by a full scan, including explicitly forced full scans.
    pub fallback_queries: usize,
}
/// Certified refinement parameters. An insufficient frontier triggers a full scan.
pub struct ProgressiveSearch<'a, S: SetStore> {
    index: &'a ProgressiveScaled12<S>,
    queries: &'a [Scaled12Query],
    k: usize,
    threads: usize,
    filter: Filter,
    retries: usize,
    factor: usize,
    exhaustive: bool,
}
impl<S: SetStore> ProgressiveSearch<'_, S> {
    /// Force the complete exact split-row scan (the retained slow oracle).
    pub fn exhaustive(mut self) -> Self {
        self.exhaustive = true;
        self
    }
    /// Requested exact hit count per query.
    pub fn k(mut self, k: usize) -> Self {
        self.k = k;
        self
    }
    /// Coarse-scan workers, capped at the measured eight-worker policy.
    /// LOW gathering/refinement and the full fallback remain serial.
    pub fn threads(mut self, n: usize) -> Self {
        self.threads = n.clamp(1, 8);
        self
    }
    /// Full existing Boolean/term/ID filter algebra.
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = filter;
        self
    }
    /// Number of whole-query restarts permitted after snapshot expiry only.
    pub fn retries(mut self, n: usize) -> Self {
        self.retries = n;
        self
    }
    /// Retain at most k*factor coarse candidates per query. Any positive factor
    /// preserves exactness; the discarded witness forces fallback when needed.
    /// Default8 is the batch16/M800/top100 two-corpus measured starting point.
    pub fn frontier_factor(mut self, factor: usize) -> Self {
        self.factor = factor;
        self
    }
    /// Acquire a version, drain all failed workers, and retry only on expiry.
    pub fn execute(self) -> Result<ProgressiveHits, ScaledBatchError> {
        self.validate()?;
        let mut retries = 0;
        loop {
            let attempt = (|| {
                let snap = self.index.store.snapshot()?;
                let version = snap.version();
                self.run(&snap).map(|(hits, stats)| ProgressiveHits {
                    hits,
                    version,
                    retries,
                    stats,
                })
            })();
            match attempt {
                Ok(h) => return Ok(h),
                Err(ScaledBatchError::Store(e))
                    if e.is_snapshot_expired() && retries < self.retries =>
                {
                    retries += 1;
                }
                Err(e) => return Err(e),
            }
        }
    }
    /// Use the caller's exact pinned version; never retry onto a newer snapshot.
    pub fn execute_on_snapshot(self, snap: &S::Snap) -> Result<ProgressiveHits, ScaledBatchError> {
        self.validate()?;
        let (hits, stats) = self.run(snap)?;
        Ok(ProgressiveHits {
            hits,
            stats,
            version: snap.version(),
            retries: 0,
        })
    }
    fn validate(&self) -> Result<(), ScaledBatchError> {
        self.filter.validate()?;
        if self.factor == 0
            || self
                .k
                .checked_mul(self.factor)
                .and_then(|v| v.checked_add(2))
                .is_none()
        {
            return Err(invalid("invalid progressive frontier size").into());
        }
        if self
            .queries
            .iter()
            .any(|q| q.model_id != self.index.model.model_id() || q.code_bits != (D * 12) as u32)
        {
            return Err(ScaledBatchError::Model(ScaledError::IndexMismatch));
        }
        Ok(())
    }
    fn run(
        &self,
        snap: &impl SetSnapshot,
    ) -> Result<(Vec<Vec<RowHit>>, ProgressiveStats), ScaledBatchError> {
        search::run(self, snap).map_err(Into::into)
    }
}

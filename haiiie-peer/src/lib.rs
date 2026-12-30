//! Read and write haiiie indexes through yesnod's served channel.
//!
//! The peer never opens the database directory. Each snapshot owns one
//! `yesno_plugin::client` connection, including all of its lane cursors, so
//! every read in a query sees one version. The upstream client owns the socket
//! handshake, arena mapping, notices and fault classification. This adapter
//! keeps haiiie's exact block masks, bounded query retry and atomic write
//! policy. Flight can also commit native container batches, so residual chunk
//! patches stay packed across the process boundary.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use haiiie_core::slice::BlockMask;
use haiiie_core::store::{Batch, Lanes, Op, SetSnapshot, SetStore, Version};
use yesno_flight::client::Mutation;

mod control;
mod write;
use control::ControlWorker;
use haiiie_core::{Error, Result};
use write::WriteWorker;
use yesno_plugin::client::{Client, LaneCursor, Snapshot};
use yesno_plugin::ipc::{self, Lane, LaneKind, Write as PeerWrite, WriteOp};

fn invalid(message: impl Into<String>) -> Error {
    Error::Io(io::Error::new(io::ErrorKind::InvalidData, message.into()))
}

fn unavailable(message: impl Into<String>) -> Error {
    Error::Io(io::Error::new(io::ErrorKind::NotConnected, message.into()))
}

/// A store over yesnod's Unix socket, with optional Flight for large batches.
///
/// A new connection is opened per snapshot, because handles are scoped to a
/// connection and a parallel query must share one version rather than reopen
/// separate, potentially different snapshots for its workers.
#[derive(Clone, Debug)]
pub struct PeerStore {
    socket: PathBuf,
    socket_writer: Arc<Mutex<SocketWriter>>,
    writer: Option<Arc<WriteWorker>>,
    chunk_patch: Arc<OnceLock<bool>>,
    control: Option<Arc<ControlWorker>>,
    last_write: Arc<AtomicU64>,
}

impl PeerStore {
    /// The socket configured as `plugin.channel_socket` in yesnod.
    pub fn new(socket: impl AsRef<Path>) -> Self {
        Self {
            socket: socket.as_ref().to_path_buf(),
            socket_writer: Arc::new(Mutex::new(SocketWriter::default())),
            writer: None,
            chunk_patch: Arc::new(OnceLock::new()),
            control: None,
            last_write: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Attach yesnod's Flight endpoint for atomic batches above the channel's
    /// per-frame write limit.
    pub fn with_flight(self, endpoint: impl Into<String>) -> Result<Self> {
        self.with_flight_auth(endpoint, None)
    }

    /// Attach a Flight writer with an optional bearer-token file. The token is
    /// read before every batch so rotation needs no peer restart.
    pub fn with_flight_auth(
        mut self,
        endpoint: impl Into<String>,
        token_file: Option<PathBuf>,
    ) -> Result<Self> {
        self.writer = Some(Arc::new(WriteWorker::start(endpoint.into(), token_file)?));
        self.chunk_patch = Arc::new(OnceLock::new());
        Ok(self)
    }

    /// Attach yesnod's authorized control endpoint for durable checkpoints.
    /// The optional bearer-token file is read at each checkpoint, allowing
    /// token rotation without restarting the peer.
    pub fn with_control(
        mut self,
        endpoint: impl Into<String>,
        token_file: Option<PathBuf>,
    ) -> Result<Self> {
        self.control = Some(Arc::new(ControlWorker::start(endpoint.into(), token_file)?));
        Ok(self)
    }
}

#[derive(Default)]
struct SocketWriter {
    connection: Option<Client>,
    indeterminate: bool,
}

impl std::fmt::Debug for SocketWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SocketWriter")
            .field("connected", &self.connection.is_some())
            .field("indeterminate", &self.indeterminate)
            .finish()
    }
}

fn client_error(error: yesno_plugin::client::Error) -> Error {
    use yesno_plugin::client::Error as PeerError;
    match error {
        PeerError::SnapshotExpired { version } => Error::SnapshotExpired { version },
        PeerError::Unavailable { message } => unavailable(message),
        PeerError::WrongRole => Error::ReadOnlyReplica,
        PeerError::Stale => unavailable("yesnod channel is stale"),
        PeerError::Io(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
            unavailable(error.to_string())
        }
        PeerError::Io(error) => Error::Io(error),
        other => invalid(other.to_string()),
    }
}

fn from_client<T>(result: yesno_plugin::client::Result<T>) -> Result<T> {
    result.map_err(client_error)
}

impl SocketWriter {
    fn max_writes(&mut self, path: &Path) -> Result<usize> {
        if self.connection.is_none() {
            self.connection = Some(from_client(Client::connect(path, "haiiie-writer"))?);
        }
        Ok(self
            .connection
            .as_ref()
            .expect("connected above")
            .limits()
            .max_writes as usize)
    }

    fn apply(&mut self, path: &Path, writes: Vec<PeerWrite>) -> Result<Version> {
        if self.indeterminate {
            return Err(unavailable(
                "a prior channel commit outcome is indeterminate; reconcile before writing again",
            ));
        }
        self.max_writes(path)?;
        let answer = self
            .connection
            .as_ref()
            .expect("connected above")
            .apply(writes);
        match answer {
            Ok((version, _changed)) => Ok(version),
            Err(error) => {
                // The request may have committed before its reply was lost.
                // Replaying is unsafe if another writer interleaved a change.
                self.indeterminate = true;
                Err(client_error(error))
            }
        }
    }
}

struct Shared {
    // The snapshot must outlive every lane cursor, which holds this Shared.
    snapshot: Snapshot,
    client: Client,
    budget: Mutex<Budget>,
}

/// One version pinned by yesnod for the life of this channel connection.
#[derive(Clone)]
pub struct PeerSnapshot {
    shared: Arc<Shared>,
    reservation: Option<Arc<Reservation>>,
}

impl SetStore for PeerStore {
    type Snap = PeerSnapshot;

    fn snapshot(&self) -> Result<Self::Snap> {
        let client = from_client(Client::connect(&self.socket, "haiiie"))?;
        let snapshot = from_client(client.snapshot())?;
        tracing::debug!(version = snapshot.version(), "opened served snapshot");
        Ok(PeerSnapshot {
            shared: Arc::new(Shared {
                snapshot,
                client,
                budget: Mutex::new(Budget::default()),
            }),
            reservation: None,
        })
    }

    fn write(&self, batch: &Batch) -> Result<Version> {
        // Flight, when configured, handles the whole stream. Mixing transports
        // would let concurrent callers reorder commits across two writer locks.
        if let Some(writer) = &self.writer {
            let has_patch = batch
                .ops()
                .iter()
                .any(|op| matches!(op, Op::PatchChunk(..)));
            let packed = has_patch && self.supports_chunk_patch();
            let version = writer.apply_batch(batch, packed)?;
            self.last_write.fetch_max(version, Ordering::AcqRel);
            tracing::debug!(version, operations = batch.len(), "Flight batch committed");
            return Ok(version);
        }
        let mut socket_writer = self
            .socket_writer
            .lock()
            .map_err(|_| unavailable("channel writer lock was poisoned"))?;
        let max_writes = socket_writer.max_writes(&self.socket)?;
        let mutations = write::point_mutations(batch)?;
        let writes = mutations
            .into_iter()
            .map(|mutation| match mutation {
                Mutation::Insert { key, ordinal } => Ok(PeerWrite {
                    key,
                    lo: ordinal,
                    hi: ordinal,
                    op: WriteOp::Insert,
                }),
                Mutation::Remove { key, ordinal } => Ok(PeerWrite {
                    key,
                    lo: ordinal,
                    hi: ordinal,
                    op: WriteOp::Remove,
                }),
                Mutation::RemoveRange { key, lo, hi } => Ok(PeerWrite {
                    key,
                    lo,
                    hi,
                    op: WriteOp::RemoveRange,
                }),
                Mutation::DeleteKey { key } => Ok(PeerWrite {
                    key,
                    lo: 0,
                    hi: 0,
                    op: WriteOp::DeleteKey,
                }),
                Mutation::InsertRange { .. } => {
                    Err(invalid("haiiie peer does not emit insert-range mutations"))
                }
            })
            .collect::<Result<Vec<_>>>()?;
        if writes.len() > max_writes {
            return Err(Error::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "atomic batch expands to {} operations, above the server-advertised channel limit of {}; configure Flight for larger batches",
                    writes.len(),
                    max_writes
                ),
            )));
        }
        let version = socket_writer.apply(&self.socket, writes)?;
        self.last_write.fetch_max(version, Ordering::AcqRel);
        tracing::debug!(version, operations = batch.len(), "channel batch committed");
        Ok(version)
    }

    fn max_atomic_ops(&self) -> usize {
        if self.writer.is_some() {
            yesno_flight::MAX_TRANSACTION_ROWS as usize
        } else {
            // The trait cannot report a connection error. On an unavailable
            // socket, preserve the protocol ceiling so the eventual write()
            // reports the connection failure rather than misdiagnosing a
            // complete document as too wide. A connected server's lower
            // advertised limit is still enforced before sending any batch.
            self.socket_writer
                .lock()
                .ok()
                .and_then(|mut writer| writer.max_writes(&self.socket).ok())
                .unwrap_or(ipc::MAX_WRITES)
        }
    }

    fn flush(&self) -> Result<()> {
        let target = self.last_write.load(Ordering::Acquire);
        let watermark = self
            .control
            .as_ref()
            .ok_or_else(|| {
                Error::Io(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "yesnod checkpoint control is not configured for this peer",
                ))
            })?
            .checkpoint()?;
        if watermark < target {
            return Err(Error::Io(io::Error::other(format!(
                "yesnod checkpoint watermark {watermark} is behind this peer's last acknowledged commit {target}"
            ))));
        }
        Ok(())
    }

    fn supports_chunk_patch(&self) -> bool {
        *self.chunk_patch.get_or_init(|| {
            self.writer
                .as_ref()
                .is_some_and(|writer| writer.supports_container_put())
        })
    }
}

impl PeerSnapshot {
    fn load_page(&self, key: u64, after: Option<u64>) -> Result<(Vec<u64>, bool)> {
        from_client(self.shared.snapshot.load(key, after, ipc::MAX_PAGE as u32))
    }
}

impl SetSnapshot for PeerSnapshot {
    fn version(&self) -> Version {
        self.shared.snapshot.version()
    }

    fn load(&self, key: u64) -> Result<Vec<u64>> {
        let mut all = Vec::new();
        let mut after = None;
        loop {
            let (page, more) = self.load_page(key, after)?;
            if page.windows(2).any(|w| w[0] >= w[1])
                || page
                    .first()
                    .is_some_and(|&first| after.is_some_and(|a| first <= a))
                || (more && page.is_empty())
            {
                return Err(invalid("yesnod load pages did not advance in order"));
            }
            after = page.last().copied();
            all.extend(page);
            if !more {
                return Ok(all);
            }
        }
    }

    fn key_range(&self, lo: u64, hi: u64) -> Result<Vec<u64>> {
        let mut all = Vec::new();
        let mut next = lo;
        while next < hi {
            // Both SetSnapshot and the channel frame use [lo, hi). The
            // upstream client's method comment currently says otherwise.
            let (values, more) = from_client(self.shared.snapshot.key_range(
                next,
                hi,
                ipc::MAX_PAGE as u32,
            ))?;
            if values.windows(2).any(|w| w[0] >= w[1])
                || values.first().is_some_and(|&first| first < next)
                || values.last().is_some_and(|&last| last >= hi)
                || (more && values.is_empty())
            {
                return Err(invalid("yesnod key pages did not advance in range"));
            }
            next = match values.last().copied() {
                Some(last) => last + 1, // last < hi <= u64::MAX, so no overflow.
                None => hi,
            };
            all.extend(values);
            if !more {
                break;
            }
        }
        Ok(all)
    }

    fn cardinality(&self, key: u64) -> Result<u64> {
        from_client(self.shared.snapshot.cardinality(key))
    }

    fn contains(&self, key: u64, ordinal: u64) -> Result<bool> {
        from_client(self.shared.snapshot.contains(key, ordinal))
    }

    fn max(&self, key: u64) -> Result<Option<u64>> {
        from_client(self.shared.snapshot.max(key))
    }

    fn load_block(&self, key: u64, block: u64, out: &mut BlockMask) -> Result<bool> {
        out.fill(0);
        let base = block
            .checked_mul(65_536)
            .ok_or_else(|| invalid("block address exceeds the ordinal space"))?;
        let end = base.checked_add(65_536);
        let mut after = base.checked_sub(1);
        let mut any = false;
        loop {
            let (page, more) = self.load_page(key, after)?;
            let mut past = false;
            for ordinal in page.iter().copied() {
                if end.is_some_and(|end| ordinal >= end) {
                    past = true;
                    break;
                }
                if ordinal < base || after.is_some_and(|a| ordinal <= a) {
                    return Err(invalid("yesnod block page moved backwards"));
                }
                let bit = (ordinal - base) as usize;
                out[bit / 64] |= 1u64 << (bit % 64);
                any = true;
            }
            if past || !more {
                return Ok(any);
            }
            after = page.last().copied();
            if after.is_none() {
                return Err(invalid("yesnod empty block page claims more data"));
            }
        }
    }

    fn lane_capacity(&self) -> Option<usize> {
        Some(self.shared.client.limits().max_handles as usize)
    }
    fn reserve_lanes(&self, keys: &[u64], handles: usize) -> Result<Option<Box<dyn SetSnapshot>>> {
        if handles == 0 || self.reservation.is_some() {
            return Ok(None);
        }
        let mut b = self
            .shared
            .budget
            .lock()
            .map_err(|_| unavailable("peer budget poisoned"))?;
        let cap = self.shared.client.limits().max_handles as usize;
        if handles > cap.saturating_sub(b.reserved + b.optional) {
            return Ok(None);
        }
        b.reserved += handles;
        let reservation = Arc::new(Reservation {
            shared: self.shared.clone(),
            keys: keys.to_vec(),
            limit: handles,
            used: std::sync::atomic::AtomicUsize::new(0),
        });
        Ok(Some(Box::new(Self {
            shared: self.shared.clone(),
            reservation: Some(reservation),
        })))
    }
    fn supports_bounded_lanes(&self) -> bool {
        true
    }
    fn open_lanes(&self, keys: &[u64]) -> Result<Option<Box<dyn Lanes>>> {
        self.open_lanes_prefix_range(keys, 0, 1 << 48)
    }
    fn open_lanes_prefix_range(
        &self,
        keys: &[u64],
        lo: u64,
        hi: u64,
    ) -> Result<Option<Box<dyn Lanes>>> {
        let Some((groups, ticket, max_lanes)) = self.acquire(keys, lo, hi)? else {
            return Ok(None);
        };
        Ok(Some(Box::new(CompositeLanes {
            groups,
            max_lanes,
            _ticket: ticket,
        })))
    }
    fn open_prefix_batches(
        &self,
        keys: &[u64],
        lo: u64,
        hi: u64,
    ) -> Result<Option<Box<dyn haiiie_core::store::PrefixBatches>>> {
        let Some((groups, ticket, max_lanes)) = self.acquire(keys, lo, hi)? else {
            return Ok(None);
        };
        Ok(Some(Box::new(PeerTargets {
            groups,
            max_lanes,
            _ticket: ticket,
            prepared: [0; 64],
            len: 0,
            last: None,
        })))
    }
}
#[derive(Default)]
struct Budget {
    active: usize,
    optional: usize,
    reserved: usize,
}
struct Reservation {
    shared: Arc<Shared>,
    keys: Vec<u64>,
    limit: usize,
    used: std::sync::atomic::AtomicUsize,
}
impl Drop for Reservation {
    fn drop(&mut self) {
        debug_assert_eq!(self.used.load(Ordering::Relaxed), 0);
        if let Ok(mut b) = self.shared.budget.lock() {
            b.reserved -= self.limit;
        }
    }
}
struct Ticket {
    shared: Arc<Shared>,
    reservation: Option<Arc<Reservation>>,
    count: usize,
}
impl Drop for Ticket {
    fn drop(&mut self) {
        if let Ok(mut b) = self.shared.budget.lock() {
            b.active -= self.count;
            if let Some(r) = &self.reservation {
                r.used.fetch_sub(self.count, Ordering::Relaxed);
            } else {
                b.optional -= self.count;
            }
        }
    }
}
impl PeerSnapshot {
    fn acquire(
        &self,
        keys: &[u64],
        lo: u64,
        hi: u64,
    ) -> Result<Option<(Vec<PeerLanes>, Ticket, usize)>> {
        if lo > hi || hi > 1 << 48 {
            return Err(invalid("invalid prefix bounds"));
        }
        let limits = self.shared.client.limits();
        let width = limits.max_lanes as usize;
        let count = keys.len().div_ceil(width);
        if count == 0 {
            return Ok(None);
        }
        let mandatory = self
            .reservation
            .as_ref()
            .filter(|r| keys.iter().all(|k| r.keys.contains(k)));
        let mut b = self
            .shared
            .budget
            .lock()
            .map_err(|_| unavailable("peer budget poisoned"))?;
        if let Some(r) = mandatory {
            let used = r.used.load(Ordering::Relaxed);
            if count > r.limit.saturating_sub(used) {
                return Err(invalid("mandatory lane reservation exceeded"));
            }
            r.used.fetch_add(count, Ordering::Relaxed);
        } else {
            if count > (limits.max_handles as usize).saturating_sub(b.reserved + b.optional) {
                return Ok(None);
            }
            b.optional += count;
        }
        b.active += count;
        drop(b);
        // Ticket is declared before groups: rollback drops server cursors first.
        let ticket = Ticket {
            shared: self.shared.clone(),
            reservation: mandatory.cloned(),
            count,
        };
        let mut groups = Vec::with_capacity(count);
        for group in keys.chunks(width) {
            let cursor = from_client(self.shared.snapshot.lanes_in_prefix_range(
                group.to_vec(),
                lo,
                hi,
            ))?;
            groups.push(PeerLanes {
                shared: self.shared.clone(),
                keys: group.to_vec(),
                range: (lo, hi),
                last_requested: None,
                cursor: Some(cursor),
                exhausted: false,
            });
        }
        Ok(Some((groups, ticket, width)))
    }
}
struct CompositeLanes {
    groups: Vec<PeerLanes>,
    max_lanes: usize,
    _ticket: Ticket,
}
impl Lanes for CompositeLanes {
    fn read(&mut self, lane: usize, block: u64, out: &mut BlockMask) -> Result<bool> {
        let mut any = false;
        self.with_block(lane, block, &mut |mask| {
            *out = *mask;
            any = mask.iter().any(|&w| w != 0);
        })?;
        Ok(any)
    }
    fn with_block(
        &mut self,
        lane: usize,
        block: u64,
        visit: &mut dyn FnMut(&BlockMask),
    ) -> Result<()> {
        self.groups
            .get_mut(lane / self.max_lanes)
            .ok_or_else(|| invalid("lane index out of bounds"))?
            .with_block(lane % self.max_lanes, block, visit)
    }
}
struct PeerLanes {
    shared: Arc<Shared>,
    keys: Vec<u64>,
    range: (u64, u64),
    last_requested: Option<u64>,
    cursor: Option<LaneCursor>,
    exhausted: bool,
}
impl Drop for PeerLanes {
    fn drop(&mut self) {
        drop(self.cursor.take());
    }
}
impl PeerLanes {
    fn with_block(
        &mut self,
        lane: usize,
        block: u64,
        visit: &mut dyn FnMut(&BlockMask),
    ) -> Result<()> {
        if lane >= self.keys.len() || block < self.range.0 || block >= self.range.1 {
            return Err(invalid("lane or prefix outside cursor"));
        }
        if self.last_requested.is_some_and(|p| block < p) {
            drop(self.cursor.take());
            self.cursor = Some(from_client(self.shared.snapshot.lanes_in_prefix_range(
                self.keys.clone(),
                self.range.0,
                self.range.1,
            ))?);
            self.exhausted = false;
        }
        self.last_requested = Some(block);
        if !self.exhausted {
            let cursor = self.cursor.as_mut().expect("cursor owned until drop");
            while cursor.prefix().is_none_or(|p| p < block) {
                if !from_client(cursor.advance())? {
                    self.exhausted = true;
                    break;
                }
            }
            if !self.exhausted && cursor.prefix() == Some(block) {
                return visit_lane(cursor, lane, visit);
            }
        }
        visit(&[0; 1024]);
        Ok(())
    }
}
// Arena bytes remain borrowed only for this callback. Inline follows the same
// checked decoder; this does not retain any pointer across an SDK operation.
fn visit_lane(cursor: &LaneCursor, lane: usize, visit: &mut dyn FnMut(&BlockMask)) -> Result<()> {
    let (descriptor, bytes) = from_client(cursor.lane(lane))?;
    if descriptor.kind == LaneKind::Bitmap
        && cfg!(target_endian = "little")
        && descriptor.count == 1024
        && let Ok(words) = bytemuck::try_cast_slice::<u8, u64>(bytes)
        && let Ok(mask) = <&BlockMask>::try_from(words)
    {
        visit(mask);
        return Ok(());
    }
    let mut mask = [0; 1024];
    decode_lane(descriptor, bytes, &mut mask)?;
    visit(&mask);
    Ok(())
}
struct PeerTargets {
    groups: Vec<PeerLanes>,
    max_lanes: usize,
    _ticket: Ticket,
    prepared: [u64; 64],
    len: usize,
    last: Option<u64>,
}
impl haiiie_core::store::PrefixBatches for PeerTargets {
    fn prefix_batch_limit(&self) -> usize {
        (self.groups[0].shared.client.limits().max_blocks as usize).min(64)
    }
    fn prepare_prefix_batch(&mut self, p: &[u64]) -> Result<()> {
        if p.is_empty()
            || p.len() > self.prefix_batch_limit()
            || p.windows(2).any(|w| w[0] >= w[1])
            || self.last.is_some_and(|last| p[0] <= last)
            || p.iter()
                .any(|&x| x < self.groups[0].range.0 || x >= self.groups[0].range.1)
        {
            return Err(invalid("invalid prefix batch"));
        }
        for g in &mut self.groups {
            let n = from_client(g.cursor.as_mut().unwrap().seek_many(p))?;
            if n != p.len() {
                return Err(invalid("prefix count mismatch"));
            }
        }
        self.prepared[..p.len()].copy_from_slice(p);
        self.len = p.len();
        self.last = p.last().copied();
        Ok(())
    }
    fn with_prefix_block(
        &mut self,
        lane: usize,
        p: u64,
        visit: &mut dyn FnMut(&BlockMask),
    ) -> Result<()> {
        if self.prepared[..self.len].binary_search(&p).is_err() {
            return Err(invalid("prefix not prepared"));
        }
        let group = self
            .groups
            .get_mut(lane / self.max_lanes)
            .ok_or_else(|| invalid("lane out of bounds"))?;
        let c = group.cursor.as_mut().unwrap();
        while c.prefix().is_some_and(|x| x < p) {
            if !from_client(c.advance())? {
                return Err(invalid("target batch ended early"));
            }
        }
        if c.prefix() != Some(p) {
            return Err(invalid("target read moved backward"));
        }
        visit_lane(c, lane % self.max_lanes, visit)
    }
}

fn decode_lane(lane: Lane, bytes: &[u8], out: &mut BlockMask) -> Result<bool> {
    match lane.kind {
        LaneKind::Absent => Ok(false),
        LaneKind::Bitmap => {
            if lane.count != 1024 || bytes.len() != 8192 {
                return Err(invalid("yesnod bitmap lane has the wrong width"));
            }
            for (word, chunk) in out.iter_mut().zip(bytes.as_chunks::<8>().0) {
                *word = u64::from_le_bytes(*chunk);
            }
            Ok(out.iter().any(|&w| w != 0))
        }
        LaneKind::Array => {
            for pair in bytes.as_chunks::<2>().0 {
                let bit = u16::from_le_bytes([pair[0], pair[1]]) as usize;
                out[bit / 64] |= 1u64 << (bit % 64);
            }
            Ok(lane.count != 0)
        }
        LaneKind::Run => {
            for quad in bytes.as_chunks::<4>().0 {
                let lo = u16::from_le_bytes([quad[0], quad[1]]) as usize;
                let hi = u16::from_le_bytes([quad[2], quad[3]]) as usize;
                if lo > hi {
                    return Err(invalid("yesnod run lane has a reversed interval"));
                }
                fill_range(out, lo, hi);
            }
            Ok(lane.count != 0)
        }
    }
}

// Expand inclusive run intervals by whole words. LIVE commonly stores a
// single 65,536-bit run; setting every bit separately would spend 65,536
// iterations per block where the embedded adapter spends about 1,024 writes.
fn fill_range(out: &mut BlockMask, lo: usize, hi: usize) {
    let (first, last) = (lo >> 6, hi >> 6);
    let head = u64::MAX << (lo & 63);
    let tail = u64::MAX >> (63 - (hi & 63));
    if first == last {
        out[first] |= head & tail;
    } else {
        out[first] |= head;
        out[first + 1..last].fill(u64::MAX);
        out[last] |= tail;
    }
}

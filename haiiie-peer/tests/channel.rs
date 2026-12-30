//! The socket boundary is exercised with the same host Session yesnod serves.
//! A live embedded handle supplies the oracle; neither path opens a second Db.

use std::io::Write;
use std::net::{Shutdown, TcpListener};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

use haiiie_core::slice::zero_mask;
use haiiie_core::store::{Batch, SetSnapshot, SetStore};
use haiiie_core::{CodeRef, DocId, Index, KeySpace, Metric, PathHint, YesnoStore};
use haiiie_peer::PeerStore;
use proptest::prelude::*;
use yesno_core::{ChunkStream, Container, Db};
use yesno_plugin::abi::Role;
use yesno_plugin::channel::{Arena, Limits, Session, send_fd, serve_blocking};
use yesno_plugin::ipc::Frame;
use yesno_plugin::{DbSlot, Host};

struct Server {
    socket: std::path::PathBuf,
    stop: Arc<AtomicBool>,
    notify_sockets: Arc<Mutex<Vec<UnixStream>>>,
    join: Option<thread::JoinHandle<()>>,
}

struct FlightServer {
    endpoint: String,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    join: Option<thread::JoinHandle<()>>,
}

impl FlightServer {
    fn start(db: Db) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let (shutdown, stopped) = tokio::sync::oneshot::channel();
        let join = thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                let incoming = tokio_stream::wrappers::TcpListenerStream::new(listener);
                tonic::transport::Server::builder()
                    .add_service(
                        arrow_flight::flight_service_server::FlightServiceServer::new(
                            yesno_flight::YesnoFlightService::new(Arc::new(db)),
                        ),
                    )
                    .serve_with_incoming_shutdown(incoming, async {
                        let _ = stopped.await;
                    })
                    .await
                    .unwrap();
            });
        });
        let server = FlightServer {
            endpoint: format!("http://{addr}"),
            shutdown: Some(shutdown),
            join: Some(join),
        };
        for _ in 0..100 {
            if std::net::TcpStream::connect(addr).is_ok() {
                return server;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("Flight test server did not start");
    }
}

impl Drop for FlightServer {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(join) = self.join.take() {
            join.join().unwrap();
        }
    }
}

impl Server {
    fn start(dir: &tempfile::TempDir, db: Db, inline: bool) -> Self {
        Self::start_with_max_writes(dir, db, inline, yesno_plugin::ipc::MAX_WRITES)
    }

    fn start_with_max_writes(
        dir: &tempfile::TempDir,
        db: Db,
        inline: bool,
        max_writes: usize,
    ) -> Self {
        let socket = dir
            .path()
            .join(if inline { "inline.sock" } else { "arena.sock" });
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let notify_sockets = Arc::new(Mutex::new(Vec::new()));
        let writers = notify_sockets.clone();
        let slot: DbSlot = Arc::new(RwLock::new(Some(Arc::new(db))));
        let host = Host::new(slot, 1, Role::Leader);
        let join = thread::spawn(move || {
            let mut peers = Vec::new();
            while !stopped.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        writers.lock().unwrap().push(stream.try_clone().unwrap());
                        let host = host.clone();
                        peers.push(thread::spawn(move || {
                            let limits = Limits {
                                max_handles: 4,
                                max_lanes: 1024,
                                max_blocks: 16,
                                max_writes,
                                ..Limits::default()
                            };
                            let mut session = if inline {
                                Session::new_inline(host, limits)
                            } else {
                                let arena = Arena::new(limits.arena_bytes()).unwrap();
                                send_fd(&stream, arena.as_fd()).unwrap();
                                Session::new(host, arena, limits)
                            };
                            if let Err(error) = serve_blocking(&mut session, stream) {
                                // An invalidation may make the peer close before
                                // reading the reply to its already-sent request.
                                assert!(
                                    matches!(
                                        error.kind(),
                                        std::io::ErrorKind::ConnectionReset
                                            | std::io::ErrorKind::BrokenPipe
                                    ),
                                    "unexpected serving error: {error}"
                                );
                            }
                        }));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(e) => panic!("accept: {e}"),
                }
            }
            for peer in peers {
                peer.join().unwrap();
            }
        });
        Self {
            socket,
            stop,
            notify_sockets,
            join: Some(join),
        }
    }

    fn disconnect(&self) {
        for socket in self.notify_sockets.lock().unwrap().iter() {
            socket.shutdown(Shutdown::Both).unwrap();
        }
    }

    fn notify(&self, frame: Frame) {
        let encoded = frame.encode().unwrap();
        for socket in self.notify_sockets.lock().unwrap().iter_mut() {
            socket.write_all(&encoded).unwrap();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.join.take().unwrap().join().unwrap();
    }
}

fn fill(db: &Db) {
    let mut batch = db.batch();
    for ordinal in [1, 7, 100, 5000, 65_535, 65_536 + 9] {
        batch.insert(10, ordinal);
    }
    for ordinal in 1000..6000 {
        batch.insert(20, ordinal);
    }
    for ordinal in (0..15_000).step_by(3) {
        batch.insert(30, ordinal);
    }
    batch.commit().unwrap();
}

#[test]
fn socket_apply_commits_atomically_and_reads_its_version() {
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        let server = Server::start(&dir, db.clone(), inline);
        let peer = PeerStore::new(&server.socket);
        let mut batch = Batch::new();
        batch.insert(10, 1000).insert(10, 6000).insert(20, 7);
        let version = peer.write(&batch).unwrap();
        assert_eq!(peer.snapshot().unwrap().version(), version);
        assert_eq!(
            db.snapshot()
                .unwrap()
                .load(10)
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            vec![1000, 6000]
        );
        let mut replace = Batch::new();
        replace
            .delete_key(10)
            .insert(10, 42)
            .remove_range(20, 0, 10);
        let next = peer.write(&replace).unwrap();
        assert!(next > version);
        let snap = peer.snapshot().unwrap();
        assert_eq!(snap.load(10).unwrap(), vec![42]);
        assert!(snap.load(20).unwrap().is_empty());
        drop(snap);
        drop(peer);
        drop(server);
    }
}

#[test]
fn flight_container_apply_commits_a_packed_residual_batch_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("db");
    let db = Db::open(&db_path).unwrap();
    let socket = Server::start(&dir, db.clone(), false);
    let flight = FlightServer::start(db.clone());
    let peer = PeerStore::new(&socket.socket)
        .with_flight(&flight.endpoint)
        .unwrap();
    assert!(peer.supports_chunk_patch());

    let prefix = 3u64;
    let base = prefix * 65_536;
    let forward = 0x7700_0000_0000_0001;
    let live = 0x7700_0000_0000_0002;
    let attr = 0x7700_0000_0000_0003;
    let set = Container::from_sorted(&[2, 4]);
    let mut batch = Batch::new();
    batch.patch_chunk(forward, prefix, Container::new_array(), set);
    batch.insert(forward, base + 5);
    batch.insert(live, base + 2).insert(live, base + 5);
    batch.insert(attr, base + 5);
    let version = peer.write(&batch).unwrap();
    assert!(version > 0);
    assert_eq!(peer.snapshot().unwrap().version(), version);
    let mut patch = Batch::new();
    patch.patch_chunk(
        forward,
        prefix,
        Container::from_sorted(&[2]),
        Container::from_sorted(&[7]),
    );
    let patched_version = peer.write(&patch).unwrap();
    assert!(patched_version > version);

    let index = Index::create_with_model_id(peer.clone(), 4, 512, [0x5a; 32]).unwrap();
    let index_keys = index.keys();
    let mut rows = Vec::with_capacity(128);
    let mut expected_forward = Vec::with_capacity(128);
    for id in 0..128u64 {
        let mut code = [0u64; 8];
        let bit = (id as u32 * 13) % 512;
        code[(bit / 64) as usize] = 1u64 << (bit % 64);
        expected_forward.push(id * 512 + u64::from(bit));
        rows.push((DocId(id), code));
    }
    let mut writer = index.writer();
    assert!(writer.try_put_residual_tile(&rows).unwrap());
    writer.commit().unwrap();
    drop(index);
    db.checkpoint().unwrap();

    drop(peer);
    drop(flight);
    drop(socket);
    drop(db);

    let reopened = Db::open(&db_path).unwrap();
    let snap = reopened.snapshot().unwrap();
    assert_eq!(
        snap.load(forward).unwrap().iter().collect::<Vec<_>>(),
        vec![base + 4, base + 5, base + 7]
    );
    assert_eq!(
        snap.load(live).unwrap().iter().collect::<Vec<_>>(),
        vec![base + 2, base + 5]
    );
    assert_eq!(
        snap.load(attr).unwrap().iter().collect::<Vec<_>>(),
        vec![base + 5]
    );
    assert_eq!(
        snap.load(index_keys.forward())
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        expected_forward
    );
    assert_eq!(
        snap.load(index_keys.live())
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        (0..128u64).collect::<Vec<_>>()
    );
}

#[test]
fn a_peer_creates_and_updates_an_index_over_the_socket() {
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        let server = Server::start(&dir, db.clone(), inline);
        let store = PeerStore::new(&server.socket);
        let index = Index::create(store.clone(), 7, 64).unwrap();
        let mut writer = index.writer();
        writer.put(DocId(9), CodeRef::Dense(&[0x55aa])).unwrap();
        writer.commit().unwrap();
        let reopened = Index::open(store.clone(), 7).unwrap();
        let hits = reopened
            .search()
            .code(CodeRef::Dense(&[0x55aa]))
            .metric(Metric::Hamming)
            .k(1)
            .execute()
            .unwrap()
            .hits;
        assert_eq!(hits[0].id, DocId(9));
        drop(reopened);
        drop(index);
        drop(store);
        drop(server);
    }
}

#[test]
fn socket_batch_obeys_the_advertised_limit_before_any_write() {
    for inline in [false, true] {
        for configured_cap in [yesno_plugin::ipc::MAX_WRITES, 127] {
            let dir = tempfile::tempdir().unwrap();
            let db = Db::open(dir.path().join("db")).unwrap();
            let server = Server::start_with_max_writes(&dir, db.clone(), inline, configured_cap);
            let peer = PeerStore::new(&server.socket);
            let mut batch = Batch::new();
            let cap = peer.max_atomic_ops();
            assert_eq!(cap, configured_cap);
            for ordinal in 0..cap as u64 {
                batch.insert(10, ordinal);
            }
            peer.write(&batch).unwrap();
            assert_eq!(db.snapshot().unwrap().cardinality(10).unwrap(), cap as u64);
            batch.insert(10, cap as u64);
            assert!(peer.write(&batch).is_err());
            assert_eq!(db.snapshot().unwrap().cardinality(10).unwrap(), cap as u64);
            drop(peer);
            drop(server);
        }
    }
}

#[test]
fn socket_snapshot_matches_embedded_for_all_container_shapes() {
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        fill(&db);
        let server = Server::start(&dir, db.clone(), inline);
        let peer = PeerStore::new(&server.socket);
        let remote = peer.snapshot().unwrap();
        let local = db.snapshot().unwrap();
        assert_eq!(remote.version(), local.version());
        assert_eq!(remote.key_range(1, 40).unwrap(), vec![10, 20, 30]);
        assert_eq!(remote.key_range(30, 31).unwrap(), vec![30]);
        for key in [10, 20, 30, 40] {
            assert_eq!(
                remote.cardinality(key).unwrap(),
                local.cardinality(key).unwrap()
            );
            assert_eq!(remote.max(key).unwrap(), local.max(key).unwrap());
            assert_eq!(
                remote.load(key).unwrap(),
                local.load(key).unwrap().iter().collect::<Vec<_>>()
            );
            for ordinal in [0, 7, 3000, 65_536 + 9] {
                assert_eq!(
                    remote.contains(key, ordinal).unwrap(),
                    local.contains(key, ordinal).unwrap()
                );
            }
            for block in [0, 1, 2] {
                let mut actual = zero_mask();
                let mut expected = zero_mask();
                remote.load_block(key, block, &mut actual).unwrap();
                let base = block * 65_536;
                for ordinal in local.load(key).unwrap().iter() {
                    if ordinal >= base && ordinal < base + 65_536 {
                        let bit = (ordinal - base) as usize;
                        expected[bit / 64] |= 1u64 << (bit % 64);
                    }
                }
                assert_eq!(
                    actual, expected,
                    "key {key}, block {block}, inline {inline}"
                );
            }
        }
        let mut lanes = remote.open_lanes(&[10, 20, 30, 40]).unwrap().unwrap();
        for block in [0, 1, 0, 2] {
            for (lane, key) in [10, 20, 30, 40].into_iter().enumerate() {
                let mut actual = zero_mask();
                let mut expected = zero_mask();
                lanes.read(lane, block, &mut actual).unwrap();
                remote.load_block(key, block, &mut expected).unwrap();
                assert_eq!(
                    actual, expected,
                    "lane {lane}, block {block}, inline {inline}"
                );
            }
        }
        drop(lanes);
        drop(remote);
        drop(server);
    }
}

#[test]
fn persisted_nonzero_start_run_lanes_match_their_ordinals() {
    // Both old failure shapes matter: the first decoded as a shorter but
    // well-formed interval, while the second decoded as a reversed interval.
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        let mut batch = db.batch();
        batch.insert_range(11, 1000, 6000);
        batch.insert_range(12, 60_000, 65_535);
        batch.commit().unwrap();
        db.checkpoint().unwrap();

        let local = db.snapshot().unwrap();
        for key in [11, 12] {
            let (_, chunk) = local
                .key_stream(key)
                .unwrap()
                .next_chunk()
                .unwrap()
                .expect("persisted chunk");
            assert_eq!(chunk.kind(), yesno_core::ContainerKind::Run);
        }

        let server = Server::start(&dir, db, inline);
        let remote = PeerStore::new(&server.socket).snapshot().unwrap();
        let mut lanes = remote.open_lanes(&[11, 12]).unwrap().unwrap();
        for (lane, key, lo, hi) in [(0, 11, 1000usize, 6000usize), (1, 12, 60_000, 65_535)] {
            let mut expected = zero_mask();
            for ordinal in lo..=hi {
                expected[ordinal / 64] |= 1u64 << (ordinal % 64);
            }
            let mut actual = zero_mask();
            lanes.read(lane, 0, &mut actual).unwrap();
            assert_eq!(actual, expected, "key {key}, inline {inline}");

            let mut loaded = zero_mask();
            remote.load_block(key, 0, &mut loaded).unwrap();
            assert_eq!(
                actual, loaded,
                "lane versus load_block, key {key}, inline {inline}"
            );
        }
        drop(lanes);
        drop(remote);
        drop(server);
    }
}

#[test]
fn a_short_lane_batch_ends_the_walk_without_another_request() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(dir.path().join("db")).unwrap();
    let mut batch = db.batch();
    for block in 0..17 {
        batch.insert(99, block * 65_536);
    }
    batch.commit().unwrap();

    let server = Server::start(&dir, db, false);
    let snapshot = PeerStore::new(&server.socket).snapshot().unwrap();
    let mut lanes = snapshot.open_lanes(&[99]).unwrap().unwrap();
    let mut mask = zero_mask();
    assert!(lanes.read(0, 0, &mut mask).unwrap());
    assert_eq!(mask[0], 1);
    assert!(lanes.read(0, 16, &mut mask).unwrap());
    assert_eq!(mask[0], 1);

    // The first reply filled all sixteen slots; the second held one block.
    // Closing the socket makes any unnecessary end probe fail visibly.
    server.disconnect();
    assert!(!lanes.read(0, 17, &mut mask).unwrap());
    drop(lanes);
    drop(snapshot);
    drop(server);
}

#[test]
fn lifecycle_and_eviction_notifications_invalidate_the_pinned_snapshot() {
    for frame in [
        Frame::GenerationChanged { old: 1, new: 2 },
        Frame::Available { generation: 2 },
        Frame::Fault {
            status: yesno_plugin::abi::Status::SnapshotTooOld as u32,
            message: "evicted".into(),
        },
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        fill(&db);
        let server = Server::start(&dir, db, false);
        let peer = PeerStore::new(&server.socket);
        let snapshot = peer.snapshot().unwrap();
        let old_version = snapshot.version();
        server.notify(frame);
        let error = snapshot.cardinality(10).unwrap_err();
        assert!(
            matches!(error, haiiie_core::Error::SnapshotExpired { version } if version == old_version)
        );
        // A new channel can acquire a fresh snapshot after the old one is
        // invalidated; the stale handle never silently substitutes it.
        assert_eq!(peer.snapshot().unwrap().cardinality(10).unwrap(), 6);
        drop(snapshot);
        drop(server);
    }
}

#[test]
fn unavailable_notice_does_not_consume_the_pending_read_or_commit_reply() {
    // yesnod's real cutover also closes these sockets. This construction pins
    // the protocol's separate guarantee: a notice does not itself answer a
    // request, and both read and commit replies must remain paired with it.
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        fill(&db);
        let server = Server::start(&dir, db.clone(), inline);
        let peer = PeerStore::new(&server.socket);
        let snapshot = peer.snapshot().unwrap();

        let mut first = Batch::new();
        first.insert(40, 1);
        let first_version = peer.write(&first).unwrap();

        server.notify(Frame::Unavailable);
        assert_eq!(snapshot.cardinality(10).unwrap(), 6);
        assert_eq!(snapshot.cardinality(20).unwrap(), 5000);

        let mut second = Batch::new();
        second.insert(40, 2);
        assert!(peer.write(&second).unwrap() > first_version);
        assert_eq!(
            db.snapshot()
                .unwrap()
                .load(40)
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            vec![1, 2]
        );

        drop(snapshot);
        drop(peer);
        drop(server);
    }
}

#[test]
fn a_forced_channel_close_expires_only_the_old_snapshot() {
    // yesnod disconnects peers at follower cutover even when they did not
    // consume an Unavailable notification. A fresh connection can serve a new
    // snapshot, but the old one must fail as an eviction, not a generic I/O error.
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        fill(&db);
        let server = Server::start(&dir, db, inline);
        let peer = PeerStore::new(&server.socket);
        let old = peer.snapshot().unwrap();
        let version = old.version();

        server.disconnect();
        assert!(matches!(
            old.cardinality(10),
            Err(haiiie_core::Error::SnapshotExpired { version: v }) if v == version
        ));
        assert_eq!(peer.snapshot().unwrap().cardinality(10).unwrap(), 6);
        drop(old);
        drop(server);
    }
}

#[test]
fn exact_query_results_match_embedded_over_both_socket_transports() {
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        let embedded = Index::create(YesnoStore::from_db(db.clone()), 7, 64).unwrap();
        let mut writer = embedded.writer();
        for id in 0..96u64 {
            let code = [id.wrapping_mul(0x9e37_79b9_7f4a_7c15)];
            writer.put(DocId(id), CodeRef::Dense(&code)).unwrap();
        }
        writer.commit().unwrap();
        let server = Server::start(&dir, db.clone(), inline);
        let peer = Index::open(PeerStore::new(&server.socket), 7).unwrap();
        let query = [0x0f0f_aa55_f0f0_1234];
        for metric in [
            Metric::Dot,
            Metric::Hamming,
            Metric::Jaccard,
            Metric::Cosine,
        ] {
            for path in [PathHint::Gather, PathHint::DenseScan, PathHint::Inverted] {
                let expected = embedded
                    .search()
                    .code(CodeRef::Dense(&query))
                    .metric(metric)
                    .k(10)
                    .path(path)
                    .execute()
                    .unwrap();
                let actual = peer
                    .search()
                    .code(CodeRef::Dense(&query))
                    .metric(metric)
                    .k(10)
                    .path(path)
                    .execute()
                    .unwrap();
                assert_eq!(
                    actual.hits, expected.hits,
                    "{metric:?} {path:?} inline={inline}"
                );
            }
        }
        drop(peer);
        drop(server);
    }
}

#[test]
fn partial_lane_acquisition_releases_earlier_handles_without_deadlocking() {
    use std::io::Read;
    use std::sync::mpsc;

    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(dir.path().join("db")).unwrap();
    let socket = dir.path().join("partial.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let releases = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let released = releases.clone();
    let server = thread::spawn(move || {
        let slot: DbSlot = Arc::new(RwLock::new(Some(Arc::new(db))));
        let host = Host::new(slot, 1, Role::Leader);
        let mut session = Session::new_inline(
            host,
            Limits {
                max_handles: 4,
                max_lanes: 1024,
                max_blocks: 16,
                ..Limits::default()
            },
        );
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .write_all(&session.hello().encode().unwrap())
            .unwrap();
        let mut pending = Vec::new();
        let mut acquisitions = 0;
        loop {
            let frame = match Frame::decode(&pending) {
                Ok((frame, used)) => {
                    pending.drain(..used);
                    frame
                }
                Err(yesno_plugin::ipc::IpcError::Truncated) => {
                    let mut chunk = [0u8; 8192];
                    let n = stream.read(&mut chunk).unwrap();
                    if n == 0 {
                        break;
                    }
                    pending.extend_from_slice(&chunk[..n]);
                    continue;
                }
                Err(error) => panic!("invalid peer request: {error}"),
            };
            let reply = match &frame {
                Frame::LanesAcquire { .. } | Frame::LanesAcquireRange { .. } => {
                    acquisitions += 1;
                    if acquisitions == 2 {
                        Frame::Fault {
                            status: 1,
                            message: "injected second acquire failure".into(),
                        }
                    } else {
                        session.handle(frame)
                    }
                }
                Frame::LanesRelease { .. } => {
                    released.fetch_add(1, Ordering::SeqCst);
                    session.handle(frame)
                }
                _ => session.handle(frame),
            };
            stream.write_all(&reply.encode().unwrap()).unwrap();
        }
    });
    let snapshot = PeerStore::new(&socket).snapshot().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let answer = snapshot
            .open_lanes(&vec![55; 265])
            .map(|lanes| lanes.is_some());
        tx.send(answer).unwrap();
    });
    let result = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("partial acquisition deadlocked");
    assert!(result.is_err());
    server.join().unwrap();
    assert_eq!(releases.load(Ordering::SeqCst), 1);
}

#[test]
fn wide_lane_sets_use_advertised_limits_on_one_snapshot() {
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        let mut batch = db.batch();
        // A bitmap lane is the widest stored kind. 265 such lanes overflowed
        // one inline frame before the host began advertising its true limit.
        for bit in 0..5_000 {
            batch.insert(55, bit);
        }
        batch.commit().unwrap();
        let server = Server::start(&dir, db, inline);
        let peer = PeerStore::new(&server.socket);
        let snapshot = peer.snapshot().unwrap();
        let keys = vec![55; 265];
        let mut lanes = snapshot.open_lanes(&keys).unwrap().unwrap();
        if inline {
            // Three split handles are live under the four-handle greeting;
            // a second wide cursor must take the exact addressed fallback.
            assert!(snapshot.open_lanes(&keys).unwrap().is_none());
        }
        for lane in [0, 127, 128, 255, 256, 264] {
            let mut mask = zero_mask();
            assert!(lanes.read(lane, 0, &mut mask).unwrap());
            assert_eq!(
                mask.iter().map(|word| word.count_ones()).sum::<u32>(),
                5_000
            );
        }
        drop(lanes);
        drop(snapshot);
        drop(server);
    }
}

#[test]
fn wide_binary_query_is_exact_across_split_handles() {
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        let embedded = Index::create(YesnoStore::from_db(db.clone()), 7, 256).unwrap();
        let mut writer = embedded.writer();
        for id in 0..32u64 {
            writer
                .put(DocId(id), CodeRef::Dense(&[id, !id, id * 3, !(id * 5)]))
                .unwrap();
        }
        writer.commit().unwrap();
        let server = Server::start(&dir, db, inline);
        let peer = Index::open(PeerStore::new(&server.socket), 7).unwrap();
        let query = [u64::MAX; 4];
        let expected = embedded
            .search()
            .code(CodeRef::Dense(&query))
            .k(10)
            .path(PathHint::Inverted)
            .execute()
            .unwrap();
        let actual = peer
            .search()
            .code(CodeRef::Dense(&query))
            .k(10)
            .path(PathHint::Inverted)
            .execute()
            .unwrap();
        assert_eq!(actual.hits, expected.hits, "inline={inline}");
        drop(peer);
        drop(server);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]
    #[test]
    fn arena_mapping_round_trips_random_memberships(bits in proptest::collection::vec(0u16..65535, 0..400)) {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path().join("db")).unwrap();
        let mut batch = db.batch();
        for &bit in &bits { batch.insert(99, bit as u64); }
        batch.commit().unwrap();
        let server = Server::start(&dir, db, false);
        let peer = PeerStore::new(&server.socket);
        let snapshot = peer.snapshot().unwrap();
        let mut lanes = snapshot.open_lanes(&[99]).unwrap().unwrap();
        let mut actual = zero_mask();
        lanes.read(0, 0, &mut actual).unwrap();
        let mut expected = zero_mask();
        for bit in bits { expected[bit as usize / 64] |= 1u64 << (bit % 64); }
        prop_assert_eq!(actual, expected);
        drop(lanes);
        drop(snapshot);
        drop(server);
    }
}

#[test]
fn flight_writer_commits_one_batch_visible_to_the_channel() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(dir.path().join("db")).unwrap();
    let server = Server::start(&dir, db.clone(), false);
    let address = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let service = yesno_flight::YesnoFlightService::new(Arc::new(db.clone()));
    let flight = runtime.spawn(async move {
        tonic::transport::Server::builder()
            .add_service(arrow_flight::flight_service_server::FlightServiceServer::new(service))
            .serve(address)
            .await
            .unwrap();
    });
    for _ in 0..100 {
        if std::net::TcpStream::connect(address).is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let token_file = dir.path().join("flight.token");
    std::fs::write(&token_file, "first-token\n").unwrap();
    let peer = PeerStore::new(&server.socket)
        .with_flight_auth(format!("http://{address}"), Some(token_file.clone()))
        .unwrap();
    let index = Index::create(peer, 7, 64).unwrap();
    let mut writer = index.writer();
    for (id, code) in [(2, 0x1245u64), (5, 0x90abu64), (9, 0xff00u64)] {
        writer.put(DocId(id), CodeRef::Dense(&[code])).unwrap();
    }
    let version = writer.commit().unwrap();
    assert!(version > 0);
    std::fs::remove_file(&token_file).unwrap();
    let mut missing_token = index.writer();
    missing_token
        .put(DocId(12), CodeRef::Dense(&[0x1234]))
        .unwrap();
    assert!(missing_token.commit().is_err());
    std::fs::write(&token_file, "rotated-token\n").unwrap();
    let mut after_rotation = index.writer();
    after_rotation
        .put(DocId(12), CodeRef::Dense(&[0x1234]))
        .unwrap();
    after_rotation.commit().unwrap();
    let embedded = Index::open(YesnoStore::from_db(db.clone()), 7).unwrap();
    let query = [0x12abu64];
    let actual = index
        .search()
        .code(CodeRef::Dense(&query))
        .k(3)
        .execute()
        .unwrap();
    let expected = embedded
        .search()
        .code(CodeRef::Dense(&query))
        .k(3)
        .execute()
        .unwrap();
    assert_eq!(actual.hits, expected.hits);
    drop(embedded);
    drop(index);
    drop(server);
    flight.abort();
    drop(runtime);
}

#[test]
fn peer_declines_packed_residual_tile_before_building_a_patch() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(dir.path().join("db")).unwrap();
    Index::create_with_model_id(YesnoStore::from_db(db.clone()), 9, 512, [1; 32]).unwrap();
    let server = Server::start(&dir, db, false);
    let peer = Index::open(PeerStore::new(&server.socket), 9).unwrap();
    let rows = (0..128)
        .map(|id| (DocId(id), [0u64; 8]))
        .collect::<Vec<_>>();
    assert!(!peer.writer().try_put_residual_tile(&rows).unwrap());
    drop(peer);
    drop(server);
}

#[test]
fn progressive_queries_use_real_bounded_targets_and_reserved_handle_fallback() {
    use haiiie_embed::{ProgressiveScaled12, Scaled12};
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("db");
        let model = Scaled12::fit(
            384,
            [vec![-1.; 384], vec![1.; 384]].iter().map(Vec::as_slice),
        )
        .unwrap();
        let store = YesnoStore::open(&data).unwrap();
        let index = ProgressiveScaled12::create(store, 2, model.clone()).unwrap();
        let vectors: Vec<_> = (0..129)
            .map(|id| {
                (0..384)
                    .map(|d| ((id * 137 + d * 47) % 509) as f32 - 254.)
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut writer = index.writer();
        for (id, v) in vectors.iter().enumerate() {
            writer
                .put(DocId(id as u64), &model.encode_document(v).unwrap())
                .unwrap();
            if id % 8 == 0 {
                writer.attr(DocId(id as u64), 5).unwrap();
            }
        }
        writer.commit().unwrap();
        index.store().flush().unwrap();
        let server = Server::start(&dir, index.store().db().clone(), inline);
        let peer =
            ProgressiveScaled12::open(PeerStore::new(&server.socket), 2, model.clone()).unwrap();
        let queries: Vec<_> = vectors[..17]
            .iter()
            .map(|q| model.prepare_query(q).unwrap())
            .collect();
        let snap = peer.store().snapshot().unwrap();
        for filter in [
            haiiie_core::Filter::All,
            haiiie_core::Filter::Not(Box::new(haiiie_core::Filter::Term(5))),
        ] {
            let truth = index
                .search(&queries)
                .filter(filter.clone())
                .k(10)
                .exhaustive()
                .execute()
                .unwrap()
                .hits;
            // Advertised cap4 forces four mandatory workers; optional masks decline.
            assert_eq!(
                peer.search(&queries)
                    .k(10)
                    .threads(8)
                    .filter(filter.clone())
                    .execute_on_snapshot(&snap)
                    .unwrap()
                    .hits,
                truth
            );
            // One unrelated open prevents reservation. Addressed reads must still
            // produce the SAME exact result, without opening unreserved data lanes.
            let held = snap
                .open_lanes(&[KeySpace::new(2).live()])
                .unwrap()
                .unwrap();
            assert_eq!(
                peer.search(&queries)
                    .k(10)
                    .threads(8)
                    .filter(filter)
                    .execute_on_snapshot(&snap)
                    .unwrap()
                    .hits,
                truth
            );
            drop(held);
        }
        // Shared reservation ownership survives dropping the parent snapshot.
        let reserved = snap
            .reserve_lanes(&[peer.keys().forward_high()], 2)
            .unwrap()
            .unwrap();
        let mut lane = reserved
            .open_lanes_prefix_range(&[peer.keys().forward_high()], 0, 4)
            .unwrap()
            .unwrap();
        drop(reserved);
        drop(snap);
        let mut mask = [0; 1024];
        lane.read(0, 0, &mut mask).unwrap();
        assert!(mask.iter().any(|&w| w != 0));
        drop(lane);
    }
}
#[test]
fn scalar_last_block_preserves_the_maximum_storable_ordinal_in_both_transports() {
    for inline in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let store = YesnoStore::open(dir.path().join("db")).unwrap();
        let mut b = Batch::new();
        b.insert(999, haiiie_core::ORDINAL_MAX);
        b.insert(999, haiiie_core::ORDINAL_MAX - 3);
        store.write(&b).unwrap();
        store.flush().unwrap();
        let server = Server::start(&dir, store.db().clone(), inline);
        let snap = PeerStore::new(&server.socket).snapshot().unwrap();
        let mut mask = [0; 1024];
        assert!(snap.load_block(999, (1 << 48) - 1, &mut mask).unwrap());
        assert_eq!(mask[1023], (1 << 62) | (1 << 59));
        assert!(mask[..1023].iter().all(|&w| w == 0));
    }
}

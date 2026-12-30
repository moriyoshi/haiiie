//! Host verbs for the Monty scenarios. Only this module can reach the OS.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use haiiie_grpc::{HaiiieClient, v1};
use monty_types::{ExcType, MontyException, MontyObject};
use tonic::transport::Channel;

type Result<T> = std::result::Result<T, MontyException>;

const VERBS: &[&str] = &[
    "leader_start",
    "leader_inline_start",
    "progressive_write",
    "progressive_check",
    "follower_start",
    "embedded_start",
    "peer_start",
    "stop",
    "restart",
    "put",
    "put_status",
    "delete",
    "search",
    "oracle",
    "count",
    "wait_count",
];

pub struct World {
    root: PathBuf,
    deadline: Instant,
    runtime: tokio::runtime::Runtime,
    handles: Vec<Handle>,
    ports: HashSet<u16>,
    yesnod: PathBuf,
    haiiied: PathBuf,
}

struct Handle {
    name: String,
    process: Option<Child>,
    starts: usize,
    kind: Kind,
}

enum Kind {
    Owner {
        config: PathBuf,
        socket: PathBuf,
        metrics: u16,
        control: Option<u16>,
        leader: bool,
    },
    Peer {
        socket: Option<PathBuf>,
        data: Option<PathBuf>,
        port: u16,
        namespace: u8,
    },
}

impl Drop for World {
    fn drop(&mut self) {
        for handle in &mut self.handles {
            stop_child(&mut handle.process);
        }
    }
}

fn stop_child(process: &mut Option<Child>) {
    if let Some(mut child) = process.take() {
        if child.try_wait().ok().flatten().is_none() {
            let _ = child.kill();
        }
        let _ = child.wait();
    }
}

fn err(message: impl std::fmt::Display) -> MontyException {
    MontyException::new(ExcType::RuntimeError, Some(message.to_string()))
}

fn integer(value: &MontyObject) -> Result<u64> {
    match value {
        MontyObject::Int(number) if *number >= 0 => Ok(*number as u64),
        other => Err(err(format!(
            "expected a nonnegative int, got {}",
            other.type_name()
        ))),
    }
}

fn string(value: &MontyObject) -> Result<&str> {
    match value {
        MontyObject::String(value) => Ok(value),
        other => Err(err(format!("expected a string, got {}", other.type_name()))),
    }
}

fn sequence(value: &MontyObject) -> Result<&[MontyObject]> {
    match value {
        MontyObject::List(items) | MontyObject::Tuple(items) => Ok(items),
        other => Err(err(format!(
            "expected a list or tuple, got {}",
            other.type_name()
        ))),
    }
}

fn handle(value: &MontyObject) -> Result<usize> {
    usize::try_from(integer(value)?).map_err(err)
}

impl World {
    pub fn is_verb(name: &str) -> bool {
        VERBS.contains(&name)
    }

    pub fn new(name: &str, timeout: Duration) -> std::io::Result<Self> {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace");
        let scratch = workspace.join(".agents-workspace/tmp/e2e");
        fs::create_dir_all(&scratch)?;
        let prefix = format!("{}-", name.trim_end_matches(".py"));
        let root = tempfile::Builder::new()
            .prefix(&prefix)
            .tempdir_in(&scratch)?;
        // Retain logs and configs after failure as well as success. The scratch
        // directory is intentionally outside the version-controlled tree.
        let root = root.keep();
        // The gate runs from the workspace root. Pass relative paths to its
        // children there: tempfile returns an absolute path even when given a
        // relative parent, and a nested checkout can exceed Unix SUN_LEN.
        let root = if std::env::current_dir()? == workspace {
            root.strip_prefix(workspace).unwrap_or(&root).to_path_buf()
        } else {
            root
        };
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        let yesnod = std::env::var_os("YESNOD_BIN").map_or_else(
            || workspace.join("../yesnodb/target/debug/yesnod"),
            PathBuf::from,
        );
        let haiiied = std::env::var_os("HAIIIED_BIN")
            .map_or_else(|| workspace.join("target/debug/haiiied"), PathBuf::from);
        for binary in [&yesnod, &haiiied] {
            if !binary.is_file() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("missing binary: {}", binary.display()),
                ));
            }
        }
        Ok(Self {
            root,
            deadline: Instant::now() + timeout,
            runtime,
            handles: Vec::new(),
            ports: HashSet::new(),
            yesnod,
            haiiied,
        })
    }

    fn remaining(&self) -> Result<Duration> {
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|duration| !duration.is_zero())
            .ok_or_else(|| {
                err(format!(
                    "scenario timed out; logs: {}",
                    self.root.as_path().display()
                ))
            })
    }

    fn port(&mut self) -> Result<u16> {
        for _ in 0..100 {
            let listener = TcpListener::bind("127.0.0.1:0").map_err(err)?;
            let port = listener.local_addr().map_err(err)?.port();
            if self.ports.insert(port) {
                return Ok(port);
            }
        }
        Err(err("could not select a unique local port"))
    }

    fn spawn(&self, name: &str, start: usize, binary: &Path, args: &[String]) -> Result<Child> {
        let log =
            File::create(self.root.as_path().join(format!("{name}-{start}.log"))).map_err(err)?;
        let stderr = log.try_clone().map_err(err)?;
        Command::new(binary)
            .args(args)
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(stderr))
            .spawn()
            .map_err(err)
    }

    fn owner(&mut self, name: &str, leader_control: Option<u16>) -> Result<usize> {
        self.owner_mode(name, leader_control, false)
    }
    fn owner_mode(
        &mut self,
        name: &str,
        leader_control: Option<u16>,
        inline: bool,
    ) -> Result<usize> {
        let data = self.root.as_path().join(name);
        let config = self.root.as_path().join(format!("{name}.toml"));
        let socket = self.root.as_path().join(format!("{name}.sock"));
        let flight = self.port()?;
        let metrics = self.port()?;
        let control = if leader_control.is_none() {
            Some(self.port()?)
        } else {
            None
        };
        let extra = if let Some(leader_control) = leader_control {
            format!(
                "[follower]\nleader = \"http://127.0.0.1:{leader_control}\"\nserve_reads = true\n"
            )
        } else {
            format!(
                "[server.control]\nlisten = \"127.0.0.1:{}\"\njournal_dir = \"{}/control\"\n[[auth.rule]]\nprincipal = \"all\"\naddress = \"127.0.0.1/32\"\ncapability = \"control-read\"\naction = \"allow\"\n[[auth.rule]]\nprincipal = \"all\"\naddress = \"127.0.0.1/32\"\ncapability = \"control-admin\"\naction = \"allow\"\n[[auth.rule]]\nprincipal = \"all\"\naddress = \"127.0.0.1/32\"\ncapability = \"replication\"\naction = \"allow\"\n",
                control.expect("leader control"),
                data.display()
            )
        };
        let role = if leader_control.is_some() {
            "follower"
        } else {
            "leader"
        };
        fs::write(&config, format!("[server]\nrole = \"{role}\"\ndata_dir = \"{}\"\n[db]\nshards = 2\n[server.flight]\nlisten = \"127.0.0.1:{flight}\"\n[server.metrics]\nlisten = \"127.0.0.1:{metrics}\"\n{extra}[plugin]\nchannel_inline = {inline}\nchannel_socket = \"{}\"\nchannel_socket_mode = \"0600\"\n", data.display(), socket.display())).map_err(err)?;
        let mut args = vec!["--config".to_owned(), config.display().to_string()];
        if leader_control.is_none() {
            args.push("--insecure-replication".to_owned());
        }
        let child = self.spawn(name, 0, &self.yesnod, &args)?;
        let index = self.handles.len();
        self.handles.push(Handle {
            name: name.to_owned(),
            process: Some(child),
            starts: 1,
            kind: Kind::Owner {
                config,
                socket,
                metrics,
                control,
                leader: leader_control.is_none(),
            },
        });
        self.wait_owner(index)?;
        Ok(index)
    }

    fn peer(
        &mut self,
        name: &str,
        socket: Option<PathBuf>,
        data: Option<PathBuf>,
        dims: u32,
    ) -> Result<usize> {
        let port = self.port()?;
        let args = peer_args(&socket, &data, port, dims, 1);
        let child = self.spawn(name, 0, &self.haiiied, &args)?;
        let index = self.handles.len();
        self.handles.push(Handle {
            name: name.to_owned(),
            process: Some(child),
            starts: 1,
            kind: Kind::Peer {
                socket,
                data,
                port,
                namespace: 1,
            },
        });
        self.wait_peer(index)?;
        Ok(index)
    }

    fn wait_owner(&mut self, index: usize) -> Result<()> {
        let metrics = match self.handles[index].kind {
            Kind::Owner { metrics, .. } => metrics,
            _ => return Err(err("not an owner")),
        };
        loop {
            self.check_alive(index)?;
            if http_ready(metrics) {
                return Ok(());
            }
            std::thread::sleep(self.remaining()?.min(Duration::from_millis(100)));
        }
    }

    fn wait_peer(&mut self, index: usize) -> Result<()> {
        let port = self.peer_port(index)?;
        loop {
            self.check_alive(index)?;
            if self.describe(port).is_ok() {
                return Ok(());
            }
            std::thread::sleep(self.remaining()?.min(Duration::from_millis(100)));
        }
    }

    fn check_alive(&mut self, index: usize) -> Result<()> {
        let h = self
            .handles
            .get_mut(index)
            .ok_or_else(|| err("unknown handle"))?;
        let Some(child) = h.process.as_mut() else {
            return Err(err("process is stopped"));
        };
        if let Some(status) = child.try_wait().map_err(err)? {
            return Err(err(format!(
                "{} exited {status}; logs: {}",
                h.name,
                self.root.as_path().display()
            )));
        }
        self.remaining()?;
        Ok(())
    }

    fn peer_port(&self, index: usize) -> Result<u16> {
        match self.handles.get(index).map(|h| &h.kind) {
            Some(Kind::Peer { port, .. }) => Ok(*port),
            _ => Err(err("handle is not a haiiied peer")),
        }
    }

    fn describe(&self, port: u16) -> std::result::Result<v1::DescribeResponse, String> {
        self.runtime.block_on(async {
            let mut client = connect(port).await.map_err(|error| error.to_string())?;
            client
                .describe(v1::DescribeRequest {})
                .await
                .map(|response| response.into_inner())
                .map_err(|error| error.to_string())
        })
    }

    fn count(&self, index: usize) -> Result<u64> {
        let port = self.peer_port(index)?;
        self.describe(port)
            .map(|response| response.live_documents)
            .map_err(err)
    }

    fn put_status(&self, index: usize, id: u64, code: u64, term: Option<u32>) -> Result<String> {
        let port = self.peer_port(index)?;
        let document = v1::Document {
            id,
            value: Some(v1::document::Value::BinaryCode(v1::Code {
                representation: Some(v1::code::Representation::Dense(v1::DenseCode {
                    words: vec![code],
                })),
            })),
            terms: term.into_iter().collect(),
        };
        let request = v1::IngestRequest {
            mutations: vec![v1::Mutation {
                operation: Some(v1::mutation::Operation::Put(document)),
            }],
        };
        self.runtime
            .block_on(async {
                let mut client = connect(port).await.map_err(|error| error.to_string())?;
                Ok::<_, String>(match client.ingest(tokio_stream::iter([request])).await {
                    Ok(_) => "OK".to_owned(),
                    Err(status) => format!("{:?}", status.code()),
                })
            })
            .map_err(err)
    }

    fn delete(&self, index: usize, id: u64) -> Result<()> {
        let port = self.peer_port(index)?;
        let request = v1::IngestRequest {
            mutations: vec![v1::Mutation {
                operation: Some(v1::mutation::Operation::Delete(id)),
            }],
        };
        self.runtime
            .block_on(async {
                let mut client = connect(port).await.map_err(|error| error.to_string())?;
                client
                    .ingest(tokio_stream::iter([request]))
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            })
            .map_err(err)
    }

    fn search(
        &self,
        index: usize,
        code: u64,
        limit: u32,
        term: Option<u32>,
    ) -> Result<MontyObject> {
        let port = self.peer_port(index)?;
        let request = v1::SearchRequest {
            query: Some(v1::Query {
                kind: Some(v1::query::Kind::Binary(v1::BinaryQuery {
                    code: Some(v1::Code {
                        representation: Some(v1::code::Representation::Dense(v1::DenseCode {
                            words: vec![code],
                        })),
                    }),
                    metric: v1::Metric::Hamming as i32,
                })),
            }),
            limit,
            filter: term.map(|term| v1::Filter {
                kind: Some(v1::filter::Kind::Term(term)),
            }),
            scan: None,
        };
        let response = self
            .runtime
            .block_on(async {
                let mut client = connect(port).await.map_err(|error| error.to_string())?;
                client
                    .search(request)
                    .await
                    .map(|response| response.into_inner())
                    .map_err(|error| error.to_string())
            })
            .map_err(err)?;
        Ok(MontyObject::List(
            response
                .hits
                .into_iter()
                .map(|hit| {
                    let distance = match hit.score {
                        Some(v1::search_hit::Score::Binary(score)) => {
                            -score.exact.expect("exact score").numerator
                        }
                        _ => panic!("binary query returned no binary score"),
                    };
                    MontyObject::Tuple(vec![
                        MontyObject::Int(distance),
                        MontyObject::Int(hit.id as i64),
                    ])
                })
                .collect(),
        ))
    }

    // Exercise production codec/peer APIs against a separate yesnod process.
    // Expected dots bind the original signed fields to their explicit IDs.
    fn progressive(&self, owner: usize, phase: u64, write: bool) -> Result<()> {
        use haiiie_core::{DocId, Filter};
        use haiiie_embed::{ProgressiveScaled12, Scaled12};
        let socket = match self.handles.get(owner).map(|h| &h.kind) {
            Some(Kind::Owner { socket, .. }) => socket,
            _ => return Err(err("progressive operation needs a yesnod owner")),
        };
        if phase > 1 {
            return Err(err("progressive phase must be zero or one"));
        }
        let model = Scaled12::fit(
            384,
            [vec![-1.; 384], vec![1.; 384]].iter().map(Vec::as_slice),
        )
        .map_err(err)?;
        let mut rows: Vec<(u64, Vec<i16>)> = vec![
            (0, vec![0; 384]),
            (21, vec![0; 384]),
            (42, vec![0; 384]),
            (65536, vec![2047; 384]),
        ];
        rows[1].1[0] = 16;
        rows[1].1[1] = 1;
        rows[2].1[0] = 15;
        if phase == 1 {
            rows.pop();
            rows[1].1.fill(-2048);
        }
        if write {
            let store = haiiie_peer::PeerStore::new(socket);
            let index = if phase == 0 {
                ProgressiveScaled12::create(store, 9, model)
            } else {
                ProgressiveScaled12::open(store, 9, model)
            }
            .map_err(err)?;
            let mut writer = index.writer();
            if phase == 1 {
                writer.delete(DocId(65536)).map_err(err)?;
            }
            for (id, fields) in rows {
                let mut code = vec![0; 72];
                for (d, x) in fields.into_iter().enumerate() {
                    let bit = d * 12;
                    let x = (i64::from(x) & 4095) as u64;
                    code[bit / 64] |= x << (bit % 64);
                    if bit % 64 > 52 {
                        code[bit / 64 + 1] |= x >> (64 - bit % 64);
                    }
                }
                writer.put(DocId(id), &code).map_err(err)?;
                if id == 0 || id == 42 {
                    writer.attr(DocId(id), 5).map_err(err)?;
                }
            }
            writer.commit().map_err(err)?;
            return Ok(());
        }
        let mut inputs = vec![vec![1.; 384]; 17];
        inputs[1].fill(0.);
        inputs[1][0] = 1.;
        inputs[1][1] = -1.;
        let prepared: Vec<_> = inputs
            .iter()
            .map(|v| model.prepare_query(v).map_err(err))
            .collect::<Result<_>>()?;
        let mut last_error = String::new();
        loop {
            self.remaining()?;
            let attempt = (|| -> std::result::Result<bool, String> {
                let index = ProgressiveScaled12::open(
                    haiiie_peer::PeerStore::new(socket),
                    9,
                    model.clone(),
                )
                .map_err(|e| e.to_string())?;
                for k in [1, 4] {
                    for workers in [1, 8] {
                        for filtered in [false, true] {
                            let selected = if filtered {
                                Filter::Not(Box::new(Filter::Term(5)))
                            } else {
                                Filter::All
                            };
                            let hits = index
                                .search(&prepared)
                                .k(k)
                                .threads(workers)
                                .frontier_factor(1)
                                .filter(selected)
                                .execute()
                                .map_err(|e| e.to_string())?;
                            if k == 1 && !filtered && phase == 1 && hits.stats.fallback_queries == 0
                            {
                                return Err("forced fallback was not exercised".to_owned());
                            }
                            for (q, found) in prepared.iter().zip(hits.hits) {
                                let mut expected: Vec<_> = rows
                                    .iter()
                                    .filter(|(id, _)| !filtered || (*id != 0 && *id != 42))
                                    .map(|(id, x)| {
                                        (
                                            *id,
                                            x.iter()
                                                .zip(q.weights())
                                                .map(|(&x, &w)| i64::from(x) * w)
                                                .sum::<i64>(),
                                        )
                                    })
                                    .collect();
                                expected.sort_by_key(|&(id, score)| (std::cmp::Reverse(score), id));
                                expected.truncate(k);
                                let actual: Vec<_> =
                                    found.into_iter().map(|h| (h.id.0, h.score)).collect();
                                if actual != expected {
                                    return Ok(false);
                                }
                            }
                        }
                    }
                }
                Ok(true)
            })();
            match attempt {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                Err(e) => last_error = e,
            }
            if self.deadline.saturating_duration_since(Instant::now()) < Duration::from_millis(100)
            {
                return Err(err(format!(
                    "progressive replica did not match phase {phase}: {last_error}"
                )));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn call(
        &mut self,
        verb: &str,
        args: &[MontyObject],
        kwargs: &[(MontyObject, MontyObject)],
    ) -> Result<MontyObject> {
        if !kwargs.is_empty() {
            return Err(err("host verbs take positional arguments only"));
        }
        let expected = match verb {
            "leader_start" | "leader_inline_start" | "count" | "stop" | "restart" => 1,
            "embedded_start" | "follower_start" | "delete" | "wait_count" | "progressive_write"
            | "progressive_check" => 2,
            "peer_start" => 3,
            "put" | "put_status" | "search" | "oracle" => 4,
            _ => return Err(err("unknown host verb")),
        };
        if args.len() != expected {
            return Err(err(format!(
                "{verb} takes {expected} arguments, got {}",
                args.len()
            )));
        }
        match verb {
            "leader_start" => Ok(MontyObject::Int(self.owner(string(&args[0])?, None)? as i64)),
            "leader_inline_start" => {
                Ok(MontyObject::Int(
                    self.owner_mode(string(&args[0])?, None, true)? as i64,
                ))
            }
            "progressive_write" => {
                self.progressive(handle(&args[0])?, integer(&args[1])?, true)?;
                Ok(MontyObject::Bool(true))
            }
            "progressive_check" => {
                self.progressive(handle(&args[0])?, integer(&args[1])?, false)?;
                Ok(MontyObject::Bool(true))
            }
            "follower_start" => {
                let leader = handle(&args[1])?;
                let control = match self.handles.get(leader).map(|h| &h.kind) {
                    Some(Kind::Owner {
                        control: Some(port),
                        ..
                    }) => *port,
                    _ => return Err(err("follower_start needs a leader handle")),
                };
                Ok(MontyObject::Int(
                    self.owner(string(&args[0])?, Some(control))? as i64,
                ))
            }
            "embedded_start" => {
                let data = self.root.as_path().join(string(&args[0])?);
                Ok(MontyObject::Int(self.peer(
                    string(&args[0])?,
                    None,
                    Some(data),
                    integer(&args[1])? as u32,
                )? as i64))
            }
            "peer_start" => {
                let owner = handle(&args[1])?;
                let socket = match self.handles.get(owner).map(|h| &h.kind) {
                    Some(Kind::Owner { socket, .. }) => socket.clone(),
                    _ => return Err(err("peer_start needs an owner handle")),
                };
                Ok(MontyObject::Int(self.peer(
                    string(&args[0])?,
                    Some(socket),
                    None,
                    integer(&args[2])? as u32,
                )? as i64))
            }
            "stop" => {
                let index = handle(&args[0])?;
                let h = self
                    .handles
                    .get_mut(index)
                    .ok_or_else(|| err("unknown handle"))?;
                stop_child(&mut h.process);
                Ok(MontyObject::None)
            }
            "restart" => {
                let index = handle(&args[0])?;
                let h = self
                    .handles
                    .get(index)
                    .ok_or_else(|| err("unknown handle"))?;
                if h.process.is_some() {
                    return Err(err("stop a process before restarting"));
                }
                let args = match &h.kind {
                    Kind::Owner { config, leader, .. } => {
                        let mut args = vec!["--config".to_owned(), config.display().to_string()];
                        if *leader {
                            args.push("--insecure-replication".to_owned());
                        }
                        (self.yesnod.clone(), args, true)
                    }
                    Kind::Peer {
                        socket,
                        data,
                        port,
                        namespace,
                    } => (
                        self.haiiied.clone(),
                        peer_args(socket, data, *port, 0, *namespace),
                        false,
                    ),
                };
                let child = self.spawn(&h.name, h.starts, &args.0, &args.1)?;
                self.handles[index].process = Some(child);
                self.handles[index].starts += 1;
                if args.2 {
                    self.wait_owner(index)?;
                } else {
                    self.wait_peer(index)?;
                }
                Ok(MontyObject::None)
            }
            "count" => Ok(MontyObject::Int(self.count(handle(&args[0])?)? as i64)),
            "wait_count" => {
                let index = handle(&args[0])?;
                let want = integer(&args[1])?;
                loop {
                    self.check_alive(index)?;
                    if self.count(index).is_ok_and(|have| have == want) {
                        break;
                    }
                    std::thread::sleep(self.remaining()?.min(Duration::from_millis(100)));
                }
                Ok(MontyObject::None)
            }
            "put" | "put_status" => {
                let index = handle(&args[0])?;
                let id = integer(&args[1])?;
                let code = integer(&args[2])?;
                let term = optional_term(&args[3])?;
                let status = self.put_status(index, id, code, term)?;
                if verb == "put" && status != "OK" {
                    return Err(err(status));
                }
                Ok(MontyObject::String(status))
            }
            "delete" => {
                self.delete(handle(&args[0])?, integer(&args[1])?)?;
                Ok(MontyObject::None)
            }
            "search" => self.search(
                handle(&args[0])?,
                integer(&args[1])?,
                integer(&args[2])? as u32,
                optional_term(&args[3])?,
            ),
            "oracle" => {
                let rows = sequence(&args[0])?;
                let query = integer(&args[1])?;
                let limit = integer(&args[2])? as usize;
                let selected = if args[3] == MontyObject::None {
                    None
                } else {
                    Some(
                        sequence(&args[3])?
                            .iter()
                            .map(integer)
                            .collect::<Result<HashSet<_>>>()?,
                    )
                };
                let mut ranked = rows
                    .iter()
                    .map(|row| {
                        let pair = sequence(row)?;
                        if pair.len() != 2 {
                            return Err(err("oracle row needs id and code"));
                        }
                        Ok((integer(&pair[0])?, integer(&pair[1])?))
                    })
                    .collect::<Result<Vec<_>>>()?
                    .into_iter()
                    .filter(|(id, _)| selected.as_ref().is_none_or(|set| set.contains(id)))
                    .map(|(id, code)| (((code ^ query).count_ones() as u64), id))
                    .collect::<Vec<_>>();
                ranked.sort_unstable();
                Ok(MontyObject::List(
                    ranked
                        .into_iter()
                        .take(limit)
                        .map(|(distance, id)| {
                            MontyObject::Tuple(vec![
                                MontyObject::Int(distance as i64),
                                MontyObject::Int(id as i64),
                            ])
                        })
                        .collect(),
                ))
            }
            _ => unreachable!(),
        }
    }
}

fn optional_term(value: &MontyObject) -> Result<Option<u32>> {
    if *value == MontyObject::None {
        Ok(None)
    } else {
        Ok(Some(u32::try_from(integer(value)?).map_err(err)?))
    }
}

fn peer_args(
    socket: &Option<PathBuf>,
    data: &Option<PathBuf>,
    port: u16,
    dims: u32,
    namespace: u8,
) -> Vec<String> {
    let mut args = vec![
        "--listen".to_owned(),
        format!("127.0.0.1:{port}"),
        "--namespace".to_owned(),
        namespace.to_string(),
    ];
    if let Some(socket) = socket {
        args.extend(["--peer-socket".to_owned(), socket.display().to_string()]);
    }
    if let Some(data) = data {
        args.extend(["--data-dir".to_owned(), data.display().to_string()]);
    }
    if dims != 0 {
        args.extend(["--create-dims".to_owned(), dims.to_string()]);
    }
    args
}

fn http_ready(port: u16) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().expect("socket"),
        Duration::from_millis(300),
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
    if stream
        .write_all(b"GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut response = [0u8; 64];
    stream
        .read(&mut response)
        .is_ok_and(|n| n >= 12 && response.starts_with(b"HTTP/1.1 200"))
}

async fn connect(port: u16) -> std::result::Result<HaiiieClient<Channel>, String> {
    let channel = Channel::from_shared(format!("http://127.0.0.1:{port}"))
        .map_err(|error| error.to_string())?
        .connect_timeout(Duration::from_secs(1))
        .timeout(Duration::from_secs(3))
        .connect()
        .await
        .map_err(|error| error.to_string())?;
    Ok(HaiiieClient::new(channel))
}

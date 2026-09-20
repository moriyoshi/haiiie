//! Ordered writes use yesnod's existing Flight `apply`, not the lane channel.
//! Fresh residual tiles use its bounded container wire after negotiating the
//! capability; all other batches retain the ordered mutation representation.
//!
//! The `SetStore` interface is synchronous, including when called by an async
//! gRPC handler. A dedicated thread owns the Tokio runtime so a caller never
//! nests `block_on` inside an existing runtime. One worker also preserves batch
//! order for clients sharing this store. A lost apply reply is indeterminate:
//! stop accepting writes until the owner reconciles rather than replaying into
//! a possibly changed database.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use arrow_array::BinaryArray;
use haiiie_core::store::{Batch, Op, Version};
use haiiie_core::{Error, Result};
use yesno_arrow::ContainerBatchBuilder;
use yesno_core::Container;
use yesno_flight::client::{Mutation, YesnoClient};

// 1,024 full bitmap containers are 8 MiB of raw masks, plus the small
// container headers. This bounds each Arrow builder page independently of the
// total atomic transaction, whose exact encoded bytes are checked below.
const CONTAINER_BATCH_ROWS: usize = 1024;

enum Job {
    SupportsContainerPut(mpsc::Sender<bool>),
    Apply(Vec<Mutation>, mpsc::Sender<Result<Version>>),
    ApplyContainers(Vec<arrow_array::RecordBatch>, mpsc::Sender<Result<Version>>),
}

#[derive(Debug)]
pub(super) struct WriteWorker {
    tx: mpsc::Sender<Job>,
}

impl WriteWorker {
    pub(super) fn start(endpoint: String, token_file: Option<PathBuf>) -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("haiiie-flight-writer".into())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime,
                    Err(error) => {
                        for job in rx {
                            match job {
                                Job::SupportsContainerPut(answer) => {
                                    let _ = answer.send(false);
                                }
                                Job::Apply(_, answer) | Job::ApplyContainers(_, answer) => {
                                    let _ = answer.send(Err(Error::Io(io::Error::other(
                                        error.to_string(),
                                    ))));
                                }
                            }
                        }
                        return;
                    }
                };
                let mut client = None;
                let mut indeterminate = false;
                for job in rx {
                    if let Job::SupportsContainerPut(answer) = job {
                        let supported = runtime
                            .block_on(async {
                                let mut probe = YesnoClient::connect(endpoint.clone()).await.ok()?;
                                if let Some(path) = token_file.as_ref() {
                                    let token = std::fs::read_to_string(path).ok()?;
                                    probe
                                        .inner_mut()
                                        .add_header(
                                            "authorization",
                                            &format!("Bearer {}", token.trim()),
                                        )
                                        .ok()?;
                                }
                                probe
                                    .supports(yesno_flight::FEATURE_CONTAINER_PUT)
                                    .await
                                    .ok()
                            })
                            .unwrap_or(false);
                        tracing::debug!(supported, "checked Flight container-write capability");
                        let _ = answer.send(supported);
                        continue;
                    }
                    let (container_batch, answer) = match job {
                        Job::Apply(mutations, answer) => (None, (mutations, answer)),
                        Job::ApplyContainers(batches, answer) => {
                            (Some(batches), (Vec::new(), answer))
                        }
                        Job::SupportsContainerPut(_) => unreachable!(),
                    };
                    let was_indeterminate = indeterminate;
                    let (mutations, answer) = answer;
                    let result = if indeterminate {
                        Err(Error::Io(io::Error::other(
                            "a prior Flight commit outcome is indeterminate; reopen after reconciliation",
                        )))
                    } else {
                        runtime.block_on(async {
                            if client.is_none() {
                                client = Some(YesnoClient::connect(endpoint.clone()).await.map_err(|error| {
                                    Error::Io(io::Error::new(io::ErrorKind::NotConnected, error.to_string()))
                                })?);
                            }
                            if let Some(path) = token_file.as_ref() {
                                let token = std::fs::read_to_string(path)?;
                                client.as_mut().expect("connected above").inner_mut()
                                    .add_header("authorization", &format!("Bearer {}", token.trim()))
                                    .map_err(|error| Error::Io(io::Error::new(io::ErrorKind::InvalidInput, error.to_string())))?;
                            }
                            let ack = if let Some(batches) = container_batch {
                                client
                                    .as_mut()
                                    .expect("connected above")
                                    .apply_containers(batches)
                                    .await
                            } else {
                                let expected = mutations.len() as u64;
                                let ack = client
                                    .as_mut()
                                    .expect("connected above")
                                    .apply(mutations)
                                    .await;
                                match ack {
                                    Ok(ack) if ack.rows == expected => {
                                        return ack.version.ok_or_else(|| {
                                            indeterminate = true;
                                            Error::Io(io::Error::other(
                                                "Flight committed but omitted the version",
                                            ))
                                        });
                                    }
                                    Ok(ack) => {
                                        indeterminate = true;
                                        return Err(Error::Io(io::Error::other(format!(
                                            "Flight acknowledged {} mutations after {expected} were sent; outcome is indeterminate",
                                            ack.rows
                                        ))));
                                    }
                                    Err(error) => {
                                        indeterminate = true;
                                        return Err(Error::Io(io::Error::other(format!(
                                            "Flight apply failed; commit outcome is indeterminate: {error}"
                                        ))));
                                    }
                                }
                            };
                            match ack {
                                Ok(ack) => ack.version.ok_or_else(|| {
                                    indeterminate = true;
                                    Error::Io(io::Error::other("Flight committed but omitted the version"))
                                }),
                                Err(error) => {
                                    indeterminate = true;
                                    Err(Error::Io(io::Error::other(format!(
                                        "Flight apply failed; commit outcome is indeterminate: {error}"
                                    ))))
                                }
                            }
                        })
                    };
                    if !was_indeterminate && indeterminate
                        && let Err(error) = &result
                    {
                        tracing::error!(error = %error, "Flight commit outcome is indeterminate; peer writes stopped");
                    }
                    let _ = answer.send(result);
                }
            })
            .map_err(Error::Io)?;
        Ok(Self { tx })
    }

    pub(super) fn apply(&self, mutations: Vec<Mutation>) -> Result<Version> {
        let (answer, receive) = mpsc::channel();
        self.tx.send(Job::Apply(mutations, answer)).map_err(|_| {
            Error::Io(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Flight writer stopped",
            ))
        })?;
        receive.recv().map_err(|_| {
            Error::Io(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Flight writer stopped before acknowledging the batch",
            ))
        })?
    }

    pub(super) fn supports_container_put(&self) -> bool {
        let (answer, receive) = mpsc::channel();
        if self.tx.send(Job::SupportsContainerPut(answer)).is_err() {
            return false;
        }
        receive.recv().unwrap_or(false)
    }

    pub(super) fn apply_batch(&self, batch: &Batch, prefer_containers: bool) -> Result<Version> {
        if prefer_containers && let Some(plan) = container_plan(batch)? {
            tracing::debug!(
                batches = plan.batches.len(),
                containers = plan.rows,
                payload_bytes = plan.bytes,
                "applying packed peer batch"
            );
            return self.apply_containers(plan.batches);
        }
        self.apply(point_mutations(batch)?)
    }

    fn apply_containers(&self, batches: Vec<arrow_array::RecordBatch>) -> Result<Version> {
        let (answer, receive) = mpsc::channel();
        self.tx
            .send(Job::ApplyContainers(batches, answer))
            .map_err(|_| {
                Error::Io(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "Flight writer stopped",
                ))
            })?;
        receive.recv().map_err(|_| {
            Error::Io(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Flight writer stopped before acknowledging the container batch",
            ))
        })?
    }
}

struct ContainerPlan {
    batches: Vec<arrow_array::RecordBatch>,
    rows: u64,
    bytes: u64,
}

/// Use the container wire only when every operation is an insertion. That
/// wire is additive and each `apply_containers` call is one commit; any clear,
/// delete or range therefore falls back as one ordered mutation batch.
fn container_plan(batch: &Batch) -> Result<Option<ContainerPlan>> {
    let mut patches = Vec::new();
    let mut points = BTreeMap::<(u64, u64), Vec<u16>>::new();
    for op in batch.ops() {
        match op {
            Op::Insert(key, ordinal) => {
                points
                    .entry((*key, ordinal >> 16))
                    .or_default()
                    .push(*ordinal as u16);
            }
            Op::PatchChunk(key, prefix, masks) => {
                let (clear, set) = masks.as_ref();
                if !clear.is_empty() {
                    return Ok(None);
                }
                patches.push((*key, *prefix, set.clone()));
            }
            Op::Remove(..) | Op::DeleteKey(..) | Op::RemoveRange(..) => return Ok(None),
        }
    }
    patches.sort_by_key(|(key, prefix, _)| (*key, *prefix));

    let mut plan = ContainerPlan {
        batches: Vec::new(),
        rows: 0,
        bytes: 0,
    };
    let mut builder = ContainerBatchBuilder::new();
    for (key, prefix, container) in patches {
        push_container(&mut plan, &mut builder, key, prefix, &container)?;
    }
    for ((key, prefix), mut lows) in points {
        lows.sort_unstable();
        lows.dedup();
        let container = Container::from_sorted_vec(lows);
        push_container(&mut plan, &mut builder, key, prefix, &container)?;
    }
    finish_containers(&mut plan, &mut builder)?;
    if plan.rows > yesno_flight::MAX_TRANSACTION_ROWS {
        return Err(invalid(format!(
            "packed Flight batch has {} containers, above the server transaction row limit {}",
            plan.rows,
            yesno_flight::MAX_TRANSACTION_ROWS
        )));
    }
    Ok(Some(plan))
}

fn push_container(
    plan: &mut ContainerPlan,
    builder: &mut ContainerBatchBuilder,
    key: u64,
    prefix: u64,
    container: &Container,
) -> Result<()> {
    if plan.rows >= yesno_flight::MAX_TRANSACTION_ROWS {
        return Err(invalid(format!(
            "packed Flight batch exceeds the server transaction row limit {}",
            yesno_flight::MAX_TRANSACTION_ROWS
        )));
    }
    builder.push(key, prefix, container);
    plan.rows += 1;
    if builder.len() == CONTAINER_BATCH_ROWS {
        finish_containers(plan, builder)?;
    }
    Ok(())
}

fn finish_containers(plan: &mut ContainerPlan, builder: &mut ContainerBatchBuilder) -> Result<()> {
    let Some(batch) = builder
        .finish()
        .map_err(|error| invalid(format!("failed to encode Flight containers: {error}")))?
    else {
        return Ok(());
    };
    let payload = batch
        .column_by_name("payload")
        .and_then(|column| column.as_any().downcast_ref::<BinaryArray>())
        .ok_or_else(|| invalid("Flight container batch has no binary payload column"))?;
    let bytes = payload.value_data().len() as u64;
    let total = plan
        .bytes
        .checked_add(bytes)
        .ok_or_else(|| invalid("Flight container payload size overflowed"))?;
    if total > yesno_flight::MAX_TRANSACTION_CONTAINER_BYTES {
        return Err(invalid(format!(
            "packed Flight batch payload is {total} bytes, above the server transaction limit {}",
            yesno_flight::MAX_TRANSACTION_CONTAINER_BYTES
        )));
    }
    plan.bytes = total;
    plan.batches.push(batch);
    Ok(())
}

pub(super) fn point_mutations(batch: &Batch) -> Result<Vec<Mutation>> {
    let mut mutations = Vec::with_capacity(batch.len());
    for op in batch.ops() {
        match op {
            Op::Insert(key, ordinal) => mutations.push(Mutation::Insert {
                key: *key,
                ordinal: *ordinal,
            }),
            Op::Remove(key, ordinal) => mutations.push(Mutation::Remove {
                key: *key,
                ordinal: *ordinal,
            }),
            Op::RemoveRange(key, lo, hi) => mutations.push(Mutation::RemoveRange {
                key: *key,
                lo: *lo,
                hi: *hi,
            }),
            Op::DeleteKey(key) => mutations.push(Mutation::DeleteKey { key: *key }),
            Op::PatchChunk(key, prefix, masks) => {
                let (clear, set) = masks.as_ref();
                let base = prefix
                    .checked_mul(65_536)
                    .ok_or_else(|| invalid("packed chunk prefix exceeds the ordinal space"))?;
                mutations.extend(clear.iter().map(|low| Mutation::Remove {
                    key: *key,
                    ordinal: base | u64::from(low),
                }));
                mutations.extend(set.iter().map(|low| Mutation::Insert {
                    key: *key,
                    ordinal: base | u64::from(low),
                }));
            }
        }
    }
    Ok(mutations)
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Io(io::Error::new(io::ErrorKind::InvalidData, message.into()))
}

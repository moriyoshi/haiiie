//! Python's in-process adapter for binary and model-bound integer-code indexes.
//!
//! The directory lock belongs to this object. A local index and yesnod cannot
//! open the same database directory concurrently; callers close before handoff.
//! Unfiltered full tiles share forward reads and SIMD scoring even at the
//! default one worker. Single-worker dispatch follows the kernel's CPU feature
//! so the scalar reference path keeps its measured per-query policy.
//! Scaled12 also shares partial tiles of at least eight queries on wide,
//! sufficiently populated indexes; smaller cases keep the existing policy.

mod progressive;

use haiiie_core::{
    CodeRef, Consistency, DocId, Filter, Index, Metric, Score, SetSnapshot, SetStore, YesnoStore,
};
use haiiie_embed::{ResidualModel, Scaled8, Scaled12, ScaledBatchError};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use serde_json::Value;

// The 2026-10-15 default-one-worker Python sweep ( EN e5, k100 )
// qualified batch8 fusion at D384 with 8,192 and 1,002,235 rows, while
// batch8 at D17/64 rows regressed and single-query fusion regressed.
// Use the lowest qualified wide-index size/dimension as conservative
// scope bounds, not as a finely estimated crossover for other geometries.
const SCALED12_SHORT_BATCH_MIN: usize = 8;
const SCALED12_SHORT_DIMS_MIN: usize = 384;
const SCALED12_SHORT_ROWS_MIN: u64 = 8_192;

// One-worker tiles follow the corresponding SIMD capability. Full tiles
// amortize traversal; the scalar batch path has no measured one-worker win.
fn scaled_simd_available(bits: u32) -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        match bits {
            8 => std::arch::is_aarch64_feature_detected!("dotprod"),
            12 => std::arch::is_aarch64_feature_detected!("neon"),
            _ => false,
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = bits;
        false
    }
}

fn runtime(error: impl std::fmt::Display) -> PyErr {
    PyRuntimeError::new_err(error.to_string())
}

fn invalid_filter() -> PyErr {
    PyValueError::new_err("invalid binary filter")
}

fn number(value: &Value) -> PyResult<u64> {
    value.as_u64().ok_or_else(invalid_filter)
}

fn filter(value: &Value) -> PyResult<Filter> {
    let parts = value.as_array().ok_or_else(invalid_filter)?;
    let tag = parts
        .first()
        .and_then(Value::as_str)
        .ok_or_else(invalid_filter)?;
    match (tag, parts.as_slice()) {
        ("all", [_]) => Ok(Filter::All),
        ("none", [_]) => Ok(Filter::None),
        ("term", [_, term]) => Ok(Filter::Term(
            u32::try_from(number(term)?).map_err(|_| invalid_filter())?,
        )),
        ("ids", [_, ids]) => Ok(Filter::Ids(
            ids.as_array()
                .ok_or_else(invalid_filter)?
                .iter()
                .map(|id| number(id).map(DocId))
                .collect::<PyResult<Vec<_>>>()?,
        )),
        ("range", [_, lo, hi]) => Ok(Filter::IdRange(number(lo)?, number(hi)?)),
        ("and", [_, children]) | ("or", [_, children]) => {
            let clauses = children
                .as_array()
                .ok_or_else(invalid_filter)?
                .iter()
                .map(filter)
                .collect::<PyResult<Vec<_>>>()?;
            if tag == "and" {
                Ok(Filter::And(clauses))
            } else {
                Ok(Filter::Or(clauses))
            }
        }
        ("not", [_, child]) => Ok(Filter::Not(Box::new(filter(child)?))),
        _ => Err(invalid_filter()),
    }
}

fn float_rows(bytes: &[u8], count: usize, dims: usize) -> PyResult<Vec<Vec<f32>>> {
    let row_bytes = dims
        .checked_mul(4)
        .ok_or_else(|| PyValueError::new_err("embedding width is too large"))?;
    let expected = count
        .checked_mul(row_bytes)
        .ok_or_else(|| PyValueError::new_err("embedding batch is too large"))?;
    if bytes.len() != expected {
        return Err(PyValueError::new_err(format!(
            "embedding batch needs {expected} bytes, got {}",
            bytes.len()
        )));
    }
    Ok(bytes
        .chunks_exact(row_bytes)
        .map(|row| {
            row.as_chunks::<4>()
                .0
                .iter()
                .map(|word| f32::from_le_bytes(*word))
                .collect()
        })
        .collect())
}

#[pyfunction]
fn fit_scaled8_model(vectors_le: &[u8], count: usize, dims: usize) -> PyResult<Vec<u8>> {
    let vectors = float_rows(vectors_le, count, dims)?;
    let model = Scaled8::fit(dims, vectors.iter().map(Vec::as_slice))
        .map_err(|error| PyValueError::new_err(error.to_string()))?;
    Ok(model.to_bytes())
}

#[pyfunction]
fn fit_scaled12_model(vectors_le: &[u8], count: usize, dims: usize) -> PyResult<Vec<u8>> {
    let vectors = float_rows(vectors_le, count, dims)?;
    let model = Scaled12::fit(dims, vectors.iter().map(Vec::as_slice))
        .map_err(|error| PyValueError::new_err(error.to_string()))?;
    Ok(model.to_bytes())
}

#[pyclass(module = "haiiie._native")]
struct LocalIndex {
    index: Option<Index<YesnoStore>>,
    model: Option<ResidualModel>,
    scaled12: Option<Scaled12>,
    scaled8: Option<Scaled8>,
}

impl LocalIndex {
    fn index(&self) -> PyResult<&Index<YesnoStore>> {
        self.index
            .as_ref()
            .ok_or_else(|| PyRuntimeError::new_err("local index is closed"))
    }
}

#[pymethods]
impl LocalIndex {
    #[new]
    #[pyo3(signature = (path, namespace=1, create_dims=None, model_path=None, scaled12_path=None, scaled8_path=None))]
    fn new(
        path: &str,
        namespace: u8,
        create_dims: Option<u32>,
        model_path: Option<&str>,
        scaled12_path: Option<&str>,
        scaled8_path: Option<&str>,
    ) -> PyResult<Self> {
        if usize::from(model_path.is_some())
            + usize::from(scaled12_path.is_some())
            + usize::from(scaled8_path.is_some())
            > 1
        {
            return Err(PyValueError::new_err("choose one integer-code codec"));
        }
        let model = model_path
            .map(|path| {
                let bytes = std::fs::read(path).map_err(runtime)?;
                ResidualModel::from_bytes(&bytes)
                    .map_err(|error| PyValueError::new_err(error.to_string()))
            })
            .transpose()?;
        let scaled12 = scaled12_path
            .map(|path| {
                let bytes = std::fs::read(path).map_err(runtime)?;
                Scaled12::from_bytes(&bytes)
                    .map_err(|error| PyValueError::new_err(error.to_string()))
            })
            .transpose()?;
        let scaled8 = scaled8_path
            .map(|path| {
                let bytes = std::fs::read(path).map_err(runtime)?;
                Scaled8::from_bytes(&bytes)
                    .map_err(|error| PyValueError::new_err(error.to_string()))
            })
            .transpose()?;
        let store = YesnoStore::open(path).map_err(runtime)?;
        let index = match (
            create_dims,
            model.as_ref(),
            scaled12.as_ref(),
            scaled8.as_ref(),
        ) {
            (Some(512), Some(model), None, None) => {
                Index::create_with_model_id(store, namespace, 512, model.id().as_bytes())
                    .map_err(runtime)?
            }
            (Some(_), Some(_), None, None) => {
                return Err(PyValueError::new_err(
                    "a residual index needs 512 code bits",
                ));
            }
            (Some(bits), None, Some(codec), None) if bits == codec.code_bits() => {
                Index::create_with_model_id(store, namespace, bits, codec.model_id())
                    .map_err(runtime)?
            }
            (Some(_), None, Some(_), None) => {
                return Err(PyValueError::new_err(
                    "scaled12 code width disagrees with embedding width",
                ));
            }
            (Some(bits), None, None, Some(codec)) if bits == codec.code_bits() => {
                Index::create_with_model_id(store, namespace, bits, codec.model_id())
                    .map_err(runtime)?
            }
            (Some(_), None, None, Some(_)) => {
                return Err(PyValueError::new_err(
                    "scaled8 code width disagrees with embedding width",
                ));
            }
            (Some(dims), None, None, None) => {
                Index::create(store, namespace, dims).map_err(runtime)?
            }
            (None, _, _, _) => Index::open(store, namespace).map_err(runtime)?,
            _ => unreachable!("codec choices were validated"),
        };
        if let Some(model) = &model {
            model
                .require_index_meta(index.meta())
                .map_err(|error| PyValueError::new_err(error.to_string()))?;
        } else if let Some(codec) = &scaled12 {
            codec
                .require_index_meta(index.meta())
                .map_err(|error| PyValueError::new_err(error.to_string()))?;
        } else if let Some(codec) = &scaled8 {
            codec
                .require_index_meta(index.meta())
                .map_err(|error| PyValueError::new_err(error.to_string()))?;
        } else if index.meta().model_id.is_some() {
            return Err(PyValueError::new_err(
                "the namespace is model-bound; supply its codec",
            ));
        }
        Ok(Self {
            index: Some(index),
            model,
            scaled12,
            scaled8,
        })
    }

    #[getter]
    fn dims(&self) -> PyResult<u32> {
        Ok(self.index()?.meta().dims)
    }

    fn live_count(&self) -> PyResult<u64> {
        self.index()?.search().count().map_err(runtime)
    }

    #[getter]
    fn embedding_dims(&self) -> PyResult<u32> {
        self.model
            .as_ref()
            .map(ResidualModel::dims)
            .or_else(|| self.scaled12.as_ref().map(|codec| codec.dims() as u32))
            .or_else(|| self.scaled8.as_ref().map(|codec| codec.dims() as u32))
            .ok_or_else(|| PyValueError::new_err("this is a binary index"))
    }

    fn put_batch(&self, rows: Vec<(u64, Vec<u64>, Vec<u32>)>) -> PyResult<usize> {
        let index = self.index()?;
        if self.model.is_some() || self.scaled12.is_some() || self.scaled8.is_some() {
            return Err(PyValueError::new_err(
                "a model-bound index needs embeddings",
            ));
        }
        let count = rows.len();
        let mut writer = index.writer();
        for (id, words, terms) in rows {
            writer
                .put(DocId(id), CodeRef::Dense(&words))
                .map_err(runtime)?;
            for term in terms {
                writer.attr(DocId(id), term).map_err(runtime)?;
            }
        }
        writer.commit().map_err(runtime)?;
        Ok(count)
    }

    fn put_residual_batch(
        &self,
        ids: Vec<u64>,
        vectors_le: &[u8],
        terms: Vec<Vec<u32>>,
    ) -> PyResult<usize> {
        let index = self.index()?;
        let model = self
            .model
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("this is a binary index"))?;
        if ids.len() != terms.len() {
            return Err(PyValueError::new_err(
                "terms must have one list per embedding",
            ));
        }
        let vectors = float_rows(vectors_le, ids.len(), model.dims() as usize)?;
        let borrowed: Vec<_> = vectors.iter().map(Vec::as_slice).collect();
        // The 20-worker COCO rerun encoded 96,903 rows in 0.68-0.91 s,
        // against 8.2 s serial. The batch remains bounded by Python.
        let workers =
            std::thread::available_parallelism().map_or(1, |available| available.get().min(20));
        let codes = model
            .encode_documents(&borrowed, workers)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let rows: Vec<_> = ids
            .iter()
            .copied()
            .zip(codes)
            .map(|(id, code)| (DocId(id), code.to_words()))
            .collect();
        let mut writer = index.writer();
        if !rows.is_empty() {
            if !writer.try_put_residual_tile(&rows).map_err(runtime)? {
                for &(id, ref words) in &rows {
                    writer.put(id, CodeRef::Dense(words)).map_err(runtime)?;
                }
            }
            for (&id, selected) in ids.iter().zip(terms) {
                for term in selected {
                    writer.attr(DocId(id), term).map_err(runtime)?;
                }
            }
            writer.commit().map_err(runtime)?;
        }
        Ok(rows.len())
    }

    fn put_scaled12_batch(
        &self,
        ids: Vec<u64>,
        vectors_le: &[u8],
        terms: Vec<Vec<u32>>,
    ) -> PyResult<usize> {
        let index = self.index()?;
        let codec = self
            .scaled12
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("this is not a scaled12 index"))?;
        if ids.len() != terms.len() {
            return Err(PyValueError::new_err(
                "terms must have one list per embedding",
            ));
        }
        let vectors = float_rows(vectors_le, ids.len(), codec.dims())?;
        let rows: Vec<_> = ids
            .iter()
            .copied()
            .zip(vectors.iter())
            .map(|(id, vector)| {
                codec
                    .encode_document(vector)
                    .map(|code| (DocId(id), code))
                    .map_err(|error| PyValueError::new_err(error.to_string()))
            })
            .collect::<PyResult<_>>()?;
        let mut writer = index.writer();
        if !rows.is_empty() {
            if !writer.try_put_model_tile(&rows).map_err(runtime)? {
                for (id, words) in &rows {
                    writer.put(*id, CodeRef::Dense(words)).map_err(runtime)?;
                }
            }
            for (&id, selected) in ids.iter().zip(terms) {
                for term in selected {
                    writer.attr(DocId(id), term).map_err(runtime)?;
                }
            }
            writer.commit().map_err(runtime)?;
        }
        Ok(rows.len())
    }

    fn put_scaled8_batch(
        &self,
        ids: Vec<u64>,
        vectors_le: &[u8],
        terms: Vec<Vec<u32>>,
    ) -> PyResult<usize> {
        let index = self.index()?;
        let codec = self
            .scaled8
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("this is not a scaled8 index"))?;
        if ids.len() != terms.len() {
            return Err(PyValueError::new_err(
                "terms must have one list per embedding",
            ));
        }
        let vectors = float_rows(vectors_le, ids.len(), codec.dims())?;
        let rows: Vec<_> = ids
            .iter()
            .copied()
            .zip(vectors.iter())
            .map(|(id, vector)| {
                codec
                    .encode_document(vector)
                    .map(|code| (DocId(id), code))
                    .map_err(|error| PyValueError::new_err(error.to_string()))
            })
            .collect::<PyResult<_>>()?;
        let mut writer = index.writer();
        if !rows.is_empty() {
            if !writer.try_put_model_tile(&rows).map_err(runtime)? {
                for (id, words) in &rows {
                    writer.put(*id, CodeRef::Dense(words)).map_err(runtime)?;
                }
            }
            for (&id, selected) in ids.iter().zip(terms) {
                for term in selected {
                    writer.attr(DocId(id), term).map_err(runtime)?;
                }
            }
            writer.commit().map_err(runtime)?;
        }
        Ok(rows.len())
    }

    fn search_residual(
        &self,
        vector_le: &[u8],
        k: usize,
        filter_json: &str,
        threads: usize,
    ) -> PyResult<Vec<(u64, i64)>> {
        let index = self.index()?;
        let model = self
            .model
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("this is a binary index"))?;
        let vectors = float_rows(vector_le, 1, model.dims() as usize)?;
        let selected =
            filter(&serde_json::from_str::<Value>(filter_json).map_err(|_| invalid_filter())?)?;
        let prepared = model
            .prepare_query(&vectors[0])
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let hits = prepared
            .search(index)
            .map_err(|error| PyValueError::new_err(error.to_string()))?
            .k(k)
            .filter(selected)
            .consistency(Consistency::Strict)
            .threads(threads)
            .execute()
            .map_err(runtime)?;
        Ok(hits
            .hits
            .into_iter()
            .map(|hit| (hit.id.get(), hit.score))
            .collect())
    }

    fn search_residual_batch(
        &self,
        vectors_le: &[u8],
        count: usize,
        k: usize,
        filter_json: &str,
        threads: usize,
    ) -> PyResult<Vec<Vec<(u64, i64)>>> {
        let index = self.index()?;
        let model = self
            .model
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("this is a binary index"))?;
        let vectors = float_rows(vectors_le, count, model.dims() as usize)?;
        let selected =
            filter(&serde_json::from_str::<Value>(filter_json).map_err(|_| invalid_filter())?)?;
        // Every query in the batch must read one version, including its filter
        // and forward rows. A failed pinned read fails the batch as a whole.
        let snapshot = index.store().snapshot().map_err(runtime)?;
        vectors
            .iter()
            .map(|vector| {
                let prepared = model
                    .prepare_query(vector)
                    .map_err(|error| PyValueError::new_err(error.to_string()))?;
                let hits = prepared
                    .search(index)
                    .map_err(|error| PyValueError::new_err(error.to_string()))?
                    .k(k)
                    .filter(selected.clone())
                    .consistency(Consistency::Strict)
                    .threads(threads)
                    .execute_on_snapshot(&snapshot)
                    .map_err(runtime)?;
                Ok(hits
                    .hits
                    .into_iter()
                    .map(|hit| (hit.id.get(), hit.score))
                    .collect())
            })
            .collect()
    }

    fn search_scaled12_batch(
        &self,
        vectors_le: &[u8],
        count: usize,
        k: usize,
        filter_json: &str,
        threads: usize,
    ) -> PyResult<Vec<Vec<(u64, i64)>>> {
        let index = self.index()?;
        let codec = self
            .scaled12
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("this is not a scaled12 index"))?;
        let vectors = float_rows(vectors_le, count, codec.dims())?;
        let selected =
            filter(&serde_json::from_str::<Value>(filter_json).map_err(|_| invalid_filter())?)?;
        let snapshot = index.store().snapshot().map_err(runtime)?;
        let prepared: Vec<_> = vectors
            .iter()
            .map(|vector| {
                codec
                    .prepare_query(vector)
                    .map_err(|error| PyValueError::new_err(error.to_string()))
            })
            .collect::<PyResult<_>>()?;
        // Full tiles keep their existing policy. Partial one-worker tiles
        // use only the measured wide-index scope; cardinality reads the same
        // pinned version as the rows, and is skipped for full tiles.
        if matches!(selected, Filter::All)
            && ((prepared.len() > 1 && threads > 1)
                || (prepared.len() >= SCALED12_SHORT_BATCH_MIN
                    && scaled_simd_available(12)
                    && (prepared.len() >= 16
                        || (codec.dims() >= SCALED12_SHORT_DIMS_MIN
                            && snapshot.cardinality(index.keys().live()).map_err(runtime)?
                                >= SCALED12_SHORT_ROWS_MIN))))
        {
            let hits = codec
                .search_batch_on_snapshot(index, &snapshot, &prepared, k, threads)
                .map_err(|error| match error {
                    ScaledBatchError::Model(_) => PyValueError::new_err(error.to_string()),
                    ScaledBatchError::Store(_) => runtime(error),
                })?;
            return Ok(hits
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|hit| (hit.id.get(), hit.score))
                        .collect()
                })
                .collect());
        }
        prepared
            .iter()
            .map(|query| {
                let hits = query
                    .search(index)
                    .map_err(|error| PyValueError::new_err(error.to_string()))?
                    .k(k)
                    .filter(selected.clone())
                    .consistency(Consistency::Strict)
                    .threads(threads)
                    .execute_on_snapshot(&snapshot)
                    .map_err(runtime)?;
                Ok(hits
                    .hits
                    .into_iter()
                    .map(|hit| (hit.id.get(), hit.score))
                    .collect())
            })
            .collect()
    }

    fn search_scaled8_batch(
        &self,
        vectors_le: &[u8],
        count: usize,
        k: usize,
        filter_json: &str,
        threads: usize,
    ) -> PyResult<Vec<Vec<(u64, i64)>>> {
        let index = self.index()?;
        let codec = self
            .scaled8
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("this is not a scaled8 index"))?;
        let vectors = float_rows(vectors_le, count, codec.dims())?;
        let selected =
            filter(&serde_json::from_str::<Value>(filter_json).map_err(|_| invalid_filter())?)?;
        let snapshot = index.store().snapshot().map_err(runtime)?;
        let prepared: Vec<_> = vectors
            .iter()
            .map(|vector| {
                codec
                    .prepare_query(vector)
                    .map_err(|error| PyValueError::new_err(error.to_string()))
            })
            .collect::<PyResult<_>>()?;
        // Sixteen is the scorer's tile width, including a partial tile's
        // unused lanes. Require a full tile until a qualified short-batch
        // sweep establishes a narrower dispatch threshold for this kernel.
        if matches!(selected, Filter::All)
            && prepared.len() >= 16
            && (threads > 1 || scaled_simd_available(8))
        {
            let hits = codec
                .search_batch_on_snapshot(index, &snapshot, &prepared, k, threads)
                .map_err(|error| match error {
                    ScaledBatchError::Model(_) => PyValueError::new_err(error.to_string()),
                    ScaledBatchError::Store(_) => runtime(error),
                })?;
            return Ok(hits
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|hit| (hit.id.get(), hit.score))
                        .collect()
                })
                .collect());
        }
        prepared
            .iter()
            .map(|query| {
                let hits = query
                    .search(index)
                    .map_err(|error| PyValueError::new_err(error.to_string()))?
                    .k(k)
                    .filter(selected.clone())
                    .consistency(Consistency::Strict)
                    .threads(threads)
                    .execute_on_snapshot(&snapshot)
                    .map_err(runtime)?;
                Ok(hits
                    .hits
                    .into_iter()
                    .map(|hit| (hit.id.get(), hit.score))
                    .collect())
            })
            .collect()
    }

    fn delete_batch(&self, ids: Vec<u64>) -> PyResult<usize> {
        let index = self.index()?;
        let count = ids.len();
        let mut writer = index.writer();
        for id in ids {
            writer.delete(DocId(id)).map_err(runtime)?;
        }
        writer.commit().map_err(runtime)?;
        Ok(count)
    }

    fn search(&self, words: Vec<u64>, k: usize, filter_json: &str) -> PyResult<Vec<(u64, i64)>> {
        if self.model.is_some() || self.scaled12.is_some() || self.scaled8.is_some() {
            return Err(PyValueError::new_err(
                "a model-bound index needs an embedding query",
            ));
        }
        let selected =
            filter(&serde_json::from_str::<Value>(filter_json).map_err(|_| invalid_filter())?)?;
        let hits = self
            .index()?
            .search()
            .code(CodeRef::Dense(&words))
            .metric(Metric::Hamming)
            .k(k)
            .filter(selected)
            .consistency(Consistency::Strict)
            .execute()
            .map_err(runtime)?;
        hits.hits
            .into_iter()
            .map(|hit| match hit.score {
                Score::Int(value) => Ok((hit.id.get(), value)),
                _ => Err(PyRuntimeError::new_err(
                    "binary scorer returned a non-integer score",
                )),
            })
            .collect()
    }

    fn checkpoint(&self) -> PyResult<()> {
        self.index()?.store().flush().map_err(runtime)?;
        Ok(())
    }

    fn close(&mut self) {
        self.index.take();
    }
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<LocalIndex>()?;
    module.add_class::<progressive::ProgressiveLocalIndex>()?;
    module.add_function(wrap_pyfunction!(fit_scaled8_model, module)?)?;
    module.add_function(wrap_pyfunction!(fit_scaled12_model, module)?)?;
    Ok(())
}

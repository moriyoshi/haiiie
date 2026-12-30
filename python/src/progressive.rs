//! Python runtime caller of the named exact HIGH8/LOW4 format. The packed
//! LocalIndex remains independent; callers explicitly select progressive=True.
use super::*;
use haiiie_embed::ProgressiveScaled12;
fn codec_error(error: ScaledBatchError) -> PyErr {
    match error {
        ScaledBatchError::Model(_) => PyValueError::new_err(error.to_string()),
        ScaledBatchError::Store(_) => runtime(error),
    }
}
#[pyclass(module = "haiiie._native")]
pub(super) struct ProgressiveLocalIndex {
    index: Option<ProgressiveScaled12<YesnoStore>>,
}
impl ProgressiveLocalIndex {
    fn index(&self) -> PyResult<&ProgressiveScaled12<YesnoStore>> {
        self.index
            .as_ref()
            .ok_or_else(|| PyRuntimeError::new_err("local index is closed"))
    }
}
#[pymethods]
impl ProgressiveLocalIndex {
    #[new]
    fn new(path: &str, model_path: &str, namespace: u8, create: bool) -> PyResult<Self> {
        let model = Scaled12::from_bytes(&std::fs::read(model_path).map_err(runtime)?)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let store = YesnoStore::open(path).map_err(runtime)?;
        let index = if create {
            ProgressiveScaled12::create(store, namespace, model)
        } else {
            ProgressiveScaled12::open(store, namespace, model)
        }
        .map_err(codec_error)?;
        Ok(Self { index: Some(index) })
    }
    #[getter]
    fn embedding_dims(&self) -> PyResult<u32> {
        Ok(self.index()?.model().dims() as u32)
    }
    #[getter]
    fn dims(&self) -> PyResult<u32> {
        Ok(self.index()?.model().code_bits())
    }
    fn live_count(&self) -> PyResult<u64> {
        self.index()?.len().map_err(runtime)
    }
    fn checkpoint(&self) -> PyResult<()> {
        self.index()?.store().flush().map_err(runtime)
    }
    fn close(&mut self) {
        self.index = None;
    }
    fn put_scaled12_batch(
        &self,
        ids: Vec<u64>,
        vectors_le: &[u8],
        terms: Vec<Vec<u32>>,
    ) -> PyResult<usize> {
        let index = self.index()?;
        if ids.len() != terms.len() {
            return Err(PyValueError::new_err(
                "terms must have one list per embedding",
            ));
        }
        let vectors = float_rows(vectors_le, ids.len(), index.model().dims())?;
        let rows: Vec<_> = vectors
            .iter()
            .map(|v| index.model().encode_document(v).map_err(runtime))
            .collect::<PyResult<_>>()?;
        let mut writer = index.writer();
        for ((id, words), selected) in ids.iter().zip(rows.iter()).zip(terms) {
            writer.put(DocId(*id), words).map_err(runtime)?;
            for term in selected {
                writer.attr(DocId(*id), term).map_err(runtime)?;
            }
        }
        writer.commit().map_err(runtime)?;
        Ok(ids.len())
    }
    fn delete_batch(&self, ids: Vec<u64>) -> PyResult<usize> {
        let index = self.index()?;
        let mut writer = index.writer();
        for &id in &ids {
            writer.delete(DocId(id)).map_err(runtime)?;
        }
        writer.commit().map_err(runtime)?;
        Ok(ids.len())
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
        let vectors = float_rows(vectors_le, count, index.model().dims())?;
        let selected =
            filter(&serde_json::from_str::<Value>(filter_json).map_err(|_| invalid_filter())?)?;
        let queries: Vec<_> = vectors
            .iter()
            .map(|v| index.model().prepare_query(v).map_err(runtime))
            .collect::<PyResult<_>>()?;
        let found = index
            .search(&queries)
            .k(k)
            .threads(threads)
            .filter(selected)
            .execute()
            .map_err(runtime)?;
        Ok(found
            .hits
            .into_iter()
            .map(|q| q.into_iter().map(|h| (h.id.0, h.score)).collect())
            .collect())
    }
}

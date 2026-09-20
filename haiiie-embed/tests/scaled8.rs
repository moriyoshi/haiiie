//! Scale-model serialization and persisted exact integer scoring.

use haiiie_core::{CodeRef, DocId, Filter, Index, RowScorer, SetStore, YesnoStore};
use haiiie_embed::{Scaled8, Scaled8Error};
use haiiie_testkit::MemStore;

fn fixture() -> (Scaled8, Vec<Vec<f32>>) {
    let documents: Vec<Vec<f32>> = (0..55)
        .map(|id| {
            (0..11)
                .map(|dimension| ((id * 13 + dimension * 7) % 67) as f32 - 33.0)
                .collect()
        })
        .collect();
    let model = Scaled8::fit(11, documents.iter().map(Vec::as_slice)).expect("fit");
    (model, documents)
}

#[test]
fn signed_byte_rows_match_independent_integer_dot_across_word_boundaries() {
    for dims in 1..65 {
        let document: Vec<f32> = (0..dims)
            .map(|i| ((i * 47 + 7) % 43) as f32 - 21.0)
            .collect();
        let query: Vec<f32> = (0..dims)
            .map(|i| ((i * 31 + 3) % 37) as f32 - 19.0)
            .collect();
        let model = Scaled8::fit(dims, [document.as_slice()]).expect("fit");
        let encoded = model.encode_document(&document).expect("encode");
        let prepared = model.prepare_query(&query).expect("query");
        assert_eq!(prepared.weights().len(), dims);
        let bytes = model.to_bytes();
        let ranges: Vec<f64> = bytes[12..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|word| u64::from_le_bytes(*word) as f64 / 4_294_967_296.0)
            .collect();
        let doc_norm = document
            .iter()
            .map(|&x| f64::from(x).powi(2))
            .sum::<f64>()
            .sqrt();
        let query_norm = query
            .iter()
            .map(|&x| f64::from(x).powi(2))
            .sum::<f64>()
            .sqrt();
        let expected: i64 = (0..dims)
            .map(|i| {
                let code = ((f64::from(document[i]) / doc_norm / ranges[i]).clamp(-1.0, 1.0)
                    * 127.0)
                    .round_ties_even() as i64;
                let weight = (f64::from(query[i]) / query_norm * ranges[i] / 127.0
                    * 1_000_000_000.0)
                    .round_ties_even() as i64;
                code * weight
            })
            .sum();
        let expected_weights: Vec<i64> = (0..dims)
            .map(|i| {
                (f64::from(query[i]) / query_norm * ranges[i] / 127.0 * 1_000_000_000.0)
                    .round_ties_even() as i64
            })
            .collect();
        assert_eq!(prepared.weights(), expected_weights, "width {dims}");
        assert_eq!(prepared.score(&encoded), expected, "width {dims}");
    }
}

#[test]
fn fit_roundtrip_and_bad_inputs() {
    let (model, documents) = fixture();
    let restored = Scaled8::from_bytes(&model.to_bytes()).expect("parse");
    assert_eq!(restored.model_id(), model.model_id());
    assert_eq!(restored.code_bits(), 88);
    assert_eq!(
        restored.encode_document(&documents[0]),
        model.encode_document(&documents[0])
    );
    assert_eq!(
        Scaled8::fit(3, std::iter::empty::<&[f32]>()).unwrap_err(),
        Scaled8Error::EmptyFit
    );
    assert_eq!(
        model.encode_document(&[0.0; 11]),
        Err(Scaled8Error::ZeroNorm)
    );
    assert_eq!(
        model.prepare_query(&[f32::NAN; 11]).unwrap_err(),
        Scaled8Error::NonFinite
    );
    let mut bad = model.to_bytes();
    bad[12..20].copy_from_slice(&0u64.to_le_bytes());
    assert_eq!(
        Scaled8::from_bytes(&bad).unwrap_err(),
        Scaled8Error::CorruptModel
    );
    assert_eq!(
        Scaled8::from_bytes(&model.to_bytes()[..12]).unwrap_err(),
        Scaled8Error::CorruptModel
    );
}

#[test]
fn persisted_rows_match_independent_integer_dot_and_model_identity() {
    let (model, documents) = fixture();
    let dir = tempfile::tempdir().expect("directory");
    let index = Index::create_with_model_id(
        YesnoStore::open(dir.path()).expect("store"),
        7,
        model.code_bits(),
        model.model_id(),
    )
    .expect("create");
    let rows: Vec<_> = documents
        .iter()
        .enumerate()
        .map(|(i, vector)| {
            (
                DocId(i as u64),
                model.encode_document(vector).expect("encode"),
            )
        })
        .collect();
    let mut writer = index.writer();
    for &(id, ref row) in &rows {
        writer.put(id, CodeRef::Dense(row)).expect("put");
    }
    writer.attr(DocId(3), 9).expect("term");
    writer.commit().expect("commit");
    index.store().flush().expect("checkpoint");
    drop(index);

    let reopened = Index::open(YesnoStore::open(dir.path()).expect("store"), 7).expect("index");
    model.require_index_meta(reopened.meta()).expect("identity");
    let query = model.prepare_query(&documents[13]).expect("query");
    let mut expected: Vec<_> = rows
        .iter()
        .map(|(id, words)| (*id, query.score(words)))
        .collect();
    expected.sort_by_key(|(id, score)| (std::cmp::Reverse(*score), *id));
    let hits = query
        .search(&reopened)
        .expect("bound")
        .k(rows.len())
        .execute()
        .expect("search");
    assert_eq!(
        hits.hits
            .iter()
            .map(|hit| (hit.id, hit.score))
            .collect::<Vec<_>>(),
        expected
    );
    let filtered = query
        .search(&reopened)
        .expect("bound")
        .filter(Filter::Term(9))
        .execute()
        .expect("filtered");
    assert_eq!(filtered.hits.len(), 1);
    assert_eq!(filtered.hits[0].id, DocId(3));
    let other = Scaled8::fit(11, documents[1..].iter().map(Vec::as_slice)).expect("other fit");
    assert_eq!(
        other.require_index_meta(reopened.meta()),
        Err(Scaled8Error::IndexMismatch)
    );
    assert_eq!(
        other
            .prepare_query(&documents[0])
            .expect("query")
            .search(&reopened)
            .err(),
        Some(Scaled8Error::IndexMismatch)
    );
}

#[test]
fn fused_batch_matches_individual_queries_across_byte_tails_deletes_and_reopen() {
    for dims in [7, 8, 9, 17] {
        let documents: Vec<Vec<f32>> = (0..515)
            .map(|id| {
                (0..dims)
                    .map(|coordinate| ((id * 17 + coordinate * 29) % 43) as f32 - 21.0)
                    .collect()
            })
            .collect();
        let model = Scaled8::fit(dims, documents.iter().map(Vec::as_slice)).expect("fit");
        let dir = tempfile::tempdir().expect("directory");
        let index = Index::create_with_model_id(
            YesnoStore::open(dir.path()).expect("store"),
            7,
            model.code_bits(),
            model.model_id(),
        )
        .expect("create");
        let mut writer = index.writer();
        for (id, document) in documents.iter().enumerate() {
            let code = model.encode_document(document).expect("encode");
            writer
                .put(DocId(id as u64), CodeRef::Dense(&code))
                .expect("put");
        }
        writer.commit().expect("commit");
        let mut writer = index.writer();
        for id in (0..515).step_by(7) {
            writer.delete(DocId(id)).expect("delete");
        }
        writer.commit().expect("delete commit");
        let replacement = model.encode_document(&documents[501]).expect("encode");
        let mut writer = index.writer();
        writer
            .put(DocId(21), CodeRef::Dense(&replacement))
            .expect("re-add");
        writer
            .put(DocId(65_539), CodeRef::Dense(&replacement))
            .expect("distant add");
        writer.commit().expect("re-add commit");
        index.store().flush().expect("checkpoint");
        drop(index);

        let reopened =
            Index::open(YesnoStore::open(dir.path()).expect("store"), 7).expect("reopen");
        let queries: Vec<_> = (0..17)
            .map(|i| model.prepare_query(&documents[i * 13]).expect("query"))
            .collect();
        let snapshot = reopened.store().snapshot().expect("snapshot");
        for k in [0, 1, 30, 600] {
            let batch = model
                .search_batch_on_snapshot(&reopened, &snapshot, &queries, k, 8)
                .expect("fused batch");
            for (i, query) in queries.iter().enumerate() {
                let individual = query
                    .search(&reopened)
                    .expect("bound")
                    .k(k)
                    .threads(8)
                    .execute_on_snapshot(&snapshot)
                    .expect("individual");
                assert_eq!(batch[i], individual.hits, "dims {dims}, k {k}, query {i}");
            }
        }
        assert_eq!(
            model
                .search_batch_on_snapshot(&reopened, &snapshot, &[], 10, 8)
                .expect("empty batch"),
            Vec::<Vec<haiiie_core::RowHit>>::new()
        );
        let mut one_hot = vec![0.0f32; dims];
        one_hot[0] = 1.0;
        let other = Scaled8::fit(dims, [one_hot.as_slice()]).expect("other fit");
        assert_ne!(other.model_id(), model.model_id());
        let wrong_query = other.prepare_query(&documents[0]).expect("query");
        assert!(
            model
                .search_batch_on_snapshot(&reopened, &snapshot, &[wrong_query], 10, 8)
                .is_err()
        );
    }
}

#[test]
fn fused_batch_uses_addressed_reads_without_lanes() {
    let dims = 384;
    let docs: Vec<Vec<f32>> = (0..241)
        .map(|id| {
            (0..dims)
                .map(|coordinate| ((id * 13 + coordinate * 7) % 61) as f32 - 30.0)
                .collect()
        })
        .collect();
    let model = Scaled8::fit(dims, docs.iter().map(Vec::as_slice)).expect("fit");
    let index =
        Index::create_with_model_id(MemStore::new(), 9, model.code_bits(), model.model_id())
            .expect("create");
    let mut writer = index.writer();
    for (id, vector) in docs.iter().enumerate() {
        let row = model.encode_document(vector).expect("encode");
        writer
            .put(DocId(id as u64), CodeRef::Dense(&row))
            .expect("put");
    }
    writer.commit().expect("commit");
    let snap = index.store().snapshot().expect("snapshot");
    let queries: Vec<_> = (0..17)
        .map(|i| model.prepare_query(&docs[i * 7]).expect("query"))
        .collect();
    let batch = model
        .search_batch_on_snapshot(&index, &snap, &queries, 20, 8)
        .expect("batch");
    for (i, query) in queries.iter().enumerate() {
        let individual = query
            .search(&index)
            .expect("bound")
            .k(20)
            .execute_on_snapshot(&snap)
            .expect("individual");
        assert_eq!(batch[i], individual.hits, "query {i}");
    }
}

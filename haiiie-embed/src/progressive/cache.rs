//! Query-owned LOW rows in coarse-rank slots. Source visits are sorted by ID
//! and grouped by native prefix. No Container, descriptor or source slice escapes.
use super::search::{Data, View};
use super::*;
pub(super) struct Rows {
    bases: Vec<usize>,
    rows: Vec<[u64; LOW_WORDS]>,
}
impl Rows {
    pub fn gather(
        snap: &View<'_>,
        key: u64,
        ranked: &[Vec<(Reverse<i64>, DocId)>],
        budget: usize,
        stats: &mut ProgressiveStats,
    ) -> haiiie_core::Result<Self> {
        let total = ranked.iter().map(|q| q.len().min(budget)).sum();
        let mut out = Self {
            bases: Vec::with_capacity(ranked.len() + 1),
            rows: vec![[0; LOW_WORDS]; total],
        };
        let mut tasks = Vec::with_capacity(total);
        for query in ranked {
            out.bases.push(tasks.len());
            for &(_, id) in query.iter().take(budget) {
                tasks.push((id.0, tasks.len()));
            }
        }
        out.bases.push(total);
        if tasks.is_empty() {
            return Ok(out);
        }
        tasks.sort_unstable();
        let lo = tasks[0].0 / 42;
        let hi = tasks.last().unwrap().0 / 42 + 1;
        let mut batches = snap.open_prefix_batches(&[key], lo, hi)?;
        let mut data = if batches.is_some() {
            None
        } else {
            Some(Data::new(snap, key, lo, hi)?)
        };
        // Mirrors upstream's maximum batch; the actual advertised cap may be smaller.
        let mut scratch = [0; 64];
        let mut prepared_end = 0;
        let mut begin = 0;
        while begin < tasks.len() {
            if let Some(cursor) = &mut batches
                && begin == prepared_end
            {
                let limit = cursor.prefix_batch_limit().min(scratch.len());
                if limit == 0 {
                    return Err(invalid("zero prefix batch cap"));
                }
                let mut count = 0;
                let mut scan = begin;
                while scan < tasks.len() && count < limit {
                    let p = tasks[scan].0 / 42;
                    scratch[count] = p;
                    count += 1;
                    while scan < tasks.len() && tasks[scan].0 / 42 == p {
                        scan += 1;
                    }
                }
                cursor.prepare_prefix_batch(&scratch[..count])?;
                prepared_end = scan;
            }
            let prefix = tasks[begin].0 / 42;
            let mut end = begin + 1;
            while end < tasks.len() && tasks[end].0 / 42 == prefix {
                end += 1;
            }
            stats.low_prefixes += 1;
            let mut copy = |words: &BlockMask| {
                for &(id, target) in &tasks[begin..end] {
                    let slot = (id % 42) as usize;
                    out.rows[target]
                        .copy_from_slice(&words[slot * LOW_WORDS..(slot + 1) * LOW_WORDS]);
                }
            };
            if let Some(cursor) = &mut batches {
                cursor.with_prefix_block(0, prefix, &mut copy)?;
            } else {
                data.as_mut().unwrap().visit(prefix, &mut copy)?;
            }
            begin = end;
        }
        Ok(out)
    }
    pub fn row(&self, q: usize, rank: usize) -> &[u64; LOW_WORDS] {
        assert!(rank < self.bases[q + 1] - self.bases[q]);
        &self.rows[self.bases[q] + rank]
    }
}

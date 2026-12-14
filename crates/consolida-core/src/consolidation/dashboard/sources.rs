//! Source mention under each visual (DESIGN §6.3): versions and import
//! batches behind the figures of a request.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::super::dataset::Prepared;
use super::super::rows::Query;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SourceInfo {
    pub versions: Vec<String>,
    /// Number of imported lines read.
    pub lines: u32,
    pub batch_count: u32,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub first_batch: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub last_batch: Option<i64>,
}

/// Facts of the query's versions, months and perimeter.
pub(crate) fn collect(data: &Prepared, q: &Query) -> SourceInfo {
    let mut batches = BTreeSet::new();
    let mut lines: u32 = 0;
    for f in &data.facts {
        if !q.versions.contains(&f.version) {
            continue;
        }
        let (from, to) = q.window(f.version, (q.from, q.to));
        if f.period < from || f.period > to {
            continue;
        }
        if !q.bu_in.get(f.bu as usize).copied().unwrap_or(false) {
            continue;
        }
        lines = lines.saturating_add(1);
        if let Some(src) = data.sources.get(f.src as usize) {
            batches.insert(src.batch);
        }
    }
    SourceInfo {
        versions: q.version_codes.clone(),
        lines,
        batch_count: u32::try_from(batches.len()).unwrap_or(u32::MAX),
        first_batch: batches.first().copied(),
        last_batch: batches.last().copied(),
    }
}

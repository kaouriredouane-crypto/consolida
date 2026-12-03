//! Imported data (ARCHITECTURE §3.3): import batches and amount facts.
//! Every fact keeps its batch, sheet row and source account (EX-I14).

use serde::{Deserialize, Serialize};

/// Summary of what a batch wrote, shown in the list of imports.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BatchSummary {
    pub versions: Vec<String>,
    pub entities: Vec<String>,
    pub bus: Vec<String>,
    pub periods: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total_cents: i64,
    /// Facts of earlier batches replaced (mode `REPLACE`).
    pub replaced: u32,
    /// Facts « à classer » (no group account).
    pub to_classify: u32,
}

/// An import batch (EX-I12, EX-I14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportBatch {
    /// Assigned by the store.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub id: i64,
    /// `AMOUNTS` (budget, actuals, landing).
    pub kind: String,
    pub file_name: String,
    pub file_sha256: String,
    pub sheet: String,
    /// `ADD` or `REPLACE`.
    pub mode: String,
    pub rows_read: u32,
    pub facts: u32,
    /// `ACTIVE` or `CANCELLED`.
    pub status: String,
    pub created_at: String,
    pub created_by: String,
    pub cancelled_at: Option<String>,
    pub cancelled_by: Option<String>,
    pub summary: BatchSummary,
}

/// A fact as written by an import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NewFact {
    pub version: String,
    pub entity: String,
    pub bu: String,
    /// Group account; `None` for a line « à classer ».
    pub account: Option<String>,
    /// `AAAA-MM`.
    pub period: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
    pub partner: Option<String>,
    pub source_code: String,
    pub source_label: String,
    /// Row of the source sheet (from 1).
    pub row: u32,
}

/// A stored fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Fact {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub id: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub batch: i64,
    #[serde(flatten)]
    #[cfg_attr(feature = "ts", ts(flatten))]
    pub data: NewFact,
    /// Batch that replaced this fact (mode `REPLACE`), if any.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub superseded_by: Option<i64>,
}

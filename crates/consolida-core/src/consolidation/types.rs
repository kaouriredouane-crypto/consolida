//! Request and result types of the consolidation engine (IPC contract).

use serde::{Deserialize, Serialize};

/// Line codes that are not accounts of the group chart.
pub const LINE_IC_DIFF: &str = "IC_DIFF";
pub const LINE_ALLOCATED: &str = "ALLOCATED";
/// Family / rubric value of the system lines.
pub const SYSTEM: &str = "SYSTEM";

/// What to consolidate (EX-C01).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Perimeter {
    Holding,
    Entities {
        codes: Vec<String>,
    },
    Bus {
        codes: Vec<String>,
    },
    /// Saved group of entities (EX-P05).
    Group {
        code: String,
    },
    /// Every BU carrying a value of a transverse axis.
    Axis {
        axis: String,
        value: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ConsolidationMode {
    /// Plain sum (« agrégation brute »).
    Aggregated,
    /// With intragroup eliminations (EX-C02).
    Consolidated,
}

/// How two versions of different fiscal years are compared.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Alignment {
    /// Each version on its own fiscal year: month 1 with month 1 (default).
    #[default]
    FiscalYear,
    /// Both versions on the same calendar months.
    Calendar,
}

impl Alignment {
    /// Version the requested months belong to, for [`ConsolidationRequest::align_to`].
    pub(crate) fn anchor(self, version: &str) -> Option<String> {
        match self {
            Self::FiscalYear => Some(version.to_owned()),
            Self::Calendar => None,
        }
    }
}

/// Grouping dimension of the cells.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Dim {
    /// Leaf account (or a system line).
    Account,
    /// Level-1 ancestor of the account.
    Rubric,
    /// Management family of the account.
    Family,
    Entity,
    Bu,
    /// Calendar month `AAAA-MM`.
    Period,
    /// Value of a transverse axis (`""` when the BU has none).
    Axis {
        code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ConsolidationRequest {
    pub perimeter: Perimeter,
    /// First and last calendar months, `AAAA-MM`, inclusive (EX-C30).
    pub from: String,
    pub to: String,
    pub versions: Vec<String>,
    pub mode: ConsolidationMode,
    /// Step-down allocation of support BUs (EX-C22).
    pub allocation: bool,
    pub dims: Vec<Dim>,
    /// Version whose months are requested (it may be absent from
    /// `versions`): every version is read on the same months of its own
    /// fiscal year (shifted by 12 months per year of difference). `None`:
    /// every version is read on the requested calendar months.
    #[serde(default)]
    pub align_to: Option<String>,
}

/// One cell: the values of the dimensions and one amount per version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Cell {
    pub key: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number[]"))]
    pub values: Vec<i64>,
}

/// Coverage of the margin (EX-C20, EX-C21), for one version.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MarginCoverage {
    pub version: String,
    /// BUs with income and charges (the margin is computed on them only).
    pub complete: Vec<String>,
    pub charges_only: Vec<String>,
    pub revenue_only: Vec<String>,
    /// BUs of the perimeter without any amount.
    pub empty: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub margin_complete_scope: i64,
    /// « Coûts non affectés »: charges of the BUs with charges only.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unallocated_costs: i64,
    /// « Produits non appariés »: income of the BUs with income only.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unmatched_revenue: i64,
    /// Margin of the complete BUs once the allocations are received.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub margin_after_allocation: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ReciprocityStatus {
    Matched,
    WithinThreshold,
    OverThreshold,
}

/// One line of the reciprocity table (EX-C11), over the requested months.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReciprocityRow {
    pub version: String,
    /// Entity declaring the income (A → B).
    pub seller: String,
    pub buyer: String,
    /// Income declared by the seller towards the buyer.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub revenue: i64,
    /// Charge declared by the buyer towards the seller (positive).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub charge: i64,
    /// `revenue − charge`: put on the line « Écart de réciprocité ».
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap: i64,
    /// Amount eliminated on both sides.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub eliminated: i64,
    pub status: ReciprocityStatus,
    /// Months with a gap.
    pub gap_periods: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AllocationShare {
    pub bu: String,
    /// Weight used (cents of income, driver hundredths, or basis points).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub weight: i64,
    /// Share received, signed by impact on the result.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

/// One step of the cascade (EX-C22), for one version and the whole range
/// (or one month when the cells are split by period).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AllocationStep {
    pub version: String,
    pub key: String,
    pub order: u32,
    pub method: String,
    pub source_bu: String,
    /// `""` for the whole range, else the month.
    pub period: String,
    /// Net result of the source BU that is allocated (negative for a cost).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
    pub shares: Vec<AllocationShare>,
    /// Message key when the step could not allocate (empty key…).
    pub warning: Option<String>,
}

/// Something the user must know about the figures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum EngineWarning {
    /// No rate for that month: the closest known rate was used.
    RateFallback {
        from: String,
        to: String,
        rate_type: String,
        period: String,
        used_period: String,
    },
    /// No rate at all: the amounts of that currency are left out.
    RateMissing {
        from: String,
        to: String,
        rate_type: String,
        period: String,
    },
    /// An allocation key had no weight: the amount stays at the source.
    EmptyKey { key: String, version: String },
}

/// Lines « à classer » (imported without a group account), left out of the
/// figures and counted here so that they are never forgotten.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ToClassify {
    pub lines: u32,
    /// Sum of the amounts as imported (sign unknown without an account).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ResultCube {
    pub currency: String,
    pub versions: Vec<String>,
    pub dims: Vec<Dim>,
    pub periods: Vec<String>,
    /// Result (income − charges) of the perimeter, per version.
    #[cfg_attr(feature = "ts", ts(type = "number[]"))]
    pub totals: Vec<i64>,
    pub cells: Vec<Cell>,
    pub coverage: Vec<MarginCoverage>,
    pub reciprocity: Vec<ReciprocityRow>,
    pub allocations: Vec<AllocationStep>,
    pub warnings: Vec<EngineWarning>,
    pub to_classify: ToClassify,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DrillRequest {
    pub query: ConsolidationRequest,
    pub version: String,
    /// Values of the cell, one per dimension of the query.
    pub key: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Origin {
    /// An imported fact.
    Fact,
    /// Elimination of a reconciled intragroup flow.
    Elimination,
    /// Reciprocity gap moved to the line « Écart de réciprocité ».
    IcReclass,
    AllocatedIn,
    AllocatedOut,
}

/// Exchange rate applied to a line (CLAUDE.md §6.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct FxRef {
    pub from: String,
    pub to: String,
    pub rate_type: String,
    /// Month of the rate actually used.
    pub period: String,
    /// Decimal as text.
    pub rate: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DrillLine {
    pub origin: Origin,
    pub entity: String,
    pub bu: String,
    pub line: String,
    pub period: String,
    /// Signed by impact on the result, in the consolidation currency.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
    /// Imported amount, in the entity currency (facts only).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub source_cents: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub fact: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub batch: Option<i64>,
    pub row: Option<u32>,
    pub source_code: String,
    pub source_label: String,
    pub partner: Option<String>,
    pub fx: Option<FxRef>,
    /// Allocation key, for allocated lines.
    pub key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DrillResult {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    pub count: u32,
    /// First lines, largest amounts first (at most 500).
    pub lines: Vec<DrillLine>,
}

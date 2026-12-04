//! Dashboards (PRD §8): the executive summary (EX-D01) and the income
//! statement by intermediate balances (EX-D02), computed on top of the
//! consolidation engine so that every figure can be drilled down to its
//! imported lines (EX-D10). The interface only formats what is returned
//! here (CLAUDE.md C6), including the generated message titles (DESIGN §6).

mod message;
mod sources;
mod statement;
mod summary;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

pub use message::{Headline, HeadlineParam};
pub use sources::SourceInfo;
pub use statement::{pnl_statement, PnlStatement, StatementFigures, StatementKind, StatementRow};
pub use summary::{
    summary_report, BridgeStep, BridgeStepKind, IndicatorUnit, KpiCard, SummaryReport, TopVariance,
};

use super::types::{ConsolidationMode, ConsolidationRequest, Dim, Perimeter};

/// Common filters of the dashboards (EX-D00).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DashboardRequest {
    pub perimeter: Perimeter,
    /// Months analysed, `AAAA-MM`, inclusive (a month, the year to date,
    /// the year or a free range).
    pub from: String,
    pub to: String,
    /// The basis (budget…) and what is compared with it (actual…).
    pub reference: String,
    pub compare: String,
    /// Actual of the previous year (N-1), read twelve months earlier.
    pub prior: Option<String>,
    /// Months of the fiscal year: full-year landing and the 12-month
    /// sparklines.
    pub fiscal_from: String,
    pub fiscal_to: String,
    pub mode: ConsolidationMode,
    pub allocation: bool,
}

impl DashboardRequest {
    pub(crate) fn query(&self, versions: Vec<String>, dims: Vec<Dim>) -> ConsolidationRequest {
        ConsolidationRequest {
            perimeter: self.perimeter.clone(),
            from: self.from.clone(),
            to: self.to.clone(),
            versions,
            mode: self.mode,
            allocation: self.allocation,
            dims,
        }
    }
}

/// Intermediate balances (« soldes intermédiaires de gestion ») in order:
/// each one adds the families listed (and the system lines placed among
/// them) to the previous one.
pub const BALANCES: [(&str, &[&str]); 5] = [
    (
        "VALUE_ADDED",
        &["REVENUE", "OTHER_INCOME", "PURCHASES", "EXTERNAL"],
    ),
    ("EBITDA", &["TAXES", "PERSONNEL"]),
    ("OPERATING_RESULT", &["DEPRECIATION", "OTHER_EXPENSES"]),
    ("CURRENT_RESULT", &["FINANCIAL"]),
    ("NET_RESULT", &["NON_RECURRING", "INCOME_TAX"]),
];

/// System line shown right after a family.
pub(crate) fn system_after(family: &str) -> Option<&'static str> {
    match family {
        "OTHER_INCOME" => Some(super::LINE_IC_DIFF),
        "OTHER_EXPENSES" => Some(super::LINE_ALLOCATED),
        _ => None,
    }
}

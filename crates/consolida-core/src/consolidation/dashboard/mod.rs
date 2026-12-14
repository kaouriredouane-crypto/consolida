//! Dashboards (PRD §8): the executive summary (EX-D01), the income
//! statement by intermediate balances (EX-D02), the variance cascade
//! (EX-D03), the heat map (EX-D04), the trends (EX-D05), the transverse
//! axes (EX-D06) and the data controls (EX-D09), computed on top of the
//! consolidation engine so that every figure can be drilled down to its
//! imported lines (EX-D10). The interface only formats what is returned
//! here (CLAUDE.md C6), including the generated message titles (DESIGN §6).

mod axes;
mod bridge;
mod controls;
mod flows;
mod heatmap;
mod kpi_context;
mod kpi_detail;
mod kpi_figures;
mod kpi_library;
mod kpis;
mod lines;
mod message;
mod sources;
mod statement;
mod summary;
mod trends;
mod views;

#[cfg(test)]
mod analytics_tests;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

pub use axes::{axis_report, AxisFigures, AxisReport, AxisRequest, AxisRow};
pub use bridge::{bridge_report, BridgeReport, BridgeRequest, BridgeTarget, BridgeVpm};
pub use controls::{data_controls, ControlStatus, DataControls};
pub use flows::{FlowLink, ResultFlows, FLOW_INCOME};
pub use heatmap::{
    heatmap_report, HeatRow, HeatStatus, HeatmapCell, HeatmapReport, HeatmapRequest, HeatmapRows,
};
pub use kpi_context::KpiTargetStatus;
pub use kpi_detail::{
    kpi_detail, kpi_preview, KpiDetail, KpiDetailRequest, KpiDetailRow, KpiPreview, KpiPreviewRequest,
};
pub use kpi_library::{
    DefaultGroup, KpiDirection, LibraryKpi, SectorKpiUnit, ALL_SECTORS, DEFAULT_GROUPS, LIBRARY,
    PER_UNIT_CODES, QUANTITY_CODES,
};
pub use kpis::{kpi_report, KpiReport, KpiSection, KpiValue};
pub use lines::{line_report, LineAxis, LineFigures, LineMonth, LineReport, LineReportRequest, LineRow};
pub use message::{Headline, HeadlineParam};
pub use sources::SourceInfo;
pub use statement::{pnl_statement, PnlStatement, StatementFigures, StatementKind, StatementRow};
pub use summary::{
    summary_report, BridgeStep, BridgeStepKind, IndicatorUnit, KpiCard, SummaryReport, TopVariance,
};
pub use trends::{
    trend_report, LandingFigure, TrendLanding, TrendMonth, TrendReport, TrendRequest, TrendSeries,
};

pub use views::{
    validate_spec, view_report, ViewColumn, ViewColumns, ViewMeasure, ViewRequest, ViewResult, ViewRow,
    ViewSpec, ViewVisual, MAX_VIEW_ROWS,
};

use super::types::{Alignment, ConsolidationMode, ConsolidationRequest, Dim, Perimeter};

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
    /// The analysed months belong to `compare`; by default the reference
    /// is read on the same months of its own fiscal year.
    #[serde(default)]
    pub alignment: Alignment,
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
            align_to: self.alignment.anchor(&self.compare),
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

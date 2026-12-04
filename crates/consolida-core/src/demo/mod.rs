//! Demo data of the fictitious holding « Groupe Atlas Éducation & Santé »
//! (ARCHITECTURE §11, PRD EX-F05) and the view models of the clickable
//! mock-up (phase 0 bis). Deterministic: the same snapshot every time.

pub mod data;
pub mod facts;
pub mod import;
pub mod pedagogy;
pub mod pedagogy_models;
mod rng;
pub mod views;

use serde::{Deserialize, Serialize};

use facts::{Cube, CURRENT_FY, LAST_ACTUAL_MONTH};

/// Everything the mock-up displays, computed by the core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DemoSnapshot {
    /// First and last month of the year-to-date period (`AAAA-MM`).
    pub period_start: String,
    pub period_end: String,
    /// The 12 rolling months of the sparklines.
    pub rolling_periods: Vec<String>,
    pub structure: views::Structure,
    pub summary: views::Summary,
    pub pnl: views::Pnl,
    pub pedagogy: pedagogy::PedagogyView,
    pub import: import::ImportSample,
}

/// Builds the demo snapshot.
pub fn snapshot() -> DemoSnapshot {
    let cube = Cube::generate();
    let v = views::Views::new(&cube);
    let summary = v.summary();
    DemoSnapshot {
        period_start: views::period(CURRENT_FY, 0),
        period_end: views::period(CURRENT_FY, LAST_ACTUAL_MONTH),
        rolling_periods: summary.revenue_trend.iter().map(|p| p.period.clone()).collect(),
        structure: v.structure(),
        summary,
        pnl: v.pnl(),
        pedagogy: pedagogy::view(),
        import: import::sample(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_is_deterministic_and_serializable() {
        let a = serde_json::to_string(&snapshot()).unwrap();
        let b = serde_json::to_string(&snapshot()).unwrap();
        assert_eq!(a, b);
        assert!(a.len() < 400_000, "snapshot too large: {}", a.len());
    }
}

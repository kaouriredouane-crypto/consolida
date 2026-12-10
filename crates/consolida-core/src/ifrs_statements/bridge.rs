//! Bridge from the CGNC statutory consolidation to IFRS: equity and result
//! attributable to the owners, row by row, and the minority interests.

use serde::{Deserialize, Serialize};

use crate::ifrs::Standard;

use super::Summary;

/// Step of the bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "IfrsBridgeStep"))]
pub enum BridgeStep {
    #[serde(rename = "IFRS16")]
    Ifrs16,
    #[serde(rename = "IAS19")]
    Ias19,
    #[serde(rename = "IAS38")]
    Ias38,
    #[serde(rename = "IAS12")]
    Ias12,
    /// Impairment of the goodwill.
    #[serde(rename = "IAS36")]
    Ias36,
    /// Goodwill no longer amortized.
    #[serde(rename = "IFRS3_GOODWILL")]
    Goodwill,
    /// Negative goodwill to the reserves.
    #[serde(rename = "IFRS3_NEGATIVE")]
    NegativeGoodwill,
}

impl BridgeStep {
    pub fn of(s: Standard) -> Self {
        match s {
            Standard::Ifrs16 => Self::Ifrs16,
            Standard::Ias19 => Self::Ias19,
            Standard::Ias38 => Self::Ias38,
            Standard::Ias12 => Self::Ias12,
            Standard::Ias36 => Self::Ias36,
        }
    }

    /// Paragraphs cited by the row.
    pub fn paragraphs(self) -> Vec<String> {
        let list: &[&str] = match self {
            Self::Ifrs16 => Standard::Ifrs16.paragraphs(),
            Self::Ias19 => Standard::Ias19.paragraphs(),
            Self::Ias38 => Standard::Ias38.paragraphs(),
            Self::Ias12 => Standard::Ias12.paragraphs(),
            Self::Ias36 => Standard::Ias36.paragraphs(),
            Self::Goodwill => &["IFRS 3 §B63", "IAS 36 §10", "IFRS 1 C4(g)"],
            Self::NegativeGoodwill => &["IFRS 3 §34", "IFRS 1 C4(g)"],
        };
        list.iter().map(|s| (*s).to_owned()).collect()
    }
}

/// One row: effects attributable to the owners (opening equity, result of
/// the period, other comprehensive income, closing equity) and on the
/// minority interests at the closing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "IfrsBridgeRow"))]
pub struct BridgeRow {
    pub step: BridgeStep,
    pub paragraphs: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub opening: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub result: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub oci: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub closing: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub minority: i64,
}

impl BridgeRow {
    pub(crate) fn between(step: BridgeStep, before: &Summary, after: &Summary) -> Self {
        let closing = after.equity_group - before.equity_group;
        let result = after.result_group - before.result_group;
        let oci = after.oci_group - before.oci_group;
        Self {
            step,
            paragraphs: step.paragraphs(),
            opening: closing - result - oci,
            result,
            oci,
            closing,
            minority: after.minority - before.minority,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.closing == 0 && self.result == 0 && self.oci == 0 && self.minority == 0
    }
}

/// CGNC figures, the rows, and the IFRS figures (equity attributable to
/// the owners, result attributable to the owners, minority interests).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "IfrsBridge"))]
pub struct Bridge {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cgnc_equity: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cgnc_result: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cgnc_minority: i64,
    pub rows: Vec<BridgeRow>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ifrs_equity: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ifrs_result: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ifrs_oci: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ifrs_minority: i64,
}

impl Bridge {
    pub(crate) fn new(cgnc: &Summary, rows: Vec<BridgeRow>, ifrs: &Summary) -> Self {
        Self {
            cgnc_equity: cgnc.equity_group,
            cgnc_result: cgnc.result_group,
            cgnc_minority: cgnc.minority,
            rows,
            ifrs_equity: ifrs.equity_group,
            ifrs_result: ifrs.result_group,
            ifrs_oci: ifrs.oci_group,
            ifrs_minority: ifrs.minority,
        }
    }
}

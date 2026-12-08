//! Consolidated dashboard N / N-1 (v1.5.2): headline amounts, balance-sheet
//! structure and profitability, the ESG (TFR + CAF), the structure of the
//! balance sheet and the contribution of each entity (after eliminations).
//! N and N-1 resolve as for the CGNC statements (`StatementsRequest`).

use serde::{Deserialize, Serialize};

use super::balance_ops::BalanceWarning;
use super::statements_ops::{balance_req, consolidated, items, items_of, merge, StatementsRequest};
use super::{ProjectService, ServiceResult};
use crate::demo::views::StepKind;
use crate::statements::contribution::{contribution, contributions, Contribution};
use crate::statements::esg::{caf, cascade, tfr, Figure};
use crate::statements::indicators::{indicators, Indicator, IndicatorKind};
use crate::statements::{self, Row, StatementLevel, Statements};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CgncIndicator {
    /// i18n key under `cgncDashboard.indicators`.
    pub key: String,
    pub kind: IndicatorKind,
    /// Cents, or basis points of a ratio; `None`: not computable.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub value: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub previous: Option<i64>,
    /// N − N-1 (cents, or points in basis points for a ratio).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub delta: Option<i64>,
    /// Whether the change is good news; `None`: neutral or no change.
    pub favorable: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CgncStep {
    /// i18n key under `cgncDashboard.cascade`.
    pub code: String,
    pub kind: StepKind,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CgncFigure {
    /// i18n key under `cgncDashboard.esg` or `cgncDashboard.structure`.
    pub key: String,
    pub level: StatementLevel,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub value: i64,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub previous: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub delta: Option<i64>,
    /// A line of the CPC: its source lines are reached by `statementsDrill`.
    pub drill: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CgncContribution {
    /// Entity code; empty on the consolidated total.
    pub entity: String,
    pub name: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub revenue: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub value_added: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ebitda: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net_result: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CgncDashboardView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    pub compare: Option<String>,
    pub compare_sheet_period: Option<String>,
    pub compare_income_period: Option<String>,
    pub indicators: Vec<CgncIndicator>,
    /// SIG cascade N, from revenue to the net result.
    pub cascade: Vec<CgncStep>,
    pub tfr: Vec<CgncFigure>,
    pub caf: Vec<CgncFigure>,
    /// Balance-sheet structure (net amounts): assets and liabilities.
    pub assets: Vec<CgncFigure>,
    pub liabilities: Vec<CgncFigure>,
    /// Contribution of each entity of the period N, then the total.
    pub contributions: Vec<CgncContribution>,
    pub contribution_total: CgncContribution,
    pub warnings: Vec<BalanceWarning>,
}

fn net(rows: &[Row], key: &str) -> i64 {
    rows.iter().find(|r| r.key == key).map_or(0, Row::net)
}

/// Balance-sheet blocks; the totals tie with the statements.
fn structure(s: &Statements) -> (Vec<Figure>, Vec<Figure>) {
    let a = |k: &str| net(&s.assets, k);
    let l = |k: &str| net(&s.liabilities, k);
    let f = |key, value| Figure {
        key,
        level: StatementLevel::Line,
        value,
    };
    let total = |key, value| Figure {
        key,
        level: StatementLevel::Total,
        value,
    };
    (
        vec![
            f("fixedAssets", a("totalFixedAssets")),
            f("currentAssets", a("totalCurrentAssets")),
            f("cashAssets", a("totalCashAssets")),
            total("totalAssets", a("totalAssets")),
        ],
        vec![
            f("equity", l("totalEquity")),
            f("otherPermanent", l("totalPermanent") - l("totalEquity")),
            f("currentLiabilities", l("totalCurrentLiabilities")),
            f("cashLiabilities", l("totalCashLiabilities")),
            total("totalLiabilities", l("totalLiabilities")),
        ],
    )
}

fn figures(now: &[Figure], previous: Option<&[Figure]>, cpc: &[Row]) -> Vec<CgncFigure> {
    now.iter()
        .enumerate()
        .map(|(i, f)| CgncFigure {
            key: f.key.to_owned(),
            level: f.level,
            value: f.value,
            previous: previous.and_then(|p| p.get(i)).map(|p| p.value),
            delta: previous.and_then(|p| p.get(i)).map(|p| f.value - p.value),
            drill: f.level == StatementLevel::Line
                && cpc
                    .iter()
                    .any(|r| r.key == f.key && r.level == StatementLevel::Line),
        })
        .collect()
}

fn indicator_rows(now: &[Indicator], previous: Option<&[Indicator]>) -> Vec<CgncIndicator> {
    now.iter()
        .enumerate()
        .map(|(i, x)| {
            let previous = previous.and_then(|p| p.get(i)).and_then(|p| p.value);
            let delta = x.value.zip(previous).map(|(a, b)| a - b);
            CgncIndicator {
                key: x.key.to_owned(),
                kind: x.kind,
                value: x.value,
                previous,
                delta,
                favorable: delta.and_then(|d| favorable(x.key, d)),
            }
        })
        .collect()
}

/// A rise is good news except for the gearing; the working capital
/// requirement and the net cash read with the rest of the structure.
fn favorable(key: &str, delta: i64) -> Option<bool> {
    match key {
        _ if delta == 0 => None,
        "workingCapitalRequirement" => None,
        "gearing" => Some(delta < 0),
        _ => Some(delta > 0),
    }
}

fn steps(tfr: &[Figure]) -> Vec<CgncStep> {
    cascade(tfr)
        .into_iter()
        .enumerate()
        .map(|(i, (code, total, amount))| CgncStep {
            code: code.to_owned(),
            kind: match (i, total) {
                (0, _) => StepKind::Start,
                (_, true) => StepKind::End,
                _ => StepKind::Delta,
            },
            amount,
        })
        .collect()
}

fn contribution_row(entity: &str, name: &str, c: Contribution) -> CgncContribution {
    CgncContribution {
        entity: entity.to_owned(),
        name: name.to_owned(),
        revenue: c.revenue,
        value_added: c.value_added,
        ebitda: c.ebitda,
        net_result: c.net_result,
    }
}

/// One side (N or N-1): the statements of the balance sheet and of the
/// income period, with the income lines (for the CAF).
struct Side {
    sheet: Statements,
    income: Statements,
    income_items: Vec<statements::Item>,
}

impl Side {
    fn indicators(&self) -> Vec<Indicator> {
        indicators(&self.sheet, &self.income, &self.income_items)
    }
    fn tfr(&self) -> Vec<Figure> {
        tfr(&self.income)
    }
    fn caf(&self) -> Vec<Figure> {
        caf(&self.income, &self.income_items)
    }
}

impl ProjectService {
    /// The consolidated dashboard of a version, with N-1.
    pub fn dashboard_cgnc(
        &mut self,
        req: StatementsRequest,
        now_ms: i64,
    ) -> ServiceResult<CgncDashboardView> {
        let plan = self.plan(&req, now_ms)?;
        let balance = consolidated(&plan.current);
        let now_items = items_of(&balance);
        let built = statements::build(&now_items);
        let now = Side {
            sheet: built.clone(),
            income: built,
            income_items: now_items.clone(),
        };
        let mut warnings = plan.current.warnings.clone();
        let previous = match &plan.compare {
            Some(c) => {
                let s = self.gather(&balance_req(&c.code, plan.sheet_period.clone()), now_ms)?;
                let i = self.gather(&balance_req(&c.code, plan.income_period.clone()), now_ms)?;
                merge(&mut warnings, s.warnings.clone());
                merge(&mut warnings, i.warnings.clone());
                let income_items = items(&i);
                Some(Side {
                    sheet: statements::build(&items(&s)),
                    income: statements::build(&income_items),
                    income_items,
                })
            }
            None => {
                warnings.push(BalanceWarning {
                    key: "noComparative".into(),
                    value: req.version.clone(),
                });
                None
            }
        };
        let mut unmapped = now.income.unmapped.clone();
        if let Some(p) = &previous {
            for code in p.sheet.unmapped.iter().chain(&p.income.unmapped) {
                if !unmapped.contains(code) {
                    unmapped.push(code.clone());
                }
            }
        }
        unmapped.sort();
        if !unmapped.is_empty() {
            warnings.push(BalanceWarning {
                key: "unmapped".into(),
                value: unmapped.join(", "),
            });
        }
        let cpc = &now.income.income;
        let p_ind = previous.as_ref().map(Side::indicators);
        let p_tfr = previous.as_ref().map(Side::tfr);
        let p_caf = previous.as_ref().map(Side::caf);
        let (assets, liabilities) = structure(&now.sheet);
        let p_struct = previous.as_ref().map(|p| structure(&p.sheet));
        let width = plan.current.entities.len();
        let contributions = contributions(&balance, width)
            .into_iter()
            .zip(&plan.current.entities)
            .map(|(c, e)| contribution_row(&e.code, &e.name, c))
            .collect();
        Ok(CgncDashboardView {
            version: req.version.clone(),
            period: plan.current.period.clone(),
            periods: plan.current.periods.clone(),
            currency: plan.current.currency.clone(),
            compare: plan.compare.as_ref().map(|c| c.code.clone()),
            compare_sheet_period: plan.sheet_period.clone(),
            compare_income_period: plan.income_period.clone(),
            indicators: indicator_rows(&now.indicators(), p_ind.as_deref()),
            cascade: steps(&now.tfr()),
            tfr: figures(&now.tfr(), p_tfr.as_deref(), cpc),
            caf: figures(&now.caf(), p_caf.as_deref(), &[]),
            assets: figures(&assets, p_struct.as_ref().map(|p| p.0.as_slice()), &[]),
            liabilities: figures(&liabilities, p_struct.as_ref().map(|p| p.1.as_slice()), &[]),
            contributions,
            contribution_total: contribution_row("", "", contribution(&now_items)),
            warnings,
        })
    }
}

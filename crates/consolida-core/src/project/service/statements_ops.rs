//! Consolidated CGNC statements N / N-1 (v1.5.1), built on the consolidated
//! balance (after eliminations).
//!
//! - N: the version at its closing month (balance sheet at the closing
//!   month, CPC cumulated up to it).
//! - N-1 (owner's decision, 08/12/2026): the balance sheet at the end of
//!   the previous fiscal year, the CPC at the same date one year earlier.
//!   The comparative version is the actual (`REALISE`) of the previous
//!   fiscal year unless the user picks another one, or none.

use serde::{Deserialize, Serialize};

use super::balance_ops::{BalanceRequest, BalanceSource, BalanceWarning, Gathered, MAX_SOURCES};
use super::{err, store, ProjectService, ServiceResult};
use crate::balance::{self, side_of, BalanceRowKind, BalanceSide};
use crate::project::settings::Version;
use crate::project::workflow::fiscal_range;
use crate::statements::{self, Item, Row, StatementLevel, NET_INCOME};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum CgncStatement {
    Assets,
    Liabilities,
    Income,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatementsRequest {
    pub version: String,
    /// Closing month `AAAA-MM`; `None`: the last month with data.
    pub period: Option<String>,
    /// Comparative version; `None`: automatic; `Some("")`: none.
    pub compare: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatementLine {
    /// i18n key under `statements.rows`.
    pub key: String,
    pub level: StatementLevel,
    /// Dedicated line, hidden by the screen when N and N-1 are empty.
    pub optional: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gross: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub depreciation: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net: i64,
    /// Net amount N-1; `None` without a comparative version.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub previous: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatementsView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    /// Comparative version used, if any.
    pub compare: Option<String>,
    /// Closing month of the balance sheet N-1 and of the CPC N-1.
    pub compare_sheet_period: Option<String>,
    pub compare_income_period: Option<String>,
    pub assets: Vec<StatementLine>,
    pub liabilities: Vec<StatementLine>,
    pub income: Vec<StatementLine>,
    /// Account codes no CGNC line takes (shown on « non classés »).
    pub unmapped: Vec<String>,
    pub warnings: Vec<BalanceWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatementsDrillRequest {
    pub request: StatementsRequest,
    pub statement: CgncStatement,
    pub key: String,
    /// `true`: the source lines of the N-1 amount.
    pub previous: bool,
}

/// `AAAA-MM` moved by `months`.
fn shift(period: &str, months: i32) -> Option<String> {
    let (y, m) = period.split_once('-')?;
    let total = y.parse::<i32>().ok()? * 12 + m.parse::<i32>().ok()? - 1 + months;
    Some(format!(
        "{:04}-{:02}",
        total.div_euclid(12),
        total.rem_euclid(12) + 1
    ))
}

/// Consolidated balance of a gathered balance, at 4 digits.
pub(super) fn consolidated(g: &Gathered) -> balance::Balance {
    let codes: Vec<String> = g.entities.iter().map(|e| e.code.clone()).collect();
    let mut b = balance::consolidate(&codes, &g.entries, 4);
    balance::add_translation(&mut b, &codes, &g.translation);
    b
}

/// Consolidated lines of a balance.
pub(super) fn items_of(b: &balance::Balance) -> Vec<Item> {
    b.lines
        .iter()
        .map(|((kind, code), l)| Item {
            kind: *kind,
            code: code.clone(),
            cents: l.consolidated(),
        })
        .collect()
}

/// Consolidated lines of a gathered balance, at 4 digits.
pub(super) fn items(g: &Gathered) -> Vec<Item> {
    items_of(&consolidated(g))
}

pub(super) fn lines(rows: &[Row], previous: Option<&[Row]>) -> Vec<StatementLine> {
    rows.iter()
        .enumerate()
        .map(|(i, r)| StatementLine {
            key: r.key.to_owned(),
            level: r.level,
            optional: r.optional,
            gross: r.gross,
            depreciation: r.depreciation,
            net: r.net(),
            previous: previous.and_then(|p| p.get(i)).map(Row::net),
        })
        .collect()
}

pub(super) fn merge(into: &mut Vec<BalanceWarning>, from: Vec<BalanceWarning>) {
    for w in from {
        if !into.contains(&w) {
            into.push(w);
        }
    }
}

/// What a request resolves to: the version N, its closing month, the
/// comparative version and its two closing months.
pub(super) struct Plan {
    pub(super) current: Gathered,
    pub(super) compare: Option<Version>,
    pub(super) sheet_period: Option<String>,
    pub(super) income_period: Option<String>,
}

impl ProjectService {
    pub(super) fn plan(&mut self, req: &StatementsRequest, now_ms: i64) -> ServiceResult<Plan> {
        let settings = self.load_settings()?;
        let version = settings
            .versions
            .iter()
            .find(|v| v.code == req.version)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let current = self.gather(&balance_req(&req.version, req.period.clone()), now_ms)?;
        let compare = match req.compare.as_deref() {
            Some("") => None,
            Some(code) => Some(
                settings
                    .versions
                    .iter()
                    .find(|v| v.code == code)
                    .cloned()
                    .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?,
            ),
            None => settings
                .versions
                .iter()
                .find(|v| v.kind == "REALISE" && v.fiscal_year == version.fiscal_year - 1)
                .cloned(),
        };
        let start = self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .find(|e| current.entities.iter().any(|x| x.code == e.code))
            .map_or(1, |e| e.fy_start_month);
        let sheet_period = compare.as_ref().map(|c| fiscal_range(c.fiscal_year, start).1);
        let income_period = compare
            .as_ref()
            .and(current.period.as_deref())
            .and_then(|p| shift(p, -12));
        Ok(Plan {
            current,
            compare,
            sheet_period,
            income_period,
        })
    }

    /// The consolidated CGNC statements of a version, with N-1.
    pub fn statements(&mut self, req: StatementsRequest, now_ms: i64) -> ServiceResult<StatementsView> {
        let plan = self.plan(&req, now_ms)?;
        let now = statements::build(&items(&plan.current));
        let mut warnings = plan.current.warnings.clone();
        let mut unmapped = now.unmapped.clone();
        let (mut sheet, mut income) = (None, None);
        if let Some(c) = &plan.compare {
            let s = self.gather(&balance_req(&c.code, plan.sheet_period.clone()), now_ms)?;
            let i = self.gather(&balance_req(&c.code, plan.income_period.clone()), now_ms)?;
            if s.entries.iter().all(|e| side_of(&e.code) != BalanceSide::Sheet) {
                warnings.push(BalanceWarning {
                    key: "noComparativeSheet".into(),
                    value: c.code.clone(),
                });
            }
            merge(&mut warnings, s.warnings.clone());
            merge(&mut warnings, i.warnings.clone());
            let s = statements::build(&items(&s));
            let i = statements::build(&items(&i));
            for code in s.unmapped.iter().chain(&i.unmapped) {
                if !unmapped.contains(code) {
                    unmapped.push(code.clone());
                }
            }
            sheet = Some(s);
            income = Some(i);
        } else {
            warnings.push(BalanceWarning {
                key: "noComparative".into(),
                value: req.version.clone(),
            });
        }
        unmapped.sort();
        if !unmapped.is_empty() {
            warnings.push(BalanceWarning {
                key: "unmapped".into(),
                value: unmapped.join(", "),
            });
        }
        let total = |rows: &[Row], key: &str| rows.iter().find(|r| r.key == key).map_or(0, Row::net);
        if total(&now.assets, "totalAssets") != total(&now.liabilities, "totalLiabilities") {
            warnings.push(BalanceWarning {
                key: "sheetUnbalanced".into(),
                value: req.version.clone(),
            });
        }
        Ok(StatementsView {
            version: req.version.clone(),
            period: plan.current.period.clone(),
            periods: plan.current.periods.clone(),
            currency: plan.current.currency.clone(),
            compare: plan.compare.as_ref().map(|c| c.code.clone()),
            compare_sheet_period: plan.sheet_period,
            compare_income_period: plan.income_period,
            assets: lines(&now.assets, sheet.as_ref().map(|s| s.assets.as_slice())),
            liabilities: lines(&now.liabilities, sheet.as_ref().map(|s| s.liabilities.as_slice())),
            income: lines(&now.income, income.as_ref().map(|s| s.income.as_slice())),
            unmapped,
            warnings,
        })
    }

    /// Source lines of an amount of the statements (CLAUDE.md §6.8):
    /// the lines before eliminations of the accounts of the row.
    pub fn statements_drill(
        &mut self,
        req: StatementsDrillRequest,
        now_ms: i64,
    ) -> ServiceResult<Vec<BalanceSource>> {
        let plan = self.plan(&req.request, now_ms)?;
        let g = match (&plan.compare, req.previous) {
            (_, false) => plan.current,
            (None, true) => return Ok(Vec::new()),
            (Some(c), true) => {
                let period = match req.statement {
                    CgncStatement::Income => plan.income_period.clone(),
                    _ => plan.sheet_period.clone(),
                };
                self.gather(&balance_req(&c.code, period), now_ms)?
            }
        };
        let net_income = req.key == NET_INCOME;
        Ok(g.entries
            .iter()
            .zip(g.sources)
            .filter(|(e, _)| {
                let kind = if e.code.is_empty() {
                    BalanceRowKind::Unclassified
                } else {
                    BalanceRowKind::Account
                };
                statements::row_of(kind, &e.code, e.cents) == req.key
                    || (net_income && side_of(&e.code) == BalanceSide::Result)
            })
            .map(|(_, s)| s)
            .take(MAX_SOURCES)
            .collect())
    }
}

pub(super) fn balance_req(version: &str, period: Option<String>) -> BalanceRequest {
    BalanceRequest {
        version: version.to_owned(),
        period,
        depth: 4,
    }
}

#[cfg(test)]
mod tests {
    use super::shift;

    #[test]
    fn a_month_is_shifted_across_years() {
        assert_eq!(shift("2027-03", -12).as_deref(), Some("2026-03"));
        assert_eq!(shift("2027-01", -1).as_deref(), Some("2026-12"));
        assert_eq!(shift("bad", -1), None);
    }
}

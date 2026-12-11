//! Consolidated IFRS statements (v1.9.2): the statutory consolidation with
//! the restatements retained (validated, or every one not rejected in a
//! simulation), presented under IAS 1, with the statement of
//! comprehensive income and the bridge from CGNC, N / N-1; with the
//! statement of changes in equity and the statement of cash flows (v1.9.3),
//! from the comparative closing to the closing.

use serde::{Deserialize, Serialize};

use super::balance_ops::{BalanceWarning, Gathered};
use super::ifrs_dividends_ops::{dividend_entities, split, IfrsDividend, IfrsDividendEntity};
use super::statements_ops::{balance_req, merge, Plan, StatementsRequest};
use super::statutory_ops::pre_acquisition;
use super::{err, store, ProjectService, ServiceResult};
use crate::balance::{side_of, BalanceRowKind, BalanceSide};
use crate::ifrs_statements::{self, defs, Bridge, EquityRow, Report, Restatement, Row};
use crate::project::settings::Version;
use crate::security::permissions::{access, Access, Permission};
use crate::statements::StatementLevel;
use crate::statutory::{self, Link};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsStatementsRequest {
    pub version: String,
    pub period: Option<String>,
    /// Comparative version; `None`: the actuals of the previous year,
    /// `Some("")`: none.
    pub compare: Option<String>,
    /// Includes the proposals still pending.
    pub simulate: bool,
}

/// One row of an IFRS statement, N and N-1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsLine {
    /// i18n key under `ifrsStatements.rows`.
    pub key: String,
    pub level: StatementLevel,
    pub optional: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub previous: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsCounts {
    pub validated: u32,
    pub pending: u32,
    pub rejected: u32,
    /// Restatements included in the statements.
    pub included: u32,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub pending_result: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsStatementsView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    pub compare: Option<String>,
    pub compare_sheet_period: Option<String>,
    pub compare_income_period: Option<String>,
    pub simulate: bool,
    pub assets: Vec<IfrsLine>,
    pub equity_liabilities: Vec<IfrsLine>,
    pub income: Vec<IfrsLine>,
    pub comprehensive: Vec<IfrsLine>,
    pub bridge: Bridge,
    /// Statement of changes in equity, from the comparative closing (empty
    /// without a comparative).
    pub equity: Vec<IfrsEquityRow>,
    /// The same statement for the comparative year (IAS 1 §38), empty when
    /// the closing of the year before it is missing.
    pub equity_previous: Vec<IfrsEquityRow>,
    /// Statement of cash flows, same period; `previous` holds the
    /// comparative year when its opening is known (IAS 1 §38).
    pub cash_flows: Vec<IfrsLine>,
    /// Dividends entered for the version.
    pub dividends: Vec<IfrsDividend>,
    /// Entities whose dividends may be entered.
    pub dividend_entities: Vec<IfrsDividendEntity>,
    /// The user may enter the dividends.
    pub can_edit: bool,
    pub counts: IfrsCounts,
    /// Accounts no IFRS line takes.
    pub unmapped: Vec<String>,
    pub warnings: Vec<BalanceWarning>,
}

/// One row of the statement of changes in equity: the amounts of the
/// columns `capital`, `reserves`, `translation`, `group`, `nonControlling`,
/// `total`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsEquityRow {
    /// i18n key under `ifrsStatements.equity.rows`.
    pub key: String,
    pub level: StatementLevel,
    pub optional: bool,
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub values: Vec<i64>,
}

fn equity_rows(rows: &[EquityRow]) -> Vec<IfrsEquityRow> {
    rows.iter()
        .map(|r| IfrsEquityRow {
            key: r.key.to_owned(),
            level: r.level,
            optional: r.optional,
            values: r.values.to_vec(),
        })
        .collect()
}

/// Month before a `YYYY-MM` month.
fn month_before(m: &str) -> Option<String> {
    let y: i32 = m.get(0..4)?.parse().ok()?;
    let n: u32 = m.get(5..7)?.parse().ok()?;
    Some(if n <= 1 {
        format!("{}-12", y - 1)
    } else {
        format!("{y}-{:02}", n - 1)
    })
}

fn warn(into: &mut Vec<BalanceWarning>, key: &str, value: String) {
    let w = BalanceWarning {
        key: key.into(),
        value,
    };
    if !into.contains(&w) {
        into.push(w);
    }
}

fn rows(now: &[Row], previous: Option<&[Row]>) -> Vec<IfrsLine> {
    now.iter()
        .map(|r| IfrsLine {
            key: r.key.to_owned(),
            level: r.level,
            optional: r.optional,
            cents: r.cents,
            previous: previous.map(|p| p.iter().find(|x| x.key == r.key).map_or(0, |x| x.cents)),
        })
        .collect()
}

fn value(rows: &[Row], key: &str) -> i64 {
    rows.iter().find(|r| r.key == key).map_or(0, |r| r.cents)
}

impl ProjectService {
    /// Changes in equity and cash flows of the comparative year, from the
    /// closing of the year before it (IAS 1 §38); `None` without it.
    fn ifrs_comparative(
        &mut self,
        closing: &Report,
        compare: &Version,
        plan: &Plan,
        register: &[Link],
        simulate: bool,
        now_ms: i64,
    ) -> ServiceResult<Option<(Vec<EquityRow>, Vec<Row>)>> {
        let at = |version: &str, period: &Option<String>| StatementsRequest {
            version: version.to_owned(),
            period: period.clone(),
            compare: None,
        };
        let before = self.plan(&at(&compare.code, &plan.sheet_period), now_ms)?;
        let (Some(c2), Some(period)) = (&before.compare, &before.sheet_period) else {
            return Ok(None);
        };
        let g = self.gather(&balance_req(&c2.code, Some(period.clone())), now_ms)?;
        if g.entries.iter().all(|e| side_of(&e.code) != BalanceSide::Sheet) {
            return Ok(None);
        }
        let start = self.fiscal_start_of(&g, c2.fiscal_year)?;
        let retained = self.ifrs_retained(&at(&c2.code, &before.sheet_period), simulate, now_ms)?;
        let opening = self.ifrs_report(&g, register, &start, &retained.restatements, 0)?;
        let paid = split(&self.ifrs_dividends(&compare.code)?, &closing.perimeter);
        let equity = ifrs_statements::changes_in_equity(&opening.statements, &closing.statements, paid);
        let flows = ifrs_statements::cash_flows(
            &opening.lines,
            &closing.lines,
            (opening.statements.oci, closing.statements.oci),
            paid.map(|(g, m)| g + m),
        );
        Ok(Some((equity, flows)))
    }

    fn ifrs_report(
        &self,
        g: &Gathered,
        register: &[Link],
        fiscal_start: &str,
        restatements: &[Restatement],
        prior: i64,
    ) -> ServiceResult<Report> {
        let codes: Vec<String> = g.entities.iter().map(|e| e.code.clone()).collect();
        let links: Vec<Link> = register
            .iter()
            .filter(|l| codes.contains(&l.holder) && codes.contains(&l.subsidiary))
            .cloned()
            .collect();
        let closing = g.period.clone().unwrap_or_else(|| fiscal_start.to_owned());
        let before = pre_acquisition(g, &links, fiscal_start);
        ifrs_statements::report(&ifrs_statements::Input {
            entities: &codes,
            entries: &g.entries,
            translation: &g.translation,
            pre_acquisition: &before,
            links: &links,
            closing: &closing,
            fiscal_start,
            restatements,
            prior_amortization: prior,
        })
        .map_err(|e| err("INVALID_INPUT", e.key()))
    }

    /// CGNC goodwill amortization of a gathered balance (a full year at the
    /// fiscal year end of the comparative version).
    fn goodwill_amortization(
        &self,
        g: &Gathered,
        register: &[Link],
        fiscal_start: &str,
    ) -> ServiceResult<i64> {
        let codes: Vec<String> = g.entities.iter().map(|e| e.code.clone()).collect();
        let links: Vec<Link> = register
            .iter()
            .filter(|l| codes.contains(&l.holder) && codes.contains(&l.subsidiary))
            .cloned()
            .collect();
        let closing = g.period.clone().unwrap_or_else(|| fiscal_start.to_owned());
        let before = pre_acquisition(g, &links, fiscal_start);
        let o = statutory::consolidate(&statutory::Input {
            entities: &codes,
            entries: &g.entries,
            translation: &g.translation,
            pre_acquisition: &before,
            links: &links,
            closing: &closing,
            fiscal_start,
        })
        .map_err(|e| err("INVALID_INPUT", e.key()))?;
        Ok(o.balance
            .lines
            .iter()
            .filter(|((k, _), _)| *k == BalanceRowKind::GoodwillAmortization)
            .map(|(_, l)| l.consolidated())
            .sum())
    }

    /// The consolidated IFRS statements of a version, with N-1.
    pub fn ifrs_statements(
        &mut self,
        req: IfrsStatementsRequest,
        now_ms: i64,
    ) -> ServiceResult<IfrsStatementsView> {
        let user = self.guard(now_ms, false)?;
        if access(user.role, Permission::ViewDashboards) != Access::All {
            return Err(err("FORBIDDEN", "ifrsStatements.errors.groupOnly"));
        }
        let settings = self.load_settings()?;
        let year_of = |code: &str| {
            settings
                .versions
                .iter()
                .find(|v| v.code == code)
                .map(|v| v.fiscal_year)
        };
        let base = StatementsRequest {
            version: req.version.clone(),
            period: req.period.clone(),
            compare: req.compare.clone(),
        };
        let plan = self.plan(&base, now_ms)?;
        let register = self.participations()?;
        let start = self.fiscal_start_of(&plan.current, year_of(&req.version).unwrap_or_default())?;
        let retained = self.ifrs_retained(&base, req.simulate, now_ms)?;
        let mut warnings = plan.current.warnings.clone();
        let mut prior = 0;
        let mut previous: Option<(Report, Report)> = None;
        if let Some(c) = &plan.compare {
            let c_start = self.fiscal_start_of(&plan.current, c.fiscal_year)?;
            let s = self.gather(&balance_req(&c.code, plan.sheet_period.clone()), now_ms)?;
            let i = self.gather(&balance_req(&c.code, plan.income_period.clone()), now_ms)?;
            merge(&mut warnings, s.warnings.clone());
            merge(&mut warnings, i.warnings.clone());
            prior = self.goodwill_amortization(&s, &register, &c_start)?;
            let at = |period: &Option<String>| StatementsRequest {
                version: c.code.clone(),
                period: period.clone(),
                compare: None,
            };
            let rs = self.ifrs_retained(&at(&plan.sheet_period), req.simulate, now_ms)?;
            let ri = self.ifrs_retained(&at(&plan.income_period), req.simulate, now_ms)?;
            previous = Some((
                self.ifrs_report(&s, &register, &c_start, &rs.restatements, 0)?,
                self.ifrs_report(&i, &register, &c_start, &ri.restatements, 0)?,
            ));
        } else {
            warn(&mut warnings, "noComparative", req.version.clone());
        }
        let now = self.ifrs_report(&plan.current, &register, &start, &retained.restatements, prior)?;
        let st = &now.statements;
        if register.is_empty() {
            warn(&mut warnings, "noRegister", String::new());
        }
        if req.simulate {
            warn(&mut warnings, "simulation", retained.pending.to_string());
        } else if retained.pending > 0 {
            warn(&mut warnings, "pendingLeftOut", retained.pending.to_string());
        }
        for e in &retained.tax_on_pending {
            warn(&mut warnings, "taxOnPending", e.clone());
        }
        if retained.restatements.is_empty() {
            warn(&mut warnings, "noRestatement", String::new());
        }
        if value(&st.assets, defs::TOTAL_ASSETS)
            != value(&st.equity_liabilities, defs::TOTAL_EQUITY_LIABILITIES)
        {
            warn(&mut warnings, "sheetUnbalanced", req.version.clone());
        }
        if !st.unmapped.is_empty() {
            warn(&mut warnings, "unmapped", st.unmapped.join(", "));
        }
        let dividends = self.ifrs_dividends(&req.version)?;
        let paid = split(&dividends, &now.perimeter);
        let names: Vec<(String, String)> = self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .map(|e| (e.code, e.name))
            .collect();
        let dividend_entities = dividend_entities(&now.perimeter, &names);
        let comparative = match (&previous, &plan.compare) {
            (Some((s, _)), Some(c)) => self.ifrs_comparative(s, c, &plan, &register, req.simulate, now_ms)?,
            _ => None,
        };
        let (equity_previous, flows_previous) = comparative.unzip();
        let (equity, cash_flows) = match &previous {
            Some((s, _)) => {
                if plan.sheet_period.is_some() && plan.sheet_period != month_before(&start) {
                    warn(
                        &mut warnings,
                        "openingNotYearEnd",
                        plan.sheet_period.clone().unwrap_or_default(),
                    );
                }
                (
                    equity_rows(&ifrs_statements::changes_in_equity(&s.statements, st, paid)),
                    rows(
                        &ifrs_statements::cash_flows(
                            &s.lines,
                            &now.lines,
                            (s.statements.oci, st.oci),
                            paid.map(|(g, m)| g + m),
                        ),
                        flows_previous.as_deref(),
                    ),
                )
            }
            None => (Vec::new(), Vec::new()),
        };
        let can_edit = access(user.role, Permission::ValidateVersion) == Access::All;
        let prev_sheet = previous.as_ref().map(|(s, _)| &s.statements);
        let prev_income = previous.as_ref().map(|(_, i)| &i.statements);
        Ok(IfrsStatementsView {
            version: req.version.clone(),
            period: plan.current.period.clone(),
            periods: plan.current.periods.clone(),
            currency: plan.current.currency.clone(),
            compare: plan.compare.as_ref().map(|c| c.code.clone()),
            compare_sheet_period: plan.sheet_period.clone(),
            compare_income_period: plan.income_period.clone(),
            simulate: req.simulate,
            assets: rows(&st.assets, prev_sheet.map(|s| s.assets.as_slice())),
            equity_liabilities: rows(
                &st.equity_liabilities,
                prev_sheet.map(|s| s.equity_liabilities.as_slice()),
            ),
            income: rows(&st.income, prev_income.map(|s| s.income.as_slice())),
            comprehensive: rows(&st.comprehensive, prev_income.map(|s| s.comprehensive.as_slice())),
            bridge: now.bridge.clone(),
            equity,
            equity_previous: equity_previous.map(|e| equity_rows(&e)).unwrap_or_default(),
            cash_flows,
            dividends,
            dividend_entities,
            can_edit,
            counts: IfrsCounts {
                validated: retained.validated,
                pending: retained.pending,
                rejected: retained.rejected,
                included: u32::try_from(retained.restatements.len()).unwrap_or(u32::MAX),
                pending_result: retained.pending_result,
            },
            unmapped: st.unmapped.clone(),
            warnings,
        })
    }
}

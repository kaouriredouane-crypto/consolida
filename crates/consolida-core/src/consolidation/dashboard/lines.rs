//! EX-D12: reporting on one account or one family — totals, breakdown by
//! account, entity, BU and transverse axis, and the months of the fiscal
//! year. Amounts read as on the cards: charges as positive magnitudes,
//! `favorable` carries the reading.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::super::analysis::variance_bps;
use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning};
use super::super::{consolidate, invalid};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineReportRequest {
    pub filters: DashboardRequest,
    /// `F:<family>` or `A:<account>`.
    pub line: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineFigures {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub compare: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    pub variance_bps: Option<i32>,
    pub favorable: bool,
}

/// One row of a breakdown (account, entity, BU or axis value).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineRow {
    /// Code of the account, entity, BU or axis value (`""`: no value).
    pub code: String,
    /// Label of an axis value (entered by the user), else `None`.
    pub label: Option<String>,
    pub figures: LineFigures,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineAxis {
    pub axis: String,
    pub name: String,
    pub rows: Vec<LineRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineMonth {
    pub period: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    /// `None` after the last actual month.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub compare: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    pub line: String,
    /// Management family of the line.
    pub family: String,
    /// The line is a charge: values read as magnitudes.
    pub charge: bool,
    pub total: LineFigures,
    /// Accounts of a family (empty for an account).
    pub by_account: Vec<LineRow>,
    pub by_entity: Vec<LineRow>,
    pub by_bu: Vec<LineRow>,
    pub by_axis: Vec<LineAxis>,
    pub months: Vec<LineMonth>,
    pub headline: Headline,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

/// Signed sums (reference, compare) → figures read for the line.
fn figures(sums: [i64; 2], charge: bool) -> LineFigures {
    let sign = if charge { -1 } else { 1 };
    let reference = sums[0].saturating_mul(sign);
    let compare = sums[1].saturating_mul(sign);
    let signed = sums[1].saturating_sub(sums[0]);
    let variance = compare.saturating_sub(reference);
    LineFigures {
        reference,
        compare,
        variance,
        variance_bps: variance_bps(reference, variance),
        favorable: signed >= 0,
    }
}

/// Rows sorted by the size of their variance, then by code.
fn rows(map: BTreeMap<String, [i64; 2]>, charge: bool) -> Vec<LineRow> {
    let mut out: Vec<LineRow> = map
        .into_iter()
        .map(|(code, s)| LineRow {
            code,
            label: None,
            figures: figures(s, charge),
        })
        .collect();
    out.sort_by(|a, b| {
        b.figures
            .variance
            .unsigned_abs()
            .cmp(&a.figures.variance.unsigned_abs())
            .then(a.code.cmp(&b.code))
    });
    out
}

fn add(map: &mut BTreeMap<String, [i64; 2]>, key: &str, values: &[i64]) {
    let e = map.entry(key.to_owned()).or_default();
    for (i, x) in values.iter().take(2).enumerate() {
        e[i] = e[i].saturating_add(*x);
    }
}

/// Reporting on one account or family (EX-D12).
pub fn line_report(data: &Prepared, req: &LineReportRequest, scope: &Scope) -> Result<LineReport, AppError> {
    let f = &req.filters;
    if f.reference == f.compare {
        return Err(invalid("consolidation.errors.versions", f.compare.clone()));
    }
    // The line: a family or an account of the chart.
    let accounts = &data.settings.accounts;
    let (family, account) = match req.line.split_once(':') {
        Some(("F", fam)) if accounts.iter().any(|a| a.family == fam) => (fam.to_owned(), None),
        Some(("A", code)) => {
            let a = accounts
                .iter()
                .find(|a| a.code == code)
                .ok_or_else(|| invalid("dashboard.errors.line", req.line.clone()))?;
            (a.family.clone(), Some(a.code.clone()))
        }
        _ => return Err(invalid("dashboard.errors.line", req.line.clone())),
    };
    let charge = !accounts
        .iter()
        .any(|a| a.family == family && a.nature == "PRODUIT");
    let matches = |fam: &str, acc: &str| fam == family && account.as_deref().is_none_or(|a| a == acc);

    let versions = vec![f.reference.clone(), f.compare.clone()];
    let q = Query::new(data, &f.query(versions.clone(), vec![]), scope)?;
    let cube = consolidate(
        data,
        &f.query(
            versions.clone(),
            vec![Dim::Family, Dim::Account, Dim::Entity, Dim::Bu],
        ),
        scope,
    )?;
    let mut total = [0i64; 2];
    let mut by_account = BTreeMap::new();
    let mut by_entity = BTreeMap::new();
    let mut by_bu = BTreeMap::new();
    for c in &cube.cells {
        let at = |i: usize| c.key.get(i).map(String::as_str).unwrap_or_default();
        if !matches(at(0), at(1)) {
            continue;
        }
        for (i, x) in c.values.iter().take(2).enumerate() {
            total[i] = total[i].saturating_add(*x);
        }
        add(&mut by_account, at(1), &c.values);
        add(&mut by_entity, at(2), &c.values);
        add(&mut by_bu, at(3), &c.values);
    }

    // Axes: BUs grouped by value, in the order of the axis, then « no value ».
    let by_axis = data
        .settings
        .axes
        .iter()
        .map(|axis| {
            let mut sums: BTreeMap<String, [i64; 2]> = BTreeMap::new();
            for (bu, s) in &by_bu {
                let value = axis.assignments.get(bu).cloned().unwrap_or_default();
                add(&mut sums, &value, s);
            }
            let mut rows: Vec<LineRow> = axis
                .values
                .iter()
                .filter_map(|v| {
                    let s = sums.remove(&v.code)?;
                    Some(LineRow {
                        code: v.code.clone(),
                        label: Some(v.label.clone()),
                        figures: figures(s, charge),
                    })
                })
                .collect();
            if let Some(s) = sums.remove("") {
                rows.push(LineRow {
                    code: String::new(),
                    label: None,
                    figures: figures(s, charge),
                });
            }
            LineAxis {
                axis: axis.code.clone(),
                name: axis.name.clone(),
                rows,
            }
        })
        .collect();

    // Months of the fiscal year (at most 12).
    let fy_from = parse_period(&f.fiscal_from)
        .ok_or_else(|| invalid("consolidation.errors.period", f.fiscal_from.clone()))?;
    let fy_to = parse_period(&f.fiscal_to)
        .ok_or_else(|| invalid("consolidation.errors.period", f.fiscal_to.clone()))?
        .min(fy_from + 11);
    if fy_to < fy_from {
        return Err(invalid(
            "consolidation.errors.range",
            format!("{}..{}", f.fiscal_from, f.fiscal_to),
        ));
    }
    let mut month_query = f.query(versions, vec![Dim::Family, Dim::Account, Dim::Period]);
    month_query.from = format_period(fy_from);
    month_query.to = format_period(fy_to);
    let monthly_cube = consolidate(data, &month_query, scope)?;
    let mut monthly: BTreeMap<i32, [i64; 2]> = BTreeMap::new();
    let mut last_compare: Option<i32> = None;
    for c in &monthly_cube.cells {
        let at = |i: usize| c.key.get(i).map(String::as_str).unwrap_or_default();
        let Some(m) = parse_period(at(2)) else {
            continue;
        };
        if c.values.get(1).is_some_and(|v| *v != 0) {
            last_compare = last_compare.max(Some(m));
        }
        if !matches(at(0), at(1)) {
            continue;
        }
        let e = monthly.entry(m).or_default();
        for (i, x) in c.values.iter().take(2).enumerate() {
            e[i] = e[i].saturating_add(*x);
        }
    }
    let actual = data
        .settings
        .versions
        .iter()
        .any(|v| v.code == f.compare && v.kind == "REALISE");
    let sign = if charge { -1 } else { 1 };
    let months = (fy_from..=fy_to)
        .map(|m| {
            let s = monthly.get(&m).copied().unwrap_or_default();
            LineMonth {
                period: format_period(m),
                reference: s[0].saturating_mul(sign),
                compare: if actual && last_compare.is_some_and(|last| m > last) {
                    None
                } else {
                    Some(s[1].saturating_mul(sign))
                },
            }
        })
        .collect();

    let total = figures(total, charge);
    let by_entity = rows(by_entity, charge);
    let mut headline = Headline::new(match total.variance {
        0 => "dashboard.lines.headline.inLine",
        v if v > 0 => "dashboard.lines.headline.more",
        _ => "dashboard.lines.headline.less",
    });
    headline = match &account {
        Some(a) => headline.account("line", a),
        None => headline.line("line", &format!("F:{family}")),
    };
    headline = headline
        .money("variance", total.variance.saturating_abs())
        .bps("pct", total.variance_bps.unwrap_or(0).saturating_abs())
        .version("reference", &f.reference);
    // The entity that weighs most, in the direction of the total.
    if let Some(top) = by_entity
        .iter()
        .find(|r| r.figures.variance != 0 && (r.figures.variance > 0) == (total.variance > 0))
    {
        if total.variance != 0 {
            headline = headline.entity("entity", &top.code);
            headline.key.push_str("Entity");
        }
    }

    Ok(LineReport {
        currency: cube.currency.clone(),
        reference: f.reference.clone(),
        compare: f.compare.clone(),
        line: req.line.clone(),
        family,
        charge,
        total,
        by_account: if account.is_some() {
            Vec::new()
        } else {
            rows(by_account, charge)
        },
        by_entity,
        by_bu: rows(by_bu, charge),
        by_axis,
        months,
        headline,
        warnings: cube.warnings,
        sources: collect(data, &q),
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn charges_read_as_magnitudes_and_keep_their_reading() {
        // Charges of 100 budgeted, 120 actual: 20 more, unfavourable.
        let f = figures([-100, -120], true);
        assert_eq!((f.reference, f.compare, f.variance), (100, 120, 20));
        assert!(!f.favorable);
        assert_eq!(f.variance_bps, Some(2_000));
        let f = figures([100, 90], false);
        assert_eq!(f.variance, -10);
        assert!(!f.favorable);
    }

    #[test]
    fn rows_are_sorted_by_the_size_of_their_variance() {
        let map: BTreeMap<String, [i64; 2]> = [("A", [0, 5]), ("B", [10, 0]), ("C", [3, 3])]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();
        let codes: Vec<String> = rows(map, false).into_iter().map(|r| r.code).collect();
        assert_eq!(codes, ["B", "A", "C"]);
    }
}

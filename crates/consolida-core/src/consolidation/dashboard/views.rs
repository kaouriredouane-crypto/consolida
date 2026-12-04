//! EX-D11: view builder — rows (one or two dimensions), columns (measures
//! of the two versions, or the months of one measure), families kept and
//! the visual chosen by the user. The engine computes every value; the
//! interface only draws the visual. Amounts are signed (income +,
//! charges −): a positive variance is favourable.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::super::analysis::variance_bps;
use super::super::dataset::Prepared;
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning};
use super::super::{consolidate, invalid};
use super::sources::{collect, SourceInfo};
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

/// At most this many families kept, and rows returned.
pub const MAX_VIEW_FAMILIES: usize = 20;
pub const MAX_VIEW_ROWS: usize = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ViewVisual {
    Table,
    Bars,
    Lines,
    Waterfall,
    Heatmap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ViewMeasure {
    Reference,
    Compare,
    Variance,
    /// Variance in basis points of the reference.
    VariancePct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ViewColumns {
    /// One column per measure.
    Measures,
    /// One column per month, for the first measure.
    Periods,
}

/// What a saved view keeps (with the address of its filters).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ViewSpec {
    /// One or two of `FAMILY`, `ACCOUNT`, `ENTITY`, `BU`, `AXIS`.
    pub rows: Vec<Dim>,
    pub columns: ViewColumns,
    pub measures: Vec<ViewMeasure>,
    /// Families kept (management families or system lines); empty: all.
    pub families: Vec<String>,
    pub visual: ViewVisual,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ViewRequest {
    pub filters: DashboardRequest,
    pub spec: ViewSpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ViewColumn {
    /// The measure, or the month `AAAA-MM`.
    pub key: String,
    pub measure: ViewMeasure,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ViewRow {
    /// One value per row dimension.
    pub key: Vec<String>,
    /// One value per column (`None`: percentage on a zero reference).
    #[cfg_attr(feature = "ts", ts(type = "(number | null)[]"))]
    pub values: Vec<Option<i64>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ViewResult {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    pub spec: ViewSpec,
    pub columns: Vec<ViewColumn>,
    pub rows: Vec<ViewRow>,
    #[cfg_attr(feature = "ts", ts(type = "(number | null)[]"))]
    pub total: Vec<Option<i64>>,
    /// More rows than [`MAX_VIEW_ROWS`]: the rest is left out.
    pub truncated: bool,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

/// Checks a view: rows, measures and families within their limits.
pub fn validate_spec(spec: &ViewSpec) -> Result<(), AppError> {
    let err = |what: &str| invalid("dashboard.errors.view", what.to_owned());
    if spec.rows.is_empty() || spec.rows.len() > 2 {
        return Err(err("rows"));
    }
    if spec.rows.iter().any(|d| matches!(d, Dim::Period | Dim::Rubric)) {
        return Err(err("rows"));
    }
    if spec.rows.len() == 2 && spec.rows[0] == spec.rows[1] {
        return Err(err("rows"));
    }
    if spec.measures.is_empty() || spec.measures.len() > 4 {
        return Err(err("measures"));
    }
    let mut seen = spec.measures.clone();
    seen.sort_by_key(|m| *m as u8);
    seen.dedup();
    if seen.len() != spec.measures.len() {
        return Err(err("measures"));
    }
    if spec.families.len() > MAX_VIEW_FAMILIES
        || spec
            .families
            .iter()
            .any(|f| f.is_empty() || f.len() > 40 || !f.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
    {
        return Err(err("families"));
    }
    if spec.visual == ViewVisual::Waterfall && (spec.rows.len() != 1 || spec.columns != ViewColumns::Measures)
    {
        return Err(err("visual"));
    }
    Ok(())
}

fn measure_code(m: ViewMeasure) -> &'static str {
    match m {
        ViewMeasure::Reference => "REFERENCE",
        ViewMeasure::Compare => "COMPARE",
        ViewMeasure::Variance => "VARIANCE",
        ViewMeasure::VariancePct => "VARIANCE_PCT",
    }
}

fn measure(m: ViewMeasure, r: i64, c: i64) -> Option<i64> {
    match m {
        ViewMeasure::Reference => Some(r),
        ViewMeasure::Compare => Some(c),
        ViewMeasure::Variance => Some(c.saturating_sub(r)),
        ViewMeasure::VariancePct => variance_bps(r, c.saturating_sub(r)).map(i64::from),
    }
}

/// Values of a view (EX-D11).
pub fn view_report(data: &Prepared, req: &ViewRequest, scope: &Scope) -> Result<ViewResult, AppError> {
    let f = &req.filters;
    let spec = &req.spec;
    validate_spec(spec)?;
    if f.reference == f.compare {
        return Err(invalid("consolidation.errors.versions", f.compare.clone()));
    }
    let versions = vec![f.reference.clone(), f.compare.clone()];
    let q = Query::new(data, &f.query(versions.clone(), vec![]), scope)?;
    // The family (for the filter) is read from the rows when they hold it,
    // else from an extra first dimension; then the rows, then the month.
    let in_rows = spec.rows.iter().position(|d| *d == Dim::Family);
    let offset = usize::from(in_rows.is_none());
    let mut dims = if in_rows.is_some() {
        vec![]
    } else {
        vec![Dim::Family]
    };
    dims.extend(spec.rows.iter().cloned());
    if spec.columns == ViewColumns::Periods {
        dims.push(Dim::Period);
    }
    let cube = consolidate(data, &f.query(versions, dims), scope)?;
    let width = spec.rows.len();
    let mut sums: BTreeMap<Vec<String>, BTreeMap<String, [i64; 2]>> = BTreeMap::new();
    let mut total: BTreeMap<String, [i64; 2]> = BTreeMap::new();
    for c in &cube.cells {
        let family = c
            .key
            .get(in_rows.unwrap_or(0))
            .map(String::as_str)
            .unwrap_or_default();
        if !spec.families.is_empty() && !spec.families.iter().any(|x| x == family) {
            continue;
        }
        let key: Vec<String> = c.key.iter().skip(offset).take(width).cloned().collect();
        let column = if spec.columns == ViewColumns::Periods {
            c.key.get(offset + width).cloned().unwrap_or_default()
        } else {
            String::new()
        };
        for target in [sums.entry(key).or_default(), &mut total] {
            let e = target.entry(column.clone()).or_default();
            for (i, x) in c.values.iter().take(2).enumerate() {
                e[i] = e[i].saturating_add(*x);
            }
        }
    }

    let columns: Vec<ViewColumn> = match spec.columns {
        ViewColumns::Measures => spec
            .measures
            .iter()
            .map(|m| ViewColumn {
                key: measure_code(*m).to_owned(),
                measure: *m,
            })
            .collect(),
        ViewColumns::Periods => cube
            .periods
            .iter()
            .map(|p| ViewColumn {
                key: p.clone(),
                measure: spec.measures[0],
            })
            .collect(),
    };
    let values = |by: &BTreeMap<String, [i64; 2]>| -> Vec<Option<i64>> {
        columns
            .iter()
            .map(|col| {
                let at = if spec.columns == ViewColumns::Periods {
                    col.key.as_str()
                } else {
                    ""
                };
                let s = by.get(at).copied().unwrap_or_default();
                measure(col.measure, s[0], s[1])
            })
            .collect()
    };
    let truncated = sums.len() > MAX_VIEW_ROWS;
    let rows = sums
        .iter()
        .take(MAX_VIEW_ROWS)
        .map(|(key, by)| ViewRow {
            key: key.clone(),
            values: values(by),
        })
        .collect();
    let total = values(&total);
    Ok(ViewResult {
        currency: cube.currency.clone(),
        reference: f.reference.clone(),
        compare: f.compare.clone(),
        spec: spec.clone(),
        columns,
        rows,
        total,
        truncated,
        warnings: cube.warnings,
        sources: collect(data, &q),
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    fn spec() -> ViewSpec {
        ViewSpec {
            rows: vec![Dim::Entity],
            columns: ViewColumns::Measures,
            measures: vec![
                ViewMeasure::Reference,
                ViewMeasure::Compare,
                ViewMeasure::Variance,
            ],
            families: vec![],
            visual: ViewVisual::Table,
        }
    }

    #[test]
    fn a_view_keeps_within_its_limits() {
        assert!(validate_spec(&spec()).is_ok());
        let bad = |f: &dyn Fn(&mut ViewSpec)| {
            let mut s = spec();
            f(&mut s);
            validate_spec(&s).is_err()
        };
        assert!(bad(&|s| s.rows.clear()));
        assert!(bad(&|s| s.rows = vec![Dim::Entity, Dim::Entity]));
        assert!(bad(&|s| s.rows = vec![Dim::Entity, Dim::Bu, Dim::Account]));
        assert!(bad(&|s| s.rows = vec![Dim::Period]));
        assert!(bad(
            &|s| s.measures = vec![ViewMeasure::Compare, ViewMeasure::Compare]
        ));
        assert!(bad(&|s| s.families = vec!["revenue <b>".into()]));
        assert!(bad(&|s| {
            s.rows = vec![Dim::Entity, Dim::Bu];
            s.visual = ViewVisual::Waterfall;
        }));
    }

    #[test]
    fn measures_are_signed_and_the_percentage_needs_a_reference() {
        assert_eq!(measure(ViewMeasure::Variance, -100, -120), Some(-20));
        assert_eq!(measure(ViewMeasure::VariancePct, 200, 250), Some(2_500));
        assert_eq!(measure(ViewMeasure::VariancePct, 0, 250), None);
    }
}

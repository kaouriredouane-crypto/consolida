//! EX-D05: trends over 12 or 24 rolling months — actual against the
//! reference, then the landing projected to the end of the fiscal year with
//! an uncertainty band (minimum and maximum of the methods).
//!
//! Methods for a month after the last actual: the reference month
//! (« budget restant », the central projection), the average of the last
//! three actual months (« tendance »), and the same month of the previous
//! year when an N-1 version is known.

use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::super::analysis::{variance_bps, LandingMethod};
use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::rows::Query;
use super::super::types::{ConsolidationRequest, Dim, EngineWarning};
use super::super::{consolidate, invalid};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::statement::prior_version;
use super::summary::{line_id, line_value};
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

/// Actual months averaged by the trend method (as the landing default).
pub const TREND_MONTHS: i32 = 3;

/// Indicators of the page: code, statement line, read as a magnitude.
const INDICATORS: [(&str, &str, bool); 4] = [
    ("REVENUE", "F:REVENUE", false),
    ("EBITDA", "S:EBITDA", false),
    ("PERSONNEL", "F:PERSONNEL", true),
    ("NET_RESULT", "S:NET_RESULT", false),
];

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TrendRequest {
    pub filters: DashboardRequest,
    /// 12 or 24.
    pub months: u8,
}

/// One month of an indicator. Amounts read as on the cards: charges as
/// positive magnitudes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TrendMonth {
    pub period: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    /// `None` after the last actual month.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub compare: Option<i64>,
    /// Same month of the previous year.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub prior: Option<i64>,
    /// Projected months only: central projection and band.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub projection: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub low: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub high: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LandingFigure {
    pub method: LandingMethod,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
}

/// Full-year landing of an indicator by method, and its band.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TrendLanding {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub actual_to_date: i64,
    /// Full-year reference.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    /// « Budget restant ».
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub central: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub low: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub high: i64,
    /// Landings by the methods of EX-V04 (budget remaining, trend).
    pub methods: Vec<LandingFigure>,
    /// Actual to date + the remaining months of N-1: not a method of
    /// EX-V04, it only widens the band.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub prior_method: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TrendSeries {
    /// `REVENUE`, `EBITDA`, `PERSONNEL` or `NET_RESULT`.
    pub code: String,
    /// Statement row behind the indicator (`F:…` or `S:…`).
    pub line: String,
    /// Read as a positive magnitude (a charge).
    pub charge: bool,
    pub points: Vec<TrendMonth>,
    pub landing: TrendLanding,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TrendReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    pub prior: Option<String>,
    pub periods: Vec<String>,
    /// Last month of actuals (`None` when the compared version is not an
    /// actual, or has no figures in the window).
    pub last_actual: Option<String>,
    pub fiscal_from: String,
    pub fiscal_to: String,
    pub series: Vec<TrendSeries>,
    pub headline: Headline,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

/// Line id → cents, per month.
type Monthly = BTreeMap<i32, BTreeMap<String, i64>>;

fn monthly(
    data: &Prepared,
    base: &ConsolidationRequest,
    from: i32,
    to: i32,
    version: &str,
    scope: &Scope,
) -> Result<(Monthly, Vec<EngineWarning>), AppError> {
    let cube = consolidate(
        data,
        &ConsolidationRequest {
            from: format_period(from),
            to: format_period(to),
            versions: vec![version.to_owned()],
            dims: vec![Dim::Family, Dim::Account, Dim::Period],
            ..base.clone()
        },
        scope,
    )?;
    let mut out: Monthly = BTreeMap::new();
    for c in &cube.cells {
        let Some(m) = parse_period(&c.key[2]) else {
            continue;
        };
        let e = out
            .entry(m)
            .or_default()
            .entry(line_id(&c.key[0], &c.key[1]))
            .or_default();
        *e = e.saturating_add(c.values.first().copied().unwrap_or(0));
    }
    Ok((out, cube.warnings))
}

fn round(x: Decimal) -> i64 {
    i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).unwrap_or(0)
}

struct Inputs<'a> {
    reference: &'a Monthly,
    compare: &'a Monthly,
    /// Keyed by the month of the window (already shifted by 12 months).
    prior: Option<&'a Monthly>,
    window: (i32, i32),
    fiscal: (i32, i32),
    last: Option<i32>,
}

fn series(code: &str, line: &str, charge: bool, x: &Inputs) -> TrendSeries {
    let sign = if charge { -1 } else { 1 };
    let read = |m: &Monthly, month: i32| -> Option<i64> {
        m.get(&month).map(|l| line_value(l, line).saturating_mul(sign))
    };
    let value = |m: &Monthly, month: i32| read(m, month).unwrap_or(0);
    // Trend: average of the last actual months of the fiscal year.
    let trend = x.last.and_then(|last| {
        let start = (last - TREND_MONTHS + 1).max(x.fiscal.0);
        let n = last - start + 1;
        (n > 0).then(|| {
            let sum: i64 = (start..=last).map(|m| value(x.compare, m)).sum();
            Decimal::from(sum) / Decimal::from(n)
        })
    });
    let projected_from = x.last.map_or(x.fiscal.0, |l| l + 1).max(x.fiscal.0);
    let mut points = Vec::new();
    for m in x.window.0..=x.window.1 {
        let projected = x.last.is_some() && m >= projected_from && m <= x.fiscal.1;
        let reference = value(x.reference, m);
        let prior = x.prior.and_then(|p| read(p, m));
        let (projection, low, high) = if projected {
            let mut methods = vec![reference];
            if let Some(t) = trend {
                methods.push(round(t));
            }
            if let Some(p) = prior {
                methods.push(p);
            }
            (
                Some(reference),
                methods.iter().min().copied(),
                methods.iter().max().copied(),
            )
        } else {
            (None, None, None)
        };
        let actual = match x.last {
            Some(last) => (m <= last).then(|| value(x.compare, m)),
            None => Some(value(x.compare, m)),
        };
        points.push(TrendMonth {
            period: format_period(m),
            reference,
            compare: actual,
            prior,
            projection,
            low,
            high,
        });
    }

    // Full-year landing by method, over the fiscal year.
    let closed = x.last.unwrap_or(x.fiscal.0 - 1).min(x.fiscal.1);
    let actual_to_date: i64 = (x.fiscal.0..=closed).map(|m| value(x.compare, m)).sum();
    let remaining: Vec<i32> = (projected_from..=x.fiscal.1).collect();
    let budget_rest: i64 = remaining.iter().map(|m| value(x.reference, *m)).sum();
    let reference: i64 = (x.fiscal.0..=x.fiscal.1).map(|m| value(x.reference, m)).sum();
    let mut methods = vec![LandingFigure {
        method: LandingMethod::BudgetRemaining,
        amount: actual_to_date.saturating_add(budget_rest),
    }];
    if let Some(t) = trend {
        methods.push(LandingFigure {
            method: LandingMethod::Trend,
            amount: actual_to_date.saturating_add(round(t * Decimal::from(remaining.len()))),
        });
    }
    // N-1 counts only when it covers every remaining month.
    let prior_method = x.prior.and_then(|p| {
        let rest: Option<Vec<i64>> = remaining.iter().map(|m| read(p, *m)).collect();
        rest.map(|r| actual_to_date.saturating_add(r.into_iter().sum::<i64>()))
    });
    let all = methods.iter().map(|m| m.amount).chain(prior_method);
    let central = actual_to_date.saturating_add(budget_rest);
    TrendSeries {
        code: code.to_owned(),
        line: line.to_owned(),
        charge,
        points,
        landing: TrendLanding {
            actual_to_date,
            reference,
            central,
            low: all.clone().min().unwrap_or(central),
            high: all.max().unwrap_or(central),
            methods,
            prior_method,
        },
    }
}

/// Trends of the dashboard filters (EX-D05).
pub fn trend_report(data: &Prepared, req: &TrendRequest, scope: &Scope) -> Result<TrendReport, AppError> {
    let f = &req.filters;
    if f.reference == f.compare {
        return Err(invalid("consolidation.errors.versions", f.compare.clone()));
    }
    if req.months != 12 && req.months != 24 {
        return Err(invalid("dashboard.errors.trendMonths", req.months.to_string()));
    }
    let period =
        |p: &str| parse_period(p).ok_or_else(|| invalid("consolidation.errors.period", p.to_owned()));
    let (to, fy_from, fy_to) = (period(&f.to)?, period(&f.fiscal_from)?, period(&f.fiscal_to)?);
    if fy_to < fy_from {
        return Err(invalid(
            "consolidation.errors.range",
            format!("{}..{}", f.fiscal_from, f.fiscal_to),
        ));
    }
    let end = to.max(fy_to);
    let start = end - i32::from(req.months) + 1;
    let base = f.query(vec![], vec![]);
    let (reference, mut warnings) = monthly(data, &base, start, end, &f.reference, scope)?;
    let (compare, w) = monthly(data, &base, start, end, &f.compare, scope)?;
    warnings.extend(w);
    let prior_code = prior_version(data, f).map(str::to_owned);
    let prior = match &prior_code {
        Some(p) => {
            // N-1 is read twelve months earlier, never aligned.
            let plain = ConsolidationRequest {
                align_to: None,
                ..base.clone()
            };
            let (m, w) = monthly(data, &plain, start - 12, end - 12, p, scope)?;
            warnings.extend(w);
            Some(m.into_iter().map(|(k, v)| (k + 12, v)).collect::<Monthly>())
        }
        None => None,
    };
    warnings.dedup();
    let is_actual = data
        .settings
        .versions
        .iter()
        .any(|v| v.code == f.compare && v.kind == "REALISE");
    let last = is_actual
        .then(|| {
            compare
                .iter()
                .filter(|(_, lines)| lines.values().any(|v| *v != 0))
                .map(|(m, _)| *m)
                .max()
        })
        .flatten();
    let inputs = Inputs {
        reference: &reference,
        compare: &compare,
        prior: prior.as_ref(),
        window: (start, end),
        fiscal: (fy_from, fy_to),
        last,
    };
    let list: Vec<TrendSeries> = INDICATORS
        .iter()
        .map(|(code, line, charge)| series(code, line, *charge, &inputs))
        .collect();

    let headline = match (last, list.iter().find(|s| s.code == "NET_RESULT")) {
        (Some(_), Some(net)) => {
            let l = &net.landing;
            let variance = l.central.saturating_sub(l.reference);
            Headline::new(match variance.signum() {
                0 => "dashboard.trends.headline.inLine",
                1 => "dashboard.trends.headline.above",
                _ => "dashboard.trends.headline.below",
            })
            .money("landing", l.central)
            .money("variance", variance.saturating_abs())
            .bps(
                "pct",
                variance_bps(l.reference, variance).unwrap_or(0).saturating_abs(),
            )
            .version("reference", &f.reference)
            .money("low", l.low)
            .money("high", l.high)
        }
        _ => Headline::new("dashboard.trends.headline.noActual").version("compare", &f.compare),
    };
    let mut versions = vec![f.reference.clone(), f.compare.clone()];
    versions.extend(prior_code.clone());
    let q = Query::new(
        data,
        &ConsolidationRequest {
            from: format_period(start),
            to: format_period(end),
            ..f.query(versions, vec![])
        },
        scope,
    )?;
    Ok(TrendReport {
        currency: data.currency.clone(),
        reference: f.reference.clone(),
        compare: f.compare.clone(),
        prior: prior_code,
        periods: (start..=end).map(format_period).collect(),
        last_actual: last.map(format_period),
        fiscal_from: f.fiscal_from.clone(),
        fiscal_to: f.fiscal_to.clone(),
        series: list,
        headline,
        warnings,
        sources: collect(data, &q),
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    fn months(values: &[(i32, i64)]) -> Monthly {
        values
            .iter()
            .map(|(m, v)| (*m, BTreeMap::from([("F:REVENUE".to_owned(), *v)])))
            .collect()
    }

    #[test]
    fn the_band_holds_every_method_and_the_landing_adds_up() {
        let reference = months(&[(0, 100), (1, 100), (2, 100), (3, 100)]);
        let compare = months(&[(0, 130), (1, 110)]);
        let prior = months(&[(2, 80), (3, 150)]);
        let x = Inputs {
            reference: &reference,
            compare: &compare,
            prior: Some(&prior),
            window: (0, 3),
            fiscal: (0, 3),
            last: Some(1),
        };
        let s = series("REVENUE", "F:REVENUE", false, &x);
        assert_eq!(s.points[1].compare, Some(110));
        assert_eq!(s.points[2].compare, None);
        // Month 2: budget 100, trend 120, N-1 80.
        assert_eq!(
            (s.points[2].projection, s.points[2].low, s.points[2].high),
            (Some(100), Some(80), Some(120))
        );
        assert_eq!(s.points[1].projection, None);
        let l = &s.landing;
        assert_eq!(l.actual_to_date, 240);
        assert_eq!(l.central, 440);
        assert_eq!(l.methods[1].amount, 240 + 240);
        assert_eq!(l.prior_method, Some(240 + 230));
        assert_eq!((l.low, l.high), (440, 480));
        assert_eq!(l.reference, 400);
    }

    #[test]
    fn charges_read_as_magnitudes_and_no_projection_without_actuals() {
        let line = |v: i64| BTreeMap::from([("F:PERSONNEL".to_owned(), v)]);
        let reference: Monthly = BTreeMap::from([(0, line(-50)), (1, line(-50))]);
        let x = Inputs {
            reference: &reference,
            compare: &BTreeMap::new(),
            prior: None,
            window: (0, 1),
            fiscal: (0, 1),
            last: None,
        };
        let s = series("PERSONNEL", "F:PERSONNEL", true, &x);
        assert_eq!(s.points[0].reference, 50);
        assert!(s.points.iter().all(|p| p.projection.is_none()));
        assert_eq!(s.landing.central, 100);
    }
}

//! IAS 19: retirement indemnities, projected unit credit method (§67).
//!
//! For each employee, the indemnity at retirement is the scale (hours of
//! salary per year of seniority) applied to the seniority at retirement and
//! to the hourly salary projected with the salary growth; it is attributed
//! pro rata of the seniority already rendered (§70), weighted by the
//! probability of staying (turnover) and discounted (§83). No mortality
//! table is applied.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::{
    bps, detail, month, months_between, part, pow, proposal, valid_date, Basis, Books, IfrsError, Proposal,
    Standard, OCI, OPENING,
};

/// Provision for retirement (CGNC), service cost, interest cost and the
/// reversal of the CGNC movement of the year.
pub const PROVISION: &str = "1555";
pub const SERVICE: &str = "6176";
pub const INTEREST: &str = "6388";
pub const CGNC_MOVEMENT: &str = "6195";

/// One employee of the census (codes only, no names).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Employee {
    pub entity: String,
    pub code: String,
    /// Dates of birth and of hiring (AAAA-MM-JJ).
    pub birth: String,
    pub hire: String,
    /// Gross monthly salary.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub salary_cents: i64,
}

/// One band of the scale: hours of salary for each year of seniority up to
/// `up_to_years` (the last band has none).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Band {
    pub up_to_years: Option<u32>,
    /// Hours per year of seniority, in hundredths.
    pub hours_x100: u32,
}

/// Actuarial hypotheses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Hypotheses {
    pub discount_bps: u32,
    pub salary_growth_bps: u32,
    /// Annual probability of leaving before retirement.
    pub turnover_bps: u32,
    pub retirement_age: u32,
    /// Hours of a month of salary, in hundredths.
    pub monthly_hours_x100: u32,
    pub scale: Vec<Band>,
}

/// Scale of article 53 of the Moroccan Labour Code: 96 hours per year up to
/// 5 years, 144 from 6 to 10, 192 from 11 to 15, 240 beyond.
pub fn default_scale() -> Vec<Band> {
    vec![
        Band {
            up_to_years: Some(5),
            hours_x100: 9_600,
        },
        Band {
            up_to_years: Some(10),
            hours_x100: 14_400,
        },
        Band {
            up_to_years: Some(15),
            hours_x100: 19_200,
        },
        Band {
            up_to_years: None,
            hours_x100: 24_000,
        },
    ]
}

impl Default for Hypotheses {
    fn default() -> Self {
        Self {
            discount_bps: 350,
            salary_growth_bps: 300,
            turnover_bps: 500,
            retirement_age: 60,
            monthly_hours_x100: 19_100,
            scale: default_scale(),
        }
    }
}

pub(super) fn validate(h: &Hypotheses) -> Result<(), IfrsError> {
    let rates_ok = h.discount_bps <= 10_000 && h.salary_growth_bps <= 10_000 && h.turnover_bps < 10_000;
    let mut previous = 0;
    let mut bands_ok = !h.scale.is_empty();
    for (i, b) in h.scale.iter().enumerate() {
        let last = i + 1 == h.scale.len();
        match b.up_to_years {
            Some(y) if !last && y > previous => previous = y,
            None if last => {}
            _ => bands_ok = false,
        }
    }
    if rates_ok && bands_ok && (50..=75).contains(&h.retirement_age) && h.monthly_hours_x100 > 0 {
        Ok(())
    } else {
        Err(IfrsError::Hypotheses)
    }
}

pub fn validate_employee(e: &Employee) -> Result<(), IfrsError> {
    let bad = || IfrsError::Employee(e.code.clone());
    if e.entity.trim().is_empty() || e.code.trim().is_empty() || e.salary_cents < 0 {
        return Err(bad());
    }
    for d in [&e.birth, &e.hire] {
        if !valid_date(d) {
            return Err(IfrsError::Date(d.clone()));
        }
    }
    if e.hire <= e.birth {
        return Err(bad());
    }
    Ok(())
}

/// Hours of the scale for `months` of seniority.
fn hours(scale: &[Band], months: i64) -> Decimal {
    let mut total = Decimal::ZERO;
    let mut from = 0i64;
    for b in scale {
        let upper = b.up_to_years.map_or(i64::MAX, |y| i64::from(y) * 12);
        let span = months.min(upper) - from;
        if span > 0 {
            total += Decimal::from(span) * Decimal::new(i64::from(b.hours_x100), 2) / Decimal::from(12);
        }
        from = upper;
        if from >= months {
            break;
        }
    }
    total
}

/// Valuation of one employee at the end of month `v`.
struct Valuation {
    /// Obligation and cost of the months of service rendered in the year.
    dbo: Decimal,
    service: Decimal,
}

fn value(
    e: &Employee,
    h: &Hypotheses,
    v: (i32, u32),
    year_months: i64,
) -> Result<Option<Valuation>, IfrsError> {
    let hire = month(&e.hire)?;
    let birth = month(&e.birth)?;
    let seniority = months_between(hire, v);
    if seniority < 0 {
        return Ok(None);
    }
    let retire = (birth.0 + i32::try_from(h.retirement_age).unwrap_or(60), birth.1);
    let n = months_between(v, retire).max(0);
    let total = seniority + n;
    if total <= 0 {
        return Ok(None);
    }
    let n32 = u32::try_from(n).unwrap_or(u32::MAX);
    let twelve = Decimal::from(12);
    let hourly = Decimal::from(e.salary_cents) / Decimal::new(i64::from(h.monthly_hours_x100), 2);
    let growth = pow(Decimal::ONE + bps(h.salary_growth_bps) / twelve, n32);
    let benefit = hours(&h.scale, total) * hourly * growth;
    let stay = pow(Decimal::ONE - bps(h.turnover_bps) / twelve, n32);
    let discount = pow(Decimal::ONE + bps(h.discount_bps) / twelve, n32);
    let unit = benefit * stay / discount / Decimal::from(total);
    Ok(Some(Valuation {
        dbo: unit * Decimal::from(seniority),
        service: unit * Decimal::from(seniority.min(year_months).max(0)),
    }))
}

/// The IAS 19 proposal of an entity with a census.
pub(super) fn propose(
    entity: &str,
    staff: &[&Employee],
    h: &Hypotheses,
    books: &Books,
    opening: Option<&Books>,
    start: (i32, u32),
    close: (i32, u32),
) -> Result<Option<Proposal>, IfrsError> {
    if staff.is_empty() {
        return Ok(None);
    }
    let year_months = months_between(start, close) + 1;
    let before = if start.1 == 1 {
        (start.0 - 1, 12)
    } else {
        (start.0, start.1 - 1)
    };
    let (mut dbo_c, mut dbo_o, mut service) = (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    for e in staff {
        if let Some(v) = value(e, h, close, year_months)? {
            dbo_c += v.dbo;
            service += v.service;
        }
        if let Some(v) = value(e, h, before, 0)? {
            dbo_o += v.dbo;
        }
    }
    let (dbo_c, dbo_o, service) = (part(dbo_c), part(dbo_o), part(service));
    let interest =
        part(Decimal::from(dbo_o) * bps(h.discount_bps) * Decimal::from(year_months) / Decimal::from(12));
    let remeasurement = dbo_c - dbo_o - service - interest;
    let p_c = -books.sum(PROVISION);
    let p_o = opening.map_or(p_c, |o| -o.sum(PROVISION));
    let lines = vec![
        (PROVISION, p_c - dbo_c),
        (OPENING, dbo_o - p_o),
        (SERVICE, service),
        (INTEREST, interest),
        (OCI, remeasurement),
        (CGNC_MOVEMENT, p_o - p_c),
    ];
    let details = vec![
        detail("dboClosing", None, dbo_c),
        detail("dboOpening", None, dbo_o),
        detail("serviceCost", None, service),
        detail("interestCost", None, interest),
        detail("remeasurement", None, remeasurement),
        detail("provisionCgnc", None, p_c),
    ];
    Ok(proposal(entity, Standard::Ias19, Basis::Census, lines, details))
}

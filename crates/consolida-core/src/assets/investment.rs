//! Investment budget (v1.7.1): planned acquisitions of a budget version,
//! their payment schedule, their VAT and their depreciation.
//!
//! - An investment is an asset not yet in the register: it is depreciated
//!   with the same engine (straight-line to the day, Moroccan declining).
//! - Its cost is entered excluding VAT; the VAT (rate of the entity, or of
//!   the project) is paid with it and recovered with the next VAT return.
//! - Its payments follow a schedule in percentages of the cost (100 % in the
//!   month put in service when none is entered); amounts are split with
//!   the largest remainder, so that no cent is lost.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::{day, depreciation_at, month_end, Asset, Method, MAX_COST};
use crate::money::{allocate_largest_remainder, Money};

/// 100 % in basis points.
pub const FULL: i64 = 10_000;
/// Longest schedule accepted.
pub const MAX_PAYMENTS: usize = 60;

/// One payment of a schedule: a month and a share of the cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "InvestmentPayment"))]
pub struct Payment {
    /// `AAAA-MM`.
    pub period: String,
    /// Share of the cost, in basis points.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub bps: i64,
}

/// One planned investment of a budget version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Investment {
    pub version: String,
    pub entity: String,
    pub code: String,
    pub label: String,
    /// CGNC account of class 2.
    pub account: String,
    /// Day put in service, `AAAA-MM-JJ`.
    pub in_service: String,
    /// Cost excluding VAT (cents).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    pub life_months: i32,
    pub method: Method,
    /// VAT rate in basis points; `None`: the rate of the entity.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub vat_bps: Option<i64>,
    /// Empty: paid in full in the month put in service.
    pub schedule: Vec<Payment>,
}

/// A payment with its amounts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "InvestmentCash"))]
pub struct Cash {
    pub period: String,
    /// Excluding VAT (cents).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net: i64,
    /// VAT paid, recovered with the next return (cents).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vat: i64,
}

fn valid_period(p: &str) -> bool {
    p.len() == 7 && p.as_bytes().get(4) == Some(&b'-') && month_end(p).is_some()
}

impl Investment {
    /// The asset it becomes once put in service.
    pub fn as_asset(&self) -> Asset {
        Asset {
            entity: self.entity.clone(),
            code: self.code.clone(),
            label: self.label.clone(),
            account: self.account.clone(),
            in_service: self.in_service.clone(),
            cost: self.cost,
            life_months: self.life_months,
            method: self.method,
            disposal_date: None,
            disposal_price: None,
        }
    }

    /// Checks the fields; the i18n key of the first fault.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version.trim().is_empty() {
            return Err("investments.errors.version");
        }
        self.as_asset().validate()?;
        if self.vat_bps.is_some_and(|v| !(0..=FULL).contains(&v)) {
            return Err("investments.errors.vat");
        }
        if self.schedule.len() > MAX_PAYMENTS {
            return Err("investments.errors.schedule");
        }
        let mut periods: Vec<&str> = Vec::new();
        for p in &self.schedule {
            if !valid_period(&p.period)
                || periods.contains(&p.period.as_str())
                || !(1..=FULL).contains(&p.bps)
            {
                return Err("investments.errors.schedule");
            }
            periods.push(&p.period);
        }
        if !self.schedule.is_empty() && self.schedule.iter().map(|p| p.bps).sum::<i64>() != FULL {
            return Err("investments.errors.scheduleTotal");
        }
        Ok(())
    }

    /// Schedule actually used: the one entered, else 100 % in the month
    /// put in service; sorted by month.
    pub fn effective_schedule(&self) -> Vec<Payment> {
        let mut s = if self.schedule.is_empty() {
            vec![Payment {
                period: self.in_service.get(..7).unwrap_or_default().to_owned(),
                bps: FULL,
            }]
        } else {
            self.schedule.clone()
        };
        s.sort_by(|a, b| a.period.cmp(&b.period));
        s
    }
}

/// `round(amount × bps / 10 000)`, half away from zero.
pub fn share(amount: i64, bps: i64) -> i64 {
    let p = i128::from(amount) * i128::from(bps);
    let q = (p.abs() + i128::from(FULL / 2)) / i128::from(FULL);
    i64::try_from(if p < 0 { -q } else { q }).unwrap_or(0)
}

fn split(total: i64, weights: &[Decimal]) -> Vec<i64> {
    allocate_largest_remainder(Money::from_cents(total), weights)
        .map(|v| v.into_iter().map(Money::cents).collect())
        .unwrap_or_else(|_| vec![0; weights.len()])
}

/// Payments of an investment, excluding VAT and VAT, at the rate given.
/// The parts sum exactly to the cost and to its VAT.
pub fn payments(inv: &Investment, vat_bps: i64) -> Vec<Cash> {
    let schedule = inv.effective_schedule();
    let weights: Vec<Decimal> = schedule.iter().map(|p| Decimal::from(p.bps)).collect();
    let cost = inv.cost.clamp(0, MAX_COST);
    let net = split(cost, &weights);
    let vat = split(share(cost, vat_bps.clamp(0, FULL)), &weights);
    schedule
        .into_iter()
        .zip(net.into_iter().zip(vat))
        .map(|(p, (net, vat))| Cash {
            period: p.period,
            net,
            vat,
        })
        .collect()
}

/// Depreciation of each month (`AAAA-MM`) for an asset of an entity whose
/// fiscal year opens in `start_month`.
pub fn monthly_dotations(a: &Asset, start_month: u32, months: &[String]) -> Vec<i64> {
    months
        .iter()
        .map(|m| {
            let (Some(first), Some(last)) = (day(&format!("{m}-01")), month_end(m)) else {
                return 0;
            };
            depreciation_at(a, start_month, last) - depreciation_at(a, start_month, first - 1)
        })
        .collect()
}

#[cfg(test)]
#[path = "investment_tests.rs"]
mod tests;

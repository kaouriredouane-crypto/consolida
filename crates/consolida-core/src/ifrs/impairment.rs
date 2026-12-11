//! IAS 36 impairment test of the goodwill (v1.9.4): one cash-generating
//! unit per subsidiary integrated with a goodwill, a simplified discounted
//! cash flow entered by the group (five annual flows, a discount rate and a
//! growth rate to perpetuity).
//!
//! - Value in use (IAS 36 §30, §33, §55): Σ CFₜ / (1 + r)ᵗ for t = 1..5,
//!   plus the terminal value CF₅ × (1 + g) / (r − g), discounted over five
//!   years.
//! - Carrying amount of the unit: its net assets (100 %) and the goodwill
//!   grossed up to 100 % (IAS 36 §C4, the minority interests being measured
//!   at their share of the net assets).
//! - The loss is first allocated to the goodwill (§104), and only the share
//!   of the parent is recognized (§C8). The part of the loss above the
//!   goodwill is not allocated to the other assets of the unit: it is shown
//!   as a figure and signalled.
//!
//! - An impairment of the goodwill is never reversed (§124): the largest
//!   impairment validated at an earlier closing is carried forward as a
//!   floor (v2.1.0). The part validated before the fiscal year goes to the
//!   opening retained earnings, the rest to the result of the year.
//!
//! Business choices confirmed by the owner (docs/PLAN.md, 11/12/2026): without hypotheses entered, the five flows
//! are the CGNC net result of the subsidiary annualized, at a 10 % discount
//! rate and a 2 % growth rate; the net assets are the CGNC equity and
//! result of the subsidiary at the closing, before the IFRS restatements.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::{bps, part, pow, proposal, Basis, Detail, IfrsError, Proposal, Standard};

/// Number of years of explicit flows.
pub const YEARS: usize = 5;
/// Account shown for the impairment of the goodwill (credit).
pub const GOODWILL_IMPAIRMENT: &str = "2900";
/// Account shown for the impairment charge (debit).
pub const IMPAIRMENT_CHARGE: &str = "6194";
/// Default discount rate and growth rate to perpetuity (basis points).
pub const DEFAULT_DISCOUNT_BPS: u32 = 1_000;
pub const DEFAULT_GROWTH_BPS: i32 = 200;
/// Largest flow accepted (cents): 10 billion.
const MAX_FLOW: i64 = 1_000_000_000_000;

/// Hypotheses of the discounted cash flow of one unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, rename = "ImpairmentHypotheses")
)]
pub struct Dcf {
    /// Cash flows of the five next years, at 100 % (cents).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub flows: Vec<i64>,
    /// Discount rate (basis points).
    pub discount_bps: u32,
    /// Growth rate to perpetuity (basis points, may be negative).
    pub growth_bps: i32,
}

/// What a test is computed from, for one subsidiary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub entity: String,
    /// IFRS goodwill attributable to the group.
    pub goodwill: i64,
    /// Percentage of interest of the group (basis points).
    pub interest_bps: u32,
    /// Net assets of the subsidiary at 100 %.
    pub net_assets: i64,
    /// CGNC net result of the year to date and its number of months.
    pub result: i64,
    pub months: u32,
    /// Impairment validated at an earlier closing (group share), and the
    /// part of it validated before the fiscal year.
    pub carried: i64,
    pub carried_before: i64,
}

/// Figures of a test.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "ImpairmentTest"))]
pub struct Test {
    pub entity: String,
    /// Hypotheses entered (false: prefilled from the result).
    pub entered: bool,
    pub dcf: Dcf,
    pub interest_bps: u32,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub goodwill: i64,
    /// Goodwill grossed up to 100 %.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub goodwill_gross: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net_assets: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub carrying: i64,
    /// Present value of the five flows and of the terminal value.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub discounted_flows: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub terminal_value: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub value_in_use: i64,
    /// Carrying amount above the value in use, at 100 % (0: no loss).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub loss: i64,
    /// Impairment of the goodwill recognized by the group.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub impairment: i64,
    /// Part of the loss above the goodwill, not allocated (100 %).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub excess: i64,
    /// Impairment validated at an earlier closing, carried forward (§124),
    /// and the part of it from the previous fiscal years.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub carried: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub carried_before: i64,
}

impl Test {
    /// Nothing new beyond the impairment carried forward.
    pub fn only_carried(&self) -> bool {
        self.carried > 0 && self.impairment == self.carried
    }
}

/// Validation of hypotheses: five flows, a rate up to 50 %, a growth below
/// the rate and between −10 % and +10 %.
pub fn validate(d: &Dcf) -> Result<(), IfrsError> {
    let flows_ok = d.flows.len() == YEARS && d.flows.iter().all(|f| f.abs() <= MAX_FLOW);
    let rates_ok = (1..=5_000).contains(&d.discount_bps)
        && (-1_000..=1_000).contains(&d.growth_bps)
        && i64::from(d.growth_bps) < i64::from(d.discount_bps);
    if flows_ok && rates_ok {
        Ok(())
    } else {
        Err(IfrsError::Impairment)
    }
}

/// Hypotheses prefilled from the result: the annualized result each year.
pub fn prefill(unit: &Unit) -> Dcf {
    let annual = if unit.months == 0 {
        0
    } else {
        part(Decimal::from(unit.result) * Decimal::from(12) / Decimal::from(unit.months))
    };
    Dcf {
        flows: vec![annual; YEARS],
        discount_bps: DEFAULT_DISCOUNT_BPS,
        growth_bps: DEFAULT_GROWTH_BPS,
    }
}

/// Present value of the five flows and of the terminal value.
fn values(d: &Dcf) -> (i64, i64) {
    let r = bps(d.discount_bps);
    let g = Decimal::new(i64::from(d.growth_bps), 4);
    let base = Decimal::ONE + r;
    let mut flows = Decimal::ZERO;
    let mut last = Decimal::ZERO;
    for (t, f) in (1u32..).zip(&d.flows) {
        let f = Decimal::from(*f);
        flows += f / pow(base, t);
        last = f;
    }
    let terminal = if r > g {
        last * (Decimal::ONE + g) / (r - g) / pow(base, 5)
    } else {
        Decimal::ZERO
    };
    (part(flows), part(terminal))
}

/// Test of one unit with its hypotheses (entered, or prefilled).
pub fn test(unit: &Unit, entered: Option<&Dcf>) -> Test {
    let dcf = entered.cloned().unwrap_or_else(|| prefill(unit));
    let interest = bps(unit.interest_bps);
    let gross = if unit.interest_bps == 0 {
        unit.goodwill
    } else {
        part(Decimal::from(unit.goodwill) / interest)
    };
    let carrying = unit.net_assets + gross;
    let (discounted_flows, terminal_value) = values(&dcf);
    let value_in_use = discounted_flows + terminal_value;
    let loss = (carrying - value_in_use).max(0);
    let on_goodwill = loss.min(gross);
    let tested = if on_goodwill == gross {
        unit.goodwill
    } else {
        part(Decimal::from(on_goodwill) * interest).min(unit.goodwill)
    };
    let carried = unit.carried.max(0);
    let impairment = tested.max(carried);
    Test {
        entity: unit.entity.clone(),
        entered: entered.is_some(),
        dcf,
        interest_bps: unit.interest_bps,
        goodwill: unit.goodwill,
        goodwill_gross: gross,
        net_assets: unit.net_assets,
        carrying,
        discounted_flows,
        terminal_value,
        value_in_use,
        loss,
        impairment,
        excess: loss - on_goodwill,
        carried,
        carried_before: unit.carried_before.clamp(0, carried),
    }
}

/// The impairment proposed by a test, if any.
pub fn propose(t: &Test) -> Option<Proposal> {
    if t.impairment <= 0 {
        return None;
    }
    let detail = |key: &str, cents: i64| Detail {
        key: key.to_owned(),
        item: None,
        cents,
    };
    let details = vec![
        detail("netAssets", t.net_assets),
        detail("goodwillGross", t.goodwill_gross),
        detail("carryingAmount", t.carrying),
        detail("discountedFlows", t.discounted_flows),
        detail("terminalValue", t.terminal_value),
        detail("valueInUse", t.value_in_use),
        detail("impairmentLoss", t.loss),
        detail("goodwillGroup", t.goodwill),
        detail("impairmentGroup", t.impairment),
    ];
    let mut details = details;
    if t.carried > 0 {
        details.push(detail("impairmentCarried", t.carried));
        details.push(detail("impairmentCarriedBefore", t.carried_before));
    }
    let basis = if t.entered {
        Basis::Forecast
    } else {
        Basis::Estimate
    };
    proposal(
        &t.entity,
        Standard::Ias36,
        basis,
        vec![
            (IMPAIRMENT_CHARGE, t.impairment - t.carried_before),
            (super::OPENING, t.carried_before),
            (GOODWILL_IMPAIRMENT, -t.impairment),
        ],
        details,
    )
}

/// Impairment of the year carried by the lines of a proposal (the charge).
pub fn amount(lines: &[super::RLine]) -> i64 {
    lines
        .iter()
        .filter(|l| l.code == IMPAIRMENT_CHARGE)
        .map(|l| l.cents)
        .sum()
}

/// Impairment of the previous fiscal years (opening retained earnings).
pub fn opening(lines: &[super::RLine]) -> i64 {
    lines
        .iter()
        .filter(|l| l.code == super::OPENING)
        .map(|l| l.cents)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(goodwill: i64, interest_bps: u32, net_assets: i64, result: i64) -> Unit {
        Unit {
            entity: "UB".into(),
            goodwill,
            interest_bps,
            net_assets,
            result,
            months: 12,
            carried: 0,
            carried_before: 0,
        }
    }

    fn dcf(flow: i64, discount_bps: u32, growth_bps: i32) -> Dcf {
        Dcf {
            flows: vec![flow; YEARS],
            discount_bps,
            growth_bps,
        }
    }

    #[test]
    fn the_value_in_use_discounts_five_flows_and_a_terminal_value() {
        // 100 a year at 10 % with no growth: a perpetuity worth 1 000.
        let t = test(&unit(0, 10_000, 0, 0), Some(&dcf(10_000, 1_000, 0)));
        assert_eq!(t.discounted_flows, 37_908);
        assert_eq!(t.terminal_value, 62_092);
        assert_eq!(t.value_in_use, 100_000);
    }

    #[test]
    fn no_impairment_while_the_value_in_use_covers_the_carrying_amount() {
        let t = test(&unit(20_000, 10_000, 70_000, 0), Some(&dcf(10_000, 1_000, 0)));
        assert_eq!((t.carrying, t.loss, t.impairment), (90_000, 0, 0));
        assert!(propose(&t).is_none());
    }

    #[test]
    fn the_loss_goes_to_the_goodwill_for_the_share_of_the_group() {
        // 85 % held: goodwill 17 000 grossed up to 20 000; carrying 110 000.
        let t = test(&unit(17_000, 8_500, 90_000, 0), Some(&dcf(10_000, 1_000, 0)));
        assert_eq!((t.goodwill_gross, t.carrying, t.loss), (20_000, 110_000, 10_000));
        assert_eq!((t.impairment, t.excess), (8_500, 0));
        let p = propose(&t).unwrap();
        assert_eq!(p.standard, Standard::Ias36);
        assert_eq!(p.basis, Basis::Forecast);
        assert_eq!(p.result, -8_500);
        assert_eq!(amount(&p.lines), 8_500);
        assert_eq!(p.lines.iter().map(|l| l.cents).sum::<i64>(), 0);
    }

    #[test]
    fn the_loss_above_the_goodwill_is_not_allocated() {
        let t = test(&unit(17_000, 8_500, 200_000, 0), Some(&dcf(10_000, 1_000, 0)));
        assert_eq!(t.impairment, 17_000);
        assert_eq!(t.excess, 120_000 - 20_000);
    }

    #[test]
    fn without_hypotheses_the_result_is_annualized() {
        let u = Unit {
            months: 6,
            ..unit(17_000, 8_500, 50_000, 3_000)
        };
        let t = test(&u, None);
        assert!(!t.entered);
        assert_eq!(t.dcf.flows, vec![6_000; YEARS]);
        assert_eq!((t.dcf.discount_bps, t.dcf.growth_bps), (1_000, 200));
        let p = propose(&test(&unit(17_000, 8_500, 900_000, 0), None)).unwrap();
        assert_eq!(p.basis, Basis::Estimate);
    }

    #[test]
    fn hypotheses_are_validated() {
        assert!(validate(&dcf(1, 1_000, 200)).is_ok());
        assert!(validate(&dcf(1, 0, -100)).is_err());
        assert!(validate(&dcf(1, 500, 500)).is_err());
        assert!(validate(&dcf(1, 6_000, 200)).is_err());
        assert!(validate(&dcf(MAX_FLOW + 1, 1_000, 200)).is_err());
        assert!(validate(&Dcf {
            flows: vec![1; 4],
            discount_bps: 1_000,
            growth_bps: 0
        })
        .is_err());
    }

    #[test]
    fn a_validated_impairment_is_never_reversed() {
        // No loss this time, but 3 000 validated earlier, 1 000 of it in a
        // previous fiscal year: carried as is, split charge / opening.
        let u = Unit {
            carried: 3_000,
            carried_before: 1_000,
            ..unit(17_000, 8_500, 70_000, 0)
        };
        let t = test(&u, Some(&dcf(10_000, 1_000, 0)));
        assert_eq!((t.loss, t.impairment), (0, 3_000));
        assert!(t.only_carried());
        let p = propose(&t).unwrap();
        assert_eq!(amount(&p.lines), 2_000);
        assert_eq!(opening(&p.lines), 1_000);
        assert_eq!(p.result, -2_000);
        assert_eq!(p.lines.iter().map(|l| l.cents).sum::<i64>(), 0);
        // A larger loss replaces the floor.
        let u = Unit {
            carried: 3_000,
            ..unit(17_000, 8_500, 90_000, 0)
        };
        let t = test(&u, Some(&dcf(10_000, 1_000, 0)));
        assert_eq!(t.impairment, 8_500);
        assert!(!t.only_carried());
    }

    proptest::proptest! {
        #[test]
        fn the_impairment_never_exceeds_the_goodwill(
            goodwill in 0i64..1_000_000,
            interest in 1u32..=10_000,
            net in -1_000_000i64..1_000_000,
            flow in -100_000i64..100_000,
            r in 100u32..3_000,
        ) {
            let t = test(&unit(goodwill, interest, net, 0), Some(&dcf(flow, r, 0)));
            proptest::prop_assert!(t.impairment >= 0 && t.impairment <= goodwill);
            // Never below what was carried forward.
            let c = goodwill / 2;
            let u = Unit { carried: c, ..unit(goodwill, interest, net, 0) };
            proptest::prop_assert!(test(&u, Some(&dcf(flow, r, 0))).impairment >= c);
            proptest::prop_assert_eq!(t.loss, (t.carrying - t.value_in_use).max(0));
            proptest::prop_assert!(t.excess >= 0);
        }
    }
}

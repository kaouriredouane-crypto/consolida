//! IAS 12: deferred taxes on the temporary differences created by the other
//! restatements (§15 liabilities, §24 assets), at the rate of the entity
//! (§47), the part of the other comprehensive income kept there (§61A).

use rust_decimal::Decimal;

use super::{bps, detail, part, proposal, Basis, Proposal, Standard, OCI, OPENING};

pub const ASSET: &str = "3458";
pub const LIABILITY: &str = "4458";
pub const CHARGE: &str = "6701";

fn balance_sheet(code: &str) -> bool {
    matches!(code.chars().next(), Some('1'..='5')) && code != OPENING && code != OCI
}

pub(super) fn propose(entity: &str, kept: &[&Proposal], rate_bps: u32) -> Option<Proposal> {
    if rate_bps == 0 || kept.is_empty() {
        return None;
    }
    let sum = |pred: &dyn Fn(&str) -> bool| -> i64 {
        kept.iter()
            .flat_map(|p| &p.lines)
            .filter(|l| pred(&l.code))
            .map(|l| l.cents)
            .sum()
    };
    let net_assets = sum(&balance_sheet);
    let opening = sum(&|c| c == OPENING);
    let oci = sum(&|c| c == OCI);
    let t = bps(rate_bps);
    let deferred = part(-t * Decimal::from(net_assets));
    let on_opening = part(-t * Decimal::from(opening));
    let on_oci = part(-t * Decimal::from(oci));
    let charge = -(deferred + on_opening + on_oci);
    let account = if deferred >= 0 { ASSET } else { LIABILITY };
    let lines = vec![
        (account, deferred),
        (OPENING, on_opening),
        (OCI, on_oci),
        (CHARGE, charge),
    ];
    let details = vec![
        detail("temporaryDifference", None, net_assets),
        detail("deferredTax", None, deferred),
    ];
    proposal(entity, Standard::Ias12, Basis::Restatements, lines, details)
}

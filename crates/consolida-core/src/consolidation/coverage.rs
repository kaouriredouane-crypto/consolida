//! Step 6 of ARCHITECTURE §5.2 (EX-C20, EX-C21, CLAUDE.md §6.6): a margin
//! is computed only on the BUs that have income **and** charges in the
//! version; the others are reported with their amounts.

use super::dataset::Prepared;
use super::rows::{Ledger, Line, Query};
use super::types::{MarginCoverage, Origin};

pub(crate) fn compute(data: &Prepared, q: &Query, ledger: &Ledger) -> Vec<MarginCoverage> {
    let n = data.bus.len();
    q.version_codes
        .iter()
        .enumerate()
        .map(|(v, code)| {
            let mut has_income = vec![false; n];
            let mut has_charge = vec![false; n];
            let mut before = vec![0i64; n];
            let mut after = vec![0i64; n];
            for r in ledger.rows.iter().filter(|r| r.version == v) {
                let bu = r.bu as usize;
                if bu >= n {
                    continue;
                }
                if r.origin == Origin::Fact && r.cents != 0 {
                    if r.is_income(data) {
                        has_income[bu] = true;
                    } else {
                        has_charge[bu] = true;
                    }
                }
                after[bu] += r.cents;
                if r.line != Line::Allocated {
                    before[bu] += r.cents;
                }
            }
            let mut c = MarginCoverage {
                version: code.clone(),
                margin_after_allocation: q.allocation.then_some(0),
                ..MarginCoverage::default()
            };
            for (bu, b) in data.bus.iter().enumerate() {
                if !q.bu_in[bu] {
                    continue;
                }
                match (has_income[bu], has_charge[bu]) {
                    (true, true) => {
                        c.complete.push(b.code.clone());
                        c.margin_complete_scope += before[bu];
                        if let Some(m) = c.margin_after_allocation.as_mut() {
                            *m += after[bu];
                        }
                    }
                    (false, true) => {
                        c.charges_only.push(b.code.clone());
                        c.unallocated_costs += before[bu];
                    }
                    (true, false) => {
                        c.revenue_only.push(b.code.clone());
                        c.unmatched_revenue += before[bu];
                    }
                    (false, false) => c.empty.push(b.code.clone()),
                }
            }
            c
        })
        .collect()
}

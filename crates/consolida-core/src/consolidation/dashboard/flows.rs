//! Flows of the result (« Le flux du résultat », DESIGN §5): from the
//! income to the net result, balance by balance, as links of a flow
//! diagram. Each balance (« solde intermédiaire de gestion ») is a hub:
//! the previous balance and the positive lines of the step flow in, the
//! negative lines and the next balance flow out, so that what enters a hub
//! equals what leaves it, to the cent.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::statement::Sums;
use super::{system_after, BALANCES};

/// Pool of the income lines of the first step (not a statement row).
pub const FLOW_INCOME: &str = "INCOME";

/// One link of the flow diagram, in cents (always positive).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct FlowLink {
    /// Statement row id (`F:…`, `SYS:…`, `S:…`) or `INCOME`.
    pub source: String,
    pub target: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
}

/// Flows of the compared version.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ResultFlows {
    pub links: Vec<FlowLink>,
    /// Balance at which the flows stop because it is zero or negative (a
    /// loss cannot be drawn as a flow); `None` when they reach the net result.
    pub stopped_at: Option<String>,
}

/// Builds the flows from the sums of the statement lines (compared version).
pub(crate) fn result_flows(by_line: &BTreeMap<String, Sums>) -> ResultFlows {
    let value = |id: &str| by_line.get(id).map(|s| s.compare).unwrap_or(0);
    let mut out = ResultFlows::default();
    let mut hub = FLOW_INCOME.to_owned();
    for (code, families) in BALANCES {
        let mut members: Vec<String> = Vec::new();
        for f in families.iter() {
            members.push(format!("F:{f}"));
            if let Some(s) = system_after(f) {
                members.push(format!("SYS:{s}"));
            }
        }
        for m in members {
            let v = value(&m);
            if v > 0 {
                out.links.push(FlowLink {
                    source: m,
                    target: hub.clone(),
                    amount: v,
                });
            } else if v < 0 {
                out.links.push(FlowLink {
                    source: hub.clone(),
                    target: m,
                    amount: v.saturating_neg(),
                });
            }
        }
        let balance = format!("S:{code}");
        let b = value(&balance);
        if b <= 0 {
            out.stopped_at = Some(code.to_owned());
            return out;
        }
        out.links.push(FlowLink {
            source: hub,
            target: balance.clone(),
            amount: b,
        });
        hub = balance;
    }
    out
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    fn lines(values: &[(&str, i64)]) -> BTreeMap<String, Sums> {
        let mut by_line: BTreeMap<String, Sums> = values
            .iter()
            .map(|(id, v)| {
                (
                    (*id).to_owned(),
                    Sums {
                        reference: 0,
                        compare: *v,
                        prior: 0,
                    },
                )
            })
            .collect();
        // Balances as the statement computes them: running sums.
        let mut running = 0_i64;
        for (code, families) in BALANCES {
            for f in families.iter() {
                running += by_line.get(&format!("F:{f}")).map(|s| s.compare).unwrap_or(0);
                if let Some(s) = system_after(f) {
                    running += by_line.get(&format!("SYS:{s}")).map(|s| s.compare).unwrap_or(0);
                }
            }
            by_line.insert(
                format!("S:{code}"),
                Sums {
                    reference: 0,
                    compare: running,
                    prior: 0,
                },
            );
        }
        by_line
    }

    fn net(flows: &ResultFlows, node: &str) -> i64 {
        let inflow: i64 = flows
            .links
            .iter()
            .filter(|l| l.target == node)
            .map(|l| l.amount)
            .sum();
        let outflow: i64 = flows
            .links
            .iter()
            .filter(|l| l.source == node)
            .map(|l| l.amount)
            .sum();
        inflow - outflow
    }

    #[test]
    fn every_hub_gives_out_exactly_what_it_receives() {
        let by_line = lines(&[
            ("F:REVENUE", 214_000),
            ("F:OTHER_INCOME", 349),
            ("SYS:IC_DIFF", 288),
            ("F:PURCHASES", -13_129),
            ("F:EXTERNAL", -43_426),
            ("F:TAXES", -1_731),
            ("F:PERSONNEL", -87_880),
            ("F:DEPRECIATION", -14_537),
            ("F:FINANCIAL", -2_238),
            ("F:INCOME_TAX", -4_624),
        ]);
        let flows = result_flows(&by_line);
        assert_eq!(flows.stopped_at, None);
        for hub in [
            FLOW_INCOME,
            "S:VALUE_ADDED",
            "S:EBITDA",
            "S:OPERATING_RESULT",
            "S:CURRENT_RESULT",
        ] {
            assert_eq!(net(&flows, hub), 0, "{hub}");
        }
        let last = flows.links.last().map(|l| (l.target.as_str(), l.amount));
        let expected = by_line.get("S:NET_RESULT").map(|s| s.compare).unwrap_or(0);
        assert_eq!(last, Some(("S:NET_RESULT", expected)));
        assert!(flows.links.iter().all(|l| l.amount > 0));
    }

    #[test]
    fn a_positive_line_after_the_income_flows_into_its_balance() {
        let by_line = lines(&[("F:REVENUE", 1_000), ("F:PERSONNEL", -600), ("F:FINANCIAL", 50)]);
        let flows = result_flows(&by_line);
        assert!(flows
            .links
            .iter()
            .any(|l| l.source == "F:FINANCIAL" && l.target == "S:OPERATING_RESULT" && l.amount == 50));
        assert_eq!(net(&flows, "S:OPERATING_RESULT"), 0);
    }

    #[test]
    fn the_flows_stop_at_a_loss() {
        let by_line = lines(&[
            ("F:REVENUE", 1_000),
            ("F:PERSONNEL", -1_200),
            ("F:INCOME_TAX", -10),
        ]);
        let flows = result_flows(&by_line);
        assert_eq!(flows.stopped_at.as_deref(), Some("EBITDA"));
        assert!(flows.links.iter().all(|l| l.target != "S:EBITDA"));
    }
}

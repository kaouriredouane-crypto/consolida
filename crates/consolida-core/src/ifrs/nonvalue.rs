//! IAS 38: start-up costs and deferred charges (« immobilisations en
//! non-valeurs » 211 and 212) are expenses (§69) and cannot be reinstated
//! as assets (§71).

use super::{detail, proposal, Basis, Books, Proposal, Standard, OPENING};

/// Gross accounts, their amortization, the amortization charge of the year
/// and the transfer of charges that capitalised them.
const GROSS: [&str; 2] = ["211", "212"];
const AMORTIZATION: [&str; 2] = ["2811", "2812"];
pub const CHARGE: &str = "6191";
pub const TRANSFER: &str = "7197";

fn net(b: &Books) -> i64 {
    GROSS.iter().chain(&AMORTIZATION).map(|p| b.sum(p)).sum()
}

pub(super) fn propose(entity: &str, books: &Books, opening: Option<&Books>) -> Option<Proposal> {
    let closing = net(books);
    let charge = books.sum(CHARGE);
    if closing == 0 && charge == 0 {
        return None;
    }
    // Without the opening balances, no charge was capitalised in the year.
    let open = opening.map_or(closing + charge, net);
    let capitalised = closing - open + charge;
    let mut lines: Vec<(&str, i64)> = Vec::new();
    let accounts: Vec<(String, i64)> = GROSS
        .iter()
        .chain(&AMORTIZATION)
        .flat_map(|p| books.accounts(p))
        .collect();
    for (code, cents) in &accounts {
        lines.push((code.as_str(), -cents));
    }
    lines.push((OPENING, open));
    lines.push((CHARGE, -charge));
    lines.push((TRANSFER, capitalised));
    let details = vec![
        detail("nonValueClosing", None, closing),
        detail("nonValueOpening", None, open),
        detail("amortizationReversed", None, charge),
        detail("chargesExpensed", None, capitalised),
    ];
    proposal(entity, Standard::Ias38, Basis::Balances, lines, details)
}

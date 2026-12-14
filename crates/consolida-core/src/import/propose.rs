//! Group account proposed for a line left unmapped (« Créer le compte
//! groupe depuis ce compte »): the CGNC account of its number, taken from
//! the full CGNC chart and hung under the deepest heading the group chart
//! already has.

use crate::project::settings::templates::{chart, ChartTemplate};
use crate::project::settings::{Account, MAX_ACCOUNT_LEVEL};

/// The CGNC account to add to the group chart for a source code of class
/// 6 or 7, or none when the code is not a CGNC number, or when every CGNC
/// account of its number is already a heading of the group chart. The
/// longest CGNC account that starts the code is preferred; it needs its
/// parent heading in the group chart (with room for one more level and the
/// same nature), otherwise a shorter one is tried (6385 without 638 → 638
/// under 63). A class heading (63) is proposed at the top level.
pub(super) fn proposal(accounts: &[Account], source: &str) -> Option<Account> {
    let source = source.trim();
    if !source.starts_with(['6', '7']) || !source.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let cgnc = chart(ChartTemplate::CgncComplete);
    let mut candidates: Vec<&Account> = cgnc
        .iter()
        .filter(|a| source.starts_with(a.code.as_str()))
        .collect();
    candidates.sort_by_key(|a| std::cmp::Reverse(a.code.len()));
    let sort = accounts.iter().map(|a| a.sort).max().unwrap_or(0) + 10;
    for c in candidates {
        if accounts.iter().any(|a| a.code == c.code) {
            // Already in the group chart: a heading (a leaf would have
            // recognised the line), so a shorter account is no better.
            return None;
        }
        let level = match c.parent.as_deref() {
            None => 1,
            Some(p) => match accounts.iter().find(|a| a.code == p) {
                Some(parent) if parent.level < MAX_ACCOUNT_LEVEL && parent.nature == c.nature => {
                    parent.level + 1
                }
                _ => continue,
            },
        };
        return Some(Account {
            level,
            driver: None,
            sort,
            ..c.clone()
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(templates: &[ChartTemplate]) -> Vec<Account> {
        let mut out: Vec<Account> = Vec::new();
        for t in templates {
            for a in chart(*t) {
                if !out.iter().any(|b| b.code == a.code) {
                    out.push(a);
                }
            }
        }
        out
    }

    #[test]
    fn the_cgnc_account_of_the_number_is_proposed_under_its_heading() {
        let accounts = group(&[ChartTemplate::CgncSimplified, ChartTemplate::HigherEducation]);
        let a = proposal(&accounts, "6126300000").unwrap();
        assert_eq!(a.code, "6126");
        assert_eq!(a.parent.as_deref(), Some("612"));
        assert_eq!(a.level, 3);
        assert_eq!(a.label_fr, "Achats de travaux, études et prestations de services");
        assert_eq!((a.nature.as_str(), a.family.as_str()), ("CHARGE", "PURCHASES"));
        assert_eq!(a.cgnc_ref.as_deref(), Some("6126"));
        assert!(a.sort > accounts.iter().map(|x| x.sort).max().unwrap());

        let a = proposal(&accounts, "6137010000").unwrap();
        assert_eq!((a.code.as_str(), a.parent.as_deref()), ("6137", Some("613")));
    }

    #[test]
    fn a_missing_heading_is_proposed_first() {
        let accounts = group(&[ChartTemplate::CgncSimplified]);
        // 638 is not in the simplified chart: it comes before 6385.
        let a = proposal(&accounts, "63850000").unwrap();
        assert_eq!(
            (a.code.as_str(), a.parent.as_deref(), a.level),
            ("638", Some("63"), 2)
        );
        // Without any heading of the class, the class heading itself.
        let a = proposal(&[], "71240000").unwrap();
        assert_eq!((a.code.as_str(), a.parent, a.level), ("71", None, 1));
    }

    #[test]
    fn nothing_is_proposed_outside_classes_6_and_7_or_for_a_heading() {
        let accounts = group(&[ChartTemplate::CgncSimplified]);
        assert_eq!(proposal(&accounts, "44110000"), None);
        assert_eq!(proposal(&accounts, "ABC"), None);
        assert_eq!(proposal(&accounts, "6"), None);
        // 612 is a heading of the chart and 612 has no CGNC account deeper
        // than itself for this number.
        assert_eq!(proposal(&accounts, "6120000"), None);
    }
}

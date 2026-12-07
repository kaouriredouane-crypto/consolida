//! Layout detection (PRD §4.3 steps 2 to 4): header row, data zone,
//! orientation and the likely content of each column. Everything can be
//! corrected by the user afterwards.

use super::number::parse_amount;
use super::period::{parse_label, Label};
use super::text::{fold, words};
use super::{ColumnSpec, Field, Orientation, SheetAnalysis};

const HEADER_SCAN: usize = 40;
const SAMPLE: usize = 200;

fn cell(grid: &[Vec<String>], row: usize, col: usize) -> &str {
    grid.get(row).and_then(|r| r.get(col)).map_or("", |s| s.trim())
}

fn is_number(s: &str) -> bool {
    matches!(parse_amount(s), Ok(Some(_)))
}

/// Header keyword → field, checked in this order.
fn keyword_field(header: &str) -> Option<Field> {
    let w = words(header);
    let has = |set: &[&str]| w.iter().any(|x| set.contains(&x.as_str()));
    let first = w.first().map(String::as_str).unwrap_or("");
    if matches!(
        first,
        "total" | "cumul" | "ecart" | "variance" | "var" | "evolution"
    ) {
        return Some(Field::Ignore);
    }
    // « Débit », « Solde débiteur », « Mouvements crédit »: trial balance.
    if has(&["debit", "debiteur", "debiteurs"]) {
        return Some(Field::Debit);
    }
    if has(&["credit", "crediteur", "crediteurs"]) {
        return Some(Field::Credit);
    }
    let table: [(&[&str], Field); 8] = [
        (
            &["entite", "entity", "societe", "filiale", "company"],
            Field::Entity,
        ),
        (
            &["bu", "centre", "center", "departement", "service", "unite"],
            Field::Bu,
        ),
        (&["partenaire", "partner", "intragroupe", "ic"], Field::Partner),
        (&["version", "scenario"], Field::Version),
        (&["mois", "periode", "period", "month", "date"], Field::Period),
        (
            &[
                "libelle",
                "intitule",
                "designation",
                "label",
                "description",
                "rubrique",
                "poste",
            ],
            Field::AccountLabel,
        ),
        (
            &["code", "compte", "cpte", "cpt", "account", "numero"],
            Field::AccountCode,
        ),
        (
            &[
                "montant", "amount", "valeur", "value", "solde", "realise", "budget",
            ],
            Field::Amount,
        ),
    ];
    table.iter().find(|(set, _)| has(set)).map(|(_, f)| *f)
}

/// « 6131 Loyers »: a header naming an account (months in rows).
fn names_account(header: &str) -> bool {
    header
        .split_whitespace()
        .next()
        .is_some_and(|t| t.len() >= 2 && t.chars().all(|c| c.is_ascii_digit()))
}

fn header_score(row: &[String]) -> Option<i64> {
    // A header names each column differently: a title merged over the
    // whole width (repeated in every cell) counts once.
    let mut cells: Vec<&str> = row.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    cells.sort_unstable();
    cells.dedup();
    if cells.len() < 2 {
        return None;
    }
    let mut score = 0i64;
    for c in cells {
        if parse_label(c).is_some() {
            score += 3;
        } else if is_number(c) {
            score -= 2;
        } else {
            score += 1;
            // Column names are short; a sentence quoting « budget » is a title.
            if c.split_whitespace().count() <= 4 && keyword_field(c).is_some() {
                score += 3;
            }
        }
    }
    Some(score)
}

/// Detects the layout of a sheet given as rows of cell texts.
pub fn analyze(grid: &[Vec<String>]) -> SheetAnalysis {
    let rows = grid.len();
    let non_empty = |r: usize| grid[r].iter().any(|c| !c.trim().is_empty());
    let mut header = (0..rows).find(|&r| non_empty(r)).unwrap_or(0);
    let mut best = i64::MIN;
    for (r, row) in grid.iter().enumerate().take(HEADER_SCAN) {
        if let Some(s) = header_score(row) {
            if s > best {
                best = s;
                header = r;
            }
        }
    }
    let first = (header + 1..rows).find(|&r| non_empty(r)).unwrap_or(header + 1);
    let last = (first..rows).rev().find(|&r| non_empty(r)).unwrap_or(first);
    let width = grid
        .iter()
        .take(header + 1 + SAMPLE)
        .map(Vec::len)
        .max()
        .unwrap_or(0);

    let mut columns: Vec<ColumnSpec> = (0..width)
        .map(|j| {
            let h = cell(grid, header, j).to_owned();
            let sample: Vec<&str> = (first..=last.min(first + SAMPLE))
                .map(|r| cell(grid, r, j))
                .filter(|s| !s.is_empty())
                .collect();
            let share = |pred: &dyn Fn(&str) -> bool| {
                if sample.is_empty() {
                    0
                } else {
                    sample.iter().filter(|s| pred(s)).count() * 100 / sample.len()
                }
            };
            let periods = share(&|s| parse_label(s).is_some());
            let numbers = share(&|s| is_number(s));
            let digits = share(&|s| s.chars().all(|c| c.is_ascii_digit()) && s.len() >= 2);
            let (field, period) = if let Some(label) = parse_label(&h) {
                (Field::Amount, Some(label))
            } else if let Some(f) = keyword_field(&h) {
                (f, None)
            } else if sample.is_empty() {
                (Field::Ignore, None)
            } else if periods >= 60 {
                (Field::Period, None)
            } else if numbers >= 60 && names_account(&h) {
                (Field::AccountColumn, None)
            } else if digits >= 80 {
                (Field::AccountCode, None)
            } else if numbers >= 60 {
                (Field::Amount, None)
            } else {
                (Field::AccountLabel, None)
            };
            ColumnSpec {
                index: u32::try_from(j).unwrap_or(u32::MAX),
                header: h,
                field,
                period,
            }
        })
        .collect();

    // One account code and one label column at most: the leftmost wins.
    for field in [Field::AccountCode, Field::AccountLabel, Field::Period] {
        let mut seen = false;
        for c in &mut columns {
            if c.field == field {
                if seen {
                    c.field = Field::Ignore;
                }
                seen = true;
            }
        }
    }
    // A trial balance without a period column covers the fiscal year.
    if !columns.iter().any(|c| c.field == Field::Period) {
        for c in &mut columns {
            if matches!(c.field, Field::Debit | Field::Credit) && c.period.is_none() {
                c.period = Some(Label::Year);
            }
        }
    }
    let orientation = if columns.iter().any(|c| c.period.is_some()) {
        Orientation::MonthsInColumns
    } else if columns.iter().any(|c| c.field == Field::AccountColumn) {
        Orientation::MonthsInRows
    } else {
        Orientation::PeriodColumn
    };
    let n = |x: usize| u32::try_from(x + 1).unwrap_or(u32::MAX);
    SheetAnalysis {
        header_row: n(header),
        first_row: n(first),
        last_row: n(last),
        orientation,
        columns,
        rows: u32::try_from(rows).unwrap_or(u32::MAX),
    }
}

/// Folded header used to recognise a total row.
pub(super) fn is_total(text: &str) -> bool {
    let f = fold(text);
    f.starts_with("total")
        || f.starts_with("sous-total")
        || f.starts_with("sous total")
        || f.starts_with("s/total")
}

#[cfg(test)]
mod tests {
    use super::super::Label;
    use super::*;

    fn grid(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
            .collect()
    }

    fn fields(a: &SheetAnalysis) -> Vec<Field> {
        a.columns.iter().map(|c| c.field).collect()
    }

    #[test]
    fn shifted_header_and_months_in_columns() {
        let g = grid(&[
            &["Budget 2027 — Université Atlas", "", "", ""],
            &["", "", "", ""],
            &["Compte", "Libellé", "Janv", "Févr", "Total"],
            &["613100", "Loyers", "10 000", "10 000", "20 000"],
            &["617100", "Salaires", "(5 000)", "5 000,50", "0"],
            &["", "", "", ""],
        ]);
        let a = analyze(&g);
        assert_eq!((a.header_row, a.first_row, a.last_row), (3, 4, 5));
        assert_eq!(a.orientation, Orientation::MonthsInColumns);
        assert_eq!(
            fields(&a),
            [
                Field::AccountCode,
                Field::AccountLabel,
                Field::Amount,
                Field::Amount,
                Field::Ignore
            ]
        );
        assert_eq!(a.columns[3].period, Some(Label::Month { month: 2, year: None }));
    }

    #[test]
    fn a_title_merged_over_the_width_is_not_the_header() {
        let t = "Université Atlas — Budget 2027 (MAD)";
        let g = grid(&[
            &[t, t, t, t, t, t],
            &[],
            &["Code", "Libellé", "Janv", "Févr", "Mars", "Total"],
            &["711010", "Frais de scolarité", "10", "20", "30", "60"],
        ]);
        let a = analyze(&g);
        assert_eq!(a.header_row, 3);
        assert_eq!(a.first_row, 4);
    }

    #[test]
    fn months_in_rows() {
        let g = grid(&[
            &["Mois", "6131 Loyers", "6171 Salaires"],
            &["01/2027", "1 000", "2 000"],
            &["02/2027", "1 000", "2 000"],
        ]);
        let a = analyze(&g);
        assert_eq!(a.orientation, Orientation::MonthsInRows);
        assert_eq!(
            fields(&a),
            [Field::Period, Field::AccountColumn, Field::AccountColumn]
        );
    }

    #[test]
    fn period_column_without_keywords() {
        let g = grid(&[
            &["Entité", "BU", "N° compte", "Intitulé", "Mois", "Montant"],
            &["UA", "MED", "613100", "Loyers", "janv-27", "1 500,00"],
        ]);
        let a = analyze(&g);
        assert_eq!(a.orientation, Orientation::PeriodColumn);
        assert_eq!(
            fields(&a),
            [
                Field::Entity,
                Field::Bu,
                Field::AccountCode,
                Field::AccountLabel,
                Field::Period,
                Field::Amount
            ]
        );
    }

    #[test]
    fn total_rows_are_recognised() {
        assert!(is_total("TOTAL GÉNÉRAL"));
        assert!(is_total("Sous-total charges"));
        assert!(!is_total("Loyers"));
    }
}

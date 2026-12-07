//! Period labels of source files (PRD §4.3 step 3): month names and
//! abbreviations in French and English, numeric months (« 01/2027 »,
//! « 2027-01 », dates), quarters (« T1 », « Q1 »), half-years (« S1 ») and
//! the whole fiscal year. Labels without a year are placed within the
//! twelve months of the fiscal year being imported.

use serde::{Deserialize, Serialize};

use super::text::words;

/// A period read in a file, before being placed in the fiscal year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "PeriodLabel"))]
pub enum Label {
    /// Month of the year, with the year when the label has one.
    Month { month: u32, year: Option<i32> },
    /// Quarter (1–4) of the fiscal year.
    Quarter { n: u32 },
    /// Half-year (1–2) of the fiscal year.
    Half { n: u32 },
    /// Whole fiscal year (« Annuel », « Budget annuel »).
    Year,
}

const MONTHS: [(&str, u32); 30] = [
    ("janvier", 1),
    ("janv", 1),
    ("jan", 1),
    ("january", 1),
    ("fevrier", 2),
    ("fevr", 2),
    ("fev", 2),
    ("feb", 2),
    ("february", 2),
    ("mars", 3),
    ("mar", 3),
    ("march", 3),
    ("avril", 4),
    ("avr", 4),
    ("apr", 4),
    ("april", 4),
    ("mai", 5),
    ("may", 5),
    ("juin", 6),
    ("jun", 6),
    ("june", 6),
    ("juillet", 7),
    ("juil", 7),
    ("jul", 7),
    ("july", 7),
    ("aout", 8),
    ("aou", 8),
    ("aug", 8),
    ("august", 8),
    ("septembre", 9),
];
const MONTHS_END: [(&str, u32); 12] = [
    ("sept", 9),
    ("sep", 9),
    ("september", 9),
    ("octobre", 10),
    ("oct", 10),
    ("october", 10),
    ("novembre", 11),
    ("nov", 11),
    ("november", 11),
    ("decembre", 12),
    ("dec", 12),
    ("december", 12),
];

fn month_name(w: &str) -> Option<u32> {
    MONTHS
        .iter()
        .chain(MONTHS_END.iter())
        .find(|(name, _)| *name == w)
        .map(|(_, m)| *m)
}

fn year(w: &str) -> Option<i32> {
    let n: i32 = w.parse().ok()?;
    match w.len() {
        2 => Some(2000 + n),
        4 if (1990..=2100).contains(&n) => Some(n),
        _ => None,
    }
}

fn month_number(w: &str) -> Option<u32> {
    let n: u32 = w.parse().ok()?;
    (w.len() <= 2 && (1..=12).contains(&n)).then_some(n)
}

/// « t1 », « q2 », « s1 »: kind letter and number.
fn sub_period(w: &str) -> Option<Label> {
    let (head, n) = w.split_at(w.len().checked_sub(1)?);
    let n: u32 = n.parse().ok()?;
    match head {
        "t" | "q" | "trim" => (1..=4).contains(&n).then_some(Label::Quarter { n }),
        "s" | "h" | "sem" => (1..=2).contains(&n).then_some(Label::Half { n }),
        _ => None,
    }
}

/// Reads a period label; `None` when the text is not one.
pub fn parse_label(text: &str) -> Option<Label> {
    let w = words(text);
    let w: Vec<&str> = w.iter().map(String::as_str).collect();
    match w.as_slice() {
        [one] => {
            if let Some(month) = month_name(one) {
                return Some(Label::Month { month, year: None });
            }
            if matches!(*one, "annuel" | "annee" | "annual" | "fy") {
                return Some(Label::Year);
            }
            // « 202701 » (AAAAMM).
            if one.len() == 6 && one.chars().all(|c| c.is_ascii_digit()) {
                let (y, m) = one.split_at(4);
                return Some(Label::Month {
                    month: month_number(m)?,
                    year: Some(year(y)?),
                });
            }
            sub_period(one)
        }
        [a, b] => {
            if let (Some(month), Some(y)) = (month_name(a), year(b)) {
                return Some(Label::Month { month, year: Some(y) });
            }
            if let (Some(y), Some(month)) = (year(a), month_name(b)) {
                return Some(Label::Month { month, year: Some(y) });
            }
            if let (Some(month), true, Some(y)) = (month_number(a), b.len() == 4, year(b)) {
                return Some(Label::Month { month, year: Some(y) });
            }
            if let (true, Some(y), Some(month)) = (a.len() == 4, year(a), month_number(b)) {
                return Some(Label::Month { month, year: Some(y) });
            }
            if year(b).is_some() {
                if let Some(l @ (Label::Quarter { .. } | Label::Half { .. })) = sub_period(a) {
                    return Some(l);
                }
            }
            // « 2025-2026 », « 2025/26 »: a fiscal year over two calendar years.
            if let (true, Some(y1), Some(y2)) = (a.len() == 4, year(a), year(b)) {
                if y2 == y1 + 1 {
                    return Some(Label::Year);
                }
            }
            if matches!(*a, "budget" | "total" | "cumul") && matches!(*b, "annuel" | "annual") {
                return Some(Label::Year);
            }
            None
        }
        // Dates: « 2027-01-31 », « 31/01/2027 ».
        [a, b, c] => {
            if a.len() == 4 {
                Some(Label::Month {
                    month: month_number(b)?,
                    year: Some(year(a)?),
                })
            } else if c.len() == 4 {
                Some(Label::Month {
                    month: month_number(b)?,
                    year: Some(year(c)?),
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

/// `AAAA-MM` of the `index`-th month (0-based) of a fiscal year that
/// starts at `start` (`AAAA-MM`).
pub fn nth_month(start: &str, index: u32) -> Option<String> {
    let (y, m) = split(start)?;
    let total = u32::try_from(y).ok()? * 12 + (m - 1) + index;
    Some(format!("{:04}-{:02}", total / 12, total % 12 + 1))
}

pub fn split(period: &str) -> Option<(i32, u32)> {
    let (y, m) = period.split_once('-')?;
    let (y, m): (i32, u32) = (y.parse().ok()?, m.parse().ok()?);
    ((1990..=2100).contains(&y) && (1..=12).contains(&m) && period.len() == 7).then_some((y, m))
}

/// Months (`AAAA-MM`) covered by a label in the fiscal year starting at
/// `start`. A month without a year is the one of that name within the
/// fiscal year.
pub fn months(label: Label, start: &str) -> Option<Vec<String>> {
    let range = |first: u32, count: u32| (first..first + count).map(|i| nth_month(start, i)).collect();
    match label {
        Label::Month { month, year: Some(y) } => Some(vec![format!("{y:04}-{month:02}")]),
        Label::Month { month, year: None } => {
            let (_, m) = split(start)?;
            let offset = (month + 12 - m) % 12;
            Some(vec![nth_month(start, offset)?])
        }
        Label::Quarter { n } => range((n - 1) * 3, 3),
        Label::Half { n } => range((n - 1) * 6, 6),
        Label::Year => range(0, 12),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month(text: &str) -> Option<(u32, Option<i32>)> {
        match parse_label(text)? {
            Label::Month { month, year } => Some((month, year)),
            _ => None,
        }
    }

    #[test]
    fn french_and_english_month_names() {
        for (text, m) in [
            ("Janv", 1),
            ("janvier", 1),
            ("JAN", 1),
            ("January", 1),
            ("Févr.", 2),
            ("fev", 2),
            ("Mars", 3),
            ("avr.", 4),
            ("Mai", 5),
            ("juin", 6),
            ("Juil.", 7),
            ("Août", 8),
            ("sept.", 9),
            ("Oct", 10),
            ("nov.", 11),
            ("Déc.", 12),
            ("December", 12),
        ] {
            assert_eq!(month(text), Some((m, None)), "{text}");
        }
    }

    #[test]
    fn months_with_a_year() {
        for (text, m, y) in [
            ("01/2027", 1, 2027),
            ("1/2027", 1, 2027),
            ("2027-03", 3, 2027),
            ("janv-27", 1, 2027),
            ("Jan 2027", 1, 2027),
            ("févr. 2028", 2, 2028),
            ("2027-01-31", 1, 2027),
            ("31/12/2027", 12, 2027),
            ("202709", 9, 2027),
        ] {
            assert_eq!(month(text), Some((m, Some(y))), "{text}");
        }
    }

    #[test]
    fn quarters_halves_and_year() {
        assert_eq!(parse_label("T1"), Some(Label::Quarter { n: 1 }));
        assert_eq!(parse_label("Q4 2027"), Some(Label::Quarter { n: 4 }));
        assert_eq!(parse_label("S2"), Some(Label::Half { n: 2 }));
        assert_eq!(parse_label("Annuel"), Some(Label::Year));
        assert_eq!(parse_label("Budget annuel"), Some(Label::Year));
        // A fiscal year over two calendar years.
        assert_eq!(parse_label("2025-2026"), Some(Label::Year));
        assert_eq!(parse_label("2025/26"), Some(Label::Year));
        for text in [
            "Total",
            "Libellé",
            "6131",
            "T5",
            "13/2027",
            "Code poste",
            "",
            "2025-2027",
        ] {
            assert_eq!(parse_label(text), None, "{text}");
        }
    }

    #[test]
    fn labels_are_placed_in_the_fiscal_year() {
        let jan = Label::Month { month: 1, year: None };
        assert_eq!(months(jan, "2027-01"), Some(vec!["2027-01".to_owned()]));
        // September start: January belongs to the next calendar year.
        assert_eq!(months(jan, "2026-09"), Some(vec!["2027-01".to_owned()]));
        let q1 = months(Label::Quarter { n: 1 }, "2026-09");
        assert_eq!(
            q1,
            Some(vec!["2026-09".into(), "2026-10".into(), "2026-11".into()])
        );
        let year = months(Label::Year, "2026-09").unwrap_or_default();
        assert_eq!((year.len(), year[11].as_str()), (12, "2027-08"));
    }
}

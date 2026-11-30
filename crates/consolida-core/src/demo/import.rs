//! Sample import session shown by the import wizard mock-up (steps 3 to 6).
//! A fictitious budget file of the clinic; the real wizard arrives in
//! phase 2.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Orientation {
    MonthsInColumns,
    MonthsInRows,
    PeriodColumn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TargetField {
    AccountCode,
    AccountLabel,
    Amount,
    Bu,
    PartnerEntity,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum MappingStatus {
    Remembered,
    Suggested,
    Unmapped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ColumnMapping {
    pub source: String,
    pub field: TargetField,
    /// Detected period for amount columns (`AAAA-MM`).
    pub period: Option<String>,
    pub confidence_bps: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AccountMapping {
    pub source_code: String,
    pub source_label: String,
    pub status: MappingStatus,
    /// Suggested group accounts, best first, with a similarity score.
    pub suggestions: Vec<Suggestion>,
    pub rows: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Suggestion {
    pub account_code: String,
    pub score_bps: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportSample {
    pub file_name: String,
    pub sheet: String,
    pub sheets: Vec<String>,
    pub file_sha256_short: String,
    pub header_row: u32,
    pub first_data_row: u32,
    pub last_data_row: u32,
    pub orientation: Orientation,
    /// Raw preview of the sheet (rows of cells, as text).
    pub preview: Vec<Vec<String>>,
    pub columns: Vec<ColumnMapping>,
    pub accounts: Vec<AccountMapping>,
    pub entity_code: String,
    pub version_code: String,
    pub fiscal_year: String,
}

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|c| (*c).to_owned()).collect()
}

fn suggestions(items: &[(&str, i32)]) -> Vec<Suggestion> {
    items
        .iter()
        .map(|(code, score)| Suggestion {
            account_code: (*code).to_owned(),
            score_bps: *score,
        })
        .collect()
}

pub fn sample() -> ImportSample {
    let months = [
        "Janv", "Févr", "Mars", "Avr", "Mai", "Juin", "Juil", "Août", "Sept", "Oct", "Nov", "Déc",
    ];
    let mut columns = vec![
        ColumnMapping {
            source: "Compte".into(),
            field: TargetField::AccountCode,
            period: None,
            confidence_bps: 9_800,
        },
        ColumnMapping {
            source: "Libellé".into(),
            field: TargetField::AccountLabel,
            period: None,
            confidence_bps: 9_600,
        },
        ColumnMapping {
            source: "Service".into(),
            field: TargetField::Bu,
            period: None,
            confidence_bps: 8_700,
        },
    ];
    columns.extend(months.iter().enumerate().map(|(i, m)| ColumnMapping {
        source: (*m).to_owned(),
        field: TargetField::Amount,
        period: Some(format!("2027-{:02}", i + 1)),
        confidence_bps: 9_900,
    }));
    columns.push(ColumnMapping {
        source: "Total".into(),
        field: TargetField::Ignore,
        period: None,
        confidence_bps: 9_500,
    });

    ImportSample {
        file_name: "Budget_2027_Clinique_Anfa_v3.xlsx".into(),
        sheet: "Budget 2027".into(),
        sheets: vec!["Notes".into(), "Budget 2027".into(), "Hypothèses".into()],
        file_sha256_short: "9f3c…a41e".into(),
        header_row: 4,
        first_data_row: 5,
        last_data_row: 86,
        orientation: Orientation::MonthsInColumns,
        preview: vec![
            row(&["Clinique Atlas Anfa — Budget 2027", "", "", "", "", ""]),
            row(&["Version : V3 du 14/11/2026", "", "", "", "", ""]),
            row(&["", "", "", "", "", ""]),
            row(&["Compte", "Libellé", "Service", "Janv", "Févr", "Mars"]),
            row(&[
                "71211",
                "Forfaits hospitalisation",
                "HOSP",
                "5 312 400,00",
                "5 287 950,00",
                "5 498 120,00",
            ]),
            row(&[
                "71225",
                "Consultations externes",
                "CONS",
                "1 702 300,00",
                "1 688 400,00",
                "1 751 900,00",
            ]),
            row(&[
                "61251",
                "Produits pharmaceutiques",
                "HOSP",
                "(1 104 600,00)",
                "(1 098 200,00)",
                "(1 142 800,00)",
            ]),
            row(&[
                "61721",
                "Salaires infirmiers",
                "HOSP",
                "1 874 000 DH",
                "1 874 000 DH",
                "1 874 000 DH",
            ]),
            row(&[
                "61372",
                "Management fees groupe",
                "HOSP",
                "300 000,00",
                "300 000,00",
                "300 000,00",
            ]),
            row(&[
                "61455",
                "Frais de blanchisserie",
                "HOSP",
                "86 400,00",
                "86 400,00",
                "91 200,00",
            ]),
        ],
        columns,
        accounts: vec![
            AccountMapping {
                source_code: "71211".into(),
                source_label: "Forfaits hospitalisation".into(),
                status: MappingStatus::Remembered,
                suggestions: suggestions(&[("7121", 10_000)]),
                rows: 6,
            },
            AccountMapping {
                source_code: "71225".into(),
                source_label: "Consultations externes".into(),
                status: MappingStatus::Remembered,
                suggestions: suggestions(&[("7122", 10_000)]),
                rows: 4,
            },
            AccountMapping {
                source_code: "61251".into(),
                source_label: "Produits pharmaceutiques".into(),
                status: MappingStatus::Suggested,
                suggestions: suggestions(&[("6121", 9_200), ("6125", 6_100)]),
                rows: 9,
            },
            AccountMapping {
                source_code: "61721".into(),
                source_label: "Salaires infirmiers".into(),
                status: MappingStatus::Suggested,
                suggestions: suggestions(&[("6172", 8_800), ("6174", 5_400)]),
                rows: 7,
            },
            AccountMapping {
                source_code: "61372".into(),
                source_label: "Management fees groupe".into(),
                status: MappingStatus::Suggested,
                suggestions: suggestions(&[("6137", 7_900), ("6136", 4_200)]),
                rows: 1,
            },
            AccountMapping {
                source_code: "61455".into(),
                source_label: "Frais de blanchisserie".into(),
                status: MappingStatus::Unmapped,
                suggestions: suggestions(&[("6142", 4_600), ("6131", 2_300)]),
                rows: 2,
            },
        ],
        entity_code: "CC".into(),
        version_code: "BUDGET_INITIAL_2027".into(),
        fiscal_year: "2027".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_is_coherent() {
        let s = sample();
        assert_eq!(
            s.columns
                .iter()
                .filter(|c| c.field == TargetField::Amount)
                .count(),
            12
        );
        assert!(s.accounts.iter().any(|a| a.status == MappingStatus::Unmapped));
        for a in &s.accounts {
            assert!(a.suggestions.windows(2).all(|w| w[0].score_bps >= w[1].score_bps));
        }
        assert_eq!(s.preview[(s.header_row - 1) as usize][0], "Compte");
    }
}

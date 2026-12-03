//! Import profiles (EX-I11): the settings of steps 2 to 5 saved under a
//! name, and proposed again when a file with the same header comes in.

use serde::{Deserialize, Serialize};

use super::text::fold;
use super::{ImportConfig, SheetAnalysis};

/// Longest profile name, in characters.
pub const MAX_NAME: usize = 60;
/// Most profiles kept in a project.
pub const MAX_PROFILES: usize = 200;

/// A header cell that identifies the file's layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProfileHeader {
    /// 0-based column index.
    pub index: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportProfile {
    pub name: String,
    /// Header cells of the file the profile was made from.
    pub headers: Vec<ProfileHeader>,
    pub config: ImportConfig,
    pub created_at: String,
    pub created_by: String,
}

/// Non-empty cells of the header row (folded: case and accents ignored).
pub fn signature(grid: &[Vec<String>], header_row: u32) -> Vec<ProfileHeader> {
    let Some(row) = header_row.checked_sub(1).and_then(|r| grid.get(r as usize)) else {
        return Vec::new();
    };
    row.iter()
        .enumerate()
        .filter(|(_, c)| !c.trim().is_empty())
        .map(|(i, c)| ProfileHeader {
            index: u32::try_from(i).unwrap_or(u32::MAX),
            text: fold(c.trim()),
        })
        .collect()
}

/// The sheet has the same header cells, at the same places, as the
/// profile's file (at least two of them).
pub fn matches(profile: &ImportProfile, grid: &[Vec<String>]) -> bool {
    profile.headers.len() >= 2 && signature(grid, profile.config.header_row) == profile.headers
}

/// First profile matching the sheet.
pub fn find<'a>(profiles: &'a [ImportProfile], grid: &[Vec<String>]) -> Option<&'a ImportProfile> {
    profiles.iter().find(|p| matches(p, grid))
}

/// The profile's settings for this sheet: same header, columns and
/// context; the data run to the last row detected in this file.
pub fn apply(profile: &ImportProfile, analysis: &SheetAnalysis) -> ImportConfig {
    let mut config = profile.config.clone();
    config.last_row = analysis.last_row.max(config.first_row).min(analysis.rows.max(1));
    config
}

/// Checks a name and the configuration before saving.
pub fn validate(profile: &ImportProfile) -> Result<(), &'static str> {
    let name = profile.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err("validation.name");
    }
    if profile.headers.len() < 2 {
        return Err("import.profiles.noHeader");
    }
    let c = &profile.config;
    if c.header_row == 0 || c.first_row <= c.header_row || c.columns.is_empty() || c.columns.len() > 1_000 {
        return Err("import.config.zone");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::analyze;

    fn grid(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
            .collect()
    }

    fn profile(g: &[Vec<String>]) -> ImportProfile {
        let a = analyze(g);
        ImportProfile {
            name: "Budget UA".into(),
            headers: signature(g, a.header_row),
            config: ImportConfig {
                target: Default::default(),
                header_row: a.header_row,
                first_row: a.first_row,
                last_row: a.last_row,
                columns: a.columns,
                start_period: "2026-07".into(),
                entity: Some("UA".into()),
                bu: None,
                version: Some("B2027".into()),
            },
            created_at: String::new(),
            created_by: String::new(),
        }
    }

    #[test]
    fn a_file_with_the_same_header_is_recognised_whatever_its_length() {
        let first = grid(&[
            &["Budget", "", ""],
            &["Compte", "Libellé", "Juil"],
            &["6131", "Loyers", "10"],
        ]);
        let p = profile(&first);
        assert!(validate(&p).is_ok());
        let next = grid(&[
            &["Budget 2028", "", ""],
            &["COMPTE", "Libelle", "juil"],
            &["6131", "Loyers", "12"],
            &["6171", "Salaires", "8"],
        ]);
        assert!(matches(&p, &next));
        let cfg = apply(&p, &analyze(&next));
        assert_eq!(cfg.last_row, 4);
        assert_eq!(cfg.entity.as_deref(), Some("UA"));
        let other = grid(&[
            &["Budget", "", ""],
            &["Code", "Nom", "Juil"],
            &["6131", "Loyers", "1"],
        ]);
        assert!(!matches(&p, &other));
        assert!(find(std::slice::from_ref(&p), &other).is_none());
    }

    #[test]
    fn a_profile_needs_a_name_and_a_header() {
        let g = grid(&[&["Compte", "Juil"], &["6131", "1"]]);
        let mut p = profile(&g);
        p.name = "  ".into();
        assert_eq!(validate(&p), Err("validation.name"));
        p.name = "x".into();
        p.headers.truncate(1);
        assert_eq!(validate(&p), Err("import.profiles.noHeader"));
    }
}

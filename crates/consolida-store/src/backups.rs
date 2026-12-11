//! Backups (PRD §13.2, ARCHITECTURE §7): encrypted copies of the project
//! in `<folder>/<project>/auto/` (rotated) and `<folder>/<project>/manuel/`
//! (never deleted). File names carry the UTC timestamp.

use std::fs;
use std::path::{Path, PathBuf};

use consolida_core::backup::{to_delete, Stamp};
use serde::{Deserialize, Serialize};

use crate::{SqlRepository, StoreFailure};

pub const EXTENSION: &str = ".cbh.bak";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupFile {
    /// Relative path inside the project's backup folder (`auto/…`).
    pub id: String,
    /// Name given by the user (manual backups).
    pub name: String,
    /// Unix time, seconds (UTC).
    pub created_at: i64,
    pub manual: bool,
    pub size: u64,
}

fn io(e: impl std::fmt::Display) -> StoreFailure {
    StoreFailure::Io(e.to_string())
}

/// Folder of a project's backups (file stem, sanitised).
pub fn project_dir(root: &Path, project_file: &Path) -> PathBuf {
    let stem = project_file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "projet".into());
    root.join(sanitize(&stem))
}

fn sanitize(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned
        .trim()
        .trim_matches('.')
        .chars()
        .take(60)
        .collect::<String>();
    if trimmed.is_empty() {
        "sauvegarde".into()
    } else {
        trimmed
    }
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `20270101-093000` from Unix seconds.
pub fn stamp(now_s: i64) -> String {
    let iso = consolida_core::project::time::iso8601(now_s * 1_000);
    format!(
        "{}{}{}-{}{}{}",
        &iso[0..4],
        &iso[5..7],
        &iso[8..10],
        &iso[11..13],
        &iso[14..16],
        &iso[17..19]
    )
}

fn parse_stamp(name: &str) -> Option<i64> {
    let digits: Vec<i64> = name
        .get(0..15)?
        .split('-')
        .flat_map(|p| p.parse::<i64>())
        .collect();
    let (date, time) = (*digits.first()?, *digits.get(1)?);
    let (y, mo, d) = (date / 10_000, date / 100 % 100, date % 100);
    let (h, mi, s) = (time / 10_000, time / 100 % 100, time % 100);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 59 {
        return None;
    }
    Some(days_from_civil(y, mo, d) * 86_400 + h * 3_600 + mi * 60 + s)
}

/// Lists the backups of a project, newest first.
pub fn list(dir: &Path) -> Vec<BackupFile> {
    let mut out = Vec::new();
    for (sub, manual) in [("auto", false), ("manuel", true)] {
        let Ok(entries) = fs::read_dir(dir.join(sub)) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let Some(base) = file_name.strip_suffix(EXTENSION) else {
                continue;
            };
            let Some(created_at) = parse_stamp(base) else {
                continue;
            };
            let name = base
                .get(15..)
                .map(|r| r.trim_start_matches(" - ").trim().to_owned())
                .unwrap_or_default();
            out.push(BackupFile {
                id: format!("{sub}/{file_name}"),
                name,
                created_at,
                manual,
                size: entry.metadata().map(|m| m.len()).unwrap_or(0),
            });
        }
    }
    out.sort_by_key(|b| std::cmp::Reverse(b.created_at));
    out
}

/// Date (seconds) of the most recent backup, automatic or named.
pub fn last_backup_at(dir: &Path) -> Option<i64> {
    list(dir).first().map(|b| b.created_at)
}

/// Resolves a backup id safely (no path traversal).
pub fn resolve(dir: &Path, id: &str) -> Option<PathBuf> {
    let (sub, file) = id.split_once('/')?;
    let valid = matches!(sub, "auto" | "manuel")
        && file.ends_with(EXTENSION)
        && !file.contains(['/', '\\'])
        && !file.starts_with('.');
    valid.then(|| dir.join(sub).join(file)).filter(|p| p.is_file())
}

/// Path of a manual backup named `name` (the folder is created).
pub fn manual_path(dir: &Path, now_s: i64, name: &str) -> Result<PathBuf, StoreFailure> {
    let folder = dir.join("manuel");
    fs::create_dir_all(&folder).map_err(io)?;
    Ok(folder.join(format!("{} - {}{EXTENSION}", stamp(now_s), sanitize(name))))
}

/// Writes a backup (manual when `name` is given), then rotates the
/// automatic ones (EX-B02).
pub fn create(
    repo: &SqlRepository,
    dir: &Path,
    now_s: i64,
    name: Option<&str>,
) -> Result<BackupFile, StoreFailure> {
    let (sub, file) = match name {
        Some(n) => ("manuel", format!("{} - {}{EXTENSION}", stamp(now_s), sanitize(n))),
        None => ("auto", format!("{}{EXTENSION}", stamp(now_s))),
    };
    let folder = dir.join(sub);
    fs::create_dir_all(&folder).map_err(io)?;
    let target = folder.join(&file);
    repo.backup_to(&target)?;
    if name.is_none() {
        rotate(dir, now_s);
    }
    list(dir)
        .into_iter()
        .find(|b| b.id == format!("{sub}/{file}"))
        .ok_or(StoreFailure::Io("backup not found".into()))
}

/// Deletes the automatic backups that the rotation no longer keeps.
pub fn rotate(dir: &Path, now_s: i64) -> usize {
    let autos: Vec<BackupFile> = list(dir).into_iter().filter(|b| !b.manual).collect();
    let stamps: Vec<Stamp> = autos
        .iter()
        .map(|b| Stamp {
            created_at: b.created_at,
            manual: false,
        })
        .collect();
    let mut deleted = 0;
    for i in to_delete(&stamps, now_s) {
        if let Some(path) = autos.get(i).and_then(|b| resolve(dir, &b.id)) {
            if fs::remove_file(path).is_ok() {
                deleted += 1;
            }
        }
    }
    deleted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps_round_trip() {
        let t = 1_798_765_323; // 2027-01-01T01:02:03Z
        assert_eq!(stamp(t), "20270101-010203");
        assert_eq!(parse_stamp("20270101-010203"), Some(t));
        assert_eq!(parse_stamp("20271301-010203"), None);
    }

    #[test]
    fn ids_cannot_escape_the_folder() {
        let dir = std::env::temp_dir();
        assert!(resolve(&dir, "../etc/passwd").is_none());
        assert!(resolve(&dir, "auto/../../x.cbh.bak").is_none());
        assert!(resolve(&dir, "other/x.cbh.bak").is_none());
    }

    #[test]
    fn names_are_sanitised() {
        assert_eq!(sanitize("Avant COMEX / juin"), "Avant COMEX _ juin");
        assert_eq!(sanitize("../.."), "_");
        assert_eq!(sanitize("   "), "sauvegarde");
    }
}

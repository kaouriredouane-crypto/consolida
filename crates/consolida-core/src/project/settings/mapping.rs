//! Mapping engine (EX-P12, EX-P13): applies the prioritised rules of an
//! entity to source lines (code and label) and reports unmapped lines.

use regex_lite::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

use super::MappingRule;

/// A compiled rule. Regular expressions run in linear time (crate
/// `regex-lite`), with a size limit: a rule cannot freeze the application.
/// Case-insensitivity covers ASCII letters only.
pub enum Matcher {
    Exact(String),
    Prefix(String),
    Range(String, String),
    Regex(Regex),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidPattern;

pub fn compile(rule: &MappingRule) -> Result<Matcher, InvalidPattern> {
    let pattern = rule.pattern.trim();
    if pattern.is_empty() || pattern.chars().count() > 200 || pattern.chars().any(char::is_control) {
        return Err(InvalidPattern);
    }
    match rule.match_type.as_str() {
        "EXACT" => Ok(Matcher::Exact(pattern.to_lowercase())),
        "PREFIX" => {
            let prefix = pattern.strip_suffix('*').unwrap_or(pattern);
            if prefix.is_empty() || prefix.contains('*') {
                return Err(InvalidPattern);
            }
            Ok(Matcher::Prefix(prefix.to_lowercase()))
        }
        "RANGE" => {
            let (low, high) = pattern.split_once('-').ok_or(InvalidPattern)?;
            let (low, high) = (low.trim(), high.trim());
            if low.is_empty() || high.is_empty() || low.len() != high.len() || low > high {
                return Err(InvalidPattern);
            }
            Ok(Matcher::Range(low.to_owned(), high.to_owned()))
        }
        "REGEX" => RegexBuilder::new(pattern)
            .case_insensitive(true)
            .size_limit(1 << 16)
            .build()
            .map(Matcher::Regex)
            .map_err(|_| InvalidPattern),
        _ => Err(InvalidPattern),
    }
}

impl Matcher {
    pub fn matches(&self, value: &str) -> bool {
        let value = value.trim();
        match self {
            Matcher::Exact(p) => value.to_lowercase() == *p,
            Matcher::Prefix(p) => value.to_lowercase().starts_with(p.as_str()),
            // Account ranges compare codes of the same length (« 6111-6119 »).
            Matcher::Range(low, high) => {
                value.len() == low.len() && value >= low.as_str() && value <= high.as_str()
            }
            Matcher::Regex(r) => r.is_match(value),
        }
    }
}

/// A line of a source file, as the mapping sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SourceLine {
    pub code: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MappedLine {
    pub code: String,
    pub label: String,
    /// Group account, `None` when no rule matches.
    pub account: Option<String>,
    /// Rule that matched.
    pub rule: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MappingPreview {
    pub lines: Vec<MappedLine>,
    pub mapped: u32,
    pub unmapped: u32,
}

/// Applies the rules of `entity`, by priority (then id), to the lines.
pub fn preview(rules: &[MappingRule], entity: &str, lines: &[SourceLine]) -> MappingPreview {
    let mut own: Vec<&MappingRule> = rules.iter().filter(|r| r.entity == entity).collect();
    own.sort_by(|a, b| (a.priority, &a.id).cmp(&(b.priority, &b.id)));
    let compiled: Vec<(&MappingRule, Matcher)> = own
        .into_iter()
        .filter_map(|r| compile(r).ok().map(|m| (r, m)))
        .collect();
    let mut mapped = 0;
    let out: Vec<MappedLine> = lines
        .iter()
        .map(|line| {
            let hit = compiled.iter().find(|(r, m)| {
                let value = if r.match_on == "LABEL" {
                    &line.label
                } else {
                    &line.code
                };
                m.matches(value)
            });
            if hit.is_some() {
                mapped += 1;
            }
            MappedLine {
                code: line.code.clone(),
                label: line.label.clone(),
                account: hit.map(|(r, _)| r.account.clone()),
                rule: hit.map(|(r, _)| r.id.clone()),
            }
        })
        .collect();
    let total = u32::try_from(out.len()).unwrap_or(u32::MAX);
    MappingPreview {
        mapped,
        unmapped: total - mapped,
        lines: out,
    }
}

/// Parses pasted test lines « code;label » (or tab-separated).
pub fn parse_lines(text: &str) -> Vec<SourceLine> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(2_000)
        .map(|l| {
            let (code, label) = l
                .split_once(';')
                .or_else(|| l.split_once('\t'))
                .unwrap_or((l, ""));
            SourceLine {
                code: code.trim().chars().take(60).collect(),
                label: label.trim().chars().take(200).collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(id: &str, priority: u32, kind: &str, on: &str, pattern: &str, account: &str) -> MappingRule {
        MappingRule {
            id: id.into(),
            entity: "UA".into(),
            priority,
            match_type: kind.into(),
            match_on: on.into(),
            pattern: pattern.into(),
            account: account.into(),
        }
    }

    fn line(code: &str, label: &str) -> SourceLine {
        SourceLine {
            code: code.into(),
            label: label.into(),
        }
    }

    #[test]
    fn each_rule_type_matches() {
        let r = rule("r", 1, "PREFIX", "CODE", "6134*", "X");
        assert!(compile(&r).is_ok_and(|m| m.matches("613410")));
        let r = rule("r", 1, "RANGE", "CODE", "6111-6119", "X");
        let m = compile(&r).ok();
        assert!(m.as_ref().is_some_and(|m| m.matches("6115")));
        assert!(m.as_ref().is_some_and(|m| !m.matches("6120")));
        assert!(m.as_ref().is_some_and(|m| !m.matches("61150")));
        let r = rule("r", 1, "REGEX", "LABEL", "^loyer", "X");
        assert!(compile(&r).is_ok_and(|m| m.matches("Loyers du siège")));
        let r = rule("r", 1, "EXACT", "CODE", "7111", "X");
        assert!(compile(&r).is_ok_and(|m| m.matches(" 7111 ") && !m.matches("71110")));
    }

    #[test]
    fn invalid_patterns_are_rejected() {
        for (kind, pattern) in [
            ("RANGE", "6119-6111"),
            ("RANGE", "61-6119"),
            ("PREFIX", "*"),
            ("REGEX", "(unclosed"),
            ("EXACT", ""),
        ] {
            assert!(
                compile(&rule("r", 1, kind, "CODE", pattern, "X")).is_err(),
                "{kind} {pattern}"
            );
        }
    }

    #[test]
    fn rules_apply_by_priority_and_report_unmapped_lines() {
        let rules = vec![
            rule("broad", 20, "PREFIX", "CODE", "61", "6131"),
            rule("narrow", 10, "PREFIX", "CODE", "6171", "6171"),
            rule("other-entity", 1, "PREFIX", "CODE", "6", "9999"),
        ];
        let rules: Vec<MappingRule> = rules
            .into_iter()
            .map(|r| {
                if r.id == "other-entity" {
                    MappingRule {
                        entity: "CC".into(),
                        ..r
                    }
                } else {
                    r
                }
            })
            .collect();
        let p = preview(
            &rules,
            "UA",
            &[
                line("617100", "Salaires"),
                line("613100", "Loyers"),
                line("711000", "Scolarité"),
            ],
        );
        assert_eq!(p.lines[0].account.as_deref(), Some("6171"));
        assert_eq!(p.lines[1].rule.as_deref(), Some("broad"));
        assert_eq!(p.lines[2].account, None);
        assert_eq!((p.mapped, p.unmapped), (2, 1));
    }

    #[test]
    fn parses_pasted_lines() {
        let lines = parse_lines("6131;Loyers\n\n7111\tScolarité\n6142");
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].label, "Scolarité");
        assert_eq!(lines[2].label, "");
    }
}

//! Password policy (PRD EX-F03): at least 12 characters, with a strength
//! gauge shown while typing.

use serde::{Deserialize, Serialize};

pub const MIN_LENGTH: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PasswordStrength {
    /// 0 (very weak) to 4 (very strong).
    pub score: u8,
    pub acceptable: bool,
    /// i18n keys of the advice to display.
    pub hints: Vec<String>,
}

const COMMON: [&str; 12] = [
    "password",
    "motdepasse",
    "azerty",
    "qwerty",
    "123456",
    "consolida",
    "admin",
    "maroc",
    "bonjour",
    "soleil",
    "000000",
    "111111",
];

pub fn strength(password: &str) -> PasswordStrength {
    let length = password.chars().count();
    let lower = password.chars().any(|c| c.is_lowercase());
    let upper = password.chars().any(|c| c.is_uppercase());
    let digit = password.chars().any(|c| c.is_ascii_digit());
    let symbol = password.chars().any(|c| !c.is_alphanumeric());
    let classes = [lower, upper, digit, symbol].iter().filter(|x| **x).count();
    let lowered = password.to_lowercase();
    let common = COMMON.iter().any(|w| lowered.contains(w));
    let distinct = {
        let mut chars: Vec<char> = password.chars().collect();
        chars.sort_unstable();
        chars.dedup();
        chars.len()
    };

    let mut hints = Vec::new();
    if length < MIN_LENGTH {
        hints.push("password.hint.length".to_owned());
    }
    if classes < 3 {
        hints.push("password.hint.classes".to_owned());
    }
    if common {
        hints.push("password.hint.common".to_owned());
    }
    if distinct < 6 {
        hints.push("password.hint.repeated".to_owned());
    }

    let mut score: i32 = match length {
        0..=7 => 0,
        8..=11 => 1,
        12..=15 => 2,
        16..=19 => 3,
        _ => 4,
    };
    if classes >= 3 {
        score += 1;
    }
    if classes <= 1 {
        score -= 1;
    }
    if common || distinct < 6 {
        score -= 2;
    }
    let score = score.clamp(0, 4) as u8;
    let acceptable = length >= MIN_LENGTH && score >= 2 && !common;
    PasswordStrength {
        score,
        acceptable,
        hints,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_short_or_common_passwords() {
        assert!(!strength("Court1!").acceptable);
        assert!(!strength("azertyazerty1234").acceptable);
        assert!(!strength("aaaaaaaaaaaaaaaa").acceptable);
        assert!(strength("aaaaaaaaaaaaaaaa")
            .hints
            .contains(&"password.hint.repeated".to_owned()));
    }

    #[test]
    fn accepts_long_varied_passwords() {
        let s = strength("Budget-Atlas-2027!");
        assert!(s.acceptable);
        assert!(s.score >= 3);
        assert!(strength("une phrase de passe assez longue").acceptable);
    }
}

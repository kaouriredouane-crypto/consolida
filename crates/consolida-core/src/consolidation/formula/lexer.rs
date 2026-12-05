use rust_decimal::Decimal;
use std::str::FromStr;

use super::{FormulaError, MAX_FORMULA_LEN};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Tok {
    Num(Decimal),
    Str(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Comma,
}

/// Tokens with their position (characters from the start).
pub(super) fn lex(src: &str) -> Result<Vec<(Tok, usize)>, FormulaError> {
    if src.chars().count() > MAX_FORMULA_LEN {
        return Err(FormulaError::new("tooLong", MAX_FORMULA_LEN.to_string(), 0));
    }
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        let start = i;
        let simple = match c {
            '+' => Some(Tok::Plus),
            '-' | '−' => Some(Tok::Minus),
            '*' | '×' => Some(Tok::Star),
            '/' | '÷' => Some(Tok::Slash),
            '(' => Some(Tok::LParen),
            ')' => Some(Tok::RParen),
            ',' | ';' => Some(Tok::Comma),
            _ => None,
        };
        if let Some(t) = simple {
            out.push((t, start));
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '"' || c == '\'' || c == '«' || c == '“' {
            let close = match c {
                '«' => '»',
                '“' => '”',
                q => q,
            };
            let end = chars[i + 1..]
                .iter()
                .position(|&x| x == close)
                .ok_or_else(|| FormulaError::new("unclosedText", "", start))?;
            let text: String = chars[i + 1..i + 1 + end].iter().collect();
            out.push((Tok::Str(text.trim().to_owned()), start));
            i += end + 2;
        } else if c.is_ascii_digit() {
            // The decimal separator is the point: the comma separates
            // arguments (`SAFE_DIV(1, 5)`).
            let mut s = String::new();
            while let Some(&d) = chars.get(i) {
                let decimal_sep =
                    d == '.' && !s.contains('.') && chars.get(i + 1).is_some_and(char::is_ascii_digit);
                if d.is_ascii_digit() {
                    s.push(d);
                } else if decimal_sep {
                    s.push('.');
                } else {
                    break;
                }
                i += 1;
            }
            let n = Decimal::from_str(&s).map_err(|_| FormulaError::new("badNumber", s.clone(), start))?;
            out.push((Tok::Num(n), start));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let mut s = String::new();
            while let Some(&d) = chars.get(i) {
                if d.is_ascii_alphanumeric() || d == '_' {
                    s.push(d.to_ascii_uppercase());
                    i += 1;
                } else {
                    break;
                }
            }
            out.push((Tok::Ident(s), start));
        } else {
            return Err(FormulaError::new("unexpectedChar", c.to_string(), start));
        }
    }
    Ok(out)
}

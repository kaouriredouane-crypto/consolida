//! Text helpers: accent folding for keyword and label comparisons.

/// Lower case without French accents (« Févr. » → « fevr. »).
pub fn fold(s: &str) -> String {
    s.trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'û' | 'ü' | 'ù' | 'ú' => 'u',
            'ç' => 'c',
            '\u{a0}' | '\u{202f}' => ' ',
            other => other,
        })
        .collect()
}

/// Folded words (letters and digits), punctuation removed.
pub fn words(s: &str) -> Vec<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Similarity of two labels, 0 to 100: mean of the Dice and overlap
/// coefficients on letter pairs (an extra word lowers it less).
pub fn similarity(a: &str, b: &str) -> u32 {
    fn pairs(s: &str) -> Vec<(char, char)> {
        let mut out = Vec::new();
        for w in words(s) {
            let chars: Vec<char> = w.chars().collect();
            out.extend(chars.windows(2).map(|p| (p[0], p[1])));
        }
        out
    }
    let (x, mut y) = (pairs(a), pairs(b));
    if x.is_empty() || y.is_empty() {
        return 0;
    }
    let total = x.len() + y.len();
    let mut common = 0usize;
    for p in &x {
        if let Some(i) = y.iter().position(|q| q == p) {
            y.swap_remove(i);
            common += 1;
        }
    }
    let shorter = total - x.len().max(total - x.len());
    let dice = common * 200 / total;
    let overlap = common * 100 / shorter.max(1);
    u32::try_from((dice + overlap) / 2).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_accents_and_splits_words() {
        assert_eq!(fold(" Févr. Août "), "fevr. aout");
        assert_eq!(words("Libellé du poste (N°)"), ["libelle", "du", "poste", "n"]);
    }

    #[test]
    fn similar_labels_score_high() {
        assert_eq!(similarity("Loyers", "loyers"), 100);
        assert!(similarity("Loyer du siège", "Loyers") > 60);
        assert!(similarity("Salaires", "Loyers") < 40);
        assert_eq!(similarity("", "Loyers"), 0);
    }
}

//! Tolerant symbol normalization for Hermann–Mauguin and Schoenflies symbols.

/// Normalizes a symbol into `symcrys` canonical ASCII spelling while preserving single spaces
/// between positions:
/// - combining overbar/overline/macron after a digit (`3\u{0304}`, `3\u{0305}`, `3\u{00AF}`) -> `-3`
/// - `bar3`, `bar{3}`, `\bar{3}`, `\overline{3}` -> `-3`
/// - Unicode primes (`′`, `ʹ`, `’`) -> `'`
/// - Unicode minus/hyphens (`−`, `‐`, `‑`) -> `-`
/// - Unicode and LaTeX subscripts (`C₃ᵥ`, `C_{3v}`, `C_3v`) -> inline ASCII (`C3v`)
#[must_use]
pub(crate) fn normalize_symbol(text: &str) -> String {
    // Pass 1: expand combining marks (NFC/NFD-aware: handle precomposed `ā`/`ī`/`ō`? Digits do not
    // precompose with U+0304/U+0305/U+00AF, so scanning char-by-char handles both NFC and NFD).
    let mut s1 = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit()
            && i + 1 < chars.len()
            && matches!(chars[i + 1], '\u{0304}' | '\u{0305}' | '\u{00AF}')
        {
            s1.push('-');
            s1.push(c);
            i += 2;
            continue;
        }
        match c {
            '\u{2032}' | '\u{02B9}' | '\u{2019}' => s1.push('\''),
            '\u{2212}' | '\u{2010}' | '\u{2011}' => s1.push('-'),
            '\u{2080}'..='\u{2089}' => {
                let digit = char::from_u32(u32::from('0') + (u32::from(c) - 0x2080)).unwrap_or(c);
                s1.push(digit);
            }
            '\u{2095}' => s1.push('h'),
            '\u{1D65}' => s1.push('v'),
            '\u{1D62}' => s1.push('i'),
            '\u{209B}' => s1.push('s'),
            _ => s1.push(c),
        }
        i += 1;
    }

    // Pass 2: `\\?(bar|overline)\s*(\{\s*(\d)\s*\}|(\d))` -> `-$digit`, and `_{...}` / `_` -> inline.
    let mut s2 = String::with_capacity(s1.len());
    let b = s1.as_bytes();
    let mut idx = 0;
    while idx < b.len() {
        if let Some((digit, next_idx)) = match_bar_word(&s1, idx) {
            s2.push('-');
            s2.push(digit);
            idx = next_idx;
            continue;
        }
        if b[idx] == b'_' {
            if idx + 1 < b.len() && b[idx + 1] == b'{' {
                if let Some(close_rel) = s1[idx + 2..].find('}') {
                    let inner = &s1[idx + 2..idx + 2 + close_rel];
                    if !inner.contains('{') {
                        s2.push_str(inner);
                        idx = idx + 2 + close_rel + 1;
                        continue;
                    }
                }
            }
            idx += 1;
            continue;
        }
        let ch = s1[idx..].chars().next().expect("valid utf8 boundary");
        s2.push(ch);
        idx += ch.len_utf8();
    }

    // Pass 3: collapse whitespace runs to single ASCII space and trim.
    s2.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn match_bar_word(s: &str, start: usize) -> Option<(char, usize)> {
    let mut i = start;
    if s.as_bytes().get(i) == Some(&b'\\') {
        i += 1;
    }
    let rest = &s[i..];
    let word_len = if rest.starts_with("bar") {
        3
    } else if rest.starts_with("overline") {
        8
    } else {
        return None;
    };
    i += word_len;
    while i < s.len() && s.as_bytes()[i].is_ascii_whitespace() {
        i += 1;
    }
    if s.as_bytes().get(i) == Some(&b'{') {
        i += 1;
        while i < s.len() && s.as_bytes()[i].is_ascii_whitespace() {
            i += 1;
        }
        let d = s[i..].chars().next()?;
        if !d.is_ascii_digit() {
            return None;
        }
        i += d.len_utf8();
        while i < s.len() && s.as_bytes()[i].is_ascii_whitespace() {
            i += 1;
        }
        if s.as_bytes().get(i) != Some(&b'}') {
            return None;
        }
        Some((d, i + 1))
    } else {
        let d = s[i..].chars().next()?;
        if !d.is_ascii_digit() {
            return None;
        }
        Some((d, i + d.len_utf8()))
    }
}

/// Normalized symbol with all spaces removed.
#[must_use]
pub(crate) fn compact_symbol(text: &str) -> String {
    normalize_symbol(text).replace(' ', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_overbars_primes_and_subscripts() {
        assert_eq!(normalize_symbol("m3\u{0304}m"), "m-3m");
        assert_eq!(normalize_symbol(r"m\bar{3}m"), "m-3m");
        assert_eq!(normalize_symbol("4\u{2032}/mmm\u{2019}"), "4'/mmm'");
        assert_eq!(normalize_symbol("C\u{2083}\u{1D65}"), "C3v");
        assert_eq!(normalize_symbol("C_{3v}"), "C3v");
        assert_eq!(compact_symbol("  3  1  2 "), "312");
    }
}

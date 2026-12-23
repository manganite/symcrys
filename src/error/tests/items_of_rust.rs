//! The items of Rust in a text of an error. Besides the operation it names, a text of an error
//! names values and the crate's concepts, not items of Rust (GUIDE.md §5, "Errors"). The tests of
//! the texts of every variant (`src/error.rs`) and of every reason and expectation
//! (`tests/error_texts_audit.rs`) check this by the patterns below, on the text without its
//! operation and without the input of the caller it quotes.

/// Words of Rust that name no concept of the crate: the primitive types, the types and variants of
/// the prelude, and its word for a package, for which a text says symcrys.
const WORDS: [&str; 23] = [
    "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128",
    "usize", "bool", "String", "Vec", "Option", "Some", "None", "Self", "crate", "crates",
];

/// The items of Rust in `text`, each with the pattern that finds it: a backtick (code quoted as in
/// rustdoc); a path (`::`); a word followed by `(`, `<` or `!` (a call, a generic type, a macro); a
/// field or method (`a.b`); a word with `_` between two letters or at its start (snake case,
/// screaming snake case, a variant such as `_32`); a word in camel case (`ToleranceKind`, not
/// `NaN`); a word of [`WORDS`]. Blind spots: a type named by one word (`LatticeBasis`, `Hkl`) passes,
/// and `e.g.`, an oriented symbol such as `m.mm` or `h<k` would be taken for an item.
pub(crate) fn items_of_rust(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    if text.contains('`') {
        found.push("a backtick".to_string());
    }
    if text.contains("::") {
        found.push("a path with ::".to_string());
    }
    let chars: Vec<char> = text.chars().collect();
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut i = 0;
    while i < chars.len() {
        if !is_word(chars[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && is_word(chars[i]) {
            i += 1;
        }
        let word = &chars[start..i];
        let text_of_word: String = word.iter().collect();
        let begins_as_name = word[0].is_ascii_alphabetic() || word[0] == '_';
        let after = chars.get(i).copied();
        let next = chars.get(i + 1).copied();
        let mut report = |what: &str| found.push(format!("{what}: {text_of_word}"));
        if begins_as_name && matches!(after, Some('(' | '<' | '!')) {
            report("a call, generic type or macro");
        }
        if begins_as_name && after == Some('.') && next.is_some_and(|c| c.is_ascii_alphabetic()) {
            report("a field or method");
        }
        let underscored = word
            .windows(3)
            .any(|w| w[1] == '_' && w[0].is_ascii_alphabetic() && w[2].is_ascii_alphabetic())
            || (word[0] == '_' && word.len() > 1);
        if underscored {
            report("a name in snake case");
        }
        let camel = word[0].is_ascii_uppercase()
            && word.windows(3).any(|w| {
                w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase() && w[2].is_ascii_lowercase()
            });
        if camel {
            report("a name in camel case");
        }
        if WORDS.contains(&text_of_word.as_str()) {
            report("a word of Rust");
        }
    }
    found
}

#[test]
fn the_patterns_find_items_of_rust_and_pass_values_and_notation() {
    for item in [
        "`settings()`",
        "tolerances::FLAT_CELL_RATIO",
        "the settings()",
        "a Matrix<i64, N>",
        "the CrystalClass of it",
        "the value of setting.index",
        "above f64 range",
        "of cell_restrictions",
        "FLAT_CELL_RATIO",
        "the key _32",
        "vec!",
        "None",
    ] {
        assert!(!items_of_rust(item).is_empty(), "{item}");
    }
    for value in [
        "a Seitz symbol such as 1, 1' or m_100",
        "V/(abc) = √(1 − cos²α) above 1e-6",
        "tolerance^(1/3)",
        "|h|<|l| or |h|>|l|",
        "in (), such as (1-100) or (10,-10,0,0)",
        "aP, mP, oS, hR, cF",
        "p2mg, p 2 m g, pm; P4/mmm, Fm-3m",
        "1.8·10³⁰⁸ and 0.25, not NaN",
        "an intrinsic symmetry: general, symmetric first pair",
        "pass i = −(h + k)",
    ] {
        assert_eq!(items_of_rust(value), Vec::<String>::new(), "{value}");
    }
}

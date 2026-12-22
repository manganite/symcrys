//! The spellings of print and of pasted text are read as the spelling of the crate, and no symbol
//! names two groups or two settings neither of which is the standard setting.

use super::*;
use crate::catalogue::{
    CatalogueKey, CrystalClass, FriezeGroup, LineGroup, LinePointGroup, PlaneGroup, PlanePointGroup,
};

#[test]
fn every_spelling_of_the_overbar_the_prime_and_the_subscripts_is_normalised() {
    for (text, expected) in [
        ("m-3m", "m-3m"),
        ("m 3\u{305} m", "m-3m"),
        ("m3\u{304}m", "m-3m"),
        ("m3\u{af}m", "m-3m"),
        ("6 \u{305}", "-6"),
        ("m\u{2212}3m", "m-3m"),
        ("m\u{2010}3m", "m-3m"),
        ("m\u{2011}3m", "m-3m"),
        ("m\\bar{3}m", "m-3m"),
        ("m\\bar 3m", "m-3m"),
        ("m\\overline{3}m", "m-3m"),
        ("4\u{2032}/mmm\u{2019}", "4'/mmm'"),
        ("4\u{2b9}22", "4'22"),
        ("4\u{374}22", "4'22"),
        ("C_{\\bar{3}}", "C-3"),
        ("C\u{2083}\u{1d65}", "C3v"),
        ("D\u{2083}d(S\u{2086})", "D3d(S6)"),
        ("C_{3v}", "C3v"),
        ("C_3", "C3"),
        ("C3\u{1d65}", "C3v"),
        ("C3_v", "C3v"),
        ("p_a2mg", "pa2mg"),
        ("p_{a}2mg", "pa2mg"),
        ("p\u{2090}2mg", "pa2mg"),
        ("  3   2 ", "32"),
    ] {
        assert_eq!(compact(text), expected, "{text:?}");
    }
}

#[test]
fn a_word_for_the_overbar_a_subscript_print_does_not_write_and_the_byte_order_mark_are_not_read() {
    // An overbar as a word without the backslash of LaTeX (a control space `\ ` before it
    // included), a subscript where print writes none (a digit after a digit, `4_2`, the screw axis
    // of a space group; a digit after a lower-case letter; a `_` with nothing after it) and the
    // byte order mark are kept as they are, so that the symbol is refused.
    for (text, kept) in [
        ("mbar3m", "mbar3m"),
        ("mbar{3}m", "mbar{3}m"),
        ("m overline 3 m", "moverline3m"),
        ("m\\ bar3m", "m\\bar3m"),
        ("4_22", "4_22"),
        ("4_{2}22", "4_{2}22"),
        ("4\u{2082}22", "4\u{2082}22"),
        ("m\u{2083}m", "m\u{2083}m"),
        ("m_3m", "m_3m"),
        ("\u{2082}/m", "\u{2082}/m"),
        ("m3m_", "m3m_"),
        ("m__3m", "m__3m"),
        ("_m3m", "_m3m"),
        ("6_{}\u{af}", "6_{}\u{af}"),
        ("\u{feff}m-3m", "\u{feff}m-3m"),
    ] {
        assert_eq!(compact(text), kept, "{text:?}");
        assert!(
            matches!(text.parse::<CrystalClass>(), Err(Error::Parse { .. })),
            "{text:?}"
        );
    }
    assert_eq!(compact("p\u{2090}\u{2082}mg"), "pa\u{2082}mg");
    assert!(matches!(
        "p\u{2090}\u{2082}mg".parse::<FriezeGroup>(),
        Err(Error::Parse { .. })
    ));
}

#[test]
fn a_shubnikov_symbol_is_recognised_in_every_spelling_of_its_marks_and_its_dot() {
    // The catalogue writes the overbar over its digit, the underline before the overline (the
    // order of canonical equivalence) and the centred dot as U+00B7; the macrons, the Greek ano
    // teleia (canonically equivalent to U+00B7) and the dot and bullet operators are read as
    // these.
    for (text, written) in [
        ("6\u{332}\u{305}", "6\u{332}\u{305}"),
        ("6\u{305}\u{332}", "6\u{332}\u{305}"),
        ("6\u{332}\u{304}", "6\u{332}\u{305}"),
        ("\\bar{6}", "6\u{305}"),
        ("\\bar{4}_2", "4\u{305}_2"),
        ("2\u{387}m", "2\u{b7}m"),
        ("2\u{22c5}m", "2\u{b7}m"),
        ("2\u{2219}m", "2\u{b7}m"),
    ] {
        assert_eq!(shubnikov_spelling(text), written, "{text:?}");
    }
}

#[test]
fn the_normalisation_takes_time_linear_in_the_length_of_the_text() {
    // Texts that would take quadratic time if each position scanned the rest: a long word of
    // letters, and many `C_{` without a closing brace, which are kept.
    let letters = "b".repeat(200_000);
    let braces = "C_{".repeat(100_000);
    let start = std::time::Instant::now();
    assert_eq!(compact(&letters).len(), 200_000);
    assert_eq!(compact(&braces), braces);
    assert!(
        start.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn the_normalisation_of_linear_forms_takes_time_linear_in_the_length_of_the_text() {
    // A long run of white space, which would take quadratic time if each space scanned the rest
    // of the run, and many runs between the terms.
    let spaces = " ".repeat(1 << 20);
    let runs = "x +  ".repeat(100_000);
    let start = std::time::Instant::now();
    assert_eq!(
        normalised(&format!("a{spaces};0"), &["abc"]).as_deref(),
        Some("a;0")
    );
    assert_eq!(normalised(&format!("1{spaces}2"), &["xyz"]), None);
    assert_eq!(normalised(&runs, &["xyz"]).map(|t| t.len()), Some(200_000));
    assert!(
        start.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn reading_drops_spaces_and_keeps_the_case_of_the_lattice_letter() {
    assert_eq!(" p 2 m g ".parse::<PlaneGroup>(), Ok(PlaneGroup::P2mg));
    assert_eq!(
        "p\u{2009}4\u{2009}g\u{2009}m".parse::<PlaneGroup>(),
        Ok(PlaneGroup::P4gm)
    );
    for text in ["P2mg", "p2gm", "pm1", "p 2", "", "2mm", "mm"] {
        let read = text.parse::<PlaneGroup>();
        if text == "p 2" {
            assert_eq!(read, Ok(PlaneGroup::P2));
        } else {
            assert!(matches!(read, Err(Error::Parse { .. })), "{text}: {read:?}");
        }
    }
    assert_eq!("3 1 m".parse::<PlanePointGroup>(), Ok(PlanePointGroup::_3M));
    assert_eq!(
        "3 m".parse::<Setting<PlanePointGroup>>(),
        Ok(PlanePointGroup::_3M.standard_setting())
    );
    for text in ["mm", "p2mm", "3M", "-3m", "31", "m1"] {
        assert!(
            matches!(text.parse::<PlanePointGroup>(), Err(Error::Parse { .. })),
            "{text}"
        );
    }
}

#[test]
fn every_frieze_symbol_reads_back_as_its_group_and_no_other_spelling_names_one() {
    for &g in FriezeGroup::ALL {
        let s = g.to_string();
        assert_eq!(s.parse::<FriezeGroup>(), Ok(g));
        let spaced: String = s.chars().flat_map(|c| [c, ' ']).collect();
        assert_eq!(spaced.trim().parse::<FriezeGroup>(), Ok(g));
        assert_eq!(format!("pa{}", &s[1..]).parse::<FriezeGroup>(), Ok(g));
    }
    for text in ["P2mg", "p2gm", "pb2gm", "pm", "p2", "p1g1", ""] {
        assert!(
            matches!(text.parse::<FriezeGroup>(), Err(Error::Parse { .. })),
            "{text}"
        );
    }
}

/// Whether no symbol of the family names two groups, nor two settings neither of which is the
/// standard setting.
fn names_one_group_and_the_standard_setting_among_settings<K: ReadingFamily>() {
    for (name, named) in &K::index().settings {
        let groups: Vec<K> = named.iter().map(|&(g, _)| g).collect();
        assert!(groups.windows(2).all(|w| w[0] == w[1]), "{name}");
        assert!(
            named.len() == 1 || named.iter().any(|&(_, i)| i == 1),
            "{name}"
        );
    }
}

/// An index in which the symbol `x` names `named`.
fn index<K>(named: Vec<(K, usize)>) -> Index<K> {
    Index {
        settings: HashMap::from([("x".to_string(), named)]),
        keys: HashMap::new(),
        groups: HashMap::new(),
        shubnikov: HashMap::new(),
    }
}

#[test]
fn no_symbol_names_two_groups_or_two_settings_none_of_them_the_standard_setting() {
    names_one_group_and_the_standard_setting_among_settings::<PlaneGroup>();
    names_one_group_and_the_standard_setting_among_settings::<PlanePointGroup>();
    names_one_group_and_the_standard_setting_among_settings::<FriezeGroup>();
    names_one_group_and_the_standard_setting_among_settings::<LinePointGroup>();
    names_one_group_and_the_standard_setting_among_settings::<LineGroup>();
    for (name, named) in &PlaneGroup::index().settings {
        assert_eq!(named.len(), 1, "{name}");
    }
    // A symbol that names two settings neither of which is the standard setting, or two groups,
    // which no symbol of the crate does, is refused as ambiguous.
    let two_settings = index(vec![(CrystalClass::_2, 2), (CrystalClass::_2, 3)]);
    let Ok(Some(Found::Settings(g, named))) = find("x", &two_settings) else {
        panic!("the settings of one group");
    };
    assert!(matches!(
        crate::catalogue::chosen(
            g,
            "x",
            &named,
            crate::catalogue::point::AxesChoice::default()
        ),
        Err(Error::Ambiguous { .. })
    ));
    let two_groups = index(vec![(PlanePointGroup::_3M, 1), (PlanePointGroup::_6, 1)]);
    assert!(matches!(
        find("x", &two_groups),
        Err(Error::Ambiguous { .. })
    ));
}

#[test]
fn an_overbar_negates_a_term_of_the_letters_of_the_reader_only() {
    let points: &[&str] = &["xyz", "uvw"];
    let basis: &[&str] = &["abc"];
    assert_eq!(
        normalised("x\u{305}, \u{233}", points).as_deref(),
        Some("-x,-y")
    );
    assert_eq!(normalised("b,a,c\u{305}", basis).as_deref(), Some("b,a,-c"));
    assert_eq!(normalised("\u{101}+b", basis).as_deref(), Some("-a+b"));
    assert_eq!(
        normalised("1/2a\u{305}+(b\u{305}", basis).as_deref(),
        Some("-1/2a+(-b")
    );
    // A letter with a macron of another reader stays the character it is, which the reader
    // refuses as it refuses it; a mark after a letter of another reader negates no term.
    assert_eq!(
        normalised("u,v,\u{101}", points).as_deref(),
        Some("u,v,\u{101}")
    );
    assert_eq!(normalised("\u{233}", basis).as_deref(), Some("\u{233}"));
    assert_eq!(normalised("a\u{305}", points), None);
}

//! The spellings of print and of pasted text are read as the spelling of the crate.

use super::*;

#[test]
fn every_spelling_of_the_overbar_the_prime_and_the_subscripts_is_normalised() {
    for (text, expected) in [
        ("m-3m", "m-3m"),
        ("m 3\u{305} m", "m-3m"),
        ("m3\u{304}m", "m-3m"),
        ("m3\u{af}m", "m-3m"),
        ("m\u{2212}3m", "m-3m"),
        ("mbar3m", "m-3m"),
        ("m\\bar{3}m", "m-3m"),
        ("m\\bar 3m", "m-3m"),
        ("m\\overline{3}m", "m-3m"),
        ("4\u{2032}/mmm\u{2019}", "4'/mmm'"),
        ("4\u{2b9}22", "4'22"),
        ("C\u{2083}\u{1d65}", "C3v"),
        ("D\u{2083}d(S\u{2086})", "D3d(S6)"),
        ("C_{3v}", "C3v"),
        ("C_3", "C3"),
        ("  3   2 ", "32"),
    ] {
        assert_eq!(compact(text), expected, "{text:?}");
    }
}

#[test]
fn the_printed_spellings_of_a_key_are_the_key() {
    for (text, key) in [
        ("m3m", Some("m-3m")),
        ("m'3m", Some("m'-3'm")),
        ("m'-3", Some("m'-3'")),
        ("m'-3m'", Some("m'-3'm'")),
        ("21'/m", Some("2/m1'")),
        ("-11'/m", Some("-1/m1'")),
        ("1'", Some("11'")),
        ("m-3'm", None),
        ("é1'/m", None),
    ] {
        assert_eq!(key_spelling(text).as_deref(), key, "{text}");
    }
}

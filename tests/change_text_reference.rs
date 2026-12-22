//! The text form of a change of coordinates against print: the concise notation of (P, p) in ITA
//! 2016 eq. (1.5.1.8) and its example on p. 83, `(a − b, a + b, 2c; 0, 0, ½)`, re-parsed from
//! `references/itc/vol-a-2016-1.5-transformations.md`; and the settings that ITA 2016 Table 1.5.1.1
//! (pp. 77–80) prints as text, `(b, a, c̄) → (a, b, c)`, re-parsed from
//! `references/itc/vol-a-2016-table-1.5.1.1.md` through its shared reader. The crate writes the
//! printed text without its parentheses and spaces, with its shift, and reads the printed text as
//! the change whose matrix print gives; every matrix of the table is written and read back.

mod common;

use common::markdown::Document;
use symcrys::{CoordinateChange, Rational, Vector};

/// The text without its parentheses and white space, a spelling of print the crate reads.
fn compact(printed: &str) -> String {
    printed
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// The printed text with the overbar of print: a leading `-` of the transcription over its letter
/// (`-c` as `c̄`, a combining overline after the letter).
fn with_overbars(transcribed: &str) -> String {
    let mut out = String::new();
    let mut bar = false;
    for c in transcribed.chars() {
        if c == '-' {
            bar = true;
            continue;
        }
        out.push(c);
        if bar && c.is_ascii_alphabetic() {
            out.push('\u{305}');
            bar = false;
        }
    }
    out
}

#[test]
fn the_concise_notation_of_p_83_is_read_and_written_as_printed() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-2016-1.5-transformations.md",
    ));
    let section = doc.section("8 ").expect("the example of p. 83");
    let expression = section.field("Expression").unwrap();
    let p = common::cells::matrix(section.field("P").unwrap());
    let shift: Vec<Rational> = section
        .field("p")
        .unwrap()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let printed = CoordinateChange::new(p, Vector::new(shift.try_into().unwrap())).unwrap();
    // The printed expression, as printed and with the minus sign of print, is the printed (P, p).
    assert_eq!(expression.parse(), Ok(printed));
    assert_eq!(expression.replace('-', "\u{2212}").parse(), Ok(printed));
    // The crate writes it without the parentheses and spaces.
    assert_eq!(printed.to_string(), compact(expression));
}

#[test]
fn the_settings_that_table_1_5_1_1_prints_as_text_are_its_changes_against_the_arrow() {
    // A row `(b, a, -c) → (a, b, c)` prints the basis of the setting in the standard one, the
    // columns of Q: the change against the arrow, (Q, 0), whose inverse is (P, 0).
    let mut checked = 0;
    for row in common::cells::cell_changes() {
        let (p, q) = (common::cells::matrix(&row.p), common::cells::matrix(&row.q));
        for statement in &row.statements {
            let Some(basis) = statement.strip_suffix(" → (a, b, c)") else {
                continue;
            };
            let against = CoordinateChange::from_linear(q).unwrap();
            for spelling in [basis.to_string(), with_overbars(basis)] {
                let read: CoordinateChange<3> = spelling.parse().unwrap();
                assert_eq!(read, against, "row {}: {spelling}", row.number);
                assert_eq!(
                    read.inverse().unwrap().linear_part(),
                    &p,
                    "row {}",
                    row.number
                );
            }
            assert_eq!(
                against.to_string(),
                format!("{};0,0,0", compact(basis)),
                "row {}",
                row.number
            );
            checked += 1;
        }
    }
    // Rows 9 to 13, the unconventional orthorhombic settings.
    assert_eq!(checked, 5);
}

#[test]
fn every_change_of_table_1_5_1_1_is_written_and_read_back() {
    for row in common::cells::cell_changes() {
        for m in [&row.p, &row.q] {
            let change = CoordinateChange::from_linear(common::cells::matrix(m)).unwrap();
            let text = change.to_string();
            assert_eq!(text.parse(), Ok(change), "row {}: {text}", row.number);
            let back = change.inverse().unwrap();
            assert_eq!(back.to_string().parse(), Ok(back), "row {}", row.number);
        }
    }
}

//! The text form of an operation of a magnetic group is that of the general positions of ITA 2016
//! Table 3.6.3.2 (p. 862): the coordinate triplet and the image of the magnetic moment `[u,v,w]`,
//! for each operation of the magnetic space group 51.14.400 as Table 3.6.3.1 (p. 861) prints its
//! Seitz symbol (`references/itc/vol-a-2016-tables-3.6.3.1-3.6.3.2.md`), the linear part of the
//! Seitz symbol as Table 1.4.2.1 (p. 52) prints its coordinate triplet. Printed with its overbars,
//! the general position reads as the same operation.

mod common;

use common::markdown::Document;
use symcrys::{AffineOp, Magnetic, Matrix, Rational, SymOp, Vector};

const POSITIONS: &str = "references/itc/vol-a-2016-tables-3.6.3.1-3.6.3.2.md";
const SEITZ: &str = "references/itc/vol-a-2016-tables-1.4.2-seitz.md";

/// A linear triplet such as `-x,y,-z` or `[u,-v,w]` in the letters `letters`, as the rows of its
/// matrix; a constant term is left out.
fn linear(text: &str, letters: &str) -> [[i64; 3]; 3] {
    let mut rows = [[0; 3]; 3];
    let inner = text.trim_start_matches('[').trim_end_matches(']');
    for (row, component) in rows.iter_mut().zip(inner.split(',')) {
        let mut sign = 1;
        let mut constant = false;
        for c in component.chars() {
            match c {
                '-' => sign = -1,
                '+' => sign = 1,
                '0'..='9' | '/' => constant = true,
                c => {
                    let column = letters
                        .find(c)
                        .unwrap_or_else(|| panic!("a triplet in {letters}: {text}"));
                    assert!(!constant, "a constant term last: {text}");
                    row[column] += sign;
                    sign = 1;
                }
            }
        }
    }
    rows
}

/// The determinant of a matrix of order 3.
fn det(m: &[[i64; 3]; 3]) -> i64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// The coordinate triplet of the Seitz symbol `R` of a linear part, from ITA 2016 Table 1.4.2.1.
fn seitz_triplet(r: &str) -> String {
    let doc = Document::parse(&common::read(SEITZ));
    let table = &doc.section("Table 1.4.2.1").unwrap().tables().unwrap()[0];
    let (symbol, triplet) = (
        table.column("Seitz symbol").unwrap(),
        table.column("Coordinate triplet").unwrap(),
    );
    table
        .rows
        .iter()
        .find(|row| row[symbol] == r)
        .unwrap_or_else(|| panic!("the Seitz symbol {r} in Table 1.4.2.1"))[triplet]
        .clone()
}

/// The operation of a Seitz symbol `{R|t}` with a prime where it reverses time.
fn seitz(symbol: &str) -> AffineOp<3, Magnetic> {
    let (body, primed) = match symbol.strip_suffix('\'') {
        Some(body) => (body, true),
        None => (symbol, false),
    };
    let (r, t) = body
        .strip_prefix('{')
        .and_then(|b| b.strip_suffix('}'))
        .and_then(|b| b.split_once('|'))
        .unwrap_or_else(|| panic!("a Seitz symbol {{R|t}}: {symbol}"));
    let t: Vec<Rational> = t.split(',').map(|x| x.parse().unwrap()).collect();
    let t = match t[..] {
        [zero] if zero == Rational::ZERO => [zero; 3],
        [a, b, c] => [a, b, c],
        _ => panic!("a translation of three components or 0: {symbol}"),
    };
    SymOp::new(
        Matrix::new(linear(&seitz_triplet(r), "xyz")),
        Vector::new(t),
        Magnetic(primed),
    )
    .unwrap()
}

/// A text of the transcription in the spelling of print: an overbar, the combining macron, over
/// the letter of each term with a minus sign, and a space after each comma.
fn printed(text: &str) -> String {
    let mut out = String::new();
    let mut minus = false;
    for c in text.chars() {
        match c {
            '-' => minus = true,
            ',' => out.push_str(", "),
            c if c.is_ascii_alphabetic() && minus => {
                if !out.is_empty() && !out.ends_with([' ', '[']) {
                    out.push('+');
                }
                out.push(c);
                out.push('\u{304}');
                minus = false;
            }
            c => {
                if minus {
                    out.push('-');
                    minus = false;
                }
                out.push(c);
            }
        }
    }
    out
}

#[test]
fn the_general_positions_of_a_magnetic_space_group_are_written_and_read_as_ita_prints_them() {
    let doc = Document::parse(&common::read(POSITIONS));
    let table = &doc.tables().unwrap()[0];
    let column = |header: &str| table.column(header).unwrap();
    let (seitz_column, triplet_column, moment_column) = (
        column("Seitz symbol"),
        column("Coordinate triplet"),
        column("Moment"),
    );
    assert_eq!(table.rows.len(), 8);
    for row in &table.rows {
        let (symbol, triplet, moment) = (
            &row[seitz_column],
            &row[triplet_column],
            &row[moment_column],
        );
        let op = seitz(symbol);
        // The print agrees with itself: the triplet has the linear part of the Seitz symbol, and
        // the moment is θ·det(W)·W applied to [u,v,w].
        let w = *op.linear_part().rows();
        assert_eq!(linear(triplet, "xyz"), w, "{symbol}");
        let theta = if op.has_time_reversal() { -1 } else { 1 };
        let carried = w.map(|r| r.map(|x| theta * det(&w) * x));
        assert_eq!(linear(moment, "uvw"), carried, "{symbol}");
        // The crate writes the general position, and reads it, also as print spells it.
        let text = format!("{triplet} {moment}");
        assert_eq!(op.to_string(), text, "{symbol}");
        assert_eq!(text.parse(), Ok(op), "{symbol}");
        let spelled = printed(&text);
        assert_eq!(spelled.parse(), Ok(op), "{spelled}");
    }
    // Entry (3), {2_010|0}′, as printed: x̄, y, z̄ [u, v̄, w].
    assert_eq!(
        printed("-x,y,-z [u,-v,w]"),
        "x\u{304}, y, z\u{304} [u, v\u{304}, w]"
    );
    assert_eq!(
        printed("-x+1/2,-y,z [-u,-v,w]"),
        "x\u{304}+1/2, y\u{304}, z [u\u{304}, v\u{304}, w]"
    );
}

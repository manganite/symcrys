//! The text form of an operation of a magnetic group is that of the general positions of the
//! magnetic groups in print: the coordinates and the image of the magnetic moment, θ·det(W)·W
//! applied to `[u,v,w]` with its components along the basis vectors.
//!
//! - ITA 2016 Tables 3.6.3.1–3.6.3.2 (pp. 861–862), the magnetic space group 51.14.400
//!   (`references/itc/vol-a-2016-tables-3.6.3.1-3.6.3.2.md`): each operation of both sets as its
//!   Seitz symbol gives it, the linear part of the Seitz symbol as ITA 2016 Table 1.4.2.1 (p. 52)
//!   prints its coordinate triplet; the operations of the set (0,1,0)′+, with the anti-translation,
//!   against the general position with the centring (0,1,0)′ added.
//! - Litvin, _Magnetic Space Groups_ (2007), the hexagonal group P6′ and the plane group p4′mm′
//!   (`references/litvin/magnetic-space-groups-2007-general-positions.md`), whose linear parts
//!   are no diagonal matrices, and the line groups `pm'` and `p_2am`
//!   (`references/litvin/magnetic-space-groups-2007-magnetic-line-groups.md`).
//!
//! Each general position, also printed with its overbars, reads as the same operation.

mod common;

use common::markdown::{Document, Table};
use symcrys::{AffineOp, Magnetic, Matrix, PointOp, Rational, SymOp, Vector};

const POSITIONS: &str = "references/itc/vol-a-2016-tables-3.6.3.1-3.6.3.2.md";
const SEITZ: &str = "references/itc/vol-a-2016-tables-1.4.2-seitz.md";
const LITVIN: &str = "references/litvin/magnetic-space-groups-2007-general-positions.md";
const LINE: &str = "references/litvin/magnetic-space-groups-2007-magnetic-line-groups.md";

/// The linear part of printed coordinates such as `-x+y,-x,z+1/2` or a moment such as
/// `[-u+v,-u,w]` in the letters `letters`, as the rows of its matrix; a constant term is left out.
fn linear<const N: usize>(text: &str, letters: &str) -> [[i64; N]; N] {
    let mut rows = [[0; N]; N];
    let inner = text.trim_start_matches('[').trim_end_matches(']');
    let components: Vec<&str> = inner.split(',').collect();
    assert_eq!(components.len(), N, "{N} components: {text}");
    for (row, component) in rows.iter_mut().zip(components) {
        let mut sign = 1;
        let mut constant = false;
        for c in component.chars() {
            match c {
                '-' => sign = -1,
                '+' => sign = 1,
                '0'..='9' | '/' => constant = true,
                c => {
                    let column = letters[..N]
                        .find(c)
                        .unwrap_or_else(|| panic!("a component in {letters}: {text}"));
                    assert!(!constant, "a constant term last: {text}");
                    row[column] += sign;
                    sign = 1;
                }
            }
        }
    }
    rows
}

/// The determinant of a matrix of order 1, 2 or 3.
fn det<const N: usize>(m: &[[i64; N]; N]) -> i64 {
    let e = |i: usize, j: usize| m[i][j];
    match N {
        1 => e(0, 0),
        2 => e(0, 0) * e(1, 1) - e(0, 1) * e(1, 0),
        3 => {
            e(0, 0) * (e(1, 1) * e(2, 2) - e(1, 2) * e(2, 1))
                - e(0, 1) * (e(1, 0) * e(2, 2) - e(1, 2) * e(2, 0))
                + e(0, 2) * (e(1, 0) * e(2, 1) - e(1, 1) * e(2, 0))
        }
        _ => panic!("a matrix of order 1, 2 or 3"),
    }
}

/// θ·det(W)·W, the matrix that carries an axial time-odd vector, θ = −1 for time reversal.
fn carried<const N: usize>(w: &[[i64; N]; N], primed: bool) -> [[i64; N]; N] {
    let theta = if primed { -1 } else { 1 };
    w.map(|r| r.map(|x| theta * det(w) * x))
}

/// A text in the spelling of print: an overbar, the combining macron, over the letter of each
/// term with a minus sign, and a space after each comma.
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

/// A text in the spelling of print written as the transcriptions write it: a letter with an
/// overbar, after a `+` where one stands before it, as a minus sign before the letter, and a comma
/// without the space after it; the inverse of [`printed`].
fn transcribed(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let barred = |j: usize| chars.get(j + 1) == Some(&'\u{304}');
        if c == '+' && i + 1 < chars.len() && barred(i + 1) {
            i += 1;
            continue;
        }
        if barred(i) {
            out.push('-');
            out.push(c);
            i += 2;
            continue;
        }
        out.push(c);
        i += if c == ',' && chars.get(i + 1) == Some(&' ') {
            2
        } else {
            1
        };
    }
    out
}

/// The operation written as print writes its general position, `coordinates [moment]`: the crate
/// writes it so and reads it back, also in the spelling of print. The moment is θ·det(W)·W of the
/// linear part of the coordinates, in print.
fn check_position<const N: usize>(op: &AffineOp<N, Magnetic>, coordinates: &str, moment: &str) {
    let w = *op.linear_part().rows();
    assert_eq!(linear::<N>(coordinates, "xyz"), w, "{coordinates}");
    assert_eq!(
        linear::<N>(moment, "uvw"),
        carried(&w, op.has_time_reversal()),
        "{coordinates} {moment}"
    );
    let text = format!("{coordinates} {moment}");
    assert_eq!(op.to_string(), text);
    assert_eq!(text.parse(), Ok(*op), "{text}");
    let spelled = printed(&text);
    assert_eq!(spelled.parse(), Ok(*op), "{spelled}");
}

/// The cells of a column of a table.
fn cells<'t>(table: &'t Table, header: &str) -> Vec<&'t str> {
    table
        .column_cells(header)
        .unwrap_or_else(|| panic!("the column {header}"))
}

/// The coordinate triplet of the Seitz symbol `R` of a linear part, from ITA 2016 Table 1.4.2.1.
fn seitz_triplet(r: &str) -> String {
    let doc = Document::parse(&common::read(SEITZ));
    let table = &doc.section("Table 1.4.2.1").unwrap().tables().unwrap()[0];
    let (symbols, triplets) = (
        cells(table, "Seitz symbol"),
        cells(table, "Coordinate triplet"),
    );
    let i = symbols
        .iter()
        .position(|s| *s == r)
        .unwrap_or_else(|| panic!("the Seitz symbol {r} in Table 1.4.2.1"));
    triplets[i].to_string()
}

/// A printed vector `1/2,1,0`, or `0` for the zero vector.
fn vector(text: &str) -> Vector<Rational, 3> {
    let t: Vec<Rational> = text.split(',').map(|x| x.parse().unwrap()).collect();
    match t[..] {
        [zero] if zero == Rational::ZERO => Vector::new([zero; 3]),
        [a, b, c] => Vector::new([a, b, c]),
        _ => panic!("a vector of three components or 0: {text}"),
    }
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
    SymOp::new(
        Matrix::new(linear(&seitz_triplet(r), "xyz")),
        vector(t),
        Magnetic(primed),
    )
    .unwrap()
}

#[test]
fn the_general_positions_of_a_magnetic_space_group_are_written_and_read_as_ita_prints_them() {
    let doc = Document::parse(&common::read(POSITIONS));
    let set = |name: &str| doc.section(name).unwrap().tables().unwrap().remove(0);
    let (first, second) = (set("For (0,0,0)+ set"), set("For (0,1,0)'+ set"));
    let general = doc.section("Table 3.6.3.2").unwrap();
    // The centrings of the coordinates, `(0,0,0)+` and the anti-translation of the second set.
    let centrings: Vec<AffineOp<3, Magnetic>> = general
        .field("Coordinates")
        .unwrap()
        .split_whitespace()
        .map(|c| {
            let (body, primed) = match c.strip_suffix("'+") {
                Some(body) => (body, true),
                None => (c.strip_suffix('+').unwrap(), false),
            };
            let t = body.trim_start_matches('(').trim_end_matches(')');
            SymOp::new(Matrix::identity(), vector(t), Magnetic(primed)).unwrap()
        })
        .collect();
    let [zero, anti] = centrings[..] else {
        panic!("two centrings: {centrings:?}")
    };
    assert_eq!(zero, AffineOp::identity());
    let position = &general.tables().unwrap()[0];
    let (triplets, moments) = (
        cells(position, "Coordinate triplet"),
        cells(position, "Moment"),
    );
    // The general position, site symmetry 1, has the coordinates of both sets.
    let printed_position: Vec<&str> = general.field("Position").unwrap().split(' ').collect();
    let [multiplicity, _letter, site] = printed_position[..] else {
        panic!("a position: {printed_position:?}")
    };
    assert_eq!(site, "1");
    assert_eq!(
        multiplicity.parse::<usize>().unwrap(),
        triplets.len() * centrings.len()
    );
    // The set (0,0,0)+: the general position as printed.
    let firsts: Vec<AffineOp<3, Magnetic>> = cells(&first, "Seitz symbol")
        .into_iter()
        .map(seitz)
        .collect();
    for ((op, triplet), moment) in firsts.iter().zip(&triplets).zip(&moments) {
        check_position(op, triplet, moment);
    }
    // The set (0,1,0)′+: each operation is that of the first set after the anti-translation
    // t′(0,1,0), whose image of x, y, z [u,v,w] is x, y+1, z [ū,v̄,w̄]: the general position with
    // 1 added to its second coordinate and the moment reversed.
    assert_eq!(seitz(cells(&second, "Seitz symbol")[0]), anti);
    let symbols = cells(&second, "Symbol");
    for (k, (seitz_symbol, symbol)) in cells(&second, "Seitz symbol")
        .into_iter()
        .zip(&symbols)
        .enumerate()
    {
        let op = seitz(seitz_symbol);
        assert_eq!(anti.compose(&firsts[k]), Ok(op), "No. {}", k + 1);
        // The erratum of No. 8: `b` printed for b′.
        let symbol_primed = symbol.contains('\'') || k == 7;
        assert_eq!(symbol_primed, op.has_time_reversal(), "No. {}", k + 1);
        let mut coordinates: Vec<String> = triplets[k].split(',').map(String::from).collect();
        coordinates[1].push_str("+1");
        let reversed: Vec<String> = moments[k]
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(|c| c.strip_prefix('-').map_or(format!("-{c}"), String::from))
            .collect();
        let text = format!("{} [{}]", coordinates.join(","), reversed.join(","));
        assert_eq!(op.to_string(), text, "No. {}", k + 1);
        assert_eq!(text.parse(), Ok(op), "{text}");
        assert_eq!(printed(&text).parse(), Ok(op), "{text}");
    }
    // The spelling of print with overbars is the inverse of the transcription's convention, for
    // every printed entry.
    for (triplet, moment) in triplets.iter().zip(&moments) {
        let text = format!("{triplet} {moment}");
        let spelled = printed(&text);
        assert!(!spelled.contains('-'), "{spelled}");
        assert_eq!(transcribed(&spelled), text, "{spelled}");
    }
}

/// The general position of one group of Litvin's tables: its operations without translations,
/// each with the time reversal of its symbol and its operation, against the coordinates and the
/// moment printed for it.
fn check_litvin<const N: usize>(group: &str) {
    let doc = Document::parse(&common::read(LITVIN));
    let section = doc.section(group).unwrap();
    let tables = section.tables().unwrap();
    let (operations, position) = (&tables[0], &tables[1]);
    let (coordinates, moments) = (cells(position, "Coordinates"), cells(position, "Moment"));
    let symbols = cells(operations, "Symbol");
    assert_eq!(symbols.len(), coordinates.len(), "{group}");
    for ((symbol, operation), (coordinates, moment)) in symbols
        .iter()
        .zip(cells(operations, "Operation"))
        .zip(coordinates.iter().zip(&moments))
    {
        let primed = symbol.ends_with('\'');
        assert_eq!(operation.ends_with('\''), primed, "{group} {symbol}");
        let w = linear::<N>(coordinates, "xyz");
        let op: AffineOp<N, Magnetic> =
            SymOp::new(Matrix::new(w), Vector::zero(), Magnetic(primed)).unwrap();
        check_position(&op, coordinates, moment);
        let point: PointOp<N, Magnetic> = SymOp::new(Matrix::new(w), (), Magnetic(primed)).unwrap();
        assert_eq!(point.to_string(), op.to_string());
    }
}

#[test]
fn the_general_positions_of_litvins_tables_are_written_and_read_as_printed() {
    // The hexagonal P6′: 3⁺ is −y, x−y, z [v̄, u−v, w]; 6⁻′ is y, −x+y, z [v̄, u−v, w̄].
    check_litvin::<3>("168.3.1341 P6'");
    // The plane p4′mm′: the moment of the plane, [u,v], of rotations and reflections.
    check_litvin::<2>("11.4.56 p4'mm'");
    // The line: pm′ and p_2am, the moment [u] reversed by m′ and kept by m.
    let doc = Document::parse(&common::read(LINE));
    for (group, set) in [("2.3.6", ""), ("2.4.7", "(0) +")] {
        let section = doc.section(group).unwrap();
        let tables = section.tables().unwrap();
        let operations: Vec<&str> = cells(&tables[0], "Set")
            .into_iter()
            .zip(cells(&tables[0], "Operation"))
            .filter(|(s, _)| *s == set)
            .map(|(_, op)| op)
            .collect();
        let entries: Vec<&str> = cells(&tables[1], "Coordinates")[0].split(", (").collect();
        assert_eq!(entries.len(), operations.len(), "{group}");
        for (operation, entry) in operations.into_iter().zip(entries) {
            let (_, position) = entry.split_once(") ").unwrap();
            let (coordinates, moment) = position.split_once(' ').unwrap();
            let w = linear::<1>(coordinates, "x");
            assert_eq!(
                operation.starts_with("(m|"),
                w == [[-1]],
                "{group} {operation}"
            );
            let op: AffineOp<1, Magnetic> = SymOp::new(
                Matrix::new(w),
                Vector::zero(),
                Magnetic(operation.ends_with('\'')),
            )
            .unwrap();
            check_position(&op, coordinates, moment);
        }
    }
}

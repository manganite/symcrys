//! The conversions between three and four indices are those of Frank, _Acta Cryst._ **18**, 862
//! (1965), Eqs. (19)–(22), p. 864, re-parsed from `references/frank/eqs-18-22.md`: the planes map
//! index to index and agree exactly; for the directions Frank allows a constant factor, so they
//! agree up to a positive one, as reduced symbols.

mod common;

use common::markdown::Document;
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use symcrys_next::{Hkil, Hkl, Uvtw, Uvw};

/// One row of the table: the letters of the symbol on the left and the linear expressions of the
/// components on the right.
struct Row {
    equation: u32,
    from: Vec<char>,
    to: Vec<Vec<(i64, char)>>,
}

/// A linear expression such as `2s-t` or `-s-t` as (coefficient, letter) terms.
fn expression(text: &str) -> Vec<(i64, char)> {
    let mut terms = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let (sign, body) = match rest.as_bytes()[0] {
            b'-' => (-1, &rest[1..]),
            b'+' => (1, &rest[1..]),
            _ => (1, rest),
        };
        let digits = body.bytes().take_while(u8::is_ascii_digit).count();
        let factor = if digits == 0 {
            1
        } else {
            body[..digits].parse().unwrap()
        };
        let letter = body[digits..]
            .chars()
            .next()
            .expect("a letter after the factor");
        terms.push((sign * factor, letter));
        rest = &body[digits + letter.len_utf8()..];
    }
    terms
}

fn rows() -> Vec<Row> {
    let doc = Document::parse(&common::read("references/frank/eqs-18-22.md"));
    let table = doc
        .tables()
        .unwrap()
        .into_iter()
        .next()
        .expect("the table of the equations");
    let (eq, from, to) = (
        table.column("Eq.").unwrap(),
        table.column("From").unwrap(),
        table.column("To").unwrap(),
    );
    table
        .rows
        .iter()
        .map(|r| Row {
            equation: r[eq].parse().unwrap(),
            from: r[from]
                .split_whitespace()
                .map(|s| s.chars().next().unwrap())
                .collect(),
            to: r[to].split(';').map(expression).collect(),
        })
        .collect()
}

fn evaluate(row: &Row, values: &[i64]) -> Vec<i64> {
    row.to
        .iter()
        .map(|terms| {
            terms
                .iter()
                .map(|&(c, letter)| c * values[row.from.iter().position(|&l| l == letter).unwrap()])
                .sum()
        })
        .collect()
}

/// The integers divided by their greatest common divisor, signs kept.
fn reduced(v: [i64; 4]) -> [i64; 4] {
    let gcd = |mut a: i64, mut b: i64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    let g = v.iter().fold(0, |g, &x| gcd(g, x));
    v.map(|x| x / g)
}

#[test]
fn the_four_equations_of_frank_hold_for_generated_indices() {
    let rows = rows();
    assert_eq!(
        rows.iter().map(|r| r.equation).collect::<Vec<_>>(),
        [19, 20, 21, 22]
    );
    let mut runner = TestRunner::deterministic();
    let index =
        prop::array::uniform3(-50_i64..=50).prop_filter("not zero", |v| v.iter().any(|&x| x != 0));
    for _ in 0..2000 {
        let [s, t, u] = index.new_tree(&mut runner).unwrap().current();
        let four_plane = [s, t, -s - t, u];
        let four_direction = [s, t, -s - t, u];
        for row in &rows {
            match row.equation {
                19 => {
                    let expected: [i64; 3] = evaluate(row, &four_direction).try_into().unwrap();
                    assert_eq!(
                        Uvtw::new(four_direction).and_then(Uvtw::to_uvw),
                        Uvw(expected).reduced(),
                        "{four_direction:?}"
                    );
                }
                20 => {
                    let expected: [i64; 4] = evaluate(row, &[s, t, u]).try_into().unwrap();
                    assert_eq!(
                        Uvw([s, t, u]).to_uvtw().map(Uvtw::indices),
                        Ok(reduced(expected)),
                        "{s} {t} {u}"
                    );
                }
                21 => {
                    let expected: [i64; 3] = evaluate(row, &four_plane).try_into().unwrap();
                    assert_eq!(Hkil::new(four_plane).map(Hkil::to_hkl), Ok(Hkl(expected)));
                }
                22 => {
                    let expected: [i64; 4] = evaluate(row, &[s, t, u]).try_into().unwrap();
                    assert_eq!(Hkl([s, t, u]).to_hkil().map(Hkil::indices), Ok(expected));
                }
                other => panic!("an unexpected equation {other}"),
            }
        }
    }
}

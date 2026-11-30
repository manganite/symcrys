//! Operations change with the coordinate system as ITA 2016 Chapter 1.5 prints for its worked
//! examples, re-parsed from `references/itc/vol-a-2016-1.5-transformations.md`: the operations of
//! P12₁/c1 under the change to P112₁/a (example 4, p. 89) and the generators of I4₁/amd under the
//! change of origin choice (example 6, p. 90), each pair (W′, w′) exact and unreduced, as printed.

mod common;

use common::markdown::{Document, Section};
use symcrys_next::lattice::CoordinateChange;
use symcrys_next::math::{Matrix, Rational, Vector};
use symcrys_next::op::{AffineOp, NonMagnetic};

fn number(s: &str) -> Rational {
    match s.split_once('/') {
        Some((n, d)) => Rational::new(n.parse().unwrap(), d.parse().unwrap()).unwrap(),
        None => Rational::integer(s.parse().unwrap()).unwrap(),
    }
}

fn vector(s: &str) -> Vector<Rational, 3> {
    let v: Vec<Rational> = s.split_whitespace().map(number).collect();
    Vector::new(v.try_into().unwrap())
}

fn matrix(s: &str) -> Matrix<Rational, 3> {
    let rows: Vec<[Rational; 3]> = s.split(';').map(|r| *vector(r).components()).collect();
    Matrix::new(rows.try_into().unwrap())
}

fn integer_matrix(s: &str) -> Matrix<i64, 3> {
    let rows: Vec<[i64; 3]> = s
        .split(';')
        .map(|r| {
            let v: Vec<i64> = r.split_whitespace().map(|x| x.parse().unwrap()).collect();
            v.try_into().unwrap()
        })
        .collect();
    Matrix::new(rows.try_into().unwrap())
}

/// An operation written `W | w`.
fn operation(s: &str) -> AffineOp<3> {
    let (w, t) = s.split_once('|').expect("W | w");
    AffineOp::new(integer_matrix(w), vector(t), NonMagnetic).unwrap()
}

fn change(section: &Section<'_>) -> CoordinateChange<3> {
    let p = matrix(section.field("P").unwrap());
    let shift = section.field("p").map_or(Vector::zero(), vector);
    CoordinateChange::new(p, shift).unwrap()
}

/// The pairs (old, new) of the table of operations of an example.
fn printed_pairs(section: &Section<'_>) -> Vec<(AffineOp<3>, AffineOp<3>)> {
    let tables = section.tables().unwrap();
    let table = tables
        .iter()
        .find(|t| t.column("Old W | w").is_some())
        .expect("a table of operations");
    let old = table.column_cells("Old W | w").unwrap();
    let new = table.column_cells("New W′ | w′").unwrap();
    old.iter()
        .zip(new)
        .map(|(o, n)| (operation(o), operation(n)))
        .collect()
}

#[test]
fn operations_change_as_printed() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-2016-1.5-transformations.md",
    ));
    let mut checked = 0;
    for number in [4, 6] {
        let section = doc.section(&format!("{number} ")).expect("the example");
        let c = change(&section);
        let pairs = printed_pairs(&section);
        assert_eq!(pairs.len(), 2, "example {number}");
        for (old, new) in pairs {
            assert_eq!(old.transformed(&c), Ok(new), "example {number}: {old:?}");
            // The inverse change takes the printed pair back.
            assert_eq!(
                new.transformed(&c.inverse().unwrap()),
                Ok(old),
                "example {number}: {new:?}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 4);
}

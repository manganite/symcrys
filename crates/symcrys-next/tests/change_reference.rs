//! Changes of coordinates give the results that ITA 2016 Chapter 1.5 prints for its worked examples,
//! re-parsed from `references/itc/vol-a-2016-1.5-transformations.md`: the inverse pair (Q, q),
//! points, Miller indices, the metric tensor, and P as a product. The operations of the examples
//! are changed by the operation type (block 4) and checked there.

mod common;

use common::markdown::{Document, Section};
use symcrys_next::lattice::CoordinateChange;
use symcrys_next::math::{Matrix, Rational, Vector};

fn document() -> Document {
    Document::parse(&common::read(
        "references/itc/vol-a-2016-1.5-transformations.md",
    ))
}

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

fn floats(s: &str) -> Vector<f64, 3> {
    let v: Vec<f64> = s.split_whitespace().map(|x| x.parse().unwrap()).collect();
    Vector::new(v.try_into().unwrap())
}

fn change(section: &Section<'_>) -> CoordinateChange<3> {
    let p = matrix(section.field("P").unwrap());
    let shift = section.field("p").map_or(Vector::zero(), vector);
    CoordinateChange::new(p, shift).unwrap()
}

fn example(doc: &Document, number: u32) -> Section<'_> {
    doc.section(&format!("{number} ")).expect("the example")
}

/// A point reduced to [0, 1).
fn reduced(v: &Vector<Rational, 3>) -> Vector<Rational, 3> {
    v.fract()
}

#[test]
fn the_inverse_pairs_are_those_printed() {
    let doc = document();
    for n in [1, 3, 4, 5] {
        let section = example(&doc, n);
        let (p, q) = (section.field("P").unwrap(), section.field("Q").unwrap());
        let change = CoordinateChange::new(matrix(p), Vector::zero()).unwrap();
        assert_eq!(
            change.inverse().unwrap().linear_part(),
            &matrix(q),
            "example {n}"
        );
    }
    let ge_te = example(&doc, 3);
    let back = change(&ge_te).inverse().unwrap();
    assert_eq!(
        back.origin_shift().exact(),
        Some(&vector(ge_te.field("q").unwrap()))
    );
    // Example 7: rows of Table 1.5.1.1.
    let table = example(&doc, 7)
        .tables()
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    for row in &table.rows {
        let change = CoordinateChange::new(matrix(&row[1]), Vector::zero()).unwrap();
        assert_eq!(
            change.inverse().unwrap().linear_part(),
            &matrix(&row[2]),
            "{}",
            row[0]
        );
    }
}

#[test]
fn points_change_as_printed() {
    let doc = document();
    // Examples 1 and 4: old and new points.
    for n in [1, 4] {
        let section = example(&doc, n);
        let change = change(&section);
        let table = section.tables().unwrap().into_iter().next().unwrap();
        for row in &table.rows {
            assert_eq!(
                change.point(&vector(&row[0])),
                Ok(vector(&row[1])),
                "example {n}"
            );
        }
    }
    // Example 3: GeTe, exact points with an origin shift.
    let ge_te = example(&doc, 3);
    let change3 = change(&ge_te);
    for row in &ge_te.tables().unwrap()[0].rows {
        assert_eq!(
            change3.point(&vector(&row[1])),
            Ok(vector(&row[2])),
            "{}",
            row[0]
        );
    }
}

#[test]
fn the_zircon_coordinates_change_by_the_origin_shift_as_printed() {
    // Example 2: the old positions with the centring (1/2, 1/2, 1/2)+, changed and reduced to
    // [0, 1), are the printed new ones; the oxygen in floating point.
    let doc = document();
    let section = example(&doc, 2);
    let change = change(&section);
    let tables = section.tables().unwrap();
    let (old, new) = (&tables[0], &tables[1]);
    let half = Rational::new(1, 2).unwrap();
    let centring = Vector::new([half; 3]);
    for (o, n) in old.rows.iter().zip(&new.rows) {
        assert_eq!(o[0], n[0]);
        if o[0].starts_with('O') {
            let got = change.point_f64(&floats(&o[1])).unwrap();
            let printed = floats(&n[1]);
            for i in 0..3 {
                let d = (got[i] - printed[i]).rem_euclid(1.0);
                assert!(d < 1e-12 || d > 1.0 - 1e-12, "{} {got:?}", o[0]);
            }
            continue;
        }
        let mut got: Vec<Vector<Rational, 3>> = o[1]
            .split(';')
            .map(vector)
            .flat_map(|x| [x, x.checked_add(&centring).unwrap()])
            .map(|x| reduced(&change.point(&x).unwrap()))
            .collect();
        let mut printed: Vec<Vector<Rational, 3>> = n[1].split(';').map(vector).collect();
        let key = |v: &Vector<Rational, 3>| v.components().map(|x| (x.numer(), x.denom()));
        got.sort_by_key(key);
        printed.sort_by_key(key);
        assert_eq!(got, printed, "{}", o[0]);
    }
}

#[test]
fn the_metric_indices_and_products_change_as_printed() {
    let doc = document();
    // Example 3: G′ = PᵀGP for the cubic metric.
    let ge_te = example(&doc, 3);
    let metric = ge_te.field("Metric").unwrap();
    let parts: Vec<&str> = metric
        .split("= ")
        .skip(1)
        .map(|s| s.split(" (").next().unwrap())
        .collect();
    let (g, printed) = (matrix(parts[0]), matrix(parts[1]));
    let got = change(&ge_te).metric(&g.map(Rational::to_f64)).unwrap();
    assert_eq!(got, printed.map(Rational::to_f64));
    // Example 4: (h k l) becomes (l h k).
    let mono = change(&example(&doc, 4));
    assert!(
        example(&doc, 4)
            .field("Planes")
            .unwrap()
            .contains("(l_b h_b k_b)")
    );
    for hkl in [[1, 2, 3], [-1, 0, 4], [2, -3, -5]] {
        let h = Vector::new(hkl.map(Rational::from));
        let [a, b, c] = hkl;
        assert_eq!(
            mono.plane(&h),
            Ok(Vector::new([c, a, b].map(Rational::from)))
        );
    }
    // Example 5: P = P₁P₂.
    let section = example(&doc, 5);
    let p1 = CoordinateChange::new(matrix(section.field("P1").unwrap()), Vector::zero()).unwrap();
    let p2 = CoordinateChange::new(matrix(section.field("P2").unwrap()), Vector::zero()).unwrap();
    assert_eq!(
        p1.then(&p2).unwrap().linear_part(),
        &matrix(section.field("P").unwrap())
    );
    // Example 3 as well: P = P₁P₂.
    let q1 = CoordinateChange::new(matrix(ge_te.field("P1").unwrap()), Vector::zero()).unwrap();
    let q2 = CoordinateChange::new(matrix(ge_te.field("P2").unwrap()), Vector::zero()).unwrap();
    assert_eq!(
        q1.then(&q2).unwrap().linear_part(),
        &matrix(ge_te.field("P").unwrap())
    );
    // Example 6: x₂ = (x₁, y₁ + 1/4, z₁ − 1/8).
    let zircon = change(&example(&doc, 6));
    let x = vector("1/3 2/5 3/7");
    let expected = vector("1/3 13/20 17/56");
    assert_eq!(zircon.point(&x), Ok(expected));
}

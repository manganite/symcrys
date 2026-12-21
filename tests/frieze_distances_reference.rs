//! The Wyckoff distances of the frieze groups are those to the positions ITC Vol. E (2nd ed.,
//! 2010) prints under "Positions" (Part 2, pp. 32–38), derived here independently of the crate:
//! the point set of a position is the union of its printed coordinates with their translates by
//! n·a, and the distance of a point to it is found by brute force over n, exactly, with of equally
//! near points per coordinate the nearer in the Euclidean norm of the coordinates, then the least
//! by x, then by y (x modulo 1, y as it is); in a basis the least by x, then by y. Per coordinate
//! it is the least of the larger coordinate difference, the distance along a taken to a translate
//! and along b plainly; in a basis the least Euclidean distance. A basis is taken as Table 1.2.1.3
//! (p. 6) restricts the coordinate system: any for the oblique frieze groups, γ = 90° for the
//! rectangular ones.

mod common;

use common::coordinates::coordinates;
use common::frieze::{FRIEZE_GROUPS, pages};
use common::markdown::Document;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::lattices::LatticeBasis;
use symcrys::{CatalogueKey, Error, Matrix, Rational, Vector, WyckoffDistanceOptions};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn add(a: Rational, b: Rational) -> Rational {
    a.checked_add(b).unwrap()
}

fn sub(a: Rational, b: Rational) -> Rational {
    a.checked_sub(b).unwrap()
}

fn mul(a: Rational, b: Rational) -> Rational {
    a.checked_mul(b).unwrap()
}

fn div(a: Rational, b: Rational) -> Rational {
    a.checked_div(b).unwrap()
}

/// A point modulo ℤa: x in [0, 1), y as it is.
fn modulo_a(p: [Rational; 2]) -> [Rational; 2] {
    [p[0].fract(), p[1]]
}

/// What printed coordinates name: a point, a line with x fixed (x = c + n), a line with y fixed
/// (y = c, which has no translate), or the whole plane.
#[derive(Debug, Clone, Copy)]
enum Set {
    Point([Rational; 2]),
    XFixed(Rational),
    YFixed(Rational),
    Plane,
}

fn set(w: &Matrix<i64, 2>, t: &Vector<Rational, 2>) -> Set {
    let [[a, b], [c, d]] = *w.rows();
    match (a != 0 || b != 0, c != 0 || d != 0) {
        (false, false) => Set::Point([t[0], t[1]]),
        (false, true) => Set::XFixed(t[0]),
        (true, false) => Set::YFixed(t[1]),
        // In a frieze group every printed coordinate is a point, a line along an axis or general.
        (true, true) => {
            assert_ne!(a * d - b * c, 0, "a line along no axis");
            Set::Plane
        }
    }
}

/// The printed positions of a page, each a list of its point sets.
fn positions(section: &common::markdown::Section<'_>) -> Vec<(char, Vec<Set>)> {
    let table = section.tables().unwrap().remove(0);
    table
        .rows
        .iter()
        .map(|row| {
            let sets = row[3]
                .split("; ")
                .map(|c| {
                    let (w, t) = coordinates(c);
                    set(&w, &t)
                })
                .collect();
            (row[1].chars().next().unwrap(), sets)
        })
        .collect()
}

/// The translates n·a with |n| ≤ `reach`.
fn translates(reach: i64) -> impl Iterator<Item = Rational> {
    (-reach..=reach).map(|n| Rational::try_from(n).unwrap())
}

/// The least of the candidates (point, distance, tie-break), of equally near ones the least by
/// the tie-break, then the least point by x, then by y, the points modulo ℤa.
fn least(candidates: Vec<([Rational; 2], Rational, Rational)>) -> ([Rational; 2], Rational) {
    candidates
        .into_iter()
        .map(|(p, d, t)| (modulo_a(p), d, t))
        .min_by(|(p, d, t), (q, e, u)| {
            d.cmp(e)
                .then(t.cmp(u))
                .then(p[0].cmp(&q[0]))
                .then(p[1].cmp(&q[1]))
        })
        .map(|(p, d, _)| (p, d))
        .unwrap()
}

/// The distance per coordinate of q to the point sets and the nearest point, by brute force over
/// the translates: to a point the larger coordinate difference, to a line the difference of its
/// fixed coordinate, the other kept.
fn per_coordinate(sets: &[Set], q: [Rational; 2]) -> ([Rational; 2], Rational) {
    // Of points equally near, the nearer in the Euclidean norm of the lattice coordinates.
    let lattice = |p: [Rational; 2]| {
        let (u, v) = (sub(q[0], p[0]), sub(q[1], p[1]));
        add(mul(u, u), mul(v, v))
    };
    let mut candidates = Vec::new();
    for s in sets {
        match *s {
            Set::Plane => candidates.push((q, Rational::ZERO, Rational::ZERO)),
            Set::YFixed(c) => {
                let p = [q[0], c];
                candidates.push((p, sub(q[1], c).abs(), lattice(p)));
            }
            Set::XFixed(c) => {
                for n in translates(6) {
                    let x = add(c, n);
                    let p = [x, q[1]];
                    candidates.push((p, sub(q[0], x).abs(), lattice(p)));
                }
            }
            Set::Point(p) => {
                for n in translates(6) {
                    let x = add(p[0], n);
                    let d = sub(q[0], x).abs().max(sub(q[1], p[1]).abs());
                    candidates.push(([x, p[1]], d, lattice([x, p[1]])));
                }
            }
        }
    }
    least(candidates)
}

/// The basis as rows of the Cartesian components of its columns a and b, exact.
type Basis = [[Rational; 2]; 2];

fn cartesian(m: &Basis, v: [Rational; 2]) -> [Rational; 2] {
    [
        add(mul(m[0][0], v[0]), mul(m[0][1], v[1])),
        add(mul(m[1][0], v[0]), mul(m[1][1], v[1])),
    ]
}

fn dot(u: [Rational; 2], v: [Rational; 2]) -> Rational {
    add(mul(u[0], v[0]), mul(u[1], v[1]))
}

/// The squared Euclidean distance of q to the point sets and the nearest point, by brute force
/// over the translates: to a point p that of B·(q − p), to a line through p along d that of the
/// foot p + d·(u·v)/(v·v), u = B·(q − p), v = B·d.
fn euclidean(sets: &[Set], q: [Rational; 2], m: &Basis, reach: i64) -> ([Rational; 2], Rational) {
    let squared = |p: [Rational; 2]| {
        let u = cartesian(m, [sub(q[0], p[0]), sub(q[1], p[1])]);
        dot(u, u)
    };
    let foot = |p: [Rational; 2], d: [Rational; 2]| {
        let u = cartesian(m, [sub(q[0], p[0]), sub(q[1], p[1])]);
        let v = cartesian(m, d);
        let s = div(dot(u, v), dot(v, v));
        [add(p[0], mul(s, d[0])), add(p[1], mul(s, d[1]))]
    };
    let mut candidates = Vec::new();
    for s in sets {
        match *s {
            Set::Plane => candidates.push((q, Rational::ZERO, Rational::ZERO)),
            Set::YFixed(c) => {
                let f = foot([Rational::ZERO, c], [Rational::ONE, Rational::ZERO]);
                candidates.push((f, squared(f), Rational::ZERO));
            }
            Set::XFixed(c) => {
                for n in translates(reach) {
                    let f = foot([add(c, n), Rational::ZERO], [Rational::ZERO, Rational::ONE]);
                    candidates.push((f, squared(f), Rational::ZERO));
                }
            }
            Set::Point(p) => {
                for n in translates(reach) {
                    let x = [add(p[0], n), p[1]];
                    candidates.push((x, squared(x), Rational::ZERO));
                }
            }
        }
    }
    least(candidates)
}

#[test]
fn a_distance_per_coordinate_is_the_least_over_the_printed_coordinates_and_their_translates() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    let xs = [
        r(-13, 8),
        r(-1, 2),
        r(0, 1),
        r(1, 7),
        r(1, 4),
        r(1, 2),
        r(3, 4),
        r(7, 3),
    ];
    let ys = [r(-5, 2), r(-1, 3), r(0, 1), r(3, 11), r(1, 2), r(7, 3)];
    let mut checked = 0;
    for (group, section) in pages(&document) {
        let setting = group.standard_setting();
        let printed = positions(&section);
        for &x in &xs {
            for &y in &ys {
                let q = [x, y];
                let found = setting.wyckoff_distances(Vector::new(q)).unwrap();
                assert_eq!(found.len(), printed.len(), "{group}");
                for (d, (letter, sets)) in found.iter().zip(&printed) {
                    assert_eq!(d.position.letter(), *letter, "{group}");
                    let (point, distance) = per_coordinate(sets, q);
                    assert_eq!(d.distance, distance, "{group} {letter} {q:?}");
                    assert_eq!(*d.point.components(), point, "{group} {letter} {q:?}");
                    checked += 1;
                }
            }
        }
    }
    // 19 printed positions at 48 points.
    assert_eq!(checked, 19 * 48);
}

/// The restriction Table 1.2.1.3 prints on the conventional coordinate system of each crystal
/// system of the frieze groups: "None" or "γ = 90°".
fn restriction(document: &Document, system: &str) -> String {
    let table = document
        .section("Table 1.2.1.3: classification of the frieze groups, p. 6")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    let column = table
        .column("Restrictions on conventional coordinate system")
        .unwrap();
    table
        .rows
        .iter()
        .find(|row| row[0] == system)
        .map(|row| row[column].clone())
        .unwrap()
}

fn lattice(m: &Basis) -> LatticeBasis<2> {
    LatticeBasis::new(Matrix::new(m.map(|row| row.map(Rational::to_f64)))).unwrap()
}

/// Bases with entries that are binary fractions, exact as doubles: rectangular, and for a frieze
/// group without restriction oblique, once mildly and once so much that the nearest translate of
/// a point lies many periods away in x.
fn bases(unrestricted: bool) -> Vec<Basis> {
    let mut out = vec![[[r(2, 1), r(0, 1)], [r(0, 1), r(3, 4)]]];
    if unrestricted {
        out.push([[r(1, 1), r(5, 4)], [r(0, 1), r(1, 2)]]);
        out.push([[r(1, 2), r(13, 2)], [r(0, 1), r(1, 8)]]);
    }
    out
}

#[test]
fn a_euclidean_distance_is_the_least_over_the_printed_coordinates_and_their_translates() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    // Binary fractions, exact as doubles.
    let xs = [
        r(-13, 8),
        r(-1, 2),
        r(0, 1),
        r(1, 4),
        r(1, 2),
        r(3, 4),
        r(7, 8),
        r(37, 16),
    ];
    let ys = [r(-5, 2), r(-3, 8), r(0, 1), r(1, 4), r(1, 2), r(9, 4)];
    let mut checked = 0;
    for (group, section) in pages(&document) {
        let setting = group.standard_setting();
        let printed = positions(&section);
        let unrestricted = restriction(&document, section.field("System").unwrap()) == "None";
        for m in bases(unrestricted) {
            let options = WyckoffDistanceOptions::default().lattice_basis(lattice(&m));
            for &x in &xs {
                for &y in &ys {
                    let q = [x, y];
                    let found = setting
                        .wyckoff_distances_with(Vector::new(q.map(Rational::to_f64)), options)
                        .unwrap();
                    for (d, (letter, sets)) in found.iter().zip(&printed) {
                        assert_eq!(d.position.letter(), *letter, "{group}");
                        let (point, squared) = euclidean(sets, q, &m, 80);
                        let expected = squared.to_f64().sqrt();
                        assert!(
                            (d.distance - expected).abs() <= 1e-15 * expected,
                            "{group} {letter} {q:?}: {} {expected}",
                            d.distance
                        );
                        assert_eq!(
                            *d.point.components(),
                            point.map(Rational::to_f64),
                            "{group} {letter} {q:?}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    // 19 printed positions in the rectangular basis, the 1 + 3 of p1 and p211 in two oblique ones,
    // at 48 points.
    assert_eq!(checked, (19 + 2 * 4) * 48);
}

#[test]
fn a_basis_is_taken_as_table_1_2_1_3_restricts_the_coordinate_system() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    // γ = 90° and γ = 60°, b = (1/2, √3/2) of length 1.
    let rectangular = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1.5]])).unwrap();
    let oblique = LatticeBasis::new(Matrix::new([[1.0, 0.5], [0.0, 3f64.sqrt() / 2.0]])).unwrap();
    for (group, section) in pages(&document) {
        let setting = group.standard_setting();
        let printed = restriction(&document, section.field("System").unwrap());
        let point = Vector::new([0.1, 0.2]);
        let at = |basis| {
            setting.wyckoff_distances_with(
                point,
                WyckoffDistanceOptions::default().lattice_basis(basis),
            )
        };
        assert!(at(rectangular).is_ok(), "{group}");
        match printed.as_str() {
            "None" => assert!(at(oblique).is_ok(), "{group}"),
            "γ = 90°" => assert!(
                matches!(at(oblique), Err(Error::MetricNotKept { .. })),
                "{group}"
            ),
            other => panic!("{group}: no restriction {other}"),
        }
    }
    assert_eq!(FriezeGroup::ALL.len(), 7);
}

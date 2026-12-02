//! Laws of the symmetry elements of the plane groups, on generated boxes: the elements in a box
//! are exactly the lattice translates, the centred ones included, of the elements modulo the
//! lattice that meet it, counted here by brute force; each rotation point lies in the box and
//! each line meets it.

use proptest::prelude::*;
use symcrys_next::analysis::{PlaneSymmetryElements, SymmetryLine};
use symcrys_next::catalogue::{CatalogueKey, PlaneGroup};
use symcrys_next::lattice::Coordinates;
use symcrys_next::math::{Rational, Vector};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// (−`d_y`, `d_x`)·x for the direction d of a line.
fn across(d: [i64; 2], x: &Vector<Rational, 2>) -> Rational {
    r(-d[1], 1)
        .checked_mul(x[0])
        .unwrap()
        .checked_add(r(d[0], 1).checked_mul(x[1]).unwrap())
        .unwrap()
}

/// The line through `on` with the kind, normal and glide of `line`, written from its point on
/// y = 0, or x = 0 for a line along a.
fn translate(line: &SymmetryLine, on: Vector<Rational, 2>) -> SymmetryLine {
    let d = line.direction().0;
    let c = across(d, &on);
    let point = if d[1] == 0 {
        Vector::new([Rational::ZERO, c.checked_div(r(d[0], 1)).unwrap()])
    } else {
        Vector::new([(-c).checked_div(r(d[1], 1)).unwrap(), Rational::ZERO])
    };
    SymmetryLine {
        location: Coordinates {
            linear: line.location.linear,
            constant: point,
        },
        ..*line
    }
}

/// The elements in the box by brute force: every translate by t + τ, |tᵢ| ≤ 32, beyond the boxes
/// generated (|x| ≤ 30), that meets it.
fn brute_force(
    group: PlaneGroup,
    lower: Vector<Rational, 2>,
    upper: Vector<Rational, 2>,
) -> PlaneSymmetryElements {
    let classes = group.default_setting().symmetry_elements();
    let mut taus = vec![Vector::zero()];
    taus.extend_from_slice(group.centring_translations());
    let mut out = PlaneSymmetryElements::default();
    for t0 in -32..=32 {
        for t1 in -32..=32 {
            for tau in &taus {
                let shift = Vector::new([r(t0, 1), r(t1, 1)]).checked_add(tau).unwrap();
                for p in &classes.rotation_points {
                    let q = p.point.checked_add(&shift).unwrap();
                    let inside = (0..2).all(|k| q[k] >= lower[k] && q[k] <= upper[k]);
                    if inside && !out.rotation_points.iter().any(|x| x.point == q) {
                        out.rotation_points
                            .push(symcrys_next::analysis::RotationPoint { n: p.n, point: q });
                    }
                }
                for l in &classes.lines {
                    let moved = translate(l, l.point().checked_add(&shift).unwrap());
                    let d = l.direction().0;
                    let values: Vec<Rational> = [lower[0], upper[0]]
                        .iter()
                        .flat_map(|&x| {
                            [lower[1], upper[1]].map(|y| across(d, &Vector::new([x, y])))
                        })
                        .collect();
                    let v = across(d, &moved.point());
                    let meets = values.iter().any(|w| *w <= v) && values.iter().any(|w| *w >= v);
                    if meets && !out.lines.contains(&moved) {
                        out.lines.push(moved);
                    }
                }
            }
        }
    }
    out
}

fn coordinate() -> impl Strategy<Value = Rational> {
    (
        -24i64..=24,
        prop::sample::select(vec![1i64, 2, 3, 4, 6, 12]),
    )
        .prop_map(|(n, d)| r(n, d))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn the_elements_in_a_box_are_the_translates_that_meet_it(
        group in prop::sample::select(PlaneGroup::ALL.to_vec()),
        a in prop::array::uniform2(coordinate()),
        size in prop::array::uniform2(prop_oneof![
            Just(r(0, 1)),
            (0i64..=36).prop_map(|n| r(n, 6)),
        ]),
    ) {
        let lower = Vector::new(a);
        let upper = Vector::new([
            a[0].checked_add(size[0]).unwrap(),
            a[1].checked_add(size[1]).unwrap(),
        ]);
        let got = group.default_setting().symmetry_elements_in(lower, upper).unwrap();
        let expected = brute_force(group, lower, upper);
        let mut points: Vec<_> = got.rotation_points.iter().map(|p| (p.point, p.n)).collect();
        let mut want: Vec<_> = expected.rotation_points.iter().map(|p| (p.point, p.n)).collect();
        points.sort_by(|x, y| (x.0[0], x.0[1]).cmp(&(y.0[0], y.0[1])));
        want.sort_by(|x, y| (x.0[0], x.0[1]).cmp(&(y.0[0], y.0[1])));
        prop_assert_eq!(points, want);
        prop_assert_eq!(got.lines.len(), expected.lines.len(), "{:?}", group);
        for line in &got.lines {
            prop_assert!(expected.lines.contains(line), "{:?} {:?}", group, line);
        }
    }
}

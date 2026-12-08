//! Laws of the symmetry elements of the plane and frieze groups, on generated boxes: the elements
//! in a box are exactly the translates, the centred ones included, of the elements modulo the
//! lattice that meet it, counted here by brute force; each rotation point lies in the box and
//! each line meets it.

use proptest::prelude::*;
use symcrys_next::frieze_groups::FriezeGroup;
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::{CatalogueKey, Coordinates, Rational, SymmetryElement, Vector};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// The direction of a line: the column of its parameter.
fn direction(line: &SymmetryElement<2>) -> [i64; 2] {
    let rows = line.location.linear.rows();
    (0..2)
        .map(|j| [rows[0][j], rows[1][j]])
        .find(|d| *d != [0, 0])
        .expect("a line has a direction")
}

/// (−`d_y`, `d_x`)·x for the direction d of a line.
fn across(d: [i64; 2], x: &Vector<Rational, 2>) -> Rational {
    r(-d[1], 1)
        .checked_mul(x[0])
        .unwrap()
        .checked_add(r(d[0], 1).checked_mul(x[1]).unwrap())
        .unwrap()
}

/// The element moved by `shift`: a point moved, a line through its moved point written from its
/// point on y = 0, or x = 0 for a line along a.
fn translate(e: &SymmetryElement<2>, shift: &Vector<Rational, 2>) -> SymmetryElement<2> {
    let on = e.location.constant.checked_add(shift).unwrap();
    if e.dimension() == 0 {
        return SymmetryElement {
            location: Coordinates {
                linear: e.location.linear,
                constant: on,
            },
            ..*e
        };
    }
    let d = direction(e);
    let c = across(d, &on);
    let point = if d[1] == 0 {
        Vector::new([Rational::ZERO, c.checked_div(r(d[0], 1)).unwrap()])
    } else {
        Vector::new([(-c).checked_div(r(d[1], 1)).unwrap(), Rational::ZERO])
    };
    SymmetryElement {
        location: Coordinates {
            linear: e.location.linear,
            constant: point,
        },
        ..*e
    }
}

/// Whether the element meets the box: a point inside it, a line through it.
fn meets(e: &SymmetryElement<2>, lower: &Vector<Rational, 2>, upper: &Vector<Rational, 2>) -> bool {
    let p = e.location.constant;
    if e.dimension() == 0 {
        return (0..2).all(|k| p[k] >= lower[k] && p[k] <= upper[k]);
    }
    let d = direction(e);
    let values: Vec<Rational> = [lower[0], upper[0]]
        .iter()
        .flat_map(|&x| [lower[1], upper[1]].map(|y| across(d, &Vector::new([x, y]))))
        .collect();
    let v = across(d, &p);
    values.iter().any(|w| *w <= v) && values.iter().any(|w| *w >= v)
}

/// The elements in the box by brute force: every translate by t + τ, |tᵢ| ≤ 32, beyond the boxes
/// generated (|x| ≤ 30), that meets it; t along a only where the lattice is ℤa.
fn brute_force(
    elements: &[SymmetryElement<2>],
    centring: &[Vector<Rational, 2>],
    periodic_b: bool,
    lower: Vector<Rational, 2>,
    upper: Vector<Rational, 2>,
) -> Vec<SymmetryElement<2>> {
    let mut taus = vec![Vector::zero()];
    taus.extend_from_slice(centring);
    let b = if periodic_b { 32 } else { 0 };
    let mut out: Vec<SymmetryElement<2>> = Vec::new();
    for t0 in -32..=32 {
        for t1 in -b..=b {
            for tau in &taus {
                let shift = Vector::new([r(t0, 1), r(t1, 1)]).checked_add(tau).unwrap();
                for e in elements {
                    let moved = translate(e, &shift);
                    if meets(&moved, &lower, &upper) && !out.contains(&moved) {
                        out.push(moved);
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

fn size() -> impl Strategy<Value = Rational> {
    prop_oneof![Just(r(0, 1)), (0i64..=36).prop_map(|n| r(n, 6))]
}

fn corners(a: [Rational; 2], size: [Rational; 2]) -> (Vector<Rational, 2>, Vector<Rational, 2>) {
    let upper = Vector::new([
        a[0].checked_add(size[0]).unwrap(),
        a[1].checked_add(size[1]).unwrap(),
    ]);
    (Vector::new(a), upper)
}

fn same(got: &[SymmetryElement<2>], expected: &[SymmetryElement<2>]) -> Result<(), TestCaseError> {
    prop_assert_eq!(got.len(), expected.len());
    for e in got {
        prop_assert!(expected.contains(e), "{:?}", e);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn the_elements_in_a_box_are_the_translates_that_meet_it(
        group in prop::sample::select(PlaneGroup::ALL.to_vec()),
        a in prop::array::uniform2(coordinate()),
        size in prop::array::uniform2(size()),
    ) {
        let (lower, upper) = corners(a, size);
        let setting = group.default_setting();
        let got = setting.symmetry_elements_in(lower, upper).unwrap();
        let expected = brute_force(
            setting.symmetry_elements(),
            group.centring_translations(),
            true,
            lower,
            upper,
        );
        same(&got, &expected)?;
    }

    #[test]
    fn the_elements_of_a_frieze_group_in_a_box_are_the_translates_along_a_that_meet_it(
        group in prop::sample::select(FriezeGroup::ALL.to_vec()),
        a in prop::array::uniform2(coordinate()),
        size in prop::array::uniform2(size()),
    ) {
        let (lower, upper) = corners(a, size);
        let setting = group.default_setting();
        let got = setting.symmetry_elements_in(lower, upper).unwrap();
        let expected = brute_force(setting.symmetry_elements(), &[], false, lower, upper);
        same(&got, &expected)?;
    }
}

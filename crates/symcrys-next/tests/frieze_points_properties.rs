//! The points of a frieze group obey the laws of a group acting on the plane modulo ℤa: the orbit
//! and the site symmetry of a point have the order of the group as product, the site symmetry of an
//! image is the conjugate of that of the point, every point of an orbit lies in the same Wyckoff
//! position, a translation along a changes nothing, and the site symmetry is that found by brute
//! force modulo ℤa. A point in floating point is set onto its position by less than the tolerance,
//! along a modulo 1 and along b plainly, and a larger tolerance never gives a less special
//! position.

use proptest::prelude::*;
use symcrys_next::catalogue::{CatalogueKey, FriezeGroup};
use symcrys_next::math::{Rational, Vector};
use symcrys_next::op::AffineOp;
use symcrys_next::tolerances::{Points, Tolerance};

fn group() -> impl Strategy<Value = FriezeGroup> {
    (0..FriezeGroup::ALL.len()).prop_map(|i| FriezeGroup::ALL[i])
}

/// Exact points with small denominators, so that many lie on rotation points and mirror lines.
fn exact_point() -> impl Strategy<Value = Vector<Rational, 2>> {
    (1..=24_i64, -48..=48_i64, -48..=48_i64).prop_map(|(d, x, y)| {
        Vector::new([Rational::new(x, d).unwrap(), Rational::new(y, d).unwrap()])
    })
}

/// Whether two operations are equal modulo ℤa: their translations differ by an integer along a and
/// not at all along b.
fn equal_modulo_a(a: &AffineOp<2>, b: &AffineOp<2>) -> bool {
    let d = a
        .translation_part()
        .checked_sub(b.translation_part())
        .unwrap();
    a.linear_part() == b.linear_part() && d[0].is_integer() && d[1] == Rational::ZERO
}

fn index_of(ops: &[AffineOp<2>], op: &AffineOp<2>) -> usize {
    ops.iter()
        .position(|o| equal_modulo_a(o, op))
        .expect("a product of operations of a group is one of them modulo the lattice")
}

/// The operations that map x onto itself modulo ℤa, found by applying each.
fn fixing(ops: &[AffineOp<2>], x: &Vector<Rational, 2>) -> Vec<usize> {
    (0..ops.len())
        .filter(|&i| {
            let d = ops[i].point(x).unwrap().checked_sub(x).unwrap();
            d[0].is_integer() && d[1] == Rational::ZERO
        })
        .collect()
}

/// The distance per coordinate modulo ℤa: along a to the nearest translate, along b plainly.
fn apart(p: &Vector<f64, 2>, q: &Vector<f64, 2>) -> f64 {
    let d = p[0] - q[0];
    (d - d.round()).abs().max((p[1] - q[1]).abs())
}

fn orbit_and_site_symmetry_divide_the_group(g: FriezeGroup, x: Vector<Rational, 2>) {
    let s = g.default_setting();
    let site = s.site_symmetry(x).unwrap();
    let orbit = s.orbit(x).unwrap();
    assert_eq!(orbit.len() * site.operations.len(), s.operations().len());
    assert_eq!(orbit.len(), site.multiplicity);
    assert_eq!(
        s.wyckoff_position(x).unwrap().multiplicity(),
        site.multiplicity
    );
    assert_eq!(site.operations, fixing(s.operations(), &x), "{g} {x:?}");
}

fn the_site_symmetry_of_an_image_is_the_conjugate(g: FriezeGroup, x: Vector<Rational, 2>) {
    let s = g.default_setting();
    let ops = s.operations();
    let site = s.site_symmetry(x).unwrap();
    let position = s.wyckoff_position(x).unwrap();
    for entry in s.orbit(x).unwrap() {
        let h = &ops[entry.operations[0]];
        let inverse = h.inverse().unwrap();
        let mut conjugate: Vec<usize> = site
            .operations
            .iter()
            .map(|&i| index_of(ops, &h.compose(&ops[i]).unwrap().compose(&inverse).unwrap()))
            .collect();
        conjugate.sort_unstable();
        assert_eq!(s.site_symmetry(entry.image).unwrap().operations, conjugate);
        assert_eq!(s.wyckoff_position(entry.image).unwrap(), position);
        // The image is the operation applied, modulo ℤa.
        let image = h.point(&site.point).unwrap();
        assert!(image[0].checked_sub(entry.image[0]).unwrap().is_integer());
        assert_eq!(image[1], entry.image[1]);
    }
}

fn a_point_is_set_onto_its_position_by_less_than_the_tolerance(
    g: FriezeGroup,
    point: Vector<f64, 2>,
    t: f64,
) {
    let s = g.default_setting();
    let tolerance = Tolerance::<Points>::new(t).unwrap();
    let site = s.site_symmetry_with(point, tolerance).unwrap();
    assert!(apart(&site.point, &point) < t + 1e-15, "{g} {point:?}");
    assert!((0.0..1.0).contains(&site.point[0]));
    for (&i, shift) in site.operations.iter().zip(&site.translations) {
        assert_eq!(shift[1], 0);
        let image = s.operations()[i].point_f64(&site.point).unwrap();
        #[allow(clippy::cast_precision_loss)]
        let moved = image[0] + shift[0] as f64;
        assert!((moved - site.point[0]).abs() < 1e-12);
        assert!((image[1] - site.point[1]).abs() < 1e-12);
    }
    let orbit = s.orbit_with(point, tolerance).unwrap();
    assert_eq!(orbit.len(), site.multiplicity);
    assert_eq!(orbit[0].image, site.point);
    assert_eq!(
        s.wyckoff_position_with(point, tolerance)
            .unwrap()
            .multiplicity(),
        site.multiplicity
    );
}

proptest! {
    #[test]
    fn orbit_and_site_symmetry_divide_the_group_as_brute_force_finds(
        g in group(),
        x in exact_point(),
    ) {
        orbit_and_site_symmetry_divide_the_group(g, x);
    }

    #[test]
    fn the_site_symmetry_of_an_image_is_the_conjugate_of_that_of_the_point(
        g in group(),
        x in exact_point(),
    ) {
        the_site_symmetry_of_an_image_is_the_conjugate(g, x);
    }

    #[test]
    fn a_translation_along_a_changes_nothing(
        g in group(),
        x in exact_point(),
        shift in -3..=3_i32,
    ) {
        let s = g.default_setting();
        let moved = x
            .checked_add(&Vector::new([Rational::from(shift), Rational::ZERO]))
            .unwrap();
        prop_assert_eq!(s.site_symmetry(moved).unwrap(), s.site_symmetry(x).unwrap());
        prop_assert_eq!(s.orbit(moved).unwrap(), s.orbit(x).unwrap());
    }

    #[test]
    fn a_point_in_floating_point_is_set_onto_its_position_by_less_than_the_tolerance(
        g in group(),
        p in (-2.0..2.0_f64, -2.0..2.0_f64),
        t in 1e-9..0.2_f64,
    ) {
        a_point_is_set_onto_its_position_by_less_than_the_tolerance(g, Vector::new([p.0, p.1]), t);
    }

    #[test]
    fn a_larger_tolerance_never_gives_a_less_special_position(
        g in group(),
        p in (0.0..1.0_f64, -0.5..0.5_f64),
        t in 1e-6..0.1_f64,
        factor in 1.0..4.0_f64,
    ) {
        let s = g.default_setting();
        let point = Vector::new([p.0, p.1]);
        let small = Tolerance::<Points>::new(t).unwrap();
        let large = Tolerance::<Points>::new(t * factor).unwrap();
        prop_assert!(
            s.wyckoff_position_with(point, large).unwrap().multiplicity()
                <= s.wyckoff_position_with(point, small).unwrap().multiplicity()
        );
    }
}

#[test]
fn an_exact_point_in_floating_point_is_decided_as_the_exact_point_at_any_tolerance() {
    // The points k/8, l/8 are binary fractions, exact in f64: at the least normal tolerance and at
    // the default the answer is that of the exact point.
    let tiny = Tolerance::<Points>::new(f64::MIN_POSITIVE).unwrap();
    for &g in FriezeGroup::ALL {
        let s = g.default_setting();
        for k in -8..16 {
            for l in -8..8 {
                let exact =
                    Vector::new([Rational::new(k, 8).unwrap(), Rational::new(l, 8).unwrap()]);
                #[allow(clippy::cast_precision_loss)]
                let float = Vector::new([k as f64 / 8.0, l as f64 / 8.0]);
                let expected = s.site_symmetry(exact).unwrap().operations;
                assert_eq!(
                    s.site_symmetry_with(float, tiny).unwrap().operations,
                    expected
                );
                assert_eq!(
                    s.site_symmetry(float).unwrap().operations,
                    expected,
                    "{g} {float:?}"
                );
            }
        }
    }
}

//! The points of a plane group obey the laws of a group acting on the plane modulo ℤ²: the orbit
//! and the site symmetry of a point have the order of the group as product, the site symmetry of an
//! image is the conjugate of that of the point, every point of an orbit lies in the same Wyckoff
//! position, and a lattice translation of the point changes nothing. A point in floating point is
//! set onto its position by less than the tolerance, and a larger tolerance never gives a less
//! special position; one within rounding of the tolerance from an element is decided exactly.

use proptest::prelude::*;
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::{AffineOp, CatalogueKey, Points, Rational, Tolerance, Vector};

fn group() -> impl Strategy<Value = PlaneGroup> {
    (0..PlaneGroup::ALL.len()).prop_map(|i| PlaneGroup::ALL[i])
}

/// Exact points with small denominators, so that many lie on rotation points and mirror lines.
fn exact_point() -> impl Strategy<Value = Vector<Rational, 2>> {
    (1..=24_i64, -48..=48_i64, -48..=48_i64).prop_map(|(d, x, y)| {
        Vector::new([Rational::new(x, d).unwrap(), Rational::new(y, d).unwrap()])
    })
}

/// Whether two operations are equal modulo the lattice.
fn equal_modulo_lattice(a: &AffineOp<2>, b: &AffineOp<2>) -> bool {
    a.linear_part() == b.linear_part()
        && a.translation_part()
            .checked_sub(b.translation_part())
            .unwrap()
            .components()
            .iter()
            .all(|t| t.is_integer())
}

fn index_of(ops: &[AffineOp<2>], op: &AffineOp<2>) -> usize {
    ops.iter()
        .position(|o| equal_modulo_lattice(o, op))
        .expect("a product of operations of a group is one of them modulo the lattice")
}

/// The larger of the distances of the coordinates modulo the lattice.
fn apart(p: &Vector<f64, 2>, q: &Vector<f64, 2>) -> f64 {
    (0..2)
        .map(|k| {
            let d = p[k] - q[k];
            (d - d.round()).abs()
        })
        .fold(0.0, f64::max)
}

proptest! {
    #[test]
    fn orbit_and_site_symmetry_divide_the_group(g in group(), x in exact_point()) {
        let s = g.default_setting();
        let site = s.site_symmetry(x).unwrap();
        let orbit = s.orbit(x).unwrap();
        prop_assert_eq!(orbit.len() * site.operations.len(), s.operations().len());
        prop_assert_eq!(orbit.len(), site.multiplicity);
        prop_assert_eq!(s.wyckoff_position(x).unwrap().multiplicity(), site.multiplicity);
    }

    #[test]
    fn the_site_symmetry_of_an_image_is_the_conjugate(g in group(), x in exact_point()) {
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
            prop_assert_eq!(&s.site_symmetry(entry.image).unwrap().operations, &conjugate);
            prop_assert_eq!(s.wyckoff_position(entry.image).unwrap(), position);
        }
    }

    #[test]
    fn a_lattice_translation_changes_nothing(
        g in group(),
        x in exact_point(),
        shift in (-3..=3_i32, -3..=3_i32),
    ) {
        let s = g.default_setting();
        let moved = x
            .checked_add(&Vector::new([Rational::from(shift.0), Rational::from(shift.1)]))
            .unwrap();
        prop_assert_eq!(s.site_symmetry(moved).unwrap(), s.site_symmetry(x).unwrap());
        prop_assert_eq!(s.orbit(moved).unwrap(), s.orbit(x).unwrap());
    }

    #[test]
    fn a_point_is_set_onto_its_position_by_less_than_the_tolerance(
        g in group(),
        p in (-2.0..2.0_f64, -2.0..2.0_f64),
        t in 1e-9..0.2_f64,
    ) {
        let s = g.default_setting();
        let point = Vector::new([p.0, p.1]);
        let tolerance = Tolerance::<Points>::new(t).unwrap();
        let site = s.site_symmetry_with(point, tolerance).unwrap();
        prop_assert!(apart(&site.point, &point) < t + 1e-15);
        for k in 0..2 {
            prop_assert!((0.0..1.0).contains(&site.point[k]));
        }
        for (&i, shift) in site.operations.iter().zip(&site.translations) {
            let image = s.operations()[i].point_f64(&site.point).unwrap();
            for k in 0..2 {
                #[allow(clippy::cast_precision_loss)]
                let moved = image[k] + shift[k] as f64;
                prop_assert!((moved - site.point[k]).abs() < 1e-12);
            }
        }
        let orbit = s.orbit_with(point, tolerance).unwrap();
        prop_assert_eq!(orbit.len(), site.multiplicity);
        prop_assert_eq!(&orbit[0].image, &site.point);
    }

    #[test]
    fn a_larger_tolerance_never_gives_a_less_special_position(
        g in group(),
        p in (0.0..1.0_f64, 0.0..1.0_f64),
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
fn a_point_within_rounding_of_its_tolerance_from_a_mirror_line_lies_on_it() {
    // In p4gm the point 0.50008,0.00006, as the binary numbers given, lies 10⁻⁵ minus about 10⁻¹⁷
    // from the mirror line x,x+1/2, per coordinate: on it at the tolerance 10⁻⁵, in the position
    // c of multiplicity 4, decided exactly.
    let s = PlaneGroup::P4gm.default_setting();
    let t = Tolerance::<Points>::new(1e-5).unwrap();
    let x = Vector::new([0.50008, 0.00006]);
    let c = s
        .wyckoff_distances(x)
        .unwrap()
        .into_iter()
        .find(|d| d.position.letter() == 'c')
        .unwrap();
    assert!(
        c.distance < 1e-5 && 1e-5 - c.distance < 1e-16,
        "{}",
        c.distance
    );
    assert_eq!(s.wyckoff_position_with(x, t).unwrap().letter(), 'c');
    assert_eq!(s.site_symmetry_with(x, t).unwrap().multiplicity, 4);
    assert_eq!(s.orbit_with(x, t).unwrap().len(), 4);
}

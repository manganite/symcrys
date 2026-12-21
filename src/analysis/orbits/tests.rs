//! The orbit and the site symmetry of a direction fit together, and bad input is refused.

use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup};
use crate::math::Rational;
use crate::tolerances::{CRYSTAL_CLASS_ORDER, LINE_POINT_GROUP_ORDER};

#[test]
fn the_orbit_and_the_site_symmetry_fit_together_for_every_setting() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for d in [[3, 2, 1], [1, 1, 0], [0, 0, 1], [1, -1, 2]] {
                let site = s.site_symmetry(Uvw(d)).unwrap();
                let orbit = s.orbit(Uvw(d)).unwrap();
                assert_eq!(orbit.len(), site.multiplicity, "{group:?}");
                assert_eq!(orbit.len() * site.operations.len(), group.order());
                assert_eq!(orbit[0].image, Uvw(d));
                assert_eq!(orbit[0].operations, site.operations);
                let face = s.site_symmetry(Hkl(d)).unwrap();
                assert_eq!(s.orbit(Hkl(d)).unwrap().len(), face.multiplicity);
                // A point group has a lattice of rank 0: every translation is zero.
                for (operations, translations) in [
                    (&site.operations, &site.translations),
                    (&face.operations, &face.translations),
                ] {
                    assert_eq!(translations.len(), operations.len());
                    assert!(translations.iter().all(Vector::is_zero), "{group:?}");
                }
            }
        }
    }
}

#[test]
fn a_face_and_a_direction_differ_in_hexagonal_axes() {
    // Under the threefold rotation of 3, [100] goes to [010], (100) to (-110).
    let s = CrystalClass::_3.standard_setting();
    let directions: Vec<Uvw<3>> = s
        .orbit(Uvw([1, 0, 0]))
        .unwrap()
        .into_iter()
        .map(|e| e.image)
        .collect();
    let faces: Vec<Hkl<3>> = s
        .orbit(Hkl([1, 0, 0]))
        .unwrap()
        .into_iter()
        .map(|e| e.image)
        .collect();
    assert_eq!(directions[1], Uvw([0, 1, 0]));
    assert_eq!(faces[1], Hkl([-1, 1, 0]));
}

#[test]
fn the_zero_vector_and_an_index_without_negation_are_refused() {
    let s = CrystalClass::MBar3M.standard_setting();
    assert!(matches!(
        s.site_symmetry(Uvw([0, 0, 0])),
        Err(Error::ZeroVector { .. })
    ));
    assert!(matches!(
        s.orbit(Hkl([0, 0, 0])),
        Err(Error::ZeroVector { .. })
    ));
    assert!(matches!(
        s.orbit(Uvw([i64::MIN, 0, 0])),
        Err(Error::Overflow { .. })
    ));
    // A component near the end of the range whose images fit, in the orbit, and the point of
    // such components in its Wyckoff position.
    let big = s.orbit(Uvw([i64::MAX, 0, 0])).unwrap();
    assert_eq!(big.len(), 6);
    let point = [i64::MAX, 1, 0].map(|x| Rational::try_from(x).unwrap());
    let hk0 = s.wyckoff_position(Vector::new(point)).unwrap();
    assert_eq!(hk0.letter(), 'd');
}

#[test]
fn the_site_symmetry_is_decided_where_an_image_would_not_fit() {
    // Under the sixfold rotation of 6, [x, -1, 0] goes to [x + 1, x, 0]: beyond the range for
    // x = i64::MAX, but only the identity fixes it.
    let s = CrystalClass::_6.standard_setting();
    let site = s.site_symmetry(Uvw([i64::MAX, -1, 0])).unwrap();
    assert_eq!(
        (site.operations, site.multiplicity, site.is_general),
        (vec![0], 6, true)
    );
    assert!(matches!(
        s.orbit(Uvw([i64::MAX, -1, 0])),
        Err(Error::Overflow {
            operation: "Setting::orbit"
        })
    ));
}

#[test]
fn the_display_writes_the_indices_as_ita_does() {
    assert_eq!(Uvw([1, -1, 0]).to_string(), "[1-10]");
    assert_eq!(Hkl([1, 1, -2]).to_string(), "(11-2)");
    assert_eq!(Uvw([10, -1, 0]).to_string(), "[10,-1,0]");
    for d in [
        [1, -1, 0],
        [10, -1, 0],
        [-3, 0, 12],
        [i64::MAX, -i64::MAX, 0],
    ] {
        assert_eq!(Uvw(d).to_string().parse::<Uvw<3>>(), Ok(Uvw(d)));
        assert_eq!(Hkl(d).to_string().parse::<Hkl<3>>(), Ok(Hkl(d)));
    }
    assert_eq!("[1 -1 0]".parse::<Uvw<3>>(), Ok(Uvw([1, -1, 0])));
    for bad in [
        "[11]",
        "(1-10)",
        "[1--10]",
        "[1-]",
        "[1,2]",
        "110",
        "[1,2,x]",
        "[-9223372036854775808,0,0]",
    ] {
        assert!(bad.parse::<Uvw<3>>().is_err(), "{bad}");
    }
}

fn images<D>(orbit: Vec<OrbitEntry<D>>) -> Vec<D> {
    orbit.into_iter().map(|e| e.image).collect()
}

#[test]
fn the_directions_and_edges_of_the_plane_are_decided_by_the_same_rule() {
    use crate::catalogue::PlanePointGroup;
    // In 3: [10] goes to [01] and [-1-1]; the edge (10) to (-11) and (0-1), as W⁻ᵀ carries it.
    let group = PlanePointGroup::_3.standard_setting().operations();
    assert_eq!(
        images(orbit(group, Uvw([1, 0])).unwrap()),
        [Uvw([1, 0]), Uvw([0, 1]), Uvw([-1, -1])]
    );
    assert_eq!(
        images(orbit(group, Hkl([1, 0])).unwrap()),
        [Hkl([1, 0]), Hkl([-1, 1]), Hkl([0, -1])]
    );
    // In 4mm the direction [11] lies on a mirror line, and so does the edge (11).
    let group = PlanePointGroup::_4Mm.standard_setting().operations();
    let direction = site_symmetry(group, Uvw([1, 1])).unwrap();
    let edge = site_symmetry(group, Hkl([1, 1])).unwrap();
    for (operations, multiplicity, is_general) in [
        (
            &direction.operations,
            direction.multiplicity,
            direction.is_general,
        ),
        (&edge.operations, edge.multiplicity, edge.is_general),
    ] {
        assert_eq!((operations.len(), multiplicity), (2, 4));
        assert!(!is_general);
    }
    assert!(matches!(
        site_symmetry(group, Uvw([0, 0])),
        Err(Error::ZeroVector { .. })
    ));
    assert!(matches!(
        orbit(group, Hkl([i64::MIN, 1])),
        Err(Error::Overflow { .. })
    ));
    // [21] in 4mm lies in the general position.
    let general = site_symmetry(group, Uvw([2, 1])).unwrap();
    assert_eq!(
        (general.operations, general.multiplicity, general.is_general),
        (vec![0], 8, true)
    );
    assert_eq!(orbit(group, Uvw([2, 1])).unwrap().len(), 8);
    // Under the threefold rotation of 3, [x, -x] goes to [x, 2x]: beyond the range for
    // x = i64::MAX, while its site symmetry is still decided.
    let group = PlanePointGroup::_3.standard_setting().operations();
    let far = Uvw([i64::MAX, -i64::MAX]);
    assert_eq!(site_symmetry(group, far).unwrap().multiplicity, 3);
    assert!(matches!(orbit(group, far), Err(Error::Overflow { .. })));
}

#[test]
fn the_zero_vector_is_no_direction_and_no_edge_of_a_plane_point_group() {
    use crate::catalogue::PlanePointGroup;
    for &group in PlanePointGroup::ALL {
        let s = group.standard_setting();
        assert!(matches!(
            s.site_symmetry(Uvw([0, 0])),
            Err(Error::ZeroVector { .. })
        ));
        assert!(matches!(
            s.orbit(Hkl([0, 0])),
            Err(Error::ZeroVector { .. })
        ));
    }
}

/// Checks the point group of the site of `d` in the magnetic setting `s`: its change carries the
/// standard setting onto the operations of the site, time reversal included, and time reversal
/// dropped it is the point group of the site in the family group F.
fn check_magnetic_site<D: Direction<3>>(s: Setting<MagneticPointGroup>, d: D) {
    let site = s.site_symmetry(d).unwrap();
    let found = site.point_group().unwrap();
    let standard = found.key().standard_setting();
    assert_eq!(standard.operations().len(), site.group.len(), "{s:?} {d:?}");
    for (op, &j) in site.group.iter().zip(found.correspondence()) {
        let carried = standard.operations()[j].transformed(found.change_from_standard());
        assert_eq!(carried.unwrap(), *op, "{s:?} {d:?}");
    }
    let of_family = s.family_group_map().setting().site_symmetry(d).unwrap();
    let key = of_family.point_group().unwrap().key();
    assert_eq!(found.key().crystal_class(), key, "{s:?} {d:?}");
}

#[test]
fn the_point_group_of_a_site_of_every_magnetic_setting_is_carried_onto_its_operations() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for d in [
                [3, 2, 1],
                [1, 1, 0],
                [0, 0, 1],
                [1, -1, 2],
                [1, 0, 0],
                [1, 1, 1],
            ] {
                check_magnetic_site(s, Uvw(d));
                check_magnetic_site(s, Hkl(d));
            }
        }
    }
}

#[test]
fn a_site_symmetry_whose_operations_are_no_group_is_refused() {
    let s = CrystalClass::Mmm.standard_setting();
    let mut site = s.site_symmetry(Hkl([0, 0, 1])).unwrap();
    // The identity removed.
    let _ = site.group.remove(0);
    assert!(matches!(
        site.point_group(),
        Err(Error::NotGroup {
            group_defect: crate::error::GroupDefect::IdentityMissing,
            ..
        })
    ));
    // Beyond the largest order of a crystal class, the family of its point group.
    site.group = vec![PointOp::identity(); CRYSTAL_CLASS_ORDER + 1];
    assert!(matches!(
        site.point_group(),
        Err(Error::OrderExceeded {
            bound: CRYSTAL_CLASS_ORDER,
            ..
        })
    ));
    // A site of the line is bounded by the order of a point group of one dimension.
    let line = crate::catalogue::LinePointGroup::M.standard_setting();
    let mut site = line.site_symmetry(Uvw([1])).unwrap();
    site.group = vec![PointOp::identity(); LINE_POINT_GROUP_ORDER + 1];
    assert!(matches!(
        site.point_group(),
        Err(Error::OrderExceeded {
            bound: LINE_POINT_GROUP_ORDER,
            ..
        })
    ));
}

#[test]
fn a_translation_part_of_a_site_symmetry_group_that_does_not_fit_is_an_overflow() {
    use crate::op::{AffineOp, NonMagnetic};
    // w = 2⁶³ − 1, the largest numerator of a `Rational`; w + 1 does not fit.
    let w = Rational::try_from(i64::MAX).unwrap();
    let op = AffineOp::new(
        crate::math::Matrix::new([[-1]]),
        Vector::new([w]),
        NonMagnetic,
    )
    .unwrap();
    assert!(matches!(
        op.translated(&Vector::new([1])),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        SiteSymmetry::new(
            Vector::new([Rational::ZERO]),
            &[op],
            1,
            vec![0],
            vec![Vector::new([1])],
            false
        ),
        Err(Error::Overflow { .. })
    ));
    // w − 1 fits.
    let back = op.translated(&Vector::new([-1])).unwrap();
    assert_eq!(
        back.translation_part(),
        &Vector::new([Rational::try_from(i64::MAX - 1).unwrap()])
    );
}

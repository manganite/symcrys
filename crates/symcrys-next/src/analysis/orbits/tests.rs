//! The orbit and the site symmetry of a direction fit together, and bad input is refused.

use super::*;
use crate::catalogue::CatalogueKey;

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
            }
        }
    }
}

#[test]
fn a_face_and_a_direction_differ_in_hexagonal_axes() {
    // Under the threefold rotation of 3, [100] goes to [010], (100) to (-110).
    let s = CrystalClass::_3.default_setting();
    let directions: Vec<Uvw> = s
        .orbit(Uvw([1, 0, 0]))
        .unwrap()
        .into_iter()
        .map(|e| e.image)
        .collect();
    let faces: Vec<Hkl> = s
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
    let s = CrystalClass::MBar3M.default_setting();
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
    // A component near the end of the range whose image fits.
    let big = s.orbit(Uvw([i64::MAX, 0, 0])).unwrap();
    assert_eq!(big.len(), 6);
}

#[test]
fn the_display_writes_the_indices_as_ita_does() {
    assert_eq!(Uvw([1, -1, 0]).to_string(), "[1-10]");
    assert_eq!(Hkl([1, 1, -2]).to_string(), "(11-2)");
    assert_eq!(Uvw([10, -1, 0]).to_string(), "[10,-1,0]");
}

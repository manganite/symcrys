//! Laws of orbits and site symmetries, on generated directions and faces in every setting of every
//! magnetic point group (the crystal classes among them): |orbit| · |site symmetry| = |G|; the
//! orbit of any of its directions is the same set, with a site symmetry of the same order; the
//! operations of the entries partition the group; and input near the end of the integer range
//! gives a result or an overflow, never a panic.

use proptest::prelude::*;
use symcrys_next::Error;
use symcrys_next::analysis::Direction;
use symcrys_next::catalogue::{CatalogueKey, MagneticPointGroup, Setting};
use symcrys_next::lattice::{Hkl, Uvw};

fn settings() -> Vec<Setting<MagneticPointGroup>> {
    MagneticPointGroup::ALL
        .iter()
        .flat_map(|g| g.settings().iter().copied())
        .collect()
}

fn laws<D: Direction + Ord>(s: Setting<MagneticPointGroup>, d: D) {
    let order = s.operations().len();
    let site = s.site_symmetry(d).unwrap();
    let orbit = s.orbit(d).unwrap();
    assert_eq!(orbit.len() * site.operations.len(), order);
    let mut covered: Vec<usize> = orbit
        .iter()
        .flat_map(|e| e.operations.iter().copied())
        .collect();
    covered.sort_unstable();
    assert_eq!(covered, (0..order).collect::<Vec<_>>());
    let mut images: Vec<D> = orbit.iter().map(|e| e.image).collect();
    images.sort();
    for e in &orbit {
        let mut again: Vec<D> = s.orbit(e.image).unwrap().iter().map(|x| x.image).collect();
        again.sort();
        assert_eq!(again, images);
        assert_eq!(
            s.site_symmetry(e.image).unwrap().operations.len(),
            site.operations.len()
        );
    }
}

proptest! {
    #[test]
    fn orbits_and_site_symmetries_obey_their_laws(
        index in 0usize..256,
        v in prop::array::uniform3(-6i64..=6),
    ) {
        prop_assume!(v != [0, 0, 0]);
        let all = settings();
        let s = all[index % all.len()];
        laws(s, Uvw(v));
        laws(s, Hkl(v));
    }

    #[test]
    fn large_components_give_a_result_or_an_overflow(
        index in 0usize..256,
        v in prop::array::uniform3(prop_oneof![Just(i64::MAX), Just(i64::MIN + 1), Just(i64::MIN), -3i64..=3]),
    ) {
        prop_assume!(v != [0, 0, 0]);
        let all = settings();
        let s = all[index % all.len()];
        for result in [s.orbit(Uvw(v)).map(|o| o.len()), s.orbit(Hkl(v)).map(|o| o.len())] {
            match result {
                Ok(n) => prop_assert!(n >= 1),
                Err(e) => prop_assert!(matches!(e, Error::Overflow { .. }), "{e}"),
            }
        }
    }
}

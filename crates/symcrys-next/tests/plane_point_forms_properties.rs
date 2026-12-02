//! Laws of the directions and edges of the plane point groups, on generated input in every setting:
//! |orbit| · |site symmetry| = |G|; the operations of the entries partition the group; every image
//! lies in the same Wyckoff position, whose multiplicity is that of the site symmetry; a multiple
//! of a direction lies in its position; the first doublet and the first edge of a position lie in
//! it; and input near the end of the integer range gives a result or an overflow, never a panic.

use proptest::prelude::*;
use symcrys_next::Error;
use symcrys_next::analysis::Direction;
use symcrys_next::catalogue::{CatalogueKey, PlanePointGroup, Setting};
use symcrys_next::lattice::indices::MillerValues;
use symcrys_next::lattice::{Hkl, Uvw};
use symcrys_next::math::Vector;

fn settings() -> Vec<Setting<PlanePointGroup>> {
    PlanePointGroup::ALL
        .iter()
        .flat_map(|g| g.settings().iter().copied())
        .collect()
}

fn laws<D: Direction<2>>(s: Setting<PlanePointGroup>, d: D, scaled: D) {
    let order = s.operations().len();
    let site = s.site_symmetry(d).unwrap();
    let orbit = s.orbit(d).unwrap();
    assert_eq!(orbit.len() * site.operations.len(), order);
    assert_eq!(orbit.len(), site.multiplicity);
    let mut covered: Vec<usize> = orbit
        .iter()
        .flat_map(|e| e.operations.iter().copied())
        .collect();
    covered.sort_unstable();
    assert_eq!(covered, (0..order).collect::<Vec<_>>());
    let position = s.wyckoff_position(d).unwrap();
    assert_eq!(position.multiplicity(), site.multiplicity);
    assert_eq!(position.site_symmetry() == "1", site.general);
    for e in &orbit {
        assert_eq!(s.wyckoff_position(e.image).unwrap(), position);
    }
    assert_eq!(s.wyckoff_position(scaled).unwrap(), position);
}

proptest! {
    #[test]
    fn directions_and_edges_obey_the_laws_of_an_orbit(
        s in prop::sample::select(settings()),
        v in prop::array::uniform2(-6i64..=6),
        factor in 2i64..=5,
    ) {
        prop_assume!(v != [0, 0]);
        let scaled = v.map(|x| x * factor);
        laws(s, Uvw(v), Uvw(scaled));
        laws(s, Hkl(v), Hkl(scaled));
    }

    #[test]
    fn large_components_give_a_result_or_an_overflow(
        s in prop::sample::select(settings()),
        v in prop::array::uniform2(prop_oneof![
            Just(i64::MAX), Just(i64::MIN + 1), Just(i64::MIN), -3i64..=3
        ]),
    ) {
        prop_assume!(v != [0, 0]);
        for result in [s.orbit(Uvw(v)).map(|o| o.len()), s.orbit(Hkl(v)).map(|o| o.len())] {
            let fine = matches!(result, Ok(_) | Err(Error::Overflow { .. }));
            prop_assert!(fine, "{:?}", result);
        }
        // A component i64::MIN is refused; otherwise the site symmetry and the position are
        // decided without the images.
        if v.contains(&i64::MIN) {
            for refused in [
                s.site_symmetry(Uvw(v)).map(|_| ()),
                s.site_symmetry(Hkl(v)).map(|_| ()),
                s.wyckoff_position(Uvw(v)).map(|_| ()),
                s.wyckoff_position(Hkl(v)).map(|_| ()),
            ] {
                let overflow = matches!(refused, Err(Error::Overflow { .. }));
                prop_assert!(overflow, "{:?}", refused);
            }
        } else {
            let site = s.site_symmetry(Uvw(v)).unwrap();
            prop_assert_eq!(s.wyckoff_position(Uvw(v)).unwrap().multiplicity(), site.multiplicity);
            let site = s.site_symmetry(Hkl(v)).unwrap();
            prop_assert_eq!(s.wyckoff_position(Hkl(v)).unwrap().multiplicity(), site.multiplicity);
        }
    }
}

#[test]
fn the_first_doublet_and_the_first_edge_of_a_position_lie_in_it() {
    // h = 5, k = 2 keep the general edge in the general position, and x = 5, y = 2 the general
    // doublet; on a line through the origin they give its direction.
    let values = MillerValues {
        h: Some(5),
        k: Some(2),
        l: None,
    };
    for s in settings() {
        for position in s.wyckoff_positions() {
            let first = &position.coordinates()[0];
            let direction = first.linear.checked_apply(&Vector::new([5, 2])).unwrap();
            let doublet = s.wyckoff_position(Uvw(*direction.components())).unwrap();
            assert_eq!(doublet, position, "{s:?} {}", position.letter());
            let edge = position.miller_indices().substitute(values).unwrap();
            assert_eq!(s.wyckoff_position(Hkl(edge)).unwrap(), position);
            assert_eq!(
                s.site_symmetry(Hkl(edge)).unwrap().operations,
                position.site_symmetry_operations(),
                "{s:?} {}",
                position.letter()
            );
        }
    }
}

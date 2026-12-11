//! Laws of the directions, edges and points of the plane point groups, on generated input in every
//! setting: |orbit| · |site symmetry| = |G|; the operations of the entries partition the group; a
//! multiple of a direction has its site symmetry; the point u,v has the site symmetry of the
//! direction `[uv]`, which the group moves as it moves the point, and lies in a Wyckoff position of
//! that multiplicity, as every point of its orbit does; the first doublet of a position lies in it
//! with its site symmetry, and the first edge of its basic form has its multiplicity; and input near
//! the end of the integer range gives a result or an overflow, never a panic.

use proptest::prelude::*;
use symcrys_next::plane_point_groups::PlanePointGroup;
use symcrys_next::{
    CatalogueKey, Direction, Error, Hkl, MillerValues, Rational, Setting, Uvw, Vector,
};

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
    let multiple = s.site_symmetry(scaled).unwrap();
    assert_eq!(
        (
            multiple.operations,
            multiple.multiplicity,
            multiple.is_general
        ),
        (site.operations, site.multiplicity, site.is_general)
    );
}

/// The point with the integer coordinates `v`.
fn point(v: [i64; 2]) -> Vector<Rational, 2> {
    Vector::new(v.map(|x| Rational::integer(x).unwrap()))
}

/// The point u,v has the site symmetry of the direction `[uv]`, and every point of its orbit lies
/// in its Wyckoff position, of the multiplicity of that site symmetry.
fn point_laws(s: Setting<PlanePointGroup>, v: [i64; 2]) {
    let direction = s.site_symmetry(Uvw(v)).unwrap();
    let site = s.site_symmetry(point(v)).unwrap();
    assert_eq!(site.operations, direction.operations);
    assert_eq!(site.multiplicity, direction.multiplicity);
    let position = s.wyckoff_position(point(v)).unwrap();
    assert_eq!(position.multiplicity(), site.multiplicity);
    assert_eq!(position.site_symmetry() == "1", site.is_general);
    for e in s.orbit(point(v)).unwrap() {
        assert_eq!(s.wyckoff_position(e.image).unwrap(), position);
    }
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
        point_laws(s, v);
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
        // A component i64::MIN is refused; otherwise the site symmetry is decided without the
        // images, and the point u,v has the site symmetry of the direction.
        if v.contains(&i64::MIN) {
            for refused in [
                s.site_symmetry(Uvw(v)).map(|_| ()),
                s.site_symmetry(Hkl(v)).map(|_| ()),
            ] {
                let overflow = matches!(refused, Err(Error::Overflow { .. }));
                prop_assert!(overflow, "{:?}", refused);
            }
        } else {
            let site = s.site_symmetry(Uvw(v)).unwrap();
            prop_assert_eq!(s.site_symmetry(point(v)).unwrap().operations, site.operations);
            prop_assert_eq!(s.wyckoff_position(point(v)).unwrap().multiplicity(), site.multiplicity);
        }
    }
}

#[test]
fn the_first_doublet_of_a_position_lies_in_it_and_its_first_edge_has_its_multiplicity() {
    // x = 5, y = 2 keep the general doublet in the general position, and h = 5, k = 2 the general
    // edge in the general form.
    let values = MillerValues {
        h: Some(5),
        k: Some(2),
        l: None,
    };
    for s in settings() {
        for position in s.wyckoff_positions() {
            let first = &position.coordinates()[0];
            let doublet = first.linear.checked_apply(&Vector::new([5, 2])).unwrap();
            let doublet = point(*doublet.components());
            assert_eq!(
                s.wyckoff_position(doublet).unwrap(),
                position,
                "{s:?} {}",
                position.letter()
            );
            assert_eq!(
                s.site_symmetry(doublet).unwrap().operations,
                position.site_symmetry_operations(),
                "{s:?} {}",
                position.letter()
            );
            let Some(form) = s
                .crystal_forms()
                .iter()
                .find(|f| f.letter() == position.letter() && f.is_basic())
            else {
                assert_eq!(position.letter(), 'o', "{s:?}");
                continue;
            };
            let edge = form.miller_indices().substitute(values).unwrap();
            assert_eq!(
                s.site_symmetry(Hkl(edge)).unwrap().multiplicity,
                position.multiplicity(),
                "{s:?} {}",
                position.letter()
            );
        }
    }
}

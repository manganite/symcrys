//! The positions and edge forms of the plane point groups hold together.

use super::*;
use crate::catalogue::CatalogueKey;

#[test]
fn every_form_has_the_multiplicity_of_its_position_as_its_number_of_edges() {
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            for f in s.crystal_forms() {
                assert_eq!(f.form_type().edges(), f.multiplicity(), "{s:?}");
            }
            for p in s.wyckoff_positions() {
                assert_eq!(p.coordinates().len(), p.multiplicity(), "{s:?}");
                assert_eq!(
                    p.site_symmetry_operations().len() * p.multiplicity(),
                    group.order(),
                    "{s:?}"
                );
            }
        }
    }
}

#[test]
fn a_limiting_form_needs_a_mirror_of_the_lattice_and_another_kind() {
    // In 4 the edge (10) is fixed by a mirror of the square lattice, but its form is a square, as
    // the general form is: no limiting form. In m the edge (10) gives a pair of parallel edges
    // besides the pair of edges; in 2mm every edge fixed by a mirror of the lattice is fixed by one
    // of the group.
    let limiting = |g: PlanePointGroup| -> Vec<String> {
        g.default_setting()
            .crystal_forms()
            .iter()
            .filter(|f| !f.is_basic())
            .map(|f| format!("{} {}", f.form_type(), f.miller_indices()))
            .collect()
    };
    assert_eq!(limiting(PlanePointGroup::_4), Vec::<String>::new());
    assert_eq!(limiting(PlanePointGroup::_2Mm), Vec::<String>::new());
    assert_eq!(limiting(PlanePointGroup::M), ["pair-of-parallel-edges 1,0"]);
    assert!(!is_special(
        PlanePointGroup::_4.default_setting().operations(),
        [1, 0]
    ));
    assert!(is_special(
        PlanePointGroup::_4Mm.default_setting().operations(),
        [1, 0]
    ));
}

#[test]
fn the_kind_of_a_form_follows_from_its_edges_and_their_rotation() {
    use PlaneCrystalFormType as T;
    let cases = [
        (1, true, Some(T::SingleEdge)),
        (2, true, Some(T::PairOfParallelEdges)),
        (2, false, Some(T::PairOfEdges)),
        (3, true, Some(T::Trigon)),
        (4, true, Some(T::Square)),
        (4, false, Some(T::Rhomb)),
        (6, true, Some(T::Hexagon)),
        (6, false, Some(T::Ditrigon)),
        (8, false, Some(T::Ditetragon)),
        (12, false, Some(T::Dihexagon)),
        (5, false, None),
    ];
    for (edges, regular, kind) in cases {
        assert_eq!(
            PlaneCrystalFormType::of(edges, regular),
            kind,
            "{edges} {regular}"
        );
    }
}

#[test]
fn the_first_edge_is_the_one_with_the_greatest_h_of_those_with_h_and_k_not_negative() {
    assert_eq!(first_edge(&[[-1, 1], [0, 1], [1, 0], [0, -1]]), [1, 0]);
    assert_eq!(first_edge(&[[0, 1], [1, 1], [1, 0]]), [1, 1]);
    assert_eq!(first_edge(&[[-2, 1], [1, -2], [1, 1]]), [1, 1]);
}

#[test]
fn the_zero_vector_is_no_direction_and_the_origin_is_a_point() {
    use crate::error::Error;
    use crate::lattice::{Hkl, Uvw};
    use crate::math::{Rational, Vector};
    for &group in PlanePointGroup::ALL {
        let s = group.default_setting();
        let zero = |r: crate::error::Result<()>| matches!(r, Err(Error::ZeroVector { .. }));
        assert!(zero(s.site_symmetry(Uvw([0, 0])).map(|_| ())));
        assert!(zero(s.site_symmetry(Hkl([0, 0])).map(|_| ())));
        // The origin is a point: of the position o where it is the only fixed point.
        let origin = s
            .wyckoff_position(Vector::new([Rational::ZERO; 2]))
            .unwrap();
        assert_eq!(origin.multiplicity(), 1, "{group:?}");
    }
}

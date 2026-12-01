//! The characters of the symbols of the plane follow from reflections and glide reflections modulo
//! the integer translations, and reading normalises the spelling only.

use super::*;
use crate::math::{Matrix, Rational};
use crate::op::NonMagnetic;

fn op(w: [[i64; 2]; 2], t: [(i64, i64); 2]) -> AffineOp<2> {
    AffineOp::new(
        Matrix::new(w),
        Vector::new(t.map(|(n, d)| Rational::new(n, d).unwrap())),
        NonMagnetic,
    )
    .unwrap()
}

const MIRROR_X: [[i64; 2]; 2] = [[-1, 0], [0, 1]];
const SWAP: [[i64; 2]; 2] = [[0, 1], [1, 0]];

#[test]
fn a_reflection_is_one_with_a_glide_vector_in_the_lattice() {
    // −x, y and −x + 1/2, y are reflections (in x = 0 and x = 1/4); −x, y + 1/2 glides by b/2.
    assert!(is_reflection(&op(MIRROR_X, [(0, 1), (0, 1)])));
    assert!(is_reflection(&op(MIRROR_X, [(1, 2), (0, 1)])));
    assert!(!is_reflection(&op(MIRROR_X, [(0, 1), (1, 2)])));
    // y + 1/2, x + 1/2 glides by (1/2, 1/2) along x, x; with the translation (−1, 0) it is
    // y − 1/2, x + 1/2, the reflection in the line y = x + 1/2.
    assert!(is_reflection(&op(SWAP, [(1, 2), (1, 2)])));
    assert!(is_reflection(&op(SWAP, [(-1, 2), (1, 2)])));
    // y + 1/2, x: its glide vector (1/4, 1/4) is no multiple of (1/2, 1/2) by an integer.
    assert!(!is_reflection(&op(SWAP, [(1, 2), (0, 1)])));
}

#[test]
fn a_set_of_directions_is_m_before_g_before_1() {
    let identity = op([[1, 0], [0, 1]], [(0, 1), (0, 1)]);
    let mirror = op(MIRROR_X, [(0, 1), (0, 1)]);
    let glide = op(MIRROR_X, [(0, 1), (1, 2)]);
    let along_a: &[Uvw<2>] = &[Uvw([1, 0])];
    let along_b: &[Uvw<2>] = &[Uvw([0, 1])];
    assert_eq!(character(&[identity, glide, mirror], along_a), 'm');
    assert_eq!(character(&[identity, glide], along_a), 'g');
    assert_eq!(character(&[identity, mirror], along_b), '1');
    // A normal −[10] is along [10].
    let normal_reversed = op([[-1, 0], [0, 1]], [(0, 1), (0, 1)]);
    assert_eq!(character(&[normal_reversed], &[Uvw([-1, 0])]), 'm');
}

#[test]
fn the_short_symbol_leaves_out_the_ones_of_the_rectangular_groups_without_a_twofold_rotation() {
    assert_eq!(
        short_positions(&['1', 'm', '1'], PlaneCrystalSystem::Rectangular),
        ['m']
    );
    assert_eq!(
        short_positions(&['2', 'm', 'g'], PlaneCrystalSystem::Rectangular),
        ['2', 'm', 'g']
    );
    assert_eq!(
        short_positions(&['1', 'g', '1'], PlaneCrystalSystem::Rectangular),
        ['g']
    );
    assert_eq!(
        short_positions(&['3', '1', 'm'], PlaneCrystalSystem::Hexagonal),
        ['3', '1', 'm']
    );
    assert_eq!(spaced(&['p', '1', 'm', '1']), "p 1 m 1");
    assert_eq!(spaced(&['m']), "m");
}

#[test]
fn reading_drops_spaces_and_keeps_the_case_of_the_lattice_letter() {
    assert_eq!(" p 2 m g ".parse::<PlaneGroup>(), Ok(PlaneGroup::P2mg));
    assert_eq!(
        "p\u{2009}4\u{2009}g\u{2009}m".parse::<PlaneGroup>(),
        Ok(PlaneGroup::P4gm)
    );
    for text in ["P2mg", "p2gm", "pm1", "p 2", "", "2mm", "mm"] {
        let read = text.parse::<PlaneGroup>();
        if text == "p 2" {
            assert_eq!(read, Ok(PlaneGroup::P2));
        } else {
            assert!(matches!(read, Err(Error::Parse { .. })), "{text}: {read:?}");
        }
    }
    assert_eq!("3 1 m".parse::<PlanePointGroup>(), Ok(PlanePointGroup::_3M));
    assert_eq!(
        "3 m".parse::<Setting<PlanePointGroup>>(),
        Ok(PlanePointGroup::_3M.default_setting())
    );
    for text in ["mm", "p2mm", "3M", "-3m", "31", "m1"] {
        assert!(
            matches!(text.parse::<PlanePointGroup>(), Err(Error::Parse { .. })),
            "{text}"
        );
    }
}

#[test]
fn no_symbol_names_two_groups_or_two_settings_without_the_default() {
    for (name, named) in group_index() {
        assert_eq!(named.len(), 1, "{name}");
    }
    for (name, named) in point_index() {
        let groups: Vec<PlanePointGroup> = named.iter().map(|&(g, _)| g).collect();
        assert!(groups.windows(2).all(|w| w[0] == w[1]), "{name}");
        assert!(
            named.len() == 1 || named.iter().any(|&(_, i)| i == 1),
            "{name}"
        );
    }
    // A symbol that names two settings without the default, or two groups, which no symbol of
    // the crate does, is refused as ambiguous.
    let index: Index<PlanePointGroup> = HashMap::from([(
        "x".to_string(),
        vec![(PlanePointGroup::_3M, 2), (PlanePointGroup::_3M, 3)],
    )]);
    assert!(matches!(
        find::<PlanePointGroup>("x", &index, POINT_GROUP),
        Err(Error::Ambiguous { .. })
    ));
    let index: Index<PlanePointGroup> = HashMap::from([(
        "x".to_string(),
        vec![(PlanePointGroup::_3M, 1), (PlanePointGroup::_6, 1)],
    )]);
    assert!(matches!(
        find::<PlanePointGroup>("x", &index, POINT_GROUP),
        Err(Error::Ambiguous { .. })
    ));
}

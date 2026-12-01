//! The keys of the plane groups and the plane point groups are in their order, the data hold what
//! the derivations rely on, and the derived properties follow their definitions.

use super::*;
use crate::error::Error;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

#[test]
fn every_key_is_at_its_ordinal_and_every_plane_group_has_its_number() {
    assert_eq!(PlaneGroup::ALL.len(), 17);
    for (i, &g) in PlaneGroup::ALL.iter().enumerate() {
        assert_eq!(g.ordinal(), i);
        assert_eq!(usize::from(g.number()), i + 1);
    }
    assert_eq!(PlanePointGroup::ALL.len(), 10);
    for (i, &p) in PlanePointGroup::ALL.iter().enumerate() {
        assert_eq!(p.ordinal(), i);
    }
}

#[test]
fn setting_indices_outside_the_range_are_refused() {
    assert_eq!(
        PlaneGroup::P2mg.setting(2),
        Err(Error::UnknownSetting { index: 2, count: 1 })
    );
    assert_eq!(
        PlaneGroup::P1.setting(0),
        Err(Error::UnknownSetting { index: 0, count: 1 })
    );
    assert_eq!(
        PlanePointGroup::_3M.setting(3),
        Err(Error::UnknownSetting { index: 3, count: 2 })
    );
    assert_eq!(
        PlanePointGroup::_6Mm.setting(usize::MAX),
        Err(Error::UnknownSetting {
            index: usize::MAX,
            count: 1
        })
    );
    let s = PlanePointGroup::_3M.setting(2).unwrap();
    assert_eq!(
        (s.key(), s.index(), s.is_default()),
        (PlanePointGroup::_3M, 2, false)
    );
    assert_eq!(PlaneGroup::P31m.point_group(), s);
}

#[test]
fn the_symmorphic_plane_group_of_a_setting_is_primitive_and_holds_each_linear_part() {
    for &p in PlanePointGroup::ALL {
        for &s in p.settings() {
            let g = s.symmorphic_plane_group();
            assert!(g.centring_translations().is_empty(), "{g:?}");
            assert!(is_symmorphic(g), "{g:?}");
            assert!(
                g.default_setting().operations().iter().all(|op| op
                    .translation_part()
                    .components()
                    .iter()
                    .all(|t| t.is_zero())),
                "{g:?}"
            );
            assert_eq!(g.point_group(), s);
        }
    }
}

#[test]
fn a_centred_group_lists_its_centred_copies_after_the_general_position() {
    let h = r(1, 2);
    for g in [PlaneGroup::Cm, PlaneGroup::C2mm] {
        let ops = g.default_setting().operations();
        let n = ops.len() / 2;
        for (op, copy) in ops[..n].iter().zip(&ops[n..]) {
            assert_eq!(copy.linear_part(), op.linear_part());
            let t = op.translation_part();
            let expected = Vector::new([
                t[0].checked_add(h).unwrap().fract(),
                t[1].checked_add(h).unwrap().fract(),
            ]);
            assert_eq!(copy.translation_part(), &expected);
        }
        assert_eq!(
            g.default_setting().generators()[0].translation_part(),
            &Vector::new([h, h])
        );
        assert_eq!(g.bravais_lattice(), PlaneBravaisLattice::OC);
    }
}

#[test]
fn every_translation_is_reduced_into_the_unit_cell() {
    for &g in PlaneGroup::ALL {
        for op in g.default_setting().operations() {
            for t in op.translation_part().components() {
                assert!(*t >= Rational::ZERO && *t < Rational::ONE, "{g:?}");
            }
        }
    }
}

#[test]
fn the_symmorphic_groups_are_those_with_each_linear_part_at_the_origin() {
    use PlaneGroup as G;
    let symmorphic: Vec<PlaneGroup> = PlaneGroup::ALL
        .iter()
        .copied()
        .filter(|&g| is_symmorphic(g))
        .collect();
    assert_eq!(
        symmorphic,
        [
            G::P1,
            G::P2,
            G::Pm,
            G::Cm,
            G::P2mm,
            G::C2mm,
            G::P4,
            G::P4mm,
            G::P3,
            G::P3m1,
            G::P31m,
            G::P6,
            G::P6mm
        ]
    );
}

#[test]
fn the_crystal_system_follows_from_rotations_and_reflections() {
    let m = |rows: [[i64; 2]; 2]| Matrix::new(rows);
    let identity = m([[1, 0], [0, 1]]);
    assert_eq!(crystal_system([identity].into_iter()), PlaneSystem::Oblique);
    assert_eq!(
        crystal_system([identity, m([[-1, 0], [0, -1]])].into_iter()),
        PlaneSystem::Oblique
    );
    assert_eq!(
        crystal_system([identity, m([[0, 1], [1, 0]])].into_iter()),
        PlaneSystem::Rectangular
    );
    assert_eq!(
        crystal_system([identity, m([[0, -1], [1, 0]])].into_iter()),
        PlaneSystem::Square
    );
    assert_eq!(
        crystal_system([identity, m([[0, -1], [1, -1]])].into_iter()),
        PlaneSystem::Hexagonal
    );
    assert_eq!(
        crystal_system([identity, m([[1, -1], [1, 0]])].into_iter()),
        PlaneSystem::Hexagonal
    );
}

#[test]
fn bravais_lattices_are_written_and_read_by_their_symbols() {
    for l in PlaneBravaisLattice::ALL {
        assert_eq!(l.to_string().parse(), Ok(l));
        assert_eq!(format!(" {l} ").parse(), Ok(l));
    }
    assert!(matches!(
        "mP".parse::<PlaneBravaisLattice>(),
        Err(Error::Parse { .. })
    ));
    assert!(matches!(
        "hR".parse::<PlaneBravaisLattice>(),
        Err(Error::Parse { .. })
    ));
}

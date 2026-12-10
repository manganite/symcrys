//! The keys of the plane groups and the plane point groups are in their order, the data hold what
//! the derivations rely on, and the derived properties follow their definitions.

use super::*;
use crate::catalogue::FriezeGroup;
use crate::catalogue::point_group::same_set;
use crate::error::Error;
use crate::lattice::PlaneBravaisLattice;
use crate::math::Matrix;

/// The symmorphic plane group with a primitive lattice whose linear parts the setting is: `pm`
/// for `m`, `p3m1` and `p31m` for the settings of `3m`; none for `11m`.
fn symmorphic_plane_group(setting: Setting<PlanePointGroup>) -> Option<PlaneGroup> {
    let linear: Vec<_> = setting
        .operations()
        .iter()
        .map(|op| *op.linear_part())
        .collect();
    PlaneGroup::ALL.iter().copied().find(|&plane| {
        !plane.bravais_lattice().is_centred()
            && plane.default_setting().is_symmorphic()
            && same_set(
                plane
                    .default_setting()
                    .operations()
                    .iter()
                    .map(AffineOp::linear_part),
                &linear,
            )
    })
}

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
    assert_eq!(PlaneGroup::P31m.default_setting().point_group(), s);
}

#[test]
fn the_symmorphic_plane_group_of_a_setting_is_primitive_and_holds_each_linear_part() {
    for &p in PlanePointGroup::ALL {
        for &s in p.settings() {
            // `11m`, the setting of the frieze groups `p11m` and `p11g`, has none.
            let Some(g) = symmorphic_plane_group(s) else {
                assert_eq!(s, FriezeGroup::P11m.default_setting().point_group());
                continue;
            };
            assert!(g.centring_translations().is_empty(), "{g:?}");
            assert!(g.default_setting().is_symmorphic(), "{g:?}");
            assert!(
                g.default_setting().operations().iter().all(|op| op
                    .translation_part()
                    .components()
                    .iter()
                    .all(|t| t.is_zero())),
                "{g:?}"
            );
            assert_eq!(g.default_setting().point_group(), s);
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
        assert_eq!(g.bravais_lattice(), PlaneBravaisLattice::Oc);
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
        .filter(|&g| g.default_setting().is_symmorphic())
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
    let system = |generators: &[[[i64; 2]; 2]]| {
        let generators = generators
            .iter()
            .map(|&w| PointOp::new(Matrix::new(w), (), NonMagnetic).unwrap())
            .collect();
        let point = PointSetting::generated(generators, PLANE_POINT_GROUP_ORDER);
        point_group::crystal_system(point.matrices(), super::SYSTEMS)
    };
    assert_eq!(system(&[]), PlaneCrystalSystem::Oblique);
    assert_eq!(system(&[[[-1, 0], [0, -1]]]), PlaneCrystalSystem::Oblique);
    assert_eq!(system(&[[[0, 1], [1, 0]]]), PlaneCrystalSystem::Rectangular);
    assert_eq!(system(&[[[0, -1], [1, 0]]]), PlaneCrystalSystem::Square);
    assert_eq!(system(&[[[0, -1], [1, -1]]]), PlaneCrystalSystem::Hexagonal);
    assert_eq!(system(&[[[1, -1], [1, 0]]]), PlaneCrystalSystem::Hexagonal);
}

#[test]
fn every_patterson_symmetry_is_symmorphic_centrosymmetric_and_of_the_same_lattice() {
    let inversion =
        AffineOp::new(Matrix::new([[-1, 0], [0, -1]]), Vector::zero(), NonMagnetic).unwrap();
    for &g in PlaneGroup::ALL {
        let p = g.patterson_symmetry();
        assert!(p.default_setting().is_symmorphic(), "{g:?}: {p:?}");
        assert!(
            p.default_setting().operations().contains(&inversion),
            "{g:?}: {p:?}"
        );
        assert_eq!(
            p.bravais_lattice().is_centred(),
            g.bravais_lattice().is_centred(),
            "{g:?}"
        );
        assert_eq!(p.patterson_symmetry(), p, "{g:?}");
        assert_eq!(
            p.default_setting().point_group().key(),
            g.default_setting().point_group().key().laue_class()
        );
    }
}

#[test]
fn the_settings_of_the_point_groups_are_the_primitive_symmorphic_plane_groups_in_order_then_11m() {
    use PlaneGroup as G;
    use PlanePointGroup as P;
    let expected: [(PlanePointGroup, &[Option<PlaneGroup>]); 10] = [
        (P::_1, &[Some(G::P1)]),
        (P::_2, &[Some(G::P2)]),
        (P::M, &[Some(G::Pm), None]),
        (P::_2Mm, &[Some(G::P2mm)]),
        (P::_4, &[Some(G::P4)]),
        (P::_4Mm, &[Some(G::P4mm)]),
        (P::_3, &[Some(G::P3)]),
        (P::_3M, &[Some(G::P3m1), Some(G::P31m)]),
        (P::_6, &[Some(G::P6)]),
        (P::_6Mm, &[Some(G::P6mm)]),
    ];
    assert_eq!(PlanePointGroup::ALL.len(), expected.len());
    for (p, sources) in expected {
        let got: Vec<Option<PlaneGroup>> = p
            .settings()
            .iter()
            .map(|&s| symmorphic_plane_group(s))
            .collect();
        assert_eq!(got, sources, "{p:?}");
        for &s in p.settings() {
            assert_eq!(s.group().order(), s.operations().len());
        }
    }
}

const SYSTEMS: &str = include_str!("../../../../../references/itc/vol-a-table-2.1.1.1.md");

#[test]
fn the_holohedry_of_a_crystal_system_is_its_group_in_a_full_box_of_table_2_1_1_1() {
    // The rows of the section "Two dimensions": "| Oblique (monoclinic) | m | Oblique | 1, 2 (H) | …".
    let rows: Vec<Vec<&str>> = SYSTEMS
        .split("## Two dimensions")
        .nth(1)
        .unwrap()
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Crystal family"))
        .map(|l| l.split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 4);
    for row in rows {
        let system = match row[3] {
            "Oblique" => PlaneCrystalSystem::Oblique,
            "Rectangular" => PlaneCrystalSystem::Rectangular,
            "Square" => PlaneCrystalSystem::Square,
            "Hexagonal" => PlaneCrystalSystem::Hexagonal,
            other => panic!("no crystal system of the plane {other}"),
        };
        let boxed: Vec<&str> = row[4]
            .split(", ")
            .filter_map(|g| g.strip_suffix(" (H)"))
            .collect();
        let holohedry = system.holohedry();
        assert_eq!(boxed, [holohedry.to_string()], "{system:?}");
        assert_eq!(holohedry.laue_class(), holohedry, "{system:?}");
    }
}

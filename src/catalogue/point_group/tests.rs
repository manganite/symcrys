use super::*;
use crate::catalogue::{CrystalClass, LinePointGroup, PlanePointGroup};
use crate::group::magnetic::Member;
use crate::op::NonMagnetic;

fn group<const N: usize>(generators: &[[[i64; N]; N]]) -> PointSetting<N, NonMagnetic> {
    let generators = generators
        .iter()
        .map(|&w| PointOp::new(Matrix::new(w), (), NonMagnetic).unwrap())
        .collect();
    PointSetting::generated(generators, crate::tolerances::CRYSTAL_CLASS_ORDER)
}

#[test]
fn in_one_dimension_the_reflection_is_minus_identity_and_fixes_no_vector() {
    let trivial = group::<1>(&[]);
    assert_eq!(trivial.group.order(), 1);
    assert!(!holds_minus_identity(trivial.matrices()));
    assert!(all_rotations(trivial.matrices()));
    assert!(fixes_a_vector(trivial.matrices()));
    let reflection = group(&[[[-1]]]);
    assert_eq!(reflection.group.order(), 2);
    assert!(holds_minus_identity(reflection.matrices()));
    assert!(!all_rotations(reflection.matrices()));
    assert!(!fixes_a_vector(reflection.matrices()));
    assert_eq!(
        with_centre(&linear_parts(trivial.matrices())),
        linear_parts(reflection.matrices())
    );
}

#[test]
fn the_first_rule_a_group_meets_gives_its_system() {
    let rules = [
        (
            Requirement::Rotations {
                order: 4,
                more_than: 0,
            },
            "square",
        ),
        (Requirement::Reflection, "rectangular"),
        (Requirement::Always, "oblique"),
    ];
    // 4mm meets the first two rules, m only the second, 2 none but the last.
    let fourfold = [[0, -1], [1, 0]];
    let mirror = [[-1, 0], [0, 1]];
    assert_eq!(
        crystal_system(group(&[fourfold, mirror]).matrices(), &rules),
        "square"
    );
    assert_eq!(
        crystal_system(group(&[mirror]).matrices(), &rules),
        "rectangular"
    );
    assert_eq!(
        crystal_system(group(&[[[-1, 0], [0, -1]]]).matrices(), &rules),
        "oblique"
    );
}

#[test]
fn in_one_dimension_the_reflection_is_a_rotation_of_order_2_for_the_rules() {
    let rules = [
        (
            Requirement::Rotations {
                order: 2,
                more_than: 0,
            },
            "with the reflection",
        ),
        (Requirement::Reflection, "a reflection of even dimension"),
        (Requirement::Always, "without"),
    ];
    assert_eq!(
        crystal_system(group::<1>(&[[[-1]]]).matrices(), &rules),
        "with the reflection"
    );
    assert_eq!(
        crystal_system(group::<1>(&[]).matrices(), &rules),
        "without"
    );
}

#[test]
fn a_basis_vector_is_told_by_its_index_and_no_other_vector_is_one() {
    assert_eq!(basis_vector(&[0, 1, 0]), Some(1));
    assert_eq!(basis_vector(&[1, 0]), Some(0));
    assert_eq!(basis_vector(&[0, -1, 0]), None);
    assert_eq!(basis_vector(&[1, 1, 0]), None);
    assert_eq!(basis_vector(&[0, 0]), None);
}

/// The properties a setting decides are those of the default setting of its group.
fn every_setting_agrees_with_its_default<K, const N: usize, S>(
    rules: &[(Requirement, S)],
    of_key: impl Fn(K) -> (S, bool, bool, bool),
) where
    K: PointGroupKey<Operation = PointOp<N>>,
    S: Copy + PartialEq + std::fmt::Debug,
{
    for &key in K::ALL {
        for &setting in K::settings_of(key) {
            let linear = || setting.operations().iter().map(|op| *op.linear_part());
            assert_eq!(
                (
                    crystal_system(linear(), rules),
                    holds_minus_identity(linear()),
                    fixes_a_vector(linear()),
                    all_rotations(linear()),
                ),
                of_key(key),
                "{key:?} setting {}",
                setting.index()
            );
        }
    }
}

#[test]
fn the_properties_of_every_setting_are_those_of_its_group() {
    every_setting_agrees_with_its_default(super::super::point::SYSTEMS, |c: CrystalClass| {
        (
            c.crystal_system(),
            c.is_centrosymmetric(),
            c.is_polar(),
            c.is_enantiomorphic(),
        )
    });
    every_setting_agrees_with_its_default(super::super::plane::SYSTEMS, |p: PlanePointGroup| {
        (
            p.crystal_system(),
            p.is_centrosymmetric(),
            p.is_polar(),
            p.is_enantiomorphic(),
        )
    });
    every_setting_agrees_with_its_default(super::super::line::ONE_SYSTEM, |l: LinePointGroup| {
        (
            (),
            l.is_centrosymmetric(),
            l.is_polar(),
            l.is_enantiomorphic(),
        )
    });
}

/// The Laue class of a group holds it, holds −I, is its own Laue class and has the order of the
/// group, doubled where the group lacks −I.
fn laue_classes_hold_their_groups<K, const N: usize>(
    order: impl Fn(K) -> usize,
    centrosymmetric: impl Fn(K) -> bool,
) where
    K: PointGroupKey<Operation = PointOp<N>>,
{
    for &key in K::ALL {
        let laue = laue_class(key);
        assert!(centrosymmetric(laue), "{key:?}");
        assert_eq!(laue_class(laue), laue, "{key:?}");
        let factor = if centrosymmetric(key) { 1 } else { 2 };
        assert_eq!(order(laue), factor * order(key), "{key:?}");
        let holds = K::settings_of(laue).iter().any(|&s| {
            let set = linear_parts(s.operations().iter().map(|op| *op.linear_part()));
            K::operations_of(K::settings_of(key)[0])
                .iter()
                .all(|op| set.contains(op.linear_part()))
        });
        assert!(holds, "{key:?}");
    }
}

#[test]
fn the_laue_class_of_a_group_holds_it_and_minus_identity() {
    laue_classes_hold_their_groups(CrystalClass::order, CrystalClass::is_centrosymmetric);
    laue_classes_hold_their_groups(PlanePointGroup::order, PlanePointGroup::is_centrosymmetric);
    laue_classes_hold_their_groups(LinePointGroup::order, LinePointGroup::is_centrosymmetric);
}

#[test]
#[should_panic(expected = "outside a subgroup of index 2")]
fn an_assignment_that_is_no_homomorphism_onto_time_reversal_is_a_fault_of_the_data() {
    // 4mm from 2z, 4z, m: 2z primed and 4z not contradicts 4z · 4z = 2z, so that the generators
    // close to the grey group, of twice the order.
    let setting = CrystalClass::_4Mm.default_setting();
    let _ = PointSetting::magnetic(
        setting,
        Member::BlackWhite(&[true, false, false]),
        crate::tolerances::MAGNETIC_POINT_GROUP_ORDER,
    );
}

#[test]
fn the_assignment_of_a_black_white_group_is_read_back_and_a_grey_group_has_none() {
    let setting = CrystalClass::_4Mm.default_setting();
    let bound = crate::tolerances::MAGNETIC_POINT_GROUP_ORDER;
    // 4′m′m: 2z = 4z · 4z unprimed, 4z and the mirror m_y primed, the diagonal mirrors not.
    let reversed = [false, true, true];
    let black_white = PointSetting::magnetic(setting, Member::BlackWhite(&reversed), bound);
    assert_eq!(
        assignment_in(CrystalClass::_4Mm, black_white.group.elements()),
        Some((setting, reversed.into()))
    );
    let grey = PointSetting::magnetic(setting, Member::Grey, bound);
    assert_eq!(
        assignment_in(CrystalClass::_4Mm, grey.group.elements()),
        None
    );
}

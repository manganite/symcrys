use super::*;
use crate::analysis::identification::point_group_key;
use crate::catalogue::affine_group::AffineGroupKey;
use crate::catalogue::{
    CrystalClass, FriezeGroup, LineGroup, LinePointGroup, PlaneGroup, PlanePointGroup,
};
use crate::group::magnetic::Member;
use crate::op::AffineOp;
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
                setting.number()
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

/// The setting a route finds, where it finds one.
type Found<const N: usize, T> = Option<Setting<<T as family::PointGroups<N>>::Key>>;

/// The setting of `operations` by the search over the settings of the family and by the
/// signature, each where it finds one.
fn by_both_routes<const N: usize, T: family::PointGroups<N>>(
    operations: &[PointOp<N, T>],
) -> (Found<N, T>, Found<N, T>) {
    (
        setting_of_operations(operations),
        setting_in(point_group_key(operations), operations),
    )
}

/// Every setting of a family of point groups is found as itself by both routes, from its
/// operations in their order and reversed.
fn both_routes_find_every_setting<const N: usize, T: family::PointGroups<N>>() {
    for &key in <T::Key as CatalogueKey>::ALL {
        for &setting in <T::Key as sealed::Operations>::settings_of(key) {
            let mut operations = <T::Key as sealed::Operations>::operations_of(setting).to_vec();
            for _ in 0..2 {
                assert_eq!(
                    by_both_routes(&operations),
                    (Some(setting), Some(setting)),
                    "{key:?} setting {}",
                    setting.number()
                );
                operations.reverse();
            }
        }
    }
}

/// The point group of every setting of a family of groups with translations is the same setting
/// by both routes.
fn both_routes_find_the_point_groups<K, const N: usize>()
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
    NonMagnetic: family::PointGroups<N>,
{
    for &key in K::ALL {
        for &setting in <K as sealed::Operations>::settings_of(key) {
            let (search, signature) = by_both_routes(setting.point_group_map().operations());
            assert!(search.is_some(), "{key:?} setting {}", setting.number());
            assert_eq!(search, signature, "{key:?} setting {}", setting.number());
        }
    }
}

/// The Laue class of every group of a family is the group of its operations with −I by the
/// signature.
fn both_routes_find_every_laue_class<const N: usize>()
where
    NonMagnetic: family::PointGroups<N>,
{
    type Key<const N: usize> = <NonMagnetic as family::PointGroups<N>>::Key;
    for &key in <Key<N> as CatalogueKey>::ALL {
        let default = <Key<N> as sealed::Operations>::settings_of(key)[0];
        let laue: Vec<PointOp<N>> = with_centre(&linear_parts(
            default.operations().iter().map(|op| *op.linear_part()),
        ))
        .into_iter()
        .map(|w| PointOp::new(w, (), NonMagnetic).unwrap())
        .collect();
        let by_signature = point_group_key(&laue);
        assert!(setting_in(by_signature, &laue).is_some(), "{key:?}");
        assert_eq!(laue_class(key), by_signature, "{key:?}");
    }
}

#[test]
fn the_search_over_the_settings_and_the_signature_find_the_same_setting() {
    both_routes_find_every_setting::<3, NonMagnetic>();
    both_routes_find_every_setting::<3, Magnetic>();
    both_routes_find_every_setting::<2, NonMagnetic>();
    both_routes_find_every_setting::<1, NonMagnetic>();
    both_routes_find_the_point_groups::<PlaneGroup, 2>();
    both_routes_find_the_point_groups::<FriezeGroup, 2>();
    both_routes_find_the_point_groups::<LineGroup, 1>();
    both_routes_find_every_laue_class::<3>();
    both_routes_find_every_laue_class::<2>();
    both_routes_find_every_laue_class::<1>();
}

const TABLE_2_1_1_1: &str = include_str!("../../../references/itc/vol-a-table-2.1.1.1.md");

/// The rows of a block of ITA 2016 Table 2.1.1.1 (p. 143): the crystal family of each, carried
/// into the rows that continue it, and its point groups, each with whether it is in a full box, a
/// holohedry.
fn printed_groups(block: &str) -> Vec<(String, Vec<(String, bool)>)> {
    let mut family = String::new();
    let mut rows = Vec::new();
    for line in block.lines() {
        if !line.starts_with("| ") || line.starts_with("| Crystal family") {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if !cells[1].is_empty() {
            family = cells[1].to_string();
        }
        let groups = cells[4]
            .split(", ")
            .filter(|g| !g.is_empty())
            .map(|g| match g.strip_suffix(" (H)") {
                Some(name) => (name.to_string(), true),
                None => (g.trim_end_matches(" (L)").to_string(), false),
            })
            .collect();
        rows.push((family.clone(), groups));
    }
    rows
}

/// The holohedries of the lattice systems of a family are the groups of a block of Table 2.1.1.1
/// in full boxes; the holohedry of the lattice systems of a group is the one of the highest order
/// in a full box of the rows of its crystal family.
fn holohedries_are_the_groups_in_full_boxes<K>(block: &str)
where
    K: Holohedries + std::str::FromStr + std::fmt::Display,
{
    let rows = printed_groups(block);
    let parse = |g: &str| g.parse::<K>().unwrap_or_else(|_| panic!("a group {g}"));
    let order = |k: K| K::operations_of(K::settings_of(k)[0]).len();
    let boxed: Vec<K> = rows
        .iter()
        .flat_map(|r| &r.1)
        .filter(|g| g.1)
        .map(|g| parse(&g.0))
        .collect();
    let mut systems: Vec<K::System> = Vec::new();
    for &k in K::ALL {
        for &l in K::lattice_systems_of(k) {
            if !systems.contains(&l) {
                systems.push(l);
            }
        }
    }
    let of_systems: Vec<K> = systems.iter().map(|&l| holohedry(&[l])).collect();
    assert_eq!(of_systems.len(), boxed.len(), "{of_systems:?}");
    assert!(
        of_systems.iter().all(|h| boxed.contains(h)),
        "{of_systems:?}"
    );
    for &k in K::ALL {
        let family = &rows
            .iter()
            .find(|r| r.1.iter().any(|g| parse(&g.0) == k))
            .unwrap_or_else(|| panic!("{k} in a row"))
            .0;
        let expected = rows
            .iter()
            .filter(|r| &r.0 == family)
            .flat_map(|r| &r.1)
            .filter(|g| g.1)
            .map(|g| parse(&g.0))
            .max_by_key(|&g| order(g))
            .unwrap();
        assert_eq!(holohedry::<K>(K::lattice_systems_of(k)), expected, "{k}");
    }
}

#[test]
fn the_holohedries_are_the_groups_in_full_boxes_of_table_2_1_1_1_in_every_dimension() {
    let blocks: Vec<&str> = TABLE_2_1_1_1.split("\n## ").collect();
    let block = |name: &str| *blocks.iter().find(|b| b.starts_with(name)).unwrap();
    // The first block is that of three dimensions.
    holohedries_are_the_groups_in_full_boxes::<CrystalClass>(blocks[0]);
    holohedries_are_the_groups_in_full_boxes::<PlanePointGroup>(block("Two dimensions"));
    holohedries_are_the_groups_in_full_boxes::<LinePointGroup>(block("One dimension"));
}

// Transcription of ITA 2016 Table 2.1.1.1 (p. 143), columns "Restrictions on cell parameters" and
// "Parameters to be determined", by conventional coordinate system, with its footnote §: the
// angle of the monoclinic and of the oblique family is taken non-acute. The monoclinic rows print
// unique axis b and c; unique axis a, which ITA does not print, follows by the cyclic permutation
// of the axes by which ITA derives the settings (§ 2.1.3.15, p. 171).

use crate::basis::{CellAngle, CellParameter, CellRestrictions, UniqueAxis};
use crate::catalogue::line::LineCoordinateSystem;
use crate::catalogue::plane::PlaneCoordinateSystem;
use crate::catalogue::point::CoordinateSystem;
use crate::catalogue::{CoordinateSystems, MagneticPointGroup};

/// A row: the parameters to be determined, the sets of equal ones, the fixed angles and the
/// angles taken non-acute.
fn row(
    parameters: &[CellParameter],
    equal: &[&[CellParameter]],
    fixed: &[(CellAngle, f64)],
    non_acute: &[CellAngle],
) -> CellRestrictions {
    CellRestrictions {
        parameters: parameters.to_vec(),
        equal_parameters: equal.iter().map(|set| set.to_vec()).collect(),
        fixed_angles: fixed.to_vec(),
        non_acute_angles: non_acute.to_vec(),
    }
}

/// The printed row of a coordinate system of space, with the unique axis of a monoclinic setting.
fn printed_in_space(system: CoordinateSystem, unique_axis: Option<UniqueAxis>) -> CellRestrictions {
    use CellAngle as Angle;
    use CellParameter::{A, Alpha, B, Beta, C, Gamma};
    let right = |angles: &[CellAngle]| -> Vec<(CellAngle, f64)> {
        angles.iter().map(|&angle| (angle, 90.0)).collect()
    };
    match (system, unique_axis) {
        // None.
        (CoordinateSystem::Triclinic, None) => row(&[A, B, C, Alpha, Beta, Gamma], &[], &[], &[]),
        // b-unique: α = γ = 90°; c-unique: α = β = 90°; a-unique: β = γ = 90°.
        (CoordinateSystem::Monoclinic, Some(UniqueAxis::B)) => row(
            &[A, B, C, Beta],
            &[],
            &right(&[Angle::Alpha, Angle::Gamma]),
            &[Angle::Beta],
        ),
        (CoordinateSystem::Monoclinic, Some(UniqueAxis::C)) => row(
            &[A, B, C, Gamma],
            &[],
            &right(&[Angle::Alpha, Angle::Beta]),
            &[Angle::Gamma],
        ),
        (CoordinateSystem::Monoclinic, Some(UniqueAxis::A)) => row(
            &[A, B, C, Alpha],
            &[],
            &right(&[Angle::Beta, Angle::Gamma]),
            &[Angle::Alpha],
        ),
        // α = β = γ = 90°.
        (CoordinateSystem::Orthorhombic, None) => row(
            &[A, B, C],
            &[],
            &right(&[Angle::Alpha, Angle::Beta, Angle::Gamma]),
            &[],
        ),
        // a = b; α = β = γ = 90°.
        (CoordinateSystem::Tetragonal, None) => row(
            &[A, C],
            &[&[A, B]],
            &right(&[Angle::Alpha, Angle::Beta, Angle::Gamma]),
            &[],
        ),
        // a = b; α = β = 90°, γ = 120° (hP, and hR on hexagonal axes).
        (CoordinateSystem::Hexagonal, None) => row(
            &[A, C],
            &[&[A, B]],
            &[
                (Angle::Alpha, 90.0),
                (Angle::Beta, 90.0),
                (Angle::Gamma, 120.0),
            ],
            &[],
        ),
        // a = b = c; α = β = γ (hR on rhombohedral axes).
        (CoordinateSystem::Rhombohedral, None) => {
            row(&[A, Alpha], &[&[A, B, C], &[Alpha, Beta, Gamma]], &[], &[])
        }
        // a = b = c; α = β = γ = 90°.
        (CoordinateSystem::Cubic, None) => row(
            &[A],
            &[&[A, B, C]],
            &right(&[Angle::Alpha, Angle::Beta, Angle::Gamma]),
            &[],
        ),
        other => panic!("no printed row for {other:?}"),
    }
}

/// The printed row of a coordinate system of the plane (block "Two dimensions").
fn printed_in_the_plane(system: PlaneCoordinateSystem) -> CellRestrictions {
    use CellParameter::{A, B, Gamma};
    match system {
        // None; a, b, γ§.
        PlaneCoordinateSystem::Oblique => row(&[A, B, Gamma], &[], &[], &[CellAngle::Gamma]),
        // γ = 90°.
        PlaneCoordinateSystem::Rectangular => row(&[A, B], &[], &[(CellAngle::Gamma, 90.0)], &[]),
        // a = b; γ = 90°.
        PlaneCoordinateSystem::Square => row(&[A], &[&[A, B]], &[(CellAngle::Gamma, 90.0)], &[]),
        // a = b; γ = 120°.
        PlaneCoordinateSystem::Hexagonal => {
            row(&[A], &[&[A, B]], &[(CellAngle::Gamma, 120.0)], &[])
        }
    }
}

/// The printed row of the coordinate system of the line (block "One dimension"): none; a.
fn printed_on_the_line(_: LineCoordinateSystem) -> CellRestrictions {
    row(&[CellParameter::A], &[], &[], &[])
}

#[test]
fn the_restrictions_on_the_cell_of_a_setting_are_those_printed_for_its_coordinate_system() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let printed = printed_in_space(s.coordinate_system(), s.unique_axis());
            assert_eq!(s.cell_restrictions(), printed, "{s}");
        }
    }
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let printed = printed_in_space(s.coordinate_system(), s.unique_axis());
            assert_eq!(s.cell_restrictions(), printed, "{s}");
        }
    }
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            let printed = printed_in_the_plane(s.coordinate_system());
            assert_eq!(s.cell_restrictions(), printed, "{s}");
        }
    }
    for &group in LinePointGroup::ALL {
        for &s in group.settings() {
            let printed = printed_on_the_line(s.coordinate_system());
            assert_eq!(s.cell_restrictions(), printed, "{s}");
        }
    }
}

#[test]
fn a_group_with_translations_has_the_coordinate_system_of_its_point_group() {
    fn same<K, const N: usize>()
    where
        K: AffineGroupKey<Operation = AffineOp<N>> + CoordinateSystems,
        K::PointGroup: CoordinateSystems<CoordinateSystem = K::CoordinateSystem>
            + PointGroupKey<Operation = PointOp<N>>,
    {
        for &key in K::ALL {
            for &s in K::settings_of(key) {
                assert_eq!(s.coordinate_system(), s.point_group().coordinate_system());
            }
        }
    }
    same::<PlaneGroup, 2>();
    same::<FriezeGroup, 2>();
    same::<LineGroup, 1>();
}

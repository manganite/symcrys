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
    PointSetting::generated(
        generators,
        CoordinateChange::identity(),
        crate::tolerances::CRYSTAL_CLASS_ORDER,
    )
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

/// The properties a setting decides are those of the standard setting of its group.
fn every_setting_agrees_with_its_standard_setting<K, const N: usize, S>(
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
    every_setting_agrees_with_its_standard_setting(
        super::super::point::SYSTEMS,
        |c: CrystalClass| {
            (
                c.crystal_system(),
                c.is_centrosymmetric(),
                c.is_polar(),
                c.is_enantiomorphic(),
            )
        },
    );
    every_setting_agrees_with_its_standard_setting(
        super::super::plane::SYSTEMS,
        |p: PlanePointGroup| {
            (
                p.crystal_system(),
                p.is_centrosymmetric(),
                p.is_polar(),
                p.is_enantiomorphic(),
            )
        },
    );
    every_setting_agrees_with_its_standard_setting(
        super::super::line::ONE_SYSTEM,
        |l: LinePointGroup| {
            (
                (),
                l.is_centrosymmetric(),
                l.is_polar(),
                l.is_enantiomorphic(),
            )
        },
    );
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
    let setting = CrystalClass::_4Mm.standard_setting();
    let _ = PointSetting::magnetic(
        setting,
        Member::BlackWhite(&[true, false, false]),
        CoordinateChange::identity(),
        crate::tolerances::MAGNETIC_POINT_GROUP_ORDER,
    );
}

#[test]
fn the_assignment_of_a_black_white_group_is_read_back_and_a_grey_group_has_none() {
    let setting = CrystalClass::_4Mm.standard_setting();
    let bound = crate::tolerances::MAGNETIC_POINT_GROUP_ORDER;
    // 4′m′m: 2z = 4z · 4z unprimed, 4z and the mirror m_y primed, the diagonal mirrors not.
    let reversed = [false, true, true];
    let black_white = PointSetting::magnetic(
        setting,
        Member::BlackWhite(&reversed),
        CoordinateChange::identity(),
        bound,
    );
    assert_eq!(
        assignment_in(CrystalClass::_4Mm, black_white.group.elements()),
        Some((setting, reversed.into()))
    );
    let grey = PointSetting::magnetic(setting, Member::Grey, CoordinateChange::identity(), bound);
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
        let standard = <Key<N> as sealed::Operations>::settings_of(key)[0];
        let laue: Vec<PointOp<N>> = with_centre(&linear_parts(
            standard.operations().iter().map(|op| *op.linear_part()),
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
        assert_eq!(K::holohedry_of(k), expected, "{k}");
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

use crate::basis::{CellAngle, CellParameter, CellRestrictions, UniqueAxis};
use crate::catalogue::MagneticPointGroup;
use crate::catalogue::line::LineCoordinateSystem;
use crate::catalogue::plane::PlaneCoordinateSystem;
use crate::catalogue::point::CoordinateSystem;

/// The rows of a block of ITA 2016 Table 2.1.1.1 (p. 143) as their cells, the crystal family
/// carried into the rows that continue it.
fn rows_of(block: &str) -> Vec<Vec<String>> {
    let mut family = String::new();
    let mut rows = Vec::new();
    for line in block.lines() {
        if !line.starts_with("| ") || line.starts_with("| Crystal family") {
            continue;
        }
        let mut cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        if cells[0].is_empty() {
            cells[0].clone_from(&family);
        } else {
            family.clone_from(&cells[0]);
        }
        rows.push(cells);
    }
    rows
}

/// The column of Table 2.1.1.1 of a heading, the same in each block.
fn column(name: &str) -> usize {
    [
        "Crystal family",
        "Symbol",
        "Crystal system",
        "Crystallographic point groups",
        "No. of space groups",
        "Restrictions on cell parameters",
        "Parameters to be determined",
        "Bravais lattices",
    ]
    .iter()
    .position(|&c| c == name)
    .expect("a column of the table")
}

/// The printed restrictions and parameters to be determined as the crate states them. The
/// restrictions, "a = b; alpha = beta = 90 deg, gamma = 120 deg": each chain of `=` ending in a
/// value fixes the angles it names, any other is a set of equal parameters; the parameters,
/// "a, b, c, beta (c)": the mark (c) is the footnote § on the angles taken non-acute.
fn printed(restrictions: &str, parameters: &str) -> CellRestrictions {
    let parameter = |name: &str| name.parse::<CellParameter>().expect("a parameter");
    let angle = |name: &str| name.parse::<CellAngle>().expect("an angle");
    let mut equal_parameters = Vec::new();
    let mut fixed_angles = Vec::new();
    if restrictions != "None" {
        for chain in restrictions.split("; ").flat_map(|part| part.split(", ")) {
            let names: Vec<&str> = chain.split(" = ").collect();
            match names.last().and_then(|last| last.strip_suffix(" deg")) {
                Some(value) => {
                    let value: f64 = value.parse().expect("an angle in degrees");
                    for &name in &names[..names.len() - 1] {
                        fixed_angles.push((angle(name), value));
                    }
                }
                None => equal_parameters.push(names.into_iter().map(parameter).collect()),
            }
        }
    }
    let mut determined = Vec::new();
    let mut non_acute_angles = Vec::new();
    for name in parameters.split(", ") {
        if let Some(name) = name.strip_suffix(" (c)") {
            non_acute_angles.push(angle(name));
            determined.push(parameter(name));
        } else {
            determined.push(parameter(name));
        }
    }
    CellRestrictions {
        parameters: determined,
        equal_parameters,
        fixed_angles,
        non_acute_angles,
    }
}

/// The restrictions with the axes a, b, c renamed b, c, a: those of unique axis a from those of
/// unique axis c, by the cyclic permutation by which ITA derives the monoclinic settings
/// (§ 2.1.3.15, p. 171), which print only unique axes b and c.
fn turned(r: &CellRestrictions) -> CellRestrictions {
    use CellParameter::{A, Alpha, B, Beta, C, Gamma};
    let p = |p: CellParameter| match p {
        A => B,
        B => C,
        C => A,
        Alpha => Beta,
        Beta => Gamma,
        Gamma => Alpha,
    };
    let a = |a: CellAngle| match a {
        CellAngle::Alpha => CellAngle::Beta,
        CellAngle::Beta => CellAngle::Gamma,
        CellAngle::Gamma => CellAngle::Alpha,
    };
    let sorted = |mut v: Vec<CellParameter>| {
        v.sort();
        v
    };
    let mut fixed_angles: Vec<(CellAngle, f64)> =
        r.fixed_angles.iter().map(|&(x, v)| (a(x), v)).collect();
    fixed_angles.sort_by_key(|&(x, _)| x);
    CellRestrictions {
        parameters: sorted(r.parameters.iter().copied().map(p).collect()),
        equal_parameters: r
            .equal_parameters
            .iter()
            .map(|set| sorted(set.iter().copied().map(p).collect()))
            .collect(),
        fixed_angles,
        non_acute_angles: r.non_acute_angles.iter().copied().map(a).collect(),
    }
}

/// The rows of a block of the table keyed by what they print for: each row, its key, its
/// restrictions; a key printed twice (hP, in the trigonal and the hexagonal crystal system) with
/// the same restrictions.
fn keyed<Key: PartialEq + std::fmt::Debug>(
    rows: impl IntoIterator<Item = (Key, CellRestrictions)>,
) -> Vec<(Key, CellRestrictions)> {
    let mut keyed: Vec<(Key, CellRestrictions)> = Vec::new();
    for (key, restrictions) in rows {
        match keyed.iter().find(|(k, _)| *k == key) {
            Some((_, r)) => assert_eq!(*r, restrictions, "{key:?} printed twice"),
            None => keyed.push((key, restrictions)),
        }
    }
    keyed
}

/// The restrictions of the block "Three dimensions" by conventional coordinate system, with the
/// unique axis of the monoclinic one: the hexagonal coordinate system those of hP, the
/// rhombohedral one those of hR on rhombohedral axes; unique axis a turned from c.
fn printed_in_space() -> Vec<((CoordinateSystem, Option<UniqueAxis>), CellRestrictions)> {
    let block = TABLE_2_1_1_1
        .split("\n## ")
        .next()
        .expect("the first block");
    let mut rows = Vec::new();
    for row in rows_of(block) {
        let text = &row[column("Restrictions on cell parameters")];
        let parameters = &row[column("Parameters to be determined")];
        // The row of hR prints the rhombohedral axes before " -- OR -- ".
        let text = text.split(" -- OR -- ").next().expect("restrictions");
        let text = text.split(" (").next().expect("restrictions");
        let family = row[column("Crystal family")]
            .split(' ')
            .next()
            .expect("a family");
        let lattices = row[column("Bravais lattices")].as_str();
        let (system, text) = match (family, lattices) {
            ("Triclinic", _) => (CoordinateSystem::Triclinic, text),
            ("Monoclinic", _) => (CoordinateSystem::Monoclinic, text),
            ("Orthorhombic", _) => (CoordinateSystem::Orthorhombic, text),
            ("Tetragonal", _) => (CoordinateSystem::Tetragonal, text),
            ("Hexagonal", "hP") => (CoordinateSystem::Hexagonal, text),
            ("Hexagonal", "hR") => (CoordinateSystem::Rhombohedral, text),
            ("Cubic", _) => (CoordinateSystem::Cubic, text),
            other => panic!("no coordinate system for {other:?}"),
        };
        match text.split_once(" setting: ") {
            Some(("b-unique", r)) => {
                rows.push(((system, Some(UniqueAxis::B)), printed(r, parameters)));
            }
            Some(("c-unique", r)) => {
                let c = printed(r, parameters);
                rows.push(((system, Some(UniqueAxis::A)), turned(&c)));
                rows.push(((system, Some(UniqueAxis::C)), c));
            }
            Some((other, _)) => panic!("no setting {other}"),
            None => rows.push(((system, None), printed(text, parameters))),
        }
    }
    keyed(rows)
}

/// The restrictions of the block "Two dimensions" by conventional coordinate system, one for each
/// crystal family.
fn printed_in_the_plane() -> Vec<(PlaneCoordinateSystem, CellRestrictions)> {
    let block = TABLE_2_1_1_1
        .split("\n## ")
        .find(|b| b.starts_with("Two dimensions"))
        .expect("the block of two dimensions");
    keyed(rows_of(block).into_iter().map(|row| {
        let system = plane_coordinate_system(&row[column("Crystal family")]);
        let restrictions = printed(
            &row[column("Restrictions on cell parameters")],
            &row[column("Parameters to be determined")],
        );
        (system, restrictions)
    }))
}

/// The restrictions of the block "One dimension", its one row.
fn printed_on_the_line() -> Vec<(LineCoordinateSystem, CellRestrictions)> {
    let block = TABLE_2_1_1_1
        .split("\n## ")
        .find(|b| b.starts_with("One dimension"))
        .expect("the block of one dimension");
    keyed(rows_of(block).into_iter().map(|row| {
        let restrictions = printed(
            &row[column("Restrictions on cell parameters")],
            &row[column("Parameters to be determined")],
        );
        (LineCoordinateSystem, restrictions)
    }))
}

/// The restrictions printed for a key.
fn of<Key: PartialEq + std::fmt::Debug>(
    printed: &[(Key, CellRestrictions)],
    key: &Key,
) -> CellRestrictions {
    printed
        .iter()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("no printed row for {key:?}"))
        .1
        .clone()
}

#[test]
fn the_restrictions_on_the_cell_of_a_setting_are_those_printed_for_its_coordinate_system() {
    let space = printed_in_space();
    assert_eq!(
        space.len(),
        9,
        "seven kinds, the monoclinic one with three unique axes"
    );
    let plane = printed_in_the_plane();
    assert_eq!(plane.len(), 4);
    let line = printed_on_the_line();
    assert_eq!(line.len(), 1);
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let key = (s.coordinate_system(), s.unique_axis());
            assert_eq!(s.cell_restrictions(), of(&space, &key), "{s}");
        }
    }
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let key = (s.coordinate_system(), s.unique_axis());
            assert_eq!(s.cell_restrictions(), of(&space, &key), "{s}");
        }
    }
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            let key = s.coordinate_system();
            assert_eq!(s.cell_restrictions(), of(&plane, &key), "{s}");
        }
    }
    for &group in LinePointGroup::ALL {
        for &s in group.settings() {
            let key = s.coordinate_system();
            assert_eq!(s.cell_restrictions(), of(&line, &key), "{s}");
        }
    }
}

const FRIEZE_GROUPS: &str = include_str!("../../../references/itc/vol-e-2010-frieze-groups.md");

/// The kind of coordinate system of the plane that a crystal family or system of the plane is
/// printed with, by the first word of its name (`Oblique (monoclinic)`).
fn plane_coordinate_system(printed: &str) -> PlaneCoordinateSystem {
    match printed.split(' ').next() {
        Some("Oblique") => PlaneCoordinateSystem::Oblique,
        Some("Rectangular") => PlaneCoordinateSystem::Rectangular,
        Some("Square") => PlaneCoordinateSystem::Square,
        Some("Hexagonal") => PlaneCoordinateSystem::Hexagonal,
        other => panic!("no coordinate system of the plane for {other:?}"),
    }
}

/// The point groups of a printed list, "1, 2 (L)": the marks dropped.
fn point_groups_of(list: &str) -> Vec<String> {
    list.split(", ")
        .map(|g| {
            g.trim_end_matches(" (L)")
                .trim_end_matches(" (H)")
                .to_string()
        })
        .collect()
}

#[test]
fn a_plane_group_has_the_coordinate_system_of_the_crystal_family_of_table_2_1_1_1() {
    let block = TABLE_2_1_1_1
        .split("\n## ")
        .find(|b| b.starts_with("Two dimensions"))
        .expect("the block of two dimensions");
    // Each row with the number of plane-group types it prints, the plane groups of its point
    // groups.
    for row in rows_of(block) {
        let system = plane_coordinate_system(&row[column("Crystal family")]);
        let groups = point_groups_of(&row[column("Crystallographic point groups")]);
        let mut checked = 0;
        for &group in PlaneGroup::ALL {
            for &s in group.settings() {
                if groups.iter().any(|g| g == s.point_group().key().symbol()) {
                    assert_eq!(s.coordinate_system(), system, "{s}");
                    checked += 1;
                }
            }
        }
        let printed: usize = row[column("No. of space groups")]
            .parse()
            .expect("a number of types");
        assert_eq!(checked, printed, "{system:?}");
    }
}

#[test]
fn a_frieze_group_has_the_coordinate_system_of_its_crystal_system_of_vol_e_table_1_2_1_3() {
    // ITC Vol. E (2010) Table 1.2.1.3 (p. 6): the crystal system of the frieze groups of each
    // point group, and the restrictions on its conventional coordinate system, those of the row
    // of the plane of the same name in ITA 2016 Table 2.1.1.1.
    let section = FRIEZE_GROUPS
        .split("\n## ")
        .find(|b| b.starts_with("Table 1.2.1.3"))
        .expect("the section of Table 1.2.1.3");
    let rows: Vec<Vec<String>> = section
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Two-dimensional"))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect();
    assert_eq!(rows.len(), 2);
    let plane = TABLE_2_1_1_1
        .split("\n## ")
        .find(|b| b.starts_with("Two dimensions"))
        .expect("the block of two dimensions");
    let plane = rows_of(plane);
    for row in &rows {
        let system = plane_coordinate_system(&row[0]);
        // The restrictions of the row of the plane of the same name, "γ = 90°" written there as
        // "gamma = 90 deg".
        let in_the_plane = plane
            .iter()
            .find(|r| plane_coordinate_system(&r[column("Crystal family")]) == system)
            .expect("a row of the plane");
        assert_eq!(
            row[3].replace('γ', "gamma").replace('°', " deg"),
            in_the_plane[column("Restrictions on cell parameters")],
            "{system:?}"
        );
        // The row with the number of frieze-group types it prints, those of its point groups.
        let groups = point_groups_of(&row[1]);
        let mut checked = 0;
        for &group in FriezeGroup::ALL {
            for &s in group.settings() {
                if groups.iter().any(|g| g == s.point_group().key().symbol()) {
                    assert_eq!(s.coordinate_system(), system, "{s}");
                    checked += 1;
                }
            }
        }
        let printed: usize = row[2].parse().expect("a number of types");
        assert_eq!(checked, printed, "{system:?}");
    }
}

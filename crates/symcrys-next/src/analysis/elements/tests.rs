//! The symmetry directions are the printed sets: each set is one orbit of directions under the
//! holohedry of its lattice, and each representative of a set carries the same elements; those of
//! space and of the plane are the sets ITA 2016 Table 2.1.3.1 (p. 151) prints.

use super::*;
use crate::catalogue::{CrystalClass, LatticeAxes};
use crate::math::{Matrix, Vector};

/// The holohedry of each family of directions, with the index of the setting.
const HOLOHEDRIES: [(CrystalClass, usize); 6] = [
    (CrystalClass::_2OverM, 1),
    (CrystalClass::Mmm, 1),
    (CrystalClass::_4OverMmm, 1),
    (CrystalClass::_6OverMmm, 1),
    (CrystalClass::Bar3M, 3),
    (CrystalClass::MBar3M, 1),
];

#[test]
fn each_set_of_directions_is_one_orbit_of_the_holohedry() {
    for (class, index) in HOLOHEDRIES {
        let setting = class.setting(index).unwrap();
        let rhombohedral = setting.axes() == Some(LatticeAxes::Rhombohedral);
        // -3m in its setting 3 is the holohedry of rhombohedral axes.
        assert_eq!(rhombohedral, class == CrystalClass::Bar3M, "{class:?}");
        let sets = symmetry_directions(class.crystal_system(), rhombohedral);
        for set in sets {
            let mut orbit: Vec<[i64; 3]> = setting
                .operations()
                .iter()
                .map(|op| {
                    let image = op
                        .linear_part()
                        .checked_apply(&Vector::new(set[0].0))
                        .unwrap();
                    direction(*image.components())
                })
                .collect();
            orbit.sort_unstable();
            orbit.dedup();
            let mut printed: Vec<[i64; 3]> = set.iter().map(|&d| direction(d.0)).collect();
            printed.sort_unstable();
            assert_eq!(orbit, printed, "{class:?} {set:?}");
        }
    }
}

#[test]
fn the_axis_of_an_element_is_a_symmetry_direction_up_to_sign() {
    let ops = CrystalClass::_6OverMmm.default_setting().operations();
    let all: Vec<[i64; 3]> = symmetry_directions(CrystalSystem::Hexagonal, false)
        .iter()
        .flat_map(|set| set.iter().map(|&d| direction(d.0)))
        .collect();
    for e in elements(ops) {
        if let Some(axis) = e.axis() {
            assert!(all.contains(&axis), "{axis:?}");
        }
    }
}

const PLANE_DIRECTIONS: &str =
    include_str!("../../../../../references/itc/vol-a-table-2.1.3.1-plane.md");

/// A printed set of directions, `{[10], [01], [-1-1]}` or `[10]`: its directions in order, a `-`
/// before a digit its sign; directions printed side by side in one entry (`[1-10] [110]`) are
/// taken in turn.
fn direction_set<const N: usize>(cell: &str) -> Vec<[i64; N]> {
    cell.trim_matches(|c| c == '{' || c == '}')
        .split(", ")
        .flat_map(|entry| entry.split(' '))
        .map(|d| {
            let mut components = Vec::new();
            let mut sign = 1;
            for c in d.trim_matches(|c| c == '[' || c == ']').chars() {
                if c == '-' {
                    sign = -1;
                } else {
                    components.push(sign * i64::from(c.to_digit(10).expect("a digit")));
                    sign = 1;
                }
            }
            components.try_into().expect("a component per dimension")
        })
        .collect()
}

#[test]
fn the_symmetry_directions_of_the_plane_lattices_are_those_of_table_2_1_3_1() {
    let rows: Vec<Vec<&str>> = PLANE_DIRECTIONS
        .lines()
        .filter(|l| l.starts_with('|'))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows[0], ["Lattice", "Primary", "Secondary", "Tertiary"]);
    assert!(rows[1].iter().all(|c| c.chars().all(|c| c == '-')));
    assert_eq!(rows.len(), 6);
    for row in &rows[2..] {
        let system = match row[0] {
            "Oblique" => PlaneCrystalSystem::Oblique,
            "Rectangular" => PlaneCrystalSystem::Rectangular,
            "Square" => PlaneCrystalSystem::Square,
            "Hexagonal" => PlaneCrystalSystem::Hexagonal,
            other => panic!("no lattice of the plane {other}"),
        };
        assert_eq!(row[1], "Rotation point in plane");
        let printed: Vec<Vec<[i64; 2]>> = row[2..]
            .iter()
            .filter(|cell| !cell.is_empty())
            .map(|cell| direction_set::<2>(cell))
            .collect();
        let sets: Vec<Vec<[i64; 2]>> = plane_lattice_symmetry_directions(system)
            .iter()
            .map(|set| set.iter().map(|d| d.0).collect())
            .collect();
        assert_eq!(sets, printed, "{system:?}");
    }
}

const DIRECTIONS: &str = include_str!("../../../../../references/itc/vol-a-table-2.1.3.1.md");

/// The sets of directions of a system as the crate gives them.
fn sets_of(system: CrystalSystem, rhombohedral: bool) -> Vec<Vec<[i64; 3]>> {
    symmetry_directions(system, rhombohedral)
        .iter()
        .map(|set| set.iter().map(|d| d.0).collect())
        .collect()
}

#[test]
fn the_symmetry_directions_of_the_lattices_are_those_of_table_2_1_3_1() {
    let rows: Vec<Vec<&str>> = DIRECTIONS
        .lines()
        .filter(|l| l.starts_with('|'))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows[0], ["Lattice", "Primary", "Secondary", "Tertiary"]);
    assert!(rows[1].iter().all(|c| c.chars().all(|c| c == '-')));
    assert_eq!(rows.len(), 10);
    for row in &rows[2..] {
        match row[0] {
            "Triclinic" => {
                assert_eq!(row[1], "None");
                assert_eq!(
                    sets_of(CrystalSystem::Triclinic, false),
                    Vec::<Vec<[i64; 3]>>::new()
                );
            }
            // The positions along a, b and c, of which only the unique axis carries an element:
            // the print gives the unique axes b and c.
            "Monoclinic (a)" => {
                assert_eq!(
                    row[1], "[010] (unique axis b) / [001] (unique axis c)",
                    "the printed entry"
                );
                let sets = sets_of(CrystalSystem::Monoclinic, false);
                assert_eq!(sets.len(), 3);
                assert_eq!(sets[1], [[0, 1, 0]]);
                assert_eq!(sets[2], [[0, 0, 1]]);
            }
            lattice => {
                // The systems whose lattice the row prints, and whether the row gives all their
                // sets or the first ones. The trigonal system in hexagonal axes has the sets of
                // the row Hexagonal, its lattices hP and hR; the row of hR in hexagonal axes gives
                // the primary and secondary sets only, its symbols having no tertiary position.
                let systems: &[(CrystalSystem, bool, bool)] = match lattice {
                    "Orthorhombic" => &[(CrystalSystem::Orthorhombic, false, true)],
                    "Tetragonal" => &[(CrystalSystem::Tetragonal, false, true)],
                    "Hexagonal" => &[
                        (CrystalSystem::Hexagonal, false, true),
                        (CrystalSystem::Trigonal, false, true),
                    ],
                    "Rhombohedral (hexagonal axes)" => &[(CrystalSystem::Trigonal, false, false)],
                    "Rhombohedral (rhombohedral axes)" => &[(CrystalSystem::Trigonal, true, true)],
                    "Cubic" => &[(CrystalSystem::Cubic, false, true)],
                    other => panic!("no lattice {other}"),
                };
                let printed: Vec<Vec<[i64; 3]>> = row[1..]
                    .iter()
                    .filter(|cell| !cell.is_empty())
                    .map(|cell| direction_set::<3>(cell))
                    .collect();
                for &(system, rhombohedral, all) in systems {
                    let sets = sets_of(system, rhombohedral);
                    if all {
                        assert_eq!(sets, printed, "{lattice}: {system:?}");
                    } else {
                        assert_eq!(sets[..printed.len()], printed[..], "{lattice}: {system:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn the_elements_of_point_groups_of_one_two_and_three_dimensions() {
    use crate::catalogue::{CatalogueKey, PlanePointGroup};
    use crate::op::{NonMagnetic, PointOp};
    // The point group m of one dimension.
    let m = [[[1]], [[-1]]].map(|w| PointOp::new(Matrix::new(w), (), NonMagnetic).unwrap());
    let line = elements(&m);
    assert_eq!(signature(&line), [(false, 2), (true, 1)]);
    assert_eq!(line[1].axis(), Some([1]));
    // 4mm: the identity, three rotations (2, 4⁺, 4⁻) and four reflections.
    let group = PlanePointGroup::ALL
        .iter()
        .find(|g| g.to_string() == "4mm")
        .unwrap();
    let plane = elements(group.default_setting().operations());
    assert_eq!(
        signature(&plane),
        [
            (false, 2),
            (false, 2),
            (false, 2),
            (false, 2),
            (true, 1),
            (true, 2),
            (true, 4),
            (true, 4)
        ]
    );
    assert!(
        plane
            .iter()
            .filter(|e| e.proper())
            .all(|e| e.axis().is_none())
    );
    // m-3m: 48 operations, among them the inversion and six fourfold rotoinversions.
    let space = elements(CrystalClass::MBar3M.default_setting().operations());
    assert_eq!(space.len(), 48);
    assert_eq!(
        space
            .iter()
            .filter(|e| !e.proper() && e.order() == 1)
            .count(),
        1
    );
    assert_eq!(
        space
            .iter()
            .filter(|e| !e.proper() && e.order() == 4)
            .count(),
        6
    );
    assert!(
        space
            .iter()
            .filter(|e| e.order() > 1)
            .all(|e| e.axis().is_some())
    );
}

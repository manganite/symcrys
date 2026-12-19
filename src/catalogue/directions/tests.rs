//! The symmetry directions are the printed sets: each set is one orbit of directions under the
//! holohedry of its lattice; those of space and of the plane are the sets ITA 2016 Table 2.1.3.1
//! (p. 151) prints.

use super::*;
use crate::analysis::elements::direction;
use crate::catalogue::CrystalClass;
use crate::math::Vector;

/// The holohedry of each lattice system with directions, with the number of its setting on the
/// lattices of the system.
const HOLOHEDRIES: [(LatticeSystem, CrystalClass, usize); 6] = [
    (LatticeSystem::Monoclinic, CrystalClass::_2OverM, 1),
    (LatticeSystem::Orthorhombic, CrystalClass::Mmm, 1),
    (LatticeSystem::Tetragonal, CrystalClass::_4OverMmm, 1),
    (LatticeSystem::Hexagonal, CrystalClass::_6OverMmm, 1),
    (LatticeSystem::Rhombohedral, CrystalClass::Bar3M, 3),
    (LatticeSystem::Cubic, CrystalClass::MBar3M, 1),
];

#[test]
fn each_set_of_directions_is_one_orbit_of_the_holohedry() {
    for (system, class, number) in HOLOHEDRIES {
        let setting = class.setting(number).unwrap();
        assert_eq!(setting.lattice_system(), system, "{class:?} {number}");
        for set in system.symmetry_directions() {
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
            assert_eq!(orbit, printed, "{system:?} {set:?}");
        }
    }
}

const PLANE_DIRECTIONS: &str = include_str!("../../../references/itc/vol-a-table-2.1.3.1-plane.md");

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
            "Oblique" => PlaneLatticeSystem::Oblique,
            "Rectangular" => PlaneLatticeSystem::Rectangular,
            "Square" => PlaneLatticeSystem::Square,
            "Hexagonal" => PlaneLatticeSystem::Hexagonal,
            other => panic!("no lattice of the plane {other}"),
        };
        assert_eq!(row[1], "Rotation point in plane");
        let printed: Vec<Vec<[i64; 2]>> = row[2..]
            .iter()
            .filter(|cell| !cell.is_empty())
            .map(|cell| direction_set::<2>(cell))
            .collect();
        let sets: Vec<Vec<[i64; 2]>> = system
            .symmetry_directions()
            .iter()
            .map(|set| set.iter().map(|d| d.0).collect())
            .collect();
        assert_eq!(sets, printed, "{system:?}");
    }
}

const DIRECTIONS: &str = include_str!("../../../references/itc/vol-a-table-2.1.3.1.md");

/// The sets of directions of a lattice system as the crate gives them.
fn sets_of(system: LatticeSystem) -> Vec<Vec<[i64; 3]>> {
    system
        .symmetry_directions()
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
                    sets_of(LatticeSystem::Triclinic),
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
                let sets = sets_of(LatticeSystem::Monoclinic);
                assert_eq!(sets.len(), 3);
                assert_eq!(sets[1], [[0, 1, 0]]);
                assert_eq!(sets[2], [[0, 0, 1]]);
            }
            lattice => {
                // The lattice system whose lattices the row prints, and whether the row gives all
                // its sets or the first ones. A setting of a point group has no centring: on
                // hexagonal axes it is on the lattices of hP, whose sets begin with the primary
                // and secondary ones of the row of hR in hexagonal axes, which has no tertiary
                // position.
                let (system, all) = match lattice {
                    "Orthorhombic" => (LatticeSystem::Orthorhombic, true),
                    "Tetragonal" => (LatticeSystem::Tetragonal, true),
                    "Hexagonal" => (LatticeSystem::Hexagonal, true),
                    "Rhombohedral (hexagonal axes)" => (LatticeSystem::Hexagonal, false),
                    "Rhombohedral (rhombohedral axes)" => (LatticeSystem::Rhombohedral, true),
                    "Cubic" => (LatticeSystem::Cubic, true),
                    other => panic!("no lattice {other}"),
                };
                let printed: Vec<Vec<[i64; 3]>> = row[1..]
                    .iter()
                    .filter(|cell| !cell.is_empty())
                    .map(|cell| direction_set::<3>(cell))
                    .collect();
                let sets = sets_of(system);
                if all {
                    assert_eq!(sets, printed, "{lattice}: {system:?}");
                } else {
                    assert_eq!(sets[..printed.len()], printed[..], "{lattice}: {system:?}");
                }
            }
        }
    }
}

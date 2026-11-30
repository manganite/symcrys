//! The symmetry directions are the printed sets: each set is one orbit of directions under the
//! holohedry of its lattice, and each representative of a set carries the same elements.

use super::*;
use crate::catalogue::{CrystalClass, LatticeAxes};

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
        if let Some(axis) = e.axis {
            assert!(all.contains(&axis), "{axis:?}");
        }
    }
}

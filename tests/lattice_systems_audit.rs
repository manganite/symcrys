//! The lattice systems, bases and symmetry directions agree across the families that share them:
//! a crystal class has the lattice systems and the lattice bases of its white group in every
//! setting, and the trigonal and the hexagonal system have the same lattice symmetry directions.

use symcrys::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{CatalogueKey, DirectionElements, Uvw};

#[test]
fn a_crystal_class_has_the_lattice_systems_and_bases_of_its_white_group() {
    for &c in CrystalClass::ALL {
        let white = MagneticPointGroup::White(c);
        assert_eq!(c.lattice_systems(), white.lattice_systems(), "{c}");
        for s in c.settings() {
            let w = white.setting(s.number()).unwrap();
            assert_eq!(s.lattice_basis(), w.lattice_basis(), "{c} {}", s.number());
        }
    }
}

#[test]
fn the_trigonal_and_the_hexagonal_system_have_the_same_lattice_symmetry_directions() {
    assert_eq!(
        directions(CrystalSystem::Trigonal),
        directions(CrystalSystem::Hexagonal)
    );
}

/// The symmetry directions of the standard settings of the classes of a system, by position, which
/// are those of its lattices.
fn directions(system: CrystalSystem) -> Vec<Vec<Uvw<3>>> {
    let mut all = CrystalClass::ALL
        .iter()
        .filter(|c| c.crystal_system() == system)
        .map(|c| {
            c.standard_setting()
                .symbol_positions()
                .iter()
                .map(|p| {
                    p.directions
                        .iter()
                        .map(DirectionElements::direction)
                        .collect()
                })
                .collect::<Vec<Vec<Uvw<3>>>>()
        });
    let first = all.next().expect("a system has classes");
    assert!(all.all(|d| d == first), "{system:?}");
    first
}

//! The lattice systems, bases and symmetry directions agree across the families that share them:
//! a crystal class has the lattice systems and the lattice bases of its white group in every
//! setting, and the trigonal and the hexagonal system have the same lattice symmetry directions.

use symcrys_next::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys_next::magnetic_point_groups::MagneticPointGroup;
use symcrys_next::{CatalogueKey, lattice_symmetry_directions};

#[test]
fn a_crystal_class_has_the_lattice_systems_and_bases_of_its_white_group() {
    for &c in CrystalClass::ALL {
        let white = MagneticPointGroup::White(c);
        assert_eq!(c.lattice_systems(), white.lattice_systems(), "{c}");
        for s in c.settings() {
            let w = white.setting(s.index()).unwrap();
            assert_eq!(s.lattice_basis(), w.lattice_basis(), "{c} {}", s.index());
        }
    }
}

#[test]
fn the_trigonal_and_the_hexagonal_system_have_the_same_lattice_symmetry_directions() {
    assert_eq!(
        lattice_symmetry_directions(CrystalSystem::Trigonal),
        lattice_symmetry_directions(CrystalSystem::Hexagonal)
    );
}

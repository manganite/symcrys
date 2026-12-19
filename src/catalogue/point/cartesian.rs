//! The crystal classes, a family of three dimensions: what they give the Cartesian frame of their
//! settings, the basis of each, and the cache of the Cartesian group and generators of each
//! setting, the group answering the site symmetry and orbits of Cartesian directions.

use crate::basis::{LatticeCell, RhombohedralCell};
use crate::cartesian::{Basis, CartesianFamily, CartesianSetting, changed, hexagonal, orthonormal};
use crate::catalogue::{Cache, CrystalClass, LatticeSystem, Setting};
use crate::op::NonMagnetic;

static SETTINGS: Cache<CrystalClass, Box<[CartesianSetting<3, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<3, NonMagnetic> for CrystalClass {
    /// By the lattice system of the setting: the hexagonal basis for the hexagonal one, the
    /// obverse rhombohedral basis of that hexagonal cell for the rhombohedral one (ITA 2016
    /// Table 1.5.1.1, p. 78), the orthonormal basis otherwise.
    fn exact_basis_of(setting: Setting<Self>) -> Basis<3> {
        match setting.lattice_system() {
            LatticeSystem::Hexagonal => hexagonal(),
            LatticeSystem::Rhombohedral => {
                let rhombohedral = LatticeCell::HR(RhombohedralCell::default())
                    .change_to(LatticeCell::HR(RhombohedralCell::Rhombohedral))
                    .expect("two cells of the lattice hR");
                changed(&hexagonal(), rhombohedral.linear_part())
            }
            LatticeSystem::Triclinic
            | LatticeSystem::Monoclinic
            | LatticeSystem::Orthorhombic
            | LatticeSystem::Tetragonal
            | LatticeSystem::Cubic => orthonormal(),
        }
    }

    fn cartesian_settings() -> &'static Cache<Self, Box<[CartesianSetting<3, NonMagnetic>]>> {
        &SETTINGS
    }
}

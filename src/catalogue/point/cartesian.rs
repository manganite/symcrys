//! The crystal classes, a family of three dimensions: what they give the Cartesian frame of their
//! settings, the basis of each, and the cache of the Cartesian group and generators of each
//! setting, the group answering the site symmetry and orbits of Cartesian directions.

use crate::basis::{LatticeCell, RhombohedralCell};
use crate::cartesian::{Basis, CartesianFamily, CartesianSetting, changed, hexagonal, orthonormal};
use crate::catalogue::{AxialSystem, Cache, CrystalClass, CrystalSystem, Setting};
use crate::op::NonMagnetic;

static SETTINGS: Cache<CrystalClass, Box<[CartesianSetting<3, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<3, NonMagnetic> for CrystalClass {
    /// The orthonormal basis, but the hexagonal one for the hexagonal crystal family and, with
    /// rhombohedral axes, the obverse rhombohedral basis of that hexagonal cell (ITA 2016
    /// Table 1.5.1.1, p. 78).
    fn exact_basis_of(setting: Setting<Self>) -> Basis<3> {
        let system = setting.key().crystal_system();
        if !matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal) {
            return orthonormal();
        }
        if setting.axes() != Some(AxialSystem::Rhombohedral) {
            return hexagonal();
        }
        let rhombohedral = LatticeCell::HR(RhombohedralCell::default())
            .change_to(LatticeCell::HR(RhombohedralCell::Rhombohedral))
            .expect("two cells of the lattice hR");
        changed(&hexagonal(), rhombohedral.linear_part())
    }

    fn cartesian_settings() -> &'static Cache<Self, Box<[CartesianSetting<3, NonMagnetic>]>> {
        &SETTINGS
    }
}

//! The magnetic point groups, a family of three dimensions: what they give the Cartesian frame of
//! their settings, the basis of each, and the cache of the Cartesian group and generators of each
//! setting, the group answering the site symmetry and orbits of Cartesian directions.

use crate::cartesian::{Basis, CartesianFamily, CartesianSetting};
use crate::catalogue::{Cache, CrystalClass, MagneticPointGroup, Setting};
use crate::op::{Magnetic, NonMagnetic};

static SETTINGS: Cache<MagneticPointGroup, Box<[CartesianSetting<3, Magnetic>]>> = Cache::new();

impl CartesianFamily<3, Magnetic> for MagneticPointGroup {
    /// The basis of the crystal class in its setting.
    fn exact_basis_of(setting: Setting<Self>) -> Basis<3> {
        <CrystalClass as CartesianFamily<3, NonMagnetic>>::exact_basis_of(
            setting.family_group_map().setting(),
        )
    }

    fn cartesian_settings() -> &'static Cache<Self, Box<[CartesianSetting<3, Magnetic>]>> {
        &SETTINGS
    }
}

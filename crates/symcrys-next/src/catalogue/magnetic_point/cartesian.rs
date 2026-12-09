//! The magnetic point groups, a family of three dimensions: what they give the Cartesian frame of
//! their settings, and the identification of a caller's Cartesian operations.

use crate::cartesian::{Basis, CartesianFamily, CartesianGroup};
use crate::catalogue::{Cache, CrystalClass, MagneticPointGroup, Setting};
use crate::op::{Magnetic, NonMagnetic};

static GROUPS: Cache<MagneticPointGroup, Box<[CartesianGroup<3, Magnetic>]>> = Cache::new();

impl CartesianFamily<3, Magnetic> for MagneticPointGroup {
    /// The basis of the crystal class in its setting.
    fn lattice_basis_of(setting: Setting<Self>) -> Basis<3> {
        <CrystalClass as CartesianFamily<3, NonMagnetic>>::lattice_basis_of(setting.class_setting())
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<3, Magnetic>]>> {
        &GROUPS
    }
}

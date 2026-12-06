//! The magnetic point groups, a family of three dimensions: what they give the Cartesian site
//! symmetry and orbits of their settings.

use crate::cartesian::{CartesianFamily, CartesianGroup, CartesianOp};
use crate::catalogue::{Cache, MagneticPointGroup, Setting};
use crate::op::Magnetic;

static GROUPS: Cache<MagneticPointGroup, Box<[CartesianGroup<3, Magnetic>]>> = Cache::new();

impl CartesianFamily<3, Magnetic> for MagneticPointGroup {
    fn cartesian_operations_of(setting: Setting<Self>) -> &'static [CartesianOp<3, Magnetic>] {
        setting.cartesian_operations()
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<3, Magnetic>]>> {
        &GROUPS
    }
}

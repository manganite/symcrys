//! The crystal classes, a family of three dimensions: what they give the Cartesian site symmetry,
//! orbits and Wyckoff positions of their settings.

use crate::cartesian::{CartesianFamily, CartesianGroup, CartesianOp};
use crate::catalogue::{Cache, CrystalClass, Setting};
use crate::op::NonMagnetic;

static GROUPS: Cache<CrystalClass, Box<[CartesianGroup<3, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<3, NonMagnetic> for CrystalClass {
    fn cartesian_operations_of(setting: Setting<Self>) -> &'static [CartesianOp<3, NonMagnetic>] {
        setting.cartesian_operations()
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<3, NonMagnetic>]>> {
        &GROUPS
    }
}

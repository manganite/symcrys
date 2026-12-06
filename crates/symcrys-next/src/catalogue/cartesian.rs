//! The families of point groups of the catalogue whose settings have Cartesian operations, the
//! crystal classes and the magnetic point groups, both of three dimensions: what they give the
//! Cartesian site symmetry, orbits and Wyckoff positions of their settings.

use super::{Cache, CrystalClass, MagneticPointGroup, Setting};
use crate::cartesian::{CartesianFamily, CartesianGroup, CartesianOp};
use crate::op::{Magnetic, NonMagnetic};

static CLASSES: Cache<CrystalClass, Box<[CartesianGroup<3, NonMagnetic>]>> = Cache::new();

static MAGNETIC: Cache<MagneticPointGroup, Box<[CartesianGroup<3, Magnetic>]>> = Cache::new();

impl CartesianFamily<3, NonMagnetic> for CrystalClass {
    fn cartesian_operations_of(setting: Setting<Self>) -> &'static [CartesianOp<3, NonMagnetic>] {
        setting.cartesian_operations()
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<3, NonMagnetic>]>> {
        &CLASSES
    }
}

impl CartesianFamily<3, Magnetic> for MagneticPointGroup {
    fn cartesian_operations_of(setting: Setting<Self>) -> &'static [CartesianOp<3, Magnetic>] {
        setting.cartesian_operations()
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<3, Magnetic>]>> {
        &MAGNETIC
    }
}

//! The magnetic point groups, a family of three dimensions: what they give the descriptions of the
//! operations of their settings.

use super::MagneticPointGroup;
use crate::analysis::descriptions::{DescriptionFamily, OperationDescription};
use crate::catalogue::{Cache, LatticeAxes, Setting};
use crate::lattice::Uvw;

static DESCRIPTIONS: Cache<MagneticPointGroup, Box<[Box<[OperationDescription<3>]>]>> =
    Cache::new();

impl DescriptionFamily<3> for MagneticPointGroup {
    fn symmetry_directions_of(setting: Setting<Self>) -> &'static [&'static [Uvw<3>]] {
        let rhombohedral = setting.axes() == Some(LatticeAxes::Rhombohedral);
        setting
            .key()
            .crystal_system()
            .symmetry_directions(rhombohedral)
    }

    fn descriptions() -> &'static Cache<Self, Box<[Box<[OperationDescription<3>]>]>> {
        &DESCRIPTIONS
    }
}

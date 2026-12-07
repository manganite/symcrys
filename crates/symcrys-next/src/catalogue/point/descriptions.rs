//! The crystal classes, a family of three dimensions: what they give the descriptions of the
//! operations of their settings.

use super::{CrystalClass, LatticeAxes};
use crate::analysis::descriptions::{DescriptionFamily, SettingDescriptions};
use crate::catalogue::{Cache, Setting};
use crate::lattice::Uvw;

static DESCRIPTIONS: Cache<CrystalClass, Box<[SettingDescriptions<3>]>> = Cache::new();

impl DescriptionFamily<3> for CrystalClass {
    fn symmetry_directions_of(setting: Setting<Self>) -> &'static [&'static [Uvw<3>]] {
        let rhombohedral = setting.axes() == Some(LatticeAxes::Rhombohedral);
        setting
            .key()
            .crystal_system()
            .symmetry_directions(rhombohedral)
    }

    fn descriptions() -> &'static Cache<Self, Box<[SettingDescriptions<3>]>> {
        &DESCRIPTIONS
    }
}

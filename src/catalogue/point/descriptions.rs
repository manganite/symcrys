//! The crystal classes, a family of three dimensions: what they give the descriptions of the
//! operations of their settings.

use super::CrystalClass;
use crate::analysis::descriptions::{DescriptionFamily, SettingDescriptions};
use crate::basis::Uvw;
use crate::catalogue::{Cache, Setting};

static DESCRIPTIONS: Cache<CrystalClass, Box<[SettingDescriptions<3>]>> = Cache::new();

impl DescriptionFamily<3> for CrystalClass {
    fn symmetry_directions_of(setting: Setting<Self>) -> &'static [&'static [Uvw<3>]] {
        setting.coordinate_system().symmetry_directions()
    }

    fn descriptions() -> &'static Cache<Self, Box<[SettingDescriptions<3>]>> {
        &DESCRIPTIONS
    }
}

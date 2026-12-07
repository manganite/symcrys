//! The plane point groups, a family of two dimensions: what they give the descriptions of the
//! operations of their settings.

use super::PlanePointGroup;
use crate::analysis::descriptions::{DescriptionFamily, SettingDescriptions};
use crate::catalogue::{Cache, Setting};
use crate::lattice::Uvw;

static DESCRIPTIONS: Cache<PlanePointGroup, Box<[SettingDescriptions<2>]>> = Cache::new();

impl DescriptionFamily<2> for PlanePointGroup {
    fn symmetry_directions_of(setting: Setting<Self>) -> &'static [&'static [Uvw<2>]] {
        setting.key().crystal_system().symmetry_directions()
    }

    fn descriptions() -> &'static Cache<Self, Box<[SettingDescriptions<2>]>> {
        &DESCRIPTIONS
    }
}

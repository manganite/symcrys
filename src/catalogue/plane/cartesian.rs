//! The plane point groups, a family of two dimensions: what they give the Cartesian frame of their
//! settings, the basis of each, and the cache of the Cartesian group and generators of each
//! setting, the group answering the site symmetry and orbits of Cartesian directions.

use crate::cartesian::{Basis, CartesianFamily, CartesianSetting, hexagonal, orthonormal};
use crate::catalogue::plane::PlaneCoordinateSystem;
use crate::catalogue::{Cache, PlanePointGroup, Setting};
use crate::op::NonMagnetic;

static SETTINGS: Cache<PlanePointGroup, Box<[CartesianSetting<2, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<2, NonMagnetic> for PlanePointGroup {
    /// By the conventional coordinate system of the setting: the hexagonal basis for the
    /// hexagonal one, the orthonormal basis otherwise.
    fn exact_basis_of(setting: Setting<Self>) -> Basis<2> {
        match setting.coordinate_system() {
            PlaneCoordinateSystem::Hexagonal => hexagonal(),
            PlaneCoordinateSystem::Oblique
            | PlaneCoordinateSystem::Rectangular
            | PlaneCoordinateSystem::Square => orthonormal(),
        }
    }

    fn cartesian_settings() -> &'static Cache<Self, Box<[CartesianSetting<2, NonMagnetic>]>> {
        &SETTINGS
    }
}

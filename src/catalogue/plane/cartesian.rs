//! The plane point groups, a family of two dimensions: what they give the Cartesian frame of their
//! settings, the basis of each, and the cache of the Cartesian group and generators of each
//! setting, the group answering the site symmetry and orbits of Cartesian directions.

use crate::cartesian::{Basis, CartesianFamily, CartesianSetting, hexagonal, orthonormal};
use crate::catalogue::{Cache, PlaneLatticeSystem, PlanePointGroup, Setting};
use crate::op::NonMagnetic;

static SETTINGS: Cache<PlanePointGroup, Box<[CartesianSetting<2, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<2, NonMagnetic> for PlanePointGroup {
    /// The orthonormal basis, but the hexagonal one for the hexagonal lattice system.
    fn exact_basis_of(setting: Setting<Self>) -> Basis<2> {
        if setting.lattice_system() == PlaneLatticeSystem::Hexagonal {
            hexagonal()
        } else {
            orthonormal()
        }
    }

    fn cartesian_settings() -> &'static Cache<Self, Box<[CartesianSetting<2, NonMagnetic>]>> {
        &SETTINGS
    }
}

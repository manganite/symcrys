//! The plane point groups, a family of two dimensions: what they give the Cartesian frame of their
//! settings, the basis of each, and the cache of their Cartesian groups, which answer the site
//! symmetry and orbits of Cartesian directions.

use crate::cartesian::{Basis, CartesianFamily, CartesianSetting, hexagonal, orthonormal};
use crate::catalogue::{Cache, PlaneLatticeSystem, PlanePointGroup, Setting};
use crate::op::NonMagnetic;

static GROUPS: Cache<PlanePointGroup, Box<[CartesianSetting<2, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<2, NonMagnetic> for PlanePointGroup {
    /// The orthonormal basis, but the hexagonal one for the hexagonal lattice system.
    fn exact_basis_of(setting: Setting<Self>) -> Basis<2> {
        if setting.lattice_system() == PlaneLatticeSystem::Hexagonal {
            hexagonal()
        } else {
            orthonormal()
        }
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianSetting<2, NonMagnetic>]>> {
        &GROUPS
    }
}

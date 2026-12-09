//! The plane point groups, a family of two dimensions: what they give the Cartesian frame of their
//! settings, and the identification of a caller's Cartesian operations.

use crate::cartesian::{Basis, CartesianFamily, CartesianGroup, hexagonal, orthonormal};
use crate::catalogue::{Cache, PlaneCrystalSystem, PlanePointGroup, Setting};
use crate::op::NonMagnetic;

static GROUPS: Cache<PlanePointGroup, Box<[CartesianGroup<2, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<2, NonMagnetic> for PlanePointGroup {
    /// The orthonormal basis, but the hexagonal one for the hexagonal system.
    fn lattice_basis_of(setting: Setting<Self>) -> Basis<2> {
        if setting.key().crystal_system() == PlaneCrystalSystem::Hexagonal {
            hexagonal()
        } else {
            orthonormal()
        }
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<2, NonMagnetic>]>> {
        &GROUPS
    }
}

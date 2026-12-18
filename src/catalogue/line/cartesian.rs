//! The point groups of one dimension, a family of one dimension: what they give the Cartesian frame
//! of their settings, the basis of each, and the cache of the Cartesian group and generators of
//! each setting, the group answering the site symmetry and orbits of Cartesian directions.

use super::LinePointGroup;
use crate::cartesian::{Basis, CartesianFamily, CartesianSetting, orthonormal};
use crate::catalogue::{Cache, Setting};
use crate::op::NonMagnetic;

static SETTINGS: Cache<LinePointGroup, Box<[CartesianSetting<1, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<1, NonMagnetic> for LinePointGroup {
    /// The orthonormal basis.
    fn exact_basis_of(_: Setting<Self>) -> Basis<1> {
        orthonormal()
    }

    fn cartesian_settings() -> &'static Cache<Self, Box<[CartesianSetting<1, NonMagnetic>]>> {
        &SETTINGS
    }
}

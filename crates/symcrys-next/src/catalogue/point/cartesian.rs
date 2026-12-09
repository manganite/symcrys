//! The crystal classes, a family of three dimensions: what they give the Cartesian frame of their
//! settings, the basis of each, and the cache of their Cartesian groups, which answer the site
//! symmetry and orbits of Cartesian directions.

use crate::cartesian::{Basis, CartesianFamily, CartesianGroup, changed, hexagonal, orthonormal};
use crate::catalogue::{Cache, CrystalClass, CrystalSystem, LatticeAxes, Setting};
use crate::lattice::{LatticeCell, RhombohedralCell, cell_transformation};
use crate::op::NonMagnetic;

static GROUPS: Cache<CrystalClass, Box<[CartesianGroup<3, NonMagnetic>]>> = Cache::new();

impl CartesianFamily<3, NonMagnetic> for CrystalClass {
    /// The orthonormal basis, but the hexagonal one for the hexagonal family and, with
    /// rhombohedral axes, the obverse rhombohedral basis of that hexagonal cell (ITA 2016
    /// Table 1.5.1.1, p. 78).
    fn exact_basis_of(setting: Setting<Self>) -> Basis<3> {
        let system = setting.key().crystal_system();
        if !matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal) {
            return orthonormal();
        }
        if setting.axes() != Some(LatticeAxes::Rhombohedral) {
            return hexagonal();
        }
        let rhombohedral = cell_transformation(
            LatticeCell::HR(RhombohedralCell::default()),
            LatticeCell::HR(RhombohedralCell::Rhombohedral),
        )
        .expect("two cells of the lattice hR");
        changed(&hexagonal(), rhombohedral.linear_part())
    }

    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<3, NonMagnetic>]>> {
        &GROUPS
    }
}

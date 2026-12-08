//! Site symmetry, orbits and Wyckoff positions of a Cartesian direction under the operations of a
//! setting of the catalogue ([`Setting::site_symmetry_with`] and its relatives), decided within a tolerance as for a caller's Cartesian group
//! (`docs/conventions.md`, "Site symmetry and Wyckoff positions of the point groups"): the
//! setting's Cartesian operations, the whole group in its order, are its group, so that the indices
//! are those of [`operations`](crate::Setting::operations).
//!
//! One implementation serves every family of point groups whose settings have Cartesian
//! operations, a capability of the family ([`family::CartesianFrame`]): the crystal classes and
//! the magnetic point groups, of three dimensions.

use super::directions::{CartesianOrbitEntry, CartesianSiteSymmetry};
use super::group::CartesianGroup;
use super::operation::CartesianOp;
use crate::analysis::orbits::family::{LocatedWith, SitesWith};
use crate::analysis::wyckoff::{Family, WyckoffPosition, conjugate_of};
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::error::Result;
use crate::math::Vector;
use crate::op::{NonMagnetic, PointOp, TimeReversal};
use crate::tolerances::{Directions, Tolerance};

/// What a family of point groups with a Cartesian frame gives the Cartesian site symmetry and
/// orbits of its settings: implemented by the families of the catalogue whose settings have
/// Cartesian operations (the module `cartesian` of each family in the catalogue).
pub(crate) trait CartesianFamily<const N: usize, T: TimeReversal>:
    PointGroupKey<Operation = PointOp<N, T>>
{
    /// The Cartesian operations of a setting, in the order of its operations.
    fn cartesian_operations_of(setting: Setting<Self>) -> &'static [CartesianOp<N, T>];

    /// The cache of the Cartesian groups of the settings of the family.
    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<N, T>]>>;
}

pub(crate) mod family {
    use super::{CATALOGUE, CartesianFamily, CartesianGroup};
    use crate::catalogue::{PointGroupKey, Setting};
    use crate::op::{PointOp, TimeReversal};
    use crate::tolerances::Tolerance;

    /// The families of point groups whose settings have Cartesian operations in dimension N, with
    /// time reversal T: the crystal classes and the magnetic point groups.
    pub trait CartesianFrame<const N: usize, T: TimeReversal>:
        PointGroupKey<Operation = PointOp<N, T>>
    {
        /// The Cartesian operations of a setting as a Cartesian group.
        fn cartesian_group_of(setting: Setting<Self>) -> &'static CartesianGroup<N, T>;
    }

    impl<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal> CartesianFrame<N, T> for K {
        fn cartesian_group_of(setting: Setting<Self>) -> &'static CartesianGroup<N, T> {
            let all = K::cartesian_groups().get(setting.key(), |key| {
                K::settings_of(key)
                    .iter()
                    .map(|&s| {
                        CartesianGroup::new(K::cartesian_operations_of(s), Tolerance::default())
                            .expect(CATALOGUE)
                    })
                    .collect()
            });
            &all[setting.index() - 1]
        }
    }
}

const CATALOGUE: &str =
    "the Cartesian operations of a setting of the catalogue are an orthogonal group";

impl<K, const N: usize, T> SitesWith<K, N> for PointOp<N, T>
where
    K: family::CartesianFrame<N, T>,
    T: TimeReversal,
{
    type Kind = Directions;
    type Symmetry = CartesianSiteSymmetry<N>;
    type Entry = CartesianOrbitEntry<N>;

    fn site_symmetry_with_of(
        setting: Setting<K>,
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<CartesianSiteSymmetry<N>> {
        K::cartesian_group_of(setting).site_symmetry(&direction, tolerance)
    }

    fn orbit_with_of(
        setting: Setting<K>,
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<Vec<CartesianOrbitEntry<N>>> {
        K::cartesian_group_of(setting).orbit(&direction, tolerance)
    }
}

impl<K, const N: usize> LocatedWith<K, N> for PointOp<N>
where
    K: family::CartesianFrame<N, NonMagnetic> + Family<N>,
{
    type Kind = Directions;
    type Position = WyckoffPosition<N>;

    fn wyckoff_position_with_of(
        setting: Setting<K>,
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<&'static WyckoffPosition<N>> {
        let site = K::cartesian_group_of(setting)
            .site_symmetry(&direction, tolerance)?
            .operations;
        Ok(conjugate_of(setting, &site))
    }
}

//! The Cartesian group of a setting of the catalogue ([`Setting::cartesian_group`]), which decides
//! the site symmetry and orbit of a Cartesian direction within a tolerance as for a caller's
//! Cartesian group (`docs/conventions.md`, "Site symmetry of Cartesian directions"): the setting's
//! Cartesian operations, the whole group in its order, are its group, so that the indices are
//! those of [`operations`](crate::Setting::operations).
//!
//! One implementation serves every family of point groups whose settings have Cartesian
//! operations, a capability of the family ([`family::CartesianFrame`]): the crystal classes and
//! the magnetic point groups, of three dimensions.

use super::group::CartesianGroup;
use super::operation::CartesianOp;
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::op::{PointOp, TimeReversal};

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

impl<K: PointGroupKey> Setting<K> {
    /// The Cartesian operations of the setting as a Cartesian group, in the order of
    /// [`operations`](Self::operations), so that its indices are those of the setting: of a
    /// crystal class and of a magnetic point group. It answers the questions of a Cartesian
    /// direction within a [`Tolerance<Directions>`](crate::tolerances::Directions): its site
    /// symmetry ([`CartesianGroup::site_symmetry`]) and orbit ([`CartesianGroup::orbit`]). The
    /// operations of a setting are exact, so that every tolerance is accepted, the least normal
    /// one too.
    ///
    /// ```
    /// use symcrys_next::{Tolerance, Vector};
    /// use symcrys_next::crystal_classes::CrystalClass;
    ///
    /// let mmm = CrystalClass::Mmm.default_setting();
    /// // 10⁻⁶ from the twofold axis along z.
    /// let site = mmm
    ///     .cartesian_group()
    ///     .site_symmetry(&Vector::new([1e-6, 0.0, 1.0]), Tolerance::default())?;
    /// assert_eq!((site.operations.len(), site.multiplicity), (4, 2));
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    #[must_use]
    pub fn cartesian_group<const N: usize, T: TimeReversal>(self) -> &'static CartesianGroup<N, T>
    where
        K: family::CartesianFrame<N, T>,
    {
        K::cartesian_group_of(self)
    }
}

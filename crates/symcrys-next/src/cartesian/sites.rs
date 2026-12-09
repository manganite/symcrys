//! The Cartesian group of a setting of the catalogue ([`Setting::cartesian_group`]), which decides
//! the site symmetry and orbit of a Cartesian direction within a tolerance as for a caller's
//! Cartesian group (`docs/conventions.md`, "Site symmetry of Cartesian directions"): the setting's
//! Cartesian operations, the whole group in its order, are its group, so that the indices are
//! those of [`operations`](crate::Setting::operations).
//!
//! One implementation serves every family of point groups whose settings have Cartesian
//! operations, a capability of the family ([`family::CartesianFrame`]): the crystal classes, the
//! magnetic point groups, the plane point groups and the point groups of one dimension.

use super::frame::{Basis, cartesian_operations_of, to_matrix};
use super::group::CartesianGroup;
use super::operation::CartesianOp;
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::op::{PointOp, TimeReversal};
use crate::tolerances::Tolerance;

/// What a family of point groups gives the Cartesian frame of its settings: implemented by the
/// families of the catalogue whose settings have Cartesian operations (the module `cartesian` of
/// each family in the catalogue).
pub(crate) trait CartesianFamily<const N: usize, T: TimeReversal>:
    PointGroupKey<Operation = PointOp<N, T>>
{
    /// The basis of a setting in the Cartesian frame, exact (`docs/conventions.md`, "Cartesian
    /// frame").
    fn lattice_basis_of(setting: Setting<Self>) -> Basis<N>;

    /// The cache of the Cartesian groups of the settings of the family.
    fn cartesian_groups() -> &'static Cache<Self, Box<[CartesianGroup<N, T>]>>;

    /// The Cartesian operations of a setting, in the order of its operations.
    fn cartesian_operations_of(setting: Setting<Self>) -> &'static [CartesianOp<N, T>] {
        group_of(setting).operations()
    }
}

/// The Cartesian operations of a setting as a Cartesian group, made once.
fn group_of<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(
    setting: Setting<K>,
) -> &'static CartesianGroup<N, T> {
    let all = K::cartesian_groups().get(setting.key(), |key| {
        K::settings_of(key)
            .iter()
            .map(|&s| {
                CartesianGroup::new(&cartesian_operations_of(s), Tolerance::default())
                    .expect(CATALOGUE)
            })
            .collect()
    });
    &all[setting.index() - 1]
}

pub(crate) mod family {
    use super::{CartesianFamily, CartesianGroup, group_of, to_matrix};
    use crate::catalogue::{PointGroupKey, Setting};
    use crate::math::Matrix;
    use crate::op::{PointOp, TimeReversal};

    /// The families of point groups whose settings have Cartesian operations in dimension N, with
    /// time reversal T: the crystal classes, the magnetic point groups, the plane point groups and
    /// the point groups of one dimension.
    pub trait CartesianFrame<const N: usize, T: TimeReversal>:
        PointGroupKey<Operation = PointOp<N, T>>
    {
        /// The Cartesian operations of a setting as a Cartesian group.
        fn cartesian_group_of(setting: Setting<Self>) -> &'static CartesianGroup<N, T>;

        /// The basis of a setting in the Cartesian frame.
        fn lattice_basis_of(setting: Setting<Self>) -> Matrix<f64, N>;
    }

    impl<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal> CartesianFrame<N, T> for K {
        fn cartesian_group_of(setting: Setting<Self>) -> &'static CartesianGroup<N, T> {
            group_of(setting)
        }

        fn lattice_basis_of(setting: Setting<Self>) -> Matrix<f64, N> {
            to_matrix(&<K as CartesianFamily<N, T>>::lattice_basis_of(setting))
        }
    }
}

const CATALOGUE: &str =
    "the Cartesian operations of a setting of the catalogue are an orthogonal group";

impl<K: PointGroupKey> Setting<K> {
    /// The Cartesian operations of the setting as a Cartesian group, in the order of
    /// [`operations`](Self::operations), so that its indices are those of the setting: of a
    /// crystal class, a magnetic point group, a plane point group and a point group of one
    /// dimension. It answers the questions of a Cartesian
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

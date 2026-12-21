//! The Cartesian group of a setting of the catalogue ([`Setting::cartesian_group`]), which decides
//! the site symmetry and orbit of a Cartesian direction within a tolerance as for a caller's
//! Cartesian group (`docs/conventions.md`, "Site symmetry of Cartesian directions"): the setting's
//! Cartesian operations, the whole group in its order, are its group, so that the indices are
//! those of [`operations`](crate::Setting::operations).
//!
//! One implementation serves every family of point groups whose settings have Cartesian
//! operations, a capability of the family ([`family::CartesianFrame`]): the crystal classes, the
//! magnetic point groups, the plane point groups and the point groups of one dimension. The slot
//! of a setting in the cache of its family holds its Cartesian generators beside its group
//! ([`Setting::cartesian_generators`]).

use super::frame::{Basis, to_matrix};
use super::group::CartesianGroup;
use super::operation::CartesianOp;
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::op::{PointOp, TimeReversal};

/// What a family of point groups gives the Cartesian frame of its settings: implemented by the
/// families of the catalogue whose settings have Cartesian operations (the module `cartesian` of
/// each family in the catalogue).
pub(crate) trait CartesianFamily<const N: usize, T: TimeReversal>:
    PointGroupKey<Operation = PointOp<N, T>>
{
    /// The basis of a setting in the Cartesian frame, exact (`docs/conventions.md`, "Cartesian
    /// frame").
    fn exact_basis_of(setting: Setting<Self>) -> Basis<N>;

    /// The cache of the Cartesian settings of the family: of each setting its Cartesian group and
    /// its Cartesian generators.
    fn cartesian_settings() -> &'static Cache<Self, Box<[CartesianSetting<N, T>]>>;

    /// The Cartesian operations of a setting, in the order of its operations.
    fn cartesian_operations_of(setting: Setting<Self>) -> &'static [CartesianOp<N, T>] {
        group_of(setting).operations()
    }
}

/// What the cache of a family holds for a setting: its Cartesian operations as a Cartesian
/// group, and its Cartesian generators, made together once.
pub(crate) struct CartesianSetting<const N: usize, T: TimeReversal> {
    /// The Cartesian operations as a Cartesian group, in the order of the operations.
    group: CartesianGroup<N, T>,
    /// The Cartesian generators, in the order of the generators.
    generators: Box<[CartesianOp<N, T>]>,
}

/// The Cartesian group and generators of a setting, made once.
fn setting_of<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(
    setting: Setting<K>,
) -> &'static CartesianSetting<N, T> {
    let all = K::cartesian_settings().get(setting.key(), |key| {
        K::settings_of(key)
            .iter()
            .map(|&s| {
                let group = CartesianGroup::of_setting(s);
                let generators = at_generators(s.generators(), s.operations(), group.operations());
                CartesianSetting { group, generators }
            })
            .collect()
    });
    &all[setting.number() - 1]
}

/// The Cartesian operations of a setting as a Cartesian group.
fn group_of<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(
    setting: Setting<K>,
) -> &'static CartesianGroup<N, T> {
    &setting_of(setting).group
}

/// The Cartesian generators of a setting, in the order of its generators.
fn generators_of<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(
    setting: Setting<K>,
) -> &'static [CartesianOp<N, T>] {
    &setting_of(setting).generators
}

/// The Cartesian operations `cartesian`, in the order of `operations`, at the indices of
/// `generators` among them, so that the Cartesian generators are those of the one conversion of
/// the operations.
///
/// # Panics
///
/// Where a generator is none of the operations, a fault of the library's data.
fn at_generators<const N: usize, T: TimeReversal>(
    generators: &[PointOp<N, T>],
    operations: &[PointOp<N, T>],
    cartesian: &[CartesianOp<N, T>],
) -> Box<[CartesianOp<N, T>]> {
    generators
        .iter()
        .map(|g| {
            let i = operations
                .iter()
                .position(|op| op == g)
                .expect("a generator of a setting is one of its operations");
            cartesian[i]
        })
        .collect()
}

pub(crate) mod family {
    use super::{CartesianFamily, CartesianGroup, CartesianOp, generators_of, group_of, to_matrix};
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

        /// The Cartesian generators of a setting, in the order of its generators.
        fn cartesian_generators_of(setting: Setting<Self>) -> &'static [CartesianOp<N, T>];

        /// The basis of a setting in the Cartesian frame.
        fn lattice_basis_of(setting: Setting<Self>) -> Matrix<f64, N>;
    }

    impl<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal> CartesianFrame<N, T> for K {
        fn cartesian_group_of(setting: Setting<Self>) -> &'static CartesianGroup<N, T> {
            group_of(setting)
        }

        fn cartesian_generators_of(setting: Setting<Self>) -> &'static [CartesianOp<N, T>] {
            generators_of(setting)
        }

        fn lattice_basis_of(setting: Setting<Self>) -> Matrix<f64, N> {
            to_matrix(&K::exact_basis_of(setting))
        }
    }
}

impl<K: PointGroupKey> Setting<K> {
    /// The Cartesian operations of the setting as a Cartesian group, in the order of
    /// [`operations`](Self::operations), so that its indices are those of the setting: of a
    /// crystal class, a magnetic point group, a plane point group and a point group of one
    /// dimension. It answers the questions of a Cartesian direction within a
    /// [`Tolerance<Directions>`](crate::tolerances::Directions): its site symmetry
    /// ([`CartesianGroup::site_symmetry_with`]) and orbit ([`CartesianGroup::orbit_with`]). The
    /// operations of a setting are exact, so that every tolerance is accepted, the least normal
    /// one too.
    ///
    /// ```
    /// use symcrys::Vector;
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let mmm = CrystalClass::Mmm.standard_setting();
    /// // 10⁻⁶ from the twofold axis along z.
    /// let site = mmm
    ///     .cartesian_group()
    ///     .site_symmetry(Vector::new([1e-6, 0.0, 1.0]))?;
    /// assert_eq!((site.operations.len(), site.multiplicity), (4, 2));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    #[must_use]
    pub fn cartesian_group<const N: usize, T: TimeReversal>(self) -> &'static CartesianGroup<N, T>
    where
        K: family::CartesianFrame<N, T>,
    {
        K::cartesian_group_of(self)
    }
}

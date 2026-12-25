//! The Cartesian group of a setting of the catalogue ([`Setting::cartesian_group`]), which decides
//! the site symmetry and orbit of a Cartesian direction within a tolerance as for a caller's
//! Cartesian group (`docs/process/conventions.md`, "Site symmetry of Cartesian directions"): the
//! setting's Cartesian operations, the whole group in its order, are its group, so that the indices
//! are those of [`operations`](crate::Setting::operations).
//!
//! One implementation serves every family of point groups whose settings have Cartesian
//! operations, a capability of the family ([`family::CartesianFrame`]): the crystal classes, the
//! magnetic point groups, the plane point groups and the point groups of one dimension. The slot
//! of a setting in the cache of its family holds its Cartesian generators beside its group
//! ([`Setting::cartesian_generators`]).

use super::frame::{Basis, to_matrix};
use super::group::CartesianGroup;
use super::operation::CartesianOp;
use crate::analysis::orbits::family::{Directed, Listed};
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::error::Result;
use crate::math::Vector;
use crate::op::{PointOp, TimeReversal};
use crate::tolerances::{Directions, Tolerance};

/// What a family of point groups gives the Cartesian frame of its settings: implemented by the
/// families of the catalogue whose settings have Cartesian operations (the module `cartesian` of
/// each family in the catalogue).
pub(crate) trait CartesianFamily<const N: usize, T: TimeReversal>:
    PointGroupKey<Operation = PointOp<N, T>>
{
    /// The basis of a setting in the Cartesian frame, exact (`docs/process/conventions.md`,
    /// "Cartesian frame").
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
    /// The Cartesian group of the setting: its operations as orthogonal matrices, in the order of
    /// [`operations`](Self::operations), as a group to be asked about directions in Cartesian
    /// coordinates.
    ///
    /// It gives the site symmetry and the orbit of such a direction within a tolerance
    /// ([`CartesianGroup::site_symmetry_with`]), with the indices of the operations of the setting;
    /// as these are exact, every tolerance is accepted. The axes of the setting lie in the
    /// Cartesian frame as [`cartesian_operations`](Self::cartesian_operations) states. Settings of
    /// point groups have it.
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

    /// The Wyckoff position of a direction in Cartesian coordinates, such as the normal of a
    /// surface, within the tolerance [`EPSILON`](crate::EPSILON), 10⁻⁵, as
    /// [`cartesian_wyckoff_position_with`](Self::cartesian_wyckoff_position_with) gives it.
    ///
    /// # Errors
    ///
    /// As [`cartesian_wyckoff_position_with`](Self::cartesian_wyckoff_position_with).
    ///
    /// # Panics
    ///
    /// Where a site symmetry is that of no position, a fault of the crate.
    pub fn cartesian_wyckoff_position<const N: usize, T: TimeReversal>(
        self,
        direction: Vector<f64, N>,
    ) -> Result<&'static <PointOp<N, T> as Listed<K>>::Position>
    where
        K: family::CartesianFrame<N, T>,
        PointOp<N, T>: Directed<K>,
    {
        crate::error::named("Setting::cartesian_wyckoff_position", || {
            self.cartesian_wyckoff_position_with(direction, Tolerance::default())
        })
    }

    /// The Wyckoff position of a direction in Cartesian coordinates, within a tolerance: that of
    /// the points on the direction, seen from the origin.
    ///
    /// The direction lies in the frame of the
    /// [`cartesian_operations`](Self::cartesian_operations), and it is set onto an axis or a plane
    /// as [`CartesianGroup::site_symmetry_with`] of the [`cartesian_group`](Self::cartesian_group)
    /// sets it. The two always agree: the position is that of the site symmetry found there. The
    /// tolerance is the distance of the unit vector from the element.
    /// [`wyckoff_position_with`](Self::wyckoff_position_with), of a point by its coordinates in the
    /// basis, compares each coordinate instead, so that near the tolerance its answer can be another
    /// for the same direction.
    ///
    /// The position `o`, the origin where it is a position of its own, is that of no direction.
    /// Settings of point groups have the method.
    ///
    /// ```
    /// use symcrys::{Tolerance, Vector};
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let m3m = CrystalClass::MBar3M.standard_setting();
    /// // 1.2·10⁻⁴ from the mirror plane x,y,y.
    /// let pole = Vector::new([0.390_524, 0.650_873, 0.651_042]);
    /// assert_eq!(m3m.cartesian_wyckoff_position(pole)?.letter(), 'f'); // the general position
    /// let on_the_plane = m3m.cartesian_wyckoff_position_with(pole, Tolerance::new(1e-3)?)?;
    /// assert_eq!(on_the_plane.site_symmetry_symbol(), "..m");
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`](crate::Error::ZeroVector) for the zero vector;
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a component that is not finite.
    ///
    /// # Panics
    ///
    /// Where a site symmetry is that of no position, a fault of the crate.
    pub fn cartesian_wyckoff_position_with<const N: usize, T: TimeReversal>(
        self,
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<&'static <PointOp<N, T> as Listed<K>>::Position>
    where
        K: family::CartesianFrame<N, T>,
        PointOp<N, T>: Directed<K>,
    {
        crate::error::named("Setting::cartesian_wyckoff_position_with", || {
            let site = self
                .cartesian_group()
                .site_symmetry_with(direction, tolerance)?;
            PointOp::position_of_site_symmetry(self, &site.operations)
        })
    }
}

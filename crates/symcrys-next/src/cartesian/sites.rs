//! Site symmetry, orbits and Wyckoff positions of a Cartesian direction under the operations of a
//! setting of the catalogue, decided within a tolerance as for a caller's Cartesian group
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
use crate::analysis::wyckoff::WyckoffPosition;
use crate::analysis::wyckoff::family::Positions;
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

impl<K: PointGroupKey> Setting<K> {
    /// The site symmetry of a Cartesian direction within `tolerance`: the operations of the setting
    /// that fix it, as a caller's Cartesian group of the same operations decides it
    /// ([`CartesianGroup::site_symmetry`]), with the indices of
    /// [`operations`](Self::operations). The direction is set onto the symmetry element it lies on
    /// within the tolerance, and its multiplicity is the order of the group over that of the site
    /// symmetry. Time reversal does not change a direction, so in a magnetic point group an
    /// operation counts with or without it. Asked of the families whose settings have Cartesian
    /// operations: the crystal classes and the magnetic point groups.
    ///
    /// ```
    /// use symcrys_next::{Tolerance, Vector};
    /// use symcrys_next::crystal_classes::CrystalClass;
    ///
    /// let mmm = CrystalClass::Mmm.default_setting();
    /// // 10⁻⁶ from the twofold axis along z.
    /// let site = mmm.site_symmetry_with(Vector::new([1e-6, 0.0, 1.0]), Tolerance::default())?;
    /// assert_eq!((site.operations.len(), site.multiplicity), (4, 2));
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// The operations of a setting are exact, so that every tolerance is accepted, the least
    /// normal one too.
    ///
    /// The settings of the plane point groups have no Cartesian operations, so the call does not
    /// compile:
    ///
    /// ```compile_fail
    /// use symcrys_next::{Tolerance, Vector};
    /// use symcrys_next::plane_point_groups::PlanePointGroup;
    ///
    /// let s = PlanePointGroup::_4Mm.default_setting();
    /// let _ = s.site_symmetry_with(Vector::new([1.0, 0.0]), Tolerance::default());
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a component that is not finite;
    /// [`Error::ZeroVector`](crate::Error::ZeroVector) for the zero vector.
    pub fn site_symmetry_with<const N: usize, T: TimeReversal>(
        self,
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<CartesianSiteSymmetry<N>>
    where
        K: family::CartesianFrame<N, T>,
    {
        K::cartesian_group_of(self).site_symmetry(&direction, tolerance)
    }

    /// The orbit of a Cartesian direction within `tolerance`, as
    /// [`CartesianGroup::orbit`] gives it for the operations of the setting, with the indices of
    /// [`operations`](Self::operations).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with).
    pub fn orbit_with<const N: usize, T: TimeReversal>(
        self,
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<Vec<CartesianOrbitEntry<N>>>
    where
        K: family::CartesianFrame<N, T>,
    {
        K::cartesian_group_of(self).orbit(&direction, tolerance)
    }

    /// The Wyckoff position of a Cartesian direction within `tolerance`: the one whose first face
    /// has a site symmetry conjugate to that of the direction, the site symmetry decided as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it (`docs/conventions.md`, "Site
    /// symmetry and Wyckoff positions of the point groups"). Asked of the families with Cartesian
    /// operations and Wyckoff positions: the crystal classes.
    ///
    /// ```
    /// use symcrys_next::{Tolerance, Vector};
    /// use symcrys_next::crystal_classes::CrystalClass;
    ///
    /// let m3m = CrystalClass::MBar3M.default_setting();
    /// let position = m3m.wyckoff_position_with(Vector::new([1.0, 1.0, 1e-6]), Tolerance::default())?;
    /// assert_eq!(position.letter(), 'c'); // [110], m.m2
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with).
    ///
    /// # Panics
    ///
    /// Where a site symmetry is that of no position, a fault of the crate.
    pub fn wyckoff_position_with<const N: usize>(
        self,
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<&'static WyckoffPosition<N>>
    where
        K: family::CartesianFrame<N, NonMagnetic> + Positions<N>,
    {
        let site = self.site_symmetry_with(direction, tolerance)?.operations;
        Ok(K::conjugate_of(self, &site)
            .expect("every site symmetry of a point group is that of one of its positions"))
    }
}

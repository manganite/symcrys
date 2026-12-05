//! Site symmetry, orbits and Wyckoff positions of a Cartesian direction under the operations of a
//! setting of the catalogue, decided within a tolerance as for a caller's Cartesian group
//! (`docs/conventions.md`, "Site symmetry and Wyckoff positions of the point groups"): the
//! setting's Cartesian operations, the whole group in its order, are its group, so that the indices
//! are those of [`operations`](crate::Setting::operations).

use super::directions::{CartesianOrbitEntry, CartesianSiteSymmetry};
use super::group::CartesianGroup;
use crate::analysis::wyckoff::WyckoffPosition;
use crate::analysis::wyckoff::conjugate_position;
use crate::catalogue::{Cache, CrystalClass, MagneticPointGroup, Setting};
use crate::error::Result;
use crate::math::Vector;
use crate::op::{Magnetic, NonMagnetic};
use crate::tolerances::{Directions, Tolerance};

/// The Cartesian operations of each setting of a group as a Cartesian group.
type Groups<T> = Box<[CartesianGroup<3, T>]>;

static CLASSES: Cache<CrystalClass, Groups<NonMagnetic>> = Cache::new();
static MAGNETIC: Cache<MagneticPointGroup, Groups<Magnetic>> = Cache::new();

const CATALOGUE: &str =
    "the Cartesian operations of a setting of the catalogue are an orthogonal group";

impl Setting<CrystalClass> {
    fn cartesian_group(self) -> &'static CartesianGroup<3, NonMagnetic> {
        let all = CLASSES.get(self.key(), |class| {
            class
                .settings()
                .iter()
                .map(|s| {
                    CartesianGroup::new(s.cartesian_operations(), Tolerance::default())
                        .expect(CATALOGUE)
                })
                .collect()
        });
        &all[self.index() - 1]
    }

    /// The site symmetry of a Cartesian direction within `tolerance`: the operations of the setting
    /// that fix it, as a caller's Cartesian group of the same operations decides it
    /// ([`CartesianGroup::site_symmetry`]), with the indices of
    /// [`operations`](Self::operations). The direction is set onto the symmetry element it lies on
    /// within the tolerance, and its multiplicity is the order of the class over that of the site
    /// symmetry.
    ///
    /// ```
    /// use symcrys_next::{CrystalClass, Tolerance, Vector};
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
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a component that is not finite;
    /// [`Error::ZeroVector`](crate::Error::ZeroVector) for the zero vector.
    pub fn site_symmetry_with(
        self,
        direction: Vector<f64, 3>,
        tolerance: Tolerance<Directions>,
    ) -> Result<CartesianSiteSymmetry<3>> {
        self.cartesian_group().site_symmetry(&direction, tolerance)
    }

    /// The orbit of a Cartesian direction within `tolerance`, as
    /// [`CartesianGroup::orbit`] gives it for the operations of the setting, with the indices of
    /// [`operations`](Self::operations).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with).
    pub fn orbit_with(
        self,
        direction: Vector<f64, 3>,
        tolerance: Tolerance<Directions>,
    ) -> Result<Vec<CartesianOrbitEntry<3>>> {
        self.cartesian_group().orbit(&direction, tolerance)
    }

    /// The Wyckoff position of a Cartesian direction within `tolerance`: the one whose first face
    /// has a site symmetry conjugate to that of the direction, the site symmetry decided as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it (`docs/conventions.md`, "Site
    /// symmetry and Wyckoff positions of the point groups").
    ///
    /// ```
    /// use symcrys_next::{CrystalClass, Tolerance, Vector};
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
    pub fn wyckoff_position_with(
        self,
        direction: Vector<f64, 3>,
        tolerance: Tolerance<Directions>,
    ) -> Result<&'static WyckoffPosition> {
        let site = self.site_symmetry_with(direction, tolerance)?.operations;
        Ok(
            conjugate_position(self.group(), &site, self.wyckoff_positions())
                .expect("every site symmetry of a class is that of one of its positions"),
        )
    }
}

impl Setting<MagneticPointGroup> {
    fn cartesian_group(self) -> &'static CartesianGroup<3, Magnetic> {
        let all = MAGNETIC.get(self.key(), |group| {
            group
                .settings()
                .iter()
                .map(|s| {
                    CartesianGroup::new(s.cartesian_operations(), Tolerance::default())
                        .expect(CATALOGUE)
                })
                .collect()
        });
        &all[self.index() - 1]
    }

    /// The site symmetry of a Cartesian direction within `tolerance`, as for the crystal classes
    /// ([`Setting::<CrystalClass>::site_symmetry_with`](crate::Setting::site_symmetry_with)); time
    /// reversal does not change a direction, so an operation counts with or without it.
    ///
    /// # Errors
    ///
    /// As for the crystal classes.
    pub fn site_symmetry_with(
        self,
        direction: Vector<f64, 3>,
        tolerance: Tolerance<Directions>,
    ) -> Result<CartesianSiteSymmetry<3>> {
        self.cartesian_group().site_symmetry(&direction, tolerance)
    }

    /// The orbit of a Cartesian direction within `tolerance`, as for the crystal classes.
    ///
    /// # Errors
    ///
    /// As for the crystal classes.
    pub fn orbit_with(
        self,
        direction: Vector<f64, 3>,
        tolerance: Tolerance<Directions>,
    ) -> Result<Vec<CartesianOrbitEntry<3>>> {
        self.cartesian_group().orbit(&direction, tolerance)
    }
}

//! Site symmetry, orbits and Wyckoff positions of the points of a plane group, modulo the lattice
//! ℤ², and of a frieze group, modulo the lattice ℤa, in the basis of the conventional cell
//! (`docs/conventions.md`, "Points of the plane"; for the frieze groups the same rules with y kept
//! as it is, "Frieze groups").
//!
//! An exact point is decided exactly. A point in floating point is set onto the Wyckoff position
//! it lies on within a tolerance, per coordinate modulo the lattice: the most special position
//! within the tolerance, the nearest of those of equal multiplicity; its site symmetry and orbit
//! are those of the point set there, so that the three questions never disagree.

use super::AffineOrbitEntry;
use super::caller::{exactly_at, orbit};
use super::placement::{located_f64, place, to_f64};
use crate::analysis::elements::fixed::{FixedSet, shifted};
use crate::analysis::wyckoff::AffineWyckoffPosition;
use crate::analysis::wyckoff::plane::{PlaneSetting, position_of};
use crate::catalogue::{FriezeGroup, PlaneGroup, Setting};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::math::exact::{self, BigFraction};
use crate::math::{Matrix, Rational, Vector};
use crate::tolerances::{Points, Tolerance};

const OPERATION: &str = "site symmetry and orbit of a point";

pub(crate) mod sealed {
    use crate::error::Result;
    use crate::math::Vector;
    use crate::tolerances::{Points, Tolerance};

    /// Where a point lies: its position, the point modulo the lattice (set onto its element for
    /// a point in floating point) and its site symmetry with the lattice translations.
    pub struct Located<P, const N: usize> {
        pub position: usize,
        pub point: P,
        pub operations: Vec<usize>,
        pub translations: Vec<Vector<i64, N>>,
    }

    /// The setting a point is analysed in, a setting of a group with a lattice of translations of
    /// the catalogue.
    #[derive(Clone, Copy)]
    pub struct Of(pub(crate) &'static dyn crate::analysis::wyckoff::plane::AnySetting);

    impl Of {
        /// The setting with the 1-based `index` among `settings`.
        pub(crate) fn from_settings<S>(settings: &'static [S], index: usize) -> Self
        where
            S: crate::analysis::wyckoff::plane::PlaneSetting + Sync,
        {
            Self(&settings[index - 1])
        }
    }

    /// What the analyses ask of a point; not part of the public interface.
    pub trait Point<const N: usize>: Sized + Copy {
        /// The Wyckoff position, the point and its site symmetry in a plane group or a frieze
        /// group.
        fn locate(self, setting: Of, tolerance: Tolerance<Points>) -> Result<Located<Self, N>>;

        /// The distance per coordinate of a point of this kind.
        type Distance: Copy + PartialEq + PartialOrd + std::fmt::Debug;

        /// The distances per coordinate to the Wyckoff positions of a plane group or a frieze
        /// group.
        fn wyckoff_distances_in(
            self,
            setting: Of,
        ) -> Result<Vec<crate::analysis::WyckoffDistance<Self, Self::Distance>>>;

        /// The orbit in a plane group or a frieze group, from the point placed exactly.
        fn orbit_in(
            self,
            setting: Of,
            tolerance: Tolerance<Points>,
        ) -> Result<Vec<super::super::AffineOrbitEntry<Self>>>;
    }
}

/// A point of the plane, in the basis of the conventional cell: exact, a [`Vector<Rational, 2>`],
/// decided exactly; or in floating point, a [`Vector<f64, 2>`], decided within a tolerance
/// ([`Tolerance<Points>`]). `N` is the dimension.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Point<const N: usize>: sealed::Point<N> + PartialEq + std::fmt::Debug {}

impl Point<2> for Vector<Rational, 2> {}
impl Point<2> for Vector<f64, 2> {}

/// The site symmetry of a point of a group with a lattice of translations: the operations of the
/// group that map it onto itself modulo the lattice, a subgroup, each with the lattice translation
/// that makes it fix the point. `N` is the dimension, `P` the kind of point ([`Point`]).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct AffineSiteSymmetry<const N: usize, P> {
    /// The point modulo the lattice, in [0, 1)ᴺ (for a frieze group x in [0, 1), y as it is): an
    /// exact point as given; a point in floating point set onto the symmetry element it lies on
    /// within the tolerance (for a setting, the element of its Wyckoff position), which removes its
    /// deviation. The point set onto its element is exact, then each coordinate correctly rounded:
    /// one below the subnormal range becomes zero, and one that rounds to 1 is written 0, with the
    /// translations of that representative.
    pub point: P,
    /// The 0-based indices of the operations, ascending, in
    /// [`operations`](Setting::operations) of a setting or in
    /// [`reduced_operations`](crate::group::AffineGroup::reduced_operations) of a caller's group:
    /// those whose W·x + w differs from the point x by a lattice vector.
    pub operations: Vec<usize>,
    /// Per operation (W, w), in the same order, the lattice translation t with W·x + w + t = x:
    /// the operations of the site-symmetry group are (W, w + t).
    pub translations: Vec<Vector<i64, N>>,
    /// The number of points equivalent to it per cell of the lattice of the group, the centring
    /// included: of ℤᴺ for a plane group and a caller's group (in a supercell, every translation
    /// besides ℤᴺ), per period a of ℤa for a frieze group. The order of the group modulo its
    /// lattice divided by that of the site symmetry.
    pub multiplicity: usize,
    /// Whether it lies in the general position: its site symmetry is the identity alone.
    pub general: bool,
}

/// The Wyckoff position of a site: the general position for the identity alone; else the
/// position of the element the site group fixes, a rotation point where it holds a rotation, at
/// `point`; otherwise a group {1, m}, the point on the line of the reflection, (I − W)·x = w + t.
fn position<S: PlaneSetting>(
    setting: S,
    operations: &[usize],
    translations: &[Vector<i64, 2>],
    point: impl FnOnce() -> Result<Vector<Rational, 2>>,
) -> Result<usize> {
    if operations.len() == 1 {
        return Ok(0);
    }
    let ops = setting.operations();
    let rotation = operations.iter().any(|&i| {
        let w = ops[i].linear_part();
        w.det() == Ok(1) && *w != Matrix::identity()
    });
    let element = if rotation {
        FixedSet::point(&point()?, setting.translations())?
    } else {
        let (i, t) = operations
            .iter()
            .zip(translations)
            .find(|&(&i, _)| ops[i].linear_part().det() == Ok(-1))
            .expect("a site group of order 2 without a rotation holds a reflection");
        // The reflection (W, w + t) fixes the point: its line is its location.
        let line = shifted(&ops[*i], t.components())?
            .describe()?
            .location
            .expect("a reflection has its line");
        FixedSet::new(&line, setting.translations())?
    };
    Ok(position_of(setting, &element))
}

impl sealed::Point<2> for Vector<f64, 2> {
    type Distance = f64;

    fn wyckoff_distances_in(
        self,
        setting: sealed::Of,
    ) -> Result<Vec<crate::analysis::WyckoffDistance<Self, f64>>> {
        let q = crate::analysis::distances::exact_point(&self, setting.translations())?;
        crate::analysis::distances::per_coordinate_f64(setting, &q)
    }

    fn locate(
        self,
        setting: sealed::Of,
        tolerance: Tolerance<Points>,
    ) -> Result<sealed::Located<Self, 2>> {
        let t = setting.translations();
        let found = place(setting.operations(), &self, tolerance, t)?;
        // A rotation point of the catalogue has small exact coordinates.
        let position = position(setting, &found.operations, &found.translations, || {
            Ok(Vector::new([
                found.point[0].to_rational(OPERATION)?,
                found.point[1].to_rational(OPERATION)?,
            ]))
        })?;
        let written = located_f64(setting.operations(), found, t)?;
        Ok(sealed::Located {
            position,
            point: written.point,
            operations: written.operations,
            translations: written.translations,
        })
    }

    fn orbit_in(
        self,
        setting: sealed::Of,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<AffineOrbitEntry<Self>>> {
        let t = setting.translations();
        let found = place(setting.operations(), &self, tolerance, t)?;
        orbit(setting.group(), &found, |x| Ok(to_f64(x, t)))
    }
}

impl sealed::Point<2> for Vector<Rational, 2> {
    type Distance = Rational;

    fn wyckoff_distances_in(
        self,
        setting: sealed::Of,
    ) -> Result<Vec<crate::analysis::WyckoffDistance<Self, Rational>>> {
        crate::analysis::distances::per_coordinate_exact(setting, &self)
    }

    fn locate(
        self,
        setting: sealed::Of,
        _tolerance: Tolerance<Points>,
    ) -> Result<sealed::Located<Self, 2>> {
        let lattice = setting.translations();
        let x = lattice.reduce(&self)?;
        let found = exactly_at(
            setting.operations(),
            exact::components(x.components()),
            lattice,
        )?;
        let position = position(setting, &found.operations, &found.translations, || Ok(x))?;
        Ok(sealed::Located {
            position,
            point: x,
            operations: found.operations,
            translations: found.translations,
        })
    }

    fn orbit_in(
        self,
        setting: sealed::Of,
        _tolerance: Tolerance<Points>,
    ) -> Result<Vec<AffineOrbitEntry<Self>>> {
        let t = setting.translations();
        let found = exactly_at(
            setting.operations(),
            t.reduce(&self)?.components().map(BigFraction::of),
            t,
        )?;
        orbit(setting.group(), &found, |x| {
            Ok(Vector::new(exact::to_rationals(x, OPERATION)?))
        })
    }
}

impl PlaneSetting for sealed::Of {
    fn operations(self) -> &'static [crate::op::AffineOp<2>] {
        self.0.any_operations()
    }

    fn group(
        self,
    ) -> &'static crate::group::Group<crate::group::AffineLaw<2, crate::op::NonMagnetic>> {
        self.0.any_group()
    }

    fn centring(self) -> &'static [Vector<Rational, 2>] {
        self.0.any_centring()
    }

    fn system(self) -> crate::catalogue::PlaneCrystalSystem {
        self.0.any_system()
    }

    fn translations(self) -> &'static TranslationLattice<2> {
        self.0.any_translations()
    }

    fn positions(self) -> &'static crate::analysis::wyckoff::plane::Positions {
        self.0.any_positions()
    }
}

fn located<P: Point<2>>(
    setting: sealed::Of,
    point: P,
    tolerance: Tolerance<Points>,
) -> Result<sealed::Located<P, 2>> {
    point.locate(setting, tolerance)
}

fn site_symmetry<P: Point<2>>(
    setting: sealed::Of,
    located: sealed::Located<P, 2>,
) -> AffineSiteSymmetry<2, P> {
    AffineSiteSymmetry {
        point: located.point,
        multiplicity: setting.group().order() / located.operations.len(),
        general: located.operations.len() == 1,
        operations: located.operations,
        translations: located.translations,
    }
}

impl Setting<PlaneGroup> {
    /// The site symmetry of a point: the operations that map it onto itself modulo the lattice,
    /// each with the lattice translation that makes it fix the point. An exact point is decided
    /// exactly; a point in floating point within the tolerance
    /// [`EPSILON`](crate::tolerances::EPSILON) ([`site_symmetry_with`](Self::site_symmetry_with)).
    ///
    /// ```
    /// use symcrys_next::{Rational, Vector};
    /// use symcrys_next::plane_groups::PlaneGroup;
    ///
    /// let p4mm = PlaneGroup::P4mm.default_setting();
    /// let third = |n| Rational::new(n, 3).unwrap();
    /// let site = p4mm.site_symmetry(Vector::new([third(1), third(2)])).unwrap();
    /// // -y,-x maps 1/3,2/3 onto -2/3,-1/3, which the lattice translation (1, 1) brings back.
    /// assert_eq!(site.operations, [0, 7]);
    /// assert_eq!(site.translations[1], Vector::new([1, 1]));
    /// assert_eq!(site.multiplicity, 4);
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate in floating point that is not
    /// finite.
    pub fn site_symmetry<P: Point<2>>(self, point: P) -> Result<AffineSiteSymmetry<2, P>> {
        let of = sealed::Of::from_settings(self.key().settings(), self.index());
        Ok(site_symmetry(of, located(of, point, Tolerance::default())?))
    }

    /// The site symmetry of a point in floating point, with its Wyckoff position decided within
    /// `tolerance`, per coordinate modulo the lattice: the point is set onto the most special
    /// position within the tolerance (the smallest multiplicity), of those of equal multiplicity
    /// the nearest, and where equally near the one whose point the given one is set onto is least,
    /// by x, then by y; its site symmetry is that of the point there. The distance to a position
    /// decides, not that of an image: a point 0.012 from the mirror line of `pm` lies on it at the
    /// tolerance 0.02, although its image is 0.024 away. Onto a rotation point the point is set to
    /// it; onto a line parallel to an axis its fixed coordinate is set so and the other kept; onto
    /// another line both coordinates move by the same amount; the point set onto the element is
    /// then rounded to the nearest doubles.
    ///
    /// Every decision is exact for the numbers given: the point is the binary fraction it is, the
    /// elements and their distances are exact, and each distance is compared with the tolerance
    /// exactly. So a point on an element is found at any tolerance, and the answer is that of the
    /// same point under the operations as a caller's group
    /// ([`AffineGroup::site_symmetry_with`](crate::group::AffineGroup::site_symmetry_with)).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate that is not finite.
    pub fn site_symmetry_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<AffineSiteSymmetry<2, Vector<f64, 2>>> {
        let of = sealed::Of::from_settings(self.key().settings(), self.index());
        Ok(site_symmetry(of, located(of, point, tolerance)?))
    }

    /// The orbit of a point: one entry per left coset g·H of its site symmetry H, in the order of
    /// the operations g, each with the image of the point in [0, 1)² and the operations of the
    /// coset, ascending; the first entry is the point. A point in floating point is set onto its
    /// Wyckoff position first, as [`site_symmetry`](Self::site_symmetry) sets it, within the
    /// tolerance [`EPSILON`](crate::tolerances::EPSILON).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate in floating point that is not
    /// finite; [`Error::Overflow`](crate::Error::Overflow) where an image of an exact point does
    /// not fit.
    pub fn orbit<P: Point<2>>(self, point: P) -> Result<Vec<AffineOrbitEntry<P>>> {
        sealed::Point::orbit_in(
            point,
            sealed::Of::from_settings(self.key().settings(), self.index()),
            Tolerance::default(),
        )
    }

    /// The orbit of a point in floating point, set onto its Wyckoff position within `tolerance`
    /// as [`site_symmetry_with`](Self::site_symmetry_with) sets it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate that is not finite.
    pub fn orbit_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<AffineOrbitEntry<Vector<f64, 2>>>> {
        sealed::Point::orbit_in(
            point,
            sealed::Of::from_settings(self.key().settings(), self.index()),
            tolerance,
        )
    }

    /// The Wyckoff position of a point: for an exact point the one whose rotation points or mirror
    /// lines hold the element of its site symmetry, decided exactly; for a point in floating point
    /// the one it lies on within the tolerance [`EPSILON`](crate::tolerances::EPSILON), as
    /// [`site_symmetry`](Self::site_symmetry) decides it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate in floating point that is not
    /// finite.
    pub fn wyckoff_position<P: Point<2>>(
        self,
        point: P,
    ) -> Result<&'static AffineWyckoffPosition<2>> {
        let position = located(
            sealed::Of::from_settings(self.key().settings(), self.index()),
            point,
            Tolerance::default(),
        )?
        .position;
        Ok(&self.wyckoff_positions()[position])
    }

    /// The Wyckoff position a point in floating point lies on within `tolerance`, as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate that is not finite.
    pub fn wyckoff_position_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<&'static AffineWyckoffPosition<2>> {
        let position = located(
            sealed::Of::from_settings(self.key().settings(), self.index()),
            point,
            tolerance,
        )?
        .position;
        Ok(&self.wyckoff_positions()[position])
    }
}

impl Setting<FriezeGroup> {
    /// The site symmetry of a point: the operations that map it onto itself modulo the lattice ℤa,
    /// each with the lattice translation that makes it fix the point, its y-component 0. An exact
    /// point is decided exactly; a point in floating point within the tolerance
    /// [`EPSILON`](crate::tolerances::EPSILON) ([`site_symmetry_with`](Self::site_symmetry_with)).
    /// The point is taken modulo ℤa: x in [0, 1), y as it is.
    ///
    /// ```
    /// use symcrys_next::{Rational, Vector};
    /// use symcrys_next::frieze_groups::FriezeGroup;
    ///
    /// let p11m = FriezeGroup::P11m.default_setting();
    /// let half = Rational::new(1, 2).unwrap();
    /// // On the mirror line y = 0, but not at y = 1/2: the frieze has no translation along b.
    /// let on = p11m.site_symmetry(Vector::new([half, Rational::ZERO])).unwrap();
    /// assert_eq!((on.operations, on.multiplicity), (vec![0, 1], 1));
    /// let off = p11m.site_symmetry(Vector::new([Rational::ZERO, half])).unwrap();
    /// assert!(off.general);
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate in floating point that is not
    /// finite.
    pub fn site_symmetry<P: Point<2>>(self, point: P) -> Result<AffineSiteSymmetry<2, P>> {
        let of = sealed::Of::from_settings(self.key().settings(), self.index());
        Ok(site_symmetry(of, located(of, point, Tolerance::default())?))
    }

    /// The site symmetry of a point in floating point, with its Wyckoff position decided within
    /// `tolerance`, modulo ℤa: the point is set onto the most special position within the
    /// tolerance (the smallest multiplicity), of those of equal multiplicity the nearest, and where
    /// equally near the one whose point the given one is set onto is least, by x, then by y. The
    /// distance is taken per coordinate in the basis (a, b): along a to the nearest translate,
    /// along b the plain one. Onto a rotation point the point is set to it; onto a mirror line its
    /// fixed coordinate is set so and the other kept. Every decision is exact for the numbers
    /// given, as for a plane group.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate that is not finite.
    pub fn site_symmetry_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<AffineSiteSymmetry<2, Vector<f64, 2>>> {
        let of = sealed::Of::from_settings(self.key().settings(), self.index());
        Ok(site_symmetry(of, located(of, point, tolerance)?))
    }

    /// The orbit of a point: one entry per left coset g·H of its site symmetry H, in the order of
    /// the operations g, each with the image of the point modulo ℤa (x in [0, 1), y as it is) and
    /// the operations of the coset, ascending; the first entry is the point. A point in floating
    /// point is set onto its Wyckoff position first, as [`site_symmetry`](Self::site_symmetry)
    /// sets it, within the tolerance [`EPSILON`](crate::tolerances::EPSILON).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate in floating point that is not
    /// finite; [`Error::Overflow`](crate::Error::Overflow) where an image of an exact point does
    /// not fit.
    pub fn orbit<P: Point<2>>(self, point: P) -> Result<Vec<AffineOrbitEntry<P>>> {
        sealed::Point::orbit_in(
            point,
            sealed::Of::from_settings(self.key().settings(), self.index()),
            Tolerance::default(),
        )
    }

    /// The orbit of a point in floating point, set onto its Wyckoff position within `tolerance`
    /// as [`site_symmetry_with`](Self::site_symmetry_with) sets it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate that is not finite.
    pub fn orbit_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<AffineOrbitEntry<Vector<f64, 2>>>> {
        sealed::Point::orbit_in(
            point,
            sealed::Of::from_settings(self.key().settings(), self.index()),
            tolerance,
        )
    }

    /// The Wyckoff position of a point: for an exact point the one whose rotation points or mirror
    /// lines hold the element of its site symmetry, decided exactly; for a point in floating point
    /// the one it lies on within the tolerance [`EPSILON`](crate::tolerances::EPSILON), as
    /// [`site_symmetry`](Self::site_symmetry) decides it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate in floating point that is not
    /// finite.
    pub fn wyckoff_position<P: Point<2>>(
        self,
        point: P,
    ) -> Result<&'static AffineWyckoffPosition<2>> {
        let position = located(
            sealed::Of::from_settings(self.key().settings(), self.index()),
            point,
            Tolerance::default(),
        )?
        .position;
        Ok(&self.wyckoff_positions()[position])
    }

    /// The Wyckoff position a point in floating point lies on within `tolerance`, as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`](crate::Error::NotFinite) for a coordinate that is not finite.
    pub fn wyckoff_position_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<&'static AffineWyckoffPosition<2>> {
        let position = located(
            sealed::Of::from_settings(self.key().settings(), self.index()),
            point,
            tolerance,
        )?
        .position;
        Ok(&self.wyckoff_positions()[position])
    }
}

impl FriezeGroup {
    /// The oriented site-symmetry symbol of the origin, that of its Wyckoff position (`2..` for
    /// `p2mg`, `1` for `p11g`). Vol. E's line "Origin" names the elements through the origin
    /// instead ("at 2 1 g", "on g").
    ///
    /// # Panics
    ///
    /// Where the origin lies in no Wyckoff position, a fault of the crate.
    #[must_use]
    pub fn origin_site_symmetry(self) -> &'static str {
        self.default_setting()
            .wyckoff_position(Vector::new([Rational::ZERO; 2]))
            .expect("the origin has a Wyckoff position")
            .site_symmetry()
    }
}

impl PlaneGroup {
    /// The oriented site-symmetry symbol of the origin of the conventional cell, that of its
    /// Wyckoff position (`4..` for `p4gm`, `1` for `pg`). ITA's line "Origin" names the elements
    /// through the origin instead ("at 4 1 g", "on g").
    ///
    /// # Panics
    ///
    /// Where the origin lies in no Wyckoff position, a fault of the crate.
    #[must_use]
    pub fn origin_site_symmetry(self) -> &'static str {
        self.default_setting()
            .wyckoff_position(Vector::new([Rational::ZERO; 2]))
            .expect("the origin has a Wyckoff position")
            .site_symmetry()
    }
}

#[cfg(test)]
mod tests;

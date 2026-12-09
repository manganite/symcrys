//! Site symmetry, orbits and Wyckoff positions of the points of a setting of the catalogue, in
//! every dimension and for every rank of its lattice, the point groups (r = 0) included: modulo
//! the lattice of a group with translations, in the basis of its conventional cell; as they are
//! for a point group, in the basis of its setting (`docs/conventions.md`, "Wyckoff positions",
//! "Points in floating point"). One implementation serves both, over the translation part of the
//! operations: a point operation moves x to W·x, an affine one to W·x + w.
//!
//! An exact point is decided exactly: its site symmetry, the fixed set of that site group, and the
//! Wyckoff position whose orbit holds the fixed set. A point in floating point is set onto the
//! Wyckoff position it lies on within a tolerance, per coordinate modulo the lattice: the most
//! special position within the tolerance, the nearest of those of equal multiplicity; its site
//! symmetry and orbit are those of the point set there, so that the three questions never
//! disagree.

use super::PointOrbitEntry;
use super::caller::{exactly_at, orbit};
use super::family::{Kind, Listed, Located, LocatedWith, OfPoints, SitesOf, SitesWith};
use super::placement::{located_f64, place, to_f64};
use crate::analysis::elements::fixed::FixedSet;
use crate::analysis::wyckoff::{
    Conventions, Family, WyckoffPosition, fixed_sets, position_of, positions, positions_of,
};
use crate::catalogue::affine_group::sealed::Affine;
use crate::catalogue::affine_group::{AffineGroupKey, AffineSetting};
use crate::catalogue::{CatalogueKey, Setting};
use crate::error::Result;
use crate::group::Products;
use crate::group::translations::TranslationLattice;
use crate::math::exact::{self, BigFraction, Equation};
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp, SymOp, TranslationPart};
use crate::tolerances::{Points, Tolerance};

const OPERATION: &str = "site symmetry and orbit of a point";

pub(crate) mod sealed {
    use super::{Products, TranslationLattice, WyckoffPosition};
    use crate::catalogue::{CatalogueKey, Setting};
    use crate::error::Result;
    use crate::math::Vector;
    use crate::op::{NonMagnetic, SymOp, TranslationPart};
    use crate::tolerances::{Points, Tolerance};

    /// Where a point lies: its position, the point modulo the lattice (set onto its element for
    /// a point in floating point) and its site symmetry with the lattice translations.
    pub struct Placed<P, const N: usize> {
        pub position: usize,
        pub point: P,
        pub operations: Vec<usize>,
        pub translations: Vec<Vector<i64, N>>,
    }

    /// The setting a point is analysed in, a setting of the catalogue: its operations, with the
    /// translation part `W` of its family (none for a point group), their products, the lattice
    /// modulo which points are taken ({0} for a point group) and its Wyckoff positions.
    pub struct Of<const N: usize, W: 'static> {
        pub(crate) operations: &'static [SymOp<N, NonMagnetic, W>],
        pub(crate) group: &'static dyn Products,
        pub(crate) lattice: &'static TranslationLattice<N>,
        pub(crate) positions: &'static [WyckoffPosition<N>],
    }

    impl<const N: usize, W> Clone for Of<N, W> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<const N: usize, W> Copy for Of<N, W> {}

    impl<const N: usize, W> Of<N, W> {
        /// The operations, the (0,…,0)+ set first, then for a centred group its centred copies.
        pub(crate) fn operations(self) -> &'static [SymOp<N, NonMagnetic, W>] {
            self.operations
        }

        /// The products of the operations, as a group modulo the lattice.
        pub(crate) fn group(self) -> &'static dyn Products {
            self.group
        }

        /// The lattice of translations, {0} for a point group.
        pub(crate) fn translations(self) -> &'static TranslationLattice<N> {
            self.lattice
        }

        /// The Wyckoff positions, in ITA's order, with the orbits of their fixed sets.
        pub(crate) fn wyckoff_positions(self) -> &'static [WyckoffPosition<N>] {
            self.positions
        }
    }

    /// The families whose settings answer the questions of points, by the operations of the
    /// family: a group with translations by its affine operations, a point group without time
    /// reversal by its point operations.
    pub trait PointsOf<K: CatalogueKey, const N: usize> {
        /// The translation part of the operations.
        type Translation: TranslationPart<N>;

        /// The setting a point is analysed in.
        fn of(setting: Setting<K>) -> Of<N, Self::Translation>;
    }

    /// What the analyses ask of a point; not part of the public interface.
    pub trait Point<const N: usize>: Sized + Copy {
        /// The Wyckoff position, the point and its site symmetry in a setting.
        fn locate<W: TranslationPart<N>>(
            self,
            setting: Of<N, W>,
            tolerance: Tolerance<Points>,
        ) -> Result<Placed<Self, N>>;

        /// The orbit in a setting, from the point placed exactly.
        fn orbit_in<W: TranslationPart<N>>(
            self,
            setting: Of<N, W>,
            tolerance: Tolerance<Points>,
        ) -> Result<Vec<super::super::PointOrbitEntry<Self>>>;
    }
}

pub(crate) use sealed::PointsOf;
use sealed::{Of, Placed, Point as _};

impl<const N: usize> Of<N, Vector<Rational, N>> {
    /// A group with translations with the conventions of its family, its Wyckoff positions
    /// computed once.
    pub(crate) fn from_affine(
        affine: &'static AffineSetting<N>,
        conventions: impl FnOnce() -> Conventions<N>,
    ) -> Self {
        let operations = affine.group.elements();
        let lattice = affine.group.law().lattice();
        let positions = affine
            .positions
            .get_or_init(|| positions(operations, &affine.centring, lattice, &conventions()));
        Self {
            operations,
            group: &affine.group,
            lattice,
            positions,
        }
    }
}

impl<K: AffineGroupKey<Operation = AffineOp<N>>, const N: usize> PointsOf<K, N> for AffineOp<N> {
    type Translation = Vector<Rational, N>;

    fn of(setting: Setting<K>) -> Of<N, Self::Translation> {
        Of::from_affine(<K as Affine>::affine_of(setting), || {
            <K as Affine>::wyckoff_conventions(setting)
        })
    }
}

impl<K: Family<N>, const N: usize> PointsOf<K, N> for PointOp<N> {
    type Translation = ();

    fn of(setting: Setting<K>) -> Of<N, ()> {
        Of {
            operations: setting.operations(),
            group: K::group(setting),
            lattice: TranslationLattice::ZERO,
            positions: positions_of(setting),
        }
    }
}

/// A point, in the basis of the setting (for a group with translations its conventional cell):
/// exact, a [`Vector<Rational, N>`], decided exactly; or in floating point, a [`Vector<f64, N>`],
/// decided within a tolerance ([`Tolerance<Points>`]). `N` is the dimension.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Point<const N: usize>:
    sealed::Point<N> + Kind<Kind = OfPoints> + PartialEq + std::fmt::Debug
{
}

impl<const N: usize> Point<N> for Vector<Rational, N> {}
impl<const N: usize> Point<N> for Vector<f64, N> {}

impl<const N: usize> Kind for Vector<Rational, N> {
    type Kind = OfPoints;
}

impl<const N: usize> Kind for Vector<f64, N> {
    type Kind = OfPoints;
}

/// The site symmetry of a point under a group of every rank of lattice, a point group (r = 0)
/// included: the operations of the group that map it onto itself modulo the lattice, a subgroup,
/// each with the lattice translation that makes it fix the point (the zero vector for a point
/// group). `N` is the dimension, `P` the kind of point ([`Point`]).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct PointSiteSymmetry<const N: usize, P> {
    /// The point, modulo the lattice for a group with translations, its periodic coordinates in
    /// [0, 1) (for a frieze group x in [0, 1), y as it is): an exact point as given; a point in
    /// floating point set onto the symmetry element it lies on within the tolerance (for a setting,
    /// the element of its Wyckoff position), which removes its deviation. The point set onto its
    /// element is exact, then each coordinate correctly rounded: one below the subnormal range
    /// becomes zero, and a periodic one that rounds to 1 is written 0, with the translations of
    /// that representative.
    pub point: P,
    /// The 0-based indices of the operations, ascending, in
    /// [`operations`](Setting::operations) of a setting or in
    /// [`reduced_operations`](crate::group::AffineGroup::reduced_operations) of a caller's group:
    /// those whose W·x + w differs from the point x by a lattice vector (W·x = x for a point
    /// group).
    pub operations: Vec<usize>,
    /// Per operation (W, w), in the same order, the lattice translation t with W·x + w + t = x:
    /// the operations of the site-symmetry group are (W, w + t); the zero vector for a point
    /// group.
    pub translations: Vec<Vector<i64, N>>,
    /// The number of points equivalent to it: of a point group the points of its orbit; per cell
    /// of the lattice of the group, the centring included: of ℤᴺ for a group with a lattice of full
    /// rank and a caller's group (in a supercell, every translation besides ℤᴺ), per period a of
    /// ℤa for a frieze group. The order of the group modulo its lattice divided by that of the
    /// site symmetry.
    pub multiplicity: usize,
    /// Whether it lies in the general position: its site symmetry is the identity alone.
    pub general: bool,
}

impl<const N: usize, P> PointSiteSymmetry<N, P> {
    /// The site symmetry of a point in a group of `order` operations modulo its lattice.
    pub(crate) fn new(
        point: P,
        order: usize,
        operations: Vec<usize>,
        translations: Vec<Vector<i64, N>>,
    ) -> Self {
        Self {
            point,
            multiplicity: order / operations.len(),
            general: operations.len() == 1,
            operations,
            translations,
        }
    }
}

/// The Wyckoff position of a site: the general position for the identity alone; else the
/// position whose orbit holds the fixed set of the site group, the points x with
/// (I − W)·x = w + t for each of its operations (W, w + t).
fn position<const N: usize, W: TranslationPart<N>>(
    setting: Of<N, W>,
    operations: &[usize],
    translations: &[Vector<i64, N>],
) -> Result<usize> {
    if operations.len() == 1 {
        return Ok(0);
    }
    let integer = |x: i64| BigFraction::integer(&BigInt::from_i64(x));
    let mut system: Vec<Equation<N>> = Vec::new();
    for (&i, t) in operations.iter().zip(translations) {
        let op = &setting.operations()[i];
        let w = op.linear_part().rows();
        let shift = op.translation_vector().checked_add(&t.to_rational()?)?;
        for (r, row) in w.iter().enumerate() {
            let a: [BigFraction; N] = std::array::from_fn(|k| integer(i64::from(r == k) - row[k]));
            system.push((a, BigFraction::of(shift[r])));
        }
    }
    let element = FixedSet::solutions(system, setting.translations())?;
    Ok(position_of(setting.wyckoff_positions(), &element))
}

/// The fixed sets of the site groups of a setting, the orbits of its special positions, each with
/// the order of its site group.
fn candidates<const N: usize, W>(
    setting: Of<N, W>,
) -> impl Iterator<Item = (&'static FixedSet<N>, usize)> {
    fixed_sets(setting.wyckoff_positions()).map(|(_, e, order)| (e, order))
}

impl<const N: usize> sealed::Point<N> for Vector<f64, N> {
    fn locate<W: TranslationPart<N>>(
        self,
        setting: Of<N, W>,
        tolerance: Tolerance<Points>,
    ) -> Result<Placed<Self, N>> {
        let t = setting.translations();
        let found = place(
            setting.operations(),
            candidates(setting),
            &self,
            tolerance,
            t,
        )?;
        let position = position(setting, &found.operations, &found.translations)?;
        let written = located_f64(setting.operations(), found, t)?;
        Ok(Placed {
            position,
            point: written.point,
            operations: written.operations,
            translations: written.translations,
        })
    }

    fn orbit_in<W: TranslationPart<N>>(
        self,
        setting: Of<N, W>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<PointOrbitEntry<Self>>> {
        let t = setting.translations();
        let found = place(
            setting.operations(),
            candidates(setting),
            &self,
            tolerance,
            t,
        )?;
        orbit(setting.operations(), setting.group(), t, &found, |x| {
            to_f64(x, t, OPERATION)
        })
    }
}

impl<const N: usize> sealed::Point<N> for Vector<Rational, N> {
    fn locate<W: TranslationPart<N>>(
        self,
        setting: Of<N, W>,
        _tolerance: Tolerance<Points>,
    ) -> Result<Placed<Self, N>> {
        let lattice = setting.translations();
        let x = lattice.reduce(&self)?;
        let found = exactly_at(
            setting.operations(),
            exact::components(x.components()),
            lattice,
        )?;
        let position = position(setting, &found.operations, &found.translations)?;
        Ok(Placed {
            position,
            point: x,
            operations: found.operations,
            translations: found.translations,
        })
    }

    fn orbit_in<W: TranslationPart<N>>(
        self,
        setting: Of<N, W>,
        _tolerance: Tolerance<Points>,
    ) -> Result<Vec<PointOrbitEntry<Self>>> {
        let t = setting.translations();
        let found = exactly_at(
            setting.operations(),
            exact::components(t.reduce(&self)?.components()),
            t,
        )?;
        orbit(setting.operations(), setting.group(), t, &found, |x| {
            Ok(Vector::new(exact::to_rationals(x, OPERATION)?))
        })
    }
}

/// The site symmetry of a point placed in a setting.
fn site_symmetry<const N: usize, W, P>(
    setting: Of<N, W>,
    placed: Placed<P, N>,
) -> PointSiteSymmetry<N, P> {
    PointSiteSymmetry::new(
        placed.point,
        setting.group().order(),
        placed.operations,
        placed.translations,
    )
}

impl<K, P, const N: usize, W> SitesOf<K, P, OfPoints> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    P: Point<N>,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, Translation = W>,
{
    type Symmetry = PointSiteSymmetry<N, P>;
    type Entry = PointOrbitEntry<P>;

    fn site_symmetry_of(setting: Setting<K>, point: P) -> Result<Self::Symmetry> {
        let of = Self::of(setting);
        Ok(site_symmetry(of, point.locate(of, Tolerance::default())?))
    }

    fn orbit_of(setting: Setting<K>, point: P) -> Result<Vec<Self::Entry>> {
        point.orbit_in(Self::of(setting), Tolerance::default())
    }
}

impl<K, P, const N: usize, W> Located<K, P> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    P: Point<N>,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, Translation = W>,
{
    type Position = WyckoffPosition<N>;

    fn wyckoff_position_of(setting: Setting<K>, point: P) -> Result<&'static Self::Position> {
        let of = Self::of(setting);
        let position = point.locate(of, Tolerance::default())?.position;
        Ok(&of.wyckoff_positions()[position])
    }
}

/// The oriented site-symmetry symbol of the origin of a setting, that of its Wyckoff position.
///
/// # Panics
///
/// Where the origin lies in no Wyckoff position, a fault of the crate.
pub(crate) fn origin_site_symmetry<K, const N: usize>(setting: Setting<K>) -> &'static str
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
{
    <AffineOp<N> as Located<K, Vector<Rational, N>>>::wyckoff_position_of(setting, Vector::zero())
        .expect("the origin has a Wyckoff position")
        .site_symmetry()
}

impl<K, const N: usize, W> Listed<K> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, Translation = W>,
{
    type Position = WyckoffPosition<N>;

    fn wyckoff_positions_of(setting: Setting<K>) -> &'static [Self::Position] {
        Self::of(setting).wyckoff_positions()
    }
}

impl<K, const N: usize, W> SitesWith<K, N> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, Translation = W>,
{
    type Kind = Points;
    type Symmetry = PointSiteSymmetry<N, Vector<f64, N>>;
    type Entry = PointOrbitEntry<Vector<f64, N>>;

    fn site_symmetry_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Self::Symmetry> {
        let of = Self::of(setting);
        Ok(site_symmetry(of, point.locate(of, tolerance)?))
    }

    fn orbit_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<Self::Entry>> {
        point.orbit_in(Self::of(setting), tolerance)
    }
}

impl<K, const N: usize, W> LocatedWith<K, N> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, Translation = W>,
{
    type Kind = Points;
    type Position = WyckoffPosition<N>;

    fn wyckoff_position_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<&'static Self::Position> {
        let of = Self::of(setting);
        let position = point.locate(of, tolerance)?.position;
        Ok(&of.wyckoff_positions()[position])
    }
}

#[cfg(test)]
pub(crate) mod tests;

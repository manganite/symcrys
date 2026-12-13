//! Site symmetry, orbits and Wyckoff positions of the points of a setting of the catalogue, in
//! every dimension and for every rank of its lattice, the point groups (r = 0) included: modulo
//! the lattice of a group with translations, in the basis of its conventional cell; as they are
//! for a point group, in the basis of its setting (`docs/conventions.md`, "Wyckoff positions",
//! "Points in floating point"). One implementation serves both, over the translation part of the
//! operations, a point operation moving x to W·x, an affine one to W·x + w, and over their time
//! reversal: time reversal moves no point, so a magnetic group is decided on its own operations,
//! primed or not, with the symmetry elements of its family group F.
//!
//! An exact point is decided exactly: its site symmetry, the fixed set of that site group, and the
//! Wyckoff position whose orbit holds the fixed set. A point in floating point is set onto the
//! Wyckoff position it lies on within a tolerance (of F for a magnetic group), per coordinate
//! modulo the lattice: the most special position within the tolerance, the nearest of those of
//! equal multiplicity; its site symmetry, orbit and Wyckoff position are those of the point set
//! there, so that the questions a setting answers never disagree. The Wyckoff positions of a
//! magnetic group are not answered.

use super::caller::{exactly_at, fixes_every_point, orbit};
use super::family::{Kind, Listed, Located, LocatedWith, OfPoints, SitesOf, SitesWith};
use super::placement::{located_f64, place, to_f64};
use super::{OrbitEntry, Site, SiteSymmetry};
use crate::analysis::elements::fixed::FixedSet;
use crate::analysis::wyckoff::{
    Conventions, Family, WyckoffPosition, fixed_sets, position_of, positions, positions_of,
};
use crate::catalogue::MagneticGroupKey;
use crate::catalogue::affine_group::sealed::Affine;
use crate::catalogue::affine_group::{AffineGroupKey, AffineSetting};
use crate::catalogue::sealed::Operations;
use crate::catalogue::{CatalogueKey, Setting};
use crate::error::Result;
use crate::group::Products;
use crate::group::translations::TranslationLattice;
use crate::math::exact::{self, BigFraction, Equation};
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use crate::op::{AffineOp, Magnetic, NonMagnetic, PointOp, SymOp, TimeReversal, TranslationPart};
use crate::tolerances::{Points, Tolerance};

const OPERATION: &str = "site symmetry and orbit of a point";

pub(crate) mod sealed {
    use super::{Products, TranslationLattice, WyckoffPosition};
    use crate::catalogue::{CatalogueKey, Setting};
    use crate::error::Result;
    use crate::math::Vector;
    use crate::op::{SymOp, TimeReversal, TranslationPart};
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
    /// time reversal `T` and the translation part `W` of its family (none for a point group),
    /// their products, the lattice modulo which points are taken ({0} for a point group) and the
    /// Wyckoff positions whose fixed sets the points are set onto, those of its family group for
    /// a magnetic group, whose time reversal moves no point.
    pub struct Of<const N: usize, T: 'static, W: 'static> {
        pub(crate) operations: &'static [SymOp<N, T, W>],
        pub(crate) group: &'static dyn Products,
        pub(crate) lattice: &'static TranslationLattice<N>,
        pub(crate) positions: &'static [WyckoffPosition<N>],
    }

    impl<const N: usize, T, W> Clone for Of<N, T, W> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<const N: usize, T, W> Copy for Of<N, T, W> {}

    impl<const N: usize, T, W> Of<N, T, W> {
        /// The operations, the (0,…,0)+ set first, then for a centred group its centred copies.
        pub(crate) fn operations(self) -> &'static [SymOp<N, T, W>] {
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
    /// family: a group with translations by its affine operations, a point group by its point
    /// operations, with or without time reversal.
    pub trait PointsOf<K: CatalogueKey, const N: usize> {
        /// The time reversal of the operations.
        type TimeReversal: TimeReversal;
        /// The translation part of the operations.
        type Translation: TranslationPart<N>;

        /// The setting a point is analysed in.
        fn of(setting: Setting<K>) -> Of<N, Self::TimeReversal, Self::Translation>;
    }

    /// What the analyses ask of a point; not part of the public interface.
    pub trait Point<const N: usize>: Sized + Copy {
        /// The Wyckoff position, the point and its site symmetry in a setting.
        fn locate<T: TimeReversal, W: TranslationPart<N>>(
            self,
            setting: Of<N, T, W>,
            tolerance: Tolerance<Points>,
        ) -> Result<Placed<Self, N>>;

        /// The orbit in a setting, from the point placed exactly.
        fn orbit_in<T: TimeReversal, W: TranslationPart<N>>(
            self,
            setting: Of<N, T, W>,
            tolerance: Tolerance<Points>,
        ) -> Result<Vec<super::super::OrbitEntry<Self>>>;
    }
}

pub(crate) use sealed::PointsOf;
use sealed::{Of, Placed, Point as _};

impl<const N: usize> Of<N, NonMagnetic, Vector<Rational, N>> {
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
    type TimeReversal = NonMagnetic;
    type Translation = Vector<Rational, N>;

    fn of(setting: Setting<K>) -> Of<N, NonMagnetic, Self::Translation> {
        Of::from_affine(<K as Affine>::affine_of(setting), || {
            <K as Affine>::wyckoff_conventions(setting)
        })
    }
}

impl<K: Family<N>, const N: usize> PointsOf<K, N> for PointOp<N> {
    type TimeReversal = NonMagnetic;
    type Translation = ();

    fn of(setting: Setting<K>) -> Of<N, NonMagnetic, ()> {
        Of {
            operations: setting.operations(),
            group: K::group(setting),
            lattice: TranslationLattice::ZERO,
            positions: positions_of(setting),
        }
    }
}

/// What a magnetic family of point groups gives the analysis of its points: the products of the
/// operations of a setting. The fixed sets its points are set onto are those of the Wyckoff
/// positions of its family group F, in the same frame ([`Setting::family_group`]).
pub(crate) trait MagneticPoints: MagneticGroupKey {
    /// The products of the operations of a setting, as a group.
    fn products(setting: Setting<Self>) -> &'static dyn Products;
}

impl<K, const N: usize> PointsOf<K, N> for PointOp<N, Magnetic>
where
    K: MagneticPoints + Operations<Operation = PointOp<N, Magnetic>>,
    K::FamilyGroup: Family<N>,
{
    type TimeReversal = Magnetic;
    type Translation = ();

    fn of(setting: Setting<K>) -> Of<N, Magnetic, ()> {
        Of {
            operations: setting.operations(),
            group: K::products(setting),
            lattice: TranslationLattice::ZERO,
            positions: positions_of(setting.family_group().setting()),
        }
    }
}

/// A point, in the basis of a setting (for a group with translations its conventional cell) or of
/// a caller's group ([`AffineGroup`](crate::AffineGroup)): exact, a [`Vector<Rational, N>`],
/// decided exactly; or in floating point, a [`Vector<f64, N>`], decided within a tolerance
/// ([`Tolerance<Points>`]). `N` is the dimension. Lattice directions and faces are moved by the
/// linear parts alone: a group with translations answers them through its point group.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Point<const N: usize>:
    sealed::Point<N>
    + super::caller::sealed::InGroup<N>
    + Site<Translation = Vector<i64, N>>
    + Kind<Kind = OfPoints>
    + PartialEq
    + std::fmt::Debug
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

/// The Wyckoff position of a site: the general position for the identity alone; else the
/// position whose orbit holds the fixed set of the site group, the points x with
/// (I − W)·x = w + t for each of its operations (W, w + t).
fn position<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    setting: Of<N, T, W>,
    operations: &[usize],
    translations: &[Vector<i64, N>],
) -> Result<usize> {
    if operations
        .iter()
        .all(|&i| fixes_every_point(&setting.operations()[i]))
    {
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
fn candidates<const N: usize, T, W>(
    setting: Of<N, T, W>,
) -> impl Iterator<Item = (&'static FixedSet<N>, usize)> {
    fixed_sets(setting.wyckoff_positions()).map(|(_, e, order)| (e, order))
}

impl<const N: usize> sealed::Point<N> for Vector<f64, N> {
    fn locate<T: TimeReversal, W: TranslationPart<N>>(
        self,
        setting: Of<N, T, W>,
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

    fn orbit_in<T: TimeReversal, W: TranslationPart<N>>(
        self,
        setting: Of<N, T, W>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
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
    fn locate<T: TimeReversal, W: TranslationPart<N>>(
        self,
        setting: Of<N, T, W>,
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

    fn orbit_in<T: TimeReversal, W: TranslationPart<N>>(
        self,
        setting: Of<N, T, W>,
        _tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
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
fn site_symmetry<const N: usize, T: TimeReversal, W: TranslationPart<N>, P: Point<N>>(
    setting: Of<N, T, W>,
    placed: Placed<P, N>,
) -> SiteSymmetry<P> {
    let is_general = placed
        .operations
        .iter()
        .all(|&i| fixes_every_point(&setting.operations()[i]));
    SiteSymmetry::new(
        placed.point,
        setting.group().order(),
        placed.operations,
        placed.translations,
        is_general,
    )
}

impl<K, P, const N: usize, T, W> SitesOf<K, P, OfPoints> for SymOp<N, T, W>
where
    K: CatalogueKey,
    P: Point<N>,
    T: TimeReversal,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, TimeReversal = T, Translation = W>,
{
    fn site_symmetry_of(setting: Setting<K>, point: P) -> Result<SiteSymmetry<P>> {
        let of = Self::of(setting);
        Ok(site_symmetry(of, point.locate(of, Tolerance::default())?))
    }

    fn orbit_of(setting: Setting<K>, point: P) -> Result<Vec<OrbitEntry<P>>> {
        point.orbit_in(Self::of(setting), Tolerance::default())
    }
}

impl<K, P, const N: usize, W> Located<K, P> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    P: Point<N>,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, TimeReversal = NonMagnetic, Translation = W>,
{
    type Position = WyckoffPosition<N>;

    fn wyckoff_position_of(setting: Setting<K>, point: P) -> Result<&'static Self::Position> {
        let of = Self::of(setting);
        let position = point.locate(of, Tolerance::default())?.position;
        Ok(&of.wyckoff_positions()[position])
    }
}

impl<K, const N: usize, W> Listed<K> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, TimeReversal = NonMagnetic, Translation = W>,
{
    type Position = WyckoffPosition<N>;

    fn wyckoff_positions_of(setting: Setting<K>) -> &'static [Self::Position] {
        Self::of(setting).wyckoff_positions()
    }
}

impl<K, const N: usize, T, W> SitesWith<K, N> for SymOp<N, T, W>
where
    K: CatalogueKey,
    T: TimeReversal,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, TimeReversal = T, Translation = W>,
{
    type Kind = Points;

    fn site_symmetry_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<SiteSymmetry<Vector<f64, N>>> {
        let of = Self::of(setting);
        Ok(site_symmetry(of, point.locate(of, tolerance)?))
    }

    fn orbit_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Vector<f64, N>>>> {
        point.orbit_in(Self::of(setting), tolerance)
    }
}

impl<K, const N: usize, W> LocatedWith<K, N> for SymOp<N, NonMagnetic, W>
where
    K: CatalogueKey,
    W: TranslationPart<N>,
    Self: PointsOf<K, N, TimeReversal = NonMagnetic, Translation = W>,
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

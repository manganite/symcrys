//! Site symmetry, orbits and Wyckoff positions of the points of a group with translations of the
//! catalogue, in every dimension, modulo its lattice, in the basis of its conventional cell
//! (`docs/conventions.md`, "Wyckoff positions of the groups with translations", "Points in
//! floating point").
//!
//! An exact point is decided exactly: its site symmetry, the fixed set of that site group, and the
//! Wyckoff position whose orbit holds the fixed set. A point in floating point is set onto the
//! Wyckoff position it lies on within a tolerance, per coordinate modulo the lattice: the most
//! special position within the tolerance, the nearest of those of equal multiplicity; its site
//! symmetry and orbit are those of the point set there, so that the three questions never
//! disagree.

use super::AffineOrbitEntry;
use super::caller::{exactly_at, orbit};
use super::family::{Listed, Located, LocatedWith, Sites, SitesWith};
use super::placement::{located_f64, place, to_f64};
use crate::analysis::elements::fixed::{FixedSet, shifted};
use crate::analysis::wyckoff::AffineWyckoffPosition;
use crate::analysis::wyckoff::affine::{AffineConventions, Positions, positions};
use crate::catalogue::Setting;
use crate::catalogue::affine_group::sealed::Affine;
use crate::catalogue::affine_group::{AffineGroupKey, AffineSetting};
use crate::error::Result;
use crate::group::Group;
use crate::group::translations::TranslationLattice;
use crate::math::exact::{self, BigFraction, Equation};
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use crate::op::AffineOp;
use crate::tolerances::{Points, Tolerance};

const OPERATION: &str = "site symmetry and orbit of a point";

pub(crate) mod sealed {
    use super::{AffineWyckoffPosition, Group, Positions, TranslationLattice};
    use crate::error::Result;
    use crate::group::AffineLaw;
    use crate::math::Vector;
    use crate::op::{AffineOp, NonMagnetic};
    use crate::tolerances::{Points, Tolerance};

    /// Where a point lies: its position, the point modulo the lattice (set onto its element for
    /// a point in floating point) and its site symmetry with the lattice translations.
    pub struct Placed<P, const N: usize> {
        pub position: usize,
        pub point: P,
        pub operations: Vec<usize>,
        pub translations: Vec<Vector<i64, N>>,
    }

    /// The setting a point is analysed in, a setting of a group with a lattice of translations of
    /// the catalogue: its operations, as a group modulo its lattice, and its Wyckoff positions.
    #[derive(Clone, Copy)]
    pub struct Of<const N: usize> {
        pub(crate) operations: &'static [AffineOp<N>],
        pub(crate) group: &'static Group<AffineLaw<N, NonMagnetic>>,
        pub(crate) positions: &'static Positions<N>,
    }

    impl<const N: usize> Of<N> {
        /// The operations, the (0,…,0)+ set first, then for a centred group its centred copies.
        pub(crate) fn operations(self) -> &'static [AffineOp<N>] {
            self.operations
        }

        /// The operations as a group modulo the lattice.
        pub(crate) fn group(self) -> &'static Group<AffineLaw<N, NonMagnetic>> {
            self.group
        }

        /// The lattice of translations.
        pub(crate) fn translations(self) -> &'static TranslationLattice<N> {
            self.group.law().lattice()
        }

        /// The Wyckoff positions with the orbits of their fixed sets.
        pub(crate) fn positions(self) -> &'static Positions<N> {
            self.positions
        }

        /// The Wyckoff positions, in ITA's order.
        pub(crate) fn wyckoff_positions(self) -> &'static [AffineWyckoffPosition<N>] {
            self.positions.positions()
        }
    }

    /// What the analyses ask of a point; not part of the public interface.
    pub trait Point<const N: usize>: Sized + Copy {
        /// The Wyckoff position, the point and its site symmetry in a setting.
        fn locate(self, setting: Of<N>, tolerance: Tolerance<Points>) -> Result<Placed<Self, N>>;

        /// The orbit in a setting, from the point placed exactly.
        fn orbit_in(
            self,
            setting: Of<N>,
            tolerance: Tolerance<Points>,
        ) -> Result<Vec<super::super::AffineOrbitEntry<Self>>>;
    }
}

use sealed::{Of, Placed, Point as _};

impl<const N: usize> Of<N> {
    /// The setting of a group with translations of the catalogue, its Wyckoff positions computed
    /// once.
    pub(crate) fn from_setting<K: AffineGroupKey<Operation = AffineOp<N>>>(
        setting: Setting<K>,
    ) -> Self {
        Self::from_affine(<K as Affine>::affine_of(setting), || {
            <K as Affine>::wyckoff_conventions(setting)
        })
    }

    /// A group with translations with the conventions of its family, its Wyckoff positions
    /// computed once.
    pub(crate) fn from_affine(
        affine: &'static AffineSetting<N>,
        conventions: impl FnOnce() -> AffineConventions<N>,
    ) -> Self {
        let operations = affine.group.elements();
        let positions = affine.positions.get_or_init(|| {
            positions(
                operations,
                &affine.centring,
                affine.group.law().lattice(),
                &conventions(),
            )
        });
        Self {
            operations,
            group: &affine.group,
            positions,
        }
    }
}

/// A point, in the basis of the conventional cell: exact, a [`Vector<Rational, N>`], decided
/// exactly; or in floating point, a [`Vector<f64, N>`], decided within a tolerance
/// ([`Tolerance<Points>`]). `N` is the dimension.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Point<const N: usize>: sealed::Point<N> + PartialEq + std::fmt::Debug {}

impl<const N: usize> Point<N> for Vector<Rational, N> {}
impl<const N: usize> Point<N> for Vector<f64, N> {}

/// The site symmetry of a point of a group with a lattice of translations: the operations of the
/// group that map it onto itself modulo the lattice, a subgroup, each with the lattice translation
/// that makes it fix the point. `N` is the dimension, `P` the kind of point ([`Point`]).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct AffineSiteSymmetry<const N: usize, P> {
    /// The point modulo the lattice, its periodic coordinates in [0, 1) (for a frieze group x in
    /// [0, 1), y as it is): an exact point as given; a point in floating point set onto the
    /// symmetry element it lies on within the tolerance (for a setting, the element of its Wyckoff
    /// position), which removes its deviation. The point set onto its element is exact, then each
    /// coordinate correctly rounded: one below the subnormal range becomes zero, and one that
    /// rounds to 1 is written 0, with the translations of that representative.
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
    /// included: of ℤᴺ for a group with a lattice of full rank and a caller's group (in a
    /// supercell, every translation besides ℤᴺ), per period a of ℤa for a frieze group. The order
    /// of the group modulo its lattice divided by that of the site symmetry.
    pub multiplicity: usize,
    /// Whether it lies in the general position: its site symmetry is the identity alone.
    pub general: bool,
}

impl<const N: usize, P> AffineSiteSymmetry<N, P> {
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
fn position<const N: usize>(
    setting: Of<N>,
    operations: &[usize],
    translations: &[Vector<i64, N>],
) -> Result<usize> {
    if operations.len() == 1 {
        return Ok(0);
    }
    let integer = |x: i64| BigFraction::integer(&BigInt::from_i64(x));
    let mut system: Vec<Equation<N>> = Vec::new();
    for (&i, t) in operations.iter().zip(translations) {
        let op = shifted(&setting.operations()[i], t.components())?;
        let w = op.linear_part().rows();
        for (r, row) in w.iter().enumerate() {
            let a: [BigFraction; N] = std::array::from_fn(|k| integer(i64::from(r == k) - row[k]));
            system.push((a, BigFraction::of(op.translation_part()[r])));
        }
    }
    let element = FixedSet::solutions(system, setting.translations())?;
    Ok(setting.positions().position_of(&element))
}

/// The fixed sets of the site groups of a setting, the orbits of its special positions, each with
/// the order of its site group.
fn candidates<const N: usize>(
    setting: Of<N>,
) -> impl Iterator<Item = (&'static FixedSet<N>, usize)> {
    setting
        .positions()
        .special_sets()
        .map(|(_, e, order)| (e, order))
}

impl<const N: usize> sealed::Point<N> for Vector<f64, N> {
    fn locate(self, setting: Of<N>, tolerance: Tolerance<Points>) -> Result<Placed<Self, N>> {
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

    fn orbit_in(
        self,
        setting: Of<N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<AffineOrbitEntry<Self>>> {
        let t = setting.translations();
        let found = place(
            setting.operations(),
            candidates(setting),
            &self,
            tolerance,
            t,
        )?;
        orbit(setting.group(), &found, |x| Ok(to_f64(x, t)))
    }
}

impl<const N: usize> sealed::Point<N> for Vector<Rational, N> {
    fn locate(self, setting: Of<N>, _tolerance: Tolerance<Points>) -> Result<Placed<Self, N>> {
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

    fn orbit_in(
        self,
        setting: Of<N>,
        _tolerance: Tolerance<Points>,
    ) -> Result<Vec<AffineOrbitEntry<Self>>> {
        let t = setting.translations();
        let found = exactly_at(
            setting.operations(),
            exact::components(t.reduce(&self)?.components()),
            t,
        )?;
        orbit(setting.group(), &found, |x| {
            Ok(Vector::new(exact::to_rationals(x, OPERATION)?))
        })
    }
}

/// The site symmetry of a point placed in a setting.
fn site_symmetry<const N: usize, P>(
    setting: Of<N>,
    placed: Placed<P, N>,
) -> AffineSiteSymmetry<N, P> {
    AffineSiteSymmetry::new(
        placed.point,
        setting.group().order(),
        placed.operations,
        placed.translations,
    )
}

impl<K, P, const N: usize> Sites<K, P> for AffineOp<N>
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
    P: Point<N>,
{
    type Symmetry = AffineSiteSymmetry<N, P>;
    type Entry = AffineOrbitEntry<P>;

    fn site_symmetry_of(setting: Setting<K>, point: P) -> Result<Self::Symmetry> {
        let of = Of::from_setting(setting);
        Ok(site_symmetry(of, point.locate(of, Tolerance::default())?))
    }

    fn orbit_of(setting: Setting<K>, point: P) -> Result<Vec<Self::Entry>> {
        point.orbit_in(Of::from_setting(setting), Tolerance::default())
    }
}

impl<K, P, const N: usize> Located<K, P> for AffineOp<N>
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
    P: Point<N>,
{
    type Position = AffineWyckoffPosition<N>;

    fn wyckoff_position_of(setting: Setting<K>, point: P) -> Result<&'static Self::Position> {
        let of = Of::from_setting(setting);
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

impl<K, const N: usize> Listed<K> for AffineOp<N>
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
{
    type Position = AffineWyckoffPosition<N>;

    fn wyckoff_positions_of(setting: Setting<K>) -> &'static [Self::Position] {
        Of::from_setting(setting).wyckoff_positions()
    }
}

impl<K, const N: usize> SitesWith<K, N> for AffineOp<N>
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
{
    type Kind = Points;
    type Symmetry = AffineSiteSymmetry<N, Vector<f64, N>>;
    type Entry = AffineOrbitEntry<Vector<f64, N>>;

    fn site_symmetry_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Self::Symmetry> {
        let of = Of::from_setting(setting);
        Ok(site_symmetry(of, point.locate(of, tolerance)?))
    }

    fn orbit_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<Self::Entry>> {
        point.orbit_in(Of::from_setting(setting), tolerance)
    }
}

impl<K, const N: usize> LocatedWith<K, N> for AffineOp<N>
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
{
    type Kind = Points;
    type Position = AffineWyckoffPosition<N>;

    fn wyckoff_position_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<&'static Self::Position> {
        let of = Of::from_setting(setting);
        let position = point.locate(of, tolerance)?.position;
        Ok(&of.wyckoff_positions()[position])
    }
}

#[cfg(test)]
pub(crate) mod tests;

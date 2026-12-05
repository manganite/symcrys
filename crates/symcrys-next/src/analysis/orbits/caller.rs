//! Site symmetry and orbits under a caller's group ([`AffineGroup<N>`]), in every dimension: of
//! exact points modulo the lattice, decided exactly, and of lattice directions and faces, by its
//! linear parts. A point in floating point of the plane is set onto its symmetry element first
//! ([`super::placement`]).
//!
//! The site symmetry of a point x is the stabiliser of x modulo the lattice: the elements (W, w)
//! with W·x + w − x a lattice vector t, each with t; its orbit has one image per left coset of the
//! stabiliser (ITA 2016 § 1.1.7, p. 9). Every value on the way is a fraction of integers of any
//! length, so that an overflow means only that a result does not fit.

use super::plane::AffineSiteSymmetry;
use super::{Direction, OrbitEntry, SiteSymmetry};
use crate::error::{Error, Result};
use crate::group::translations::TranslationLattice;
use crate::group::{AffineGroup, AffineLaw, Group, action};
use crate::lattice::{Hkl, Uvw};
use crate::math::exact::{self, BigFraction};
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};
use crate::tolerances::{Points, Tolerance};

const OPERATION: &str = "site symmetry and orbit under a caller's group";

pub(super) fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

pub(super) mod sealed {
    use super::super::OrbitEntry;
    use crate::error::Result;
    use crate::group::AffineGroup;
    use crate::tolerances::{Points, Tolerance};

    /// What a caller's group is asked of; not part of the public interface.
    pub trait Site<const N: usize>: Sized {
        /// The site symmetry of a site of this kind.
        type Symmetry;

        /// The site symmetry under the group, a point decided within the tolerance.
        fn site_symmetry_in(
            self,
            group: &AffineGroup<N>,
            tolerance: Tolerance<Points>,
        ) -> Result<Self::Symmetry>;

        /// The orbit under the group, a point set onto its element within the tolerance first.
        fn orbit_in(
            self,
            group: &AffineGroup<N>,
            tolerance: Tolerance<Points>,
        ) -> Result<Vec<OrbitEntry<Self>>>;
    }
}

/// What a caller's group ([`AffineGroup`]) acts on: a point ([`Point`](super::Point)), exact or
/// in floating point, whose site symmetry is an [`AffineSiteSymmetry`]; or a lattice direction
/// [`Uvw`] or a face [`Hkl`], moved by the linear parts alone, whose site symmetry is a
/// [`SiteSymmetry`]. `N` is the dimension.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Site<const N: usize>: sealed::Site<N> {}

impl<const N: usize> sealed::Site<N> for Vector<Rational, N> {
    type Symmetry = AffineSiteSymmetry<N, Self>;

    fn site_symmetry_in(
        self,
        group: &AffineGroup<N>,
        _tolerance: Tolerance<Points>,
    ) -> Result<Self::Symmetry> {
        let found = exactly(group, &self)?;
        let point = Vector::new(exact::to_rationals(&found.point, OPERATION)?);
        Ok(symmetry(group, point, found))
    }

    fn orbit_in(
        self,
        group: &AffineGroup<N>,
        _: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        let found = exactly(group, &self)?;
        orbit(group.group(), &found, &TranslationLattice::full(), |x| {
            Ok(Vector::new(exact::to_rationals(x, OPERATION)?))
        })
    }
}

impl<const N: usize> Site<N> for Vector<Rational, N> {}

impl<const N: usize> sealed::Site<N> for Uvw<N> {
    type Symmetry = SiteSymmetry;

    fn site_symmetry_in(
        self,
        group: &AffineGroup<N>,
        _: Tolerance<Points>,
    ) -> Result<SiteSymmetry> {
        direction_site_symmetry(group, self)
    }

    fn orbit_in(
        self,
        group: &AffineGroup<N>,
        _: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        direction_orbit(group, self)
    }
}

impl<const N: usize> sealed::Site<N> for Hkl<N> {
    type Symmetry = SiteSymmetry;

    fn site_symmetry_in(
        self,
        group: &AffineGroup<N>,
        _: Tolerance<Points>,
    ) -> Result<SiteSymmetry> {
        direction_site_symmetry(group, self)
    }

    fn orbit_in(
        self,
        group: &AffineGroup<N>,
        _: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        direction_orbit(group, self)
    }
}

impl<const N: usize> Site<N> for Uvw<N> {}
impl<const N: usize> Site<N> for Hkl<N> {}

/// The linear part of an element as a point operation.
fn linear<const N: usize>(op: &AffineOp<N>) -> PointOp<N> {
    PointOp::new(*op.linear_part(), (), NonMagnetic)
        .expect("an element of a group has a unimodular linear part")
}

fn direction_site_symmetry<const N: usize, D: Direction<N>>(
    group: &AffineGroup<N>,
    direction: D,
) -> Result<SiteSymmetry> {
    let direction = super::checked(direction)?;
    let elements = group.reduced_operations();
    let operations = action::stabiliser(elements, |op| Ok(direction.is_fixed_by(&linear(op))))?;
    Ok(SiteSymmetry {
        multiplicity: elements.len() / operations.len(),
        general: operations
            .iter()
            .all(|&i| *elements[i].linear_part() == Matrix::identity()),
        operations,
    })
}

fn direction_orbit<const N: usize, D: Direction<N>>(
    group: &AffineGroup<N>,
    direction: D,
) -> Result<Vec<OrbitEntry<D>>> {
    let direction = super::checked(direction)?;
    let orbit = action::orbit(group.reduced_operations(), |op| {
        direction.image(&linear(op)).map_err(|_| overflow())
    })?;
    Ok(orbit
        .into_iter()
        .map(|(image, operations)| OrbitEntry { image, operations })
        .collect())
}

/// A point located in a group: the point modulo the lattice (exact, or as written in floating
/// point), its site symmetry and the lattice translations that make each operation of it fix the
/// point.
pub(crate) struct Found<const N: usize, P = [BigFraction; N]> {
    pub(crate) point: P,
    pub(crate) operations: Vec<usize>,
    pub(crate) translations: Vec<Vector<i64, N>>,
}

pub(super) fn symmetry<const N: usize, P, Q>(
    group: &AffineGroup<N>,
    point: P,
    found: Found<N, Q>,
) -> AffineSiteSymmetry<N, P> {
    AffineSiteSymmetry {
        point,
        multiplicity: group.reduced_operations().len() / found.operations.len(),
        general: found.operations.len() == 1,
        operations: found.operations,
        translations: found.translations,
    }
}

pub(super) fn integer(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

/// The image W·x + w, exact.
fn affine_image<const N: usize>(op: &AffineOp<N>, x: &[BigFraction; N]) -> [BigFraction; N] {
    let w = op.linear_part().rows();
    let shift = op.translation_part();
    std::array::from_fn(|i| {
        (0..N).fold(BigFraction::of(shift[i]), |s, j| {
            s.add(&integer(w[i][j]).mul(&x[j]))
        })
    })
}

/// The lattice translation t with W·x + w + t = x; none where x − W·x − w is no lattice vector.
///
/// # Errors
///
/// [`Error::Overflow`] where a component of t does not fit.
pub(crate) fn fixing<const N: usize>(
    op: &AffineOp<N>,
    x: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
) -> Result<Option<Vector<i64, N>>> {
    let image = affine_image(op, x);
    let difference: [BigFraction; N] = std::array::from_fn(|i| x[i].sub(&image[i]));
    if !lattice
        .reduce_exact(difference.clone())
        .iter()
        .all(BigFraction::is_zero)
    {
        return Ok(None);
    }
    // A vector of the lattice, which lies in ℤᴺ, has integer components.
    let mut t = [0; N];
    for (o, d) in t.iter_mut().zip(&difference) {
        *o = d.to_i64().ok_or_else(overflow)?;
    }
    Ok(Some(Vector::new(t)))
}

/// The image W·x + w modulo the lattice.
pub(crate) fn image<const N: usize>(
    op: &AffineOp<N>,
    x: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
) -> [BigFraction; N] {
    lattice.reduce_exact(affine_image(op, x))
}

/// The site symmetry of an exact point: every element that fixes it modulo ℤᴺ.
fn exactly<const N: usize>(group: &AffineGroup<N>, x: &Vector<Rational, N>) -> Result<Found<N>> {
    let lattice = TranslationLattice::full();
    let point = lattice.reduce_exact(exact::components(x.components()));
    exactly_at(group.reduced_operations(), point, &lattice)
}

/// The site symmetry of an exact point modulo the lattice.
///
/// # Errors
///
/// [`Error::Overflow`] where a lattice translation does not fit.
pub(crate) fn exactly_at<const N: usize>(
    ops: &[AffineOp<N>],
    point: [BigFraction; N],
    lattice: &TranslationLattice<N>,
) -> Result<Found<N>> {
    let mut translations = Vec::new();
    let operations = action::stabiliser(ops, |op| {
        Ok(fixing(op, &point, lattice)?
            .map(|t| translations.push(t))
            .is_some())
    })?;
    Ok(Found {
        point,
        operations,
        translations,
    })
}

/// The orbit of a located point: one entry per left coset g·H of its site symmetry H, in the
/// order of the elements g, with the image of the point, exact, converted by `convert`.
///
/// # Errors
///
/// The first error of `convert`, or of a product of the group.
pub(crate) fn orbit<const N: usize, P>(
    g: &Group<AffineLaw<N, NonMagnetic>>,
    found: &Found<N>,
    lattice: &TranslationLattice<N>,
    convert: impl Fn(&[BigFraction; N]) -> Result<P>,
) -> Result<Vec<OrbitEntry<P>>> {
    let index = |i: usize| u16::try_from(i).expect("a caller's group has at most 240 elements");
    action::cosets(g.order(), &found.operations, |a, b| {
        g.product(index(a), index(b)).map(usize::from)
    })?
    .into_iter()
    .map(|(representative, coset)| {
        Ok(OrbitEntry {
            image: convert(&image(&g.elements()[representative], &found.point, lattice))?,
            operations: coset,
        })
    })
    .collect()
}

impl<const N: usize> AffineGroup<N> {
    /// The site symmetry of a point, a lattice direction or an edge ([`Site`]), with indices into
    /// [`reduced_operations`](Self::reduced_operations).
    ///
    /// - An exact point ([`Vector<Rational, N>`]): the elements that map it onto itself modulo
    ///   ℤᴺ, each with the lattice translation that makes it fix the point, decided exactly.
    /// - A point in floating point of the plane ([`Vector<f64, 2>`]): set onto the most special symmetry element
    ///   of the group (a rotation point or a mirror line, the fixed set of an element) whose
    ///   distance to it, per coordinate modulo the lattice, is below the tolerance
    ///   [`EPSILON`](crate::tolerances::EPSILON)
    ///   ([`site_symmetry_with`](Self::site_symmetry_with)), the site symmetry being that of the
    ///   point there. Of elements fixed by equally many operations the nearest, and where equally
    ///   near the one whose point the given one is set onto is least, by x, then by y. Every
    ///   decision is exact for the numbers given, as for a setting of a plane group
    ///   ([`Setting::site_symmetry_with`](crate::catalogue::Setting::site_symmetry_with)).
    /// - A lattice direction or a face (in the plane an edge): the elements whose linear part maps
    ///   it onto itself, exactly. Its multiplicity is the number of distinct images.
    ///
    /// ```
    /// use symcrys_next::{AffineGroup, AffineOp, Matrix, NonMagnetic, Rational, Uvw, Vector};
    ///
    /// // pm: x,y and -x,y, the mirror lines x = 0 and x = 1/2.
    /// let mirror = AffineOp::new(Matrix::new([[-1, 0], [0, 1]]), Vector::zero(), NonMagnetic)?;
    /// let group = AffineGroup::new(&[mirror])?;
    /// let half = Rational::new(1, 2)?;
    /// let site = group.site_symmetry(Vector::new([half, Rational::ZERO]))?;
    /// assert_eq!(site.operations, [0, 1]);
    /// assert_eq!(site.translations[1], Vector::new([1, 0]));
    /// // A point 10⁻⁶ from the line x = 0 lies on it at the default tolerance.
    /// let near = group.site_symmetry(Vector::new([1e-6, 0.3]))?;
    /// assert_eq!((near.point, near.multiplicity), (Vector::new([0.0, 0.3]), 1));
    /// assert_eq!(group.site_symmetry(Uvw([0, 1]))?.operations, [0, 1]);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate in floating point that is not finite;
    /// [`Error::ZeroVector`] for the direction or edge zero; [`Error::Overflow`] for a component
    /// `i64::MIN` of a direction or an edge, and where a lattice translation of the site symmetry
    /// does not fit.
    pub fn site_symmetry<S: Site<N>>(&self, site: S) -> Result<S::Symmetry> {
        site.site_symmetry_in(self, Tolerance::default())
    }

    /// The orbit of a point, a lattice direction or an edge ([`Site`]), with indices into
    /// [`reduced_operations`](Self::reduced_operations). Of a point: one entry per left coset g·H
    /// of its site symmetry H, in the order of the elements g, each with the image in [0, 1)ᴺ of
    /// the point (set onto its element first, for a point in floating point, as
    /// [`site_symmetry`](Self::site_symmetry) sets it) and the elements of the coset; the images
    /// are exact, converted to `f64` only at the end. Of a direction or an edge: its distinct
    /// images under the linear parts, in the order in which the elements reach them.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry); [`Error::Overflow`] where an image does not fit.
    pub fn orbit<S: Site<N>>(&self, site: S) -> Result<Vec<OrbitEntry<S>>> {
        site.orbit_in(self, Tolerance::default())
    }
}

#[cfg(test)]
mod tests;

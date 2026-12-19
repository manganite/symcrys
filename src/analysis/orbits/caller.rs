//! Site symmetry and orbits of points under a caller's group ([`AffineGroup<N>`]), in every
//! dimension: of exact points modulo the lattice, decided exactly. A point in floating point is
//! set onto its symmetry element first ([`super::placement`]). Lattice directions
//! and faces are asked of its point group ([`PointGroupMap`](crate::group::PointGroupMap)).
//!
//! The site symmetry of a point x is the stabiliser of x modulo the lattice: the elements (W, w)
//! with W·x + w − x a lattice vector t, each with t; its orbit has one image per left coset of the
//! stabiliser (ITA 2016 § 1.1.7, p. 9). Every value on the way is a fraction of integers of any
//! length, so that an overflow means only that a result does not fit.

use super::{OrbitEntry, Point, SiteSymmetry};
use crate::error::{Error, Result};
use crate::group::translations::TranslationLattice;
use crate::group::{AffineGroup, Products, action};
use crate::math::exact::{self, BigFraction};
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use crate::op::{AffineOp, SymOp, TimeReversal, TranslationPart};
use crate::tolerances::{Points, Tolerance};

const OPERATION: &str = "site symmetry and orbit of a point";

pub(super) fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

pub(crate) mod sealed {
    use super::super::{OrbitEntry, Site, SiteSymmetry};
    use crate::error::Result;
    use crate::group::AffineGroup;
    use crate::op::AffineOp;
    use crate::tolerances::{Points, Tolerance};

    /// What a caller's group is asked of a point; not part of the public interface.
    pub trait InGroup<const N: usize>: Site + Sized {
        /// The site symmetry under the group, a point decided within the tolerance.
        fn site_symmetry_in_group(
            self,
            group: &AffineGroup<N>,
            tolerance: Tolerance<Points>,
        ) -> Result<SiteSymmetry<Self, AffineOp<N>>>;

        /// The orbit under the group, a point set onto its element within the tolerance first.
        fn orbit_in_group(
            self,
            group: &AffineGroup<N>,
            tolerance: Tolerance<Points>,
        ) -> Result<Vec<OrbitEntry<Self>>>;
    }
}

impl<const N: usize> sealed::InGroup<N> for Vector<Rational, N> {
    fn site_symmetry_in_group(
        self,
        group: &AffineGroup<N>,
        _tolerance: Tolerance<Points>,
    ) -> Result<SiteSymmetry<Self, AffineOp<N>>> {
        let found = exactly(group, &self)?;
        let point = Vector::new(exact::to_rationals(&found.point, OPERATION)?);
        symmetry(group, point, found)
    }

    fn orbit_in_group(
        self,
        group: &AffineGroup<N>,
        _: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        let found = exactly(group, &self)?;
        let g = group.group();
        orbit(g.elements(), g, g.law().lattice(), &found, |x| {
            Ok(Vector::new(exact::to_rationals(x, OPERATION)?))
        })
    }
}

/// A point located in a group: the point modulo the lattice (exact, or as written in floating
/// point), its site symmetry and the lattice translations that make each operation of it fix the
/// point.
pub(crate) struct Found<const N: usize, P = [BigFraction; N]> {
    pub(crate) point: P,
    pub(crate) operations: Vec<usize>,
    pub(crate) translations: Vec<Vector<i64, N>>,
}

/// The site symmetry of a located point.
///
/// # Errors
///
/// [`Error::Overflow`] where a translation part of the site-symmetry group does not fit.
pub(super) fn symmetry<const N: usize, P: Point<N>, Q>(
    group: &AffineGroup<N>,
    point: P,
    found: Found<N, Q>,
) -> Result<SiteSymmetry<P, AffineOp<N>>> {
    let ops = group.reduced_operations();
    let is_general = found.operations.iter().all(|&i| fixes_every_point(&ops[i]));
    SiteSymmetry::new(
        point,
        ops,
        ops.len(),
        found.operations,
        found.translations,
        is_general,
    )
}

pub(super) fn integer(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

/// The image W·x + w, exact; W·x for a point operation.
fn image_exact<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    op: &SymOp<N, T, W>,
    x: &[BigFraction; N],
) -> [BigFraction; N] {
    let w = op.linear_part().rows().map(|row| row.map(integer));
    exact::sum(
        &exact::image(&w, x),
        &exact::components(op.translation_vector().components()),
    )
}

/// Whether the operation fixes every point: (I, 0), with or without time reversal.
pub(crate) fn fixes_every_point<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    op: &SymOp<N, T, W>,
) -> bool {
    *op.linear_part() == crate::math::Matrix::identity()
        && op.translation_vector() == Vector::zero()
}

/// The lattice translation t with W·x + w + t = x; none where x − W·x − w is no lattice vector.
/// For a point group, whose lattice is {0}, t = 0 where W·x = x.
///
/// # Errors
///
/// [`Error::Overflow`] where a component of t does not fit.
pub(crate) fn fixing<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    op: &SymOp<N, T, W>,
    x: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
) -> Result<Option<Vector<i64, N>>> {
    let difference = exact::difference(x, &image_exact(op, x));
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
pub(crate) fn image<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    op: &SymOp<N, T, W>,
    x: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
) -> [BigFraction; N] {
    lattice.reduce_exact(image_exact(op, x))
}

/// The site symmetry of an exact point: every element that fixes it modulo the lattice of the
/// group.
fn exactly<const N: usize>(group: &AffineGroup<N>, x: &Vector<Rational, N>) -> Result<Found<N>> {
    let lattice = group.group().law().lattice();
    let point = lattice.reduce_exact(exact::components(x.components()));
    exactly_at(group.reduced_operations(), point, lattice)
}

/// The site symmetry of an exact point modulo the lattice.
///
/// # Errors
///
/// [`Error::Overflow`] where a lattice translation does not fit.
pub(crate) fn exactly_at<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    ops: &[SymOp<N, T, W>],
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

/// The orbit of a located point under the elements `ops` of a group, whose products `group`
/// gives: one entry per left coset g·H of its site symmetry H, in the order of the elements g,
/// with the image of the point modulo `lattice`, exact, converted by `convert`.
///
/// # Errors
///
/// The first error of `convert`, or of a product of the group.
pub(crate) fn orbit<const N: usize, T: TimeReversal, W: TranslationPart<N>, P>(
    ops: &[SymOp<N, T, W>],
    group: &dyn Products,
    lattice: &TranslationLattice<N>,
    found: &Found<N>,
    convert: impl Fn(&[BigFraction; N]) -> Result<P>,
) -> Result<Vec<OrbitEntry<P>>> {
    let index = |i: usize| u16::try_from(i).expect("a group indexes its elements in u16");
    action::cosets(group.order(), &found.operations, |a, b| {
        group.product(index(a), index(b)).map(usize::from)
    })?
    .into_iter()
    .map(|(representative, coset)| {
        Ok(OrbitEntry {
            image: convert(&image(&ops[representative], &found.point, lattice))?,
            operations: coset,
        })
    })
    .collect()
}

impl<const N: usize> AffineGroup<N> {
    /// The site symmetry of a point ([`Point`]), with indices into
    /// [`reduced_operations`](Self::reduced_operations). The site symmetry of a lattice direction
    /// or a face is asked of the point group ([`point_group_map`](Self::point_group_map)).
    ///
    /// - An exact point ([`Vector<Rational, N>`]): the elements that map it onto itself modulo
    ///   ℤᴺ, each with the lattice translation that makes it fix the point, decided exactly.
    /// - A point in floating point ([`Vector<f64, N>`]): set onto the fixed set of the
    ///   site-symmetry group of the highest order (a rotation point, a mirror line, a point where
    ///   elements meet) whose distance to it, per coordinate modulo the lattice, is below the
    ///   tolerance [`EPSILON`](crate::EPSILON) ([`site_symmetry_with`](Self::site_symmetry_with)),
    ///   the site symmetry being that of the point there (`docs/conventions.md`, "Points in
    ///   floating point"). Of sets of site-symmetry groups of equal order the nearest, where
    ///   equally near the one whose point the given one is set onto is nearer in the Euclidean norm
    ///   of the lattice coordinates, then the one whose point is least, compared from the first
    ///   coordinate. Every decision is exact for the numbers given, as for a setting of a group
    ///   with translations
    ///   ([`Setting::site_symmetry_with`](crate::catalogue::Setting::site_symmetry_with)).
    ///
    /// ```
    /// use symcrys::{AffineGroup, AffineOp, Matrix, NonMagnetic, Rational, Vector};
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
    /// assert_eq!((near.site, near.multiplicity), (Vector::new([0.0, 0.3]), 1));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate in floating point that is not finite;
    /// [`Error::Overflow`] where a lattice translation of the site symmetry does not fit.
    pub fn site_symmetry<P: Point<N>>(&self, point: P) -> Result<SiteSymmetry<P, AffineOp<N>>> {
        crate::error::named("AffineGroup::site_symmetry", || {
            point.site_symmetry_in_group(self, Tolerance::default())
        })
    }

    /// The orbit of a point ([`Point`]), with indices into
    /// [`reduced_operations`](Self::reduced_operations): one entry per left coset g·H of its site
    /// symmetry H, in the order of the elements g, each with the image in [0, 1)ᴺ of the point
    /// (set onto its element first, for a point in floating point, as
    /// [`site_symmetry`](Self::site_symmetry) sets it) and the elements of the coset; the images
    /// are exact, converted to `f64` only at the end. The orbit of a lattice direction or a face
    /// is asked of the point group ([`point_group_map`](Self::point_group_map)).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry); [`Error::Overflow`] where an image does not fit.
    pub fn orbit<P: Point<N>>(&self, point: P) -> Result<Vec<OrbitEntry<P>>> {
        crate::error::named("AffineGroup::orbit", || {
            point.orbit_in_group(self, Tolerance::default())
        })
    }
}

#[cfg(test)]
mod tests;

//! The symmetry elements of the groups of every rank of lattice, the point groups included, in
//! every dimension (ITA 2016 § 1.2.3, Table 1.2.3.1, pp. 20–21): each a geometric element with
//! its element set, the operations whose location it is, named after its defining operation;
//! exact in the basis of the setting, once modulo the lattice and the centring or every translate
//! that meets a box (`docs/conventions.md`, "Symmetry elements"). A point group, the lattice
//! {0}, has its elements through the origin. Drawing them stays with the applications.
//!
//! The element of an operation (W, w) is the location of (W, w) reduced by its intrinsic
//! translation, with the operations whose location it is: a rotation point or axis holds the
//! rotations about it and their powers, the coaxial screw rotations differing by a translation
//! along it; a mirror or glide holds the reflections and glide reflections in it, their glide
//! vectors differing by a translation along it, a reflection among them making it a mirror; a
//! rotoinversion axis holds n̄ and its inverse; a centre the inversion. The identity and the
//! translations have none, nor does 1′. The translations are those of the lattice and the
//! centring.
//!
//! An element carries the time reversal of its defining operation (`m'`, `4'`). A grey group
//! holds each operation of its family group F with and without time reversal, so it has the
//! elements of F twice: once without time reversal and once with it.

use std::cmp::Ordering;

use crate::analysis::descriptions::family::Described;
use crate::analysis::elements::fixed::{
    Shift, classes, coset_descriptions, directions, flat, least_translate, location,
};
use crate::analysis::{AffineOperationKind, OperationDescription, Sense};
use crate::basis::{Coordinates, Uvw};
use crate::catalogue::affine_group::AffineGroupKey;
use crate::catalogue::affine_group::sealed::Affine;
use crate::catalogue::sealed::Operations;
use crate::catalogue::{CatalogueKey, PointGroupKey, Setting};
use crate::error::{Error, Result};
use crate::group::translations::TranslationLattice;
use crate::math::exact::{self, BigFraction};
use crate::math::integer::gcd_i64;
use crate::math::normal_form::{hermite, nullspace, relations};
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use crate::op::{AffineOp, PointOp, SymOp, TimeReversal, TranslationPart};
use crate::tolerances::{LARGEST_EXACT_COUNT, SYMMETRY_ELEMENT_COUNT};

/// The kind of a symmetry element, named after its defining operation (ITA 2016 Table 1.2.3.1,
/// pp. 20–21).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum SymmetryElementKind {
    /// A mirror: a point of a line, a line of the plane or a plane of space whose element set
    /// holds a reflection.
    Mirror,
    /// A glide line or glide plane: its element set holds glide reflections and no reflection.
    Glide,
    /// A rotation point of the plane or a rotation axis of space, its defining operation a
    /// rotation.
    Rotation,
    /// A screw axis, its defining operation a screw rotation.
    Screw,
    /// A rotoinversion axis n̄, n = 3, 4, 6, with its inversion point.
    Rotoinversion,
    /// A centre of inversion.
    Centre,
}

impl SymmetryElementKind {
    /// The six kinds, in the order of the variants, which `Ord` follows.
    ///
    /// ```
    /// use symcrys::SymmetryElementKind;
    ///
    /// assert_eq!(SymmetryElementKind::ALL.len(), 6);
    /// assert_eq!(SymmetryElementKind::ALL[0], SymmetryElementKind::Mirror);
    /// ```
    pub const ALL: [Self; 6] = [
        Self::Mirror,
        Self::Glide,
        Self::Rotation,
        Self::Screw,
        Self::Rotoinversion,
        Self::Centre,
    ];
}

impl std::fmt::Display for SymmetryElementKind {
    /// Writes the word that the printed names of the kind share in every dimension, the name of
    /// its defining operation: `mirror` (mirror plane, line or point), `glide` (glide plane or
    /// line), `rotation` (rotation axis or point), `screw` (screw axis), `rotoinversion`
    /// (rotoinversion axis) or `inversion centre`, as ITA 2016 Table 1.2.3.1 (p. 20) names the
    /// elements of space and Table 2.1.2.1 (p. 145) those of one, two and three dimensions.
    ///
    /// ```
    /// use symcrys::SymmetryElementKind;
    ///
    /// assert_eq!(SymmetryElementKind::Centre.to_string(), "inversion centre");
    /// ```
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Mirror => "mirror",
            Self::Glide => "glide",
            Self::Rotation => "rotation",
            Self::Screw => "screw",
            Self::Rotoinversion => "rotoinversion",
            Self::Centre => "inversion centre",
        })
    }
}

impl std::str::FromStr for SymmetryElementKind {
    type Err = Error;

    /// Reads the word as [`Display`](std::fmt::Display) writes it, and every name of the kind
    /// that ITA 2016 Table 1.2.3.1 (p. 20) and Table 2.1.2.1 (p. 145) print: `mirror plane` or
    /// `reflection plane`, `mirror line` or `reflection line`, `mirror point` or `reflection
    /// point`, `glide plane`, `glide line`, `rotation axis`, `rotation point`, `screw axis`,
    /// `rotoinversion axis`, `centre` and `centre of symmetry`; its words separated by any white
    /// space and in any case.
    ///
    /// ```
    /// use symcrys::SymmetryElementKind;
    ///
    /// assert_eq!("mirror".parse::<SymmetryElementKind>()?, SymmetryElementKind::Mirror);
    /// assert_eq!("Mirror Line".parse::<SymmetryElementKind>()?, SymmetryElementKind::Mirror);
    /// assert_eq!("rotation point".parse::<SymmetryElementKind>()?, SymmetryElementKind::Rotation);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("SymmetryElementKind::from_str", || {
            /// The operation of the error, which `named` replaces by this method.
            const OPERATION: &str = "reading of a kind of symmetry element";
            crate::catalogue::read_name(
                text,
                &Self::ALL,
                &[
                    ("mirror plane", Self::Mirror),
                    ("reflection plane", Self::Mirror),
                    ("mirror line", Self::Mirror),
                    ("reflection line", Self::Mirror),
                    ("mirror point", Self::Mirror),
                    ("reflection point", Self::Mirror),
                    ("glide plane", Self::Glide),
                    ("glide line", Self::Glide),
                    ("rotation axis", Self::Rotation),
                    ("rotation point", Self::Rotation),
                    ("screw axis", Self::Screw),
                    ("rotoinversion axis", Self::Rotoinversion),
                    ("centre", Self::Centre),
                    ("centre of symmetry", Self::Centre),
                ],
            )
            .ok_or_else(|| Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: crate::error::one_of("a kind of symmetry element", Self::ALL).into(),
            })
        })
    }
}

/// A symmetry element of a group with translations or of a point group (ITA 2016 § 1.2.3, Table
/// 1.2.3.1, pp. 20–21): its geometric element, the [`location`](Self::location), with the
/// operations of its element set as its kind, n, axis and intrinsic translation give them, and the
/// time reversal of its defining operation in a magnetic point group. `N` is the dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct SymmetryElement<const N: usize> {
    /// The kind, after the defining operation.
    pub kind: SymmetryElementKind,
    /// The n of the defining operation: of a rotation point or axis the highest n of a rotation
    /// about it, of a rotoinversion axis the n of n̄, 2 for a mirror or glide, 1 for a centre.
    pub n: u8,
    /// The geometric element, written as [`location`](crate::AffineOperationDescription::location)
    /// of an [`AffineOperationDescription`](crate::AffineOperationDescription) writes the location
    /// of an operation (`1/4,y`, `x+1/2,-x`, `0,0,z`): a point, a line or a plane, with as many
    /// directions as it has; for a rotoinversion its axis.
    pub location: Coordinates<N>,
    /// The axis of the defining operation as the setting describes it
    /// ([`OperationDescription::axis`]): the normal of a mirror or glide, the axis of a rotation
    /// or rotoinversion of space; none for a rotation of the plane and for a centre.
    pub axis: Option<Uvw<N>>,
    /// For a glide its glide vector, for a screw axis the screw vector of the rotation by
    /// +360°/n about the direction of its location, n⁺ (ITA 2016 § 1.2.2.4, p. 16); none for the
    /// other kinds. The vectors of the element set differ by the translations along the element;
    /// of them the one whose coefficients in the Hermite basis of those translations lie in
    /// [0, 1). Along an axis that basis is the shortest translation along it, in the sense of the
    /// direction of the location, so that a screw vector j/n of it makes the axis nⱼ.
    pub intrinsic_translation: Option<Vector<Rational, N>>,
    /// For a rotoinversion axis its inversion point; none otherwise.
    pub inversion_point: Option<Vector<Rational, N>>,
    /// Whether its defining operation is combined with time reversal (`m'`, `4'`); `false` in a
    /// family without time reversal.
    pub has_time_reversal: bool,
}

impl<const N: usize> SymmetryElement<N> {
    /// The dimension of the geometric element: 0 for a point, 1 for a line, 2 for a plane; for a
    /// rotoinversion that of its axis.
    #[must_use]
    pub fn dimension(&self) -> usize {
        directions(&self.location).len()
    }
}

const OPERATION: &str = "symmetry elements of a group";

/// The elements of the catalogue are computed from small exact data.
const DATA: &str = "the operations of the catalogue are small exact data";

fn r(n: i64) -> Rational {
    Rational::try_from(n).expect(DATA)
}

/// A class of operations (W, w + t) with one location modulo the translations, before the
/// classes of one element are merged.
#[derive(Debug, Clone, PartialEq)]
enum Class<const N: usize> {
    /// Rotations and screw rotations about a point of the plane or an axis.
    Rotation(Coordinates<N>),
    /// Reflections and glide reflections.
    Reflection(Coordinates<N>),
    /// The inversion.
    Centre(Coordinates<N>),
    /// A rotoinversion n̄ with its axis and inversion point.
    Rotoinversion(u8, Coordinates<N>, Vector<Rational, N>),
}

/// A class with the linear part and the intrinsic translation of one of its operations.
#[derive(Debug, Clone)]
struct Candidate<const N: usize> {
    class: Class<N>,
    linear: OperationDescription<N>,
    intrinsic: Vector<Rational, N>,
}

/// The translations of the group: the vectors eᵢ of the periodic coordinates and the centring
/// translations.
fn translations<const N: usize>(
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
) -> Vec<[Rational; N]> {
    (0..N)
        .filter(|&j| lattice.periodic(j))
        .map(|j| std::array::from_fn(|i| r(i64::from(i == j))))
        .chain(centring.iter().map(|t| *t.components()))
        .collect()
}

/// The least common multiple of the denominators of the values.
fn denominator<'a>(values: impl IntoIterator<Item = &'a Rational>) -> i64 {
    values
        .into_iter()
        .fold(1, |l, x| l / gcd_i64(l, x.denom()).expect(DATA) * x.denom())
}

/// The Hermite basis of the translations along the directions: of the lattice of the
/// translations of the group that lie in their span, the rows of its Hermite normal form.
fn translations_along<const N: usize>(
    along: &[[i64; N]],
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
) -> Vec<[Rational; N]> {
    if along.is_empty() {
        return Vec::new();
    }
    let generators = translations(lattice, centring);
    let d = denominator(generators.iter().flatten());
    let scaled: Vec<[i64; N]> = generators
        .iter()
        .map(|g| g.map(|x| x.checked_mul(r(d)).expect(DATA).numer()))
        .collect();
    // The combinations of the generators that every normal of the span annuls.
    let normals = nullspace(along);
    let dots: Vec<Vec<i64>> = scaled
        .iter()
        .map(|g| {
            normals
                .iter()
                .map(|n| n.iter().zip(g).map(|(a, b)| a * b).sum())
                .collect()
        })
        .collect();
    let vectors: Vec<Vec<i64>> = relations(&dots, normals.len())
        .expect(DATA)
        .iter()
        .map(|c| {
            (0..N)
                .map(|j| c.iter().zip(&scaled).map(|(k, g)| k * g[j]).sum())
                .collect()
        })
        .collect();
    let basis = hermite(&vectors, N).expect(DATA);
    basis
        .basis
        .iter()
        .map(|row| std::array::from_fn(|j| r(row[j]).checked_div(r(d)).expect(DATA)))
        .collect()
}

/// The coefficients of a vector of their span in the rows of a Hermite basis.
fn coefficients<const N: usize>(v: &Vector<Rational, N>, basis: &[[Rational; N]]) -> Vec<Rational> {
    let mut rest = *v.components();
    basis
        .iter()
        .map(|h| {
            let p = h
                .iter()
                .position(|x| !x.is_zero())
                .expect("a basis vector is not zero");
            let s = rest[p].checked_div(h[p]).expect(DATA);
            for (x, y) in rest.iter_mut().zip(h) {
                *x = x.checked_sub(s.checked_mul(*y).expect(DATA)).expect(DATA);
            }
            s
        })
        .collect()
}

/// The representative of a vector modulo the lattice of a Hermite basis, its coefficients in
/// [0, 1); none where it is zero.
fn representative<const N: usize>(
    v: &Vector<Rational, N>,
    basis: &[[Rational; N]],
) -> Option<Vector<Rational, N>> {
    let mut out = [Rational::ZERO; N];
    for (s, h) in coefficients(v, basis).into_iter().zip(basis) {
        let s = s.fract();
        for (o, x) in out.iter_mut().zip(h) {
            *o = o.checked_add(s.checked_mul(*x).expect(DATA)).expect(DATA);
        }
    }
    let out = Vector::new(out);
    (!out.is_zero()).then_some(out)
}

/// The inversion point moved by a translation onto the least translate of its axis, then along
/// the axis into the first period of the translations along it.
///
/// # Errors
///
/// [`Error::Overflow`] where the point does not fit.
fn inversion_point<const N: usize>(
    point: &Vector<Rational, N>,
    shift: &[BigFraction; N],
    axis: &Coordinates<N>,
    along: &[[Rational; N]],
) -> Result<Vector<Rational, N>> {
    let moved = exact::sum(&exact::components(point.components()), shift);
    let moved = Vector::new(exact::to_rationals(&moved, OPERATION)?);
    let Some(u) = along.first() else {
        return Ok(moved);
    };
    let offset = moved.checked_sub(&axis.constant)?;
    let whole = r(coefficients(&offset, std::slice::from_ref(u))[0].floor());
    moved.checked_sub(&Vector::new(u.map(|x| x.checked_mul(whole).expect(DATA))))
}

/// Whether the rotation of a description is n⁺ about the vector u along its axis.
fn positive_about<const N: usize>(linear: &OperationDescription<N>, u: &[Rational; N]) -> bool {
    let Some(axis) = linear.axis else {
        return true;
    };
    let along = axis
        .0
        .iter()
        .zip(u)
        .map(|(&a, x)| x.checked_mul(r(a)).expect(DATA))
        .fold(Rational::ZERO, |s, x| s.checked_add(x).expect(DATA));
    (linear.sense != Some(Sense::Minus)) == (along > Rational::ZERO)
}

/// The element of a merged class.
fn element<const N: usize>(
    candidate: Candidate<N>,
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
) -> SymmetryElement<N> {
    let Candidate {
        class,
        linear,
        intrinsic,
    } = candidate;
    let element = |kind, location, intrinsic_translation, inversion_point| SymmetryElement {
        kind,
        n: linear.n,
        location,
        axis: linear.axis,
        intrinsic_translation,
        inversion_point,
        has_time_reversal: linear.has_time_reversal,
    };
    match class {
        Class::Rotation(at) => {
            let along = translations_along(&directions(&at), lattice, centring);
            let g = match along.first() {
                Some(u) if !positive_about(&linear, u) => -intrinsic,
                _ => intrinsic,
            };
            let screw = representative(&g, &along);
            let kind = if screw.is_some() {
                SymmetryElementKind::Screw
            } else {
                SymmetryElementKind::Rotation
            };
            element(kind, at, screw, None)
        }
        Class::Reflection(at) => {
            let along = translations_along(&directions(&at), lattice, centring);
            let glide = representative(&intrinsic, &along);
            let kind = if glide.is_some() {
                SymmetryElementKind::Glide
            } else {
                SymmetryElementKind::Mirror
            };
            element(kind, at, glide, None)
        }
        Class::Centre(at) => SymmetryElement {
            axis: None,
            ..element(SymmetryElementKind::Centre, at, None, None)
        },
        Class::Rotoinversion(_, at, p) => {
            element(SymmetryElementKind::Rotoinversion, at, None, Some(p))
        }
    }
}

/// The order of the elements: by the dimension of the geometric element, then by descending n,
/// by the directions, by the constant compared from its last coordinate backwards, by the kind,
/// by the intrinsic translation and the inversion point compared alike, and the element without
/// time reversal before the one with it.
fn order<const N: usize>(a: &SymmetryElement<N>, b: &SymmetryElement<N>) -> Ordering {
    let back = |v: Option<Vector<Rational, N>>| {
        let mut c = *v.unwrap_or(Vector::zero()).components();
        c.reverse();
        c
    };
    a.dimension()
        .cmp(&b.dimension())
        .then(b.n.cmp(&a.n))
        .then_with(|| directions(&a.location).cmp(&directions(&b.location)))
        .then_with(|| back(Some(a.location.constant)).cmp(&back(Some(b.location.constant))))
        .then(a.kind.cmp(&b.kind))
        .then_with(|| back(a.intrinsic_translation).cmp(&back(b.intrinsic_translation)))
        .then_with(|| back(a.inversion_point).cmp(&back(b.inversion_point)))
        .then(a.has_time_reversal.cmp(&b.has_time_reversal))
}

/// The symmetry elements of a group given by its operations modulo the lattice, the linear part
/// of each as described, its time reversal included, and its centring translations: each once
/// modulo the translations, as [`Setting::symmetry_elements`] gives them.
///
/// An element is named after its defining operation, the highest rotation about a rotation point
/// or axis, and carries its time reversal. Where operations of that n with and without time
/// reversal share the element, as in a grey group, which holds each operation of its family group
/// F with and without it, the element is listed once with and once without.
///
/// # Errors
///
/// [`Error::Overflow`] where an element does not fit.
pub(crate) fn elements_of<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    ops: &[SymOp<N, T, W>],
    linear: &[OperationDescription<N>],
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
) -> Result<Vec<SymmetryElement<N>>> {
    let mut found: Vec<Candidate<N>> = Vec::new();
    for (i, d) in coset_descriptions(ops, lattice)? {
        let linear = &linear[i];
        let at = d
            .location
            .expect("an operation other than 1 has a location");
        let (constant, shift) = least_translate(&at, lattice, centring)?;
        let at = Coordinates {
            linear: at.linear,
            constant,
        };
        let class = match d.kind {
            AffineOperationKind::Rotation | AffineOperationKind::ScrewRotation => {
                Class::Rotation(at)
            }
            AffineOperationKind::Reflection | AffineOperationKind::GlideReflection => {
                Class::Reflection(at)
            }
            AffineOperationKind::Inversion => Class::Centre(at),
            AffineOperationKind::Rotoinversion => {
                let along = translations_along(&directions(&at), lattice, centring);
                let p = d.inversion_point.expect("a rotoinversion has its point");
                Class::Rotoinversion(linear.n, at, inversion_point(&p, &shift, &at, &along)?)
            }
            AffineOperationKind::Identity | AffineOperationKind::Translation => {
                unreachable!("W is not the identity")
            }
        };
        let candidate = Candidate {
            class,
            linear: *linear,
            intrinsic: d.intrinsic_translation.unwrap_or(Vector::zero()),
        };
        let reversal = candidate.linear.has_time_reversal;
        match found
            .iter_mut()
            .find(|c| c.class == candidate.class && c.linear.has_time_reversal == reversal)
        {
            // A rotation point or axis is named after the highest rotation about it.
            Some(known) if known.linear.n < candidate.linear.n => *known = candidate,
            Some(_) => {}
            None => found.push(candidate),
        }
    }
    // Of one class with and without time reversal, the operations of the highest n name it: both
    // where they share it.
    let highest = |c: &Candidate<N>| {
        found
            .iter()
            .filter(|o| o.class == c.class)
            .map(|o| o.linear.n)
            .max()
            .expect("a candidate is of its own class")
    };
    let named: Vec<bool> = found.iter().map(|c| c.linear.n == highest(c)).collect();
    let mut elements: Vec<SymmetryElement<N>> = found
        .into_iter()
        .zip(named)
        .filter(|(_, named)| *named)
        .map(|(c, _)| element(c, lattice, centring))
        .collect();
    elements.sort_by(order);
    Ok(elements)
}

/// The integer as an `i128`, if it is one.
fn wide_integer(n: &BigInt) -> Option<i128> {
    let magnitude = i128::try_from(n.magnitude_u128()?).ok()?;
    Some(if n.is_negative() {
        -magnitude
    } else {
        magnitude
    })
}

/// The bounds of the integers k with lo ≤ base + k·step ≤ hi, the step above 0, an empty range
/// where there are none; in exact fractions, so that no value on the way overflows. A corner of
/// a box is below 2⁶³ in magnitude, a value n·x at a corner below 2⁶⁷, a base below 2⁶⁴ and a
/// step at least 1/6, so the bounds are far inside `i128`.
fn range(
    lo: &BigFraction,
    hi: &BigFraction,
    base: &BigFraction,
    step: &BigFraction,
) -> (i128, i128) {
    let quotient = |x: &BigFraction| x.sub(base).div(step).expect("a step is not zero");
    let zero = BigFraction::of(Rational::ZERO);
    // ⌈x⌉ = −⌊−x⌋.
    let first = zero.sub(&quotient(lo)).floor_quotient(1).neg();
    let last = quotient(hi).floor_quotient(1);
    let bound =
        |n: &BigInt| wide_integer(n).expect("the bounds of a box of the catalogue fit in i128");
    (bound(&first), bound(&last))
}

fn count((first, last): (i128, i128)) -> u128 {
    u128::try_from(last - first + 1).unwrap_or(0)
}

fn big(n: u128) -> BigInt {
    BigInt::from_i128(i128::try_from(n).expect("a range of a box fits in i128"))
}

/// The box per coordinate, in exact fractions.
type Bounds<const N: usize> = [(BigFraction, BigFraction); N];

/// A point of a grid in a box with the ranges of its integer steps per coordinate.
type Ranges<const N: usize> = ([BigFraction; N], [(i128, i128); N]);

/// The points base + γ + z of a lattice, for the classes γ of its further translations and the
/// integer vectors z in the coordinates where `periodic` holds.
struct Grid<const N: usize> {
    base: [BigFraction; N],
    classes: Vec<Shift<N>>,
    periodic: [bool; N],
}

impl<const N: usize> Grid<N> {
    /// Per class with points in the box, its point base + γ and the ranges of z per coordinate.
    fn ranges(&self, bounds: &Bounds<N>) -> Vec<Ranges<N>> {
        let one = BigFraction::of(Rational::ONE);
        self.classes
            .iter()
            .filter_map(|(gamma, _)| {
                let p: [BigFraction; N] =
                    std::array::from_fn(|j| self.base[j].add(&BigFraction::of(gamma[j])));
                let mut ranges = [(0, 0); N];
                for j in 0..N {
                    let (lo, hi) = &bounds[j];
                    if self.periodic[j] {
                        ranges[j] = range(lo, hi, &p[j], &one);
                    } else if p[j].cmp_value(lo).is_lt() || p[j].cmp_value(hi).is_gt() {
                        return None;
                    }
                }
                ranges.iter().all(|&r| count(r) > 0).then_some((p, ranges))
            })
            .collect()
    }

    /// The number of its points in the box, exact.
    fn count(&self, bounds: &Bounds<N>) -> BigInt {
        self.ranges(bounds)
            .iter()
            .map(|(_, ranges)| {
                ranges
                    .iter()
                    .fold(BigInt::from_i64(1), |n, &r| n.mul(&big(count(r))))
            })
            .fold(BigInt::from_i64(0), |s, n| s.add(&n))
    }

    /// Its points in the box.
    fn points(&self, bounds: &Bounds<N>) -> Vec<[BigFraction; N]> {
        let mut out = Vec::new();
        for (p, ranges) in self.ranges(bounds) {
            let mut points = vec![p];
            for (j, &(first, last)) in ranges.iter().enumerate() {
                points = points
                    .into_iter()
                    .flat_map(|q| {
                        (first..=last).map(move |k| {
                            let mut q = q.clone();
                            q[j] = q[j].add(&BigFraction::integer(&BigInt::from_i128(k)));
                            q
                        })
                    })
                    .collect();
            }
            out.extend(points);
        }
        out
    }
}

/// A face of a box through which lines enter it: the coordinate i, the side s of the box in it,
/// and the points where the translates of a line meet the plane xᵢ = s.
type Face<const N: usize> = (usize, BigFraction, Grid<N>);

/// The translates of an element that may meet a box.
enum Translates<const N: usize> {
    /// The translates of a point, or of the inversion point of a rotoinversion axis.
    Points(Grid<N>),
    /// The translates of a line by the points where they enter the box: for each coordinate i
    /// that its direction d changes, the face of the box at the lower side where dᵢ > 0 and at the
    /// upper one where dᵢ < 0. A translate that meets the box enters it through one point, which
    /// lies on one face or on several.
    Lines(Vec<Face<N>>),
    /// The translates of a hyperplane.
    Planes(Box<Hyperplanes<N>>),
}

/// The translates n·x = c + k·step of a hyperplane, or c alone where the step is 0, with the
/// least and the greatest value of n·x over the corners of a box.
struct Hyperplanes<const N: usize> {
    normal: [i64; N],
    base: BigFraction,
    step: Option<BigFraction>,
    lo: BigFraction,
    hi: BigFraction,
}

/// The face of a box at the side s in the coordinate i through which the translates of the line
/// c + λd enter it.
fn face<const N: usize>(
    i: usize,
    side: BigFraction,
    d: [i64; N],
    c: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
) -> Face<N> {
    let exact_d = |m: usize| BigFraction::of(r(d[m]));
    let lambda = side.sub(&c[i]).div(&exact_d(i)).expect("dᵢ ≠ 0");
    let base: [BigFraction; N] = std::array::from_fn(|m| {
        if m == i {
            side.clone()
        } else {
            c[m].add(&lambda.mul(&exact_d(m)))
        }
    });
    // A translation s moves the point on the plane by s − (sᵢ/dᵢ)·d.
    let project = |s: &[Rational; N]| -> [Rational; N] {
        let si = s[i].checked_div(r(d[i])).expect(DATA);
        std::array::from_fn(|m| {
            if m == i {
                Rational::ZERO
            } else {
                s[m].checked_sub(si.checked_mul(r(d[m])).expect(DATA))
                    .expect(DATA)
            }
        })
    };
    let mut generators: Vec<Shift<N>> = centring
        .iter()
        .map(|t| (project(t.components()), exact::components(t.components())))
        .collect();
    if lattice.periodic(i) {
        let unit: [Rational; N] = std::array::from_fn(|m| r(i64::from(m == i)));
        generators.push((project(&unit), exact::components(&unit)));
    }
    let periodic: [bool; N] = std::array::from_fn(|m| m != i && lattice.periodic(m));
    let grid = Grid {
        base,
        classes: classes(&generators, |m| periodic[m]),
        periodic,
    };
    (i, side, grid)
}

impl<const N: usize> Translates<N> {
    fn of(
        e: &SymmetryElement<N>,
        lattice: &TranslationLattice<N>,
        centring: &[Vector<Rational, N>],
        bounds: &Bounds<N>,
    ) -> Self {
        let along = directions(&e.location);
        let periodic: [bool; N] = std::array::from_fn(|j| lattice.periodic(j));
        let anchor = e
            .inversion_point
            .or_else(|| along.is_empty().then_some(e.location.constant));
        if let Some(p) = anchor {
            let centred: Vec<Shift<N>> = centring
                .iter()
                .map(|t| (*t.components(), exact::components(t.components())))
                .collect();
            return Self::Points(Grid {
                base: exact::components(p.components()),
                classes: classes(&centred, |j| periodic[j]),
                periodic,
            });
        }
        // A line of space has two normals and meets the box through its faces; a hyperplane has
        // one.
        let normals = nullspace(&along);
        if normals.len() > 1 {
            let d = along[0];
            let c = exact::components(e.location.constant.components());
            let faces = (0..N)
                .filter(|&i| d[i] != 0)
                .map(|i| {
                    let side = if d[i] > 0 {
                        bounds[i].0.clone()
                    } else {
                        bounds[i].1.clone()
                    };
                    face(i, side, d, &c, lattice, centring)
                })
                .collect();
            return Self::Lines(faces);
        }
        let normal = normals[0];
        let dot = |x: &[BigFraction; N]| {
            normal
                .iter()
                .zip(x)
                .fold(BigFraction::of(Rational::ZERO), |s, (&n, x)| {
                    s.add(&BigFraction::of(r(n)).mul(x))
                })
        };
        // The values n·s of the translations s: the multiples of their greatest common divisor.
        let values: Vec<Rational> = translations(lattice, centring)
            .iter()
            .map(|t| {
                normal
                    .iter()
                    .zip(t)
                    .map(|(&n, x)| x.checked_mul(r(n)).expect(DATA))
                    .fold(Rational::ZERO, |s, x| s.checked_add(x).expect(DATA))
            })
            .collect();
        let d = denominator(&values);
        let g = values.iter().fold(0, |g, v| {
            gcd_i64(g, v.checked_mul(r(d)).expect(DATA).numer()).expect(DATA)
        });
        let step = (g != 0).then(|| BigFraction::of(Rational::new(g, d).expect(DATA)));
        let corners: Vec<BigFraction> = (0..1_usize << N)
            .map(|mask| {
                let corner: [BigFraction; N] = std::array::from_fn(|j| {
                    if mask >> j & 1 == 0 {
                        bounds[j].0.clone()
                    } else {
                        bounds[j].1.clone()
                    }
                });
                dot(&corner)
            })
            .collect();
        let lo = corners
            .iter()
            .min_by(|a, b| a.cmp_value(b))
            .expect("a box has corners")
            .clone();
        let hi = corners
            .iter()
            .max_by(|a, b| a.cmp_value(b))
            .expect("a box has corners")
            .clone();
        Self::Planes(Box::new(Hyperplanes {
            normal,
            base: dot(&exact::components(e.location.constant.components())),
            step,
            lo,
            hi,
        }))
    }

    /// The box with the coordinates of the faces `on` fixed at their sides.
    fn on_faces(faces: &[Face<N>], on: &[usize], bounds: &Bounds<N>) -> Bounds<N> {
        std::array::from_fn(|m| match faces.iter().find(|(i, _, _)| *i == m) {
            Some((_, side, _)) if on.contains(&m) => (side.clone(), side.clone()),
            _ => bounds[m].clone(),
        })
    }

    /// The number of the translates that meet the box, exact: for lines by inclusion and
    /// exclusion over the faces each enters through.
    fn count(&self, bounds: &Bounds<N>) -> BigInt {
        match self {
            Self::Points(grid) => grid.count(bounds),
            Self::Lines(faces) => {
                let mut total = BigInt::from_i64(0);
                for mask in 1..1_usize << faces.len() {
                    let chosen: Vec<usize> =
                        (0..faces.len()).filter(|k| mask >> k & 1 == 1).collect();
                    let on: Vec<usize> = chosen.iter().map(|&k| faces[k].0).collect();
                    let n = faces[chosen[0]]
                        .2
                        .count(&Self::on_faces(faces, &on, bounds));
                    total = if chosen.len() % 2 == 1 {
                        total.add(&n)
                    } else {
                        total.sub(&n)
                    };
                }
                total
            }
            Self::Planes(planes) => match &planes.step {
                Some(step) => big(count(range(&planes.lo, &planes.hi, &planes.base, step))),
                None => BigInt::from_i64(i64::from(
                    planes.base.cmp_value(&planes.lo).is_ge()
                        && planes.base.cmp_value(&planes.hi).is_le(),
                )),
            },
        }
    }

    /// The translates of the element that meet the box.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a translate does not fit.
    fn list(&self, e: &SymmetryElement<N>, bounds: &Bounds<N>) -> Result<Vec<SymmetryElement<N>>> {
        let along = directions(&e.location);
        let through = |p: &[BigFraction; N]| -> Result<SymmetryElement<N>> {
            let inversion_point = match e.inversion_point {
                Some(_) => Some(Vector::new(exact::to_rationals(p, OPERATION)?)),
                None => None,
            };
            Ok(SymmetryElement {
                location: flat(p, &along, OPERATION)?,
                inversion_point,
                ..*e
            })
        };
        match self {
            Self::Points(grid) => grid.points(bounds).iter().map(through).collect(),
            Self::Lines(faces) => {
                let mut out = Vec::new();
                for (k, (i, _, grid)) in faces.iter().enumerate() {
                    for q in grid.points(&Self::on_faces(faces, &[*i], bounds)) {
                        // A translate that enters on an earlier face too is listed there.
                        let earlier = faces[..k]
                            .iter()
                            .any(|(j, side, _)| q[*j].cmp_value(side).is_eq());
                        if !earlier {
                            out.push(through(&q)?);
                        }
                    }
                }
                Ok(out)
            }
            Self::Planes(planes) => {
                let Hyperplanes {
                    normal,
                    base,
                    step,
                    lo,
                    hi,
                } = &**planes;
                let values: Vec<BigFraction> = match step {
                    Some(step) => {
                        let (first, last) = range(lo, hi, base, step);
                        (first..=last)
                            .map(|k| {
                                base.add(&BigFraction::integer(&BigInt::from_i128(k)).mul(step))
                            })
                            .collect()
                    }
                    None if base.cmp_value(lo).is_ge() && base.cmp_value(hi).is_le() => {
                        vec![base.clone()]
                    }
                    None => Vec::new(),
                };
                let zero = || BigFraction::of(Rational::ZERO);
                values
                    .into_iter()
                    .map(|v| {
                        let mut a: exact::Rows<N> =
                            std::array::from_fn(|_| std::array::from_fn(|_| zero()));
                        let mut t: [BigFraction; N] = std::array::from_fn(|_| zero());
                        a[0] = normal.map(|n| BigFraction::of(r(n)));
                        t[0] = v;
                        Ok(SymmetryElement {
                            location: location(&a, &t, OPERATION)?,
                            ..*e
                        })
                    })
                    .collect()
            }
        }
    }
}

pub(crate) mod family {
    use super::{DATA, SymmetryElement, elements_of};
    use crate::analysis::OperationDescription;
    use crate::analysis::descriptions::family::Described;
    use crate::catalogue::affine_group::AffineGroupKey;
    use crate::catalogue::affine_group::sealed::Affine;
    use crate::catalogue::{CatalogueKey, PointGroupKey, Setting};
    use crate::group::translations::TranslationLattice;
    use crate::op::{AffineOp, PointOp, TimeReversal};

    /// The families whose settings have symmetry elements, by the operations of the family: a
    /// group with translations by its affine operations, a point group, with or without time
    /// reversal, by its point operations, with the lattice {0}.
    pub trait Elements<K: CatalogueKey> {
        /// A symmetry element.
        type Element: 'static;

        /// The symmetry elements of a setting.
        fn symmetry_elements_of(setting: Setting<K>) -> &'static [Self::Element];
    }

    impl<K, const N: usize> Elements<K> for AffineOp<N>
    where
        K: AffineGroupKey<Operation = Self>,
        K::PointGroup: Described<N> + PointGroupKey<Operation = PointOp<N>>,
    {
        type Element = SymmetryElement<N>;

        fn symmetry_elements_of(setting: Setting<K>) -> &'static [SymmetryElement<N>] {
            <K as Affine>::affine_of(setting).elements.get_or_init(|| {
                let linear: Vec<OperationDescription<N>> = setting
                    .describe_operations()
                    .iter()
                    .map(|d| d.linear)
                    .collect();
                let (lattice, centring) = setting.lattice_and_centring();
                elements_of(setting.operations(), &linear, lattice, &centring)
                    .expect(DATA)
                    .into()
            })
        }
    }

    impl<K, const N: usize, T> Elements<K> for PointOp<N, T>
    where
        K: Described<N> + PointGroupKey<Operation = Self>,
        T: TimeReversal,
    {
        type Element = SymmetryElement<N>;

        fn symmetry_elements_of(setting: Setting<K>) -> &'static [SymmetryElement<N>] {
            K::symmetry_elements_cell_of(setting).get_or_init(|| {
                let linear = K::descriptions_of(setting);
                elements_of(setting.operations(), linear, TranslationLattice::ZERO, &[])
                    .expect(DATA)
                    .into()
            })
        }
    }
}

/// A symmetry element of a setting, by the operations of its family.
type ElementOf<K> = <<K as Operations>::Operation as family::Elements<K>>::Element;

impl<K: CatalogueKey + Operations> Setting<K> {
    /// The symmetry elements (ITA 2016 § 1.2.3, Table 1.2.3.1, pp. 20–21), sorted by the
    /// dimension of the element, then by descending n, by the directions, by the constant
    /// compared from the last coordinate backwards, by the kind, and the element without time
    /// reversal before the one with it.
    ///
    /// - **A group with translations** ([`AffineGroupKey`]): each element once modulo the
    ///   translations of the lattice and the centring (for the plane groups as ITA draws them,
    ///   Chapter 2.2, pp. 176–192, `cm`: the mirror line `0,y` and the glide line `1/4,y`). Of
    ///   the translates of each whose constant has its periodic coordinates in [0, 1) the least,
    ///   compared from the last coordinate backwards; of a rotoinversion axis the least axis, its
    ///   inversion point in the first period along it. Every translate that meets a box gives
    ///   [`symmetry_elements_in`](Self::symmetry_elements_in).
    /// - **A point group** ([`PointGroupKey`]): its elements, each through
    ///   the origin, which every operation fixes; it has no translates. A rotation point of the
    ///   plane, a rotation or rotoinversion axis of space with its inversion point at the origin,
    ///   a mirror, and a centre at the origin.
    ///   A magnetic point group has the elements of its family group F, each carrying the time
    ///   reversal of its defining operation
    ///   ([`has_time_reversal`](SymmetryElement::has_time_reversal)): the axis of `4'mm'` holds
    ///   4⁺′, 2 and 4⁻′ and is the axis `4'`. A grey group lists the elements of F twice, once
    ///   without time reversal and once with it.
    ///
    /// ```
    /// use symcrys::SymmetryElementKind;
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::magnetic_point_groups::MagneticPointGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// let cm = PlaneGroup::Cm.standard_setting().symmetry_elements();
    /// let lines: Vec<String> = cm.iter().map(|e| e.location.to_string()).collect();
    /// assert_eq!(lines, ["0,y", "1/4,y"]);
    /// assert_eq!(cm[1].kind, SymmetryElementKind::Glide);
    ///
    /// let mmm = CrystalClass::Mmm.standard_setting().symmetry_elements();
    /// let at: Vec<String> = mmm.iter().map(|e| e.location.to_string()).collect();
    /// assert_eq!(at, ["0,0,0", "0,0,z", "0,y,0", "x,0,0", "0,y,z", "x,0,z", "x,y,0"]);
    ///
    /// let m = "4'mm'".parse::<MagneticPointGroup>()?.standard_setting();
    /// let primed: Vec<String> = m
    ///     .symmetry_elements()
    ///     .iter()
    ///     .map(|e| format!("{}{}", e.location, if e.has_time_reversal { "'" } else { "" }))
    ///     .collect();
    /// assert_eq!(primed, ["0,0,z'", "0,y,z", "x,-x,z'", "x,0,z", "x,x,z'"]);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Where an operation of the catalogue is not described, a fault of the crate: its operations
    /// are small exact data.
    #[must_use]
    pub fn symmetry_elements(self) -> &'static [ElementOf<K>]
    where
        K::Operation: family::Elements<K>,
    {
        <K::Operation as family::Elements<K>>::symmetry_elements_of(self)
    }
}

impl<K: AffineGroupKey> Setting<K> {
    /// The lattice and the centring translations.
    fn lattice_and_centring<const N: usize>(
        self,
    ) -> (&'static TranslationLattice<N>, Vec<Vector<Rational, N>>)
    where
        K: AffineGroupKey<Operation = AffineOp<N>>,
    {
        let affine = <K as Affine>::affine_of(self);
        (affine.group.law().lattice(), affine.centring.to_vec())
    }

    /// Every translate of the symmetry elements by the translations of the lattice and the
    /// centring that meets the box with the corners `lower` and `upper` (lower ≤ upper in each
    /// coordinate; a plane, a line or a point also), boundary included: the points inside it,
    /// the lines and planes that cross or touch it, as their translates, not clipped, since
    /// clipping is drawing, and a rotoinversion axis where its inversion point lies inside.
    /// Written and sorted as [`symmetry_elements`](Self::symmetry_elements) writes and sorts
    /// them. The number of elements is counted exactly before any is listed.
    ///
    /// ```
    /// use symcrys::{Rational, Vector};
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// let p4 = PlaneGroup::P4.standard_setting();
    /// let one = Vector::new([Rational::from(1); 2]);
    /// let cell = p4.symmetry_elements_in(Vector::zero(), one)?;
    /// // The fourfold points at the corners and the centre, the twofold ones on the edges.
    /// assert_eq!(cell.iter().filter(|e| e.n == 4).count(), 5);
    /// assert_eq!(cell.iter().filter(|e| e.n == 2).count(), 4);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where a coordinate of `lower` exceeds that of `upper`;
    /// [`Error::SymmetryElementsExceeded`] where the box meets more than [`SYMMETRY_ELEMENT_COUNT`]
    /// elements; [`Error::Overflow`] where a coordinate of an element listed does not fit; the
    /// count and the values on the way to it are exact.
    ///
    /// # Panics
    ///
    /// As [`symmetry_elements`](Self::symmetry_elements).
    pub fn symmetry_elements_in<const N: usize>(
        self,
        lower: Vector<Rational, N>,
        upper: Vector<Rational, N>,
    ) -> Result<Vec<SymmetryElement<N>>>
    where
        K: AffineGroupKey<Operation = AffineOp<N>>,
        K::PointGroup: Described<N> + PointGroupKey<Operation = PointOp<N>>,
    {
        crate::error::named("Setting::symmetry_elements_in", || {
            let (lattice, centring) = self.lattice_and_centring();
            elements_in(self.symmetry_elements(), lattice, &centring, lower, upper)
        })
    }
}

/// The translates of the elements by the lattice and the centring that meet a box, as
/// [`Setting::symmetry_elements_in`] gives them.
///
/// # Errors
///
/// As [`Setting::symmetry_elements_in`].
pub(crate) fn elements_in<const N: usize>(
    elements: &[SymmetryElement<N>],
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
    lower: Vector<Rational, N>,
    upper: Vector<Rational, N>,
) -> Result<Vec<SymmetryElement<N>>> {
    if (0..N).any(|j| lower[j] > upper[j]) {
        return Err(Error::InvalidInput {
            operation: OPERATION,
            reason: "the box is empty: its lower corner lies above its upper corner in a \
                     coordinate; pass the corners in order",
        });
    }
    let bounds: Bounds<N> =
        std::array::from_fn(|j| (BigFraction::of(lower[j]), BigFraction::of(upper[j])));
    let translates: Vec<(&SymmetryElement<N>, Translates<N>)> = elements
        .iter()
        .map(|e| (e, Translates::of(e, lattice, centring, &bounds)))
        .collect();
    let total = translates
        .iter()
        .fold(BigInt::from_i64(0), |s, (_, t)| s.add(&t.count(&bounds)));
    let excess = total.sub(&big(SYMMETRY_ELEMENT_COUNT as u128));
    if !excess.is_negative() && !excess.is_zero() {
        return Err(Error::SymmetryElementsExceeded {
            operation: OPERATION,
            count: total
                .magnitude_u128()
                .and_then(|count| u64::try_from(count).ok())
                .map_or(LARGEST_EXACT_COUNT, |count| count.min(LARGEST_EXACT_COUNT)),
            bound: SYMMETRY_ELEMENT_COUNT,
        });
    }
    let mut out = Vec::new();
    for (e, t) in &translates {
        out.extend(t.list(e, &bounds)?);
    }
    out.sort_by(order);
    Ok(out)
}

#[cfg(test)]
mod tests;

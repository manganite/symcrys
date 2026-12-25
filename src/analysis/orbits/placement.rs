//! The placement of a point in floating point onto the most special symmetry element of a group
//! within a tolerance, in every dimension and for every rank of the lattice
//! (`docs/process/conventions.md`, "Points in floating point"): the candidates are the fixed sets
//! of the site-symmetry groups modulo the lattice
//! ([`special_sets`](crate::analysis::elements::fixed::special_sets), for a setting the orbits of
//! its Wyckoff positions), their distances per coordinate decided exactly ([`nearest`]), so that
//! the answer holds for the numbers given also where the matrices have large entries.

use super::caller::{Found, exactly_at, fixes_every_point, orbit, overflow, sealed, symmetry};
use super::{OrbitEntry, SiteSymmetry};
use crate::analysis::elements::fixed::FixedSet;
use crate::analysis::nearest::{Measure, Near, lower_bound, nearest};
use crate::error::{Error, Result};
use crate::group::AffineGroup;
use crate::group::translations::TranslationLattice;
use crate::math::Vector;
use crate::math::exact::{self, BigFraction, integer};
use crate::op::{AffineOp, SymOp, TimeReversal, TranslationPart};
use crate::tolerances::{Points, Tolerance};
use std::cmp::Ordering;

const OPERATION: &str = "site symmetry and orbit of a point in floating point";

impl<const N: usize> sealed::InGroup<N> for Vector<f64, N> {
    fn site_symmetry_in_group(
        self,
        group: &AffineGroup<N>,
        tolerance: Tolerance<Points>,
    ) -> Result<SiteSymmetry<Self, AffineOp<N>>> {
        let ops = group.reduced_operations();
        let lattice = group.group().law().lattice();
        let candidates = group
            .special_sets()?
            .iter()
            .map(|(e, order)| (e, *order, ()));
        let (found, _) = place(ops, candidates, &self, tolerance, lattice)?;
        let written = located_f64(ops, found, lattice)?;
        symmetry(group, written.point, written)
    }

    fn orbit_in_group(
        self,
        group: &AffineGroup<N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        let lattice = group.group().law().lattice();
        let candidates = group
            .special_sets()?
            .iter()
            .map(|(e, order)| (e, *order, ()));
        let (found, _) = place(
            group.reduced_operations(),
            candidates,
            &self,
            tolerance,
            lattice,
        )?;
        let g = group.group();
        orbit(g.elements(), g, lattice, &found, |x| {
            to_f64(x, lattice, OPERATION)
        })
    }
}

/// A located point in floating point with the lattice translations of its site symmetry: a
/// periodic coordinate just below 1, which rounds to 1, is written 0, the representative one
/// lattice vector eᵢ lower, and each translation t of an operation (W, w) becomes t − (I − W)·eᵢ,
/// so that W·x + w + t = x holds for the point written.
///
/// # Errors
///
/// [`Error::OutOfRange`] where a coordinate of the point set onto its symmetry element lies above
/// `f64::MAX` in magnitude; [`Error::Overflow`] where a translation does not fit.
pub(crate) fn located_f64<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    ops: &[SymOp<N, T, W>],
    found: Found<N>,
    lattice: &TranslationLattice<N>,
) -> Result<Found<N, Vector<f64, N>>> {
    let (point, wrapped) = rounded(&found.point, lattice, OPERATION)?;
    let mut translations = Vec::with_capacity(found.translations.len());
    for (&index, t) in found.operations.iter().zip(&found.translations) {
        let w = ops[index].linear_part().rows();
        let t = t.components();
        // t_k − Σᵢ (δ_ki − W_ki) over the wrapped i, in i128, so that only the result can overflow.
        let mut adjusted = [0_i64; N];
        for (k, a) in adjusted.iter_mut().enumerate() {
            let sum = (0..N)
                .filter(|&i| wrapped[i])
                .fold(i128::from(t[k]), |s, i| {
                    s - i128::from(k == i) + i128::from(w[k][i])
                });
            *a = i64::try_from(sum).map_err(|_| overflow())?;
        }
        translations.push(Vector::new(adjusted));
    }
    Ok(Found {
        point,
        operations: found.operations,
        translations,
    })
}

/// The point in floating point, each coordinate correctly rounded; a periodic coordinate just
/// below 1, which rounds to 1, becomes 0.
///
/// # Errors
///
/// [`Error::OutOfRange`] for a coordinate above `f64::MAX` in magnitude, which only a coordinate
/// along which the lattice has no translations can reach.
pub(crate) fn to_f64<const N: usize>(
    x: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
    operation: &'static str,
) -> Result<Vector<f64, N>> {
    rounded(x, lattice, operation).map(|(point, _)| point)
}

/// [`to_f64`], with whether each coordinate rounds to 1 and is written 0.
///
/// # Errors
///
/// As [`to_f64`].
fn rounded<const N: usize>(
    x: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
    operation: &'static str,
) -> Result<(Vector<f64, N>, [bool; N])> {
    let mut point = x.each_ref().map(BigFraction::to_f64);
    if !point.iter().all(|c| c.is_finite()) {
        return Err(Error::OutOfRange { operation });
    }
    let wrapped = std::array::from_fn(|i| lattice.periodic(i) && point[i] >= 1.0);
    for (c, wrapped) in point.iter_mut().zip(wrapped) {
        if wrapped {
            *c = 0.0;
        }
    }
    Ok((Vector::new(point), wrapped))
}

/// A point in floating point as the binary fractions of its coordinates, modulo the lattice.
///
/// # Errors
///
/// [`Error::NotFinite`] for a coordinate that is not finite.
pub(crate) fn exact_point<const N: usize>(
    p: &Vector<f64, N>,
    lattice: &TranslationLattice<N>,
    operation: &'static str,
) -> Result<[BigFraction; N]> {
    if !p.components().iter().all(|x| x.is_finite()) {
        return Err(Error::NotFinite { operation });
    }
    Ok(lattice.reduce_exact(p.components().map(BigFraction::from_f64)))
}

/// The points compared from the first coordinate on.
pub(crate) fn cmp_from_front(a: &[BigFraction], b: &[BigFraction]) -> Ordering {
    a.iter()
        .zip(b)
        .map(|(x, y)| x.cmp_value(y))
        .find(|o| o.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// The points of the lattice translates of a fixed set nearest to q in the measure, modulo the
/// lattice, with their distance and the square of their Euclidean distance ([`Near`]): per
/// coordinate the least of all translates, and of the points at that distance, onto each
/// translate, the nearest in the Euclidean norm of the lattice coordinates ([`nearest`]).
///
/// # Errors
///
/// [`Error::Overflow`] where an image of a lattice vector under the normals of the set does not
/// fit.
pub(crate) fn onto<const N: usize>(
    set: &FixedSet<N>,
    q: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
    measure: Measure<'_, N>,
) -> Result<Vec<Near<N>>> {
    let through = exact::components(set.constant().components());
    Ok(nearest(q, &through, &set.directions(), lattice, measure)?
        .into_iter()
        .map(|near| Near {
            point: lattice.reduce_exact(near.point),
            ..near
        })
        .collect())
}

/// A lower bound of the distance of q to a fixed set and its lattice translates in the measure
/// ([`lower_bound`]): a set farther than it need not be searched.
pub(crate) fn below<const N: usize>(
    set: &FixedSet<N>,
    q: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
    measure: Measure<'_, N>,
) -> BigFraction {
    let through = exact::components(set.constant().components());
    lower_bound(q, &through, &set.directions(), lattice, measure)
}

/// The order of two points equally near by their distance: the square of the Euclidean distance
/// ([`Near`]), then the point modulo the lattice compared from the first coordinate, so that the
/// answer depends on the points alone.
pub(crate) fn cmp_near<const N: usize>(a: &Near<N>, b: &Near<N>) -> Ordering {
    a.distance
        .cmp_value(&b.distance)
        .then_with(|| a.euclidean.cmp_value(&b.euclidean))
        .then_with(|| cmp_from_front(&a.point, &b.point))
}

/// The site symmetry of a point in floating point under the elements `ops` of a group modulo its
/// lattice (`docs/process/conventions.md`, "Points in floating point"): the point set onto the
/// candidate that [`choose`] chooses, with the label of that candidate, none for the whole space.
/// The lattice translations are computed for the candidate chosen only.
///
/// The point set onto a fixed set is a fraction whose terms grow with the steps of [`nearest`];
/// it is taken in lowest terms before its site symmetry is decided, as the coordinates of an exact
/// point are. An integer of any length that fits in an `i128` is held as one
/// ([`BigInt`](crate::math::wide::BigInt)), so that where the point in lowest terms fits, its site
/// symmetry and orbit are computed in `i128`, as for an exact point, and a value on the way that
/// does not fit goes on in integers of any length; where the point does not fit, its terms are the
/// least of its value. The value is the same either way, and so is every result.
///
/// # Errors
///
/// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::Overflow`] where a distance
/// or a lattice translation of the site symmetry chosen does not fit.
pub(crate) fn place<'a, const N: usize, T: TimeReversal, W: TranslationPart<N>, L: Copy>(
    ops: &[SymOp<N, T, W>],
    candidates: impl Iterator<Item = (&'a FixedSet<N>, usize, L)>,
    p: &Vector<f64, N>,
    tolerance: Tolerance<Points>,
    lattice: &TranslationLattice<N>,
) -> Result<(Found<N>, Option<L>)> {
    let (order, on, label) = choose(candidates, p, tolerance, lattice)?;
    // In lowest terms, the cheaper form of the same value, in the general position as on an
    // element.
    let on = on.map(|c| c.lowest());
    if order == 1 {
        // The general position: the operations that fix every point, the identity, and in a grey
        // group the identity combined with time reversal.
        let operations: Vec<usize> = (0..ops.len())
            .filter(|&i| fixes_every_point(&ops[i]))
            .collect();
        let translations = vec![Vector::zero(); operations.len()];
        let found = Found {
            point: on,
            operations,
            translations,
        };
        return Ok((found, label));
    }
    Ok((exactly_at(ops, on, lattice)?, label))
}

/// The point in floating point set onto its symmetry element (`docs/process/conventions.md`,
/// "Points in floating point"), not reduced to lowest terms, with the order of its site-symmetry
/// group and the label of the candidate it is set onto, none for the whole space: of the fixed sets
/// of the site-symmetry groups (`candidates`, each with the order of its site-symmetry group and a
/// label) whose distance to the point, per coordinate modulo the lattice, is below the tolerance,
/// the one of the site-symmetry group of the highest order, of those of equal order the nearest;
/// the whole space, fixed by the identity, always qualifies. The point is set onto the point of the
/// set nearest to it ([`onto`]); of candidates equally near, onto the one nearest in the Euclidean
/// norm of the lattice coordinates, then the one whose point is least modulo the lattice, compared
/// from the first coordinate ([`cmp_near`]): a rule of the points alone, so that the answer does
/// not depend on the order of the operations. A set whose lower bound ([`below`]) already rules it
/// out is not searched.
///
/// # Errors
///
/// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::Overflow`] where a distance
/// does not fit.
pub(crate) fn choose<'a, const N: usize, L: Copy>(
    candidates: impl Iterator<Item = (&'a FixedSet<N>, usize, L)>,
    p: &Vector<f64, N>,
    tolerance: Tolerance<Points>,
    lattice: &TranslationLattice<N>,
) -> Result<(usize, [BigFraction; N], Option<L>)> {
    let q = exact_point(p, lattice, OPERATION)?;
    let bound = BigFraction::from_f64(tolerance.value());
    let zero = integer(0);
    // The best so far: the order of its site-symmetry group, the point set onto it and its label;
    // the whole space, at distance 0, fixed pointwise by the identity alone, first.
    let mut best: (usize, Near<N>, Option<L>) = (
        1,
        Near {
            point: q.clone(),
            distance: zero.clone(),
            euclidean: zero,
        },
        None,
    );
    for (set, order, label) in candidates {
        if order < best.0 {
            continue;
        }
        let least = below(set, &q, lattice, Measure::PerCoordinate);
        if least.cmp_value(&bound) != Ordering::Less
            || (order == best.0 && least.cmp_value(&best.1.distance) == Ordering::Greater)
        {
            continue;
        }
        for near in onto(set, &q, lattice, Measure::PerCoordinate)? {
            if near.distance.cmp_value(&bound) != Ordering::Less {
                continue;
            }
            if order > best.0 || cmp_near(&near, &best.1).is_lt() {
                best = (order, near, Some(label));
            }
        }
    }
    let (order, Near { point, .. }, label) = best;
    Ok((order, point, label))
}

impl<const N: usize> AffineGroup<N> {
    /// The site symmetry of a point in floating point, first moved onto the most special position
    /// within `tolerance`, which bounds the difference of each coordinate.
    ///
    /// For the rest see [`site_symmetry`](Self::site_symmetry). A coordinate rounded to four
    /// places, 0.3333 for 1/3, needs a tolerance of 10⁻⁴.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    pub fn site_symmetry_with(
        &self,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<SiteSymmetry<Vector<f64, N>, AffineOp<N>>> {
        crate::error::named("AffineGroup::site_symmetry_with", || {
            sealed::InGroup::site_symmetry_in_group(point, self, tolerance)
        })
    }

    /// The orbit of a point in floating point, first moved onto the most special position within
    /// `tolerance`, as [`site_symmetry_with`](Self::site_symmetry_with) moves it.
    ///
    /// # Errors
    ///
    /// As [`orbit`](Self::orbit).
    pub fn orbit_with(
        &self,
        point: Vector<f64, N>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Vector<f64, N>>>> {
        crate::error::named("AffineGroup::orbit_with", || {
            sealed::InGroup::orbit_in_group(point, self, tolerance)
        })
    }
}

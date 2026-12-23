//! The distance of a point to every Wyckoff position of a setting, in every dimension and for
//! every rank of the lattice, the point groups (r = 0) included (`docs/conventions.md`, "Points in
//! floating point"), with the nearest point of each, decided exactly: per coordinate modulo the
//! lattice, or Euclidean in the metric of a basis, whose square root is taken once at the end.
//!
//! The point set of a position is the union of the fixed sets of its orbit, the centrings
//! included, with all their lattice translates: points, lines or planes; the whole space for the
//! general position.

use super::WyckoffPosition;
use super::bravais_group::ExactMetric;
use super::elements::fixed::FixedSet;
use super::nearest::{Measure, Near};
use super::orbits::placement::{below, cmp_near, exact_point, onto, to_f64};
use super::orbits::points::PointsOf;
use super::orbits::points::sealed::Of;
use crate::basis::LatticeBasis;
use crate::catalogue::sealed::Operations;
use crate::catalogue::{CatalogueKey, Setting};
use crate::error::{Error, Result};
use crate::math::exact::{self, BigFraction};
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use crate::op::{NonMagnetic, TranslationPart};
use crate::tolerances::{MetricTensors, Tolerance};
use std::cmp::Ordering;

const OPERATION: &str = "Wyckoff distances";

/// How far a point lies from one Wyckoff position, with the point of the position nearest to it.
///
/// Given by [`Setting::wyckoff_distances`], one for each position (and by
/// [`Setting::wyckoff_distances_with`]). `N` is the dimension, `P` the type of the point and `D`
/// that of the distance: [`Vector<Rational, N>`](crate::Vector) and [`Rational`] for an exact
/// point, [`Vector<f64, N>`](crate::Vector) and `f64` for one in floating point.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct WyckoffDistance<const N: usize, P, D> {
    /// The Wyckoff position.
    pub position: &'static WyckoffPosition<N>,
    /// The point of the position that is nearest to the given one; in a group with translations its
    /// translate in the cell, with coordinates along the lattice in [0, 1).
    pub point: P,
    /// The distance: the largest amount by which a coordinate has to change, or, measured with a
    /// lattice basis, the Euclidean distance in the unit of the basis.
    pub distance: D,
}

/// How [`Setting::wyckoff_distances_with`] measures: the lattice basis in whose unit, and how
/// closely the cell must have the symmetry of the group.
///
/// The default has no lattice basis: the distances are then those of
/// [`Setting::wyckoff_distances`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct WyckoffDistanceOptions<const N: usize> {
    // Each field has its default: the derive does not take one for the container with a const
    // generic parameter.
    #[cfg_attr(feature = "serde", serde(default))]
    lattice_basis: Option<LatticeBasis<N>>,
    /// `None` where none was given: a tolerance without a basis has nothing to compare.
    #[cfg_attr(feature = "serde", serde(default))]
    tolerance: Option<Tolerance<MetricTensors>>,
}

impl<const N: usize> WyckoffDistanceOptions<N> {
    /// Measures Euclidean distances with `lattice_basis`, the cell of the setting in Cartesian
    /// coordinates.
    pub fn lattice_basis(mut self, lattice_basis: LatticeBasis<N>) -> Self {
        self.lattice_basis = Some(lattice_basis);
        self
    }

    /// How closely every operation of the group must keep the cell, 10⁻⁵
    /// ([`EPSILON`](crate::EPSILON)) where it is not set.
    ///
    /// [`LatticeBasis::operations_in_bravais_group_with`] says what it bounds. A measured cell may
    /// need a larger one. It goes with a lattice basis:
    /// [`Setting::wyckoff_distances_with`] refuses it without one.
    pub fn tolerance(mut self, tolerance: Tolerance<MetricTensors>) -> Self {
        self.tolerance = Some(tolerance);
        self
    }
}

/// A distance found exactly: the index of the position, its nearest point modulo the lattice, and
/// the distance per coordinate or the square of the Euclidean one.
struct Exact<const N: usize> {
    position: usize,
    point: [BigFraction; N],
    distance: BigFraction,
}

/// The distances of a point modulo the lattice to every position, exact: to the nearest point of
/// the fixed sets of its orbit and their lattice translates ([`onto`]); of points equally near the
/// one nearest in the Euclidean norm, then the least, compared from the first coordinate
/// ([`cmp_near`]), so that the answer depends on the points alone. A set whose lower bound
/// ([`below`]) exceeds the distance found is not searched.
///
/// # Errors
///
/// [`Error::Overflow`] where an image of a lattice vector under the normals of a set does not fit.
fn distances<const N: usize, W: TranslationPart<N>>(
    setting: Of<N, NonMagnetic, W>,
    q: &[BigFraction; N],
    measure: Measure<'_, N>,
) -> Result<Vec<Exact<N>>> {
    let lattice = setting.translations();
    (0..setting.wyckoff_positions().len())
        .map(|index| {
            // The sets by their lower bound: one farther than the nearest point found is not
            // searched.
            let mut sets: Vec<(BigFraction, &FixedSet<N>)> = setting.wyckoff_positions()[index]
                .orbit()
                .iter()
                .map(|set| (below(set, q, lattice, measure), set))
                .collect();
            sets.sort_by(|a, b| a.0.cmp_value(&b.0));
            let mut best: Option<Near<N>> = None;
            for (least, set) in sets {
                if best
                    .as_ref()
                    .is_some_and(|b| least.cmp_value(&b.distance) == Ordering::Greater)
                {
                    break;
                }
                for near in onto(set, q, lattice, measure)? {
                    if best.as_ref().is_none_or(|b| cmp_near(&near, b).is_lt()) {
                        best = Some(near);
                    }
                }
            }
            // The general position is the whole space.
            let (point, distance) = best.map_or_else(
                || (q.clone(), BigFraction::integer(&BigInt::from_i64(0))),
                |near| (near.point, near.distance),
            );
            Ok(Exact {
                position: index,
                point,
                distance,
            })
        })
        .collect()
}

/// An `f64` that is finite and, where the value is not zero, not zero: a distance beyond the range
/// of `f64` is refused.
fn finite(x: f64, zero: bool) -> Result<f64> {
    if x.is_finite() && (zero || x != 0.0) {
        Ok(x)
    } else {
        Err(Error::OutOfRange {
            operation: OPERATION,
        })
    }
}

/// The point modulo the lattice as `f64`, each coordinate correctly rounded, a periodic one just
/// below 1 rounded to 0; a coordinate that is not periodic and beyond the range of `f64` is
/// refused.
fn point_f64<const N: usize, W>(
    x: &[BigFraction; N],
    setting: Of<N, NonMagnetic, W>,
) -> Result<Vector<f64, N>> {
    to_f64(x, setting.translations(), OPERATION)
}

/// The distances per coordinate of a point in floating point, as the nearest doubles.
fn per_coordinate_f64<const N: usize, W: TranslationPart<N>>(
    setting: Of<N, NonMagnetic, W>,
    point: &Vector<f64, N>,
) -> Result<Vec<WyckoffDistance<N, Vector<f64, N>, f64>>> {
    let q = exact_point(point, setting.translations(), OPERATION)?;
    let positions = setting.wyckoff_positions();
    distances(setting, &q, Measure::PerCoordinate)?
        .into_iter()
        .map(|e| {
            Ok(WyckoffDistance {
                position: &positions[e.position],
                point: point_f64(&e.point, setting)?,
                distance: finite(e.distance.to_f64(), e.distance.is_zero())?,
            })
        })
        .collect()
}

/// x·2^e, exactly.
fn times_power_of_two(x: &BigFraction, e: i32) -> BigFraction {
    let power = BigFraction::integer(&BigInt::from_i64(1).shl(e.unsigned_abs()));
    if e >= 0 {
        x.mul(&power)
    } else {
        x.div(&power).expect("a power of 2 is not zero")
    }
}

pub(crate) mod sealed {
    use super::{Of, WyckoffDistance};
    use crate::error::Result;
    use crate::op::{NonMagnetic, TranslationPart};

    /// What the distances ask of a point; not part of the public interface.
    pub trait Measured<const N: usize>: Sized + Copy {
        /// The distance per coordinate of a point of this kind.
        type Distance: Copy + PartialEq + PartialOrd + std::fmt::Debug;

        /// The distances per coordinate to the Wyckoff positions of a setting.
        fn wyckoff_distances_in<W: TranslationPart<N>>(
            self,
            setting: Of<N, NonMagnetic, W>,
        ) -> Result<Vec<WyckoffDistance<N, Self, Self::Distance>>>;
    }
}

use sealed::Measured;

impl<const N: usize> Measured<N> for Vector<f64, N> {
    type Distance = f64;

    fn wyckoff_distances_in<W: TranslationPart<N>>(
        self,
        setting: Of<N, NonMagnetic, W>,
    ) -> Result<Vec<WyckoffDistance<N, Self, f64>>> {
        per_coordinate_f64(setting, &self)
    }
}

impl<const N: usize> Measured<N> for Vector<Rational, N> {
    type Distance = Rational;

    fn wyckoff_distances_in<W: TranslationPart<N>>(
        self,
        setting: Of<N, NonMagnetic, W>,
    ) -> Result<Vec<WyckoffDistance<N, Self, Rational>>> {
        let positions = setting.wyckoff_positions();
        let q = exact::components(setting.translations().reduce(&self)?.components());
        distances(setting, &q, Measure::PerCoordinate)?
            .into_iter()
            .map(|e| {
                Ok(WyckoffDistance {
                    position: &positions[e.position],
                    point: Vector::new(exact::to_rationals(&e.point, OPERATION)?),
                    distance: e.distance.to_rational(OPERATION)?,
                })
            })
            .collect()
    }
}

/// The distances of a point in floating point with the options: per coordinate without a basis,
/// where a tolerance is refused, else Euclidean in its metric, once every operation of the group
/// keeps it within the tolerance.
fn distances_with<const N: usize, W: TranslationPart<N>>(
    setting: Of<N, NonMagnetic, W>,
    point: Vector<f64, N>,
    options: &WyckoffDistanceOptions<N>,
) -> Result<Vec<WyckoffDistance<N, Vector<f64, N>, f64>>> {
    let Some(lattice) = options.lattice_basis else {
        if options.tolerance.is_some() {
            return Err(Error::InvalidInput {
                operation: OPERATION,
                reason: "no lattice basis is given, and the tolerance says only how closely the \
                         cell of a basis must have the symmetry of the group: pass a lattice basis \
                         too, or leave the tolerance out",
            });
        }
        return per_coordinate_f64(setting, &point);
    };
    let tolerance = options.tolerance.unwrap_or_default();
    let q = exact_point(&point, setting.translations(), OPERATION)?;
    let metric = ExactMetric::new(&lattice);
    for (index, op) in setting.operations().iter().enumerate() {
        if !metric.keeps_within(op.linear_part(), tolerance) {
            return Err(Error::MetricNotKept {
                operation: OPERATION,
                index,
                deviation: metric.deviation(op.linear_part()),
            });
        }
    }
    // The squared distances in the metric Ĝ of the integer basis, times 2^(2e).
    let (g, e) = metric.gram();
    let positions = setting.wyckoff_positions();
    distances(setting, &q, Measure::Metric(&g))?
        .into_iter()
        .map(|d| {
            let squared = times_power_of_two(&d.distance, e);
            Ok(WyckoffDistance {
                position: &positions[d.position],
                point: point_f64(&d.point, setting)?,
                distance: finite(squared.sqrt_to_f64(), squared.is_zero())?,
            })
        })
        .collect()
}

impl<K: CatalogueKey + Operations> Setting<K> {
    /// How far a point lies from every Wyckoff position, each with the point of the position
    /// nearest to it, in the order of [`wyckoff_positions`](Self::wyckoff_positions).
    ///
    /// The distance is the largest amount by which a coordinate has to change, a fraction of the
    /// edges of the cell, with coordinates along lattice translations taken modulo 1. That of an
    /// exact point is exact, and that to the general position is 0.
    /// [`wyckoff_distances_with`](Self::wyckoff_distances_with) gives distances in the unit of a
    /// lattice basis. Not asked of a magnetic point group: time reversal moves no point, and the
    /// distances are those of its family group.
    ///
    /// ```
    /// use symcrys::{Rational, Vector};
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// let pm = PlaneGroup::Pm.standard_setting();
    /// let q = Vector::new([Rational::new(1, 10)?, Rational::new(1, 3)?]);
    /// let distances = pm.wyckoff_distances(q)?;
    /// // c: the general position, then b: 1/2,y, then a: 0,y.
    /// let to_a = &distances[2];
    /// assert_eq!(to_a.position.letter(), 'a');
    /// assert_eq!(to_a.distance, Rational::new(1, 10)?);
    /// assert_eq!(to_a.point, Vector::new([Rational::ZERO, Rational::new(1, 3)?]));
    ///
    /// // A frieze group has translations along a only: y is not reduced, and the twofold points
    /// // of p2mg on y = 0 are 7/3 away from a point at y = 7/3.
    /// let p2mg = FriezeGroup::P2mg.standard_setting();
    /// let q = Vector::new([Rational::new(1, 10)?, Rational::new(7, 3)?]);
    /// let distances = p2mg.wyckoff_distances(q)?;
    /// // c: the general position, then b: 1/4,y; 3/4,-y, then a: 0,0; 1/2,0.
    /// assert_eq!(distances[1].distance, Rational::new(3, 20)?);
    /// assert_eq!(distances[1].point, Vector::new([Rational::new(1, 4)?, Rational::new(7, 3)?]));
    /// assert_eq!(distances[2].distance, Rational::new(7, 3)?);
    /// assert_eq!(distances[2].point, Vector::new([Rational::ZERO, Rational::ZERO]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::Overflow`] where an exact
    /// distance or point does not fit; [`Error::OutOfRange`] for a distance or a coordinate beyond
    /// the range of `f64`, or a distance that is not zero and rounds to zero.
    pub fn wyckoff_distances<const N: usize, P: super::Point<N> + Measured<N>>(
        self,
        point: P,
    ) -> Result<Vec<WyckoffDistance<N, P, P::Distance>>>
    where
        K::Operation: PointsOf<K, N, TimeReversal = NonMagnetic>,
    {
        crate::error::named("Setting::wyckoff_distances", || {
            point.wyckoff_distances_in(<K::Operation as PointsOf<K, N>>::of(self))
        })
    }

    /// How far a point in floating point lies from every Wyckoff position, measured in the unit of
    /// a lattice basis: the distances of [`wyckoff_distances`](Self::wyckoff_distances) with the
    /// options of [`WyckoffDistanceOptions`].
    ///
    /// With a lattice basis the distance is the Euclidean one in the unit of the basis, to the
    /// point that is nearest there. The cell must have the symmetry of the group, a ⟂ b for a group
    /// with a mirror line along a: for each operation R in Cartesian coordinates the entries of
    /// `|RᵀR − 1|` must be below the tolerance of the options. Without one the distances are those
    /// of [`wyckoff_distances`](Self::wyckoff_distances).
    ///
    /// ```
    /// use symcrys::{Matrix, Vector};
    /// use symcrys::lattices::LatticeBasis;
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::WyckoffDistanceOptions;
    ///
    /// // p2mm with a = 2 and b = 3: the point 0.2,0.5 lies 0.4 from the mirror line 0,y (d) and
    /// // 1.5 from the mirror line x,0 (c).
    /// let p2mm = FriezeGroup::P2mm.standard_setting();
    /// let basis = LatticeBasis::new(Matrix::new([[2.0, 0.0], [0.0, 3.0]]))?;
    /// let options = WyckoffDistanceOptions::default().lattice_basis(basis);
    /// let distances = p2mm.wyckoff_distances_with(Vector::new([0.2, 0.5]), options)?;
    /// let by = |letter| distances.iter().find(|d| d.position.letter() == letter).unwrap();
    /// assert_eq!(by('d').distance, 0.4);
    /// assert_eq!(by('d').point, Vector::new([0.0, 0.5]));
    /// assert_eq!(by('c').distance, 1.5);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::MetricNotKept`] for a basis whose cell does not have the symmetry of the group;
    /// [`Error::InvalidInput`] for a tolerance without a lattice basis; [`Error::NotFinite`] for a
    /// coordinate that is not finite; [`Error::Overflow`] where an image of a lattice vector does
    /// not fit; [`Error::OutOfRange`] for a distance or a coordinate beyond the range of `f64`, or
    /// a distance that is not zero and rounds to zero.
    // The nearest translates are sought in a basis of the lattice reduced exactly (Lenstra, Lenstra
    // and Lovász), and the squared distance is exact; its square root is rounded once. For a frieze
    // group with a reflection or glide reflection the basis has a ⟂ b (ITC Vol. E Table 1.2.1.3,
    // p. 6).
    pub fn wyckoff_distances_with<const N: usize>(
        self,
        point: Vector<f64, N>,
        options: WyckoffDistanceOptions<N>,
    ) -> Result<Vec<WyckoffDistance<N, Vector<f64, N>, f64>>>
    where
        K::Operation: PointsOf<K, N, TimeReversal = NonMagnetic>,
    {
        crate::error::named("Setting::wyckoff_distances_with", || {
            distances_with(<K::Operation as PointsOf<K, N>>::of(self), point, &options)
        })
    }
}

#[cfg(test)]
mod tests;

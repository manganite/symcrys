//! The distance of a point to every Wyckoff position of a plane group (symcrys
//! `docs/conventions.md`, "Plane groups"), with the nearest point of each, decided exactly: per
//! coordinate modulo the lattice, or Euclidean in the metric of a basis, whose square root is taken
//! once at the end.
//!
//! The point set of a position is the union of its coordinates with every centring and lattice
//! translation: a point, a family of parallel lines, or the plane.

use super::AffineWyckoffPosition;
use super::elements::plane::Translations;
use super::orbits::caller::{self, Element, distance, nearest_integers};
use super::residual::{ExactMetric, binary};
use crate::catalogue::{PlaneGroup, Setting};
use crate::error::{Error, Result};
use crate::lattice::{Coordinates, Lattice};
use crate::math::exact::BigFraction;
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use crate::tolerances::{Metric, Tolerance};
use std::cmp::Ordering;

const OPERATION: &str = "Wyckoff distances";

/// The distance of a point to one Wyckoff position of a plane group, with the point of the
/// position nearest to it. `P` is the kind of point, `D` that of the distance.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct WyckoffDistance<P, D> {
    /// The position, as [`wyckoff_positions`](Setting::wyckoff_positions) gives it.
    pub position: &'static AffineWyckoffPosition<2>,
    /// The point of the position nearest to the given one, modulo the lattice, in [0, 1)².
    pub point: P,
    /// The distance of the given point to the position.
    pub distance: D,
}

/// The options of
/// [`wyckoff_distances_with`](Setting::wyckoff_distances_with): the basis whose metric the
/// distances are measured in, and how closely the operations of the group must keep it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[must_use]
pub struct WyckoffDistanceOptions {
    basis: Option<Lattice<2>>,
    tolerance: Tolerance<Metric>,
}

impl WyckoffDistanceOptions {
    /// Euclidean distances in the metric of `basis`, the Cartesian vectors a and b of the cell;
    /// without a basis the distances are measured per lattice coordinate.
    pub fn basis(mut self, basis: Lattice<2>) -> Self {
        self.basis = Some(basis);
        self
    }

    /// How closely the operations of the group must keep the metric of the basis, as
    /// [`residual_operations_of`](super::residual_operations_of) measures it; default
    /// [`EPSILON`](crate::tolerances::EPSILON). Without a basis it is not used.
    pub fn tolerance(mut self, tolerance: Tolerance<Metric>) -> Self {
        self.tolerance = tolerance;
        self
    }
}

/// A distance found exactly: the index of the position, its nearest point in [0, 1)², and the
/// distance per coordinate or the square of the Euclidean one.
pub(crate) struct Exact {
    pub(crate) position: usize,
    pub(crate) point: [BigFraction; 2],
    pub(crate) distance: BigFraction,
}

fn integer(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

fn wide(n: &BigInt) -> BigFraction {
    BigFraction::integer(n)
}

/// What the point set of one coordinate doublet with a centring is: a point, the lines along a
/// primitive direction through a point, or the plane.
enum Set {
    Plane,
    Line {
        direction: [i64; 2],
        through: [BigFraction; 2],
    },
    Point([BigFraction; 2]),
}

/// The greatest common divisor of two integers, not both zero.
fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    i64::try_from(a).expect("a divisor of small coordinates")
}

fn set_of(coordinates: &Coordinates<2>, shift: &Vector<Rational, 2>) -> Set {
    let w = coordinates.linear.rows();
    let through: [BigFraction; 2] = std::array::from_fn(|i| {
        BigFraction::of(coordinates.constant[i]).add(&BigFraction::of(shift[i]))
    });
    let det = w[0][0] * w[1][1] - w[0][1] * w[1][0];
    if det != 0 {
        return Set::Plane;
    }
    let column = (0..2).find(|&j| w[0][j] != 0 || w[1][j] != 0);
    match column {
        None => Set::Point(through),
        Some(j) => {
            let (u, v) = (w[0][j], w[1][j]);
            let g = gcd(u, v);
            Set::Line {
                direction: [u / g, v / g],
                through,
            }
        }
    }
}

/// The points per coordinate of the lines through `through` along a primitive direction nearest
/// to q, as [`onto_lines`](super::orbits::caller::onto_lines) gives them for the normal
/// (−`d_y`, `d_x`).
pub(super) fn onto_lines(
    direction: [i64; 2],
    through: &[BigFraction; 2],
    q: &[BigFraction; 2],
) -> Vec<([BigFraction; 2], BigFraction)> {
    let n = [-direction[1], direction[0]];
    let c = integer(n[0])
        .mul(&through[0])
        .add(&integer(n[1]).mul(&through[1]));
    // A line through an arbitrary point: all its translates by ℤ², step 1.
    caller::onto_lines(n.map(i128::from), &c, 1, q)
}

/// Whether a candidate is nearer than the best so far, or as near with a point least by x, then by
/// y: equally near points are decided by the points alone, not by the order in which they are
/// found.
fn better(
    on: &[BigFraction; 2],
    d: &BigFraction,
    best: Option<&([BigFraction; 2], BigFraction)>,
) -> bool {
    let Some((point, distance)) = best else {
        return true;
    };
    match d.cmp_value(distance) {
        Ordering::Less => true,
        Ordering::Greater => false,
        Ordering::Equal => on[0]
            .cmp_value(&point[0])
            .then_with(|| on[1].cmp_value(&point[1]))
            .is_lt(),
    }
}

/// The shifts of the coordinates: (0, 0) and the centrings.
fn shifts(setting: Setting<PlaneGroup>) -> Vec<Vector<Rational, 2>> {
    let mut out = vec![Vector::zero()];
    out.extend_from_slice(setting.key().centring_translations());
    out
}

/// The distances per coordinate modulo the lattice of a point of [0, 1)², exact: to a point the
/// larger of the two coordinate differences, to a line the distance along both axes at once
/// (|n·q − c − m|/‖n‖₁), as the site symmetry measures them; of equally near points the least.
pub(crate) fn per_coordinate(setting: Setting<PlaneGroup>, q: &[BigFraction; 2]) -> Vec<Exact> {
    let shifts = shifts(setting);
    setting
        .wyckoff_positions()
        .iter()
        .enumerate()
        .map(|(index, position)| {
            let mut best: Option<([BigFraction; 2], BigFraction)> = None;
            for coordinates in position.coordinates() {
                for shift in &shifts {
                    let candidates = match set_of(coordinates, shift) {
                        Set::Plane => vec![(q.clone(), integer(0))],
                        Set::Point(x) => distance(
                            &Element::Point(x.map(|c| c.fract())),
                            q,
                            Translations::Plane,
                        ),
                        Set::Line { direction, through } => onto_lines(direction, &through, q),
                    };
                    for (on, d) in candidates {
                        let on = on.map(|c| c.fract());
                        if better(&on, &d, best.as_ref()) {
                            best = Some((on, d));
                        }
                    }
                }
            }
            let (point, distance) = best.expect("a position has coordinates");
            Exact {
                position: index,
                point: point.map(|c| c.fract()),
                distance,
            }
        })
        .collect()
}

type Metric2 = [[BigFraction; 2]; 2];

/// x·G·y for vectors in lattice coordinates.
fn form(g: &Metric2, x: &[BigFraction; 2], y: &[BigFraction; 2]) -> BigFraction {
    let gy = [
        g[0][0].mul(&y[0]).add(&g[0][1].mul(&y[1])),
        g[1][0].mul(&y[0]).add(&g[1][1].mul(&y[1])),
    ];
    x[0].mul(&gy[0]).add(&x[1].mul(&gy[1]))
}

/// The nearest integer, ⌊x + 1/2⌋.
fn nearest(x: &BigFraction) -> BigInt {
    let half = BigFraction::of(Rational::new(1, 2).expect("1/2"));
    x.add(&half).floor_quotient(1)
}

/// A reduced basis of the lattice in the metric g (Lagrange and Gauss), exactly: the integer
/// columns u₁, u₂ of the reduced basis in lattice coordinates and the metric in it, with
/// |g′₁₂| ≤ g′₁₁/2 and g′₁₁ ≤ g′₂₂. In a reduced basis the lattice vector nearest to a vector lies
/// within ±1 of its rounded coordinates.
pub(super) fn reduced(g: &Metric2) -> ([[BigInt; 2]; 2], Metric2) {
    let one = BigInt::from_i64(1);
    let zero = BigInt::from_i64(0);
    // Columns u_a, u_b as rows of `u`, and the metric of (a, b).
    let mut u = [[one.clone(), zero.clone()], [zero, one]];
    let mut m = g.clone();
    loop {
        if m[0][0].cmp_value(&m[1][1]) == Ordering::Greater {
            u.swap(0, 1);
            m = [
                [m[1][1].clone(), m[1][0].clone()],
                [m[0][1].clone(), m[0][0].clone()],
            ];
        }
        // b − μa with μ the integer nearest to (a·b)/(a·a).
        let mu = nearest(&m[0][1].div(&m[0][0]).expect("a basis vector is not zero"));
        if mu.is_zero() {
            return (u, m);
        }
        let mu_f = wide(&mu);
        let new_bb = m[1][1]
            .sub(&integer(2).mul(&mu_f).mul(&m[0][1]))
            .add(&mu_f.mul(&mu_f).mul(&m[0][0]));
        let new_ab = m[0][1].sub(&mu_f.mul(&m[0][0]));
        u[1] = [
            u[1][0].sub(&mu.mul(&u[0][0])),
            u[1][1].sub(&mu.mul(&u[0][1])),
        ];
        m = [[m[0][0].clone(), new_ab.clone()], [new_ab, new_bb]];
    }
}

/// The lattice translates x + U·k of a point within ±1 of the rounded coordinates of q − x in the
/// reduced basis (the columns of U, its metric m), with their squared distances to q.
fn point_translates(
    x: &[BigFraction; 2],
    q: &[BigFraction; 2],
    u: &[[BigInt; 2]; 2],
    m: &Metric2,
) -> Vec<([BigFraction; 2], BigFraction)> {
    // r = q − x in lattice coordinates, and in the reduced basis r′ = U⁻¹·r, det U = ±1.
    let r = [q[0].sub(&x[0]), q[1].sub(&x[1])];
    let du = wide(&u[0][0].mul(&u[1][1]).sub(&u[1][0].mul(&u[0][1])));
    let r_reduced = [
        wide(&u[1][1])
            .mul(&r[0])
            .sub(&wide(&u[1][0]).mul(&r[1]))
            .div(&du)
            .expect("det U = ±1"),
        wide(&u[0][0])
            .mul(&r[1])
            .sub(&wide(&u[0][1]).mul(&r[0]))
            .div(&du)
            .expect("det U = ±1"),
    ];
    let m0 = r_reduced.clone().map(|c| nearest(&c));
    let mut out = Vec::with_capacity(9);
    for i in -1..=1 {
        for j in -1..=1 {
            let k = [
                m0[0].add(&BigInt::from_i64(i)),
                m0[1].add(&BigInt::from_i64(j)),
            ];
            let rest = [
                r_reduced[0].sub(&wide(&k[0])),
                r_reduced[1].sub(&wide(&k[1])),
            ];
            let on = [
                x[0].add(&wide(&u[0][0].mul(&k[0]).add(&u[1][0].mul(&k[1])))),
                x[1].add(&wide(&u[0][1].mul(&k[0]).add(&u[1][1].mul(&k[1])))),
            ];
            out.push((on, form(m, &rest, &rest)));
        }
    }
    out
}

/// The squared Euclidean distances of a point of [0, 1)² in the metric g, exact: to a point
/// position the nearest of its lattice translates, found within ±1 of the rounded coordinates in a
/// reduced basis; to a line position the nearest line of the family c + k·w + ℝv (w with
/// det[v w] = 1), whose distance is |n·r|/√(n·G⁻¹·n) for its normal n.
pub(crate) fn euclidean(
    setting: Setting<PlaneGroup>,
    q: &[BigFraction; 2],
    g: &Metric2,
) -> Vec<Exact> {
    let shifts = shifts(setting);
    // G⁻¹ = adj(G)/det(G).
    let det = g[0][0].mul(&g[1][1]).sub(&g[0][1].mul(&g[1][0]));
    let inverse: Metric2 = [
        [
            g[1][1].div(&det).expect("a metric is not singular"),
            integer(0)
                .sub(&g[0][1])
                .div(&det)
                .expect("a metric is not singular"),
        ],
        [
            integer(0)
                .sub(&g[1][0])
                .div(&det)
                .expect("a metric is not singular"),
            g[0][0].div(&det).expect("a metric is not singular"),
        ],
    ];
    let mut reduction: Option<([[BigInt; 2]; 2], Metric2)> = None;
    setting
        .wyckoff_positions()
        .iter()
        .enumerate()
        .map(|(index, position)| {
            let mut best: Option<([BigFraction; 2], BigFraction)> = None;
            let mut consider = |on: [BigFraction; 2], d: BigFraction| {
                let on = on.map(|c| c.fract());
                if better(&on, &d, best.as_ref()) {
                    best = Some((on, d));
                }
            };
            for coordinates in position.coordinates() {
                for shift in &shifts {
                    match set_of(coordinates, shift) {
                        Set::Plane => consider(q.clone(), integer(0)),
                        Set::Line { direction, through } => {
                            // n·x = n·through + k; the k nearest to n·(q − through).
                            let n = [integer(-direction[1]), integer(direction[0])];
                            let r = [q[0].sub(&through[0]), q[1].sub(&through[1])];
                            let offset = n[0].mul(&r[0]).add(&n[1].mul(&r[1]));
                            // n·G⁻¹·n and the foot q − s·G⁻¹n/(n·G⁻¹·n), for the nearest k, both
                            // where two are equally near.
                            let gn = [
                                inverse[0][0].mul(&n[0]).add(&inverse[0][1].mul(&n[1])),
                                inverse[1][0].mul(&n[0]).add(&inverse[1][1].mul(&n[1])),
                            ];
                            let norm = n[0].mul(&gn[0]).add(&n[1].mul(&gn[1]));
                            for k in nearest_integers(&offset) {
                                let s = offset.sub(&wide(&k));
                                let t = s.div(&norm).expect("a normal is not zero");
                                let on = [q[0].sub(&t.mul(&gn[0])), q[1].sub(&t.mul(&gn[1]))];
                                consider(on, s.mul(&s).div(&norm).expect("a normal is not zero"));
                            }
                        }
                        Set::Point(x) => {
                            let (u, m) = reduction.get_or_insert_with(|| reduced(g));
                            for (on, d) in point_translates(&x, q, u, m) {
                                consider(on, d);
                            }
                        }
                    }
                }
            }
            let (point, distance) = best.expect("a position has coordinates");
            Exact {
                position: index,
                point: point.map(|c| c.fract()),
                distance,
            }
        })
        .collect()
}

/// The metric `G = BᵀB` of a basis, exact for the numbers given.
pub(super) fn metric(lattice: &Lattice<2>) -> (Metric2, i32) {
    // B = B̂·2^e with B̂ an integer matrix (each entry of an f64 is an integer times a power of 2),
    // so that the metric Ĝ = B̂ᵀB̂ and every step of the reduction are integers.
    let parts = lattice.basis().rows().map(|row| row.map(binary));
    let e = parts
        .iter()
        .flatten()
        .filter(|(m, _)| *m != 0)
        .map(|&(_, e)| e)
        .min()
        .expect("a basis is not zero");
    let b = parts.map(|row| {
        row.map(|(m, ex)| {
            if m == 0 {
                return BigFraction::integer(&BigInt::from_i64(0));
            }
            let shift = u32::try_from(ex - e).expect("the least exponent of a non-zero entry");
            BigFraction::integer(&BigInt::from_i64(m).shl(shift))
        })
    });
    let g = std::array::from_fn(|i| {
        std::array::from_fn(|j| b[0][i].mul(&b[0][j]).add(&b[1][i].mul(&b[1][j])))
    });
    (g, 2 * e)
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

/// A point in floating point as the binary fractions of its coordinates, modulo the lattice.
pub(crate) fn exact_point(p: &Vector<f64, 2>) -> Result<[BigFraction; 2]> {
    if !p.components().iter().all(|x| x.is_finite()) {
        return Err(Error::NotFinite {
            operation: OPERATION,
        });
    }
    Ok(p.components().map(|x| BigFraction::from_f64(x).fract()))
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

/// The point in [0, 1)² as `f64`, a value just below 1 rounded to 0.
fn point_f64(x: &[BigFraction; 2]) -> Vector<f64, 2> {
    Vector::new(x.clone().map(|c| {
        let v = c.to_f64();
        if v >= 1.0 { 0.0 } else { v }
    }))
}

pub(crate) fn per_coordinate_f64(
    setting: Setting<PlaneGroup>,
    q: &[BigFraction; 2],
) -> Result<Vec<WyckoffDistance<Vector<f64, 2>, f64>>> {
    let positions = setting.wyckoff_positions();
    per_coordinate(setting, q)
        .into_iter()
        .map(|e| {
            Ok(WyckoffDistance {
                position: &positions[e.position],
                point: point_f64(&e.point),
                distance: finite(e.distance.to_f64(), e.distance.is_zero())?,
            })
        })
        .collect()
}

pub(crate) fn per_coordinate_exact(
    setting: Setting<PlaneGroup>,
    q: &Vector<Rational, 2>,
) -> Result<Vec<WyckoffDistance<Vector<Rational, 2>, Rational>>> {
    let positions = setting.wyckoff_positions();
    let q = q.fract().components().map(BigFraction::of);
    per_coordinate(setting, &q)
        .into_iter()
        .map(|e| {
            Ok(WyckoffDistance {
                position: &positions[e.position],
                point: Vector::new([
                    e.point[0].to_rational(OPERATION)?,
                    e.point[1].to_rational(OPERATION)?,
                ]),
                distance: e.distance.to_rational(OPERATION)?,
            })
        })
        .collect()
}

impl Setting<PlaneGroup> {
    /// The distance of a point to every Wyckoff position, in the order of
    /// [`wyckoff_positions`](Self::wyckoff_positions), each with the nearest point of the
    /// position, measured per coordinate modulo the lattice as the site symmetry measures it: to a
    /// point the larger of the two coordinate differences, to a line the amount by which both
    /// coordinates move at once onto it (along an axis, the one that moves). The point set of a
    /// position is the union of its coordinates with every centring and lattice translation.
    /// Decided exactly; an exact point ([`Vector<Rational, 2>`]) gives exact distances and nearest
    /// points, a point in floating point their nearest doubles.
    ///
    /// ```
    /// use symcrys_next::{Rational, Vector, plane::PlaneGroup};
    ///
    /// let pm = PlaneGroup::Pm.default_setting();
    /// let q = Vector::new([Rational::new(1, 10)?, Rational::new(1, 3)?]);
    /// let distances = pm.wyckoff_distances(q)?;
    /// // c: the general position, then b: 1/2,y, then a: 0,y.
    /// let to_a = &distances[2];
    /// assert_eq!(to_a.position.letter(), 'a');
    /// assert_eq!(to_a.distance, Rational::new(1, 10)?);
    /// assert_eq!(to_a.point, Vector::new([Rational::ZERO, Rational::new(1, 3)?]));
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate in floating point that is not finite;
    /// [`Error::Overflow`] where an exact distance or point does not fit;
    /// [`Error::OutOfRange`] where a distance in floating point is not zero and rounds to zero
    /// (a point within the subnormal range of a line). A coordinate of a nearest point, below 1,
    /// is rounded to the nearest double, which below the subnormal range is 0.
    pub fn wyckoff_distances<P: super::Point<2>>(
        self,
        point: P,
    ) -> Result<Vec<WyckoffDistance<P, P::Distance>>> {
        point.wyckoff_distances_in(self)
    }

    /// The distance of a point to every Wyckoff position, as
    /// [`wyckoff_distances`](Self::wyckoff_distances) gives them, in floating point: with a basis
    /// ([`WyckoffDistanceOptions::basis`]) Euclidean in its metric, the nearest point the
    /// Euclidean nearest one, without one per coordinate. Decided exactly for the numbers of the
    /// point and the basis: the lattice translate of a point position nearest to the point is
    /// sought in a basis reduced exactly (Lagrange and Gauss), the nearest line of a line
    /// position by its normal, and the squared distance is exact; its square root is rounded once.
    /// The basis may have edges of any length and any obliquity that [`Lattice::new`] takes; it
    /// must keep the metric under every operation of the group within the tolerance, as
    /// [`residual_operations_of`](super::residual_operations_of) decides it, which for a group
    /// other than `p1` and `p2` takes only a basis of its conventional cell.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::MetricNotKept`] for a
    /// basis whose metric an operation of the group does not keep within the tolerance (it
    /// contradicts the cell restrictions of the group); [`Error::OutOfRange`] for a distance
    /// beyond the range of `f64`, or one that is not zero and rounds to zero.
    pub fn wyckoff_distances_with(
        self,
        point: Vector<f64, 2>,
        options: &WyckoffDistanceOptions,
    ) -> Result<Vec<WyckoffDistance<Vector<f64, 2>, f64>>> {
        let q = exact_point(&point)?;
        let Some(lattice) = options.basis else {
            return per_coordinate_f64(self, &q);
        };
        let exact = ExactMetric::new(&lattice);
        for (index, op) in self.operations().iter().enumerate() {
            if !exact.keeps_within(op.linear_part(), options.tolerance) {
                return Err(Error::MetricNotKept {
                    index,
                    deviation: exact.deviation(op.linear_part()),
                });
            }
        }
        // The squared distances in the metric Ĝ of the integer basis, times 2^(2e).
        let (g, e) = metric(&lattice);
        let positions = self.wyckoff_positions();
        euclidean(self, &q, &g)
            .into_iter()
            .map(|d| {
                let squared = times_power_of_two(&d.distance, e);
                Ok(WyckoffDistance {
                    position: &positions[d.position],
                    point: point_f64(&d.point),
                    distance: finite(squared.sqrt_to_f64(), squared.is_zero())?,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;

//! The site symmetry and the orbit of a Cartesian direction under a caller's group made exact
//! (`docs/conventions.md`, "Site symmetry and Wyckoff positions of the point groups"): the
//! candidates are the fixed spaces of the operations, the whole space, a mirror plane, a rotation
//! axis; of those nearer to the unit vector than the tolerance the most special wins, of equal ones
//! the nearest.

use std::convert::Infallible;

use super::group::CartesianGroup;
use super::operation::{IDENTITY, Rows, distance, mul, transpose};
use crate::error::{Error, Result};
use crate::group::action;
use crate::math::Vector;
use crate::op::{TimeReversal, time_reversal_product};
use crate::tolerances::{
    Directions, EXACT_PRODUCT_MATCH, FIXED_SPACE_MATCH, JACOBI_SETTLED, JACOBI_SWEEPS, Tolerance,
};

/// The site symmetry of a Cartesian direction in a caller's group or in a setting of the
/// catalogue ([`Setting::site_symmetry_with`](crate::Setting::site_symmetry_with)).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct CartesianSiteSymmetry {
    /// The 0-based indices of the elements in
    /// [`exact_operations`](CartesianGroup::exact_operations) that fix the direction, ascending;
    /// for a setting the indices of its [`operations`](crate::Setting::operations).
    pub operations: Vec<usize>,
    /// The unit vector of the direction set onto the symmetry element it lies on.
    pub direction: Vector<f64, 3>,
    /// The order of the group divided by the order of the site symmetry.
    pub multiplicity: usize,
    /// Whether every operation of the site symmetry is the identity, with or without time
    /// reversal.
    pub general: bool,
}

/// One direction of the orbit of a Cartesian direction, with the elements that lead there.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct CartesianOrbitEntry {
    /// The image of the direction set onto its element, a unit vector.
    pub image: Vector<f64, 3>,
    /// The 0-based indices of the elements in
    /// [`exact_operations`](CartesianGroup::exact_operations) that map the direction onto it,
    /// ascending; for a setting the indices of its [`operations`](crate::Setting::operations).
    pub operations: Vec<usize>,
}

/// The largest singular value of a matrix, ‖M‖₂: the square root of the largest eigenvalue of `MᵀM`,
/// by Jacobi rotations.
pub(crate) fn operator_norm(m: &Rows) -> f64 {
    let mut a = mul(&transpose(m), m);
    for _ in 0..JACOBI_SWEEPS {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off == 0.0 || off <= JACOBI_SETTLED * (a[0][0].abs() + a[1][1].abs() + a[2][2].abs()) {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let sign = if theta < 0.0 { -1.0 } else { 1.0 };
            let t = sign / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for row in &mut a {
                let (akp, akq) = (row[p], row[q]);
                row[p] = c * akp - s * akq;
                row[q] = s * akp + c * akq;
            }
            for k in 0..3 {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c * apk - s * aqk;
                a[q][k] = s * apk + c * aqk;
            }
        }
    }
    a[0][0].max(a[1][1]).max(a[2][2]).max(0.0).sqrt()
}

/// The projector onto the fixed space of an element of a group of `order` elements: the mean of its
/// powers, zero for the inversion and the rotoinversions.
fn projector(w: &Rows, order: usize) -> Rows {
    let mut powers = vec![IDENTITY];
    let mut p = *w;
    while distance(&p, &IDENTITY) >= FIXED_SPACE_MATCH {
        powers.push(p);
        assert!(
            powers.len() <= order,
            "an element of a group has an order dividing it"
        );
        p = mul(&p, w);
    }
    #[allow(clippy::cast_precision_loss)]
    let weight = 1.0 / powers.len() as f64;
    std::array::from_fn(|i| {
        std::array::from_fn(|j| powers.iter().map(|m| m[i][j]).sum::<f64>() * weight)
    })
}

fn apply(m: &Rows, v: &[f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

/// The unit vector of a direction of a caller.
fn unit_direction(direction: &Vector<f64, 3>) -> Result<[f64; 3]> {
    let operation = "Cartesian direction";
    if !direction.is_finite() {
        return Err(Error::NotFinite { operation });
    }
    if direction.components().iter().all(|&x| x == 0.0) {
        return Err(Error::ZeroVector { operation });
    }
    Ok(*direction.normalize()?.components())
}

impl<T: TimeReversal> CartesianGroup<T> {
    /// The symmetry elements: the whole space and the fixed space of each element, once each, with
    /// the elements that fix them pointwise.
    fn symmetry_elements(&self) -> Vec<(Rows, Vec<usize>)> {
        let ops = self.exact_operations();
        let mut projectors = vec![IDENTITY];
        for op in ops {
            let p = projector(op.matrix().rows(), ops.len());
            if p.iter().flatten().all(|x| x.abs() < FIXED_SPACE_MATCH) {
                continue;
            }
            if !projectors
                .iter()
                .any(|q| distance(&p, q) < FIXED_SPACE_MATCH)
            {
                projectors.push(p);
            }
        }
        projectors
            .into_iter()
            .map(|p| {
                let Ok(fixing) = action::stabiliser(ops, |op| {
                    Ok::<_, Infallible>(
                        distance(&mul(op.matrix().rows(), &p), &p) < FIXED_SPACE_MATCH,
                    )
                });
                (p, fixing)
            })
            .collect()
    }

    /// Refuses a tolerance below the deviation of the caller's operations from the group made
    /// exact.
    fn check_direction_tolerance(&self, tolerance: Tolerance<Directions>) -> Result<()> {
        let deviation = self.operator_deviation();
        if tolerance.value() < deviation {
            return Err(Error::ToleranceBelowDeviation {
                tolerance: tolerance.value(),
                deviation,
            });
        }
        Ok(())
    }

    /// The site symmetry of a Cartesian direction (any non-zero vector, a face normal): of the
    /// symmetry elements of the group made exact (the whole space, a mirror plane, a rotation axis)
    /// whose distance ‖v − Pv‖ to the unit vector v is below the tolerance, the one fixed by the
    /// most elements, of equal ones the nearest; the direction set onto it. The rule applies to the
    /// direction given: the direction set onto its element can lie within the tolerance of a more
    /// special one, so its site symmetry is not to be taken again at the tolerance. Time reversal
    /// does not move a direction. An element perpendicular to the direction is no candidate, also
    /// at a tolerance near 1. At a tolerance below the rounding of the projectors (about 10⁻¹⁶),
    /// an exact direction such as (1/2, √3/2, 0) can miss its element.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] and [`Error::NotFinite`] for such a direction;
    /// [`Error::ToleranceBelowDeviation`] for a tolerance below the deviation of the caller's
    /// operations from the group made exact.
    pub fn site_symmetry(
        &self,
        direction: &Vector<f64, 3>,
        tolerance: Tolerance<Directions>,
    ) -> Result<CartesianSiteSymmetry> {
        let v = unit_direction(direction)?;
        self.check_direction_tolerance(tolerance)?;
        Ok(self.site_of_unit(&v, tolerance))
    }

    fn site_of_unit(
        &self,
        v: &[f64; 3],
        tolerance: Tolerance<Directions>,
    ) -> CartesianSiteSymmetry {
        let mut best: Option<(Vec<usize>, f64, [f64; 3])> = None;
        for (p, fixing) in self.symmetry_elements() {
            let projected = apply(&p, v);
            // An element perpendicular to v holds no direction near it.
            if projected.iter().all(|&x| x == 0.0) {
                continue;
            }
            // The scaled norm of the difference: squares of distances such as 10⁻²⁰⁰ would
            // underflow to zero and set the direction onto an element it is far from.
            let d = Vector::<f64, 3>::new(std::array::from_fn(|i| v[i] - projected[i]))
                .norm()
                .expect("the difference of two directions of length at most 1 has a finite norm");
            if d >= tolerance.value() {
                continue;
            }
            let better = best.as_ref().is_none_or(|(indices, distance, _)| {
                fixing.len() > indices.len() || (fixing.len() == indices.len() && d < *distance)
            });
            if better {
                best = Some((fixing, d, projected));
            }
        }
        let (operations, _, projected) = best.expect("the whole space is at distance 0");
        let ops = self.exact_operations();
        let direction = Vector::new(projected)
            .normalize()
            .expect("a direction set onto its element is not zero");
        CartesianSiteSymmetry {
            multiplicity: ops.len() / operations.len().max(1),
            general: operations
                .iter()
                .all(|&i| distance(ops[i].matrix().rows(), &IDENTITY) < FIXED_SPACE_MATCH),
            operations,
            direction,
        }
    }

    /// The orbit of a Cartesian direction: one image per left coset g·H of its site symmetry H
    /// ([`site_symmetry`](Self::site_symmetry) with the same tolerance), in the order in which the
    /// elements reach them, each the direction set onto the element of H and turned by g, with the
    /// elements of the coset. Images merged by a distance would not be transitive at the tolerance.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Panics
    ///
    /// Where a product of the group made exact is not in it, a fault of the crate: the group is
    /// checked closed to 10⁻⁹ when it is made.
    pub fn orbit(
        &self,
        direction: &Vector<f64, 3>,
        tolerance: Tolerance<Directions>,
    ) -> Result<Vec<CartesianOrbitEntry>> {
        let v = unit_direction(direction)?;
        self.check_direction_tolerance(tolerance)?;
        let site = self.site_of_unit(&v, tolerance);
        let ops = self.exact_operations();
        let product = |a: usize, b: usize| {
            let m = mul(ops[a].matrix().rows(), ops[b].matrix().rows());
            let t = time_reversal_product(ops[a].time_reversal(), ops[b].time_reversal());
            (0..ops.len())
                .find(|&k| {
                    ops[k].time_reversal() == t
                        && distance(ops[k].matrix().rows(), &m) < EXACT_PRODUCT_MATCH
                })
                .expect("the group made exact is closed under products")
        };
        let Ok(cosets) = action::cosets(ops.len(), &site.operations, |a, b| {
            Ok::<_, Infallible>(product(a, b))
        });
        Ok(cosets
            .into_iter()
            .map(|(representative, coset)| {
                let image = apply(
                    ops[representative].matrix().rows(),
                    site.direction.components(),
                );
                CartesianOrbitEntry {
                    image: Vector::new(image)
                        .normalize()
                        .expect("the image of a unit vector is not zero"),
                    operations: coset,
                }
            })
            .collect())
    }
}

//! The site symmetry and the orbit of a Cartesian direction under a caller's group made exact
//! (`docs/conventions.md`, "Site symmetry of Cartesian directions"): the
//! candidates are the fixed spaces of the operations, the whole space, a mirror plane, a rotation
//! axis; of those nearer to the unit vector than the tolerance the most special wins, of equal ones
//! the nearest.

use std::convert::Infallible;

use super::group::CartesianGroup;
use super::operation::projector;
use crate::error::{Error, Result};
use crate::group::action;
use crate::math::{Matrix, Vector};
use crate::op::{TimeReversal, time_reversal_product};
use crate::tolerances::{Directions, EXACT_PRODUCT_MATCH, FIXED_SPACE_MATCH, Tolerance};

/// The site symmetry of a Cartesian direction in a caller's group or in the Cartesian group of a
/// setting of the catalogue ([`Setting::cartesian_group`](crate::Setting::cartesian_group)).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct CartesianSiteSymmetry<const N: usize> {
    /// The 0-based indices of the elements in
    /// [`exact_operations`](CartesianGroup::exact_operations) that fix the direction, ascending;
    /// for a setting the indices of its [`operations`](crate::Setting::operations).
    pub operations: Vec<usize>,
    /// The unit vector of the direction set onto the symmetry element it lies on.
    pub direction: Vector<f64, N>,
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
pub struct CartesianOrbitEntry<const N: usize> {
    /// The image of the direction set onto its element, a unit vector.
    pub image: Vector<f64, N>,
    /// The 0-based indices of the elements in
    /// [`exact_operations`](CartesianGroup::exact_operations) that map the direction onto it,
    /// ascending; for a setting the indices of its [`operations`](crate::Setting::operations).
    pub operations: Vec<usize>,
}

/// The order of an element of a group of `order` elements: the least k with wᵏ = 1.
fn element_order<const N: usize>(w: &Matrix<f64, N>, order: usize) -> usize {
    let identity = Matrix::identity();
    let mut k = 1;
    let mut p = *w;
    while p.max_deviation(&identity) >= FIXED_SPACE_MATCH {
        k += 1;
        assert!(k <= order, "an element of a group has an order dividing it");
        p = p.rounded_mul(w);
    }
    k
}

/// The unit vector of a direction of a caller.
fn unit_direction<const N: usize>(direction: &Vector<f64, N>) -> Result<Vector<f64, N>> {
    let operation = "Cartesian direction";
    if !direction.is_finite() {
        return Err(Error::NotFinite { operation });
    }
    if direction.is_zero() {
        return Err(Error::ZeroVector { operation });
    }
    direction.normalize()
}

impl<const N: usize, T: TimeReversal> CartesianGroup<N, T> {
    /// The symmetry elements: the whole space and the fixed space of each element, once each, with
    /// the elements that fix them pointwise.
    fn symmetry_elements(&self) -> Vec<(Matrix<f64, N>, Vec<usize>)> {
        let ops = self.exact_operations();
        let mut projectors = vec![Matrix::identity()];
        for op in ops {
            let p = projector(op.matrix(), element_order(op.matrix(), ops.len()));
            if p.rows()
                .iter()
                .flatten()
                .all(|x| x.abs() < FIXED_SPACE_MATCH)
            {
                continue;
            }
            if !projectors
                .iter()
                .any(|q| p.max_deviation(q) < FIXED_SPACE_MATCH)
            {
                projectors.push(p);
            }
        }
        projectors
            .into_iter()
            .map(|p| {
                let Ok(fixing) = action::stabiliser(ops, |op| {
                    Ok::<_, Infallible>(
                        op.matrix().rounded_mul(&p).max_deviation(&p) < FIXED_SPACE_MATCH,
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

    /// The site symmetry of a Cartesian direction within [`EPSILON`](crate::tolerances::EPSILON), as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with).
    pub fn site_symmetry(&self, direction: &Vector<f64, N>) -> Result<CartesianSiteSymmetry<N>> {
        self.site_symmetry_with(direction, Tolerance::default())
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
    pub fn site_symmetry_with(
        &self,
        direction: &Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<CartesianSiteSymmetry<N>> {
        let v = unit_direction(direction)?;
        self.check_direction_tolerance(tolerance)?;
        Ok(self.site_of_unit(&v, tolerance))
    }

    fn site_of_unit(
        &self,
        v: &Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> CartesianSiteSymmetry<N> {
        let mut best: Option<(Vec<usize>, f64, Vector<f64, N>)> = None;
        for (p, fixing) in self.symmetry_elements() {
            let projected = p.rounded_apply(v);
            // An element perpendicular to v holds no direction near it.
            if projected.is_zero() {
                continue;
            }
            // The scaled norm of the difference: squares of distances such as 10⁻²⁰⁰ would
            // underflow to zero and set the direction onto an element it is far from.
            let d = v
                .checked_sub(&projected)
                .and_then(|d| d.norm())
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
        let direction = projected
            .normalize()
            .expect("a direction set onto its element is not zero");
        let identity = Matrix::identity();
        CartesianSiteSymmetry {
            multiplicity: ops.len() / operations.len().max(1),
            general: operations
                .iter()
                .all(|&i| ops[i].matrix().max_deviation(&identity) < FIXED_SPACE_MATCH),
            operations,
            direction,
        }
    }

    /// The orbit of a Cartesian direction within [`EPSILON`](crate::tolerances::EPSILON), as
    /// [`orbit_with`](Self::orbit_with) forms it.
    ///
    /// # Errors
    ///
    /// As [`orbit_with`](Self::orbit_with).
    pub fn orbit(&self, direction: &Vector<f64, N>) -> Result<Vec<CartesianOrbitEntry<N>>> {
        self.orbit_with(direction, Tolerance::default())
    }

    /// The orbit of a Cartesian direction: one image per left coset g·H of its site symmetry H
    /// ([`site_symmetry`](Self::site_symmetry) with the same tolerance), in the order in which the
    /// elements reach them, each the direction set onto the element of H and turned by g, with the
    /// elements of the coset. Images merged by a distance would not be transitive at the tolerance.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with).
    ///
    /// # Panics
    ///
    /// Where a product of the group made exact is not in it, a fault of the crate: the group is
    /// checked closed to 10⁻⁹ when it is made.
    pub fn orbit_with(
        &self,
        direction: &Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<Vec<CartesianOrbitEntry<N>>> {
        let v = unit_direction(direction)?;
        self.check_direction_tolerance(tolerance)?;
        let site = self.site_of_unit(&v, tolerance);
        let ops = self.exact_operations();
        let product = |a: usize, b: usize| {
            let m = ops[a].matrix().rounded_mul(ops[b].matrix());
            let t = time_reversal_product(ops[a].time_reversal(), ops[b].time_reversal());
            (0..ops.len())
                .find(|&k| {
                    ops[k].time_reversal() == t
                        && ops[k].matrix().max_deviation(&m) < EXACT_PRODUCT_MATCH
                })
                .expect("the group made exact is closed under products")
        };
        let Ok(cosets) = action::cosets(ops.len(), &site.operations, |a, b| {
            Ok::<_, Infallible>(product(a, b))
        });
        Ok(cosets
            .into_iter()
            .map(|(representative, coset)| {
                let image = ops[representative].matrix().rounded_apply(&site.direction);
                CartesianOrbitEntry {
                    image: image
                        .normalize()
                        .expect("the image of a unit vector is not zero"),
                    operations: coset,
                }
            })
            .collect())
    }
}

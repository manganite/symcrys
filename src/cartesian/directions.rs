//! The site symmetry and the orbit of a Cartesian direction under a caller's group made exact
//! (`docs/conventions.md`, "Site symmetry of Cartesian directions"): the
//! candidates are the fixed spaces of the operations, the whole space, a mirror plane, a rotation
//! axis; of those nearer to the unit vector than the tolerance the most special wins, of equal ones
//! the nearest.

use std::convert::Infallible;

use super::group::CartesianGroup;
use super::group::CartesianIdentified;
use super::operation::{CartesianOp, order_of, projector};
use super::sites::family::CartesianFrame;
use crate::analysis::{OrbitEntry, SiteSymmetry};
use crate::catalogue::point_group::family::PointGroups;
use crate::error::{Error, Result};
use crate::group::action;
use crate::math::{Matrix, Vector};
use crate::op::{TimeReversal, time_reversal_product};
use crate::tolerances::{Directions, EXACT_GROUP_MATCH, Tolerance};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "question of Cartesian directions";

/// The unit vector of a direction of a caller.
fn unit_direction<const N: usize>(direction: Vector<f64, N>) -> Result<Vector<f64, N>> {
    let operation = "Cartesian direction";
    if !direction.is_finite() {
        return Err(Error::NotFinite { operation });
    }
    if direction.is_zero() {
        return Err(Error::ZeroVector { operation });
    }
    direction.normalised()
}

impl<const N: usize, T: TimeReversal> CartesianGroup<N, T> {
    /// The symmetry elements: the whole space and the fixed space of each element, once each, with
    /// the elements that fix them pointwise.
    fn symmetry_elements(&self) -> Vec<(Matrix<f64, N>, Vec<usize>)> {
        let ops = self.exact_operations();
        let mut projectors = vec![Matrix::identity()];
        for op in ops {
            let order = order_of(op.matrix(), ops.len())
                .expect("an element of a group has an order dividing that of the group");
            let p = projector(op.matrix(), order);
            if p.rows()
                .iter()
                .flatten()
                .all(|x| x.abs() < EXACT_GROUP_MATCH)
            {
                continue;
            }
            if !projectors
                .iter()
                .any(|q| p.max_deviation(q) < EXACT_GROUP_MATCH)
            {
                projectors.push(p);
            }
        }
        projectors
            .into_iter()
            .map(|p| {
                let Ok(fixing) = action::stabiliser(ops, |op| {
                    Ok::<_, Infallible>(
                        op.matrix().rounded_mul(&p).max_deviation(&p) < EXACT_GROUP_MATCH,
                    )
                });
                (p, fixing)
            })
            .collect()
    }

    /// Refuses a tolerance below the deviation of the caller's operations from the group made
    /// exact.
    fn check_direction_tolerance(&self, tolerance: Tolerance<Directions>) -> Result<()> {
        let operator_deviation = self.operator_deviation();
        if tolerance.value() < operator_deviation {
            return Err(Error::ToleranceBelowDeviation {
                operation: OPERATION,
                tolerance: tolerance.value(),
                operator_deviation,
            });
        }
        Ok(())
    }

    /// The site symmetry of a Cartesian direction within [`EPSILON`](crate::EPSILON), as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with).
    pub fn site_symmetry(
        &self,
        direction: Vector<f64, N>,
    ) -> Result<SiteSymmetry<Vector<f64, N>, CartesianOp<N, T>>> {
        crate::error::named("CartesianGroup::site_symmetry", || {
            self.site_symmetry_with(direction, Tolerance::default())
        })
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
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<SiteSymmetry<Vector<f64, N>, CartesianOp<N, T>>> {
        crate::error::named("CartesianGroup::site_symmetry_with", || {
            let v = unit_direction(direction)?;
            self.check_direction_tolerance(tolerance)?;
            Ok(self.site_of_unit(&v, tolerance))
        })
    }

    fn site_of_unit(
        &self,
        v: &Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> SiteSymmetry<Vector<f64, N>, CartesianOp<N, T>> {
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
            .normalised()
            .expect("a direction set onto its element is not zero");
        let identity = Matrix::identity();
        let is_general = operations
            .iter()
            .all(|&i| ops[i].matrix().max_deviation(&identity) < EXACT_GROUP_MATCH);
        SiteSymmetry::linear(direction, ops, operations, is_general)
    }

    /// The orbit of a Cartesian direction within [`EPSILON`](crate::EPSILON), as
    /// [`orbit_with`](Self::orbit_with) forms it.
    ///
    /// # Errors
    ///
    /// As [`orbit_with`](Self::orbit_with).
    pub fn orbit(&self, direction: Vector<f64, N>) -> Result<Vec<OrbitEntry<Vector<f64, N>>>> {
        crate::error::named("CartesianGroup::orbit", || {
            self.orbit_with(direction, Tolerance::default())
        })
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
        direction: Vector<f64, N>,
        tolerance: Tolerance<Directions>,
    ) -> Result<Vec<OrbitEntry<Vector<f64, N>>>> {
        crate::error::named("CartesianGroup::orbit_with", || {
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
                            && ops[k].matrix().max_deviation(&m) < EXACT_GROUP_MATCH
                    })
                    .expect("the group made exact is closed under products")
            };
            let Ok(cosets) = action::cosets(ops.len(), &site.operations, |a, b| {
                Ok::<_, Infallible>(product(a, b))
            });
            Ok(cosets
                .into_iter()
                .map(|(representative, coset)| {
                    let image = ops[representative].matrix().rounded_apply(&site.site);
                    OrbitEntry {
                        image: image
                            .normalised()
                            .expect("the image of a unit vector is not zero"),
                        operations: coset,
                    }
                })
                .collect())
        })
    }
}

impl<const N: usize, T: PointGroups<N>> SiteSymmetry<Vector<f64, N>, CartesianOp<N, T>>
where
    T::Key: CartesianFrame<N, T>,
{
    /// The point group of the site-symmetry group of a Cartesian direction: its operations, elements
    /// of a group made exact, as their [`CartesianGroup`] identifies them
    /// ([`CartesianGroup::point_group`]), each with its time reversal, so that a magnetic group gives
    /// a magnetic point group; none for a group that is not crystallographic (a fivefold rotation).
    /// The orientation turns the standard setting onto the operations in the caller's frame.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::Vector;
    ///
    /// // The Cartesian group of m-3m: the direction (1, 1, 1) has the site symmetry 3m.
    /// let group = CrystalClass::MBar3M.standard_setting().cartesian_group();
    /// let site = group.site_symmetry(Vector::new([1.0, 1.0, 1.0]))?;
    /// let found = site.point_group()?.expect("a crystallographic group");
    /// assert_eq!(found.key(), CrystalClass::_3M);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A site symmetry the crate made always has a group; of one made otherwise (its fields are
    /// public) the group its operations generate is taken, as [`CartesianGroup::new`] takes them,
    /// and refused where it refuses them.
    pub fn point_group(&self) -> Result<Option<CartesianIdentified<T::Key, N>>> {
        crate::error::named("SiteSymmetry::point_group", || {
            Ok(CartesianGroup::new(&self.group)?.point_group())
        })
    }
}

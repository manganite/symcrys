//! A property tensor with its components: checked once, turned into another frame.

use super::form::{component_count, signed_orbit};
use super::spec::{IntrinsicSymmetry, TensorKind, TensorSpec};
use crate::cartesian::OrthogonalMatrix;
use crate::error::{Error, Result};
use crate::math::transform_tensor;
use crate::tolerances::Tolerance;

/// A property tensor in N dimensions: a specification and its Nⁿ Cartesian components, flat with
/// the first index the slowest, in base N (`t_ijk` at `9i + 3j + k` in three dimensions, 0-based),
/// as [`TensorForm::basis`](super::TensorForm::basis) gives a basis tensor. The components are
/// finite. The intrinsic symmetry of the specification is checked by [`new`](Self::new) only,
/// within the tolerance given there; a rotated tensor has the symmetry of the tensor it was rotated
/// from, up to rounding and to the change of the largest component under rotation, and a tensor
/// read with the feature `serde` is read by its form and may lack it. Time parity plays no part in
/// a value.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Tensor<const N: usize> {
    spec: TensorSpec,
    components: Box<[f64]>,
}

pub(crate) fn check_intrinsic_symmetry<const N: usize>(
    spec: TensorSpec,
    components: &[f64],
    tolerance: Tolerance<IntrinsicSymmetry>,
) -> Result<()> {
    let rank = spec.rank().number();
    let scale = components.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    if scale == 0.0 {
        return Ok(());
    }
    let perms = spec.intrinsic().permutations(spec.rank());
    for (component, &x) in components.iter().enumerate() {
        for (partner, sign) in signed_orbit::<N>(component, rank, &perms)
            .into_iter()
            .skip(1)
        {
            // Relative to the largest component first, so that no difference overflows.
            let deviation = (x / scale - sign * (components[partner] / scale)).abs();
            if deviation != 0.0 && deviation >= tolerance.value() {
                return Err(Error::NotIntrinsicallySymmetric {
                    component,
                    partner,
                    deviation,
                });
            }
        }
    }
    Ok(())
}

impl<const N: usize> Tensor<N> {
    /// The tensor of the components, checked as [`new_with`](Self::new_with) checks it within
    /// [`EPSILON`](crate::EPSILON).
    ///
    /// # Errors
    ///
    /// As [`new_with`](Self::new_with).
    pub fn new(spec: TensorSpec, components: impl Into<Box<[f64]>>) -> Result<Self> {
        crate::error::named("Tensor::new", || {
            Self::new_with(spec, components, Tolerance::default())
        })
    }

    /// The tensor of the components, checked: Nⁿ finite numbers for rank n, with the intrinsic
    /// symmetry of the specification within the tolerance, per component relative to the largest
    /// (`docs/conventions.md`, "Tolerances").
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for another number of components; [`Error::NotFinite`] for one that
    /// is not finite; [`Error::NotIntrinsicallySymmetric`] for components without the intrinsic
    /// symmetry.
    pub fn new_with(
        spec: TensorSpec,
        components: impl Into<Box<[f64]>>,
        tolerance: Tolerance<IntrinsicSymmetry>,
    ) -> Result<Self> {
        crate::error::named("Tensor::new_with", || {
            let tensor = Self::of_form(spec, components.into())?;
            check_intrinsic_symmetry::<N>(spec, &tensor.components, tolerance)?;
            Ok(tensor)
        })
    }

    /// The tensor of the components, checked for their number and finiteness only, not for the
    /// intrinsic symmetry of the specification.
    pub(crate) fn of_form(spec: TensorSpec, components: Box<[f64]>) -> Result<Self> {
        let operation = "Tensor::new";
        if components.len() != component_count::<N>(spec.rank().number()) {
            return Err(Error::InvalidInput {
                operation,
                reason: "the number of components is not Nⁿ for a tensor of rank n in N \
                         dimensions: pass all Nⁿ of them, the first index the slowest",
            });
        }
        if !components.iter().all(|x| x.is_finite()) {
            return Err(Error::NotFinite { operation });
        }
        Ok(Self { spec, components })
    }

    /// Components that are known to be finite and to have the intrinsic symmetry.
    pub(crate) fn unchecked(spec: TensorSpec, components: Box<[f64]>) -> Self {
        Self { spec, components }
    }

    /// The specification.
    pub const fn spec(&self) -> TensorSpec {
        self.spec
    }

    /// The components, flat, the first index the slowest.
    #[must_use]
    pub fn components(&self) -> &[f64] {
        &self.components
    }

    /// The tensor in the frame of an orthogonal matrix R, whose rows are the new axes in the old
    /// frame: `t′_{i…} = f · Σ R_{ia} … t_{a…}`, f = det R for an axial tensor and 1 for a polar
    /// one (ITC Vol. D § 1.1.3.2, eq. (1.1.3.2), p. 7; the sign of an axial tensor, § 1.1.4.5.3.3,
    /// p. 14). An exact intrinsic symmetry is kept up to rounding; a deviation within the tolerance
    /// stays one of the same size, relative to the largest component it may grow by a factor up to
    /// Nⁿ⸍² as the largest component changes.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for a component beyond `f64::MAX`, or one that is not zero and
    /// underflows to zero.
    pub fn rotated(&self, matrix: &OrthogonalMatrix<N>) -> Result<Self> {
        crate::error::named("Tensor::rotated", || {
            let sign = if self.spec.kind() == TensorKind::Axial && !matrix.is_proper() {
                -1.0
            } else {
                1.0
            };
            let components = transform_tensor(
                &self.components,
                matrix.matrix().rows(),
                self.spec.rank().number(),
                sign,
                "tensor rotation",
            )?;
            Ok(Self::unchecked(self.spec, components))
        })
    }
}

#[cfg(test)]
mod tests;

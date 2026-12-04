//! A property tensor with its components: checked once, turned into another frame.

use super::spec::{TensorKind, TensorSpec};
use crate::cartesian::OrthogonalMatrix;
use crate::error::{Error, Result};
use crate::math::transform_tensor;
use crate::tolerances::{IndexSymmetry, Tolerance};

/// A property tensor: a specification and its 3ⁿ Cartesian components, flat with the first index
/// the slowest (`t_ijk` at `9i + 3j + k`, 0-based), as [`TensorForm::basis`](super::TensorForm::basis)
/// gives a basis tensor. The components are finite. The index symmetry of the specification is
/// checked by [`new`](Self::new) only, within the tolerance given there; a rotated tensor has the
/// symmetry of the tensor it was rotated from, up to rounding and to the change of the largest
/// component under rotation, and a tensor read with the feature `serde` is read by its form and
/// may lack it. Time parity plays no part in a value.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Tensor {
    spec: TensorSpec,
    components: Box<[f64]>,
}

/// The digits of a flat index of a tensor of rank `rank`, the first index first.
pub(crate) fn digits(flat: usize, rank: usize) -> [usize; 4] {
    let mut out = [0; 4];
    let mut rest = flat;
    for k in (0..rank).rev() {
        out[k] = rest % 3;
        rest /= 3;
    }
    out
}

/// The flat index of digits.
pub(crate) fn flat(digits: &[usize]) -> usize {
    digits.iter().fold(0, |acc, &d| acc * 3 + d)
}

/// The components a component is related to by the index symmetry, each with its sign: its orbit
/// under the group the signed permutations generate, not only under the permutations themselves,
/// with both signs where the group relates it to a component with either (then that component is
/// zero). The component itself is the first entry, with the sign 1.
fn related(component: usize, rank: usize, perms: &[(Vec<usize>, f64)]) -> Vec<(usize, f64)> {
    let mut seen: Vec<(usize, f64)> = vec![(component, 1.0)];
    let mut next_unseen = 0;
    while next_unseen < seen.len() {
        let (current, current_sign) = seen[next_unseen];
        let d = digits(current, rank);
        for (perm, sign) in perms {
            let permuted: Vec<usize> = perm.iter().map(|&k| d[k]).collect();
            // The signs are ±1 exactly.
            let entry = (flat(&permuted), current_sign * sign);
            if !seen
                .iter()
                .any(|e| e.0 == entry.0 && e.1.to_bits() == entry.1.to_bits())
            {
                seen.push(entry);
            }
        }
        next_unseen += 1;
    }
    seen
}

/// Refuses components that lack the index symmetry of the specification: two that a permutation
/// of the index symmetry relates (any product of its generating permutations) differ by the
/// tolerance or more, relative to the largest component.
pub(crate) fn check_index_symmetry(
    spec: TensorSpec,
    components: &[f64],
    tolerance: Tolerance<IndexSymmetry>,
) -> Result<()> {
    let rank = spec.rank().value();
    let scale = components.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    if scale == 0.0 {
        return Ok(());
    }
    let perms = spec.intrinsic().permutations(spec.rank());
    for (component, &x) in components.iter().enumerate() {
        for (partner, sign) in related(component, rank, &perms).into_iter().skip(1) {
            // Relative to the largest component first, so that no difference overflows.
            let deviation = (x / scale - sign * (components[partner] / scale)).abs();
            if deviation != 0.0 && deviation >= tolerance.value() {
                return Err(Error::NotIndexSymmetric {
                    component,
                    partner,
                    deviation,
                });
            }
        }
    }
    Ok(())
}

impl Tensor {
    /// The tensor of the components, checked: 3ⁿ finite numbers for rank n, with the index
    /// symmetry of the specification within the tolerance, per component relative to the largest
    /// (symcrys `docs/conventions.md`, "Tolerances").
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for another number of components; [`Error::NotFinite`] for one
    /// that is not finite; [`Error::NotIndexSymmetric`] for components without the index symmetry.
    pub fn new(
        spec: TensorSpec,
        components: impl Into<Box<[f64]>>,
        tolerance: Tolerance<IndexSymmetry>,
    ) -> Result<Self> {
        let tensor = Self::of_form(spec, components.into())?;
        check_index_symmetry(spec, &tensor.components, tolerance)?;
        Ok(tensor)
    }

    /// The tensor of the components, checked for their number and finiteness only, not for the
    /// index symmetry of the specification.
    pub(crate) fn of_form(spec: TensorSpec, components: Box<[f64]>) -> Result<Self> {
        let operation = "tensor";
        if components.len() != spec.rank().dimension() {
            return Err(Error::InvalidInput {
                operation,
                reason: "a tensor of rank n has 3ⁿ components, the first index the slowest",
            });
        }
        if !components.iter().all(|x| x.is_finite()) {
            return Err(Error::NotFinite { operation });
        }
        Ok(Self { spec, components })
    }

    /// Components that are known to be finite and to have the index symmetry.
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
    /// one (ITC Vol. D § 1.1.3.2, eq. (1.1.3.2), p. 7; the sign of an axial tensor,
    /// § 1.1.4.5.3.3, p. 14). An exact index symmetry is kept up to rounding; a deviation within the
    /// tolerance stays one of the same size, relative to the largest component it may grow by a
    /// factor up to 3ⁿ⸍² as the largest component changes.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for a component beyond `f64::MAX`, or one that is not zero and
    /// underflows to zero.
    pub fn rotated(&self, matrix: &OrthogonalMatrix) -> Result<Self> {
        let sign = if self.spec.kind() == TensorKind::Axial && !matrix.is_proper() {
            -1.0
        } else {
            1.0
        };
        let components = transform_tensor(
            &self.components,
            matrix.matrix().rows(),
            self.spec.rank().value(),
            sign,
            "tensor rotation",
        )?;
        Ok(Self::unchecked(self.spec, components))
    }
}

#[cfg(test)]
mod tests;

//! A property tensor with its components: checked once, turned into another frame.

use super::form::component_count;
use super::orbits::PlaceOrbits;
use super::spec::{IntrinsicSymmetry, TensorKind, TensorSpec};
use crate::cartesian::OrthogonalMatrix;
use crate::error::{Error, Result};
use crate::math::{mean, transform_tensor};
use crate::tolerances::{Components, Tolerance};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "tensor";

/// A property tensor in N dimensions: a specification and its Nⁿ Cartesian components, flat with
/// the first index the slowest, in base N (`t_ijk` at `9i + 3j + k` in three dimensions, 0-based),
/// as [`TensorForm::basis`](super::TensorForm::basis) gives a basis tensor. The components are
/// finite. The intrinsic symmetry of the specification is checked by [`new`](Self::new), within
/// the tolerance given there, which keeps the components as given; a rotated tensor has it
/// exactly, so that [`new_with`](Self::new_with) accepts its components at every tolerance, and a
/// tensor read with the feature `serde` is read by its form and may lack it. Time parity plays no
/// part in a value.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Tensor<const N: usize> {
    spec: TensorSpec,
    components: Box<[f64]>,
}

pub(crate) fn check_intrinsic_symmetry<const N: usize>(
    spec: TensorSpec,
    components: &[f64],
    tolerance: Tolerance<Components>,
) -> Result<()> {
    let scale = components.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    if scale == 0.0 {
        return Ok(());
    }
    let orbits = PlaceOrbits::of::<N>(spec);
    for (component, &x) in components.iter().enumerate() {
        for &(partner, sign) in orbits.orbit(component).members().iter().skip(1) {
            // Relative to the largest component first, so that no difference overflows.
            let deviation = (x / scale - sign * (components[partner] / scale)).abs();
            if deviation != 0.0 && deviation >= tolerance.value() {
                return Err(Error::NotIntrinsicallySymmetric {
                    operation: OPERATION,
                    component,
                    partner,
                    deviation,
                });
            }
        }
    }
    Ok(())
}

/// The components projected onto the intrinsic symmetry of the specification: on each orbit of a
/// component under its signed permutations ([`PlaceOrbits`]), the members in ascending order
/// v₁, …, vₖ, each times its sign relative to the first, are replaced by their [`mean`] m, each
/// member by its sign times m; the components of an orbit that meets both signs are zero. This is
/// the mean over the group of the signed permutations, the orthogonal projection onto the tensors
/// with the intrinsic symmetry, which commutes with every rotation. A projected component is
/// rounded, not refused: one in the subnormal range is rounded once, and one below it is zero.
fn project_onto_intrinsic_symmetry<const N: usize>(spec: TensorSpec, components: &mut [f64]) {
    // Without intrinsic symmetry every orbit is its component alone, which is kept as it is.
    if spec.intrinsic_symmetry() == IntrinsicSymmetry::General {
        return;
    }
    let orbits = PlaceOrbits::of::<N>(spec);
    let mut members = Vec::new();
    let mut values = Vec::new();
    // The orbits partition the components, each by its seed, the lowest of its components.
    for &seed in orbits.seeds() {
        let orbit = orbits.orbit(seed);
        if orbit.vanishes() {
            for &(flat, _) in orbit.members() {
                components[flat] = 0.0;
            }
            continue;
        }
        members.clear();
        members.extend_from_slice(orbit.members());
        members.sort_unstable_by_key(|&(flat, _)| flat);
        values.clear();
        // The signs are ±1 exactly.
        values.extend(members.iter().map(|&(flat, sign)| sign * components[flat]));
        let m = mean(&values);
        for &(flat, sign) in &members {
            components[flat] = sign * m + 0.0;
        }
    }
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
    /// (`docs/conventions.md`, "Tolerances"). The components are kept as given, a deviation within
    /// the tolerance included: the tolerance decides whether they are accepted, it does not change
    /// a caller's numbers. A computed result, as that of [`rotated`](Self::rotated), has the
    /// intrinsic symmetry exactly.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for another number of components; [`Error::NotFinite`] for one that
    /// is not finite; [`Error::NotIntrinsicallySymmetric`] for components without the intrinsic
    /// symmetry.
    pub fn new_with(
        spec: TensorSpec,
        components: impl Into<Box<[f64]>>,
        tolerance: Tolerance<Components>,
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
        let operation = OPERATION;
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
    /// p. 14). The result has the intrinsic symmetry of the specification exactly, as the rotated
    /// tensor has it mathematically: the rotated components are projected onto it, the members of
    /// each orbit of a component under the signed permutations of the intrinsic symmetry set to
    /// their mean, each with its sign (`v₁ + Σ(vᵢ − v₁)/k`, the members in ascending order of their
    /// flat indices, within the least and the greatest of them), and the components of an orbit
    /// that meets both signs to zero. The projection is the orthogonal one onto the tensors with
    /// the intrinsic symmetry and commutes with the rotation: a tensor that
    /// [`new_with`](Self::new_with) accepted within a tolerance turns into the rotation of its
    /// symmetric part, up to rounding, and [`new_with`](Self::new_with) accepts the result at
    /// every tolerance. A projected component is rounded, not refused: one in the subnormal range
    /// is rounded once, and one below it is zero. A tensor without intrinsic symmetry is only
    /// rotated.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for a rotated component beyond `f64::MAX`, or one that is not zero
    /// and underflows to zero, before the projection.
    pub fn rotated(&self, matrix: &OrthogonalMatrix<N>) -> Result<Self> {
        crate::error::named("Tensor::rotated", || {
            let sign = if self.spec.kind() == TensorKind::Axial && !matrix.is_proper() {
                -1.0
            } else {
                1.0
            };
            let mut components = transform_tensor(
                &self.components,
                matrix.matrix().rows(),
                self.spec.rank().number(),
                sign,
                "tensor rotation",
            )?;
            project_onto_intrinsic_symmetry::<N>(self.spec, &mut components);
            Ok(Self::unchecked(self.spec, components))
        })
    }
}

#[cfg(test)]
mod tests;

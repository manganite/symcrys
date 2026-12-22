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

/// A property tensor with its components, in one, two or three dimensions.
///
/// The components belong to Cartesian axes. A tensor of rank n in N dimensions has Nⁿ of them,
/// listed with the last index varying fastest: in space `t_ijk` stands at `9i + 3j + k`, the
/// indices counted from 0. The tensor is turned into other axes ([`rotated`](Self::rotated)) and,
/// in space, written and read in Voigt's notation ([`to_voigt`](Self::to_voigt),
/// [`read_voigt`](Self::read_voigt)). Whether it is time-even or time-odd plays no role for its
/// values.
// The components are finite. They have the intrinsic symmetry of the specification within the
// tolerance of `new_with`, which keeps them as given; those of a rotated tensor have it exactly,
// and those read with the feature `serde` may lack it, as they are read by their form alone.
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
    /// The tensor of a specification with the given components, which must have its intrinsic
    /// symmetry within 10⁻⁵ ([`EPSILON`](crate::EPSILON)) of the largest component.
    ///
    /// # Errors
    ///
    /// Those of [`new_with`](Self::new_with).
    pub fn new(spec: TensorSpec, components: impl Into<Box<[f64]>>) -> Result<Self> {
        crate::error::named("Tensor::new", || {
            Self::new_with(spec, components, Tolerance::default())
        })
    }

    /// The tensor of a specification with the given components, which must have its intrinsic
    /// symmetry within a tolerance.
    ///
    /// The tolerance bounds the difference of two components that the symmetry makes equal, up to
    /// the sign, relative to the largest component: 5.1 and 5.3 beside a largest component of 52
    /// are accepted within 0.004; of a component that it forbids it bounds twice the value. The
    /// components are kept as given, their differences within the tolerance included.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a number of components other than Nⁿ; [`Error::NotFinite`] for a
    /// component that is not finite; [`Error::NotIntrinsicallySymmetric`] where two components that
    /// the symmetry makes equal, up to the sign, differ by the tolerance or more, or one that it
    /// forbids is half the tolerance or more.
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

    /// The specification of the tensor.
    pub const fn spec(&self) -> TensorSpec {
        self.spec
    }

    /// The components, the last index varying fastest.
    #[must_use]
    pub fn components(&self) -> &[f64] {
        &self.components
    }

    /// The tensor in other Cartesian axes, the rows of an orthogonal matrix R: each row is a new
    /// axis in the old ones.
    ///
    /// The components are `t′_ijk = Σ R_ia R_jb R_kc t_abc`, for an axial tensor times det R, which
    /// is −1 for an improper matrix. The result has the intrinsic symmetry exactly: components that
    /// it makes equal, up to the sign, are set to their mean, each with its sign, those that it
    /// forbids to zero. A tensor that had the symmetry within a tolerance only is so replaced by
    /// its symmetric part.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for a component beyond the range of `f64`.
    // The transformation: ITC Vol. D § 1.1.3.2, eq. (1.1.3.2), p. 7; the sign of an axial tensor,
    // § 1.1.4.5.3.3, p. 14. The projection onto the intrinsic symmetry is orthogonal and commutes
    // with the rotation, so that `new_with` accepts the result at every tolerance. A rotated
    // component that is not zero and underflows to zero is refused before the projection; a
    // projected one is rounded, not refused.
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

//! Tolerances of comparisons and the numeric bounds of the crate, in one place.
//!
//! Every function that compares numbers of a caller takes a [`Tolerance`] of the kind of object it
//! compares: two numbers count as equal when they differ by less than the tolerance, in the metric
//! of that kind. A tolerance is finite, above 0 and below the bound of its kind, beyond which it
//! says nothing; its default is [`EPSILON`].

use std::fmt;
use std::marker::PhantomData;

use crate::error::{Error, Result};

/// The default tolerance, 10⁻⁵: operations rounded to 6 decimals pass with it in any orientation.
pub const EPSILON: f64 = 1e-5;

/// A basis is singular where the ratio of its determinant to the product of its edge lengths, for
/// a cell V/(abc) and in the plane the area over ab, is at most this: one criterion, independent of
/// the unit of the entries and of the lengths of the edges relative to each other.
pub const SINGULAR_RATIO: f64 = 1e-9;

/// A cell is flat where V/(abc), in the plane sin γ, is at most this.
pub const FLAT_CELL_RATIO: f64 = 1e-6;

/// The square of [`FLAT_CELL_RATIO`], the bound of the radicand
/// 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ of a cell.
pub const FLAT_CELL_RADICAND: f64 = 1e-12;

mod sealed {
    pub trait Sealed {}
}

/// A kind of compared object, with the metric of its tolerance and the bound of that metric.
pub trait ToleranceKind: sealed::Sealed + Copy + fmt::Debug + Default + 'static {
    /// The bound below which a tolerance of the kind says something.
    const BOUND: f64;
    /// The name of the kind, for messages.
    const NAME: &'static str;
}

macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident = $bound:expr, $text:literal;)*) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        pub struct $name;

        impl sealed::Sealed for $name {}

        impl ToleranceKind for $name {
            const BOUND: f64 = $bound;
            const NAME: &'static str = $text;
        }
    )*};
}

kinds! {
    /// Operations, per matrix entry. Bound 0.1: two distinct operations of a crystallographic
    /// point group differ in some entry by at least √2/3 ≈ 0.47 in any orthonormal frame.
    Operations = 0.1, "operations";
    /// Directions, by the Euclidean distance of the unit vector to the symmetry element. Bound 1:
    /// two unit vectors are at most 2 apart.
    Directions = 1.0, "directions";
    /// Points of a pattern with a lattice of translations (the plane groups; the frieze and space
    /// groups in turn), per coordinate in the lattice basis, modulo the lattice. Bound 1/2: two
    /// points modulo the lattice are at most 1/2 apart per coordinate.
    Points = 0.5, "points";
    /// The metric tensor of a cell, per entry of `RᵀR − 1` for `R = B·W·B⁻¹`. Bound 1.
    Metric = 1.0, "metric tensors";
    /// The index symmetry of a tensor, per component, relative to its largest component. Bound 1.
    IndexSymmetry = 1.0, "index symmetries of tensors";
}

/// A validated tolerance for objects of kind `K`.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct Tolerance<K: ToleranceKind> {
    value: f64,
    kind: PhantomData<K>,
}

impl<K: ToleranceKind> Tolerance<K> {
    /// The tolerance `value`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidTolerance`] unless `value` is finite, above 0 and below `K::BOUND`.
    pub const fn new(value: f64) -> Result<Self> {
        if value.is_finite() && value > 0.0 && value < K::BOUND {
            Ok(Self {
                value,
                kind: PhantomData,
            })
        } else {
            Err(Error::InvalidTolerance {
                value,
                kind: K::NAME,
                bound: K::BOUND,
            })
        }
    }

    /// The value.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.value
    }
}

impl<K: ToleranceKind> Default for Tolerance<K> {
    /// [`EPSILON`].
    fn default() -> Self {
        Self {
            value: EPSILON,
            kind: PhantomData,
        }
    }
}

impl<K: ToleranceKind> fmt::Debug for Tolerance<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tolerance<{}>({:e})", K::NAME, self.value)
    }
}

impl<K: ToleranceKind> TryFrom<f64> for Tolerance<K> {
    type Error = Error;

    fn try_from(value: f64) -> Result<Self> {
        Self::new(value)
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the values are given exactly
mod tests {
    use super::*;

    #[test]
    fn a_tolerance_is_finite_above_zero_and_below_the_bound_of_its_kind() {
        assert_eq!(Tolerance::<Operations>::default().value(), EPSILON);
        assert_eq!(
            Tolerance::<Operations>::new(0.05).map(Tolerance::value),
            Ok(0.05)
        );
        for bad in [0.0, -1e-5, 0.1, f64::NAN, f64::INFINITY] {
            let refused = matches!(
                Tolerance::<Operations>::new(bad),
                Err(Error::InvalidTolerance { value, kind: "operations", bound })
                    if bound == 0.1 && (value == bad || value.is_nan() && bad.is_nan())
            );
            assert!(refused, "{bad}");
        }
        assert!(Tolerance::<Directions>::new(0.99).is_ok());
        assert!(Tolerance::<Points>::new(0.5).is_err());
        assert!(Tolerance::<Points>::new(0.49).is_ok());
        assert_eq!(
            format!("{:?}", Tolerance::<Metric>::default()),
            "Tolerance<metric tensors>(1e-5)"
        );
    }
}

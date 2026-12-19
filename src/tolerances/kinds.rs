//! The tolerance type, its kinds and the default tolerance, re-exported at the root of the crate.

use std::fmt;
use std::marker::PhantomData;

use super::HALF_LEAST_DISTANCE;
use crate::error::{Error, Result};

/// The default tolerance, 10⁻⁵: operations rounded to 6 decimals pass with it in any orientation.
pub const EPSILON: f64 = 1e-5;

mod sealed {
    pub trait Sealed {}
}

/// A kind of compared object, with the metric of its tolerance and the bound of that metric.
pub trait ToleranceKind: sealed::Sealed + Copy + fmt::Debug + 'static {
    /// The bound below which a tolerance of the kind says something.
    const BOUND: f64;
    /// The name of the kind, for messages.
    const NAME: &'static str;
}

/// The kinds, each with its bound and the reason of its bound, a phrase that ends the rustdoc of
/// the kind and is given in words by [`reason_of_bound`] to the text of a refused tolerance: a
/// marker type of its own, or, in brackets after them, a type of the crate that names what is
/// compared.
macro_rules! kinds {
    (
        $($(#[$doc:meta])* $name:ident = $bound:expr, $text:literal, $reason:literal;)*
        [$($(#[$tdoc:meta])* $ty:path = $tbound:expr, $ttext:literal, $treason:literal;)*]
    ) => {
        $(
            $(#[$doc])*
            #[doc = concat!($reason, ".")]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
            pub struct $name;

            impl sealed::Sealed for $name {}

            impl ToleranceKind for $name {
                const BOUND: f64 = $bound;
                const NAME: &'static str = $text;
            }
        )*
        $(
            impl sealed::Sealed for $ty {}

            $(#[$tdoc])*
            #[doc = concat!($treason, ".")]
            impl ToleranceKind for $ty {
                const BOUND: f64 = $tbound;
                const NAME: &'static str = $ttext;
            }
        )*

        /// Why a tolerance of the kind named `kind` ([`ToleranceKind::NAME`]) stays below its
        /// bound, in words for the text of [`Error::InvalidTolerance`]: the phrase that ends the
        /// rustdoc of the kind. None for a name of no kind.
        pub(crate) fn reason_of_bound(kind: &str) -> Option<&'static str> {
            [$(($text, $reason),)* $(($ttext, $treason)),*]
                .into_iter()
                .find_map(|(name, reason)| (name == kind).then_some(reason))
        }
    };
}

kinds! {
    /// Operations, per matrix entry. Bound [`HALF_LEAST_DISTANCE`] = √2/6 ≈ 0.236, derived:
    Operations = HALF_LEAST_DISTANCE, "operations",
        "two orthogonal matrices of one time reversal in a crystallographic or icosahedral group, \
         whose rotations have order at most 6, differ by at least √2/3 in an entry, so that a \
         matrix lies within a tolerance below half of it of at most one element of the group";
    /// Directions, by the Euclidean distance of the unit vector to the symmetry element. Bound 1,
    /// derived:
    Directions = 1.0, "directions",
        "a symmetry element of directions is a subspace, and a unit vector lies within 1 of every \
         subspace, the largest distance the metric measures";
    /// Points of a pattern with a lattice of translations (the plane groups; the frieze and space
    /// groups in turn), per coordinate in the lattice basis, modulo the lattice. Bound 1/2,
    /// derived:
    Points = 0.5, "points",
        "two points modulo the lattice are at most 1/2 apart per coordinate, the largest distance \
         the metric measures";
    /// The metric tensor of a cell, per entry of `RᵀR − 1` for `R = B·W·B⁻¹`. Bound 1, a
    /// convention of the crate (`docs/conventions.md`, "Tolerances"):
    Metric = 1.0, "metric tensors",
        "a diagonal entry is |R·eᵢ|² − 1 for a Cartesian unit vector eᵢ, above −1, so that a \
         tolerance of 1 or more would take every shortening along an axis for a kept metric";
    [
        /// The intrinsic symmetry of a tensor as the kind of a tolerance
        /// (`Tolerance<IntrinsicSymmetry>`): its components compared with their partners under
        /// the symmetry, per component, relative to its largest component; a tolerance above 1, up
        /// to 2, would tell apart only a component and a signed partner of the opposite sign.
        /// Bound 1, a convention of the crate (`docs/conventions.md`, "Tolerances"):
        crate::tensor::IntrinsicSymmetry = 1.0, "intrinsic symmetries of tensors",
            "the largest component against a partner of zero deviates by 1, so that a tolerance \
             below 1 refuses the largest component without its partner";
    ]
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

    /// The largest tolerance of the kind, the double below its bound.
    #[cfg(feature = "serde")]
    pub(crate) fn widest() -> Self {
        Self {
            value: K::BOUND.next_down(),
            kind: PhantomData,
        }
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
        crate::error::named("Tolerance::try_from", || Self::new(value))
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the values are given exactly
mod tests {
    use super::*;
    use crate::IntrinsicSymmetry;

    /// The reason of each bound gives the bound as a value; this ties the value written in the
    /// reason to the bound.
    #[test]
    fn the_reason_of_each_bound_writes_its_value() {
        let operations = std::f64::consts::SQRT_2 / 3.0 / 2.0;
        for (name, bound, written, value) in [
            (
                Operations::NAME,
                Operations::BOUND,
                "at least √2/3 in",
                operations,
            ),
            (Directions::NAME, Directions::BOUND, "within 1 of", 1.0),
            (Points::NAME, Points::BOUND, "at most 1/2 apart", 0.5),
            (Metric::NAME, Metric::BOUND, "a tolerance of 1 or more", 1.0),
            (
                IntrinsicSymmetry::NAME,
                IntrinsicSymmetry::BOUND,
                "a tolerance below 1 ",
                1.0,
            ),
        ] {
            let reason = reason_of_bound(name).expect("every kind has the reason of its bound");
            assert!(reason.contains(written), "{name}: {reason}");
            assert!(
                (bound - value).abs() <= f64::EPSILON * bound,
                "{name}: {bound}"
            );
        }
        assert_eq!(reason_of_bound("angles"), None);
    }

    #[test]
    fn a_tolerance_is_finite_above_zero_and_below_the_bound_of_its_kind() {
        assert_eq!(Tolerance::<Operations>::default().value(), EPSILON);
        assert_eq!(
            Tolerance::<Operations>::new(0.05).map(Tolerance::value),
            Ok(0.05)
        );
        // The bound of operations is half the least distance of two operations, √2/6.
        assert!(Tolerance::<Operations>::new(0.1).is_ok());
        assert!(Tolerance::<Operations>::new(HALF_LEAST_DISTANCE.next_down()).is_ok());
        for bad in [
            0.0,
            -1e-5,
            HALF_LEAST_DISTANCE,
            0.25,
            f64::NAN,
            f64::INFINITY,
        ] {
            let refused = matches!(
                Tolerance::<Operations>::new(bad),
                Err(Error::InvalidTolerance { value, kind: "operations", bound })
                    if bound == HALF_LEAST_DISTANCE
                        && (value == bad || value.is_nan() && bad.is_nan())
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

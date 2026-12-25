//! The tolerance type, its kinds and the default tolerance, re-exported at the root of the crate.

use std::fmt;
use std::marker::PhantomData;

use super::HALF_LEAST_DISTANCE;
use crate::error::{Error, Result};

/// The default of every tolerance, 10⁻⁵: operations written to 6 decimals form a group within it in
/// any orientation.
pub const EPSILON: f64 = 1e-5;

mod sealed {
    pub trait Sealed {}
}

/// What a tolerance compares, which decides what it measures and its bound: [`Operations`],
/// [`Directions`], [`Points`], [`MetricTensors`] or [`Components`].
pub trait ToleranceKind: sealed::Sealed + Copy + fmt::Debug + Default + 'static {
    /// The bound of the kind: a tolerance must lie below it.
    const BOUND: f64;
    /// The name of the kind, as an error names it: `operations`.
    const NAME: &'static str;
}

/// The kinds, each with its bound and the reason of its bound, a phrase that ends the rustdoc of
/// the kind and is given in words by [`reason_of_bound`] to the text of a refused tolerance.
macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident = $bound:expr, $text:literal, $reason:literal;)*) => {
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

        /// Why a tolerance of the kind named `kind` ([`ToleranceKind::NAME`]) stays below its
        /// bound, in words for the text of [`Error::InvalidTolerance`]: the phrase that ends the
        /// rustdoc of the kind. None for a name of no kind.
        pub(crate) fn reason_of_bound(kind: &str) -> Option<&'static str> {
            [$(($text, $reason)),*]
                .into_iter()
                .find_map(|(name, reason)| (name == kind).then_some(reason))
        }
    };
}

kinds! {
    /// Tolerance of Cartesian operations, of an orthogonal matrix, and of the matrix of a change of
    /// coordinates read from decimals: the difference of an entry.
    ///
    /// The bound is √2/6 ≈ 0.236 ([`HALF_LEAST_DISTANCE`]), derived:
    Operations = HALF_LEAST_DISTANCE, "operations",
        "two orthogonal matrices of one time reversal in a crystallographic or icosahedral group, \
         whose rotations have order at most 6, differ by at least √2/3 in an entry, so that a \
         matrix lies within a tolerance below half of it of at most one element of the group";
    /// Tolerance of a Cartesian direction: the distance of the unit vector from a symmetry axis or
    /// a mirror plane, the sine of the angle between them; 0.01 is about 0.57°.
    ///
    /// The bound is 1, derived:
    Directions = 1.0, "directions",
        "a symmetry element of directions is a subspace, and a unit vector lies within 1 of every \
         subspace, the largest distance the metric measures";
    /// Tolerance of a point in floating point: the difference of a coordinate in the basis of the
    /// lattice, in units of the cell edge; along a translation of the lattice 0.999 and 0.001 are
    /// 0.002 apart.
    ///
    /// The bound is 1/2, derived:
    Points = 0.5, "points",
        "two points modulo the lattice are at most 1/2 apart per coordinate, the largest distance \
         the metric measures";
    /// Tolerance of a cell under operations that must keep it: the change of its metric, the
    /// largest entry of `|RᵀR − 1|` for an operation R in Cartesian coordinates. Where two edges at 90°
    /// or 120° that the operation exchanges differ and nothing else deviates, it is about twice their
    /// relative difference; where several edges and angles deviate, it can be larger
    /// ([`operations_in_bravais_group_with`](crate::lattices::LatticeBasis::operations_in_bravais_group_with)).
    ///
    /// The bound is 1, a convention of the crate (`docs/process/conventions.md`, "Tolerances"):
    MetricTensors = 1.0, "metric tensors",
        "a diagonal entry is |R·eᵢ|² − 1 for a Cartesian unit vector eᵢ, above −1, so that a \
         tolerance of 1 or more would take every shortening along an axis for a kept metric";
    /// Tolerance of the intrinsic symmetry of a tensor: the difference of two components that it
    /// makes equal, up to the sign, relative to the largest component, and twice the value of one
    /// that it forbids.
    ///
    /// The bound is 1, a convention of the crate (`docs/process/conventions.md`, "Tolerances"):
    Components = 1.0, "components of tensors",
        "the largest component against a partner of zero deviates by 1, so that a tolerance below \
         1 refuses the largest component without its partner";
}

/// A tolerance for objects of the kind `K`: two of them count as equal where they differ by less.
///
/// What is measured depends on the kind ([`Operations`], [`Directions`], [`Points`],
/// [`MetricTensors`], [`Components`]), and a tolerance of one kind is not taken where another is
/// compared. The default is 10⁻⁵ ([`EPSILON`]).
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct Tolerance<K: ToleranceKind> {
    value: f64,
    kind: PhantomData<K>,
}

impl<K: ToleranceKind> Tolerance<K> {
    /// The tolerance `value`, a finite number above 0 and below the bound of its kind.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidTolerance`] for any other number.
    pub const fn new(value: f64) -> Result<Self> {
        if value.is_finite() && value > 0.0 && value < K::BOUND {
            Ok(Self {
                value,
                kind: PhantomData,
            })
        } else {
            Err(Error::InvalidTolerance {
                operation: "Tolerance::new",
                value,
                kind: K::NAME,
                bound: K::BOUND,
            })
        }
    }

    /// The tolerance as a number.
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
    /// The tolerance 10⁻⁵ ([`EPSILON`]).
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
            (
                MetricTensors::NAME,
                MetricTensors::BOUND,
                "a tolerance of 1 or more",
                1.0,
            ),
            (
                Components::NAME,
                Components::BOUND,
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
                Err(Error::InvalidTolerance { value, kind: "operations", bound, .. })
                    if bound == HALF_LEAST_DISTANCE
                        && (value == bad || value.is_nan() && bad.is_nan())
            );
            assert!(refused, "{bad}");
        }
        assert!(Tolerance::<Directions>::new(0.99).is_ok());
        assert!(Tolerance::<Points>::new(0.5).is_err());
        assert!(Tolerance::<Points>::new(0.49).is_ok());
        assert_eq!(
            format!("{:?}", Tolerance::<MetricTensors>::default()),
            "Tolerance<metric tensors>(1e-5)"
        );
    }
}

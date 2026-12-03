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

/// A number of a caller within this of a fraction with a denominator of at most
/// [`EXACT_DENOMINATOR`] is that fraction written to rounding: 2/3 written to ten digits is 2/3,
/// whatever the tolerance.
pub const EXACT_FRACTION_EPSILON: f64 = 1e-9;

/// The largest denominator of a fraction written to rounding ([`EXACT_FRACTION_EPSILON`]): 1/16
/// stays 1/16 at a tolerance of 0.05, where the simplest fraction within the tolerance would be
/// 1/9. A number without such a fraction lies so close to one with a chance of about
/// 10⁶ · 10⁻⁹ = 10⁻³.
pub const EXACT_DENOMINATOR: i64 = 1000;

/// 2⁶³, the magnitude of a number that no numerator or denominator of a [`Rational`] reaches: a
/// number at least this large has no fraction.
///
/// [`Rational`]: crate::math::Rational
pub const FRACTION_BOUND: f64 = 9_223_372_036_854_775_808.0;

/// The largest denominator of a fraction read within a tolerance, whatever the tolerance: 2⁶², the
/// largest power of two below [`FRACTION_BOUND`].
pub const DENOMINATOR_CAP: i64 = 1 << 62;

/// The number of partial quotients of a continued fraction past which its denominator exceeds
/// 2⁶³: with n quotients after the first the denominator is at least the Fibonacci number
/// F(n + 1), above 2⁶³ from n = 92 on; one more leaves a margin.
pub const CONTINUED_FRACTION_QUOTIENTS: usize = 93;

/// The slack of the test q · q · tolerance · q ≤ 1 + this that decides the largest denominator q of
/// a fraction read within a tolerance, so that a tolerance written as 1/q³ (8·10⁻⁶ for q = 50)
/// allows q although its binary value is a little above.
pub const DENOMINATOR_BOUND_SLACK: f64 = 4.0 * f64::EPSILON;

/// A basis is singular where the ratio of its determinant to the product of its edge lengths, for
/// a cell V/(abc) and in the plane the area over ab, is at most this: one criterion, independent of
/// the unit of the entries and of the lengths of the edges relative to each other.
pub const SINGULAR_RATIO: f64 = 1e-9;

/// A cell is flat where V/(abc), in the plane sin γ, is at most this.
pub const FLAT_CELL_RATIO: f64 = 1e-6;

/// The square of [`FLAT_CELL_RATIO`], the bound of the radicand
/// 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ of a cell.
pub const FLAT_CELL_RADICAND: f64 = 1e-12;

/// The largest order of a group of operations given by a caller: the icosahedral point groups
/// with time reversal have 240 elements. A catalogue family bounds its groups by the largest
/// order among them.
pub const CALLER_GROUP_ORDER: usize = 240;

/// The products of the operations of a caller's group made exact are matched with its elements
/// when they lie closer than this per entry: distinct operations of a point group differ by at
/// least √2/3 ≈ 0.47 in some entry.
pub const PRODUCT_MATCH: f64 = 0.25;

/// The averaging that makes a caller's group exact has settled when no entry changes by this or
/// more in a pass.
pub const IDEAL_SETTLED: f64 = 1e-15;

/// The averaging fails where after [`IDEAL_PASSES`] passes an entry still changes by this; it
/// settles in one to six passes for every point group, exact or rounded.
pub const IDEAL_UNSETTLED: f64 = 1e-12;

/// The largest number of passes of the averaging and of the square root of its metric.
pub const IDEAL_PASSES: usize = 50;

/// An entry of a group made exact within this of 0, ±1/2, ±√2/2, ±√3/2 or ±1 is set to it, so
/// that exact input stays exact.
pub const IDEAL_SNAP: f64 = 1e-12;

/// A group made exact must be orthogonal and closed under products to this per entry.
pub const IDEAL_RESIDUAL: f64 = 1e-9;

/// Two elements of a closure closer than this many times the tolerance, at most
/// [`NEAR_COPIES_BOUND`], are one operation collected twice with different errors.
pub const NEAR_COPIES_FACTOR: f64 = 10.0;

/// The bound of the distance of near copies, below the least distance √2/3 of two operations.
pub const NEAR_COPIES_BOUND: f64 = 0.1;

/// The trace of a matrix with entries within the tolerance may lie this many times the tolerance
/// (at least that of `EPSILON`) from an integer: three diagonal entries.
pub const TRACE_FACTOR: f64 = 3.0;

/// A catalogue group turned onto a caller's group made exact matches it to this per entry; the
/// group made exact is exact to [`IDEAL_RESIDUAL`].
pub const ORIENTATION_MATCH: f64 = 1e-6;

/// Two projectors onto fixed spaces, or a product of an exact operation with a projector and the
/// projector, are equal within this per entry; an entry of a projector within this of zero is
/// zero; a power of an exact operation, or an operation, within this of the identity is the
/// identity.
pub const FIXED_SPACE_MATCH: f64 = 1e-9;

/// A product of two elements of a group made exact is matched with an element within this per
/// entry.
pub const EXACT_PRODUCT_MATCH: f64 = 1e-6;

/// The Jacobi rotations of the operator norm stop when the off-diagonal entries of `MᵀM` sum to at
/// most this times its diagonal, which is diagonal to the last bit then.
pub const JACOBI_SETTLED: f64 = 1e-30;

/// The largest number of sweeps of the Jacobi rotations.
pub const JACOBI_SWEEPS: usize = 50;

/// An entry below this does not serve as a pivot of the row reduction of a tensor form, so that
/// rounding is never a new direction.
pub const PIVOT_EPSILON: f64 = 1e-7;

/// An entry below this is not eliminated by the row reduction of a tensor form and is set to zero.
pub const ELIMINATION_EPSILON: f64 = 1e-12;

/// The largest pivot threshold of a tensor form, raised to only in a general orientation.
pub const MAX_PIVOT_THRESHOLD: f64 = 1e-2;

/// An entry of a tensor form within this of a multiple of 1/[`FORM_DENOMINATOR`] is set to it, so
/// that the forms of the point groups (0, ±1/3, ±1/2, ±1, ±2) come out exact.
pub const FORM_SNAP: f64 = 1e-9;

/// The denominator of the exact entries of the tensor forms of the point groups.
pub const FORM_DENOMINATOR: f64 = 12.0;

/// The largest order of a crystal class: `m-3m` has 48 operations.
pub const CRYSTAL_CLASS_ORDER: usize = 48;

/// The largest order of a magnetic point group: the grey group `m-3m1'` has 96 operations.
pub const MAGNETIC_POINT_GROUP_ORDER: usize = 96;

/// The largest order of a plane point group: `6mm` has 12 operations.
pub const PLANE_POINT_GROUP_ORDER: usize = 12;

/// The largest number of operations of a plane group modulo the integer translations: `p6mm` has
/// 12, `c2mm` 8 with its centred copies.
pub const PLANE_GROUP_ORDER: usize = 12;

/// The largest number of operations of a frieze group modulo its lattice translations ℤa: `p2mm`
/// and `p2mg` have 4.
pub const FRIEZE_GROUP_ORDER: usize = 4;

/// The most symmetry elements a box of the plane may meet, rotation points and lines together: a
/// guard against a box far larger than any drawing, whose list would not fit in memory.
pub const SYMMETRY_ELEMENTS: usize = 1_000_000;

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

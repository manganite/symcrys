//! The numeric bounds behind the results and errors of the crate, each with its derivation or its
//! reason.
//!
//! A result is compared with a caller's numbers within a [`Tolerance`] of the kind of object
//! compared, which is passed to the call and is [`EPSILON`](crate::EPSILON), 10⁻⁵, where none is
//! passed. The bounds of this module are fixed: which decimals are read as fractions, when a cell
//! is degenerate, when a group made of Cartesian matrices is exact, and how large a group or a list
//! can be.
//!
//! Each bound states its kind: derived from the mathematics or from the representation of numbers,
//! a convention of the crate, or a threshold of a floating-point algorithm
//! (`docs/process/conventions.md`, "Bounds").

use crate::math::fraction::binary;
use crate::math::trig::DEGREES;
use crate::math::wide::BigInt;
use crate::tensor::TensorRank;

pub(crate) mod kinds;

pub(crate) use kinds::{
    Components, Directions, MetricTensors, Operations, Points, Tolerance, reason_of_bound,
};

/// How near a number in floating point lies to a fraction with a denominator of at most
/// [`WRITTEN_FRACTION_DENOMINATOR`] where it is read as this fraction, whatever the tolerance:
/// 0.333333333 is 1/3, a fraction written to rounding.
///
/// A convention of the crate (`docs/process/conventions.md`, "Fractions written to rounding"):
/// twice the rounding of a fraction written to nine decimals, so that such a fraction is read as
/// itself, and far above the rounding of one computed in binary64.
pub const WRITTEN_FRACTION_EPSILON: f64 = 1e-9;

/// The largest denominator of a fraction written to rounding ([`WRITTEN_FRACTION_EPSILON`]): 0.375
/// is 3/8.
///
/// A convention of the crate (`docs/process/conventions.md`, "Fractions written to rounding"):
/// every number of three decimals has such a denominator, and a number that is no such fraction
/// lies within
/// [`WRITTEN_FRACTION_EPSILON`] of one with a chance of about 6·10⁻⁴, as about 3·1000²/π² of them
/// lie in an interval of length 1, each with a window of 2·10⁻⁹.
pub const WRITTEN_FRACTION_DENOMINATOR: i64 = 1000;

/// The numbers of places at which a decimal that is the rounding of a third or a sixth is refused
/// as a fraction written to rounding, since it may be that fraction or the decimal: 0.33 is 1/3
/// or 33/100, 0.167 is 1/6 or 167/1000. A convention of the crate (`docs/process/conventions.md`,
/// "Fractions written to rounding"): with one place the decimal is read (0.3, 0.7), and with four
/// or more its denominator exceeds [`WRITTEN_FRACTION_DENOMINATOR`], so that it is no fraction
/// written to rounding anyway.
pub(crate) const ROUNDED_SIXTH_PLACES: std::ops::RangeInclusive<u32> = 2..=3;

/// The denominator with which the translation part of an operation is read from decimals: each
/// component is a multiple of 1/24.
///
/// A convention of the crate (`docs/process/conventions.md`, "Translations written as decimals"):
/// its divisors 2, 3, 4 and 6 are the denominators of the screw vectors and of the centrings, and 8
/// that of a shift of the origin to a special position by eighths.
pub const WRITTEN_TRANSLATION_DENOMINATOR: i64 = 24;

/// The least number of decimals with which a number in the translation part of an operation is read
/// as the multiple of 1/24 ([`WRITTEN_TRANSLATION_DENOMINATOR`]) whose rounding it is: 0.333 is
/// 1/3, 0.33 is refused.
///
/// A convention of the crate (`docs/process/conventions.md`, "Translations written as decimals"):
/// from three decimals on every multiple of 1/24 has one rounding (1/8 = 0.125 has two at two
/// decimals, 0.12 and 0.13), and 24 of the 1000 numbers of three decimals in a unit interval are
/// read.
pub const WRITTEN_TRANSLATION_PLACES: i64 = 3;

/// 2⁶³, the magnitude of a number that no numerator or denominator of a [`Rational`] reaches: a
/// number at least this large has no fraction. Derived from the representation of a
/// [`Rational`], whose numerator and denominator lie below 2⁶³ in magnitude.
///
/// [`Rational`]: crate::math::Rational
pub(crate) const FRACTION_BOUND: f64 = 9_223_372_036_854_775_808.0;

/// The largest denominator of a fraction read within a tolerance, whatever the tolerance: 2⁶², the
/// largest power of two below [`FRACTION_BOUND`]. Derived from the representation of a
/// [`Rational`](crate::math::Rational).
pub(crate) const DENOMINATOR_CAP: i64 = 1 << 62;

/// The number of partial quotients of a continued fraction past which its denominator exceeds
/// 2⁶³: with n quotients after the first the denominator is at least the Fibonacci number
/// F(n + 1), above 2⁶³ from n = 92 on; one more leaves a margin. Derived from the representation
/// of a [`Rational`](crate::math::Rational); the Fibonacci numbers are checked by a test.
pub(crate) const CONTINUED_FRACTION_QUOTIENTS: usize = 93;

/// The bits below which an integer written in a basis vector of the text of a change of
/// coordinates lies, a numerator or denominator of a fraction or a divisor (`2²⁵⁶`); a larger one
/// is an overflow, decided from the number of its digits before it is read where they are many,
/// so that the cost of reading stays bounded. Derived from the representation of numbers: the
/// text of a change writes each basis vector with its content, whose denominator is the least
/// common multiple of N denominators below 2⁶³ and whose integers are a numerator below 2⁶³ times
/// the other N − 1 denominators, all below 2^(63·N), at most 2¹⁸⁹ for N up to
/// [`LARGEST_DIMENSION`]; the bound is the width of the wide integers in which the content is
/// computed, above that, so that every text the crate writes reads back
/// (`docs/process/conventions.md`, "Text form of changes of coordinates"). Checked when the crate
/// is compiled, and by a test at both sides.
pub(crate) const BASIS_VECTOR_NUMBER_BITS: u64 = 256;

const _: () = assert!(63 * LARGEST_DIMENSION as u64 <= BASIS_VECTOR_NUMBER_BITS);

/// The largest dimension of a family of groups, that of space: the families have one, two or three
/// dimensions (`GUIDE.md` §4), and every computation of the crate is in one of them. Derived from
/// the families, against whose catalogue a test checks it; the dimension that a computation
/// generic in N is checked against when the crate is compiled.
pub(crate) const LARGEST_DIMENSION: usize = 3;

/// The largest magnitude of the binary exponent of a plain number: inputs whose exponents lie from
/// −300 to 300, magnitudes from 2⁻³⁰⁰ to below 2³⁰¹ (or zero), are computed in plain `f64`, the
/// same bits as the computation on the extended exponent of `math::float` (with zero made
/// positive), and only a final division can leave the normal range. Derived from binary64 and
/// the largest dimension [`LARGEST_DIMENSION`]: a product of up to that many factors (a term of a
/// determinant) lies from 2⁻⁹⁰⁰ to below 2⁹⁰³ and is a multiple of 2⁻⁹⁵², so that a sum of up to
/// 3! such products, cancelling or not, is zero or lies from 2⁻⁹⁵² to below 2⁹⁰⁶, within the
/// normal range of 2⁻¹⁰²² to 2¹⁰²⁴; the largest exponent with that property is 323, so that 300
/// leaves a margin. Checked when the crate is compiled.
pub(crate) const PLAIN_EXPONENT: u64 = 300;

const _: () = {
    /// ⌈log₂ x⌉ for x ≥ 1.
    const fn ceil_log2(x: u64) -> u64 {
        if x <= 1 {
            0
        } else {
            (u64::BITS - (x - 1).leading_zeros()) as u64
        }
    }

    /// n!.
    const fn factorial(n: u64) -> u64 {
        let mut f = 1;
        let mut k = 2;
        while k <= n {
            f *= k;
            k += 1;
        }
        f
    }

    /// The largest rank of a tensor.
    const LARGEST_RANK: u64 = TensorRank::ALL[TensorRank::ALL.len() - 1].number() as u64;

    let d = LARGEST_DIMENSION as u64;
    // The least multiple of a product of d plain factors, 2^-(d·300 + 52), and the largest sum
    // of d! such products, below 2^(d·301 + ⌈log₂ d!⌉), lie in the normal range.
    assert!(d * PLAIN_EXPONENT + 52 < 1022);
    assert!(d * (PLAIN_EXPONENT + 1) + ceil_log2(factorial(d)) < 1024);
    // A tensor turned in plain f64, in up to `LARGEST_RANK` steps: a value falls in a step by at
    // most 2^(PLAIN_ROTATION_EXPONENT − 53), an entry and the places a sum cancels, and grows by
    // at most d·√1.1 < 2^(⌈log₂ d⌉ + 1), a sum of d products of entries at most √1.1.
    let fall = PLAIN_ROTATION_EXPONENT.unsigned_abs() as u64 + 53;
    assert!(PLAIN_EXPONENT + LARGEST_RANK * fall < 1022);
    assert!(PLAIN_EXPONENT + 1 + LARGEST_RANK * (ceil_log2(d) + 1) < 1024);
};

/// The smallest binary exponent of a non-zero entry of an orthogonal matrix by which a tensor is
/// turned in plain `f64`: with components within [`PLAIN_EXPONENT`], each of up to four steps
/// (the largest rank) multiplies by an entry of at least 2⁻¹⁰⁰, and a sum that cancels loses at
/// most 53 places, so that every value stays above 2⁻⁹¹²; the entries, at most √1.1 in magnitude,
/// keep it below 2³¹⁰. Derived from binary64, the largest dimension and the largest rank; checked
/// when the crate is compiled.
pub(crate) const PLAIN_ROTATION_EXPONENT: i32 = -100;

/// The slack of the test q³ · tolerance ≤ 1 + this, decided exactly on the binary values, that
/// decides the largest denominator q of a fraction read within a tolerance, so that a tolerance
/// meant as 1/q³ allows q although its binary value is a little above: one written as a decimal
/// (10⁻⁹ for q = 1000) or computed in binary64 as (1/q)³. A threshold derived from binary64, each
/// operation rounded to nearest, x becoming x(1 + δ) with |δ| ≤ u = 2⁻⁵³, for q ≤ 2⁵³ (exact in
/// an `f64`), where every value stays in the normal range; q³ is exact in the test:
///
/// - a tolerance t ≤ 1/q³ read into an `f64`, one rounding, is at most q⁻³(1 + u);
/// - (1/q)³ computed as i = 1/q (or 1/q written as a decimal and read), then two products, i·i·i
///   or i·(i·i) (`powi(3)`), is q⁻³(1 + δ₁)³(1 + δ₂)(1 + δ₃) ≤ q⁻³(1 + u)⁵, the error of i
///   counted three times.
///
/// So q³ times the binary value is at most (1 + u)⁵ = 1 + 5u + 10u² + 10u³ + 5u⁴ + u⁵, above
/// 1 + 4u and below 1 + 6u, as 10u² + … < u. The binary64 numbers in [1, 2) are 1 + 2ku, so
/// that the least at or above the bound is 1 + 6u = 1 + 3·`f64::EPSILON`; less does not do, as
/// i·i·i for q = 127 635 lies at about 1 + 4.47u. A test checks both forms for every q up to
/// 2000, that q, and the far side of the slack.
pub(crate) const DENOMINATOR_BOUND_SLACK: f64 = 3.0 * f64::EPSILON;

/// The largest denominator of an entry of a change of basis P read from floating point within
/// `tolerance` that is no fraction written to rounding: the largest q with
/// q³ · `tolerance` ≤ 1 + [`DENOMINATOR_BOUND_SLACK`], decided exactly on the binary values of the
/// tolerance and the bound, at most [`DENOMINATOR_CAP`]. A convention of the crate
/// (`docs/process/conventions.md`, "Changes of coordinates"): a number without a fraction (cos 30°)
/// meets one of the about 3Q²/π² fractions of a unit interval with a denominator of at most Q
/// within the tolerance with a chance of about (6/π²) · Q² · tolerance, and with Q =
/// tolerance^(−1/3) that chance is proportional to tolerance^(1/3), about 1.3 % at 10⁻⁵ (Q = 46).
pub(crate) fn largest_denominator(tolerance: f64) -> i64 {
    let (tm, te) = binary(tolerance);
    let (bm, be) = binary(1.0 + DENOMINATOR_BOUND_SLACK);
    // q³ · tm · 2^te ≤ bm · 2^be, both sides scaled to integers by the smaller exponent.
    let low = te.min(be);
    let shift = |e: i32| u32::try_from(e - low).expect("the difference of two exponents");
    let bound = BigInt::from_i64(bm).shl(shift(be));
    let allows = |q: i64| {
        let q = BigInt::from_i64(q);
        let left = q.mul(&q).mul(&q).mul(&BigInt::from_i64(tm)).shl(shift(te));
        left <= bound
    };
    // The predicate is monotonic in q.
    let (mut lo, mut hi) = (1_i64, DENOMINATOR_CAP);
    if allows(hi) {
        return hi;
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if allows(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// A cell is degenerate, and refused, where V/(abc), the volume over the product of the edge
/// lengths, is at most this; in the plane the area over ab, sin γ.
///
/// One criterion for a cell given by its parameters and for a basis, independent of the unit of the
/// lengths and of their ratios. A convention of the crate (`docs/process/conventions.md`,
/// "Tolerances").
pub const FLAT_CELL_RATIO: f64 = 1e-6;

/// The square of [`FLAT_CELL_RATIO`], the bound of the radicand
/// 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ = (V/(abc))² of a cell. Derived.
pub(crate) const FLAT_CELL_RADICAND: f64 = FLAT_CELL_RATIO * FLAT_CELL_RATIO;

/// The largest order of a group given by its operations, Cartesian or modulo the translations of
/// its lattice.
///
/// A convention of the crate (`docs/process/conventions.md`, "Bounds"): the icosahedral point
/// groups with time reversal have 240 elements, a space group in its conventional cell 192 at most
/// modulo ℤ³; in the basis of a supercell it has more.
pub const CALLER_GROUP_ORDER: usize = 240;

/// The bound of a tolerance of [`Operations`], √2/6 ≈ 0.236: a matrix lies within a smaller
/// tolerance of at most one operation of a group, of those with and of those without time reversal.
///
/// It is half of √2/3, which bounds from below the distance per entry of two operations of one time
/// reversal of a group whose rotations have order at most 6, every crystallographic group and the
/// icosahedral groups. Derived: for orthogonal A ≠ B of the group, ‖A − B‖ = ‖1 − C‖ in the
/// Frobenius norm with C = A⁻¹B, and ‖1 − C‖² = 2(N − tr C) is at least 2 for a rotation by 60° or
/// more and at least 4 for an improper C; an N × N matrix has an entry of at least its Frobenius
/// norm over N, √2/3 for N = 3 (√2/2 for N = 2, 2 for N = 1).
pub const HALF_LEAST_DISTANCE: f64 = std::f64::consts::SQRT_2 / 6.0;

/// The averaging that makes a caller's group of `order` elements of dimension `dimension` exact,
/// and the square root of its metric (with `order` 1), have settled when no entry changes by this
/// or more in a pass. A threshold of a floating-point algorithm scaled by the rounding of one
/// pass: an entry of a mean of `order` products of matrices near orthogonal ones, each a sum of
/// `dimension` terms, with the inverses by cofactors, is computed to about
/// (order + dimension)·dimension units u = 2⁻⁵³, and the threshold is twice that. No bound of the
/// change at the fixed point is derived (the averaging does not contract a perturbation by
/// conjugation), so that a test measures its margin over every group of the catalogue and the
/// icosahedral group with time reversal in random orientations: each settles in a few passes,
/// far below [`EXACT_GROUP_PASSES`].
#[allow(clippy::cast_precision_loss)]
pub(crate) fn exact_group_settled(order: usize, dimension: usize) -> f64 {
    2.0 * ((order + dimension) * dimension) as f64 * (f64::EPSILON / 2.0)
}

/// The largest number of passes of the averaging that replaces a group of Cartesian matrices by the
/// exact group near them; one that needs more is refused.
///
/// The same bound holds for the square root of its metric. A threshold of the crate
/// (`docs/process/conventions.md`, "Bounds"), whose margin over every group of the catalogue in
/// random orientations a test measures.
pub const EXACT_GROUP_PASSES: usize = 50;

/// An entry of a group made exact within this of 0, ±1/2, ±√2/2, ±√3/2 or ±1 is set to it, so
/// that exact input stays exact. A threshold of the crate (`docs/process/conventions.md`,
/// "Bounds"), whose margin over the exact groups of the catalogue in random orientations a test
/// measures; it stays small, as an entry of a group made exact from rounded input may lie that far
/// from such a value by right, and setting it would cost orthogonality.
pub(crate) const EXACT_GROUP_SNAP: f64 = 1e-12;

/// How exact the group is that replaces a group of Cartesian matrices: orthogonal and closed under
/// products to this per entry.
///
/// A threshold of the crate (`docs/process/conventions.md`, "Bounds"), whose margin over every
/// group of the catalogue in random orientations a test measures.
pub const EXACT_GROUP_RESIDUAL: f64 = 1e-9;

/// Two elements that Cartesian operations generate are taken for one operation with two errors, and
/// the operations refused, where they are closer than this many times the tolerance, at most
/// [`HALF_LEAST_DISTANCE`].
///
/// A convention of the crate (`docs/process/conventions.md`, "Bounds").
pub const NEAR_COPIES_FACTOR: f64 = 10.0;

/// Two matrices computed from an exact group of Cartesian operations stand for the same element
/// where they differ by less than this per entry.
///
/// It is the bound within which an element of such a group is described
/// ([`CartesianGroup::describe_operations`](crate::CartesianGroup::describe_operations)): an entry
/// of the projector onto the space it fixes that is below it is zero, and the trace of an element
/// lies within N times it of that of the exact operation. The two matrices are products of up to
/// [`CALLER_GROUP_ORDER`] elements each, of a group exact to [`EXACT_GROUP_RESIDUAL`]. Derived: a
/// product of two elements lies within the residual of an element per entry, so within N times it
/// in the Frobenius norm, which a factor orthogonal to the residual keeps to second order; k
/// products drift by at most k·N times the residual, two such matrices by twice that, here for k =
/// [`CALLER_GROUP_ORDER`] and N = 3, the largest dimension, so that one bound serves every
/// dimension and order.
#[allow(clippy::cast_precision_loss)]
pub const EXACT_GROUP_MATCH: f64 =
    2.0 * (CALLER_GROUP_ORDER * LARGEST_DIMENSION) as f64 * EXACT_GROUP_RESIDUAL;

/// A catalogue group turned onto a caller's group made exact matches it to this per entry, and
/// axes of the two groups are parallel, or at the same angle, to this in their dot products. A
/// threshold of the crate (`docs/process/conventions.md`, "Bounds"), whose margin over every group
/// of the catalogue in random orientations a test measures.
pub(crate) const ORIENTATION_MATCH: f64 = 1e-6;

/// The Jacobi rotations of the operator norm stop when the off-diagonal entries of `MᵀM` above the
/// diagonal sum to at most this times its diagonal. A threshold derived from binary64: a rotation
/// rounds the entries it makes zero to about u = 2⁻⁵³ times the diagonal, so that a sum below u
/// is not always reached (two equal eigenvalues, as of the difference of two rotations), and 2u
/// is. By Weyl's inequality the largest eigenvalue then lies within √2 times the sum, at most
/// 2√2·N·u of itself, as the largest eigenvalue is at least the diagonal over N: the norm, its
/// square root, is right to √2·N·u relative, a few units in the last place.
pub(crate) const JACOBI_SETTLED: f64 = f64::EPSILON;

/// The rounding error of the direction of the Cartesian image of a vector of direct or reciprocal
/// space in a lattice basis, A·u or cof(A)·h, in units of u = 2⁻⁵³ and of the condition of the
/// image ([`angle_rounding_bound`]). A convention of the crate (`docs/process/conventions.md`,
/// "Bounds"): 32, about 3.6 times what is derived for a basis whose entries are right to rounding,
/// so that it also serves a cell from its parameters.
///
/// **A basis right to rounding** (each entry within one rounding of its own value: a caller's
/// matrix, taken as rounded, and the bases of the catalogue, correctly rounded), first order, at
/// N = [`LARGEST_DIMENSION`], each term relative to the sum of the lengths of the parts:
/// - a direction, A·u = Σⱼ uⱼ aⱼ: the coefficients rounded to `f64` (1, none for an index below
///   2⁵³); the basis, whose edge then has a vector error of at most u times its length (1); the
///   sum of N products on numbers of a wide exponent (N = 3): 5 in all;
/// - a face, cof(A)·h = Σⱼ hⱼ cⱼ, the column cⱼ of the cofactors the product of the other edges
///   (their cross product in space), of length at most the product Pⱼ of their lengths: the
///   coefficients (1); the basis, as cⱼ is linear in each of the N − 1 other edges (2); the
///   cofactors, a product and a difference whose absolute terms have a length of at most √2·Pⱼ
///   (2√2); the sum of N products (3): 8.83 in all, 9 rounded up.
///
/// The direction of an image w with an error e is off by at most arcsin(|e|/|w|); with
/// |e|/|w| ≤ 9u·κ below 10⁻⁸ for every basis the crate accepts, the terms of second order and of
/// the arc sine are below 10⁻⁸ of the first-order ones and lie within the rounding up.
///
/// **A cell from its parameters** ([`CellParameters::lattice_basis`](crate::lattices::CellParameters::lattice_basis))
/// has entries that carry more than rounding (q = (cos α − cos β cos γ)/sin γ and the root of
/// sin²β − q² cancel: up to 16 roundings of the length of c at angles from 60° to 120°, over 100
/// below 1°, 10⁵ in nearly flat cells), while its metric `AᵀA` stays right to a few roundings. That
/// bounds the error of an angle by a term in the product κᵤ·κᵥ, not in their sum: no bound linear
/// in the condition holds for such a cell. The crate keeps the linear one, a convention: a
/// quadratic one would take angles for multiples over a much wider range in extreme cells, and
/// the linear one holds for every angle that symmetry fixes in an ordinary cell. Measured: no such
/// angle missed in a cell whose edges are not all within about 2° of one line (the largest error
/// 0.3 of the bound in cells whose angles lie between 1.5° and 178.5°); two directions with large
/// coefficients at 90° by their coefficients only are missed also in nearly flat cells, the first
/// at V/(abc) of about 0.016; and edges below about 10⁻³⁰⁹ have subnormal entries. In a cell whose
/// edges lie nearly on one line or nearly in one plane, or with edges below about 10⁻³⁰⁹, an angle
/// may stay as computed next to the multiple.
pub(crate) const IMAGE_ROUNDINGS: f64 = 32.0;

/// The rounding error of the angle of two unit vectors, in units of u = 2⁻⁵³, beyond that of
/// their directions ([`IMAGE_ROUNDINGS`]). A convention of the crate
/// (`docs/process/conventions.md`, "Bounds"): 64, about 2.8 times what is derived, for a cell from
/// its parameters as
/// [`IMAGE_ROUNDINGS`]. Derived from
/// binary64 to first order: each unit vector a vector divided by its norm, componentwise within 1
/// rounding, which turns it by at most u (2 for the two); the dot product of N = 3 terms (3); the
/// length of the cross product, its terms within 2 roundings of an absolute sum of length √2 (2√2)
/// and its squares, sums and root (2.5); both moving the arc tangent by at most the sum of their
/// errors over the length of (cross, dot), which is 1 to within 4u, a term of second order (8.33);
/// `atan2` of the platform's library, assumed within 2 units in the last place of an angle below π,
/// 4u each (8); and the conversion to degrees, a product with the factor 180/π, itself within
/// 0.32u, rounded once (1.32 relative, 4.15 for an angle up to π): 22.5 in all, 23 rounded up.
pub(crate) const ANGLE_ROUNDINGS: f64 = 64.0;

/// The bound in degrees of the rounding error of the angle between two vectors of direct or of
/// reciprocal space computed in floating point in a lattice basis, for the conditions of their
/// images summed: u·([`IMAGE_ROUNDINGS`]·(κᵤ + κᵥ) + [`ANGLE_ROUNDINGS`]) radians, with
/// κ = Σⱼ |uⱼ|·|aⱼ| / |Σⱼ uⱼ aⱼ| for a direction and Σⱼ |hⱼ|·Pⱼ / |Σⱼ hⱼ cⱼ| for a face (Pⱼ the
/// product of the lengths of the edges other than aⱼ, cⱼ the column of its cofactors). κ is at
/// least 1, 1 for an edge, and large where the parts nearly cancel, which the cell and the
/// vectors decide together. The length of an edge is taken by the sum of the magnitudes of its
/// entries, a bound of it at most √N times larger. An angle within the bound of a multiple of 30°
/// or 45° is that multiple ([`snapped_to_multiple`](crate::math::trig::snapped_to_multiple)).
///
/// The largest bound: κ < N^((N+1)/2) / [`FLAT_CELL_RATIO`] for every basis the crate accepts,
/// 9·10⁶ in space. For a direction, the unit edges E have a least singular value of at least
/// det E / N^((N−1)/2), and det E is above [`FLAT_CELL_RATIO`]; for a face, cof(E) = det E·E⁻ᵀ has
/// one of at least det E / √N. So no angle is moved by more than 3.7·10⁻⁶°, and a bound never
/// reaches a multiple other than the nearest.
pub(crate) fn angle_rounding_bound(conditions: f64) -> f64 {
    let u = f64::EPSILON / 2.0;
    u * IMAGE_ROUNDINGS.mul_add(conditions, ANGLE_ROUNDINGS) * DEGREES
}

/// The largest number of sweeps of the Jacobi rotations. A threshold of the crate
/// (`docs/process/conventions.md`, "Bounds"), whose margin a test measures.
pub(crate) const JACOBI_SWEEPS: usize = 50;

/// A bound of the difference per entry of a Cartesian operation of the catalogue from the exact
/// one: u = 2⁻⁵³, as each entry, of magnitude at most 1, is the correctly rounded value of the
/// exact one in ℚ(√3), within u·|x|. Derived from binary64.
pub(crate) const ROUNDED_ENTRY: f64 = f64::EPSILON / 2.0;

/// The passes of Gram–Schmidt that project a component of a tensor form out of the span of the
/// pivots before it: one, and one reorthogonalisation, both always run. For the projection
/// orthogonal to one vector, "twice is enough" is W. Kahan's algorithm with its lemma, which runs
/// the second pass only where the first one cancels (B. N. Parlett, _The Symmetric Eigenvalue
/// Problem_ (1998), § 6.9, pp. 115–116); its extension to several nearly orthonormal vectors is
/// cited there (p. 118). Derived from binary64: one pass leaves the remainder orthogonal to the
/// span only up to its rounding relative to the norm of the column, which cancellation makes large
/// where the remainder is small; the second pass removes that part. What it leaves is orthogonal to
/// working precision where the pivots are independent by far more than k·u (k the number of
/// components), so that a third pass would change the remainder by rounding only; that holds, as
/// [`form_pivot_threshold`] accepts a pivot only where its remainder exceeds 2·k·G·u, G =
/// [`CALLER_GROUP_ORDER`]. [`form_pivot_threshold`] bounds the error of the passes, each one by
/// itself.
pub(crate) const FIT_PASSES: usize = 2;

/// The threshold of the remainders of a tensor form of rank `rank` in `dimension` dimensions
/// under operations each within `deviation` per entry of an exact group of at most
/// [`CALLER_GROUP_ORDER`] elements: a component whose remainder lies above it is a pivot
/// (`docs/process/conventions.md`, "Tensors"). The remainder of a component is |P·ρ|/|ρ| for the
/// projection P onto the invariant tensors and the relation ρ that expresses the component by the
/// pivots before it, fitted by least squares; it is 0 where the component depends on them, and an
/// error E of P moves it by at most |E| to first order. Derived; the threshold bounds |E| in the
/// operator norm on the k ≤ Nⁿ components and the error of the fit, for n = `rank`,
/// N = `dimension`, u = 2⁻⁵³ and Δ = N·`deviation`, which bounds the operator norm of the
/// deviation of an operation (`deviation` is, for a caller's group, how far the exact group the
/// caller means may lie from the group made exact, `tensor::form::caller_deviation`):
///
/// - the deviation moves Rⁿ by at most (1 + Δ)ⁿ − 1 ≤ n·Δ·(1 + Δ)ⁿ⁻¹, and so the projection,
///   their mean composed with the projection onto the intrinsic symmetry;
/// - an entry of the projection is a mean over at most [`CALLER_GROUP_ORDER`] = G operations of a
///   sum over an orbit of at most n! components of a product of n entries, divided by the size of
///   the orbit, so within 2·(n + n! + G + 3)·u·(1 + Δ)ⁿ of its value, and k times that bounds the
///   operator norm of the error of the k × k matrix;
/// - the fit, Gram–Schmidt in p = [`FIT_PASSES`] passes over at most k columns of length k, of
///   norm at most (1 + Δ)ⁿ, each projection an inner product of k terms and a subtraction, adds
///   at most k·(k + 2)·u·(1 + Δ)ⁿ per pass, p·k·(k + 2)·u·(1 + Δ)ⁿ in all, while the pivots
///   before a component are independent by far more than k·u (the passes keep the basis
///   orthogonal to working precision only then).
///
/// The sum of the three is the threshold. A test measures its margins over every point group of
/// the catalogue and in random orientations.
#[allow(clippy::cast_precision_loss)]
pub(crate) fn form_pivot_threshold(deviation: f64, rank: usize, dimension: usize) -> f64 {
    let operator = dimension as f64 * deviation;
    let growth = |power: usize| (0..power).fold(1.0, |g, _| g * (1.0 + operator));
    let components = (0..rank).fold(1_usize, |k, _| k * dimension);
    let orbit = (1..=rank).product::<usize>();
    let perturbation = rank as f64 * operator * growth(rank.saturating_sub(1));
    let projection = 2 * (rank + orbit + CALLER_GROUP_ORDER + 3);
    let fit = FIT_PASSES * (components + 2);
    let rounding = growth(rank) * (components * (projection + fit)) as f64 * ROUNDED_ENTRY;
    perturbation + rounding
}

/// An entry of a tensor form of the catalogue within this of a multiple of 1/[`FORM_DENOMINATOR`]
/// is set to it, so that the forms of the point groups in their settings come out exact; the forms
/// of a caller's group keep their entries as computed. A convention of the crate
/// (`docs/process/conventions.md`, "Tensors"), whose margin over the forms of the catalogue a test
/// measures: their entries come within about 10⁻¹⁵ of such a multiple before they are set.
pub(crate) const FORM_SNAP: f64 = 1e-9;

/// The denominator of the entries of the tensor forms of the point groups in their settings:
/// they are 0, ±1/3, ±1/2, ±1 and ±2, and 6 is the least common multiple of their denominators.
/// Derived from the catalogue, against which a test checks it.
pub(crate) const FORM_DENOMINATOR: f64 = 6.0;

/// The largest order of a crystal class: `m-3m` has 48 operations.
///
/// Derived from the catalogue, against which a test checks it, as the orders of every family below.
/// They bound the operations of a site symmetry whose point group is asked
/// ([`SiteSymmetry::point_group`](crate::SiteSymmetry::point_group),
/// [`Error::OrderExceeded`](crate::Error::OrderExceeded)).
pub const CRYSTAL_CLASS_ORDER: usize = 48;

/// The largest order of a magnetic point group: the grey group `m-3m1'` has 96 operations.
pub const MAGNETIC_POINT_GROUP_ORDER: usize = 96;

/// The largest order of a plane point group: `6mm` has 12 operations.
pub const PLANE_POINT_GROUP_ORDER: usize = 12;

/// The largest number of operations of a plane group modulo the integer translations: `p6mm` has
/// 12, `c2mm` 8 with its centred copies.
pub(crate) const PLANE_GROUP_ORDER: usize = 12;

/// The largest order of a point group of one dimension: `m` has 2 operations.
pub const LINE_POINT_GROUP_ORDER: usize = 2;

/// The largest number of operations of a line group modulo the integer translations: `pm` has 2.
pub(crate) const LINE_GROUP_ORDER: usize = 2;

/// The largest number of operations of a frieze group modulo its lattice translations ℤa: `p2mm`
/// and `p2mg` have 4.
pub(crate) const FRIEZE_GROUP_ORDER: usize = 4;

/// The most symmetry elements, of every kind together, that one call lists for a box; a box that
/// meets more is refused.
///
/// A convention of the crate (`docs/process/conventions.md`, "Bounds"), so that a call takes
/// bounded memory and time: a list of 10⁶ elements, about 400 × 400 cells of `p6mm`, takes about
/// 0.2 GB in the plane and 0.3 GB in space and some seconds to compute; a box that meets more is
/// refused before its elements are listed.
pub const SYMMETRY_ELEMENT_COUNT: usize = 1_000_000;

/// The largest count that an error gives, 2⁵³ − 1; it stands for a larger one as well, and the text
/// of the error then says "at least"
/// ([`Error::SymmetryElementsExceeded`](crate::Error::SymmetryElementsExceeded)).
///
/// It is the largest integer n such that binary64 represents every integer from 0 to n + 1 exactly,
/// so that a count up to it is held exactly, and told apart from the next, by every language whose
/// numbers are binary64. Derived from the representation of numbers: the significand of binary64
/// has 53 bits.
pub const LARGEST_EXACT_COUNT: u64 = (1 << 53) - 1;

#[cfg(test)]
mod tests;

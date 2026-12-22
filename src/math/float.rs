//! Floating-point matrices and vectors.
//!
//! Every result is finite or refused, and the same bits on every platform whose `f64` arithmetic
//! is IEEE binary64 (not the extended precision of x87). The computations run on [`Ext`], a
//! floating-point number with the 53-bit significand of an `f64` and an exponent of 32 bits: each
//! operation is one IEEE operation on the significands, and rounding does not depend on the
//! exponent, so a result is the same bits as the plain `f64` computation in the same order
//! wherever that one stays within the normal range, and right where it would overflow or
//! underflow on the way. A result in the subnormal range is rounded once from the exact result of
//! its operation on the 53-bit values, as IEEE rounds that operation: each operation keeps the
//! sign of its rounding error (an exact one the sign of the errors before it, ties to even where
//! they differ), which decides a value that its rounding to 53 bits puts on the midpoint of two
//! subnormal numbers. Norms and
//! unit vectors are more accurate than the plain formula: their sums of squares are computed in
//! double-double precision. No function of a platform's library (`hypot`, `log2`, `powi`) is used.

use super::matrix::{Matrix, Ring, Vector, assert_small, cofactor, leibniz};
use crate::error::{Error, Result};
use crate::tolerances::{
    JACOBI_SETTLED, JACOBI_SWEEPS, Operations, PLAIN_EXPONENT, PLAIN_ROTATION_EXPONENT, Tolerance,
};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "floating-point arithmetic";

/// The binary exponent `e` of a finite non-zero `x`: `2^e <= |x| < 2^(e + 1)`.
#[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
fn exponent(x: f64) -> i32 {
    let bits = x.abs().to_bits();
    let biased = (bits >> 52) as i32;
    if biased == 0 {
        // Subnormal: 2⁻¹⁰⁷⁴ times the fraction.
        -1074 + 63 - bits.leading_zeros() as i32
    } else {
        biased - 1023
    }
}

/// `2^k` for `k` from -1022 to 1023, exactly.
fn pow2(k: i32) -> f64 {
    debug_assert!((-1022..=1023).contains(&k));
    f64::from_bits(u64::try_from(k + 1023).expect("biased exponent") << 52)
}

/// The `m` in `[1, 2)` (with the sign of `x`) of a finite non-zero `x = m · 2^e`, exactly.
fn mantissa(x: f64) -> f64 {
    const EXPONENT: u64 = 0x7ff << 52;
    // A subnormal number becomes normal, exactly, when multiplied by 2⁶⁴.
    let x = if x.abs() < f64::MIN_POSITIVE {
        x * pow2(64)
    } else {
        x
    };
    f64::from_bits((x.to_bits() & !EXPONENT) | (1023 << 52))
}

/// `x · 2^k` for a finite `x`, correctly rounded: exact while the result is a normal number,
/// rounded once where it is subnormal, infinite beyond `f64::MAX`.
fn scale2(x: f64, k: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let e = exponent(x);
    let m = mantissa(x);
    let t = e + k;
    if t > 1023 {
        return m * f64::INFINITY;
    }
    if t >= -1022 {
        return m * pow2(t);
    }
    if t < -1022 - 54 {
        // Below half the smallest subnormal number.
        return m * 0.0;
    }
    // m · 2⁻¹⁰²² is normal and exact; the one rounding is the last multiplication.
    m * pow2(-1022) * pow2(t + 1022)
}

/// A floating-point number `m · 2^e` with `m` zero or in `[1, 2)` in magnitude and an exponent of
/// 32 bits: the arithmetic of `f64` without its limits of range. `low` is the sign of the error of
/// the value (the exact result minus `m · 2^e`): that of the operation that gave it, or, for an
/// exact operation, the common sign of the errors of its operands; 0 where it is exact or where
/// those signs differ. It rounds the value once into the subnormal range.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ext {
    m: f64,
    e: i32,
    low: i8,
}

impl PartialEq for Ext {
    /// Equal values; the rounding errors behind them do not count.
    fn eq(&self, other: &Self) -> bool {
        (self.m, self.e) == (other.m, other.e)
    }
}

/// The sign of a finite `x`: -1, 0 or 1.
fn sign(x: f64) -> i8 {
    i8::from(x > 0.0) - i8::from(x < 0.0)
}

/// The sign of the error of an exact operation on two rounded operands, from the signs `a` and
/// `b` of the errors they add to it: the one that is not zero, their common sign, or 0 where they
/// differ.
fn carried(a: i8, b: i8) -> i8 {
    if a == 0 || a == b {
        b
    } else if b == 0 {
        a
    } else {
        0
    }
}

impl Ext {
    pub(crate) const ZERO: Self = Self {
        m: 0.0,
        e: 0,
        low: 0,
    };
    pub(crate) const ONE: Self = Self {
        m: 1.0,
        e: 0,
        low: 0,
    };

    /// The value of a finite `x`, exactly.
    pub(crate) fn new(x: f64) -> Self {
        debug_assert!(x.is_finite());
        if x == 0.0 {
            Self::ZERO
        } else {
            Self {
                m: mantissa(x),
                e: exponent(x),
                low: 0,
            }
        }
    }

    /// `s · 2^e` for a finite `s` (the result of an operation on significands), normalised, with
    /// the sign `low` of its rounding error.
    fn normalised(s: f64, e: i32, low: i8) -> Self {
        if s == 0.0 {
            // An exact zero; a sum or product that rounds to zero does not occur on significands.
            Self::ZERO
        } else {
            Self {
                m: mantissa(s),
                e: e + exponent(s),
                low,
            }
        }
    }

    pub(crate) fn is_zero(self) -> bool {
        self.m == 0.0
    }

    pub(crate) fn is_negative(self) -> bool {
        self.m < 0.0
    }

    /// The correctly rounded product.
    pub(crate) fn mul(self, other: Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::ZERO;
        }
        let p = self.m * other.m;
        let low = match sign(self.m.mul_add(other.m, -p)) {
            // Exact: the errors of the operands, each times the other operand, carry over.
            0 => carried(self.low * sign(other.m), other.low * sign(self.m)),
            rounded => rounded,
        };
        Self::normalised(p, self.e + other.e, low)
    }

    /// The correctly rounded quotient; `other` is not zero.
    pub(crate) fn div(self, other: Self) -> Self {
        debug_assert!(!other.is_zero());
        if self.is_zero() {
            return Self::ZERO;
        }
        let q = self.m / other.m;
        // The exact remainder a − q·b has the sign of the error of q times that of b.
        let r = (-q).mul_add(other.m, self.m);
        let low = match sign(r) * sign(other.m) {
            // Exact: an error of the dividend carries over, one of the divisor with the
            // opposite sign.
            0 => carried(self.low * sign(other.m), -other.low * sign(self.m)),
            rounded => rounded,
        };
        Self::normalised(q, self.e - other.e, low)
    }

    /// The correctly rounded sum: the smaller operand is aligned to the larger by an exact power of
    /// two, or, more than 60 binary places below it, cannot change it.
    pub(crate) fn add(self, other: Self) -> Self {
        if self.is_zero() {
            return other;
        }
        if other.is_zero() {
            return self;
        }
        let (big, small) = if self.e >= other.e {
            (self, other)
        } else {
            (other, self)
        };
        let d = big.e - small.e;
        if d > 60 {
            // Below half a unit of the last place of the larger one: the sum rounds to it.
            return Self {
                low: sign(small.m),
                ..big
            };
        }
        // Exact: a significand moved by at most 60 places stays a normal number.
        let (s, error) = two_sum(big.m, scale2(small.m, -d));
        let low = match sign(error) {
            // Exact: the errors of the operands carry over.
            0 => carried(big.low, small.low),
            rounded => rounded,
        };
        Self::normalised(s, big.e, low)
    }

    pub(crate) fn neg(self) -> Self {
        Self {
            m: -self.m,
            e: self.e,
            low: -self.low,
        }
    }

    pub(crate) fn sub(self, other: Self) -> Self {
        self.add(other.neg())
    }

    pub(crate) fn abs(self) -> Self {
        if self.is_negative() { self.neg() } else { self }
    }

    /// The nearest `f64`, rounded once: as [`scale2`] where the value is normal or beyond, and
    /// onto the subnormal grid from the exact value where it is subnormal.
    fn rounded(self) -> f64 {
        if self.e >= -1022 {
            return scale2(self.m, self.e.min(2000));
        }
        if self.e < -1022 - 54 {
            // Below half the least subnormal number.
            return self.m * 0.0;
        }
        // In units of 2⁻¹⁰⁷⁴, below 2⁵²: exact, and so are its integer part and fraction.
        let x = scale2(self.m.abs(), self.e + 1074);
        let whole = x.floor();
        let fraction = x - whole;
        let low = if self.is_negative() {
            -self.low
        } else {
            self.low
        };
        // A count of units of 2⁻¹⁰⁷⁴ up to 2⁵², which are the bits of the subnormal number (or
        // of 2⁻¹⁰²² for 2⁵²).
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let whole_units = whole as u64;
        // The fraction is exact, so that a tie is exactly one half.
        #[allow(clippy::float_cmp)]
        let tie = fraction == 0.5;
        let up = fraction > 0.5 || (tie && (low > 0 || (low == 0 && whole_units & 1 == 1)));
        let units = whole_units + u64::from(up);
        let y = f64::from_bits(units);
        if self.is_negative() { -y } else { y }
    }

    /// Whether `|self| < |other|`.
    pub(crate) fn abs_lt(self, other: Self) -> bool {
        match (self.is_zero(), other.is_zero()) {
            (_, true) => false,
            (true, false) => true,
            _ => (self.e, self.m.abs()) < (other.e, other.m.abs()),
        }
    }

    /// The nearest `f64`, refused beyond `f64::MAX` or where a non-zero value underflows to zero.
    pub(crate) fn to_f64(self, operation: &'static str) -> Result<f64> {
        if self.is_zero() {
            return Ok(0.0);
        }
        let y = self.rounded();
        if y.is_finite() && y != 0.0 {
            Ok(y)
        } else {
            Err(Error::OutOfRange { operation })
        }
    }

    /// The nearest `f64`, zero where the value underflows and infinite beyond `f64::MAX`: for a
    /// measure compared with a tolerance, or a component of a unit vector.
    pub(crate) fn to_f64_saturating(self) -> f64 {
        if self.is_zero() {
            0.0
        } else {
            self.rounded() + 0.0
        }
    }
}

/// The unit vector of `v`, with each component rounded (zero below the subnormal range).
pub(crate) fn unit_ext<const N: usize>(
    v: [Ext; N],
    operation: &'static str,
) -> Result<Vector<f64, N>> {
    unit_and_norm_ext(v, operation).map(|(unit, _)| unit)
}

/// The unit vector of `v`, as [`unit_ext`] gives it, and the norm of `v` it is divided by.
pub(crate) fn unit_and_norm_ext<const N: usize>(
    v: [Ext; N],
    operation: &'static str,
) -> Result<(Vector<f64, N>, Ext)> {
    let n = norm_ext(&v);
    if n.is_zero() {
        return Err(Error::ZeroVector { operation });
    }
    // Each component divided by the norm from its exact value, so that a subnormal one is rounded
    // once.
    Ok((Vector::new(v.map(|x| x.div(n).to_f64_saturating())), n))
}

/// The norm of `v`, by which [`unit_ext`] divides: zero for the zero vector.
fn norm_ext<const N: usize>(v: &[Ext; N]) -> Ext {
    scaled_by_largest(v).map_or(Ext::ZERO, |(w, e)| Ext::normalised(hypot_scaled(&w), e, 0))
}

/// The components divided by the power of two of the largest one, so that they lie in `(-2, 2)`,
/// with that exponent; `None` for the zero vector. A component more than 2¹⁰⁷⁴ times smaller than
/// the largest becomes zero, as its square cannot change a norm.
fn scaled_by_largest<const N: usize>(v: &[Ext; N]) -> Option<([f64; N], i32)> {
    let e = v.iter().filter(|x| !x.is_zero()).map(|x| x.e).max()?;
    Some((
        v.map(|x| {
            if x.is_zero() {
                0.0
            } else {
                scale2(x.m, (x.e - e).max(-2000))
            }
        }),
        e,
    ))
}

/// `a + b` as the rounded sum and its exact error.
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// `sqrt(Σ w_i²)` for components of magnitude below 2: the sum of squares in double-double
/// precision (each square and its exact error by a fused multiply-add, which is correctly rounded
/// on every platform) and the square root corrected once, so that the result is the correctly
/// rounded norm except in rare cases near the midpoint of two doubles.
fn hypot_scaled(w: &[f64]) -> f64 {
    hypot_scaled_with_error(w).0
}

/// [`hypot_scaled`] with the sign of its rounding error, as the double-double sum of squares
/// tells it: the sign of `Σ w_i² − n²`.
fn hypot_scaled_with_error(w: &[f64]) -> (f64, i8) {
    let (mut hi, mut lo) = (0.0_f64, 0.0_f64);
    for &x in w {
        let p = x * x;
        let e = x.mul_add(x, -p);
        let (s, t) = two_sum(hi, p);
        hi = s;
        lo += t + e;
    }
    let (s, t) = two_sum(hi, lo);
    let n = s.sqrt();
    if n == 0.0 {
        return (0.0, 0);
    }
    let r = (-n).mul_add(n, s) + t;
    let n = n + r / (2.0 * n);
    (n, sign((-n).mul_add(n, s) + t))
}

/// The exact values of finite entries; an error for one that is not.
pub(crate) fn ext<const N: usize>(values: &[f64; N], operation: &'static str) -> Result<[Ext; N]> {
    if values.iter().all(|x| x.is_finite()) {
        Ok(values.map(Ext::new))
    } else {
        Err(Error::NotFinite { operation })
    }
}

/// `Σ a_i · b_i` in order.
pub(crate) fn dot_ext<const N: usize>(a: &[Ext; N], b: &[Ext; N]) -> Ext {
    a.iter()
        .zip(b)
        .fold(Ext::ZERO, |sum, (&x, &y)| sum.add(x.mul(y)))
}

impl Ring for Ext {
    fn zero() -> Self {
        Self::ZERO
    }
    fn one() -> Self {
        Self::ONE
    }
    fn plus(&self, other: &Self) -> Self {
        self.add(*other)
    }
    fn minus(&self, other: &Self) -> Self {
        self.sub(*other)
    }
    fn times(&self, other: &Self) -> Self {
        self.mul(*other)
    }
    fn negated(&self) -> Self {
        self.neg()
    }
}

/// `|a - b|` of finite numbers, rounded once: infinite beyond `f64::MAX`.
fn difference(a: f64, b: f64) -> f64 {
    if plain(&[a, b]) {
        // A difference of two plain numbers is zero or normal.
        (a - b).abs()
    } else {
        Ext::new(a).sub(Ext::new(b)).abs().to_f64_saturating()
    }
}

/// The largest `|a_i - b_i|`, `NaN` if a value is not finite, infinite beyond `f64::MAX`.
fn deviation<'a>(pairs: impl Iterator<Item = (&'a f64, &'a f64)>) -> f64 {
    let mut d = 0.0_f64;
    for (&a, &b) in pairs {
        if !a.is_finite() || !b.is_finite() {
            return f64::NAN;
        }
        d = d.max(difference(a, b));
    }
    d
}

/// The largest `|a_i - b_i|` if every value is finite and it is below `bound`, the same as
/// [`deviation`] then; it stops at the first pair that shows otherwise.
fn deviation_below<'a>(pairs: impl Iterator<Item = (&'a f64, &'a f64)>, bound: f64) -> Option<f64> {
    let mut d = 0.0_f64;
    for (&a, &b) in pairs {
        if !a.is_finite() || !b.is_finite() {
            return None;
        }
        d = d.max(difference(a, b));
        if d >= bound {
            return None;
        }
    }
    (d < bound).then_some(d)
}

fn plain<'a>(values: impl IntoIterator<Item = &'a f64>) -> bool {
    // The biased exponent of a normal number; that of a subnormal number (0) and of one that is
    // not finite (2047) lie outside the range.
    const BIASED: std::ops::RangeInclusive<u64> = (1023 - PLAIN_EXPONENT)..=(1023 + PLAIN_EXPONENT);
    values
        .into_iter()
        .all(|&x| x == 0.0 || BIASED.contains(&((x.to_bits() >> 52) & 0x7ff)))
}

/// A sum or a difference of two numbers, computed on [`Ext`] or, where both are plain, in `f64`.
#[derive(Clone, Copy)]
enum Combine {
    Add,
    Sub,
}

impl Combine {
    fn ext(self, a: Ext, b: Ext) -> Ext {
        match self {
            Self::Add => a.add(b),
            Self::Sub => a.sub(b),
        }
    }

    /// A sum or difference of plain numbers is zero or normal, so the plain computation is the
    /// same bits as the one on [`Ext`] (with zero made positive).
    fn plain(self, a: f64, b: f64) -> f64 {
        match self {
            Self::Add => a + b + 0.0,
            Self::Sub => a - b + 0.0,
        }
    }
}

/// The quotient of the plain computation, if it is in the normal range: zero only for a zero
/// numerator, so that a quotient that underflows to zero is left to the computation on [`Ext`].
fn plain_quotient(numerator: f64, denominator: f64) -> Option<f64> {
    let q = numerator / denominator;
    (numerator == 0.0 || q.is_normal()).then_some(q + 0.0)
}

fn dot_plain<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    a.iter().zip(b).fold(0.0, |s, (x, y)| s + x * y)
}

/// The components of a tensor of rank `rank` in N dimensions (N^rank, the first index the slowest)
/// in the frame of the orthogonal matrix `m`, times `sign`: `t′_{i…} = sign · Σ m_{ia} … t_{a…}`,
/// contracted one index after the other, each step `m_{a0} c_0 + m_{a1} c_1 + …` in order.
/// Computed on [`Ext`] where a value on the way could leave the normal range.
pub(crate) fn transform_tensor<const N: usize>(
    components: &[f64],
    m: &[[f64; N]; N],
    rank: usize,
    sign: f64,
    operation: &'static str,
) -> Result<Box<[f64]>> {
    let dim = components.len();
    let power = |k: usize| N.pow(u32::try_from(k).expect("a rank of at most 4"));
    debug_assert_eq!(dim, power(rank));
    let entries_plain = m
        .iter()
        .flatten()
        .all(|&x| x == 0.0 || (x.is_finite() && exponent(x) >= PLAIN_ROTATION_EXPONENT));
    if entries_plain && plain(components) {
        let mut current: Vec<f64> = components.to_vec();
        for k in 0..rank {
            let stride = power(rank - 1 - k);
            current = (0..dim)
                .map(|flat| {
                    let a = flat / stride % N;
                    let base = flat - a * stride;
                    (1..N).fold(m[a][0] * current[base], |sum, j| {
                        sum + m[a][j] * current[base + j * stride]
                    })
                })
                .collect();
        }
        return Ok(current.into_iter().map(|x| sign * x + 0.0).collect());
    }
    if !components.iter().all(|x| x.is_finite()) {
        return Err(Error::NotFinite { operation });
    }
    let r: [[Ext; N]; N] = m.map(|row| row.map(Ext::new));
    let mut current: Vec<Ext> = components.iter().map(|&x| Ext::new(x)).collect();
    for k in 0..rank {
        let stride = power(rank - 1 - k);
        current = (0..dim)
            .map(|flat| {
                let a = flat / stride % N;
                let base = flat - a * stride;
                (1..N).fold(r[a][0].mul(current[base]), |sum, j| {
                    sum.add(r[a][j].mul(current[base + j * stride]))
                })
            })
            .collect();
    }
    let s = Ext::new(sign);
    current
        .into_iter()
        .map(|x| x.mul(s).to_f64(operation))
        .collect()
}

/// The mean of finite numbers v₁, …, vₖ (k ≥ 1): `v₁ + ((v₂ − v₁) + … + (vₖ − v₁)) / k` in this
/// order, set within the least and the greatest of them where rounding has carried it past one,
/// so that numbers that are all equal give themselves and the mean of finite numbers is finite. A
/// mean in the subnormal range is rounded once, and one below it becomes zero: it is a component
/// of a tensor projected onto its intrinsic symmetry, a result that is rounded, not refused.
/// Computed in `f64` where every number is plain: each is then zero or a multiple of 2⁻³⁵², and so
/// is every difference and sum on the way, below 2³³⁴ in magnitude, and the quotient and the result
/// are zero or between 2⁻⁴³⁶ and 2³³⁵, all in the normal range, the same bits as on [`Ext`], on
/// which it is computed otherwise.
pub(crate) fn mean(values: &[f64]) -> f64 {
    let (&first, rest) = values
        .split_first()
        .expect("a mean is taken of at least one number");
    let lowest = rest.iter().fold(first, |m, &v| m.min(v));
    let highest = rest.iter().fold(first, |m, &v| m.max(v));
    let m = if plain(values) {
        mean_plain(first, rest)
    } else {
        mean_ext(first, rest)
    };
    m.clamp(lowest, highest) + 0.0
}

/// The number of values of a mean, with the first.
fn count_of(rest: &[f64]) -> f64 {
    f64::from(u32::try_from(rest.len() + 1).expect("a mean of fewer than 2³² numbers"))
}

/// The formula of [`mean`] in `f64`, before it is set within the numbers.
fn mean_plain(first: f64, rest: &[f64]) -> f64 {
    let sum = rest.iter().fold(0.0, |s, &v| s + (v - first));
    first + sum / count_of(rest) + 0.0
}

/// The formula of [`mean`] on [`Ext`], before it is set within the numbers: zero below the
/// subnormal range, infinite beyond `f64::MAX`.
fn mean_ext(first: f64, rest: &[f64]) -> f64 {
    let a = Ext::new(first);
    let sum = rest
        .iter()
        .fold(Ext::ZERO, |s, &v| s.add(Ext::new(v).sub(a)));
    a.add(sum.div(Ext::new(count_of(rest)))).to_f64_saturating()
}

impl<const N: usize> Vector<f64, N> {
    /// Whether every component is finite.
    #[must_use]
    pub fn is_finite(&self) -> bool {
        self.components().iter().all(|x| x.is_finite())
    }

    /// The length of the vector, √(Σ xᵢ²).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] for a length
    /// above `f64::MAX`, or one that is not zero and rounds to zero.
    // The sum of squares is in double-double precision, so that the length is correctly rounded
    // except in rare cases near the midpoint of two doubles.
    pub fn norm(&self) -> Result<f64> {
        crate::error::named("Vector::norm", || {
            let operation = OPERATION;
            let x = ext(self.components(), operation)?;
            let Some((w, e)) = scaled_by_largest(&x) else {
                return Ok(0.0);
            };
            let (n, low) = hypot_scaled_with_error(&w);
            Ext::normalised(n, e, low).to_f64(operation)
        })
    }

    /// The unit vector in the direction of the vector.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for the zero vector; [`Error::NotFinite`] for a component that is not
    /// finite.
    // With the norm before its rounding to `f64`; a component below the smallest subnormal number
    // becomes zero, as it is below 1 by far.
    pub fn normalised(&self) -> Result<Self> {
        crate::error::named("Vector::normalised", || {
            let operation = OPERATION;
            unit_ext(ext(self.components(), operation)?, operation)
        })
    }

    /// The dot product `Σ a_i · b_i`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when the
    /// product exceeds `f64::MAX` or a non-zero product underflows to zero.
    pub fn dot(&self, other: &Self) -> Result<f64> {
        crate::error::named("Vector::dot", || {
            let operation = OPERATION;
            self.dot_with(other, operation, Rounding::Refused(operation))
        })
    }

    fn dot_with(&self, other: &Self, operation: &'static str, rounding: Rounding) -> Result<f64> {
        if plain(self.components()) && plain(other.components()) {
            return Ok(dot_plain(self.components(), other.components()) + 0.0);
        }
        rounding.to_f64(dot_ext(
            &ext(self.components(), operation)?,
            &ext(other.components(), operation)?,
        ))
    }

    /// The sum.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX` or a non-zero component underflows to zero.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::checked_add", || {
            let operation = OPERATION;
            self.zip_with(other, Combine::Add, operation, Rounding::Refused(operation))
        })
    }

    /// The difference.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX` or a non-zero component underflows to zero.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::checked_sub", || {
            let operation = OPERATION;
            self.zip_with(other, Combine::Sub, operation, Rounding::Refused(operation))
        })
    }

    /// The vector times `factor`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a number that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX` or a non-zero component underflows to zero.
    pub fn checked_scale(&self, factor: f64) -> Result<Self> {
        crate::error::named("Vector::checked_scale", || {
            let operation = OPERATION;
            self.scale_with(factor, operation, Rounding::Refused(operation))
        })
    }

    fn scale_with(&self, factor: f64, operation: &'static str, rounding: Rounding) -> Result<Self> {
        if plain(self.components()) && plain(&[factor]) {
            // A product of two plain numbers is zero or normal.
            return Ok(self.map(|x| x * factor + 0.0));
        }
        let f = ext(&[factor], operation)?[0];
        let x = ext(self.components(), operation)?;
        let mut out = [0.0; N];
        for (o, c) in out.iter_mut().zip(x) {
            *o = rounding.to_f64(c.mul(f))?;
        }
        Ok(Self::new(out))
    }

    fn zip_with(
        &self,
        other: &Self,
        f: Combine,
        operation: &'static str,
        rounding: Rounding,
    ) -> Result<Self> {
        if plain(self.components()) && plain(other.components()) {
            return Ok(Self::new(std::array::from_fn(|i| {
                f.plain(self[i], other[i])
            })));
        }
        let (a, b) = (
            ext(self.components(), operation)?,
            ext(other.components(), operation)?,
        );
        let mut out = [0.0; N];
        for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
            *o = rounding.to_f64(f.ext(x, y))?;
        }
        Ok(Self::new(out))
    }

    /// The largest magnitude of the difference of two components at the same place: `NaN` where a
    /// component is not finite, infinite where the difference exceeds `f64::MAX`.
    #[must_use]
    pub fn max_deviation(&self, other: &Self) -> f64 {
        deviation(self.components().iter().zip(other.components()))
    }
}

impl<const N: usize> std::ops::Neg for Vector<f64, N> {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(|x| -x)
    }
}

impl Vector<f64, 3> {
    /// The cross product.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX` or a non-zero component underflows to zero.
    pub fn cross(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::cross", || {
            let operation = OPERATION;
            if plain(self.components()) && plain(other.components()) {
                let (a, b) = (self, other);
                return Ok(Self::new([
                    a[1] * b[2] - a[2] * b[1] + 0.0,
                    a[2] * b[0] - a[0] * b[2] + 0.0,
                    a[0] * b[1] - a[1] * b[0] + 0.0,
                ]));
            }
            let (a, b) = (
                ext(self.components(), operation)?,
                ext(other.components(), operation)?,
            );
            let c = [
                a[1].mul(b[2]).sub(a[2].mul(b[1])),
                a[2].mul(b[0]).sub(a[0].mul(b[2])),
                a[0].mul(b[1]).sub(a[1].mul(b[0])),
            ];
            let mut out = [0.0; 3];
            for (o, x) in out.iter_mut().zip(c) {
                *o = x.to_f64(operation)?;
            }
            Ok(Self::new(out))
        })
    }
}

impl<const N: usize> Matrix<f64, N> {
    /// Whether every entry is finite.
    #[must_use]
    pub fn is_finite(&self) -> bool {
        self.rows().iter().flatten().all(|x| x.is_finite())
    }

    fn ext_rows(&self, operation: &'static str) -> Result<[[Ext; N]; N]> {
        let mut out = [[Ext::ZERO; N]; N];
        for (row, o) in self.rows().iter().zip(&mut out) {
            *o = ext(row, operation)?;
        }
        Ok(out)
    }

    /// The product `self · other`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when an entry
    /// exceeds `f64::MAX` or a non-zero entry underflows to zero.
    pub fn checked_mul(&self, other: &Self) -> Result<Self> {
        crate::error::named("Matrix::checked_mul", || {
            let operation = OPERATION;
            self.mul_with(other, operation, Rounding::Refused(operation))
        })
    }

    fn mul_with(&self, other: &Self, operation: &'static str, rounding: Rounding) -> Result<Self> {
        if plain(self.rows().iter().flatten()) && plain(other.rows().iter().flatten()) {
            return Ok(self.product_plain(other));
        }
        let (a, b) = (self.ext_rows(operation)?, other.ext_rows(operation)?);
        let mut out = [[0.0; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                let column: [Ext; N] = std::array::from_fn(|k| b[k][j]);
                *entry = rounding.to_f64(dot_ext(&a[i], &column))?;
            }
        }
        Ok(Self::new(out))
    }

    /// The image `self · v`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX` or a non-zero component underflows to zero.
    pub fn checked_apply(&self, v: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        crate::error::named("Matrix::checked_apply", || {
            let operation = OPERATION;
            self.apply_with(v, operation, Rounding::Refused(operation))
        })
    }

    fn apply_with(
        &self,
        v: &Vector<f64, N>,
        operation: &'static str,
        rounding: Rounding,
    ) -> Result<Vector<f64, N>> {
        if plain(self.rows().iter().flatten()) && plain(v.components()) {
            return Ok(self.image_plain(v));
        }
        let (a, x) = (self.ext_rows(operation)?, ext(v.components(), operation)?);
        let mut out = [0.0; N];
        for (o, row) in out.iter_mut().zip(&a) {
            *o = rounding.to_f64(dot_ext(row, &x))?;
        }
        Ok(Vector::new(out))
    }

    /// The sum.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when an entry
    /// exceeds `f64::MAX` or a non-zero entry underflows to zero.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        crate::error::named("Matrix::checked_add", || {
            let operation = OPERATION;
            self.rows_with(
                |a, b| a.zip_with(b, Combine::Add, operation, Rounding::Refused(operation)),
                other,
            )
        })
    }

    /// Each row of the result from the rows of `self` and `other`.
    fn rows_with(
        &self,
        f: impl Fn(&Vector<f64, N>, &Vector<f64, N>) -> Result<Vector<f64, N>>,
        other: &Self,
    ) -> Result<Self> {
        let mut out = [[0.0; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            *row = *f(&self.row(i), &other.row(i))?.components();
        }
        Ok(Self::new(out))
    }

    /// The difference.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when an entry
    /// exceeds `f64::MAX` or a non-zero entry underflows to zero.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        crate::error::named("Matrix::checked_sub", || {
            let operation = OPERATION;
            self.rows_with(
                |a, b| a.zip_with(b, Combine::Sub, operation, Rounding::Refused(operation)),
                other,
            )
        })
    }

    /// The matrix times `factor`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a number that is not finite; [`Error::OutOfRange`] when an entry
    /// exceeds `f64::MAX` or a non-zero entry underflows to zero.
    pub fn checked_scale(&self, factor: f64) -> Result<Self> {
        crate::error::named("Matrix::checked_scale", || {
            let operation = OPERATION;
            self.rows_with(
                |a, _| a.scale_with(factor, operation, Rounding::Refused(operation)),
                self,
            )
        })
    }

    /// The determinant.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when the
    /// determinant exceeds `f64::MAX` or a non-zero determinant underflows to zero.
    // By the Leibniz formula, in a fixed order.
    pub fn det(&self) -> Result<f64> {
        crate::error::named("Matrix::det", || {
            self.det_with(Rounding::Refused("determinant"))
        })
    }

    fn det_with(&self, rounding: Rounding) -> Result<f64> {
        assert_small::<N>();
        if plain(self.rows().iter().flatten()) {
            return Ok(leibniz(N, |r, c| self.rows()[r][c]) + 0.0);
        }
        let a = self.ext_rows("determinant")?;
        rounding.to_f64(leibniz(N, |r, c| a[r][c]))
    }

    /// The inverse.
    ///
    /// Only a determinant of zero is refused: the inverse of a matrix that is nearly singular is
    /// given with its large rounding errors.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::Singular`] for a zero
    /// determinant; [`Error::OutOfRange`] when an entry exceeds `f64::MAX` or a non-zero entry
    /// underflows to zero.
    // `C_ji / det` for the cofactors `C`. Whether the matrix is conditioned well enough for its
    // purpose is judged where that purpose is known.
    pub fn inverse(&self) -> Result<Self> {
        crate::error::named("Matrix::inverse", || {
            self.inverse_with(Rounding::Refused("matrix inverse"))
        })
    }

    fn inverse_with(&self, rounding: Rounding) -> Result<Self> {
        assert_small::<N>();
        if plain(self.rows().iter().flatten()) {
            let rows = self.rows();
            let d = leibniz(N, |r, c| rows[r][c]);
            if d == 0.0 {
                return Err(Error::Singular {
                    operation: OPERATION,
                });
            }
            let inv: [[Option<f64>; N]; N] = std::array::from_fn(|i| {
                std::array::from_fn(|j| plain_quotient(cofactor(N, j, i, |r, c| rows[r][c]), d))
            });
            if inv.iter().flatten().all(Option::is_some) {
                return Ok(Self::new(inv.map(|row| row.map(|x| x.unwrap_or(0.0)))));
            }
        }
        self.inverse_ext(rounding)
    }

    fn inverse_ext(&self, rounding: Rounding) -> Result<Self> {
        let operation = OPERATION;
        let a = self.ext_rows(operation)?;
        let d = leibniz(N, |r, c| a[r][c]);
        if d.is_zero() {
            return Err(Error::Singular { operation });
        }
        let mut out = [[0.0; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                *entry = rounding.to_f64(cofactor(N, j, i, |r, c| a[r][c]).div(d))?;
            }
        }
        Ok(Self::new(out))
    }

    /// The trace.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when the trace
    /// exceeds `f64::MAX` or a non-zero trace underflows to zero.
    pub fn trace(&self) -> Result<f64> {
        crate::error::named("Matrix::trace", || {
            self.trace_with(Rounding::Refused("trace"))
        })
    }

    fn trace_with(&self, rounding: Rounding) -> Result<f64> {
        if plain(self.rows().iter().flatten()) {
            return Ok((0..N).fold(0.0, |t, i| t + self[(i, i)]) + 0.0);
        }
        let a = self.ext_rows("trace")?;
        rounding.to_f64((0..N).fold(Ext::ZERO, |t, i| t.add(a[i][i])))
    }

    /// The largest magnitude of the difference of two entries at the same place: `NaN` where an
    /// entry is not finite, infinite where the difference exceeds `f64::MAX`.
    #[must_use]
    pub fn max_deviation(&self, other: &Self) -> f64 {
        deviation(
            self.rows()
                .iter()
                .flatten()
                .zip(other.rows().iter().flatten()),
        )
    }

    /// The largest difference of an entry, as [`max_deviation`](Self::max_deviation), if it is
    /// below `bound`; `None` otherwise or if an entry is not finite. It stops at the first entry
    /// that differs by `bound` or more.
    pub(crate) fn max_deviation_below(&self, other: &Self, bound: f64) -> Option<f64> {
        deviation_below(
            self.rows()
                .iter()
                .flatten()
                .zip(other.rows().iter().flatten()),
            bound,
        )
    }

    /// Whether every entry differs from that of `other` by less than 10⁻⁵
    /// ([`EPSILON`](crate::EPSILON)); false where an entry is not finite.
    #[must_use]
    pub fn approx_eq(&self, other: &Self) -> bool {
        self.approx_eq_with(other, Tolerance::default())
    }

    /// Whether every entry differs from that of `other` by less than the tolerance; false where an
    /// entry is not finite.
    #[must_use]
    pub fn approx_eq_with(&self, other: &Self, tolerance: Tolerance<Operations>) -> bool {
        self.max_deviation(other) < tolerance.value()
    }

    /// How far the matrix M is from an orthogonal one: the largest entry of `|MᵀM − 1|`, 0 for an
    /// orthogonal matrix, to rounding.
    ///
    /// `NaN` where an entry is not finite, infinite where the deviation exceeds `f64::MAX`.
    #[must_use]
    pub fn orthogonality_deviation(&self) -> f64 {
        if plain(self.rows().iter().flatten()) {
            let mut d = 0.0_f64;
            for i in 0..N {
                for j in 0..N {
                    let x: f64 = (0..N).fold(0.0, |s, k| s + self[(k, i)] * self[(k, j)]);
                    d = d.max((x - if i == j { 1.0 } else { 0.0 }).abs());
                }
            }
            return d;
        }
        let Ok(a) = self.ext_rows(OPERATION) else {
            return f64::NAN;
        };
        let mut d = Ext::ZERO;
        for i in 0..N {
            for j in 0..N {
                let column_i: [Ext; N] = std::array::from_fn(|k| a[k][i]);
                let column_j: [Ext; N] = std::array::from_fn(|k| a[k][j]);
                let mut x = dot_ext(&column_i, &column_j);
                if i == j {
                    x = x.sub(Ext::ONE);
                }
                if d.abs_lt(x) {
                    d = x.abs();
                }
            }
        }
        d.to_f64_saturating()
    }
}

impl<const N: usize> std::ops::Neg for Matrix<f64, N> {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(|x| -x)
    }
}

/// What becomes of a result that `f64` cannot hold.
#[derive(Clone, Copy)]
enum Rounding {
    /// It is refused, with the operation named.
    Refused(&'static str),
    /// It is rounded: zero below the subnormal range, infinite above `f64::MAX`.
    Rounded,
}

impl Rounding {
    fn to_f64(self, x: Ext) -> Result<f64> {
        match self {
            Self::Refused(operation) => x.to_f64(operation),
            Self::Rounded => Ok(x.to_f64_saturating()),
        }
    }
}

/// The operations of the Cartesian layer, on matrices of the size of orthogonal ones (orthogonal
/// matrices with rounding errors, their products, means and differences) and on vectors of the
/// size of unit vectors, whose results are compared with a tolerance or are components of unit
/// vectors: a value below the subnormal range is rounded to zero and one above `f64::MAX` to
/// infinity, instead of being refused. On such operands no result exceeds `f64::MAX`; where a
/// near-singular inverse would, the infinite entries reach only measures compared with a
/// tolerance, which refuse them. Each is computed as its checked counterpart, the same bits
/// wherever that one gives a result; operands that are not finite give the plain `f64`
/// computation.
impl<const N: usize> Matrix<f64, N> {
    fn product_plain(&self, other: &Self) -> Self {
        let columns = other.transpose();
        Self::new(std::array::from_fn(|i| {
            std::array::from_fn(|j| dot_plain(&self.rows()[i], &columns.rows()[j]) + 0.0)
        }))
    }

    fn image_plain(&self, v: &Vector<f64, N>) -> Vector<f64, N> {
        Vector::new(std::array::from_fn(|i| {
            dot_plain(&self.rows()[i], v.components()) + 0.0
        }))
    }

    /// The product `self · other`, as [`checked_mul`](Self::checked_mul), rounded.
    pub(crate) fn rounded_mul(&self, other: &Self) -> Self {
        self.mul_with(other, "matrix product", Rounding::Rounded)
            .unwrap_or_else(|_| self.product_plain(other))
    }

    /// The image `self · v`, as [`checked_apply`](Self::checked_apply), rounded.
    pub(crate) fn rounded_apply(&self, v: &Vector<f64, N>) -> Vector<f64, N> {
        self.apply_with(v, "matrix application", Rounding::Rounded)
            .unwrap_or_else(|_| self.image_plain(v))
    }

    /// The sum, as [`checked_add`](Self::checked_add), rounded.
    pub(crate) fn rounded_add(&self, other: &Self) -> Self {
        let operation = "matrix addition";
        self.rows_with(
            |a, b| a.zip_with(b, Combine::Add, operation, Rounding::Rounded),
            other,
        )
        .unwrap_or_else(|_| {
            Self::new(std::array::from_fn(|i| {
                std::array::from_fn(|j| self[(i, j)] + other[(i, j)])
            }))
        })
    }

    /// The difference, as [`checked_sub`](Self::checked_sub), rounded.
    pub(crate) fn rounded_sub(&self, other: &Self) -> Self {
        let operation = "matrix subtraction";
        self.rows_with(
            |a, b| a.zip_with(b, Combine::Sub, operation, Rounding::Rounded),
            other,
        )
        .unwrap_or_else(|_| {
            Self::new(std::array::from_fn(|i| {
                std::array::from_fn(|j| self[(i, j)] - other[(i, j)])
            }))
        })
    }

    /// The matrix times `factor`, as [`checked_scale`](Self::checked_scale), rounded.
    pub(crate) fn rounded_scale(&self, factor: f64) -> Self {
        let operation = "matrix scaling";
        self.rows_with(
            |a, _| a.scale_with(factor, operation, Rounding::Rounded),
            self,
        )
        .unwrap_or_else(|_| self.map(|x| x * factor))
    }

    /// The determinant, as [`det`](Self::det), rounded.
    pub(crate) fn rounded_det(&self) -> f64 {
        self.det_with(Rounding::Rounded)
            .unwrap_or_else(|_| leibniz(N, |r, c| self.rows()[r][c]) + 0.0)
    }

    /// The trace, as [`trace`](Self::trace), rounded.
    pub(crate) fn rounded_trace(&self) -> f64 {
        self.trace_with(Rounding::Rounded)
            .unwrap_or_else(|_| (0..N).fold(0.0, |t, i| t + self[(i, i)]) + 0.0)
    }

    /// The inverse, as [`inverse`](Self::inverse), rounded.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::Singular`] for a zero
    /// determinant.
    pub(crate) fn rounded_inverse(&self) -> Result<Self> {
        self.inverse_with(Rounding::Rounded)
    }

    /// The largest singular value ‖M‖₂: the square root of the largest eigenvalue of `MᵀM`, by
    /// Jacobi rotations over the pairs of rows and columns in order, until the off-diagonal entries
    /// sum to at most [`JACOBI_SETTLED`] times the diagonal ones. The matrix is first scaled by
    /// the power of two that brings its largest entry into [1, 2) and the norm scaled back once,
    /// so that the result is that of the plain computation wherever it stays in the normal range
    /// and is rounded once where it does not. `NaN` for an entry that is not a number, infinite
    /// for an infinite one.
    pub(crate) fn operator_norm(&self) -> f64 {
        self.operator_norm_and_sweeps().0
    }

    /// The operator norm and the number of sweeps of Jacobi rotations it took.
    pub(crate) fn operator_norm_and_sweeps(&self) -> (f64, usize) {
        let entries = || self.rows().iter().flatten();
        if entries().any(|x| x.is_nan()) {
            return (f64::NAN, 0);
        }
        if entries().any(|x| x.is_infinite()) {
            return (f64::INFINITY, 0);
        }
        let Some(e) = entries().filter(|&&x| x != 0.0).map(|&x| exponent(x)).max() else {
            return (0.0, 0);
        };
        let m = self.map(|x| scale2(x, -e));
        let mut a = *m.transpose().rounded_mul(&m).rows();
        let mut sweeps = 0;
        for _ in 0..JACOBI_SWEEPS {
            // The entries above the diagonal, row by row.
            let off = a.iter().enumerate().fold(0.0, |s, (p, row)| {
                row[p + 1..].iter().fold(s, |s, x| s + x.abs())
            });
            let diagonal = (0..N).fold(0.0, |s, i| s + a[i][i].abs());
            if off == 0.0 || off <= JACOBI_SETTLED * diagonal {
                break;
            }
            sweeps += 1;
            for p in 0..N {
                for q in p + 1..N {
                    if a[p][q] == 0.0 {
                        continue;
                    }
                    let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                    let sign = if theta < 0.0 { -1.0 } else { 1.0 };
                    let t = sign / (theta.abs() + (theta * theta + 1.0).sqrt());
                    let c = 1.0 / (t * t + 1.0).sqrt();
                    let s = t * c;
                    for row in &mut a {
                        let (akp, akq) = (row[p], row[q]);
                        row[p] = c * akp - s * akq;
                        row[q] = s * akp + c * akq;
                    }
                    for k in 0..N {
                        let (apk, aqk) = (a[p][k], a[q][k]);
                        a[p][k] = c * apk - s * aqk;
                        a[q][k] = s * apk + c * aqk;
                    }
                }
            }
        }
        let largest = (0..N).fold(0.0_f64, |x, i| x.max(a[i][i]));
        (scale2(largest.sqrt(), e), sweeps)
    }
}

impl<const N: usize> Vector<f64, N> {
    /// The dot product, as [`dot`](Self::dot), rounded.
    pub(crate) fn rounded_dot(&self, other: &Self) -> f64 {
        self.dot_with(other, "dot product", Rounding::Rounded)
            .unwrap_or_else(|_| dot_plain(self.components(), other.components()) + 0.0)
    }

    /// The difference, as [`checked_sub`](Self::checked_sub), rounded.
    pub(crate) fn rounded_sub(&self, other: &Self) -> Self {
        self.zip_with(other, Combine::Sub, "vector subtraction", Rounding::Rounded)
            .unwrap_or_else(|_| Self::new(std::array::from_fn(|i| self[i] - other[i])))
    }

    /// The vector times `factor`, as [`checked_scale`](Self::checked_scale), rounded.
    pub(crate) fn rounded_scale(&self, factor: f64) -> Self {
        self.scale_with(factor, "vector scaling", Rounding::Rounded)
            .unwrap_or_else(|_| self.map(|x| x * factor))
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the results are exact
mod tests {
    use super::*;

    #[test]
    fn exponents_and_powers_of_two_are_exact() {
        for (x, e) in [
            (1.0, 0),
            (1.5, 0),
            (2.0, 1),
            (0.75, -1),
            (f64::MAX, 1023),
            (f64::MIN_POSITIVE, -1022),
            (f64::from_bits(1), -1074),
            (f64::from_bits(3), -1073),
        ] {
            assert_eq!(exponent(x), e, "{x:e}");
            assert_eq!(exponent(-x), e);
        }
        assert_eq!(scale2(3.0, -1074), f64::from_bits(3));
        assert_eq!(mantissa(f64::MAX), 2.0 - f64::EPSILON);
        assert_eq!(mantissa(-f64::from_bits(3)), -1.5);
        assert_eq!(scale2(f64::MAX, -1023), 2.0 - f64::EPSILON);
        // One rounding into the subnormal range: 1.5 · 2⁻¹⁰⁷⁴ rounds to even, 2⁻¹⁰⁷³.
        assert_eq!(scale2(1.5, -1074), f64::from_bits(2));
        assert_eq!(scale2(1.25, -1074), f64::from_bits(1));
        assert_eq!(scale2(1.0, -1076), 0.0);
        assert_eq!(scale2(1.0, 1024), f64::INFINITY);
        assert_eq!(scale2(-f64::from_bits(1), 1074), -1.0);
        assert_eq!(scale2(f64::from_bits(1), 2097), pow2(1023));
        assert_eq!(scale2(1.5, 1023), 1.5 * pow2(1023));
    }

    #[test]
    fn a_number_is_plain_where_its_exponent_is_from_minus_300_to_300() {
        let by_exponent = |x: f64| x == 0.0 || (x.is_finite() && exponent(x).abs() <= 300);
        let below_one = 2.0 - pow2(-52);
        for (x, expected) in [
            (0.0, true),
            (-0.0, true),
            (pow2(-300), true),
            (-pow2(-300), true),
            (below_one * pow2(-301), false),
            (below_one * pow2(300), true),
            (pow2(301), false),
            (f64::from_bits(1), false),
            (f64::MIN_POSITIVE, false),
            (f64::INFINITY, false),
            (f64::NEG_INFINITY, false),
            (f64::NAN, false),
        ] {
            assert_eq!(plain(&[x]), expected, "{x:e}");
            assert_eq!(by_exponent(x), expected, "{x:e}");
        }
    }

    #[test]
    fn sums_differences_and_multiples_of_plain_numbers_have_a_positive_zero() {
        let v = Vector::new([-0.0, 0.0, 1.5]);
        let bits = |v: Vector<f64, 3>| v.components().map(f64::to_bits);
        let zero = 0.0_f64.to_bits();
        assert_eq!(bits(v.checked_add(&v).unwrap())[0], zero);
        assert_eq!(bits(v.checked_sub(&-v).unwrap())[0], zero);
        assert_eq!(bits(v.checked_sub(&v).unwrap()), [zero; 3]);
        assert_eq!(bits(v.checked_add(&-v).unwrap()), [zero; 3]);
        assert_eq!(bits(v.checked_scale(-2.0).unwrap())[..2], [zero; 2]);
    }

    #[test]
    fn the_deviation_below_a_bound_is_the_deviation_where_it_is_below() {
        let a = Matrix::new([[1.0, 0.5], [0.25, -1.0]]);
        let b = Matrix::new([[1.0, 0.75], [0.25, -1.0]]);
        assert_eq!(a.max_deviation(&b), 0.25);
        assert_eq!(a.max_deviation_below(&b, 0.5), Some(0.25));
        assert_eq!(a.max_deviation_below(&b, 0.25), None);
        assert_eq!(a.max_deviation_below(&a, f64::MIN_POSITIVE), Some(0.0));
        // A value that is not finite after the bound is reached, and before it.
        let c = Matrix::new([[1.0, 0.75], [f64::NAN, -1.0]]);
        assert_eq!(a.max_deviation_below(&c, 0.1), None);
        assert_eq!(a.max_deviation_below(&c, 1.0), None);
        assert!(a.max_deviation(&c).is_nan());
        // Beyond the plain range: the difference is that of the computation on Ext.
        let tiny = Matrix::new([[f64::from_bits(3), 0.0], [0.0, 0.0]]);
        let zero = Matrix::zero();
        assert_eq!(
            tiny.max_deviation_below(&zero, 1.0),
            Some(f64::from_bits(3))
        );
        let huge = Matrix::new([[f64::MAX, 0.0], [0.0, 0.0]]);
        assert_eq!(huge.max_deviation(&-huge), f64::INFINITY);
        assert_eq!(huge.max_deviation_below(&-huge, f64::MAX), None);
    }

    #[test]
    fn the_plain_and_the_extended_path_agree_where_both_apply() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[allow(clippy::cast_precision_loss)]
            let m = 1.0 + (state >> 12) as f64 / (1_u64 << 52) as f64;
            let e = i32::try_from(state % 601).unwrap() - 300;
            let sign = if state & 2 == 0 { 1.0 } else { -1.0 };
            if state.is_multiple_of(7) {
                0.0
            } else {
                sign * scale2(m, e)
            }
        };
        let mut inverses = 0;
        for _ in 0..20_000 {
            let m: Matrix<f64, 3> =
                Matrix::new(std::array::from_fn(|_| std::array::from_fn(|_| next())));
            let v: Vector<f64, 3> = Vector::new(std::array::from_fn(|_| next()));
            assert!(plain(m.rows().iter().flatten()) && plain(v.components()));
            let a = m.ext_rows("determinant").unwrap();
            assert_eq!(
                m.det(),
                leibniz(3, |r, c| a[r][c]).to_f64("determinant"),
                "{m:?}"
            );
            let w: Vector<f64, 3> = Vector::new(std::array::from_fn(|_| next()));
            let factor = next();
            let (x, y) = (
                ext(v.components(), "").unwrap(),
                ext(w.components(), "").unwrap(),
            );
            let f = ext(&[factor], "").unwrap()[0];
            for i in 0..3 {
                assert_eq!(
                    v.checked_add(&w).unwrap()[i].to_bits(),
                    x[i].add(y[i]).to_f64("").unwrap().to_bits()
                );
                assert_eq!(
                    v.checked_sub(&w).unwrap()[i].to_bits(),
                    x[i].sub(y[i]).to_f64("").unwrap().to_bits()
                );
                assert_eq!(
                    v.checked_scale(factor).unwrap()[i].to_bits(),
                    x[i].mul(f).to_f64("").unwrap().to_bits()
                );
            }
            let largest = (0..3).fold(Ext::ZERO, |d, i| {
                let e = x[i].sub(y[i]).abs();
                if d.abs_lt(e) { e } else { d }
            });
            assert_eq!(v.max_deviation(&w), largest.to_f64("").unwrap());
            let bound = next().abs();
            let d = m.max_deviation(&m.map(|x| x * factor));
            assert_eq!(
                m.max_deviation_below(&m.map(|x| x * factor), bound),
                (d < bound).then_some(d)
            );
            // Exact cancellation, and a difference of one unit in the last place.
            let near = v.map(|x| {
                if x == 0.0 {
                    x
                } else {
                    f64::from_bits(x.to_bits() + 1)
                }
            });
            for (a, b) in [(v, v), (v, -v), (v, near)] {
                let (x, y) = (
                    ext(a.components(), "").unwrap(),
                    ext(b.components(), "").unwrap(),
                );
                let (sum, difference) = (a.checked_add(&b).unwrap(), a.checked_sub(&b).unwrap());
                for i in 0..3 {
                    assert_eq!(
                        sum[i].to_bits(),
                        x[i].add(y[i]).to_f64("").unwrap().to_bits()
                    );
                    assert_eq!(
                        difference[i].to_bits(),
                        x[i].sub(y[i]).to_f64("").unwrap().to_bits()
                    );
                }
            }
            if let Ok(inv) = m.inverse() {
                inverses += 1;
                assert_eq!(
                    Ok(inv),
                    m.inverse_ext(Rounding::Refused("matrix inverse")),
                    "{m:?}"
                );
            }
        }
        assert!(inverses > 1000, "{inverses}");
    }

    #[test]
    fn an_exact_operation_keeps_the_sign_of_the_error_before_it() {
        // x · y ≈ 1.5 · 2⁻¹⁰⁷⁴, just below: rounded to 53 bits it is the midpoint; an exact
        // operation after it (a sum with 2⁻¹⁰⁷⁰, a product with 1) must not send it to even.
        let x = 3.0 * f64::from(1_u32 << 27 | 1) * pow2(-600);
        let y = f64::from((1_u32 << 27) - 1) * pow2(-529);
        let z = f64::from_bits(16);
        let dot = Vector::new([x, 1.0, 0.0]).dot(&Vector::new([y, z, 0.0]));
        assert_eq!(dot, Ok(x * y + z));
        assert_eq!(dot, Ok(f64::from_bits(17)));
        let diagonal = Matrix::new([[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(diagonal.det(), Ok(f64::from_bits(1)));
        let m = Matrix::new([[x, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(
            m.checked_apply(&Vector::new([y, z, 0.0])).map(|v| v[0]),
            Ok(f64::from_bits(17))
        );
        // A product with −1 and a quotient by 1 keep it too.
        let p = Ext::new(x).mul(Ext::new(y));
        assert_eq!(
            p.mul(Ext::new(-1.0)).to_f64_saturating(),
            -f64::from_bits(1)
        );
        assert_eq!(p.div(Ext::new(1.0)).to_f64_saturating(), f64::from_bits(1));
    }

    #[test]
    fn a_subnormal_component_of_a_unit_vector_is_rounded_once() {
        let v = [
            2.550_747_155_455_628e60,
            2.615_306_767_986_563_8e60,
            1.190_808_145_034_356_4e-259,
        ];
        let unit = Vector::new(v).normalised().unwrap();
        let n = Vector::new(v).norm().unwrap();
        assert_eq!(unit[2], v[2] / n);
        assert_eq!(unit[2].to_bits(), 6597);
    }

    #[test]
    fn a_result_in_the_subnormal_range_is_rounded_once_as_ieee_rounds_it() {
        // x · y = 3 (2⁵⁴ - 1) · 2⁻¹¹²⁹ ≈ 1.5 · 2⁻¹⁰⁷⁴: rounded to 53 bits it would be a tie on
        // the subnormal grid and go to even (2⁻¹⁰⁷³); IEEE rounds the exact product once
        // (2⁻¹⁰⁷⁴), and so does the crate.
        let x = 3.0 * f64::from(1_u32 << 27 | 1) * pow2(-600);
        let y = f64::from((1_u32 << 27) - 1) * pow2(-529);
        let v = Vector::new([x, 0.0, 0.0]);
        assert_eq!(v.dot(&Vector::new([y, 0.0, 0.0])), Ok(f64::from_bits(1)));
        assert_eq!((x * y).to_bits(), 1);
        // Products, quotients and sums whose results are subnormal are the bits of IEEE's.
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |lo: i32, hi: i32| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_wrap)]
            let m = 1.0 + (state >> 11) as f64 / (1_u64 << 53) as f64;
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
            let k = lo + ((state >> 3) % u64::from(u32::try_from(hi - lo).unwrap())) as i32;
            let s = if state & 1 == 0 { 1.0 } else { -1.0 };
            s * m * pow2(k)
        };
        for _ in 0..20_000 {
            let (a, b) = (next(-600, -470), next(-600, -470));
            let p = Ext::new(a).mul(Ext::new(b));
            assert_eq!(
                p.to_f64_saturating().to_bits(),
                (a * b + 0.0).to_bits(),
                "{a:e} {b:e}"
            );
            let c = next(-1000, -900);
            let d = next(100, 180);
            let quotient = Ext::new(c).div(Ext::new(d));
            assert_eq!(
                quotient.to_f64_saturating().to_bits(),
                (c / d + 0.0).to_bits(),
                "{c:e} {d:e}"
            );
            // A sum of normal numbers rounds to a subnormal one exactly; the crate agrees.
            let (e, f) = (next(-1022, -1020), next(-1022, -1020));
            let sum = Ext::new(e).add(Ext::new(f));
            assert_eq!(
                sum.to_f64_saturating().to_bits(),
                (e + f + 0.0).to_bits(),
                "{e:e} {f:e}"
            );
        }
    }

    #[test]
    fn norms_and_unit_vectors_are_exact_where_the_values_are() {
        // The hexagonal edge (-1/2, √3/2): the plain sqrt(Σ x²) is 1 - 2⁻⁵³, the norm is 1.
        let b = Vector::new([-0.5, 3.0_f64.sqrt() / 2.0, 0.0]);
        assert_eq!(b.norm(), Ok(1.0));
        assert_eq!(Vector::new([0.6, 0.8]).norm(), Ok(1.0));
        assert_eq!(Vector::new([3.0, 4.0, 0.0]).norm(), Ok(5.0));
        assert_eq!(Vector::new([2.0, 3.0, 6.0]).norm(), Ok(7.0));
        let big = scale2(3.0, 1000);
        assert_eq!(
            Vector::new([big, scale2(4.0, 1000)]).norm(),
            Ok(scale2(5.0, 1000))
        );
        assert_eq!(
            Vector::new([f64::from_bits(3), f64::from_bits(4)]).norm(),
            Ok(f64::from_bits(5))
        );
        assert!(matches!(
            Vector::new([f64::MAX, f64::MAX]).norm(),
            Err(Error::OutOfRange { .. })
        ));
        assert_eq!(
            Vector::new([0.0, -3.0, 4.0]).normalised(),
            Ok(Vector::new([0.0, -0.6, 0.8]))
        );
        assert!(matches!(
            Vector::new([0.0, -0.0]).normalised(),
            Err(Error::ZeroVector { .. })
        ));
        assert!(matches!(
            Vector::new([f64::NAN, 1.0]).normalised(),
            Err(Error::NotFinite { .. })
        ));
        let n = Vector::new([-0.0, 1e-300]).normalised().unwrap();
        assert_eq!(n[0].to_bits(), 0.0_f64.to_bits(), "no negative zero");
    }

    #[test]
    fn determinants_and_inverses_scale_by_powers_of_two() {
        let m = Matrix::new([[2.0, -1.0, 3.0], [1.0, 4.0, 0.0], [5.0, 0.0, 1.0]]);
        assert_eq!(m.det(), Ok(-51.0));
        let big = m.map(|x| scale2(x, 1000));
        assert!(matches!(big.det(), Err(Error::OutOfRange { .. })));
        let tiny = m.map(|x| scale2(x, -340));
        assert_eq!(tiny.det(), Ok(scale2(-51.0, -1020)));
        let inv = m.inverse().unwrap();
        assert!(m.checked_mul(&inv).unwrap().approx_eq(&Matrix::identity()));
        let inv_big = m.map(|x| scale2(x, 1000)).inverse().unwrap();
        assert_eq!(inv_big, inv.map(|x| scale2(x, -1000)));
        assert!(matches!(
            Matrix::new([[1.0, 2.0], [2.0, 4.0]]).inverse(),
            Err(Error::Singular { .. })
        ));
        assert!(matches!(
            Matrix::new([[1.0, f64::INFINITY], [0.0, 1.0]]).det(),
            Err(Error::NotFinite { .. })
        ));
        let rotation = Matrix::new([[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(rotation.orthogonality_deviation(), 0.0);
        assert_eq!(rotation.inverse(), Ok(rotation.transpose()));
    }

    /// The rounded operations give the results of the checked ones where those succeed, and zero
    /// where a non-zero result falls below the subnormal range.
    fn rounded_agree<const N: usize>(a: Matrix<f64, N>, b: Matrix<f64, N>, v: Vector<f64, N>) {
        assert_eq!(Ok(a.rounded_mul(&b)), a.checked_mul(&b));
        assert_eq!(Ok(a.rounded_apply(&v)), a.checked_apply(&v));
        assert_eq!(Ok(a.rounded_add(&b)), a.checked_add(&b));
        assert_eq!(Ok(a.rounded_sub(&b)), a.checked_sub(&b));
        assert_eq!(Ok(a.rounded_scale(0.3)), a.checked_scale(0.3));
        assert_eq!(Ok(a.rounded_det()), a.det());
        assert_eq!(Ok(a.rounded_trace()), a.trace());
        assert_eq!(a.rounded_inverse(), a.inverse());
        assert_eq!(Ok(v.rounded_dot(&v)), v.dot(&v));
        assert_eq!(Ok(v.rounded_sub(&a.row(0))), v.checked_sub(&a.row(0)));
        assert_eq!(Ok(v.rounded_scale(-2.5)), v.checked_scale(-2.5));
        // Scaled by 10⁻²⁰⁰, products fall below the subnormal range and become zero.
        let tiny = a.rounded_scale(1e-200);
        assert!(tiny.checked_mul(&tiny).is_err());
        assert!(tiny.rounded_mul(&tiny).is_zero());
        let w = v.rounded_scale(1e-200);
        assert!(w.dot(&w).is_err());
        assert_eq!(w.rounded_dot(&w), 0.0);
        assert!(tiny.rounded_apply(&w).is_zero());
        if N > 1 {
            assert_eq!(tiny.rounded_det(), 0.0);
        }
    }

    #[test]
    fn the_rounded_operations_agree_with_the_checked_ones_in_every_dimension() {
        rounded_agree(
            Matrix::new([[0.6]]),
            Matrix::new([[-1.5]]),
            Vector::new([0.25]),
        );
        rounded_agree(
            Matrix::new([[0.6, -0.8], [0.8, 0.6]]),
            Matrix::new([[0.5, 1.5], [-2.0, 0.25]]),
            Vector::new([0.1, -0.7]),
        );
        rounded_agree(
            Matrix::new([[0.6, -0.8, 0.1], [0.8, 0.6, 0.0], [0.3, 0.0, 1.0]]),
            Matrix::new([[0.5, 1.5, 0.0], [-2.0, 0.25, 1.0], [0.0, 0.5, -1.0]]),
            Vector::new([0.1, -0.7, 0.3]),
        );
        // Subnormal results are rounded once, as the checked ones are.
        let x = Matrix::new([[1e-160, 0.0], [0.0, 1.0]]);
        assert_eq!(Ok(x.rounded_mul(&x)), x.checked_mul(&x));
        assert!(x.rounded_mul(&x)[(0, 0)] > 0.0);
        assert!(matches!(
            Matrix::new([[1.0, 2.0], [2.0, 4.0]]).rounded_inverse(),
            Err(Error::Singular { .. })
        ));
    }

    #[test]
    fn the_operator_norm_is_the_largest_singular_value_in_every_dimension() {
        assert_eq!(Matrix::new([[-3.0]]).operator_norm(), 3.0);
        assert_eq!(Matrix::new([[0.0, 2.0], [-1.0, 0.0]]).operator_norm(), 2.0);
        let rotation = Matrix::new([[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(rotation.rounded_scale(5.0).operator_norm(), 5.0);
        // A rank-1 matrix u vᵀ has the norm |u|·|v|: (3, 4)·(1, 0) → 5.
        let outer = Matrix::new([[3.0, 0.0], [4.0, 0.0]]);
        assert!((outer.operator_norm() - 5.0).abs() < 1e-15);
        let general = Matrix::new([[1.0, 2.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.5]]);
        // ‖[[1, 2], [0, 1]]‖₂ = 1 + √2.
        assert!((general.operator_norm() - (1.0 + 2.0_f64.sqrt())).abs() < 1e-14);
        // Scaled by a power of two at either end of the range, the norm scales exactly.
        for k in [-1060, -600, 600, 1000] {
            let scaled = general.map(|x| scale2(x, k));
            assert_eq!(
                scaled.operator_norm(),
                scale2(general.operator_norm(), k),
                "{k}"
            );
        }
        assert_eq!(Matrix::<f64, 3>::zero().operator_norm(), 0.0);
        assert!(Matrix::new([[f64::NAN]]).operator_norm().is_nan());
        assert_eq!(
            Matrix::new([[f64::INFINITY, 0.0], [0.0, 1.0]]).operator_norm(),
            f64::INFINITY
        );
    }

    #[test]
    fn a_mean_is_the_same_bits_on_both_paths_and_scales_by_powers_of_two() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for i in 0..20_000 {
            let mut random = || {
                let s = next();
                #[allow(clippy::cast_precision_loss)]
                let m = 1.0 + (s >> 12) as f64 / (1_u64 << 52) as f64;
                let e = i32::try_from(s % 601).unwrap() - 300;
                let sign = if s & 2 == 0 { 1.0 } else { -1.0 };
                (s, sign * scale2(m, e))
            };
            // Numbers close to one another, as the members of an orbit of a rotated tensor, or
            // apart, with zeros and opposite signs among them.
            let (s, base) = random();
            let values: Vec<f64> = (0..=i % 12)
                .map(|_| {
                    let (t, x) = random();
                    match t % 4 {
                        0 => 0.0,
                        1 => x,
                        2 => -base,
                        _ => f64::from_bits(base.to_bits() + (t >> 60)),
                    }
                })
                .chain(std::iter::once(base + f64::from(u8::from(s & 1 == 0))))
                .collect();
            assert!(plain(&values));
            let (&first, rest) = values.split_first().unwrap();
            let on_ext = mean_ext(first, rest);
            assert_eq!(
                mean_plain(first, rest).to_bits(),
                on_ext.to_bits(),
                "{values:?}"
            );
            let m = mean(&values);
            assert!(values.iter().any(|&v| v <= m) && values.iter().any(|&v| v >= m));
            // Off the plain path, scaled by a power of two while the results stay normal.
            for k in [700, -700] {
                let scaled: Vec<f64> = values.iter().map(|&v| scale2(v, k)).collect();
                assert!(!plain(&scaled));
                assert_eq!(mean(&scaled), scale2(m, k), "{values:?} {k}");
            }
        }
    }

    #[test]
    fn a_mean_of_equal_numbers_is_the_number_and_a_mean_of_finite_numbers_is_finite() {
        let tiny = f64::from_bits(1);
        for x in [
            1.1,
            -0.7,
            3e-300,
            f64::MAX,
            -f64::MAX,
            tiny,
            f64::MIN_POSITIVE,
        ] {
            for k in 1..=12 {
                assert_eq!(mean(&vec![x; k]), x, "{x:e} {k}");
            }
        }
        // A sum beyond f64::MAX on the way to a mean that is not.
        let below = f64::MAX.next_down();
        let m = mean(&[f64::MAX, below, f64::MAX, below]);
        assert!(m == f64::MAX || m == below);
        assert_eq!(mean(&[f64::MAX, -f64::MAX]), 0.0);
        assert_eq!(mean(&[-f64::MAX, -f64::MAX, -below]), -f64::MAX);
        // The subnormal range: rounded once, as IEEE rounds the quotient; below it, zero, and
        // 1.5 · 2⁻¹⁰⁷⁴ (a tie) to even.
        assert_eq!(mean(&[f64::from_bits(3), tiny]), f64::from_bits(2));
        assert_eq!(mean(&[tiny, 0.0]).to_bits(), 0);
        assert_eq!(mean(&[0.0, -tiny]).to_bits(), 0);
        assert_eq!(mean(&[tiny, tiny, 0.0, 0.0, 0.0]).to_bits(), 0);
        assert_eq!(mean(&[f64::from_bits(2), tiny]), f64::from_bits(2));
        assert_eq!(mean(&[tiny, -tiny]), 0.0);
        // Zero is positive.
        assert_eq!(mean(&[-0.0, -0.0]).to_bits(), 0);
        assert_eq!(mean(&[-1.0, 1.0]).to_bits(), 0);
    }
}

//! Exact rational arithmetic for coordinate transformations, cell changes, and affine operations.

use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::gcd_u128;
use crate::tolerances::MAX_FRACTION_DEPTH;

/// Exact rational number `num / den` reduced to lowest terms with `den > 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Rational {
    num: i64,
    den: i64,
}

impl Rational {
    /// Zero (`0 / 1`).
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// One (`1 / 1`).
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Constructs `num / den` reduced to lowest terms with a positive denominator.
    pub fn new(num: i64, den: i64) -> Result<Self> {
        if den == 0 {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                "Denominator must not be 0",
            ));
        }
        Self::from_i128(i128::from(num), i128::from(den))
    }

    /// Constructs from `i128` numerator/denominator, reducing before checking `i64` bounds.
    pub fn from_i128(mut num: i128, mut den: i128) -> Result<Self> {
        if den == 0 {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                "Denominator must not be 0",
            ));
        }
        if den < 0 {
            num = -num;
            den = -den;
        }
        let g = i128::try_from(gcd_u128(num.unsigned_abs(), den.unsigned_abs())).map_err(|_| {
            SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                "Rational reduction exceeds integer bounds",
            )
        })?;
        let r_num = i64::try_from(num / g).map_err(|_| {
            SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                "Rational numerator exceeds 64-bit integer bounds",
            )
        })?;
        let r_den = i64::try_from(den / g).map_err(|_| {
            SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                "Rational denominator exceeds 64-bit integer bounds",
            )
        })?;
        Ok(Self {
            num: r_num,
            den: r_den,
        })
    }

    /// Integer `n / 1`.
    #[inline]
    #[must_use]
    pub const fn from_int(n: i64) -> Self {
        Self { num: n, den: 1 }
    }

    #[inline]
    #[must_use]
    pub const fn num(self) -> i64 {
        self.num
    }

    #[inline]
    #[must_use]
    pub const fn den(self) -> i64 {
        self.den
    }

    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    #[inline]
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.den == 1
    }

    /// Converts to the nearest `f64` (normalizing `-0.0` to `0.0`).
    #[inline]
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn to_f64(self) -> f64 {
        if self.num == 0 {
            0.0
        } else {
            (self.num as f64) / (self.den as f64)
        }
    }

    /// Checked addition using `i128` cross-products before reduction.
    pub fn checked_add(self, rhs: Self) -> Result<Self> {
        let num =
            i128::from(self.num) * i128::from(rhs.den) + i128::from(rhs.num) * i128::from(self.den);
        let den = i128::from(self.den) * i128::from(rhs.den);
        Self::from_i128(num, den)
    }

    /// Checked subtraction using `i128` cross-products before reduction.
    pub fn checked_sub(self, rhs: Self) -> Result<Self> {
        let num =
            i128::from(self.num) * i128::from(rhs.den) - i128::from(rhs.num) * i128::from(self.den);
        let den = i128::from(self.den) * i128::from(rhs.den);
        Self::from_i128(num, den)
    }

    /// Checked multiplication using `i128` intermediates before reduction.
    pub fn checked_mul(self, rhs: Self) -> Result<Self> {
        let num = i128::from(self.num) * i128::from(rhs.num);
        let den = i128::from(self.den) * i128::from(rhs.den);
        Self::from_i128(num, den)
    }

    /// Checked division `self / rhs`.
    pub fn checked_div(self, rhs: Self) -> Result<Self> {
        if rhs.num == 0 {
            return Err(SymcrysError::new(
                ErrorKind::InvalidGeometry,
                "Division by zero rational",
            ));
        }
        let num = i128::from(self.num) * i128::from(rhs.den);
        let den = i128::from(self.den) * i128::from(rhs.num);
        Self::from_i128(num, den)
    }

    /// Checked negation `-self`.
    pub fn checked_neg(self) -> Result<Self> {
        Self::from_i128(-i128::from(self.num), i128::from(self.den))
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

impl Add for Rational {
    type Output = Result<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        self.checked_add(rhs)
    }
}

impl Sub for Rational {
    type Output = Result<Self>;
    fn sub(self, rhs: Self) -> Self::Output {
        self.checked_sub(rhs)
    }
}

impl Mul for Rational {
    type Output = Result<Self>;
    fn mul(self, rhs: Self) -> Self::Output {
        self.checked_mul(rhs)
    }
}

impl Neg for Rational {
    type Output = Result<Self>;
    fn neg(self) -> Self::Output {
        self.checked_neg()
    }
}

fn simplest_in_interval(
    lo: f64,
    hi: f64,
    depth: usize,
    orig: f64,
    tol: f64,
    what: &str,
) -> Result<Rational> {
    if lo < 0.0 && hi > 0.0 {
        return Ok(Rational::ZERO);
    }
    if hi <= 0.0 {
        return simplest_in_interval(-hi, -lo, depth, orig, tol, what)?.checked_neg();
    }
    if depth > MAX_FRACTION_DEPTH {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("The {what} {orig} has no fraction within {tol}"),
        ));
    }
    let f_float = lo.floor();
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    if f_float + 1.0 < hi {
        let val = f_float + 1.0;
        if val.abs() > (i64::MAX as f64) {
            return Err(SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                format!("The {what} {orig} exceeds integer bounds"),
            ));
        }
        return Ok(Rational::from_int(val as i64));
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    if f_float.abs() > (i64::MAX as f64) {
        return Err(SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("The {what} {orig} exceeds integer bounds"),
        ));
    }
    #[allow(clippy::cast_possible_truncation)]
    let f_int = f_float as i64;
    let next_lo = 1.0 / (hi - f_float);
    let next_hi = if lo.to_bits() == f_float.to_bits() {
        f64::INFINITY
    } else {
        1.0 / (lo - f_float)
    };
    let inner = simplest_in_interval(next_lo, next_hi, depth + 1, orig, tol, what)?;
    let recip = Rational::new(inner.den(), inner.num())?;
    Rational::from_int(f_int).checked_add(recip)
}

/// Simplest fraction (smallest denominator) strictly within `tolerance` of `value`, found via the
/// Stern–Brocot tree.
pub(crate) fn simplest_fraction(value: f64, tolerance: f64, what: &str) -> Result<Rational> {
    if !value.is_finite() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("The {what} must be a finite number, not {value}"),
        ));
    }
    simplest_in_interval(
        value - tolerance,
        value + tolerance,
        0,
        value,
        tolerance,
        what,
    )
}

/// Multiplies two 3×3 rational matrices.
pub(crate) fn mat3_mul(a: [[Rational; 3]; 3], b: [[Rational; 3]; 3]) -> Result<[[Rational; 3]; 3]> {
    let mut out = [[Rational::ZERO; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut sum = Rational::ZERO;
            for k in 0..3 {
                sum = sum.checked_add(a[i][k].checked_mul(b[k][j])?)?;
            }
            out[i][j] = sum;
        }
    }
    Ok(out)
}

/// Applies a 3×3 rational matrix to a rational 3-vector.
pub(crate) fn mat3_apply(m: [[Rational; 3]; 3], v: [Rational; 3]) -> Result<[Rational; 3]> {
    let mut out = [Rational::ZERO; 3];
    for i in 0..3 {
        let mut sum = Rational::ZERO;
        for j in 0..3 {
            sum = sum.checked_add(m[i][j].checked_mul(v[j])?)?;
        }
        out[i] = sum;
    }
    Ok(out)
}

/// Determinant of a 3×3 rational matrix.
pub(crate) fn mat3_det(m: [[Rational; 3]; 3]) -> Result<Rational> {
    let m0 = m[1][1]
        .checked_mul(m[2][2])?
        .checked_sub(m[1][2].checked_mul(m[2][1])?)?;
    let m1 = m[1][0]
        .checked_mul(m[2][2])?
        .checked_sub(m[1][2].checked_mul(m[2][0])?)?;
    let m2 = m[1][0]
        .checked_mul(m[2][1])?
        .checked_sub(m[1][1].checked_mul(m[2][0])?)?;
    m[0][0]
        .checked_mul(m0)?
        .checked_sub(m[0][1].checked_mul(m1)?)?
        .checked_add(m[0][2].checked_mul(m2)?)
}

/// Inverse of a 3×3 rational matrix.
pub(crate) fn mat3_inv(m: [[Rational; 3]; 3]) -> Result<[[Rational; 3]; 3]> {
    let d = mat3_det(m)?;
    if d.is_zero() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            "the matrix is singular (det = 0)",
        ));
    }
    let cofactor = |i: usize, j: usize| -> Result<Rational> {
        let r0 = usize::from(i == 0);
        let r1 = if i == 2 { 1 } else { 2 };
        let c0 = usize::from(j == 0);
        let c1 = if j == 2 { 1 } else { 2 };
        let minor = m[r0][c0]
            .checked_mul(m[r1][c1])?
            .checked_sub(m[r0][c1].checked_mul(m[r1][c0])?)?;
        if (i + j).is_multiple_of(2) {
            Ok(minor)
        } else {
            minor.checked_neg()
        }
    };
    let mut out = [[Rational::ZERO; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = cofactor(j, i)?.checked_div(d)?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_arithmetic_and_simplest_fraction() {
        let a = Rational::new(2, 6).unwrap();
        let b = Rational::new(1, 6).unwrap();
        assert_eq!(a.checked_add(b).unwrap(), Rational::new(1, 2).unwrap());
        assert_eq!(
            simplest_fraction(0.333_333_3, 1e-5, "test").unwrap(),
            Rational::new(1, 3).unwrap()
        );
        assert_eq!(
            simplest_fraction(-0.5, 1e-9, "test").unwrap(),
            Rational::new(-1, 2).unwrap()
        );
    }
}

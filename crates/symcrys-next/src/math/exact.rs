//! Exact evaluation of the formulas of rational matrices and vectors: products, images and the
//! affine formulas of operations and changes of coordinates, so that an overflow means only that
//! a result does not fit.
//!
//! A formula is evaluated in [`Rational`] first, where every value on the way is checked; where
//! one does not fit, it is evaluated again in [`BigFraction`], fractions of integers of any length
//! whose size grows with each step, and only the results are reduced and converted
//! ([`exactly`]).

use super::matrix::{Matrix, Vector};
use super::rational::Rational;
use super::wide::BigInt;
use crate::error::{Error, Result};

/// A fraction of integers of any length, the denominator positive; reduced only when converted.
#[derive(Debug, Clone)]
pub(crate) struct BigFraction {
    num: BigInt,
    den: BigInt,
}

impl BigFraction {
    pub(crate) fn of(x: Rational) -> Self {
        Self {
            num: BigInt::from_i64(x.numer()),
            den: BigInt::from_i64(x.denom()),
        }
    }

    pub(crate) fn add(&self, other: &Self) -> Self {
        Self {
            num: self.num.mul(&other.den).add(&other.num.mul(&self.den)),
            den: self.den.mul(&other.den),
        }
    }

    pub(crate) fn sub(&self, other: &Self) -> Self {
        Self {
            num: self.num.mul(&other.den).sub(&other.num.mul(&self.den)),
            den: self.den.mul(&other.den),
        }
    }

    pub(crate) fn mul(&self, other: &Self) -> Self {
        Self {
            num: self.num.mul(&other.num),
            den: self.den.mul(&other.den),
        }
    }

    /// self / other; none where other is zero.
    pub(crate) fn div(&self, other: &Self) -> Option<Self> {
        if other.is_zero() {
            return None;
        }
        let num = self.num.mul(&other.den);
        let den = self.den.mul(&other.num);
        Some(if den.is_negative() {
            Self {
                num: num.neg(),
                den: den.neg(),
            }
        } else {
            Self { num, den }
        })
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// ⌊self / d⌋ for a positive integer d.
    pub(crate) fn floor_quotient(&self, d: i64) -> BigInt {
        debug_assert!(d > 0);
        self.num
            .div_rem_euclid(&self.den.mul(&BigInt::from_i64(d)))
            .0
    }

    /// self − q·b.
    pub(crate) fn minus_multiple(&self, q: &BigInt, b: i64) -> Self {
        Self {
            num: self.num.sub(&q.mul(&BigInt::from_i64(b)).mul(&self.den)),
            den: self.den.clone(),
        }
    }

    /// The fraction in lowest terms, as a [`Rational`] if it is one.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where numerator or denominator in lowest terms does not fit.
    pub(crate) fn to_rational(&self, operation: &'static str) -> Result<Rational> {
        let g = self.num.gcd(&self.den);
        let (num, den) = (self.num.div_rem_euclid(&g).0, self.den.div_rem_euclid(&g).0);
        match (num.to_i64(), den.to_i64()) {
            (Some(n), Some(d)) => Rational::new(n, d),
            _ => Err(Error::Overflow { operation }),
        }
    }

    /// Whether the fraction is an integer.
    pub(crate) fn is_integer(&self) -> bool {
        self.num.div_rem_euclid(&self.den).1.is_zero()
    }
}

pub(crate) type Rows<const N: usize> = [[BigFraction; N]; N];

/// The rows of a rational matrix as exact fractions.
pub(crate) fn rows<const N: usize>(m: &[[Rational; N]; N]) -> Rows<N> {
    m.map(|row| row.map(BigFraction::of))
}

/// The components of a rational vector as exact fractions.
pub(crate) fn components<const N: usize>(v: &[Rational; N]) -> [BigFraction; N] {
    v.map(BigFraction::of)
}

fn dot<const N: usize>(a: &[BigFraction; N], b: impl Fn(usize) -> BigFraction) -> BigFraction {
    a.iter()
        .enumerate()
        .fold(BigFraction::of(Rational::ZERO), |sum, (k, x)| {
            sum.add(&x.mul(&b(k)))
        })
}

/// a·b.
pub(crate) fn product<const N: usize>(a: &Rows<N>, b: &Rows<N>) -> Rows<N> {
    std::array::from_fn(|i| std::array::from_fn(|j| dot(&a[i], |k| b[k][j].clone())))
}

/// m·v.
pub(crate) fn image<const N: usize>(m: &Rows<N>, v: &[BigFraction; N]) -> [BigFraction; N] {
    std::array::from_fn(|i| dot(&m[i], |k| v[k].clone()))
}

fn sum<const N: usize>(a: &[BigFraction; N], b: &[BigFraction; N]) -> [BigFraction; N] {
    std::array::from_fn(|i| a[i].add(&b[i]))
}

pub(crate) fn difference<const N: usize>(
    a: &[BigFraction; N],
    b: &[BigFraction; N],
) -> [BigFraction; N] {
    std::array::from_fn(|i| a[i].sub(&b[i]))
}

/// The value of a formula: evaluated in [`Rational`] (`fast`), and where a value on the way does
/// not fit, again in [`BigFraction`] (`exact`), whose result decides.
pub(crate) fn exactly<R>(
    fast: impl FnOnce() -> Result<R>,
    exact: impl FnOnce() -> Result<R>,
) -> Result<R> {
    match fast() {
        Err(Error::Overflow { .. }) => exact(),
        other => other,
    }
}

/// The rational vector of a vector of exact fractions.
///
/// # Errors
///
/// [`Error::Overflow`] where a component in lowest terms does not fit.
pub(crate) fn to_rationals<const N: usize>(
    v: &[BigFraction; N],
    operation: &'static str,
) -> Result<[Rational; N]> {
    let mut out = [Rational::ZERO; N];
    for (o, x) in out.iter_mut().zip(v) {
        *o = x.to_rational(operation)?;
    }
    Ok(out)
}

/// m·v + t, exactly.
///
/// # Errors
///
/// [`Error::Overflow`] where a component does not fit.
pub(crate) fn affine_image<const N: usize>(
    m: &Matrix<Rational, N>,
    v: &Vector<Rational, N>,
    t: &Vector<Rational, N>,
    operation: &'static str,
) -> Result<Vector<Rational, N>> {
    exactly(
        || m.checked_apply(v)?.checked_add(t),
        || {
            let image = image(&rows(m.rows()), &components(v.components()));
            let total = sum(&image, &components(t.components()));
            to_rationals(&total, operation).map(Vector::new)
        },
    )
}

/// m·(v − t), exactly.
///
/// # Errors
///
/// [`Error::Overflow`] where a component does not fit.
pub(crate) fn image_of_difference<const N: usize>(
    m: &Matrix<Rational, N>,
    v: &Vector<Rational, N>,
    t: &Vector<Rational, N>,
    operation: &'static str,
) -> Result<Vector<Rational, N>> {
    exactly(
        || m.checked_apply(&v.checked_sub(t)?),
        || {
            let d = difference(&components(v.components()), &components(t.components()));
            to_rationals(&image(&rows(m.rows()), &d), operation).map(Vector::new)
        },
    )
}

/// q·w·p as an integer matrix, exactly: `None` where an entry is not an integer, which is decided
/// before whether the entries fit.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry, an integer, does not fit.
pub(crate) fn conjugated<const N: usize>(
    q: &Matrix<Rational, N>,
    w: &Matrix<Rational, N>,
    p: &Matrix<Rational, N>,
    operation: &'static str,
) -> Result<Option<Matrix<i64, N>>> {
    exactly(
        || Ok(q.checked_mul(w)?.checked_mul(p)?.to_integer()),
        || {
            let m = product(&product(&rows(q.rows()), &rows(w.rows())), &rows(p.rows()));
            if !m.iter().flatten().all(BigFraction::is_integer) {
                return Ok(None);
            }
            let mut out = [[0; N]; N];
            for (o, row) in out.iter_mut().zip(&m) {
                *o = to_rationals(row, operation)?.map(Rational::numer);
            }
            Ok(Some(Matrix::new(out)))
        },
    )
}

/// q·(t + w·p − p), exactly.
///
/// # Errors
///
/// [`Error::Overflow`] where a component does not fit.
pub(crate) fn shifted_translation<const N: usize>(
    q: &Matrix<Rational, N>,
    w: &Matrix<Rational, N>,
    t: &Vector<Rational, N>,
    p: &Vector<Rational, N>,
    operation: &'static str,
) -> Result<Vector<Rational, N>> {
    exactly(
        || {
            let moved = w.checked_apply(p)?.checked_sub(p)?;
            q.checked_apply(&t.checked_add(&moved)?)
        },
        || {
            let p = components(p.components());
            let moved = difference(&image(&rows(w.rows()), &p), &p);
            let shifted = sum(&components(t.components()), &moved);
            to_rationals(&image(&rows(q.rows()), &shifted), operation).map(Vector::new)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quotient_keeps_its_denominator_positive() {
        let r = |n, d| BigFraction::of(Rational::new(n, d).unwrap());
        let q = r(1, 3).div(&r(-2, 5)).unwrap();
        assert!(!q.den.is_negative());
        assert_eq!(q.to_rational("test"), Rational::new(-5, 6));
        let q = r(-1, 3).div(&r(-2, 5)).unwrap();
        assert!(!q.den.is_negative());
        assert_eq!(q.to_rational("test"), Rational::new(5, 6));
        assert!(r(1, 3).div(&r(0, 1)).is_none());
    }

    #[test]
    fn exact_fractions_reduce_once() {
        let r = |n, d| Rational::new(n, d).unwrap();
        let big = |x| BigFraction::of(x);
        // (2⁶² + 2⁶²) − 2⁶² passes i64 on the way and fits at the end.
        let x = big(r(1 << 62, 1));
        let v = x.add(&x).sub(&x);
        assert_eq!(v.to_rational("test"), Ok(r(1 << 62, 1)));
        assert!(r(1 << 62, 1).checked_add(r(1 << 62, 1)).is_err());
        // 1/3 · 3/7 · 7 = 1, an integer.
        let one = big(r(1, 3)).mul(&big(r(3, 7))).mul(&big(r(7, 1)));
        assert!(one.is_integer());
        assert_eq!(one.to_rational("test"), Ok(Rational::ONE));
        assert!(!big(r(1, 3)).is_integer());
        // A result that does not fit.
        let huge = x.add(&x);
        assert!(matches!(
            huge.to_rational("test"),
            Err(Error::Overflow { .. })
        ));
        // (−2/3)·(3/4) = −6/12, reduced to −1/2; and 0 as 0/1.
        let unreduced = big(r(-2, 3)).mul(&big(r(3, 4)));
        assert_eq!(unreduced.to_rational("test"), Ok(r(-1, 2)));
        assert_eq!(x.sub(&x).to_rational("test"), Ok(Rational::ZERO));
        // ⌊(7/2) / 3⌋ = 1, ⌊(−7/2) / 3⌋ = −2, and 7/2 − 1·3 = 1/2.
        let q = big(r(7, 2)).floor_quotient(3);
        assert_eq!(q, BigInt::from_i64(1));
        assert_eq!(big(r(-7, 2)).floor_quotient(3), BigInt::from_i64(-2));
        assert_eq!(
            big(r(7, 2)).minus_multiple(&q, 3).to_rational("test"),
            Ok(r(1, 2))
        );
    }
}

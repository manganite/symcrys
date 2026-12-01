//! Exact evaluation of the formulas of rational matrices and vectors: products, images and the
//! affine formulas of operations and changes of coordinates, so that an overflow means only that
//! a result does not fit.
//!
//! A formula is written once, generic over [`Field`], and evaluated in [`Rational`] first, where
//! every value on the way is checked; where one does not fit, it is evaluated again in
//! [`BigFraction`], fractions of integers of any length, and only the results are reduced and
//! converted ([`exactly`]).

use super::rational::Rational;
use super::wide::BigInt;
use crate::error::{Error, Result};

/// The numbers a formula is evaluated in.
pub(crate) trait Field: Clone + Sized {
    fn of(x: Rational) -> Self;
    fn add(&self, other: &Self) -> Result<Self>;
    fn sub(&self, other: &Self) -> Result<Self>;
    fn mul(&self, other: &Self) -> Result<Self>;
}

impl Field for Rational {
    fn of(x: Rational) -> Self {
        x
    }
    fn add(&self, other: &Self) -> Result<Self> {
        self.checked_add(*other)
    }
    fn sub(&self, other: &Self) -> Result<Self> {
        self.checked_sub(*other)
    }
    fn mul(&self, other: &Self) -> Result<Self> {
        self.checked_mul(*other)
    }
}

/// A fraction of integers of any length, the denominator positive; reduced only when converted.
#[derive(Debug, Clone)]
pub(crate) struct BigFraction {
    num: BigInt,
    den: BigInt,
}

impl BigFraction {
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

impl Field for BigFraction {
    fn of(x: Rational) -> Self {
        Self {
            num: BigInt::from_i64(x.numer()),
            den: BigInt::from_i64(x.denom()),
        }
    }
    fn add(&self, other: &Self) -> Result<Self> {
        Ok(Self {
            num: self.num.mul(&other.den).add(&other.num.mul(&self.den)),
            den: self.den.mul(&other.den),
        })
    }
    fn sub(&self, other: &Self) -> Result<Self> {
        Ok(Self {
            num: self.num.mul(&other.den).sub(&other.num.mul(&self.den)),
            den: self.den.mul(&other.den),
        })
    }
    fn mul(&self, other: &Self) -> Result<Self> {
        Ok(Self {
            num: self.num.mul(&other.num),
            den: self.den.mul(&other.den),
        })
    }
}

pub(crate) type Rows<F, const N: usize> = [[F; N]; N];

/// The rows of a rational matrix in `F`.
pub(crate) fn rows<F: Field, const N: usize>(m: &[[Rational; N]; N]) -> Rows<F, N> {
    m.map(|row| row.map(F::of))
}

/// The components of a rational vector in `F`.
pub(crate) fn components<F: Field, const N: usize>(v: &[Rational; N]) -> [F; N] {
    v.map(F::of)
}

fn dot<F: Field, const N: usize>(a: &[F; N], b: impl Fn(usize) -> F) -> Result<F> {
    let mut sum = F::of(Rational::ZERO);
    for (k, x) in a.iter().enumerate() {
        sum = sum.add(&x.mul(&b(k))?)?;
    }
    Ok(sum)
}

fn collect<T, const N: usize>(f: impl Fn(usize) -> Result<T>) -> Result<[T; N]> {
    let v: Vec<T> = (0..N).map(f).collect::<Result<_>>()?;
    Ok(v.try_into()
        .unwrap_or_else(|_| unreachable!("N components")))
}

/// a·b.
pub(crate) fn product<F: Field, const N: usize>(
    a: &Rows<F, N>,
    b: &Rows<F, N>,
) -> Result<Rows<F, N>> {
    let rows: Vec<[F; N]> = (0..N)
        .map(|i| collect(|j| dot(&a[i], |k| b[k][j].clone())))
        .collect::<Result<_>>()?;
    Ok(rows.try_into().unwrap_or_else(|_| unreachable!("N rows")))
}

/// m·v.
pub(crate) fn image<F: Field, const N: usize>(m: &Rows<F, N>, v: &[F; N]) -> Result<[F; N]> {
    collect(|i| dot(&m[i], |k| v[k].clone()))
}

/// a + b.
pub(crate) fn sum<F: Field, const N: usize>(a: &[F; N], b: &[F; N]) -> Result<[F; N]> {
    collect(|i| a[i].add(&b[i]))
}

/// a − b.
pub(crate) fn difference<F: Field, const N: usize>(a: &[F; N], b: &[F; N]) -> Result<[F; N]> {
    collect(|i| a[i].sub(&b[i]))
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
    collect(|i| v[i].to_rational(operation))
}

/// m·v + t, exactly.
///
/// # Errors
///
/// [`Error::Overflow`] where a component does not fit.
pub(crate) fn affine_image<const N: usize>(
    m: &[[Rational; N]; N],
    v: &[Rational; N],
    t: &[Rational; N],
    operation: &'static str,
) -> Result<[Rational; N]> {
    fn formula<F: Field, const N: usize>(
        m: &[[Rational; N]; N],
        v: &[Rational; N],
        t: &[Rational; N],
    ) -> Result<[F; N]> {
        sum(&image(&rows(m), &components(v))?, &components(t))
    }
    exactly(
        || formula::<Rational, N>(m, v, t),
        || to_rationals(&formula::<BigFraction, N>(m, v, t)?, operation),
    )
}

/// m·(v − t), exactly.
///
/// # Errors
///
/// [`Error::Overflow`] where a component does not fit.
pub(crate) fn image_of_difference<const N: usize>(
    m: &[[Rational; N]; N],
    v: &[Rational; N],
    t: &[Rational; N],
    operation: &'static str,
) -> Result<[Rational; N]> {
    fn formula<F: Field, const N: usize>(
        m: &[[Rational; N]; N],
        v: &[Rational; N],
        t: &[Rational; N],
    ) -> Result<[F; N]> {
        image(&rows(m), &difference(&components(v), &components(t))?)
    }
    exactly(
        || formula::<Rational, N>(m, v, t),
        || to_rationals(&formula::<BigFraction, N>(m, v, t)?, operation),
    )
}

/// q·w·p as an integer matrix, exactly: `None` where an entry is not an integer, which is decided
/// before whether the entries fit.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry, an integer, does not fit.
pub(crate) fn conjugated<const N: usize>(
    q: &[[Rational; N]; N],
    w: &[[Rational; N]; N],
    p: &[[Rational; N]; N],
    operation: &'static str,
) -> Result<Option<[[i64; N]; N]>> {
    fn formula<F: Field, const N: usize>(
        q: &[[Rational; N]; N],
        w: &[[Rational; N]; N],
        p: &[[Rational; N]; N],
    ) -> Result<Rows<F, N>> {
        product(&product(&rows(q), &rows(w))?, &rows(p))
    }
    exactly(
        || {
            let m = formula::<Rational, N>(q, w, p)?;
            Ok(m.iter()
                .flatten()
                .all(|x| x.is_integer())
                .then(|| m.map(|row| row.map(Rational::numer))))
        },
        || {
            let m = formula::<BigFraction, N>(q, w, p)?;
            if !m.iter().flatten().all(BigFraction::is_integer) {
                return Ok(None);
            }
            let rows: Vec<[i64; N]> = m
                .iter()
                .map(|row| collect(|j| row[j].to_rational(operation).map(Rational::numer)))
                .collect::<Result<_>>()?;
            Ok(Some(
                rows.try_into().unwrap_or_else(|_| unreachable!("N rows")),
            ))
        },
    )
}

/// q·(t + w·p − p), exactly.
///
/// # Errors
///
/// [`Error::Overflow`] where a component does not fit.
pub(crate) fn shifted_translation<const N: usize>(
    q: &[[Rational; N]; N],
    w: &[[Rational; N]; N],
    t: &[Rational; N],
    p: &[Rational; N],
    operation: &'static str,
) -> Result<[Rational; N]> {
    fn formula<F: Field, const N: usize>(
        q: &[[Rational; N]; N],
        w: &[[Rational; N]; N],
        t: &[Rational; N],
        p: &[Rational; N],
    ) -> Result<[F; N]> {
        let p = components::<F, N>(p);
        let moved = difference(&image(&rows(w), &p)?, &p)?;
        image(&rows(q), &sum(&components(t), &moved)?)
    }
    exactly(
        || formula::<Rational, N>(q, w, t, p),
        || to_rationals(&formula::<BigFraction, N>(q, w, t, p)?, operation),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_fractions_reduce_once() {
        let r = |n, d| Rational::new(n, d).unwrap();
        let big = |x| BigFraction::of(x);
        // (2⁶² + 2⁶²) − 2⁶² passes i64 on the way and fits at the end.
        let x = big(r(1 << 62, 1));
        let v = x.add(&x).unwrap().sub(&x).unwrap();
        assert_eq!(v.to_rational("test"), Ok(r(1 << 62, 1)));
        assert!(r(1 << 62, 1).checked_add(r(1 << 62, 1)).is_err());
        // 1/3 · 3/7 · 7 = 1, an integer.
        let one = big(r(1, 3))
            .mul(&big(r(3, 7)))
            .unwrap()
            .mul(&big(r(7, 1)))
            .unwrap();
        assert!(one.is_integer());
        assert_eq!(one.to_rational("test"), Ok(Rational::ONE));
        assert!(!big(r(1, 3)).is_integer());
        // A result that does not fit.
        let huge = x.add(&x).unwrap();
        assert!(matches!(
            huge.to_rational("test"),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(big(r(-6, 4)).to_rational("test"), Ok(r(-3, 2)));
    }
}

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

    /// The exact value of an integer.
    pub(crate) fn integer(n: &BigInt) -> Self {
        Self {
            num: n.clone(),
            den: BigInt::from_i64(1),
        }
    }

    /// The exact value of a finite `f64`, m·2^e with an integer m.
    ///
    /// # Panics
    ///
    /// For a number that is not finite, a fault of the caller in the crate.
    pub(crate) fn from_f64(x: f64) -> Self {
        assert!(x.is_finite(), "only a finite number has an exact value");
        let bits = x.to_bits();
        let negative = bits >> 63 == 1;
        let exponent = i32::try_from((bits >> 52) & 0x7ff).expect("11 bits");
        let fraction = bits & ((1 << 52) - 1);
        // A subnormal number is fraction·2^(−1074); a normal one (2⁵² + fraction)·2^(e − 1075).
        let (m, e) = if exponent == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1 << 52), exponent - 1075)
        };
        let m = BigInt::from_i64(i64::try_from(m).expect("53 bits"));
        let m = if negative { m.neg() } else { m };
        let one = BigInt::from_i64(1);
        if e >= 0 {
            Self {
                num: m.shl(e.unsigned_abs()),
                den: one,
            }
        } else {
            Self {
                num: m,
                den: one.shl(e.unsigned_abs()),
            }
        }
    }

    /// The nearest `f64`, ties to even, where it lies in the normal range; a number of the
    /// subnormal range is rounded twice, to 53 bits and then to the subnormal grid, and one beyond
    /// `f64::MAX` gives an infinity.
    pub(crate) fn to_f64(&self) -> f64 {
        if self.num.is_zero() {
            return 0.0;
        }
        // The quotient scaled by 2^k to 66 or 67 bits, the remainder a sticky bit below them.
        let shift = 66 - (i128::from(self.num.bits()) - i128::from(self.den.bits()));
        let shift = i32::try_from(shift).unwrap_or(i32::MAX);
        let (a, b) = if shift >= 0 {
            (self.num.abs().shl(shift.unsigned_abs()), self.den.clone())
        } else {
            (self.num.abs(), self.den.shl(shift.unsigned_abs()))
        };
        let (q, r) = a.div_rem_euclid(&b);
        let mut q = q.magnitude_u128().expect("a quotient of at most 67 bits");
        let length = 128 - q.leading_zeros();
        let extra = length.saturating_sub(64);
        let sticky = !r.is_zero() || q & ((1 << extra) - 1) != 0;
        q >>= extra;
        q |= u128::from(sticky);
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let mantissa = (q as u64) as f64;
        let value = scale(mantissa, i64::from(extra) - i64::from(shift));
        if self.num.is_negative() {
            -value
        } else {
            value
        }
    }

    /// The square root of a value that is not negative, the nearest `f64` with ties to even where
    /// it lies in the normal range (rounded twice in the subnormal range, as
    /// [`to_f64`](Self::to_f64)).
    ///
    /// # Panics
    ///
    /// For a negative value, a fault of the caller in the crate.
    pub(crate) fn sqrt_to_f64(&self) -> f64 {
        assert!(!self.num.is_negative(), "a square root of a negative value");
        if self.num.is_zero() {
            return 0.0;
        }
        // ⌊√(num/den)·2^k⌋ = ⌊√⌊num·4^k/den⌋⌋ with 66 bits or more, the rest a sticky bit below
        // them: the value is irrational or not exactly that where either is not exact.
        let size = i64::try_from(self.num.bits()).expect("a size in bits")
            - i64::try_from(self.den.bits()).expect("a size in bits");
        let k = (140 - size).div_euclid(2).max(0);
        let k = u32::try_from(k).expect("a shift of a few thousand bits at most");
        let (scaled, rest) = self.num.shl(2 * k).div_rem_euclid(&self.den);
        let root = scaled.isqrt();
        let exact = rest.is_zero() && root.mul(&root) == scaled;
        // The top 64 bits of the root, the bits below them and the inexactness as a sticky bit.
        let drop = u32::try_from(root.bits().saturating_sub(64)).expect("a size in bits");
        let (top, low) = root.div_rem_euclid(&BigInt::from_i64(1).shl(drop));
        let sticky = !exact || !low.is_zero();
        let q = top.magnitude_u128().expect("64 bits") | u128::from(sticky);
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let mantissa = (q as u64) as f64;
        scale(mantissa, i64::from(drop) - i64::from(k))
    }

    /// The order of the two values.
    pub(crate) fn cmp_value(&self, other: &Self) -> std::cmp::Ordering {
        self.num.mul(&other.den).cmp(&other.num.mul(&self.den))
    }

    /// The magnitude.
    pub(crate) fn abs(&self) -> Self {
        Self {
            num: self.num.abs(),
            den: self.den.clone(),
        }
    }

    /// self − ⌊self⌋, in [0, 1).
    pub(crate) fn fract(&self) -> Self {
        self.minus_multiple(&self.floor_quotient(1), 1)
    }

    /// The distance to the nearest integer, in [0, 1/2].
    pub(crate) fn distance_to_integer(&self) -> Self {
        let f = self.fract();
        let rest = Self::integer(&BigInt::from_i64(1)).sub(&f);
        if f.cmp_value(&rest) == std::cmp::Ordering::Greater {
            rest
        } else {
            f
        }
    }

    /// The integer the fraction is, if it is one and fits an `i64`.
    pub(crate) fn to_i64(&self) -> Option<i64> {
        let (q, r) = self.num.div_rem_euclid(&self.den);
        if r.is_zero() { q.to_i64() } else { None }
    }
}

/// x·2^e, exact where the result lies in the normal range.
fn scale(mut x: f64, mut e: i64) -> f64 {
    // 2^±1000 in steps keeps each factor a normal number.
    let step = |k: i32| f64::from_bits(u64::try_from(1023 + k).expect("a normal exponent") << 52);
    while e > 1000 {
        x *= step(1000);
        e -= 1000;
    }
    while e < -1000 {
        x *= step(-1000);
        e += 1000;
    }
    x * step(i32::try_from(e).expect("within ±1000"))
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

    #[test]
    fn a_double_is_the_binary_fraction_it_is_and_comes_back_unchanged() {
        let values = [
            0.0,
            -0.0,
            1.0,
            0.1,
            -2.5,
            1.0 / 3.0,
            1e-200,
            1e200,
            f64::MAX,
            f64::MIN_POSITIVE,
            5e-324,
            -3e-310,
            0.999_999_999_999_999_9,
        ];
        for x in values {
            let exact = BigFraction::from_f64(x);
            assert_eq!(exact.to_f64().to_bits(), (x + 0.0).to_bits(), "{x:e}");
        }
        // 0.1 is 3602879701896397/2⁵⁵, not 1/10.
        let tenth = BigFraction::from_f64(0.1);
        let r = |n, d| BigFraction::of(Rational::new(n, d).unwrap());
        assert_eq!(tenth.cmp_value(&r(1, 10)), std::cmp::Ordering::Greater);
        assert_eq!(
            tenth.cmp_value(&BigFraction::of(
                Rational::new(3_602_879_701_896_397, 1 << 55).unwrap()
            )),
            std::cmp::Ordering::Equal
        );
    }

    #[test]
    fn a_fraction_rounds_to_the_nearest_double_with_ties_to_even() {
        let r = |n, d| BigFraction::of(Rational::new(n, d).unwrap());
        for (n, d) in [
            (1, 3),
            (2, 3),
            (-1, 7),
            (1, 10),
            (123_456_789, 1000),
            (1, 1 << 62),
        ] {
            #[allow(clippy::cast_precision_loss)]
            let expected = n as f64 / d as f64;
            assert_eq!(r(n, d).to_f64(), expected, "{n}/{d}");
        }
        // 2⁵³ + 1 lies halfway between 2⁵³ and 2⁵³ + 2: the even one; 2⁵³ + 3 goes up.
        let one = 1_i64 << 53;
        assert_eq!(r(one + 1, 1).to_f64(), 9_007_199_254_740_992.0);
        assert_eq!(r(one + 3, 1).to_f64(), 9_007_199_254_740_996.0);
        // Just above the halfway point it rounds up: (2⁵³ + 1)·2 + 1 over 2.
        assert_eq!(r(2 * one + 3, 2).to_f64(), 9_007_199_254_740_994.0);
    }

    #[test]
    fn the_fractional_part_and_the_distance_to_the_nearest_integer() {
        let r = |n, d| BigFraction::of(Rational::new(n, d).unwrap());
        let rational = |x: BigFraction| x.to_rational("test").unwrap();
        assert_eq!(rational(r(7, 3).fract()), Rational::new(1, 3).unwrap());
        assert_eq!(rational(r(-7, 3).fract()), Rational::new(2, 3).unwrap());
        assert_eq!(rational(r(3, 1).fract()), Rational::ZERO);
        assert_eq!(
            rational(r(7, 3).distance_to_integer()),
            Rational::new(1, 3).unwrap()
        );
        assert_eq!(
            rational(r(-7, 4).distance_to_integer()),
            Rational::new(1, 4).unwrap()
        );
        assert_eq!(
            rational(r(1, 2).distance_to_integer()),
            Rational::new(1, 2).unwrap()
        );
        assert_eq!(r(-6, 2).to_i64(), Some(-3));
        assert_eq!(r(1, 2).to_i64(), None);
        assert_eq!(
            r(-1, 2).abs().cmp_value(&r(1, 2)),
            std::cmp::Ordering::Equal
        );
    }
}

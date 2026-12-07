//! Exact evaluation of the formulas of rational matrices and vectors: products, images and the
//! affine formulas of operations and changes of coordinates, so that an overflow means only that
//! a result does not fit.
//!
//! A formula is evaluated in [`Rational`] first, where every value on the way is checked; where
//! one does not fit, it is evaluated again in [`BigFraction`], fractions of integers of any length
//! whose size grows with each step, and only the results are reduced and converted
//! ([`exactly`]).

use super::matrix::Ring;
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

    /// The nearest `f64`, ties to even, in the normal and the subnormal range (rounded once), and
    /// an infinity beyond `f64::MAX`.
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
        let value = round_once(q, i64::from(extra) - i64::from(shift));
        if self.num.is_negative() {
            -value
        } else {
            value
        }
    }

    /// The square root of a value that is not negative, the nearest `f64` with ties to even, in
    /// the normal and the subnormal range, as [`to_f64`](Self::to_f64).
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
        round_once(q, i64::from(drop) - i64::from(k))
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

/// `q · 2^exp` rounded once to the nearest `f64`, ties to even, in the normal and the subnormal
/// range, infinite beyond `f64::MAX`: `q` has more than 54 bits, its last one a sticky bit, set
/// where bits below it were dropped, so that a value between two neighbours is never taken for
/// their midpoint.
fn round_once(q: u128, exp: i64) -> f64 {
    let bits = 128 - i64::from(q.leading_zeros());
    debug_assert!(bits > 54, "{q}");
    // The place of the last bit of the result: 52 below the first, but not below 2⁻¹⁰⁷⁴.
    let quantum = (exp + bits - 1 - 52).max(-1074);
    let dropped = quantum - exp;
    if dropped > 127 {
        // Below a quarter of the least subnormal number.
        return 0.0;
    }
    let dropped = u32::try_from(dropped).expect("at least one bit is dropped");
    let kept = q >> dropped;
    let rest = q & ((1 << dropped) - 1);
    let half = 1 << (dropped - 1);
    let up = rest > half || (rest == half && kept & 1 == 1);
    // At most 2⁵³, so that the product with a power of two is exact or infinite.
    #[allow(clippy::cast_precision_loss)]
    let m = (kept + u128::from(up)) as f64;
    scale(m, quantum)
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

impl Ring for BigFraction {
    fn zero() -> Self {
        Self::of(Rational::ZERO)
    }
    fn one() -> Self {
        Self::of(Rational::ONE)
    }
    fn plus(&self, other: &Self) -> Self {
        self.add(other)
    }
    fn minus(&self, other: &Self) -> Self {
        self.sub(other)
    }
    fn times(&self, other: &Self) -> Self {
        self.mul(other)
    }
    fn negated(&self) -> Self {
        Self::of(Rational::ZERO).sub(self)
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

fn dot<R: Ring, const N: usize>(a: &[R; N], b: impl Fn(usize) -> R) -> R {
    a.iter()
        .enumerate()
        .fold(R::zero(), |sum, (k, x)| sum.plus(&x.times(&b(k))))
}

/// a·b, exactly in a ring of exact values (fractions or integers of any length).
pub(crate) fn product<R: Ring, const N: usize>(a: &[[R; N]; N], b: &[[R; N]; N]) -> [[R; N]; N] {
    std::array::from_fn(|i| std::array::from_fn(|j| dot(&a[i], |k| b[k][j].clone())))
}

/// m·v, exactly in a ring of exact values.
pub(crate) fn image<R: Ring, const N: usize>(m: &[[R; N]; N], v: &[R; N]) -> [R; N] {
    std::array::from_fn(|i| dot(&m[i], |k| v[k].clone()))
}

/// a + b.
pub(crate) fn sum<const N: usize>(a: &[BigFraction; N], b: &[BigFraction; N]) -> [BigFraction; N] {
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

/// The coprime integers along a non-zero vector of exact fractions, with the signs of its
/// components: the shortest integer vector along it and in its sense.
///
/// # Errors
///
/// [`Error::ZeroVector`] for the zero vector; [`Error::Overflow`] where a component does not fit.
pub(crate) fn primitive_integers<const N: usize>(
    v: &[BigFraction; N],
    operation: &'static str,
) -> Result<[i64; N]> {
    // The least common multiple of the denominators makes every component an integer.
    let lcm = v.iter().fold(BigInt::from_i64(1), |l, x| {
        let g = l.gcd(&x.den);
        l.mul(&x.den.div_rem_euclid(&g).0)
    });
    let integers: Vec<BigInt> = v
        .iter()
        .map(|x| x.num.mul(&lcm.div_rem_euclid(&x.den).0))
        .collect();
    let g = integers.iter().fold(BigInt::from_i64(0), |g, x| g.gcd(x));
    if g.is_zero() {
        return Err(Error::ZeroVector { operation });
    }
    let mut out = [0; N];
    for (o, x) in out.iter_mut().zip(&integers) {
        *o = x
            .div_rem_euclid(&g)
            .0
            .to_i64()
            .ok_or(Error::Overflow { operation })?;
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
    fn a_value_in_the_subnormal_range_is_rounded_once() {
        let two = |k: i64| {
            let n = BigInt::from_i64(1).shl(u32::try_from(k.abs()).unwrap());
            if k >= 0 {
                BigFraction::integer(&n)
            } else {
                BigFraction::integer(&BigInt::from_i64(1))
                    .div(&BigFraction::integer(&n))
                    .unwrap()
            }
        };
        // (1/2 + 2⁻⁵⁴) · 2⁻¹⁰⁷⁴ lies above the midpoint of 0 and 2⁻¹⁰⁷⁴: it is 2⁻¹⁰⁷⁴, not 0,
        // although rounded to 53 bits first it would be the midpoint and go to even.
        let above = two(-1075).add(&two(-1128));
        assert_eq!(above.to_f64(), f64::from_bits(1));
        assert_eq!(two(-1075).to_f64(), 0.0);
        assert_eq!(two(-1075).add(&two(-1074)).to_f64(), f64::from_bits(2));
        // Its square root: √((1/2 + 2⁻⁵⁴)² · 2⁻²¹⁴⁸) is the same value.
        assert_eq!(above.mul(&above).sqrt_to_f64(), f64::from_bits(1));
        // Quotients of doubles with a subnormal result are the bits of IEEE's.
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        for _ in 0..5_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[allow(clippy::cast_precision_loss)]
            let a = (1.0 + (state >> 11) as f64 / 9_007_199_254_740_992.0) * 1e-300;
            #[allow(clippy::cast_precision_loss)]
            let b = (1.0 + (state >> 20) as f64 / 17_592_186_044_416.0) * 1e15;
            let q = BigFraction::from_f64(a)
                .div(&BigFraction::from_f64(b))
                .unwrap();
            assert_eq!(q.to_f64().to_bits(), (a / b).to_bits(), "{a:e} {b:e}");
        }
    }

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

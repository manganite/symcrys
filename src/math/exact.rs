//! Exact evaluation of the formulas of rational matrices and vectors: products, images and the
//! affine formulas of operations and changes of coordinates, so that an overflow means only that
//! a result does not fit.
//!
//! A formula is evaluated in [`Rational`] first, where every value on the way is checked; where
//! one does not fit, it is evaluated again in [`BigFraction`], fractions of integers of any length,
//! whose products grow with each step and whose sums are taken over the least common
//! denominator, and only the results are reduced and converted ([`exactly`]).

use super::fraction::binary;
use super::integer::{fit_i64, gcd_u128, reduce_i128};
use super::matrix::Ring;
use super::matrix::{Matrix, Vector};
use super::rational::Rational;
use super::wide::BigInt;
use crate::error::{Error, Result};
use std::cmp::Ordering;

/// A fraction of integers of any length, the denominator positive; sums are formed over the least
/// common denominator, and the fraction is reduced only when converted or taken in lowest terms.
#[derive(Debug, Clone)]
pub(crate) struct BigFraction {
    num: BigInt,
    den: BigInt,
}

/// Zero.
impl Default for BigFraction {
    fn default() -> Self {
        Self::of(Rational::ZERO)
    }
}

impl BigFraction {
    /// The fraction `num/den`, its denominator made positive; `None` where `den` is zero.
    pub(crate) fn new(num: BigInt, den: BigInt) -> Option<Self> {
        if den.is_zero() {
            return None;
        }
        Some(if den.is_negative() {
            Self {
                num: num.neg(),
                den: den.neg(),
            }
        } else {
            Self { num, den }
        })
    }

    pub(crate) fn of(x: Rational) -> Self {
        Self {
            num: BigInt::from_i64(x.numer()),
            den: BigInt::from_i64(x.denom()),
        }
    }

    pub(crate) fn add(&self, other: &Self) -> Self {
        self.combined(other, BigInt::add)
    }

    pub(crate) fn sub(&self, other: &Self) -> Self {
        self.combined(other, BigInt::sub)
    }

    /// The sum or difference (`op` of the numerators) over the least common multiple of the
    /// denominators, d₁·(d₂/g) for g = gcd(d₁, d₂), not their product: the value is the same, and
    /// the terms of a sum of fractions with a shared factor in their denominators, as the binary
    /// fractions of a point in floating point have, stay as small as their value allows instead of
    /// growing with each step.
    fn combined(&self, other: &Self, op: impl Fn(&BigInt, &BigInt) -> BigInt) -> Self {
        if self.den == other.den {
            return Self {
                num: op(&self.num, &other.num),
                den: self.den.clone(),
            };
        }
        let one = BigInt::from_i64(1);
        let g = if self.den == one || other.den == one {
            one.clone()
        } else {
            self.den.gcd(&other.den)
        };
        if g == one {
            return Self {
                num: op(&self.num.mul(&other.den), &other.num.mul(&self.den)),
                den: self.den.mul(&other.den),
            };
        }
        // d₁ = g·a, d₂ = g·b: n₁/d₁ ± n₂/d₂ = (n₁·b ± n₂·a)/(d₁·b).
        let a = self.den.div_rem_euclid(&g).0;
        let b = other.den.div_rem_euclid(&g).0;
        Self {
            num: op(&self.num.mul(&b), &other.num.mul(&a)),
            den: self.den.mul(&b),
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

    /// The fraction in lowest terms, for a computation of many steps whose values would grow.
    pub(crate) fn lowest(&self) -> Self {
        let g = self.num.gcd(&self.den);
        if g == BigInt::from_i64(1) {
            return self.clone();
        }
        Self {
            num: self.num.div_rem_euclid(&g).0,
            den: self.den.div_rem_euclid(&g).0,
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
        let (m, e) = binary(x);
        let m = BigInt::from_i64(m);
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

    /// The order of the two values: n₁·d₂ against n₂·d₁, the denominators positive. The products
    /// are formed only where neither the signs, nor equal denominators, nor the sizes decide:
    /// with k bits a magnitude lies in [2^(k−1), 2^k), so that a product whose factors have at
    /// least two bits more in all than those of the other is the larger in magnitude.
    pub(crate) fn cmp_value(&self, other: &Self) -> Ordering {
        let zero = BigInt::from_i64(0);
        let sign = self.num.cmp(&zero);
        let other_sign = other.num.cmp(&zero);
        if sign != other_sign || sign == Ordering::Equal {
            return sign.cmp(&other_sign);
        }
        if self.den == other.den {
            return self.num.cmp(&other.num);
        }
        let left = self.num.bits() + other.den.bits();
        let right = other.num.bits() + self.den.bits();
        let magnitude = if left >= right + 2 {
            Ordering::Greater
        } else if right >= left + 2 {
            Ordering::Less
        } else {
            return self.num.mul(&other.den).cmp(&other.num.mul(&self.den));
        };
        if sign == Ordering::Less {
            magnitude.reverse()
        } else {
            magnitude
        }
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

/// An integer as an exact fraction.
pub(crate) fn integer(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

/// n·x for an integer vector n and exact fractions x.
pub(crate) fn integer_dot<const N: usize>(n: &[i64; N], x: &[BigFraction; N]) -> BigFraction {
    n.iter()
        .zip(x)
        .fold(integer(0), |s, (&a, b)| s.add(&integer(a).mul(b)))
}

/// a·b, exactly in a ring of exact values (fractions or integers of any length).
pub(crate) fn product<R: Ring, const N: usize>(a: &[[R; N]; N], b: &[[R; N]; N]) -> [[R; N]; N] {
    std::array::from_fn(|i| std::array::from_fn(|j| dot(&a[i], |k| b[k][j].clone())))
}

/// m − I, exactly in a ring of exact values.
pub(crate) fn minus_identity<R: Ring, const N: usize>(m: &[[R; N]; N]) -> [[R; N]; N] {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if i == j {
                m[i][j].minus(&R::one())
            } else {
                m[i][j].clone()
            }
        })
    })
}

/// m·v, exactly in a ring of exact values.
pub(crate) fn image<R: Ring, const N: usize>(m: &[[R; N]; N], v: &[R; N]) -> [R; N] {
    std::array::from_fn(|i| dot(&m[i], |k| v[k].clone()))
}

/// a + b.
pub(crate) fn sum<const N: usize>(a: &[BigFraction; N], b: &[BigFraction; N]) -> [BigFraction; N] {
    std::array::from_fn(|i| a[i].add(&b[i]))
}

/// a − b.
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
    let integers = primitive_integers_of(v, operation)?;
    Ok(std::array::from_fn(|i| integers[i]))
}

/// [`primitive_integers`] of any number of components, in their order.
///
/// # Errors
///
/// As [`primitive_integers`].
pub(crate) fn primitive_integers_of(
    v: &[BigFraction],
    operation: &'static str,
) -> Result<Vec<i64>> {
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
    integers
        .iter()
        .map(|x| {
            let quotient = x.div_rem_euclid(&g).0;
            quotient.to_i64().ok_or(Error::Overflow { operation })
        })
        .collect()
}

/// One equation a·x = b of a linear system in exact fractions.
pub(crate) type Equation<const N: usize> = ([BigFraction; N], BigFraction);

/// A value on the way that does not fit in the numbers of a computation (`i64`, rationals), so
/// that it is computed again in integers or fractions of any length.
pub(crate) struct DoesNotFit;

/// A value of a computation, or [`DoesNotFit`].
pub(crate) type Fits<T> = std::result::Result<T, DoesNotFit>;

/// A system in reduced row echelon form and the columns of its pivots.
type Reduced<const N: usize> = (Vec<Equation<N>>, Vec<usize>);

/// The reduced row echelon form of a linear system in exact fractions, each pivot 1, its zero
/// equations left out, and the columns of the pivots; none where the system has no solution.
pub(crate) fn reduced<const N: usize>(mut equations: Vec<Equation<N>>) -> Option<Reduced<N>> {
    let mut pivots = Vec::new();
    let mut row = 0;
    for column in 0..N {
        let Some(p) = (row..equations.len()).find(|&i| !equations[i].0[column].is_zero()) else {
            continue;
        };
        equations.swap(row, p);
        let pivot = equations[row].0[column].clone();
        let divided = |x: &BigFraction| x.div(&pivot).expect("a pivot is not zero");
        let normal = (
            equations[row].0.each_ref().map(divided),
            divided(&equations[row].1),
        );
        for (i, equation) in equations.iter_mut().enumerate() {
            if i != row && !equation.0[column].is_zero() {
                let f = equation.0[column].clone();
                for (x, n) in equation.0.iter_mut().zip(&normal.0) {
                    *x = x.sub(&f.mul(n));
                }
                equation.1 = equation.1.sub(&f.mul(&normal.1));
            }
        }
        equations[row] = normal;
        pivots.push(column);
        row += 1;
    }
    if equations[row..].iter().any(|e| !e.1.is_zero()) {
        return None;
    }
    equations.truncate(row);
    Some((equations, pivots))
}

/// The reduced row echelon form of the rows of a homogeneous system and its pivots.
fn echelon<const N: usize>(rows: &[[BigFraction; N]]) -> (Vec<[BigFraction; N]>, Vec<usize>) {
    let system = rows
        .iter()
        .map(|r| (r.clone(), BigFraction::of(Rational::ZERO)))
        .collect();
    let (equations, pivots) = reduced(system).expect("a homogeneous system is solvable");
    (equations.into_iter().map(|e| e.0).collect(), pivots)
}

/// A basis of the solutions of a·x = 0 for the rows `echelon` of a reduced row echelon form in
/// exact fractions, each pivot 1, with the columns `pivots` of their pivots, as [`nullspace`]
/// gives it for those rows: the system need not be reduced again.
pub(crate) fn kernel<const N: usize>(
    echelon: &[[BigFraction; N]],
    pivots: &[usize],
) -> Vec<[BigFraction; N]> {
    (0..N)
        .filter(|c| !pivots.contains(c))
        .map(|c| {
            let mut v: [BigFraction; N] = std::array::from_fn(|_| BigFraction::of(Rational::ZERO));
            v[c] = BigFraction::of(Rational::ONE);
            for (row, &p) in echelon.iter().zip(pivots) {
                v[p] = BigFraction::of(Rational::ZERO).sub(&row[c]);
            }
            v
        })
        .collect()
}

/// A basis of the solutions of a·x = 0 for rows of exact fractions: one vector for each free
/// column of the echelon form, 1 there and 0 at the other free columns, in the order of the
/// columns, as [`integer_nullspace`] describes it before its vectors are scaled.
pub(crate) fn nullspace<const N: usize>(rows: &[[BigFraction; N]]) -> Vec<[BigFraction; N]> {
    let (echelon, pivots) = echelon(rows);
    kernel(&echelon, &pivots)
}

/// Each vector scaled to coprime integers, with the signs of its components.
fn primitive_rows<const N: usize>(
    vectors: &[[BigFraction; N]],
    operation: &'static str,
) -> Result<Vec<[i64; N]>> {
    vectors
        .iter()
        .map(|v| primitive_integers(v, operation))
        .collect()
}

/// The reduced row echelon form of a set of vectors of exact fractions, each row scaled to
/// coprime integers with a positive pivot, and the columns of the pivots: the same for every set
/// that spans the same subspace over the rationals. Zero vectors are left out.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of the form does not fit.
pub(crate) fn primitive_echelon<const N: usize>(
    vectors: &[[BigFraction; N]],
    operation: &'static str,
) -> Result<(Vec<[i64; N]>, Vec<usize>)> {
    let (rows, pivots) = echelon(vectors);
    Ok((primitive_rows(&rows, operation)?, pivots))
}

/// The integer vectors as exact fractions.
fn fractions_of<const N: usize>(vectors: &[[i64; N]]) -> Vec<[BigFraction; N]> {
    vectors.iter().map(|v| v.map(integer)).collect()
}

/// A row of integers divided by the greatest common divisor of its entries, its first non-zero
/// entry positive; the zero row unchanged. None where an entry of −2¹²⁷ would change its sign.
fn primitive_i128<const N: usize>(row: [i128; N]) -> Option<[i128; N]> {
    let Some(reduced) = reduce_i128(row) else {
        return Some(row);
    };
    if reduced.iter().find(|&&x| x != 0).is_some_and(|&x| x > 0) {
        return Some(reduced);
    }
    let mut out = [0; N];
    for (o, x) in out.iter_mut().zip(reduced) {
        *o = x.checked_neg()?;
    }
    Some(out)
}

/// The reduced row echelon form of integer vectors without fractions, in `i128`: the rows of the
/// form over the rationals each scaled to coprime integers with a positive pivot, so that each is
/// zero in the columns of the other pivots, and the columns of the pivots. Zero vectors are left
/// out. Each step replaces a row by an integer combination of it and the pivot row in which it
/// has a non-zero factor, so that the rows span the same subspace; none where a value on the way
/// does not fit.
fn integer_echelon<const N: usize>(vectors: &[[i64; N]]) -> Option<(Vec<[i128; N]>, Vec<usize>)> {
    let mut rows: Vec<[i128; N]> = vectors.iter().map(|v| v.map(i128::from)).collect();
    let mut pivots = Vec::new();
    let mut row = 0;
    for column in 0..N {
        let Some(p) = (row..rows.len()).find(|&i| rows[i][column] != 0) else {
            continue;
        };
        rows.swap(row, p);
        let pivot_row = primitive_i128(rows[row])?;
        rows[row] = pivot_row;
        let a = pivot_row[column];
        for (i, other) in rows.iter_mut().enumerate() {
            if i != row && other[column] != 0 {
                // a > 0: the factor of the row is positive, and its pivot keeps its sign.
                let g = i128::try_from(gcd_u128(a.unsigned_abs(), other[column].unsigned_abs()))
                    .ok()?;
                let (fa, fb) = (a / g, other[column] / g);
                let mut next = [0_i128; N];
                for ((n, &x), &y) in next.iter_mut().zip(other.iter()).zip(&pivot_row) {
                    *n = x.checked_mul(fa)?.checked_sub(y.checked_mul(fb)?)?;
                }
                *other = reduce_i128(next).unwrap_or(next);
            }
        }
        pivots.push(column);
        row += 1;
    }
    rows.truncate(row);
    Some((rows, pivots))
}

/// The rank of integer vectors over the rationals, by [`integer_echelon`] and, where a value on
/// the way does not fit, by the elimination in exact fractions: exact for every input.
pub(crate) fn integer_rank<const N: usize>(vectors: &[[i64; N]]) -> usize {
    integer_echelon(vectors).map_or_else(
        || echelon(&fractions_of(vectors)).1.len(),
        |(_, pivots)| pivots.len(),
    )
}

/// Integers of `i128` as integers of `i64` of magnitude below 2⁶³ ([`fit_i64`]); none where one
/// does not fit.
fn fit_row<const N: usize>(row: &[i128; N]) -> Option<[i64; N]> {
    let mut out = [0; N];
    for (o, &x) in out.iter_mut().zip(row) {
        *o = fit_i64(x)?;
    }
    Some(out)
}

/// [`primitive_echelon`] of integer vectors, computed in integers without fractions and, where a
/// value on the way does not fit, again in exact fractions.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of the form does not fit.
pub(crate) fn integer_primitive_echelon<const N: usize>(
    vectors: &[[i64; N]],
    operation: &'static str,
) -> Result<(Vec<[i64; N]>, Vec<usize>)> {
    let in_integers = integer_echelon(vectors).and_then(|(rows, pivots)| {
        let rows = rows.iter().map(fit_row).collect::<Option<Vec<_>>>()?;
        Some((rows, pivots))
    });
    match in_integers {
        Some(form) => Ok(form),
        None => primitive_echelon(&fractions_of(vectors), operation),
    }
}

/// A basis of the integer vectors v with A·v = 0 for the integer rows A: for each free column of
/// the echelon form, in their order, the coprime integers along the solution that is 1 there and
/// 0 at the other free columns. Computed in integers without fractions and, where a value on the
/// way does not fit, again in exact fractions.
///
/// # Errors
///
/// [`Error::Overflow`] where a component does not fit.
pub(crate) fn integer_nullspace<const N: usize>(
    rows: &[[i64; N]],
    operation: &'static str,
) -> Result<Vec<[i64; N]>> {
    match integer_kernel(rows) {
        Some(basis) => Ok(basis),
        None => primitive_rows(&nullspace(&fractions_of(rows)), operation),
    }
}

/// [`integer_nullspace`] in integers without fractions: with the rows r of [`integer_echelon`],
/// each with its pivot a at the column p, the solution that is 1 at a free column c has the
/// component −r\[c\] / a at p, scaled by the least common multiple of the pivots to integers; none
/// where a value on the way or a component does not fit.
fn integer_kernel<const N: usize>(rows: &[[i64; N]]) -> Option<Vec<[i64; N]>> {
    let (echelon, pivots) = integer_echelon(rows)?;
    let mut lcm = 1_i128;
    for (r, &p) in echelon.iter().zip(&pivots) {
        let a = r[p];
        let g = i128::try_from(gcd_u128(lcm.unsigned_abs(), a.unsigned_abs())).ok()?;
        lcm = (lcm / g).checked_mul(a)?;
    }
    (0..N)
        .filter(|c| !pivots.contains(c))
        .map(|c| {
            let mut v = [0_i128; N];
            v[c] = lcm;
            for (r, &p) in echelon.iter().zip(&pivots) {
                v[p] = r[c].checked_neg()?.checked_mul(lcm / r[p])?;
            }
            fit_row(&reduce_i128(v)?)
        })
        .collect()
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
    match conjugated_small(q, w, p) {
        Ok(found) => Ok(found),
        Err(DoesNotFit) => conjugated_rational(q, w, p, operation),
    }
}

/// [`conjugated`] in rationals and, where a value on the way does not fit, again in exact
/// fractions.
fn conjugated_rational<const N: usize>(
    q: &Matrix<Rational, N>,
    w: &Matrix<Rational, N>,
    p: &Matrix<Rational, N>,
    operation: &'static str,
) -> Result<Option<Matrix<i64, N>>> {
    exactly(
        || Ok(q.checked_mul(w)?.checked_mul(p)?.to_integer().ok()),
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

/// [`conjugated`] in `i64`, for an integer matrix `w`: with q = diag(1/l)·K, its rows scaled to
/// integers, and p = L·diag(1/m), its columns scaled to integers, (q·w·p)ᵢⱼ = (K·w·L)ᵢⱼ / (lᵢ·mⱼ),
/// an integer where lᵢ·mⱼ divides it. [`DoesNotFit`] where `w` is not an integer matrix, where
/// the scaled rows of q or columns of p are not small (an entry of 2³¹ or more), or where a value
/// on the way does not fit.
fn conjugated_small<const N: usize>(
    q: &Matrix<Rational, N>,
    w: &Matrix<Rational, N>,
    p: &Matrix<Rational, N>,
) -> Fits<Option<Matrix<i64, N>>> {
    let w = w.to_integer().map_err(|_| DoesNotFit)?;
    let (k, l) = q.scaled_to_small_integers().ok_or(DoesNotFit)?;
    let (lt, m) = p.transpose().scaled_to_small_integers().ok_or(DoesNotFit)?;
    let kwl = k
        .checked_mul(&w)
        .and_then(|kw| kw.checked_mul(&lt.transpose()))
        .map_err(|_| DoesNotFit)?;
    let mut out = [[0; N]; N];
    for ((o, row), &li) in out.iter_mut().zip(kwl.rows()).zip(&l) {
        for ((o, &x), &mj) in o.iter_mut().zip(row).zip(&m) {
            let d = i128::from(li) * i128::from(mj);
            let x = i128::from(x);
            if x % d != 0 {
                return Ok(None);
            }
            *o = i64::try_from(x / d).expect("|x / d| ≤ |x| < 2⁶³ for an entry x of an i64 matrix");
        }
    }
    Ok(Some(Matrix::new(out)))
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
    fn a_conjugate_in_i64_is_the_conjugate_in_rationals() {
        const OP: &str = "test";
        let r = |n, d| Rational::new(n, d).unwrap();
        let rational = |m: [[i64; 3]; 3]| Matrix::new(m).to_rational().unwrap();
        // The 48 signed permutation matrices of m-3m.
        let mut ops = Vec::new();
        for perm in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            for signs in 0..8 {
                ops.push(rational(std::array::from_fn(|i| {
                    std::array::from_fn(|j| match (perm[i] == j, signs >> i & 1) {
                        (false, _) => 0,
                        (true, 0) => 1,
                        (true, _) => -1,
                    })
                })));
            }
        }
        ops.push(rational([[0, -1, 0], [1, -1, 0], [0, 0, 1]]));
        // Hexagonal to rhombohedral axes, with denominators 3; a doubled axis, which carries
        // some operations onto no integer matrix; a basis whose scaled entries leave i64 on the
        // way, so that only the rational path answers.
        let obverse = Matrix::new([
            [r(2, 3), r(-1, 3), r(-1, 3)],
            [r(1, 3), r(1, 3), r(-2, 3)],
            [r(1, 3), r(1, 3), r(1, 3)],
        ]);
        let doubled = rational([[2, 0, 0], [0, 1, 0], [0, 0, 1]]);
        let large = Matrix::new([
            [r(1 << 40, 3), r(0, 1), r(0, 1)],
            [r(0, 1), r(1, (1 << 40) + 1), r(0, 1)],
            [r(0, 1), r(0, 1), r(1, 1)],
        ]);
        let (mut integer, mut not_integer) = (0, 0);
        for p in [obverse, doubled, large] {
            let q = p.inverse().unwrap();
            for w in &ops {
                let expected = conjugated_rational(&q, w, &p, OP);
                match conjugated_small(&q, w, &p) {
                    Ok(found) => {
                        assert_eq!(Ok(found), expected, "{p:?} {w:?}");
                        match found {
                            Some(_) => integer += 1,
                            None => not_integer += 1,
                        }
                    }
                    Err(DoesNotFit) => assert!(p == large, "{p:?} {w:?}"),
                }
                assert_eq!(conjugated(&q, w, &p, OP), expected, "{p:?} {w:?}");
            }
        }
        // Both answers occur on the path in i64.
        assert!(integer > 0 && not_integer > 0);
    }

    /// The conjugates P⁻¹WP of the operations `ops` under each basis `bases`, in i64 where they
    /// fit and in rationals: the same; how many are integer matrices and how many are not.
    fn conjugates_alike<const N: usize>(
        ops: &[Matrix<Rational, N>],
        bases: &[Matrix<Rational, N>],
        wide: &Matrix<Rational, N>,
    ) -> (usize, usize) {
        const OP: &str = "test";
        let (mut integer, mut not_integer) = (0, 0);
        for p in bases.iter().chain([wide]) {
            let q = p.inverse().unwrap();
            for w in ops {
                let expected = conjugated_rational(&q, w, p, OP);
                match conjugated_small(&q, w, p) {
                    Ok(found) => {
                        assert_eq!(Ok(found), expected, "{p:?} {w:?}");
                        match found {
                            Some(_) => integer += 1,
                            None => not_integer += 1,
                        }
                    }
                    Err(DoesNotFit) => assert!(p == wide, "{p:?} {w:?}"),
                }
                assert_eq!(conjugated(&q, w, p, OP), expected, "{p:?} {w:?}");
            }
        }
        (integer, not_integer)
    }

    #[test]
    fn a_conjugate_in_i64_is_the_conjugate_in_rationals_on_the_line_and_in_the_plane() {
        use crate::catalogue::{CatalogueKey, LinePointGroup, PlanePointGroup};
        let r = |n, d| Rational::new(n, d).unwrap();
        // The operations of every setting of the plane point groups, under a shear, a doubled
        // axis, a basis of denominators 3 and one whose scaled entries leave i64.
        let mut plane = Vec::new();
        for group in PlanePointGroup::ALL {
            for setting in group.settings() {
                for op in setting.operations() {
                    plane.push(op.linear_part().to_rational().unwrap());
                }
            }
        }
        let bases = [
            Matrix::new([[r(1, 1), r(1, 1)], [r(0, 1), r(1, 1)]]),
            Matrix::new([[r(2, 1), r(0, 1)], [r(0, 1), r(1, 1)]]),
            Matrix::new([[r(2, 3), r(1, 3)], [r(-1, 3), r(1, 3)]]),
        ];
        let wide = Matrix::new([[r(1 << 40, 3), r(0, 1)], [r(0, 1), r(1, (1 << 40) + 1)]]);
        let (integer, not_integer) = conjugates_alike(&plane, &bases, &wide);
        assert!(integer > 0 && not_integer > 0);
        // On the line every conjugate is the operation itself.
        let mut line = Vec::new();
        for group in LinePointGroup::ALL {
            for setting in group.settings() {
                for op in setting.operations() {
                    line.push(op.linear_part().to_rational().unwrap());
                }
            }
        }
        let bases = [Matrix::new([[r(2, 1)]]), Matrix::new([[r(1, 3)]])];
        let (_, not_integer) = conjugates_alike(&line, &bases, &Matrix::new([[r(1 << 40, 3)]]));
        assert_eq!(not_integer, 0);
    }

    #[test]
    fn the_echelon_form_and_null_space_are_exact_beyond_the_range_of_the_rationals() {
        const OP: &str = "test";
        let max = i64::MAX;
        // Two rows spanning the plane z = 0 whose elimination leaves the range of the rationals.
        assert_eq!(
            integer_primitive_echelon(&[[max, 1, 0], [1, max, 0]], OP),
            Ok((vec![[1, 0, 0], [0, 1, 0]], vec![0, 1]))
        );
        // i64::MIN is below the range of a rational and is solved in exact fractions.
        assert_eq!(
            integer_primitive_echelon(&[[i64::MIN, 0]], OP),
            Ok((vec![[1, 0]], vec![0]))
        );
        assert_eq!(
            integer_nullspace(&[[max, max - 1]], OP),
            Ok(vec![[-(max - 1), max]])
        );
        // A result of −2⁶³ is out of range on either path: (−1, −2⁶³, 2) is the null vector of
        // both systems, the second solved in exact fractions after an overflow on the way.
        for rows in [
            vec![[2, 0, 1], [0, 1, 1 << 62]],
            vec![[2, 0, 1], [0, 1, 1 << 62], [0, -2, i64::MIN]],
        ] {
            assert_eq!(
                integer_nullspace(&rows, OP),
                Err(Error::Overflow { operation: OP })
            );
        }
        // The same results as in rationals where everything fits: the plane x + y = z.
        assert_eq!(
            integer_nullspace(&[[2, 2, -2]], OP),
            Ok(vec![[-1, 1, 0], [1, 0, 1]])
        );
        // A null vector whose coprime components exceed the range is an overflow.
        assert_eq!(
            integer_nullspace(&[[max, max - 1, 0], [0, max - 2, max - 3]], OP),
            Err(Error::Overflow { operation: OP })
        );
        // An inconsistent system has no solution; a consistent one keeps its right-hand side.
        let f = |x: i64| BigFraction::integer(&BigInt::from_i64(x));
        assert!(reduced(vec![([f(1), f(0)], f(1)), ([f(2), f(0)], f(3))]).is_none());
        let (rows, pivots) = reduced(vec![([f(2), f(0)], f(1))]).unwrap();
        assert_eq!(
            (rows[0].1.to_rational(OP), pivots),
            (Rational::new(1, 2), vec![0])
        );
    }

    #[test]
    fn the_echelon_form_and_null_space_in_integers_are_those_in_exact_fractions() {
        let max = i64::MAX;
        let ends: Vec<[i64; 3]> = vec![
            [i64::MIN, 0, 0],
            [i64::MIN, 1, 0],
            [1, i64::MIN, 0],
            [-1, i64::MIN, 0],
            [0, i64::MIN, i64::MIN],
            [max, max - 1, 0],
            [1, max, 0],
            [0, -max, max],
            [2, 0, 1],
            [0, 1, 1 << 62],
        ];
        let small: Vec<[i64; 3]> = (0..125)
            .map(|i| [i % 5 - 2, i / 5 % 5 - 2, i / 25 - 2])
            .collect();
        let mut sets: Vec<Vec<[i64; 3]>> = Vec::new();
        for &a in ends.iter().chain(&small) {
            // Alone, after a zero vector and before one.
            sets.extend([vec![a], vec![[0; 3], a], vec![a, [0; 3]]]);
            for &b in ends.iter().chain(small.iter().step_by(3)) {
                sets.push(vec![a, b]);
            }
        }
        for (i, &a) in small.iter().enumerate().step_by(4) {
            for &b in small[i..].iter().step_by(5) {
                for &c in small.iter().step_by(7) {
                    sets.push(vec![a, b, c]);
                }
            }
        }
        for set in &sets {
            same_in_integers(set);
            // Vectors of small entries never leave the integers.
            if set.iter().flatten().all(|x| x.unsigned_abs() <= 2) {
                assert!(integer_echelon(set).is_some(), "{set:?}");
                assert!(integer_kernel(set).is_some(), "{set:?}");
            }
        }
        // On the line: every small value and the ends, alone and in pairs.
        let line: Vec<[i64; 1]> = [i64::MIN, -max, -3, -2, -1, 0, 1, 2, 3, max]
            .into_iter()
            .map(|x| [x])
            .collect();
        for &a in &line {
            same_in_integers(&[a]);
            for &b in &line {
                same_in_integers(&[a, b]);
            }
        }
        // In the plane: lines and pairs of small vectors.
        let plane: Vec<[i64; 2]> = (0..25).map(|i| [i % 5 - 2, i / 5 - 2]).collect();
        for &a in &plane {
            same_in_integers(&[a]);
            for &b in &plane {
                same_in_integers(&[a, b]);
                assert!(integer_echelon(&[a, b]).is_some());
            }
        }
        // In four dimensions a pivot of −2¹²⁷ appears on the way, whose sign cannot change in
        // `i128`: the rows are computed again in exact fractions.
        let rows = [[i64::MIN, 1, 0, 0], [0, 2, 0, 1], [1, 0, i64::MIN, 0]];
        assert!(integer_echelon(&rows).is_none());
        same_in_integers(&rows);
    }

    /// The echelon form and null space of integer vectors are those of the elimination in exact
    /// fractions, overflows included.
    fn same_in_integers<const N: usize>(set: &[[i64; N]]) {
        const OP: &str = "test";
        let fractions = fractions_of(set);
        assert_eq!(
            integer_primitive_echelon(set, OP),
            primitive_echelon(&fractions, OP),
            "{set:?}"
        );
        assert_eq!(
            integer_nullspace(set, OP),
            primitive_rows(&nullspace(&fractions), OP),
            "{set:?}"
        );
        assert_eq!(integer_rank(set), echelon(&fractions).1.len(), "{set:?}");
    }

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
    fn the_fractional_part_and_the_lowest_terms() {
        let r = |n, d| BigFraction::of(Rational::new(n, d).unwrap());
        let rational = |x: BigFraction| x.to_rational("test").unwrap();
        assert_eq!(rational(r(7, 3).fract()), Rational::new(1, 3).unwrap());
        assert_eq!(rational(r(-7, 3).fract()), Rational::new(2, 3).unwrap());
        assert_eq!(rational(r(3, 1).fract()), Rational::ZERO);
        // 3/2 · 4 / 4 = 12/8, in lowest terms 3/2.
        let unreduced = r(3, 2).mul(&r(4, 1)).div(&r(4, 1)).unwrap();
        assert_eq!(unreduced.den.to_i64(), Some(8));
        let lowest = unreduced.lowest();
        assert_eq!(
            (lowest.num.to_i64(), lowest.den.to_i64()),
            (Some(3), Some(2))
        );
        assert_eq!(r(0, 1).mul(&r(5, 7)).lowest().den.to_i64(), Some(1));
        assert_eq!(r(-6, 2).to_i64(), Some(-3));
        assert_eq!(r(1, 2).to_i64(), None);
        assert_eq!(
            r(-1, 2).abs().cmp_value(&r(1, 2)),
            std::cmp::Ordering::Equal
        );
    }

    /// Fractions as the steps of a point in floating point make them: binary fractions of doubles
    /// (normal, subnormal, near `f64::MAX`), with small denominators, unreduced, and products whose
    /// terms do not fit in an `i128`, each with its negative.
    fn fractions() -> Vec<BigFraction> {
        let r = |n, d| BigFraction::of(Rational::new(n, d).unwrap());
        let double = BigFraction::from_f64;
        let mut values = vec![
            r(0, 1),
            r(1, 1),
            r(7, 1),
            r(1, 3),
            r(2, 3),
            r(5, 12),
            r(i64::MAX, 3),
            r(3, 2).mul(&r(4, 1)).div(&r(4, 1)).unwrap(),
            double(1.0 / 3.0),
            double(2.0 / 3.0),
            double(0.3),
            double(1e-5),
            double(1e-9),
            double(1e30),
            double(1e-310),
            double(3e-310),
            double(5e-324),
            double(f64::MIN_POSITIVE),
            double(f64::MAX),
            double(1.0 / 3.0).sub(&r(1, 3)),
            double(1e-5).mul(&double(1e-9)),
            double(1e-310).mul(&double(3e-310)).add(&r(1, 3)),
        ];
        let negatives: Vec<BigFraction> = values.iter().map(|x| r(0, 1).sub(x)).collect();
        values.extend(negatives);
        values
    }

    #[test]
    fn sums_over_the_least_common_denominator_have_the_values_over_the_product() {
        // n₁/d₁ ± n₂/d₂ against (n₁·d₂ ± n₂·d₁)/(d₁·d₂), the comparison against that of n₁·d₂ and
        // n₂·d₁, and the lowest terms against the value, for every pair, and for scalar products
        // of three terms, as the steps of a point in floating point form them.
        let same = |x: &BigFraction, num: &BigInt, den: &BigInt| x.num.mul(den) == num.mul(&x.den);
        let values = fractions();
        for a in &values {
            for b in &values {
                let (left, right) = (a.num.mul(&b.den), b.num.mul(&a.den));
                let product = a.den.mul(&b.den);
                let (sum, difference) = (a.add(b), a.sub(b));
                assert!(same(&sum, &left.add(&right), &product), "{a:?} + {b:?}");
                assert!(
                    same(&difference, &left.sub(&right), &product),
                    "{a:?} − {b:?}"
                );
                assert!(sum.den > BigInt::from_i64(0) && difference.den > BigInt::from_i64(0));
                assert_eq!(a.cmp_value(b), left.cmp(&right), "{a:?} against {b:?}");
            }
            let lowest = a.lowest();
            assert!(same(&lowest, &a.num, &a.den), "{a:?}");
            assert_eq!(lowest.num.gcd(&lowest.den), BigInt::from_i64(1), "{a:?}");
        }
        for (i, x) in values.iter().enumerate() {
            let y = &values[(i + 5) % values.len()];
            let z = &values[(i + 11) % values.len()];
            let terms = [x.mul(y), y.mul(z), z.mul(x)];
            let sum = terms
                .iter()
                .fold(BigFraction::of(Rational::ZERO), |s, t| s.add(t));
            let (num, den) = terms
                .iter()
                .fold((BigInt::from_i64(0), BigInt::from_i64(1)), |(n, d), t| {
                    (n.mul(&t.den).add(&t.num.mul(&d)), d.mul(&t.den))
                });
            assert!(same(&sum, &num, &den), "{x:?}, {y:?}, {z:?}");
        }
        // The binary fractions of 1/3 and 2/3 share the denominator 2⁵⁴ of their sum, whose
        // product with theirs would be 2¹⁰⁷.
        let sum = BigFraction::from_f64(1.0 / 3.0).add(&BigFraction::from_f64(2.0 / 3.0));
        assert_eq!(sum.den, BigInt::from_i64(1 << 54));
    }
}

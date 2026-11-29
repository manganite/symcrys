//! A signed integer of 256 bits for exact intermediate values: determinants, dot products and
//! fractions of 64-bit integers that do not fit in `i128`. It is never returned to a caller; a
//! result is converted back to `i64`, `i128` or a reduced fraction, or refused as an overflow.

use std::cmp::Ordering;

/// Sign and magnitude, the magnitude in four little-endian 64-bit limbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wide {
    negative: bool,
    magnitude: [u64; 4],
}

impl Wide {
    pub(crate) const ZERO: Self = Self {
        negative: false,
        magnitude: [0; 4],
    };

    /// The exact value of an `i128`.
    #[allow(clippy::cast_possible_truncation)]
    pub(crate) fn from_i128(v: i128) -> Self {
        let m = v.unsigned_abs();
        Self {
            negative: v < 0,
            magnitude: [m as u64, (m >> 64) as u64, 0, 0],
        }
    }

    /// The exact product with a 64-bit integer; the caller keeps the result below 2²⁵⁶.
    pub(crate) fn mul_i64(self, f: i64) -> Self {
        let magnitude = mul_small(self.magnitude, f.unsigned_abs());
        Self {
            negative: (self.negative != (f < 0)) && magnitude != [0; 4],
            magnitude,
        }
    }

    /// The exact product of 64-bit integers; up to three factors fit (189 bits).
    pub(crate) fn product(factors: &[i64]) -> Self {
        debug_assert!(factors.len() <= 3);
        let mut negative = false;
        let mut magnitude = [1_u64, 0, 0, 0];
        for &f in factors {
            negative ^= f < 0;
            magnitude = mul_small(magnitude, f.unsigned_abs());
        }
        let zero = magnitude == [0; 4];
        Self {
            negative: negative && !zero,
            magnitude,
        }
    }

    /// The exact sum; the operands of the crate stay far below 2²⁵⁵.
    pub(crate) fn add(self, other: Self) -> Self {
        if self.negative == other.negative {
            return Self {
                negative: self.negative,
                magnitude: add_magnitudes(self.magnitude, other.magnitude),
            };
        }
        match cmp_magnitudes(self.magnitude, other.magnitude) {
            Ordering::Equal => Self::ZERO,
            Ordering::Greater => Self {
                negative: self.negative,
                magnitude: sub_magnitudes(self.magnitude, other.magnitude),
            },
            Ordering::Less => Self {
                negative: other.negative,
                magnitude: sub_magnitudes(other.magnitude, self.magnitude),
            },
        }
    }

    /// The negated value.
    pub(crate) fn neg(self) -> Self {
        Self {
            negative: !self.negative && self.magnitude != [0; 4],
            magnitude: self.magnitude,
        }
    }

    pub(crate) fn is_zero(self) -> bool {
        self.magnitude == [0; 4]
    }

    /// The value as an `i128`, if it fits.
    pub(crate) fn to_i128(self) -> Option<i128> {
        let [lo, hi, a, b] = self.magnitude;
        if a != 0 || b != 0 {
            return None;
        }
        let m = (u128::from(hi) << 64) | u128::from(lo);
        if self.negative {
            0_i128.checked_sub_unsigned(m)
        } else {
            i128::try_from(m).ok()
        }
    }

    /// The value as an `i64` of magnitude below 2⁶³, if it is one.
    pub(crate) fn to_i64(self) -> Option<i64> {
        let v = i64::try_from(self.to_i128()?).ok()?;
        (v != i64::MIN).then_some(v)
    }

    /// The fraction `num/den` in lowest terms, as its sign and the magnitudes of numerator and
    /// denominator, if both are below 2⁶³; `None` for a larger one or a zero denominator.
    pub(crate) fn reduced_fraction(num: Self, den: Self) -> Option<(bool, u64, u64)> {
        if den.is_zero() {
            return None;
        }
        let g = gcd_magnitudes(num.magnitude, den.magnitude);
        let n = div_rem_magnitudes(num.magnitude, g).0;
        let d = div_rem_magnitudes(den.magnitude, g).0;
        let small =
            |m: [u64; 4]| (m[1] == 0 && m[2] == 0 && m[3] == 0 && m[0] < 1 << 63).then_some(m[0]);
        Some((
            num.negative != den.negative && !num.is_zero(),
            small(n)?,
            small(d)?,
        ))
    }
}

/// `a` shifted left by one bit; the caller keeps it below 2²⁵⁶.
fn shl1(a: [u64; 4]) -> [u64; 4] {
    debug_assert!(a[3] >> 63 == 0, "shift beyond 256 bits");
    [
        a[0] << 1,
        (a[1] << 1) | (a[0] >> 63),
        (a[2] << 1) | (a[1] >> 63),
        (a[3] << 1) | (a[2] >> 63),
    ]
}

/// Quotient and remainder of magnitudes, by binary long division; `b` is non-zero.
fn div_rem_magnitudes(a: [u64; 4], b: [u64; 4]) -> ([u64; 4], [u64; 4]) {
    debug_assert!(b != [0; 4]);
    let mut q = [0_u64; 4];
    let mut r = [0_u64; 4];
    for i in (0..256).rev() {
        r = shl1(r);
        r[0] |= (a[i / 64] >> (i % 64)) & 1;
        if cmp_magnitudes(r, b) != Ordering::Less {
            r = sub_magnitudes(r, b);
            q[i / 64] |= 1 << (i % 64);
        }
    }
    (q, r)
}

/// The greatest common divisor of magnitudes, by Euclid's algorithm; `gcd(0, b) = b`.
fn gcd_magnitudes(mut a: [u64; 4], mut b: [u64; 4]) -> [u64; 4] {
    while b != [0; 4] {
        let r = div_rem_magnitudes(a, b).1;
        a = b;
        b = r;
    }
    a
}

#[allow(clippy::cast_possible_truncation)]
fn mul_small(a: [u64; 4], b: u64) -> [u64; 4] {
    let mut out = [0_u64; 4];
    let mut carry = 0_u128;
    for (o, &limb) in out.iter_mut().zip(&a) {
        let t = u128::from(limb) * u128::from(b) + carry;
        *o = t as u64;
        carry = t >> 64;
    }
    debug_assert_eq!(carry, 0, "product beyond 256 bits");
    out
}

fn add_magnitudes(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut out = [0_u64; 4];
    let mut carry = false;
    for i in 0..4 {
        let (s, c1) = a[i].overflowing_add(b[i]);
        let (s, c2) = s.overflowing_add(u64::from(carry));
        out[i] = s;
        carry = c1 || c2;
    }
    debug_assert!(!carry, "sum beyond 256 bits");
    out
}

/// `a - b` for `a >= b`.
fn sub_magnitudes(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut out = [0_u64; 4];
    let mut borrow = false;
    for i in 0..4 {
        let (d, b1) = a[i].overflowing_sub(b[i]);
        let (d, b2) = d.overflowing_sub(u64::from(borrow));
        out[i] = d;
        borrow = b1 || b2;
    }
    debug_assert!(!borrow);
    out
}

fn cmp_magnitudes(a: [u64; 4], b: [u64; 4]) -> Ordering {
    a.iter().rev().cmp(b.iter().rev())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn products_and_sums_beyond_i128_are_exact() {
        let big = Wide::product(&[i64::MAX, i64::MAX, i64::MAX]);
        assert_eq!(big.to_i128(), None);
        assert_eq!(big.add(big.neg()), Wide::ZERO);
        // (2⁶³ - 1)³ - (2⁶³ - 1)²·(2⁶³ - 2) = (2⁶³ - 1)²
        let d = big.add(Wide::product(&[i64::MAX, i64::MAX, -(i64::MAX - 1)]));
        assert_eq!(d, Wide::product(&[i64::MAX, i64::MAX]));
        assert_eq!(Wide::product(&[i64::MIN]).to_i64(), None);
        assert_eq!(
            Wide::product(&[i64::MIN]).to_i128(),
            Some(i128::from(i64::MIN))
        );
        assert_eq!(Wide::product(&[-3, 0, 5]), Wide::ZERO);
        assert_eq!(Wide::product(&[-3, 5]).to_i64(), Some(-15));
        // (-2⁶³)² = 2¹²⁶ fits in i128; twice it fits only negated, as i128::MIN = -2¹²⁷.
        let square = Wide::product(&[i64::MIN, i64::MIN]);
        assert_eq!(square.to_i128(), Some(1 << 126));
        assert_eq!(square.add(square).to_i128(), None);
        assert_eq!(square.neg().add(square.neg()).to_i128(), Some(i128::MIN));
    }

    #[test]
    fn fractions_beyond_i128_reduce_exactly() {
        // (2⁶² · 3 · (2⁶³ - 1)) / (2⁶² · 5 · (2⁶³ - 1)) = 3/5
        let num = Wide::product(&[1 << 62, 3, i64::MAX]);
        let den = Wide::product(&[1 << 62, -5, i64::MAX]);
        assert_eq!(Wide::reduced_fraction(num, den), Some((true, 3, 5)));
        assert_eq!(Wide::reduced_fraction(Wide::ZERO, den), Some((false, 0, 1)));
        assert_eq!(Wide::reduced_fraction(num, Wide::ZERO), None);
        assert_eq!(Wide::reduced_fraction(num, Wide::product(&[1])), None);
        assert_eq!(
            Wide::from_i128(-(1 << 100)).mul_i64(-(1 << 40)),
            Wide::product(&[1 << 62, 1 << 62, 1 << 16])
        );
    }
}

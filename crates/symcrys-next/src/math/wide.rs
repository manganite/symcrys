//! A signed integer of 256 bits for exact decisions: determinants and dot products of 64-bit
//! integers whose intermediate values do not fit in `i128`. It is never returned to a caller; a
//! result is converted back to `i64` or `i128` or refused as an overflow.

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
}

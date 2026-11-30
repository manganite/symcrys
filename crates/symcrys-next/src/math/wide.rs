//! Signed integers of `64 · L` bits for exact intermediate values: determinants, dot products and
//! fractions of 64-bit integers and rationals that do not fit in `i128`. They are never returned
//! to a caller; a result is converted back to `i64`, `i128` or a reduced fraction, or refused as
//! an overflow.
//!
//! Every operation keeps its result below `2^(64 · L)`; the callers choose `L` so that this holds
//! for every input (`debug_assert`s check it).

use std::cmp::Ordering;

use super::integer::gcd_u128;

/// Sign and magnitude, the magnitude in `L` little-endian 64-bit limbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wide<const L: usize> {
    negative: bool,
    magnitude: [u64; L],
}

/// 256 bits: determinants of integer matrices of order 3 or less (189 bits).
pub(crate) type Wide256 = Wide<4>;

/// 832 bits: determinants and cofactors of rational matrices of order 3 or less, scaled to
/// integers: row multipliers below 2¹⁸⁹, entries below 2¹⁸⁹, determinants below 2⁵⁷¹, cofactors
/// times a multiplier below 2⁵⁶⁹.
pub(crate) type Wide832 = Wide<13>;

/// 1152 bits: the ends x ± t of an interval about a finite `f64` x below 2⁶³ in magnitude, with
/// 0 < t < 1, scaled by 2¹⁰⁷⁴ to integers (below 2¹¹³⁸), and the steps of the continued fraction
/// between them.
pub(crate) type Wide1152 = Wide<18>;

impl<const L: usize> Wide<L> {
    pub(crate) const ZERO: Self = Self {
        negative: false,
        magnitude: [0; L],
    };

    fn from_magnitude(negative: bool, magnitude: [u64; L]) -> Self {
        let zero = magnitude.iter().all(|&x| x == 0);
        Self {
            negative: negative && !zero,
            magnitude,
        }
    }

    /// The exact value of an `i128`.
    #[allow(clippy::cast_possible_truncation)]
    pub(crate) fn from_i128(v: i128) -> Self {
        debug_assert!(L >= 2);
        let m = v.unsigned_abs();
        let mut magnitude = [0; L];
        magnitude[0] = m as u64;
        magnitude[1] = (m >> 64) as u64;
        Self::from_magnitude(v < 0, magnitude)
    }

    /// The exact value of an `i64`.
    pub(crate) fn from_i64(v: i64) -> Self {
        let mut magnitude = [0; L];
        magnitude[0] = v.unsigned_abs();
        Self::from_magnitude(v < 0, magnitude)
    }

    /// The exact product of 64-bit integers.
    pub(crate) fn product(factors: &[i64]) -> Self {
        let mut out = Self::from_i64(1);
        for &f in factors {
            out = out.mul_i64(f);
        }
        out
    }

    /// The exact product with a 64-bit integer.
    pub(crate) fn mul_i64(self, f: i64) -> Self {
        Self::from_magnitude(
            self.negative != (f < 0),
            mul_small(self.magnitude, f.unsigned_abs()),
        )
    }

    /// The exact product.
    pub(crate) fn mul(self, other: Self) -> Self {
        Self::from_magnitude(
            self.negative != other.negative,
            mul_magnitudes(self.magnitude, other.magnitude),
        )
    }

    /// The exact sum.
    pub(crate) fn add(self, other: Self) -> Self {
        if self.negative == other.negative {
            return Self::from_magnitude(
                self.negative,
                add_magnitudes(self.magnitude, other.magnitude),
            );
        }
        match cmp_magnitudes(&self.magnitude, &other.magnitude) {
            Ordering::Equal => Self::ZERO,
            Ordering::Greater => Self::from_magnitude(
                self.negative,
                sub_magnitudes(self.magnitude, other.magnitude),
            ),
            Ordering::Less => Self::from_magnitude(
                other.negative,
                sub_magnitudes(other.magnitude, self.magnitude),
            ),
        }
    }

    /// The negated value.
    pub(crate) fn neg(self) -> Self {
        Self::from_magnitude(!self.negative, self.magnitude)
    }

    pub(crate) fn is_zero(self) -> bool {
        self.magnitude.iter().all(|&x| x == 0)
    }

    /// The magnitude as a `u128`, if it fits.
    fn magnitude_u128(&self) -> Option<u128> {
        if self.magnitude.iter().skip(2).any(|&x| x != 0) {
            return None;
        }
        let limb = |i: usize| self.magnitude.get(i).copied().unwrap_or(0);
        Some((u128::from(limb(1)) << 64) | u128::from(limb(0)))
    }

    /// The value as an `i128`, if it fits.
    pub(crate) fn to_i128(self) -> Option<i128> {
        let m = self.magnitude_u128()?;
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

    /// The value times 2^`bits`.
    pub(crate) fn shl(self, bits: u32) -> Self {
        Self::from_magnitude(self.negative, shl(self.magnitude, bits))
    }

    /// The exact difference.
    pub(crate) fn sub(self, other: Self) -> Self {
        self.add(other.neg())
    }

    /// Quotient and remainder of non-negative values by a positive divisor.
    pub(crate) fn div_rem(self, divisor: Self) -> (Self, Self) {
        debug_assert!(!self.negative && !divisor.negative && !divisor.is_zero());
        let (q, r) = div_rem_magnitudes(self.magnitude, &divisor.magnitude);
        (
            Self::from_magnitude(false, q),
            Self::from_magnitude(false, r),
        )
    }

    /// The least common multiple of the magnitude and the positive `d`.
    pub(crate) fn lcm_i64(self, d: i64) -> Self {
        debug_assert!(d > 0);
        let d = d.unsigned_abs();
        // gcd(self, d) = gcd(self mod d, d), with one division by a single limb.
        let mut g = [0_u64; L];
        g[0] = u64::try_from(gcd_u128(
            u128::from(short_div_rem(&self.magnitude, d).1),
            u128::from(d),
        ))
        .expect("a divisor of a 64-bit number");
        Self::from_magnitude(false, div_rem_magnitudes(self.magnitude, &g).0)
            .mul_i64(i64::try_from(d).expect("a positive i64"))
    }

    /// The quotient by a non-zero divisor of the value.
    pub(crate) fn div_exact(self, divisor: Self) -> Self {
        let (q, r) = div_rem_magnitudes(self.magnitude, &divisor.magnitude);
        debug_assert!(r.iter().all(|&x| x == 0), "not a divisor");
        Self::from_magnitude(self.negative != divisor.negative, q)
    }

    /// The fraction `num/den` in lowest terms, as its sign and the magnitudes of numerator and
    /// denominator, if both are below 2⁶³; `None` for a larger one or a zero denominator.
    pub(crate) fn reduced_fraction(num: Self, den: Self) -> Option<(bool, u64, u64)> {
        if den.is_zero() {
            return None;
        }
        let negative = num.negative != den.negative && !num.is_zero();
        let small = |m: u128| u64::try_from(m).ok().filter(|&m| m < 1 << 63);
        // Fast path: both magnitudes fit in u128.
        if let (Some(n), Some(d)) = (num.magnitude_u128(), den.magnitude_u128()) {
            let g = gcd_u128(n, d);
            return Some((negative, small(n / g)?, small(d / g)?));
        }
        let g = gcd_magnitudes(num.magnitude, den.magnitude);
        let n = Self::from_magnitude(false, div_rem_magnitudes(num.magnitude, &g).0);
        let d = Self::from_magnitude(false, div_rem_magnitudes(den.magnitude, &g).0);
        Some((
            negative,
            small(n.magnitude_u128()?)?,
            small(d.magnitude_u128()?)?,
        ))
    }
}

impl<const L: usize> PartialOrd for Wide<L> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<const L: usize> Ord for Wide<L> {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => cmp_magnitudes(&self.magnitude, &other.magnitude),
            (true, true) => cmp_magnitudes(&other.magnitude, &self.magnitude),
        }
    }
}

/// Quotient and remainder by a single limb `d > 0`.
#[allow(clippy::cast_possible_truncation)]
fn short_div_rem<const L: usize>(a: &[u64; L], d: u64) -> ([u64; L], u64) {
    let d = u128::from(d);
    let mut q = [0_u64; L];
    let mut rem = 0_u128;
    for i in (0..L).rev() {
        let cur = (rem << 64) | u128::from(a[i]);
        q[i] = (cur / d) as u64;
        rem = cur % d;
    }
    (q, rem as u64)
}

#[allow(clippy::cast_possible_truncation)]
fn mul_small<const L: usize>(a: [u64; L], b: u64) -> [u64; L] {
    let mut out = [0_u64; L];
    let mut carry = 0_u128;
    for (o, &limb) in out.iter_mut().zip(&a) {
        let t = u128::from(limb) * u128::from(b) + carry;
        *o = t as u64;
        carry = t >> 64;
    }
    debug_assert_eq!(carry, 0, "product beyond {} bits", 64 * L);
    out
}

#[allow(clippy::cast_possible_truncation)]
fn mul_magnitudes<const L: usize>(a: [u64; L], b: [u64; L]) -> [u64; L] {
    let mut out = [0_u64; L];
    for (i, &x) in a.iter().enumerate() {
        if x == 0 {
            continue;
        }
        let mut carry = 0_u128;
        for (j, &y) in b.iter().enumerate() {
            if i + j >= L {
                debug_assert!(y == 0 && carry == 0, "product beyond {} bits", 64 * L);
                continue;
            }
            let t = u128::from(out[i + j]) + u128::from(x) * u128::from(y) + carry;
            out[i + j] = t as u64;
            carry = t >> 64;
        }
        debug_assert_eq!(carry, 0, "product beyond {} bits", 64 * L);
    }
    out
}

fn add_magnitudes<const L: usize>(a: [u64; L], b: [u64; L]) -> [u64; L] {
    let mut out = [0_u64; L];
    let mut carry = false;
    for i in 0..L {
        let (s, c1) = a[i].overflowing_add(b[i]);
        let (s, c2) = s.overflowing_add(u64::from(carry));
        out[i] = s;
        carry = c1 || c2;
    }
    debug_assert!(!carry, "sum beyond {} bits", 64 * L);
    out
}

/// `a - b` for `a >= b`.
fn sub_magnitudes<const L: usize>(a: [u64; L], b: [u64; L]) -> [u64; L] {
    let mut out = [0_u64; L];
    let mut borrow = false;
    for i in 0..L {
        let (d, b1) = a[i].overflowing_sub(b[i]);
        let (d, b2) = d.overflowing_sub(u64::from(borrow));
        out[i] = d;
        borrow = b1 || b2;
    }
    debug_assert!(!borrow);
    out
}

fn cmp_magnitudes<const L: usize>(a: &[u64; L], b: &[u64; L]) -> Ordering {
    a.iter().rev().cmp(b.iter().rev())
}

fn trailing_zeros<const L: usize>(a: &[u64; L]) -> u32 {
    let mut n = 0;
    for &limb in a {
        if limb != 0 {
            return n + limb.trailing_zeros();
        }
        n += 64;
    }
    n
}

fn shr<const L: usize>(a: [u64; L], bits: u32) -> [u64; L] {
    let (limbs, rest) = ((bits / 64) as usize, bits % 64);
    let mut out = [0_u64; L];
    for i in 0..L.saturating_sub(limbs) {
        let lo = a[i + limbs] >> rest;
        let hi = if rest > 0 && i + limbs + 1 < L {
            a[i + limbs + 1] << (64 - rest)
        } else {
            0
        };
        out[i] = lo | hi;
    }
    out
}

fn shl<const L: usize>(a: [u64; L], bits: u32) -> [u64; L] {
    let (limbs, rest) = ((bits / 64) as usize, bits % 64);
    let mut out = [0_u64; L];
    for i in limbs..L {
        let lo = a[i - limbs] << rest;
        let hi = if rest > 0 && i > limbs {
            a[i - limbs - 1] >> (64 - rest)
        } else {
            0
        };
        out[i] = lo | hi;
    }
    debug_assert_eq!(shr(out, bits), a, "shift beyond {} bits", 64 * L);
    out
}

/// The number of significant bits.
#[allow(clippy::cast_possible_truncation)]
fn bit_length<const L: usize>(a: &[u64; L]) -> u32 {
    a.iter()
        .rposition(|&x| x != 0)
        .map_or(0, |i| 64 * i as u32 + (64 - a[i].leading_zeros()))
}

/// Quotient and remainder of magnitudes; `b` is non-zero. A divisor of one limb divides limb by
/// limb; a larger one by shift and subtraction, one step per bit of the quotient.
#[allow(clippy::cast_possible_truncation)]
fn div_rem_magnitudes<const L: usize>(a: [u64; L], b: &[u64; L]) -> ([u64; L], [u64; L]) {
    debug_assert!(b.iter().any(|&x| x != 0));
    if b.iter().skip(1).all(|&x| x == 0) {
        let (q, rem) = short_div_rem(&a, b[0]);
        let mut r = [0_u64; L];
        r[0] = rem;
        return (q, r);
    }
    let (na, nb) = (bit_length(&a), bit_length(b));
    let mut q = [0_u64; L];
    let mut r = a;
    if na < nb {
        return (q, r);
    }
    let shift = na - nb;
    let mut d = shl(*b, shift);
    for s in (0..=shift).rev() {
        if cmp_magnitudes(&r, &d) != Ordering::Less {
            r = sub_magnitudes(r, d);
            q[(s / 64) as usize] |= 1 << (s % 64);
        }
        d = shr(d, 1);
    }
    (q, r)
}

/// The greatest common divisor of magnitudes, `gcd(0, b) = b`: Euclid's steps while the operands
/// differ much in size (one division removes the difference), then the binary algorithm, and
/// native arithmetic once both fit in `u128`.
#[allow(clippy::cast_possible_truncation)]
fn gcd_magnitudes<const L: usize>(mut a: [u64; L], mut b: [u64; L]) -> [u64; L] {
    let zero = [0_u64; L];
    loop {
        if a == zero {
            return b;
        }
        if b == zero {
            return a;
        }
        let fits = |m: &[u64; L]| m.iter().skip(2).all(|&x| x == 0);
        if fits(&a) && fits(&b) {
            let u = |m: &[u64; L]| {
                (u128::from(m.get(1).copied().unwrap_or(0)) << 64) | u128::from(m[0])
            };
            let g = gcd_u128(u(&a), u(&b));
            let mut out = [0_u64; L];
            out[0] = g as u64;
            if L > 1 {
                out[1] = (g >> 64) as u64;
            }
            return out;
        }
        if cmp_magnitudes(&a, &b) == Ordering::Less {
            std::mem::swap(&mut a, &mut b);
        }
        if bit_length(&a) - bit_length(&b) <= 8 {
            break;
        }
        a = div_rem_magnitudes(a, &b).1;
    }
    let (za, zb) = (trailing_zeros(&a), trailing_zeros(&b));
    let shift = za.min(zb);
    a = shr(a, za);
    loop {
        b = shr(b, trailing_zeros(&b));
        if cmp_magnitudes(&a, &b) == Ordering::Greater {
            std::mem::swap(&mut a, &mut b);
        }
        b = sub_magnitudes(b, a);
        if b == zero {
            return shl(a, shift);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn products_and_sums_beyond_i128_are_exact() {
        let big = Wide256::product(&[i64::MAX, i64::MAX, i64::MAX]);
        assert_eq!(big.to_i128(), None);
        assert_eq!(big.add(big.neg()), Wide256::ZERO);
        // (2⁶³ - 1)³ - (2⁶³ - 1)²·(2⁶³ - 2) = (2⁶³ - 1)²
        let d = big.add(Wide256::product(&[i64::MAX, i64::MAX, -(i64::MAX - 1)]));
        assert_eq!(d, Wide256::product(&[i64::MAX, i64::MAX]));
        assert_eq!(Wide256::product(&[i64::MIN]).to_i64(), None);
        assert_eq!(
            Wide256::product(&[i64::MIN]).to_i128(),
            Some(i128::from(i64::MIN))
        );
        assert_eq!(Wide256::product(&[-3, 0, 5]), Wide256::ZERO);
        assert_eq!(Wide256::product(&[-3, 5]).to_i64(), Some(-15));
        // (-2⁶³)² = 2¹²⁶ fits in i128; twice it fits only negated, as i128::MIN = -2¹²⁷.
        let square = Wide256::product(&[i64::MIN, i64::MIN]);
        assert_eq!(square.to_i128(), Some(1 << 126));
        assert_eq!(square.add(square).to_i128(), None);
        assert_eq!(square.neg().add(square.neg()).to_i128(), Some(i128::MIN));
        assert_eq!(Wide256::from_i128(i128::MIN).to_i128(), Some(i128::MIN));
        // Products of wide numbers: (2¹⁸⁹)² stays below 2⁸³².
        let cube = Wide832::product(&[i64::MIN, i64::MIN, i64::MIN]);
        assert_eq!(
            cube.mul(cube),
            Wide832::product(&[i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN])
        );
    }

    #[test]
    fn fractions_beyond_i128_reduce_exactly() {
        // (2⁶² · 3 · (2⁶³ - 1)) / (2⁶² · 5 · (2⁶³ - 1)) = 3/5
        let num = Wide256::product(&[1 << 62, 3, i64::MAX]);
        let den = Wide256::product(&[1 << 62, -5, i64::MAX]);
        assert_eq!(Wide256::reduced_fraction(num, den), Some((true, 3, 5)));
        assert_eq!(
            Wide256::reduced_fraction(Wide256::ZERO, den),
            Some((false, 0, 1))
        );
        assert_eq!(Wide256::reduced_fraction(num, Wide256::ZERO), None);
        assert_eq!(Wide256::reduced_fraction(num, Wide256::product(&[1])), None);
        // Beyond 512 bits, with odd and even factors on both sides.
        let a = Wide832::product(&[i64::MAX, i64::MAX - 2, 6, i64::MAX - 4, 1 << 40, 7]);
        let b = Wide832::product(&[i64::MAX, i64::MAX - 2, 4, i64::MAX - 4, 1 << 40, 9]);
        assert_eq!(Wide832::reduced_fraction(a, b.neg()), Some((true, 7, 6)));
        assert_eq!(
            Wide256::from_i128(-(1 << 100)).mul_i64(-(1 << 40)),
            Wide256::product(&[1 << 62, 1 << 62, 1 << 16])
        );
    }

    #[test]
    fn shifts_division_and_gcd_agree_with_u128() {
        let values = [
            0_u128,
            1,
            2,
            3,
            12,
            1 << 63,
            (1 << 64) + 5,
            u128::MAX >> 1,
            0xdead_beef_cafe_babe_1234_5678,
        ];
        let wide = |v: u128| Wide256::from_i128(i128::try_from(v).unwrap()).magnitude;
        for &a in &values {
            for &b in &values[1..] {
                let (q, r) = div_rem_magnitudes(wide(a), &wide(b));
                assert_eq!((q, r), (wide(a / b), wide(a % b)), "{a} / {b}");
                assert_eq!(gcd_magnitudes(wide(a), wide(b)), wide(gcd_u128(a, b)));
            }
        }
        assert_eq!(shl(wide(3), 70), [0, 3 << 6, 0, 0]);
        assert_eq!(shr([0, 3 << 6, 0, 0], 70), wide(3));
        assert_eq!(trailing_zeros(&[0, 0, 8, 0]), 131);
    }
}

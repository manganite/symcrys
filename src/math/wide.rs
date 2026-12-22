//! Signed integers for exact intermediate values: of `64 · L` bits ([`Wide`]) for determinants, dot
//! products and fractions of 64-bit integers and rationals that do not fit in `i128`, and of any
//! length ([`BigInt`]) where the values on the way have no bound known in advance: an exact
//! decision on floating-point input (the metric of a cell), the Hermite normal form where its
//! values on the way pass `i128`, and the exact fractions of `math::exact`, whose size grows with
//! each step of a formula. They are never returned to a caller; a result is converted back
//! to `i64`, `i128` or a reduced fraction, refused as an overflow, or a decision.
//!
//! Both compute on their limbs with the same functions; a `BigInt` that fits in an `i128`
//! computes on the `i128` and falls back to its limbs where a result does not fit. Every operation
//! of a `Wide<L>` keeps its result below `2^(64 · L)`; the callers choose `L` so that this holds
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

    /// Whether the value is below zero.
    pub(crate) fn is_negative(self) -> bool {
        self.negative
    }

    /// The magnitude.
    pub(crate) fn abs(self) -> Self {
        Self::from_magnitude(false, self.magnitude)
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

    /// The value in decimal digits, with a minus sign where it is negative.
    pub(crate) fn to_decimal(self) -> String {
        use std::fmt::Write;
        const CHUNK: i64 = 1_000_000_000_000_000_000;
        let base = Self::from_i64(CHUNK);
        let negative = self.negative;
        let mut rest = Self::from_magnitude(false, self.magnitude);
        let mut chunks: Vec<i64> = Vec::new();
        while !rest.is_zero() {
            let (q, r) = rest.div_rem(base);
            chunks.push(r.to_i64().expect("a remainder below 10^18 fits in i64"));
            rest = q;
        }
        let Some((&top, lower)) = chunks.split_last() else {
            return "0".into();
        };
        let mut out = if negative {
            String::from("-")
        } else {
            String::new()
        };
        out.push_str(&top.to_string());
        for chunk in lower.iter().rev() {
            write!(out, "{chunk:018}").expect("writing to a String does not fail");
        }
        out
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
        let mut divisor = [0_u64; L];
        divisor[0] = d;
        let remainder = div_rem_magnitudes(self.magnitude, &divisor).1[0];
        let mut g = [0_u64; L];
        g[0] = u64::try_from(gcd_u128(u128::from(remainder), u128::from(d)))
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

#[allow(clippy::cast_possible_truncation)]
fn mul_small<const L: usize>(a: [u64; L], b: u64) -> [u64; L] {
    let mut out = [0_u64; L];
    let overflow = mul_limbs(&a, &[b], &mut out);
    debug_assert!(!overflow, "product beyond {} bits", 64 * L);
    out
}

fn mul_magnitudes<const L: usize>(a: [u64; L], b: [u64; L]) -> [u64; L] {
    let mut out = [0_u64; L];
    let overflow = mul_limbs(&a, &b, &mut out);
    debug_assert!(!overflow, "product beyond {} bits", 64 * L);
    out
}

fn add_magnitudes<const L: usize>(a: [u64; L], b: [u64; L]) -> [u64; L] {
    let mut out = [0_u64; L];
    let carry = add_limbs(&a, &b, &mut out);
    debug_assert!(!carry, "sum beyond {} bits", 64 * L);
    out
}

/// `a - b` for `a >= b`.
fn sub_magnitudes<const L: usize>(a: [u64; L], b: [u64; L]) -> [u64; L] {
    let mut out = [0_u64; L];
    sub_limbs(&a, &b, &mut out);
    out
}

fn cmp_magnitudes<const L: usize>(a: &[u64; L], b: &[u64; L]) -> Ordering {
    cmp_limbs(a, b)
}

// The arithmetic of magnitudes on limbs, little-endian, of any length: the one core of `Wide` and
// `BigInt`. A missing limb is zero.

fn limb(a: &[u64], i: usize) -> u64 {
    a.get(i).copied().unwrap_or(0)
}

/// `out = a + b`, `out` at least as long as the longer of the two (overwritten); whether the sum
/// has a bit beyond `out`.
fn add_limbs(a: &[u64], b: &[u64], out: &mut [u64]) -> bool {
    let mut carry = false;
    for (i, o) in out.iter_mut().enumerate() {
        let (s, c1) = limb(a, i).overflowing_add(limb(b, i));
        let (s, c2) = s.overflowing_add(u64::from(carry));
        *o = s;
        carry = c1 || c2;
    }
    let beyond = |x: &[u64]| x.iter().skip(out.len()).any(|&v| v != 0);
    carry || beyond(a) || beyond(b)
}

/// `out = a - b` for `a >= b`, `out` as long as `a`.
fn sub_limbs(a: &[u64], b: &[u64], out: &mut [u64]) {
    out.copy_from_slice(a);
    sub_assign_limbs(out, b);
}

/// `a -= b` for `a >= b`.
fn sub_assign_limbs(a: &mut [u64], b: &[u64]) {
    let mut borrow = false;
    for (i, x) in a.iter_mut().enumerate() {
        let (d, b1) = x.overflowing_sub(limb(b, i));
        let (d, b2) = d.overflowing_sub(u64::from(borrow));
        *x = d;
        borrow = b1 || b2;
    }
    debug_assert!(!borrow, "a difference of magnitudes is not negative");
}

/// `out = a · b`, `out` zeroed; whether a limb of the product falls beyond `out`.
#[allow(clippy::cast_possible_truncation)]
fn mul_limbs(a: &[u64], b: &[u64], out: &mut [u64]) -> bool {
    let mut overflow = false;
    for (i, &x) in a.iter().enumerate() {
        if x == 0 {
            continue;
        }
        let mut carry = 0_u128;
        for (j, &y) in b.iter().enumerate() {
            let t = u128::from(limb(out, i + j)) + u128::from(x) * u128::from(y) + carry;
            match out.get_mut(i + j) {
                Some(o) => *o = t as u64,
                None => overflow |= t as u64 != 0,
            }
            carry = t >> 64;
        }
        let mut k = i + b.len();
        while carry != 0 {
            let t = u128::from(limb(out, k)) + carry;
            let Some(o) = out.get_mut(k) else {
                overflow = true;
                break;
            };
            *o = t as u64;
            carry = t >> 64;
            k += 1;
        }
    }
    overflow
}

/// The order of two magnitudes of any lengths.
fn cmp_limbs(a: &[u64], b: &[u64]) -> Ordering {
    if a.len() == b.len() {
        return a.iter().rev().cmp(b.iter().rev());
    }
    let n = a.len().max(b.len());
    (0..n)
        .rev()
        .map(|i| limb(a, i).cmp(&limb(b, i)))
        .find(|o| *o != Ordering::Equal)
        .unwrap_or(Ordering::Equal)
}

/// `out = a · 2^bits`, `out` zeroed; whether a bit falls beyond `out`.
fn shl_limbs(a: &[u64], bits: u32, out: &mut [u64]) -> bool {
    let (limbs, rest) = ((bits / 64) as usize, bits % 64);
    let mut overflow = false;
    for (i, &x) in a.iter().enumerate() {
        let lo = x << rest;
        let hi = if rest > 0 { x >> (64 - rest) } else { 0 };
        for (k, v) in [(i + limbs, lo), (i + limbs + 1, hi)] {
            match out.get_mut(k) {
                Some(o) => *o |= v,
                None => overflow |= v != 0,
            }
        }
    }
    overflow
}

fn trailing_zeros(a: &[u64]) -> u32 {
    let mut n = 0;
    for &limb in a {
        if limb != 0 {
            return n + limb.trailing_zeros();
        }
        n += 64;
    }
    n
}

fn shl<const L: usize>(a: [u64; L], bits: u32) -> [u64; L] {
    let mut out = [0_u64; L];
    let overflow = shl_limbs(&a, bits, &mut out);
    debug_assert!(!overflow, "shift beyond {} bits", 64 * L);
    out
}

/// The number of significant bits.
#[allow(clippy::cast_possible_truncation)]
fn bit_length(a: &[u64]) -> u32 {
    a.iter()
        .rposition(|&x| x != 0)
        .map_or(0, |i| 64 * i as u32 + (64 - a[i].leading_zeros()))
}

/// Quotient and remainder of magnitudes; `b` is non-zero.
fn div_rem_magnitudes<const L: usize>(a: [u64; L], b: &[u64; L]) -> ([u64; L], [u64; L]) {
    let (mut q, mut r, mut d) = ([0_u64; L], [0_u64; L], [0_u64; L]);
    div_rem_limbs(&a, b, &mut q, &mut r, &mut d);
    (q, r)
}

/// `q = a / b` and `r = a mod b` for magnitudes of any lengths, `b` non-zero; `q` and `r` zeroed,
/// each at least as long as `a` and as the significant limbs of `b`, the scratch `d` at least as
/// long as the significant limbs of `b`. A divisor of one limb divides limb by limb; a larger one
/// by Knuth's algorithm D (The Art of Computer Programming, Vol. 2, 3rd ed., § 4.3.1): both
/// shifted so that the top limb of the divisor has its highest bit set, then one limb of the
/// quotient per step, estimated from the top two limbs and corrected at most twice, and once more
/// after the subtraction where it was one too large. The shifted dividend is worked on in `r`,
/// its one limb beyond `a` apart, so that nothing is allocated.
#[allow(clippy::cast_possible_truncation)]
fn div_rem_limbs(a: &[u64], b: &[u64], q: &mut [u64], r: &mut [u64], d: &mut [u64]) {
    let n = b
        .iter()
        .rposition(|&x| x != 0)
        .expect("a divisor is not zero")
        + 1;
    let b = &b[..n];
    if n == 1 {
        let divisor = u128::from(b[0]);
        let mut rem = 0_u128;
        for i in (0..a.len()).rev() {
            let cur = (rem << 64) | u128::from(a[i]);
            q[i] = (cur / divisor) as u64;
            rem = cur % divisor;
        }
        r[0] = rem as u64;
        return;
    }
    let m = a.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
    if m < n || cmp_limbs(&a[..m], b) == Ordering::Less {
        r[..a.len()].copy_from_slice(a);
        return;
    }
    let s = b[n - 1].leading_zeros();
    let v = &mut d[..n];
    let overflow = shl_limbs(b, s, v);
    debug_assert!(!overflow, "the divisor shifted keeps its limbs");
    // u = a shifted: its limbs 0..m in r, its limb m in `beyond`.
    let u = &mut r[..m];
    let _ = shl_limbs(&a[..m], s, u);
    let mut beyond = if s > 0 { a[m - 1] >> (64 - s) } else { 0 };
    let (top, second) = (u128::from(v[n - 1]), u128::from(v[n - 2]));
    for j in (0..=m - n).rev() {
        let high = if j + n == m { beyond } else { u[j + n] };
        let head = (u128::from(high) << 64) | u128::from(u[j + n - 1]);
        let (mut estimate, mut rest) = (head / top, head % top);
        while estimate >> 64 != 0 || estimate * second > ((rest << 64) | u128::from(u[j + n - 2])) {
            estimate -= 1;
            rest += top;
            if rest >> 64 != 0 {
                break;
            }
        }
        // u[j..=j + n] −= estimate · v.
        let (mut carry, mut borrow) = (0_u128, false);
        for i in 0..n {
            let p = estimate * u128::from(v[i]) + carry;
            carry = p >> 64;
            let (x, b1) = u[i + j].overflowing_sub(p as u64);
            let (x, b2) = x.overflowing_sub(u64::from(borrow));
            u[i + j] = x;
            borrow = b1 || b2;
        }
        let (x, b1) = high.overflowing_sub(carry as u64);
        let (mut high, b2) = x.overflowing_sub(u64::from(borrow));
        if b1 || b2 {
            // One too large: add v back once.
            estimate -= 1;
            let mut c = false;
            for i in 0..n {
                let (x, c1) = u[i + j].overflowing_add(v[i]);
                let (x, c2) = x.overflowing_add(u64::from(c));
                u[i + j] = x;
                c = c1 || c2;
            }
            high = high.wrapping_add(u64::from(c));
        }
        debug_assert_eq!(high, 0, "the remainder of a step is below v");
        if j + n == m {
            beyond = high;
        } else {
            u[j + n] = high;
        }
        q[j] = estimate as u64;
    }
    debug_assert_eq!(beyond, 0, "the remainder is below v");
    // The remainder is u[..n] shifted back; the limbs of u above it are zero.
    for i in 0..n {
        let next = if i + 1 < n && s > 0 {
            u[i + 1] << (64 - s)
        } else {
            0
        };
        u[i] = (u[i] >> s) | next;
    }
}

/// The greatest common divisor of magnitudes, `gcd(0, b) = b`.
fn gcd_magnitudes<const L: usize>(mut a: [u64; L], mut b: [u64; L]) -> [u64; L] {
    let (mut q, mut r, mut d) = ([0_u64; L], [0_u64; L], [0_u64; L]);
    gcd_limbs(&mut a, &mut b, &mut q, &mut r, &mut d);
    a
}

/// `a >>= bits`.
fn shr_assign_limbs(a: &mut [u64], bits: u32) {
    let (limbs, rest) = ((bits / 64) as usize, bits % 64);
    let n = a.len();
    for i in 0..n {
        let lo = a.get(i + limbs).map_or(0, |&x| x >> rest);
        let hi = if rest > 0 {
            a.get(i + limbs + 1).map_or(0, |&x| x << (64 - rest))
        } else {
            0
        };
        a[i] = lo | hi;
    }
}

/// The greatest common divisor of magnitudes of equal length, `gcd(0, b) = b`, written into `a`;
/// `q`, `r` and `d` are scratch of the same length. The binary algorithm on the odd parts, the
/// common power of two set apart first: of the two, the larger is replaced by its difference from
/// the smaller, or, where it has more than 8 bits more, by its remainder modulo the smaller (one
/// division removes the difference in size, which subtractions would remove a few bits at a time),
/// and stripped of its factors 2, which the other, odd, does not share. Native arithmetic once
/// both fit in `u128`: the one algorithm of the core for integers of every width.
#[allow(clippy::cast_possible_truncation)]
fn gcd_limbs(a: &mut [u64], b: &mut [u64], q: &mut [u64], r: &mut [u64], d: &mut [u64]) {
    let is_zero = |m: &[u64]| m.iter().all(|&x| x == 0);
    if is_zero(a) {
        a.copy_from_slice(b);
        return;
    }
    if is_zero(b) {
        return;
    }
    let (za, zb) = (trailing_zeros(a), trailing_zeros(b));
    let shift = za.min(zb);
    shr_assign_limbs(a, za);
    shr_assign_limbs(b, zb);
    let fits = |m: &[u64]| m.iter().skip(2).all(|&x| x == 0);
    // a and b are odd.
    loop {
        if fits(a) && fits(b) {
            let u = |m: &[u64]| (u128::from(limb(m, 1)) << 64) | u128::from(m[0]);
            let g = gcd_u128(u(a), u(b));
            a.fill(0);
            a[0] = g as u64;
            if a.len() > 1 {
                a[1] = (g >> 64) as u64;
            }
            break;
        }
        if cmp_limbs(a, b) == Ordering::Less {
            a.swap_with_slice(b);
        }
        if bit_length(a) - bit_length(b) > 8 {
            q.fill(0);
            r.fill(0);
            d.fill(0);
            div_rem_limbs(a, b, q, r, d);
            a.copy_from_slice(r);
        } else {
            sub_assign_limbs(a, b);
        }
        if is_zero(a) {
            a.copy_from_slice(b);
            break;
        }
        shr_assign_limbs(a, trailing_zeros(a));
    }
    r.fill(0);
    let overflow = shl_limbs(a, shift, r);
    debug_assert!(!overflow, "a divisor has at most the bits of its multiples");
    a.copy_from_slice(r);
}

impl<const L: usize> super::matrix::Ring for Wide<L> {
    fn zero() -> Self {
        Self::ZERO
    }
    fn one() -> Self {
        Self::from_i64(1)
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

impl super::matrix::Ring for BigInt {
    fn zero() -> Self {
        Self::from_i64(0)
    }
    fn one() -> Self {
        Self::from_i64(1)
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
        self.neg()
    }
}

/// A signed integer of any length. A value that fits in an `i128` is held as one, so that the
/// arithmetic of small values allocates nothing; a larger one as sign and magnitude, the magnitude
/// in little-endian 64-bit limbs without zero limbs at the top. Each value has one form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BigInt(Repr);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Repr {
    Small(i128),
    Large { negative: bool, magnitude: Vec<u64> },
}

/// The limbs of the magnitude of an `i128`.
const SMALL_LIMBS: usize = (i128::BITS / u64::BITS) as usize;

/// The limbs of a magnitude, held inline for a small value.
enum Limbs<'a> {
    Inline([u64; SMALL_LIMBS], usize),
    Heap(&'a [u64]),
}

impl std::ops::Deref for Limbs<'_> {
    type Target = [u64];

    fn deref(&self) -> &[u64] {
        match self {
            Self::Inline(limbs, n) => &limbs[..*n],
            Self::Heap(limbs) => limbs,
        }
    }
}

impl BigInt {
    /// The value of a sign and a magnitude in limbs, in its one form.
    fn normalised(negative: bool, mut magnitude: Vec<u64>) -> Self {
        while magnitude.last() == Some(&0) {
            magnitude.pop();
        }
        let small = match magnitude[..] {
            [] => Some(0),
            [a] => Some(u128::from(a)),
            [a, b] => Some(u128::from(a) | (u128::from(b) << 64)),
            _ => None,
        };
        match small.and_then(|m| Self::of_u128(negative, m)) {
            Some(v) => v,
            None => Self(Repr::Large {
                negative,
                magnitude,
            }),
        }
    }

    /// ±m, if it fits in an `i128`.
    fn of_u128(negative: bool, m: u128) -> Option<Self> {
        if negative {
            0_i128.checked_sub_unsigned(m).map(|v| Self(Repr::Small(v)))
        } else {
            i128::try_from(m).ok().map(|v| Self(Repr::Small(v)))
        }
    }

    /// ±m for any `u128`.
    fn from_u128(negative: bool, m: u128) -> Self {
        #[allow(clippy::cast_possible_truncation)]
        Self::of_u128(negative, m)
            .unwrap_or_else(|| Self::normalised(negative, vec![m as u64, (m >> 64) as u64]))
    }

    /// The sign and the limbs of the magnitude.
    #[allow(clippy::cast_possible_truncation)]
    fn parts(&self) -> (bool, Limbs<'_>) {
        match &self.0 {
            Repr::Small(v) => {
                let m = v.unsigned_abs();
                let limbs = [m as u64, (m >> 64) as u64];
                let n = if limbs[1] != 0 {
                    2
                } else {
                    usize::from(limbs[0] != 0)
                };
                (*v < 0, Limbs::Inline(limbs, n))
            }
            Repr::Large {
                negative,
                magnitude,
            } => (*negative, Limbs::Heap(magnitude)),
        }
    }

    /// The limbs of the magnitude.
    fn limbs(&self) -> Limbs<'_> {
        self.parts().1
    }

    /// The exact value of an `i64`.
    pub(crate) fn from_i64(v: i64) -> Self {
        Self(Repr::Small(i128::from(v)))
    }

    /// The exact value of an `i128`.
    pub(crate) fn from_i128(v: i128) -> Self {
        Self(Repr::Small(v))
    }

    /// The value of the decimal digits `digits`, ASCII digits only and leading zeros allowed, 0
    /// for none: read from the left in groups of at most 18 digits, each below 10¹⁸.
    pub(crate) fn from_decimal(digits: &str) -> Self {
        // The digits of a group, so that its value is below 10¹⁸ and fits an i64.
        const GROUP: usize = 18;
        debug_assert!(digits.bytes().all(|b| b.is_ascii_digit()));
        let mut value = Self::from_i64(0);
        // The first group takes the digits beyond a multiple of 18, so that the others are full.
        let mut end = match digits.len() % GROUP {
            0 => GROUP.min(digits.len()),
            r => r,
        };
        let mut start = 0;
        while start < digits.len() {
            let group = &digits[start..end];
            let v: i64 = group.parse().expect("at most 18 decimal digits");
            let scale = 10_i64.pow(u32::try_from(group.len()).expect("at most 18"));
            value = value.mul(&Self::from_i64(scale)).add(&Self::from_i64(v));
            start = end;
            end += GROUP;
        }
        value
    }

    /// ⌊√self⌋ for a value that is not negative, by Newton's iteration from above.
    ///
    /// # Panics
    ///
    /// For a negative value, a fault of the caller in the crate.
    pub(crate) fn isqrt(&self) -> Self {
        assert!(!self.is_negative(), "a square root of a negative integer");
        if self.is_zero() {
            return self.clone();
        }
        // 2^⌈bits/2⌉ is at least √self.
        let one = Self::from_i64(1);
        let mut x = one.shl(u32::try_from(self.bits().div_ceil(2)).expect("a size in bits"));
        loop {
            // y = ⌊(x + ⌊self/x⌋)/2⌋ decreases until it reaches ⌊√self⌋.
            let y = x
                .add(&self.div_rem_euclid(&x).0)
                .div_rem_euclid(&Self::from_i64(2))
                .0;
            if y >= x {
                return x;
            }
            x = y;
        }
    }

    /// The number of bits of the magnitude, 0 for zero.
    pub(crate) fn bits(&self) -> u64 {
        match &self.0 {
            Repr::Small(v) => u64::from(128 - v.unsigned_abs().leading_zeros()),
            Repr::Large { magnitude, .. } => u64::from(bit_length(magnitude)),
        }
    }

    /// The magnitude as a `u128`, if it fits.
    pub(crate) fn magnitude_u128(&self) -> Option<u128> {
        match &self.0 {
            Repr::Small(v) => Some(v.unsigned_abs()),
            Repr::Large { magnitude, .. } => match magnitude[..] {
                [a, b] => Some(u128::from(a) | (u128::from(b) << 64)),
                _ => None,
            },
        }
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.0 == Repr::Small(0)
    }

    pub(crate) fn is_negative(&self) -> bool {
        match &self.0 {
            Repr::Small(v) => *v < 0,
            Repr::Large { negative, .. } => *negative,
        }
    }

    /// The value as an `i64` of magnitude below 2⁶³, if it is one.
    pub(crate) fn to_i64(&self) -> Option<i64> {
        match self.0 {
            Repr::Small(v) if v.unsigned_abs() <= i64::MAX.unsigned_abs().into() => {
                i64::try_from(v).ok()
            }
            _ => None,
        }
    }

    /// The quotient q and remainder r of the Euclidean division by a non-zero `divisor`:
    /// self = q·divisor + r with 0 ≤ r < |divisor|.
    pub(crate) fn div_rem_euclid(&self, divisor: &Self) -> (Self, Self) {
        if let (Repr::Small(a), Repr::Small(d)) = (&self.0, &divisor.0)
            && let (Some(q), Some(r)) = (a.checked_div_euclid(*d), a.checked_rem_euclid(*d))
        {
            return (Self(Repr::Small(q)), Self(Repr::Small(r)));
        }
        let (negative, a) = self.parts();
        let (divisor_negative, b) = divisor.parts();
        let len = a.len().max(b.len());
        let (mut q, mut r, mut d) = (vec![0; len], vec![0; len], vec![0; len]);
        div_rem_limbs(&a, &b, &mut q, &mut r, &mut d);
        let (q, r) = (Self::normalised(false, q), Self::normalised(false, r));
        let sign = |v: Self| {
            if divisor_negative { v.neg() } else { v }
        };
        if !negative {
            (sign(q), r)
        } else if r.is_zero() {
            (sign(q).neg(), r)
        } else {
            let magnitude = divisor.abs();
            (sign(q.add(&Self::from_i64(1))).neg(), magnitude.sub(&r))
        }
    }

    /// The exact product.
    pub(crate) fn mul(&self, other: &Self) -> Self {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0)
            && let Some(p) = a.checked_mul(*b)
        {
            return Self(Repr::Small(p));
        }
        let ((sa, a), (sb, b)) = (self.parts(), other.parts());
        let mut out = vec![0; a.len() + b.len()];
        let overflow = mul_limbs(&a, &b, &mut out);
        debug_assert!(!overflow, "a product has at most the limbs of its factors");
        Self::normalised(sa != sb, out)
    }

    /// The exact sum.
    pub(crate) fn add(&self, other: &Self) -> Self {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0)
            && let Some(s) = a.checked_add(*b)
        {
            return Self(Repr::Small(s));
        }
        let ((sa, a), (sb, b)) = (self.parts(), other.parts());
        let n = a.len().max(b.len());
        if sa == sb {
            let mut out = vec![0; n + 1];
            add_limbs(&a, &b, &mut out);
            return Self::normalised(sa, out);
        }
        let (larger, smaller, negative) = match cmp_limbs(&a, &b) {
            Ordering::Equal => return Self::from_i64(0),
            Ordering::Greater => (&a, &b, sa),
            Ordering::Less => (&b, &a, sb),
        };
        let mut out = vec![0; larger.len()];
        sub_limbs(larger, smaller, &mut out);
        Self::normalised(negative, out)
    }

    /// The exact difference.
    pub(crate) fn sub(&self, other: &Self) -> Self {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0)
            && let Some(d) = a.checked_sub(*b)
        {
            return Self(Repr::Small(d));
        }
        self.add(&other.neg())
    }

    /// The negated value.
    pub(crate) fn neg(&self) -> Self {
        match &self.0 {
            Repr::Small(v) => Self::from_u128(*v > 0, v.unsigned_abs()),
            Repr::Large {
                negative,
                magnitude,
            } => Self::normalised(!negative, magnitude.clone()),
        }
    }

    /// The value times 2^`bits`.
    pub(crate) fn shl(&self, bits: u32) -> Self {
        if let Repr::Small(v) = self.0
            && v.unsigned_abs().leading_zeros() > bits
        {
            // The magnitude shifted stays below 2¹²⁷.
            return Self::from_u128(v < 0, v.unsigned_abs() << bits);
        }
        let (negative, a) = self.parts();
        let mut out = vec![0; a.len() + bits as usize / 64 + 1];
        let overflow = shl_limbs(&a, bits, &mut out);
        debug_assert!(!overflow, "the shifted value has room");
        Self::normalised(negative, out)
    }

    /// The greatest common divisor of the magnitudes, `gcd(0, b) = |b|`.
    pub(crate) fn gcd(&self, other: &Self) -> Self {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0) {
            return Self::from_u128(false, gcd_u128(a.unsigned_abs(), b.unsigned_abs()));
        }
        let (a, b) = (self.limbs(), other.limbs());
        let n = a.len().max(b.len());
        let padded = |m: &[u64]| {
            let mut v = m.to_vec();
            v.resize(n, 0);
            v
        };
        let (mut a, mut b) = (padded(&a), padded(&b));
        let (mut q, mut r, mut d) = (vec![0; n], vec![0; n], vec![0; n]);
        gcd_limbs(&mut a, &mut b, &mut q, &mut r, &mut d);
        Self::normalised(false, a)
    }

    /// The magnitude.
    pub(crate) fn abs(&self) -> Self {
        match &self.0 {
            Repr::Small(v) => Self::from_u128(false, v.unsigned_abs()),
            Repr::Large { magnitude, .. } => Self::normalised(false, magnitude.clone()),
        }
    }

    /// The order of the magnitudes.
    pub(crate) fn cmp_magnitude(&self, other: &Self) -> Ordering {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0) {
            return a.unsigned_abs().cmp(&b.unsigned_abs());
        }
        cmp_limbs(&self.limbs(), &other.limbs())
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0) {
            return a.cmp(b);
        }
        match (self.is_negative(), other.is_negative()) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => self.cmp_magnitude(other),
            (true, true) => other.cmp_magnitude(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_integer_is_written_in_decimal_digits() {
        assert_eq!(Wide256::from_i64(0).to_decimal(), "0");
        assert_eq!(Wide256::from_i64(-1).to_decimal(), "-1");
        assert_eq!(
            Wide256::from_i64(1_000_000_000_000_000_000).to_decimal(),
            "1000000000000000000"
        );
        assert_eq!(
            Wide256::from_i64(i64::MIN).to_decimal(),
            "-9223372036854775808"
        );
        // 2¹⁹¹: four chunks of 18 digits; 10³⁶ with chunks of zeros, kept as 18 zeros each.
        let two_191 = Wide256::from_i64(1).shl(191);
        assert_eq!(
            two_191.to_decimal(),
            "3138550867693340381917894711603833208051177722232017256448"
        );
        let ten_36 = Wide256::from_i128(10_i128.pow(36));
        assert_eq!(ten_36.to_decimal(), format!("1{}", "0".repeat(36)));
        assert_eq!(ten_36.neg().to_decimal(), format!("-1{}", "0".repeat(36)));
        // The sign and the magnitude.
        assert!(Wide256::from_i64(-3).is_negative() && !Wide256::from_i64(0).is_negative());
        assert_eq!(two_191.neg().abs(), two_191);
        assert_eq!(
            Wide256::from_i64(i64::MIN).abs().to_decimal(),
            "9223372036854775808"
        );
    }

    #[test]
    fn an_integer_of_any_length_is_read_from_decimal_digits() {
        assert_eq!(BigInt::from_decimal(""), BigInt::from_i64(0));
        assert_eq!(BigInt::from_decimal("000"), BigInt::from_i64(0));
        assert_eq!(BigInt::from_decimal("7"), BigInt::from_i64(7));
        // A group of 18 digits and the groups around it: 10¹⁸ − 1, 10¹⁸, 10¹⁸ + 1.
        for v in [
            999_999_999_999_999_999_i128,
            1_000_000_000_000_000_000,
            1_000_000_000_000_000_001,
            i128::MAX,
        ] {
            assert_eq!(
                BigInt::from_decimal(&v.to_string()),
                BigInt::from_i128(v),
                "{v}"
            );
            assert_eq!(
                BigInt::from_decimal(&format!("000{v}")),
                BigInt::from_i128(v),
                "{v}"
            );
        }
        // 2¹⁹¹ and 10³⁶, the digits that the wide integers write.
        let two_191 = Wide256::from_i64(1).shl(191).to_decimal();
        assert_eq!(BigInt::from_decimal(&two_191), BigInt::from_i64(1).shl(191));
        let ten_54 = format!("1{}", "0".repeat(54));
        let thousand = BigInt::from_i64(1_000_000_000_000_000_000);
        assert_eq!(
            BigInt::from_decimal(&ten_54),
            thousand.mul(&thousand).mul(&thousand)
        );
    }

    #[test]
    fn the_euclidean_division_of_integers_of_any_length() {
        let big = |v: i64| BigInt::from_i64(v);
        for a in [-17_i64, -16, -1, 0, 1, 16, 17, i64::MAX, -i64::MAX] {
            for d in [-5_i64, -1, 1, 3, 16, i64::MAX] {
                let (q, r) = big(a).div_rem_euclid(&big(d));
                let (eq, er) = (
                    i128::from(a).div_euclid(i128::from(d)),
                    i128::from(a).rem_euclid(i128::from(d)),
                );
                assert_eq!(q.to_i64().map(i128::from), Some(eq), "{a} {d}");
                assert_eq!(r.to_i64().map(i128::from), Some(er), "{a} {d}");
            }
        }
        // Divisors of several limbs, with every sign, a smaller dividend, equal magnitudes and 0:
        // a = q·d + r with 0 ≤ r < |d|.
        let large = big(3).shl(600).add(&big(5));
        let d = big(1).shl(300).add(&big(1));
        for a in [large.clone(), big(5), d.clone(), big(0)] {
            for (a, d) in [
                (a.clone(), d.clone()),
                (a.neg(), d.clone()),
                (a.clone(), d.neg()),
                (a.neg(), d.neg()),
            ] {
                let (q, r) = a.div_rem_euclid(&d);
                assert_eq!(q.mul(&d).add(&r), a);
                assert!(!r.is_negative() && r.cmp_magnitude(&d) == Ordering::Less);
            }
        }
        assert_eq!(d.div_rem_euclid(&d.neg()), (big(-1), big(0)));
        assert_eq!(big(5).shl(64).to_i64(), None);
        assert_eq!(big(1).shl(63).to_i64(), None);
        assert_eq!(big(1).shl(63).neg().to_i64(), None);
        assert_eq!(big(i64::MAX).neg().to_i64(), Some(-i64::MAX));
        assert_eq!(big(-7).to_i64(), Some(-7));
    }

    /// `a >>= 1`.
    fn shr1_assign_limbs(a: &mut [u64]) {
        let mut carry = 0;
        for x in a.iter_mut().rev() {
            let next = *x & 1;
            *x = (*x >> 1) | (carry << 63);
            carry = next;
        }
    }

    /// The oracle of [`div_rem_limbs`]: one step per bit of the quotient, the divisor shifted to
    /// the highest bit of `a`, subtracted where it fits, then shifted right by one.
    #[allow(clippy::cast_possible_truncation)]
    fn div_rem_by_bits(a: &[u64], b: &[u64], q: &mut [u64], r: &mut [u64], d: &mut [u64]) {
        let n = b
            .iter()
            .rposition(|&x| x != 0)
            .expect("a divisor is not zero")
            + 1;
        let b = &b[..n];
        if n == 1 {
            let divisor = u128::from(b[0]);
            let mut rem = 0_u128;
            for i in (0..a.len()).rev() {
                let cur = (rem << 64) | u128::from(a[i]);
                q[i] = (cur / divisor) as u64;
                rem = cur % divisor;
            }
            r[0] = rem as u64;
            return;
        }
        r[..a.len()].copy_from_slice(a);
        let (na, nb) = (bit_length(a), bit_length(b));
        if na < nb {
            return;
        }
        // a and b shifted to its top fit in the limbs of a's highest bit.
        let k = (na as usize).div_ceil(64);
        let (r, d) = (&mut r[..k], &mut d[..k]);
        let shift = na - nb;
        let overflow = shl_limbs(b, shift, d);
        debug_assert!(!overflow, "b shifted stays below 2^na");
        for step in (0..=shift as usize).rev() {
            if cmp_limbs(r, d) != Ordering::Less {
                sub_assign_limbs(r, d);
                q[step / 64] |= 1 << (step % 64);
            }
            shr1_assign_limbs(d);
        }
    }

    #[test]
    fn a_division_of_many_limbs_is_that_of_one_bit_at_a_time() {
        // Operands of up to 40 limbs from a fixed sequence, and divisors whose top limb is 1,
        // 2⁶³ or 2⁶⁴ − 1 and whose other limbs are all ones, where the estimate of a limb of the
        // quotient needs its corrections.
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut divisors: Vec<Vec<u64>> = Vec::new();
        for n in 2..8 {
            for top in [1, 1 << 63, u64::MAX] {
                let mut v = vec![u64::MAX; n];
                v[n - 1] = top;
                divisors.push(v.clone());
                v[0] = 0;
                divisors.push(v);
            }
        }
        for _ in 0..200 {
            let n = usize::try_from(next() % 12).unwrap() + 2;
            let mut v: Vec<u64> = (0..n).map(|_| next()).collect();
            v[n - 1] >>= next() % 64;
            if v[n - 1] == 0 {
                v[n - 1] = 1;
            }
            divisors.push(v);
        }
        // Cases whose estimate is one too large after its corrections, so that the divisor is
        // added back (Hacker's Delight, 2nd ed., § 9-2, in limbs of 64 bits).
        let added_back: [(&[u64], &[u64]); 2] = [
            (&[0, 0, 1 << 63, (1 << 63) - 1], &[1, 0, 1 << 63]),
            (&[0, u64::MAX - 1, 1 << 63], &[u64::MAX, 1 << 63]),
        ];
        for (a, b) in added_back {
            let mut fast = (vec![0; a.len()], vec![0; a.len()], vec![0; a.len()]);
            let mut slow = (vec![0; a.len()], vec![0; a.len()], vec![0; a.len()]);
            div_rem_limbs(a, b, &mut fast.0, &mut fast.1, &mut fast.2);
            div_rem_by_bits(a, b, &mut slow.0, &mut slow.1, &mut slow.2);
            assert_eq!((&fast.0, &fast.1), (&slow.0, &slow.1), "{a:?} / {b:?}");
        }
        for b in &divisors {
            for len in [b.len(), b.len() + 1, b.len() + 3, 40] {
                for pattern in 0..4 {
                    let a: Vec<u64> = (0..len)
                        .map(|i| match pattern {
                            0 => next(),
                            1 => u64::MAX,
                            2 => b.get(i).copied().unwrap_or(0),
                            _ => b.get(i).map_or(u64::MAX, |x| x.wrapping_sub(1)),
                        })
                        .collect();
                    let size = len.max(b.len());
                    let mut fast = (vec![0; size], vec![0; size], vec![0; size]);
                    let mut slow = (vec![0; size], vec![0; size], vec![0; size]);
                    div_rem_limbs(&a, b, &mut fast.0, &mut fast.1, &mut fast.2);
                    div_rem_by_bits(&a, b, &mut slow.0, &mut slow.1, &mut slow.2);
                    assert_eq!((&fast.0, &fast.1), (&slow.0, &slow.1), "{a:?} / {b:?}");
                }
            }
        }
    }

    #[test]
    fn the_greatest_common_divisor_of_integers_of_any_length() {
        let big = |v: i64| BigInt::from_i64(v);
        assert_eq!(big(0).gcd(&big(-6)), big(6));
        assert_eq!(big(-12).gcd(&big(18)), big(6));
        assert_eq!(big(7).gcd(&big(0)), big(7));
        // gcd(3·2³⁰⁰, 6·2²⁰⁰ + 0) = 3·2²⁰⁰·gcd(2¹⁰⁰, 2) = 6·2²⁰⁰.
        let a = big(3).shl(300);
        let b = big(-6).shl(200);
        assert_eq!(a.gcd(&b), big(6).shl(200));
        // m·3¹⁰⁰·2⁷ and m·5⁸⁰·2³ with m = 2⁵²¹ − 1: the common divisor m·2³ (3 and 5 are
        // coprime), of operands of very different sizes and with odd parts.
        let power = |base: i64, e: u32| (0..e).fold(big(1), |p, _| p.mul(&big(base)));
        let m = big(1).shl(521).sub(&big(1));
        let a = m.mul(&power(3, 100)).shl(7);
        let b = m.mul(&power(5, 80)).shl(3).neg();
        assert_eq!(a.gcd(&b), m.shl(3));
        assert_eq!(b.gcd(&a), m.shl(3));
        assert_eq!(a.gcd(&m.mul(&m)), m);
        // A zero operand beside a long one: the other operand.
        assert_eq!(big(0).gcd(&m), m);
        assert_eq!(m.gcd(&big(0)), m);
        assert_eq!(big(0).gcd(&m.neg().shl(5)), m.shl(5));
        // Against Euclid's algorithm by division, over products of many sizes.
        let euclid = |x: &BigInt, y: &BigInt| {
            let (mut a, mut b) = (x.abs(), y.abs());
            while !b.is_zero() {
                let r = a.div_rem_euclid(&b).1;
                a = b;
                b = r;
            }
            a
        };
        let values: Vec<BigInt> = (0..12_u32)
            .map(|k| power(7, 9 * k).mul(&power(2, 5 * k)).add(&power(3, k)))
            .collect();
        for x in &values {
            for y in &values {
                let product = x.mul(y);
                assert_eq!(product.gcd(x), euclid(&product, x));
                assert_eq!(x.gcd(y), euclid(x, y));
            }
        }
        // Operands of about one size whose odd parts differ much in size, as the terms of binary
        // fractions have: o·2ᵉ against odd and even values of about e bits, and both times a
        // common factor.
        for e in [60, 127, 128, 300, 1074, 2148] {
            for o in [
                big(1),
                big(3),
                big(45),
                big(1).shl(52).add(&big(1)),
                m.clone(),
            ] {
                let a = o.mul(&big(1).shl(e));
                let odd = power(7, e * 10 / 28).add(&big(2));
                let even = odd.add(&power(3, e / 2)).shl(3);
                for b in [&odd, &even, &a.add(&big(1)), &a.sub(&o)] {
                    assert_eq!(a.gcd(b), euclid(&a, b), "{e} {o:?}");
                    let (fa, fb) = (a.mul(&big(15)), b.mul(&big(-40)));
                    assert_eq!(fa.gcd(&fb), euclid(&fa, &fb), "{e} {o:?}");
                }
            }
        }
    }

    #[test]
    fn integers_of_any_length_are_exact() {
        let big = |v: i64| BigInt::from_i64(v);
        // (2⁶³ − 1)⁶ beside the same in Wide: one core.
        let mut x = big(1);
        let mut w = Wide832::from_i64(1);
        for _ in 0..6 {
            x = x.mul(&big(i64::MAX));
            w = w.mul_i64(i64::MAX);
        }
        let mut y = big(1);
        for _ in 0..6 {
            y = y.mul(&big(i64::MAX));
        }
        assert_eq!(x.sub(&y), big(0));
        assert!(x.sub(&y).is_zero() && !x.sub(&y).is_negative());
        assert_eq!(*x.limbs(), w.magnitude[..x.limbs().len()]);
        // Far beyond any fixed size: 2⁵⁰⁰⁰ − 2⁵⁰⁰⁰ + 1, and signs.
        let huge = big(3).shl(5000);
        assert_eq!(huge.sub(&huge).add(&big(1)), big(1));
        assert_eq!(huge.neg().add(&huge.shl(1)), huge);
        assert!(huge.neg() < big(-1) && big(-1) < big(0) && big(0) < huge);
        assert_eq!(big(-6).mul(&big(7)), big(-42));
        assert_eq!(big(-5).add(&big(3)), big(-2));
        assert_eq!(big(i64::MIN).neg().sub(&big(1)), big(i64::MAX));
        assert_eq!(
            big(5).shl(63).cmp_magnitude(&big(-5).shl(63)),
            Ordering::Equal
        );
    }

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
        let mut shifted = [0, 3 << 6, 0, 0];
        shr_assign_limbs(&mut shifted, 70);
        assert_eq!(shifted, wide(3));
        assert_eq!(trailing_zeros(&[0, 0, 8, 0]), 131);
    }

    #[test]
    fn an_integer_of_any_length_has_one_form_on_both_sides_of_i128() {
        let big = BigInt::from_i128;
        let (max, min, one) = (big(i128::MAX), big(i128::MIN), BigInt::from_i64(1));
        let two_127 = max.add(&one);
        assert_eq!(two_127.magnitude_u128(), Some(1 << 127));
        assert_eq!(two_127.sub(&one), max);
        assert_eq!(min.neg(), two_127);
        assert_eq!(min.abs(), two_127);
        assert_eq!(two_127.neg(), min);
        assert_eq!(min.neg().neg(), min);
        assert_eq!(
            min.div_rem_euclid(&BigInt::from_i64(-1)),
            (two_127.clone(), big(0))
        );
        assert_eq!(min.gcd(&big(0)), two_127);
        assert_eq!(
            max.mul(&big(3)).div_rem_euclid(&big(3)),
            (max.clone(), big(0))
        );
        assert_eq!(one.shl(126), big(1 << 126));
        assert_eq!(one.shl(127), two_127);
        assert_eq!(BigInt::from_i64(-1).shl(127), min);
        assert!(two_127 > max && min.sub(&one) < min && min.sub(&one).add(&one) == min);
        assert_eq!(two_127.cmp_magnitude(&min), Ordering::Equal);
        assert_eq!(BigInt::from_i64(i64::MIN).to_i64(), None);
        assert_eq!(BigInt::from_i64(-i64::MAX).to_i64(), Some(-i64::MAX));
        assert!(max.sub(&max).is_zero() && !two_127.sub(&two_127).is_negative());
        assert_eq!(BigInt::from_i64(0).shl(200), big(0));
    }

    #[test]
    fn shifts_bit_counts_and_divisions_hold_on_both_sides_of_i128() {
        let big = BigInt::from_i128;
        let (max, min, one) = (big(i128::MAX), big(i128::MIN), BigInt::from_i64(1));
        assert_eq!(one.shl(128).magnitude_u128(), None);
        assert_eq!(one.shl(128).bits(), 129);
        assert_eq!(BigInt::from_i64(-1).shl(128), one.shl(128).neg());
        assert_eq!(min.bits(), 128);
        // Dividends beyond i128 over a small negative divisor, with quotients within it: as
        // 2¹²⁷ = 3k + 2, −2¹²⁷ − 1 = −3·(k + 1) and −2¹²⁷ − 2 = −3·(k + 2) + 2.
        // 2¹²⁶ = 3a + 1, so that k = 2a.
        let k = (1_i128 << 126) / 3 * 2;
        assert_eq!(BigInt::from_i64(3).mul(&big(k)).add(&big(2)), max.add(&one));
        let d = BigInt::from_i64(-3);
        for (a, q, r) in [(min.sub(&one), k + 1, 0), (min.sub(&big(2)), k + 2, 2)] {
            assert_eq!(a.div_rem_euclid(&d), (big(q), big(r)));
        }
        assert_eq!(BigInt::from_i64(-1).div_rem_euclid(&min), (one, max));
    }

    #[test]
    fn an_i128_converts_exactly_and_its_bits_are_counted() {
        for v in [
            0_i128,
            1,
            -1,
            i128::from(i64::MAX) + 1,
            -(1 << 100),
            i128::MAX,
            i128::MIN + 1,
        ] {
            let big = BigInt::from_i128(v);
            assert_eq!(big.magnitude_u128(), Some(v.unsigned_abs()), "{v}");
            assert_eq!(big.is_negative(), v < 0);
            assert_eq!(
                big.bits(),
                u64::from(128 - v.unsigned_abs().leading_zeros())
            );
        }
        let huge = BigInt::from_i128(i128::MAX).mul(&BigInt::from_i64(4));
        assert_eq!(huge.magnitude_u128(), None);
        assert_eq!(huge.bits(), 129);
    }
}

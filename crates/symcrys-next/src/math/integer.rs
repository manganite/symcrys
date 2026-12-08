//! The integer helpers shared by the exact arithmetic of the crate: greatest common divisors, the
//! range of results, and products whose intermediate values need 128 bits.

/// The greatest common divisor; `gcd(0, 0) == 0`.
#[must_use]
pub(crate) const fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// The greatest common divisor of two `i64`, non-negative; none where it is 2⁶³, the gcd of
/// −2⁶³ and 0 or of −2⁶³ and itself.
#[must_use]
pub(crate) fn gcd_i64(a: i64, b: i64) -> Option<i64> {
    i64::try_from(gcd_u128(a.unsigned_abs().into(), b.unsigned_abs().into())).ok()
}

/// The least common multiple of two `i64`, non-negative and 0 where one is 0, built on
/// [`gcd_u128`]; none where it does not fit an `i64` of magnitude below 2⁶³.
#[must_use]
pub(crate) fn lcm_i64(a: i64, b: i64) -> Option<i64> {
    if a == 0 || b == 0 {
        return Some(0);
    }
    let (a, b) = (a.unsigned_abs(), b.unsigned_abs());
    let lcm = u128::from(a / u64::try_from(gcd_u128(a.into(), b.into())).ok()?) * u128::from(b);
    fit_i64(i128::try_from(lcm).ok()?)
}

/// An `i128` as an `i64` of magnitude below 2⁶³, the range of every integer result of the crate.
#[must_use]
pub(crate) fn fit_i64(v: i128) -> Option<i64> {
    i64::try_from(v).ok().filter(|&x| x != i64::MIN)
}

/// The cross product of integer vectors, exact: each component is a difference of two products of
/// 64-bit integers, below 2¹²⁷ in magnitude.
#[must_use]
pub(crate) fn cross_i128(a: [i64; 3], b: [i64; 3]) -> [i128; 3] {
    let [a0, a1, a2] = a.map(i128::from);
    let [b0, b1, b2] = b.map(i128::from);
    [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0]
}

/// Integers divided by their greatest common divisor, signs kept; `None` for all zeros.
#[must_use]
pub(crate) fn reduce_i128<const N: usize>(values: [i128; N]) -> Option<[i128; N]> {
    let g = values.iter().fold(0, |g, x| gcd_u128(g, x.unsigned_abs()));
    if g == 0 {
        return None;
    }
    // A gcd above i128::MAX is 2¹²⁷, which divides only ±2¹²⁷: then every value is i128::MIN or 0.
    let Ok(g) = i128::try_from(g) else {
        return Some(values.map(i128::signum));
    };
    Some(values.map(|x| x / g))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helpers_are_exact_at_the_ends_of_the_range() {
        assert_eq!(gcd_u128(12, 18), 6);
        assert_eq!(gcd_u128(0, 0), 0);
        assert_eq!(gcd_i64(-12, 18), Some(6));
        assert_eq!(gcd_i64(i64::MIN, i64::MIN / 2), Some(1 << 62));
        assert_eq!(gcd_i64(i64::MIN, 0), None);
        assert_eq!(lcm_i64(4, 6), Some(12));
        assert_eq!(lcm_i64(-4, 6), Some(12));
        assert_eq!(lcm_i64(0, 0), Some(0));
        assert_eq!(lcm_i64(0, 7), Some(0));
        assert_eq!(lcm_i64(1, i64::MAX), Some(i64::MAX));
        assert_eq!(lcm_i64(1 << 40, 1 << 62), Some(1 << 62));
        // 2³¹ and 2³¹ − 1 are coprime, their product fits; 3·2³² and 2³² + 1 = 641·6700417 are
        // coprime, their product is above 2⁶³.
        assert_eq!(
            lcm_i64(1 << 31, (1 << 31) - 1),
            Some((1_i64 << 31) * ((1_i64 << 31) - 1))
        );
        assert_eq!(lcm_i64(3 << 32, (1 << 32) + 1), None);
        assert_eq!(lcm_i64(i64::MAX, i64::MAX - 1), None);
        assert_eq!(fit_i64(i128::from(i64::MAX)), Some(i64::MAX));
        assert_eq!(fit_i64(i128::from(i64::MIN)), None);
        let m = i64::MIN;
        assert_eq!(cross_i128([m, 0, 0], [0, m, 0]), [0, 0, 1 << 126]);
        assert_eq!(reduce_i128([4, -6, 0]), Some([2, -3, 0]));
        assert_eq!(reduce_i128([0, 0]), None);
        assert_eq!(reduce_i128([i128::MIN, 0]), Some([-1, 0]));
    }
}

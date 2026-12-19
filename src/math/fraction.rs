//! Fractions of floating-point numbers: the exact value of an `f64`, and the simplest fraction
//! within a tolerance of one, both decided exactly.

use super::Rational;
use super::integer::fit_i64;
use super::wide::Wide1152;
use crate::error::{Error, Result};
use crate::tolerances::{
    CONTINUED_FRACTION_QUOTIENTS, FRACTION_BOUND, WRITTEN_FRACTION_DENOMINATOR,
    WRITTEN_FRACTION_EPSILON,
};

/// The exact value of a finite `f64`, `m / 2^k` in lowest terms.
pub(crate) fn exact_value(x: f64, operation: &'static str) -> Result<Rational> {
    if !x.is_finite() {
        return Err(Error::NotFinite { operation });
    }
    let (mut m, mut e) = binary(x.abs());
    if m == 0 {
        return Ok(Rational::ZERO);
    }
    let zeros = m.trailing_zeros();
    m >>= zeros;
    e += i32::try_from(zeros).expect("at most 52");
    let overflow = Error::Overflow { operation };
    let m = if x < 0.0 { -m } else { m };
    if e >= 0 {
        let v = u32::try_from(e)
            .ok()
            .and_then(|e| i128::from(m).checked_shl(e).filter(|_| e < 64))
            .and_then(fit_i64)
            .ok_or(overflow)?;
        Rational::try_from(v)
    } else {
        let k = e.unsigned_abs();
        if k > 62 {
            return Err(overflow);
        }
        Rational::new(m, 1 << k)
    }
}

/// The simplest fraction p/q (the smallest q, and for it the smallest |p|) with
/// |p/q − x| < `tolerance`, decided exactly on the binary values of `x` and `tolerance`; for
/// 0 < `tolerance` < 1.
///
/// The interval (|x| − t, |x| + t) is scaled by a power of two to integers, and its simplest
/// fraction found by the continued fraction common to its ends: an integer strictly inside if
/// there is one (the smallest), else ⌊lo⌋ + 1/y with y the simplest fraction of the interval
/// (1/(hi − ⌊lo⌋), 1/(lo − ⌊lo⌋)); for negative `x` the result is negated.
pub(crate) fn simplest_within(x: f64, tolerance: f64, operation: &'static str) -> Result<Rational> {
    if !x.is_finite() {
        return Err(Error::NotFinite { operation });
    }
    debug_assert!(tolerance > 0.0 && tolerance < 1.0);
    let overflow = Error::Overflow { operation };
    // |x| ≥ 2⁶³ with t < 1: every number of the interval is above 2⁶³ − 1 in magnitude, so is |p|.
    if x.abs() >= FRACTION_BOUND {
        return Err(overflow);
    }
    let half = binary(tolerance);
    let (m, e) = binary(x.abs());
    let k = (-e).max(-half.1).max(0);
    let scaled = |v: i64, exponent: i32| {
        let v = Wide1152::from_i64(v);
        v.shl(u32::try_from(exponent + k).expect("a non-negative shift"))
    };
    let centre = scaled(m, e);
    let denominator = Wide1152::from_i64(1).shl(u32::try_from(k).expect("at most 1074"));
    let mut a = centre.sub(scaled(half.0, half.1));
    if a < Wide1152::ZERO {
        // The interval holds 0.
        return Ok(Rational::ZERO);
    }
    let mut b = denominator;
    let mut c = centre.add(scaled(half.0, half.1));
    let mut d = Some(denominator);
    let one = Wide1152::from_i64(1);
    let mut quotients: Vec<i128> = Vec::new();
    loop {
        // The denominators of the continued fraction grow at least as the Fibonacci numbers.
        if quotients.len() > CONTINUED_FRACTION_QUOTIENTS {
            return Err(overflow);
        }
        let (floor, rest) = a.div_rem(b);
        let next = floor.add(one);
        let quotient = |w: Wide1152| w.to_i128().ok_or(Error::Overflow { operation });
        let inside = d.is_none_or(|d| next.mul(d) < c);
        if inside {
            quotients.push(quotient(next)?);
            break;
        }
        quotients.push(quotient(floor)?);
        let d_now = d.expect("a finite upper end");
        (a, b, c, d) = (
            d_now,
            c.sub(floor.mul(d_now)),
            b,
            (!rest.is_zero()).then_some(rest),
        );
    }
    let last = *quotients.last().expect("one quotient at least");
    let (mut p, mut q) = (last, 1_i128);
    for &a in quotients.iter().rev().skip(1) {
        (p, q) = (
            a.checked_mul(p)
                .and_then(|x| x.checked_add(q))
                .ok_or(Error::Overflow { operation })?,
            p,
        );
    }
    let p = fit_i64(p).ok_or(Error::Overflow { operation })?;
    let q = fit_i64(q).ok_or(overflow)?;
    Rational::new(if x < 0.0 { -p } else { p }, q)
}

/// The fraction a number of a caller is written to rounding: within [`WRITTEN_FRACTION_EPSILON`]
/// and with a denominator of at most [`WRITTEN_FRACTION_DENOMINATOR`] (2/3 written to ten digits is
/// 2/3).
pub(crate) fn written_fraction(x: f64) -> Option<Rational> {
    simplest_within(x, WRITTEN_FRACTION_EPSILON, "fraction")
        .ok()
        .filter(|f| f.denom() <= WRITTEN_FRACTION_DENOMINATOR)
}

/// A finite `f64` as m·2^e, m an integer of at most 53 bits with the sign of the number; zero as
/// (0, 0).
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
pub(crate) fn binary(x: f64) -> (i64, i32) {
    if x == 0.0 {
        return (0, 0);
    }
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = (bits & ((1 << 52) - 1)) as i64;
    let (m, e) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    (if x < 0.0 { -m } else { m }, e)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    #[test]
    fn a_number_is_an_integer_times_a_power_of_two() {
        for x in [
            1.0,
            -0.5,
            0.866_025_403_784_438_6,
            1e-300,
            f64::MIN_POSITIVE / 3.0,
            5e-324,
            -5e-324,
            -f64::MIN_POSITIVE / 3.0,
            f64::MAX,
            -1e200,
        ] {
            let (m, e) = binary(x);
            assert!(m.unsigned_abs() < 1 << 53, "{x}");
            // m·2^e, exactly (|m| < 2⁵³), in two steps that stay in range.
            let half = e / 2;
            #[allow(clippy::cast_precision_loss)]
            let value = (m as f64) * 2f64.powi(half) * 2f64.powi(e - half);
            assert_eq!(value, x, "{x}");
        }
        assert_eq!(binary(0.0), (0, 0));
        assert_eq!(binary(-0.0), (0, 0));
    }

    #[test]
    fn the_exact_value_of_a_double_is_its_binary_fraction() {
        assert_eq!(exact_value(0.5, "t"), Ok(r(1, 2)));
        assert_eq!(exact_value(-0.375, "t"), Ok(r(-3, 8)));
        assert_eq!(exact_value(1e12, "t"), Ok(r(1_000_000_000_000, 1)));
        assert_eq!(exact_value(0.1, "t"), Ok(r(3_602_879_701_896_397, 1 << 55)));
        assert_eq!(
            exact_value(4_611_686_018_427_387_904.0, "t"),
            Ok(r(1 << 62, 1))
        );
        for big in [9_223_372_036_854_775_808.0, 1e19, f64::MAX, 1e-30, 5e-324] {
            assert!(
                matches!(exact_value(big, "t"), Err(Error::Overflow { .. })),
                "{big}"
            );
        }
        assert!(matches!(
            exact_value(f64::NAN, "t"),
            Err(Error::NotFinite { .. })
        ));
        assert_eq!(exact_value(-0.0, "t"), Ok(Rational::ZERO));
    }

    #[test]
    fn the_simplest_fraction_is_found_at_every_scale() {
        assert_eq!(simplest_within(0.333_333_3, 1e-5, "t"), Ok(r(1, 3)));
        assert_eq!(simplest_within(-0.666_666_7, 1e-5, "t"), Ok(r(-2, 3)));
        assert_eq!(simplest_within(0.4, 0.15, "t"), Ok(r(1, 2)));
        assert_eq!(simplest_within(0.04, 0.05, "t"), Ok(Rational::ZERO));
        // The interval is open: 0 and 1/2 lie exactly at the distance 0.25 from 0.25.
        assert_eq!(simplest_within(0.25, 0.25, "t"), Ok(r(1, 3)));
        // (0.5, 1) holds neither end.
        assert_eq!(simplest_within(0.75, 0.25, "t"), Ok(r(2, 3)));
        // Decided on the binary values: 1/2 lies 0.0499999999999999889 from 0.45, within 0.05,
        // although 0.45 + 0.05 rounds to 0.5 in floating point.
        assert_eq!(simplest_within(0.45, 0.05, "t"), Ok(r(1, 2)));
        // Integers of 10¹² and more stay integers, exactly, up to 2⁶³.
        for n in [
            1e12,
            1e15,
            4_503_599_627_370_497.0,
            9_223_372_036_854_774_784.0,
        ] {
            #[allow(clippy::cast_possible_truncation)]
            let expected = r(n as i64, 1);
            assert_eq!(simplest_within(n, 1e-5, "t"), Ok(expected), "{n}");
        }
        assert!(matches!(
            simplest_within(9_223_372_036_854_775_808.0, 1e-5, "t"),
            Err(Error::Overflow { .. })
        ));
        // Below every internal constant: the value itself where nothing simpler is within.
        assert_eq!(
            simplest_within(0.1, 1e-300, "t"),
            Ok(r(3_602_879_701_896_397, 1 << 55))
        );
        assert_eq!(
            simplest_within(0.1, 5e-324, "t"),
            Ok(r(3_602_879_701_896_397, 1 << 55))
        );
        assert!(matches!(
            simplest_within(1e-30, 1e-40, "t"),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(simplest_within(1e-30, 1e-20, "t"), Ok(Rational::ZERO));
        assert_eq!(simplest_within(5e-324, 1e-320, "t"), Ok(Rational::ZERO));
    }

    #[test]
    fn written_fractions() {
        assert_eq!(written_fraction(0.666_666_666_7), Some(r(2, 3)));
        assert_eq!(written_fraction(0.0625), Some(r(1, 16)));
        assert_eq!(written_fraction(0.123_4), None);
        assert_eq!(written_fraction(0.866_025_403_784_438_6), None);
    }

    /// The simplest fraction within the tolerance by search over the denominators, exact in i128
    /// for the small numbers generated: the first q with some p, |p − q·x| < q·t, and the p of
    /// smallest magnitude for it.
    fn by_search(x: Rational, t: Rational) -> Rational {
        let (xn, xd, tn, td) = (
            i128::from(x.numer()),
            i128::from(x.denom()),
            i128::from(t.numer()),
            i128::from(t.denom()),
        );
        for q in 1_i128.. {
            // |p/q − xn/xd| < tn/td ⇔ |p·xd·td − q·xn·td| < q·tn·xd.
            let centre = q * xn;
            let mut best: Option<i128> = None;
            for p in (centre / xd - 2)..=(centre / xd + 2) {
                if (p * xd * td - q * xn * td).abs() < q * tn * xd
                    && best.is_none_or(|b| p.abs() < b.abs())
                {
                    best = Some(p);
                }
            }
            if let Some(p) = best {
                return Rational::new(i64::try_from(p).unwrap(), i64::try_from(q).unwrap())
                    .unwrap();
            }
        }
        unreachable!()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(3000))]

        #[test]
        fn the_simplest_fraction_agrees_with_a_search(
            n in -4000_i64..=4000,
            k in 0_u32..=12,
            t in 1_i64..=500,
            j in 6_u32..=16,
        ) {
            // x = n/2^k and t/2^j are exact binary numbers.
            #[allow(clippy::cast_precision_loss)]
            let x = n as f64 / f64::from(1_u32 << k);
            #[allow(clippy::cast_precision_loss)]
            let tolerance = t as f64 / f64::from(1_u32 << j);
            prop_assume!(tolerance < 1.0);
            let expected = by_search(r(n, 1 << k), r(t, 1 << j));
            prop_assert_eq!(simplest_within(x, tolerance, "t"), Ok(expected));
        }
    }
}

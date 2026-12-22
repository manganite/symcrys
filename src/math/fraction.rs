//! Fractions of the numbers of a caller, in floating point or as decimals of a text: the exact
//! value of an `f64`, the simplest fraction within a tolerance, the fraction a number is written to
//! rounding, and the translation of an operation it is written as, all decided exactly.

use std::cmp::Ordering;

use super::Rational;
use super::exact::BigFraction;
use super::integer::fit_i64;
use super::wide::{BigInt, Wide1152};
use crate::error::{Error, Result};
use crate::tolerances::{
    CONTINUED_FRACTION_QUOTIENTS, FRACTION_BOUND, ROUNDED_SIXTH_PLACES,
    WRITTEN_FRACTION_DENOMINATOR, WRITTEN_FRACTION_EPSILON, WRITTEN_TRANSLATION_DENOMINATOR,
    WRITTEN_TRANSLATION_PLACES,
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
/// The interval (|x| − t, |x| + t) is scaled by a power of two to integers ([`simplest`]); for
/// negative `x` the result is negated.
pub(crate) fn simplest_within(x: f64, tolerance: f64, operation: &'static str) -> Result<Rational> {
    if !x.is_finite() {
        return Err(Error::NotFinite { operation });
    }
    debug_assert!(tolerance > 0.0 && tolerance < 1.0);
    // |x| ≥ 2⁶³ with t < 1: every number of the interval is above 2⁶³ − 1 in magnitude, so is |p|.
    if x.abs() >= FRACTION_BOUND {
        return Err(Error::Overflow { operation });
    }
    let half = binary(tolerance);
    let (m, e) = binary(x.abs());
    let k = (-e).max(-half.1).max(0);
    let scaled = |v: i64, exponent: i32| {
        let v = Wide1152::from_i64(v);
        v.shl(u32::try_from(exponent + k).expect("a non-negative shift"))
    };
    let denominator = Wide1152::from_i64(1).shl(u32::try_from(k).expect("at most 1074"));
    let (p, q) = simplest(scaled(m, e), scaled(half.0, half.1), denominator, operation)?;
    let overflow = Error::Overflow { operation };
    let (Some(p), Some(q)) = (fit_i64(p), fit_i64(q)) else {
        return Err(overflow);
    };
    Rational::new(if x < 0.0 { -p } else { p }, q)
}

/// The simplest fraction p/q, as (p, q), strictly between (`centre` − `half`)/`denominator` and
/// (`centre` + `half`)/`denominator`, for a `centre` that is not negative and positive `half` and
/// `denominator`, by the continued fraction common to the two ends: an integer strictly inside if
/// there is one (the smallest), else ⌊lo⌋ + 1/y with y the simplest fraction of the interval
/// (1/(hi − ⌊lo⌋), 1/(lo − ⌊lo⌋)).
fn simplest(
    centre: Wide1152,
    half: Wide1152,
    denominator: Wide1152,
    operation: &'static str,
) -> Result<(i128, i128)> {
    let overflow = Error::Overflow { operation };
    let mut a = centre.sub(half);
    if a < Wide1152::ZERO {
        // The interval holds 0.
        return Ok((0, 1));
    }
    let mut b = denominator;
    let mut c = centre.add(half);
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
    Ok((p, q))
}

/// The operation of an overflow on the way, which the caller replaces.
const READING: &str = "reading of a number as a fraction";

/// A number of a caller as the decimal it is written, `digits`·10^(−`places`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Decimal {
    digits: i128,
    places: u32,
}

impl Decimal {
    /// The decimal written `text`, digits, a point and digits, negated where `negative`. As the
    /// parts of a fraction are, its digits without the point and the power of ten under them are
    /// read below 2¹²⁷ as written.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] beyond.
    pub(crate) fn from_text(text: &str, negative: bool) -> Result<Self> {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let digits: Option<i128> = format!("{whole}{fraction}").parse().ok();
        let places = u32::try_from(fraction.len()).ok();
        match (digits, places) {
            (Some(digits), Some(places)) if 10_i128.checked_pow(places).is_some() => Ok(Self {
                digits: if negative { -digits } else { digits },
                places,
            }),
            _ => Err(Error::Overflow { operation: READING }),
        }
    }

    /// The number `x`: an integer as itself, any other the shortest decimal that is read as it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a number that is not finite, [`Error::Overflow`] for one of 2⁶³ or
    /// more in magnitude, which no fraction of the crate is.
    pub(crate) fn from_f64(x: f64) -> Result<Self> {
        if !x.is_finite() {
            return Err(Error::NotFinite { operation: READING });
        }
        if x.abs() >= FRACTION_BOUND {
            return Err(Error::Overflow { operation: READING });
        }
        if x.fract() == 0.0 {
            // The shortest digits of an integer above 2⁵³ are those of another integer.
            #[allow(clippy::cast_possible_truncation)]
            let digits = i128::from(x as i64);
            return Ok(Self { digits, places: 0 });
        }
        // d.ddde±n, the shortest digits that are read back as the number, on every platform.
        let text = format!("{x:e}");
        let (mantissa, exponent) = text.split_once('e').expect("a mantissa and an exponent");
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits: i128 = format!("{whole}{fraction}")
            .parse()
            .expect("at most 17 digits");
        let exponent: i32 = exponent.parse().expect("an exponent of at most 324");
        let places = i32::try_from(fraction.len()).expect("at most 16 digits") - exponent;
        Ok(Self {
            digits,
            places: u32::try_from(places).expect("the places of a number that is no integer"),
        })
    }

    /// The value, exact.
    fn value(self) -> BigFraction {
        BigFraction::new(BigInt::from_i128(self.digits), power_of_ten(self.places))
            .expect("a power of ten is not zero")
    }
}

/// 10^`exponent`.
fn power_of_ten(exponent: u32) -> BigInt {
    let zeros = usize::try_from(exponent).expect("the places of a number");
    BigInt::from_decimal(&format!("1{}", "0".repeat(zeros)))
}

/// What a number of a caller is as a fraction written to rounding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrittenFraction {
    /// This fraction.
    Fraction(Rational),
    /// A third or a sixth rounded to a number of places in [`ROUNDED_SIXTH_PLACES`], or the decimal
    /// itself: the number does not say which.
    RoundedSixth {
        /// The third or the sixth.
        sixth: Rational,
        /// The decimal as a fraction.
        decimal: Rational,
    },
    /// No fraction written to rounding.
    Other,
}

impl WrittenFraction {
    /// What a number is that lies within [`WRITTEN_FRACTION_EPSILON`] of `f`, a fraction with a
    /// denominator of at most [`WRITTEN_FRACTION_DENOMINATOR`], and that may be written with a
    /// number of places that `written` admits.
    fn of(f: Rational, written: impl Fn(u32) -> bool) -> Self {
        let sixth = ROUNDED_SIXTH_PLACES
            .into_iter()
            .filter(|&places| written(places))
            .find_map(|places| rounded_sixth(f, places));
        match sixth {
            Some(sixth) => Self::RoundedSixth { sixth, decimal: f },
            None => Self::Fraction(f),
        }
    }
}

/// The fraction a number in floating point is written to rounding: within
/// [`WRITTEN_FRACTION_EPSILON`] and with a denominator of at most [`WRITTEN_FRACTION_DENOMINATOR`]
/// (2/3 written to ten digits is 2/3), but no third or sixth rounded to two or three places
/// (0.667). Decided exactly on the binary value; the number does not tell the places it was
/// written with, 0.330 being 0.33.
pub(crate) fn written_fraction(x: f64) -> WrittenFraction {
    // A number with a fractional part lies below 2⁵², so that its fraction, of a denominator of at
    // most 1000, fits.
    match simplest_within(x, WRITTEN_FRACTION_EPSILON, READING) {
        Ok(f) if f.denom() <= WRITTEN_FRACTION_DENOMINATOR => WrittenFraction::of(f, |_| true),
        _ => WrittenFraction::Other,
    }
}

/// The fraction a decimal of a text is written to rounding, by the bounds of [`written_fraction`]
/// decided exactly on the decimal ([`Decimal::from_text`], with at most 38 places). The places are
/// those written: 0.330 is 33/100, no rounding of 1/3 to three places.
///
/// # Errors
///
/// [`Error::Overflow`] for a decimal of 2⁶³ or more in magnitude, and where its fraction does not
/// fit.
pub(crate) fn written_decimal(x: Decimal) -> Result<WrittenFraction> {
    let overflow = Error::Overflow { operation: READING };
    let scale = 10_i128
        .checked_pow(x.places)
        .expect("a decimal of a text has at most 38 places");
    let magnitude = x.digits.abs();
    if magnitude / scale > i128::from(i64::MAX) {
        return Err(overflow);
    }
    // The decimal and the bound over the product of their denominators.
    let bound = Decimal::from_f64(WRITTEN_FRACTION_EPSILON)?;
    let scale = Wide1152::from_i128(scale);
    let bound_scale = Wide1152::from_i128(10_i128.pow(bound.places));
    let (p, q) = simplest(
        Wide1152::from_i128(magnitude).mul(bound_scale),
        Wide1152::from_i128(bound.digits).mul(scale),
        scale.mul(bound_scale),
        READING,
    )?;
    if q > i128::from(WRITTEN_FRACTION_DENOMINATOR) {
        return Ok(WrittenFraction::Other);
    }
    let p = fit_i64(if x.digits < 0 { -p } else { p }).ok_or(overflow)?;
    let f = Rational::new(p, fit_i64(q).expect("a denominator of at most 1000"))?;
    // A decimal beside the fraction (0.3330000001) has more places than any rounding, and may be
    // the rounding with an error, as a number in floating point may.
    let exact = x.value().sub(&BigFraction::of(f)).is_zero();
    Ok(WrittenFraction::of(f, |places| {
        !exact || places == x.places
    }))
}

/// Whether the fraction `f` lies within `tolerance` of `x`, both finite, decided exactly on their
/// binary values.
pub(crate) fn lies_within(f: Rational, x: f64, tolerance: f64) -> bool {
    let distance = BigFraction::from_f64(x).sub(&BigFraction::of(f)).abs();
    distance.cmp_value(&BigFraction::from_f64(tolerance)) == Ordering::Less
}

/// The third or sixth, no half and no integer, whose rounding to `places` places is `x`.
fn rounded_sixth(x: Rational, places: u32) -> Option<Rational> {
    let unit = 10_i64.pow(places);
    if x.denom() == 1 || unit % x.denom() != 0 {
        return None;
    }
    // x = n/unit is the rounding of m/6 where |n/unit − m/6| < 1/(2·unit); the two sides are
    // never equal, as 6n − m·unit is even.
    let n = i128::from(x.numer()) * i128::from(unit / x.denom());
    let unit = i128::from(unit);
    let m = (6 * n + unit / 2).div_euclid(unit);
    if m % 3 == 0 || (6 * n - m * unit).abs() >= 3 {
        return None;
    }
    // x has a denominator of at least 50, so that 6x fits.
    Rational::new(fit_i64(m)?, 6).ok()
}

/// The component of the translation part of an operation that a number of a caller is written
/// as, a multiple of 1/[`WRITTEN_TRANSLATION_DENOMINATOR`]: the number itself, or, where it has at
/// least [`WRITTEN_TRANSLATION_PLACES`] places, the multiple whose rounding to them it is, or that
/// lies within [`WRITTEN_FRACTION_EPSILON`] of it (1/3 computed in binary64, 0.33333333333333337);
/// `None` for any other number.
///
/// # Errors
///
/// [`Error::Overflow`] where the multiple does not fit.
pub(crate) fn written_translation(x: Decimal) -> Result<Option<Rational>> {
    let fraction = |n: BigInt, d: BigInt| BigFraction::new(n, d).expect("a positive denominator");
    let (one, two) = (BigInt::from_i64(1), BigInt::from_i64(2));
    let half = fraction(one.clone(), two.clone());
    let count = BigInt::from_i64(WRITTEN_TRANSLATION_DENOMINATOR);
    let value = x.value();
    let scaled = value.mul(&BigFraction::integer(&count));
    let multiple = fraction(scaled.add(&half).floor_quotient(1), count);
    let distance = value.sub(&multiple).abs();
    let below = |bound: BigFraction| distance.cmp_value(&bound) == Ordering::Less;
    // From three places on no decimal lies exactly between two roundings, half a unit of its last
    // place from m/24: 2·digits ± 1 would be m·10^places/12, which is even where it is an integer.
    let rounded = i64::from(x.places) >= WRITTEN_TRANSLATION_PLACES
        && (below(fraction(one, power_of_ten(x.places).mul(&two)))
            || below(Decimal::from_f64(WRITTEN_FRACTION_EPSILON)?.value()));
    if distance.is_zero() || rounded {
        multiple.to_rational(READING).map(Some)
    } else {
        Ok(None)
    }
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
        for (x, written) in [
            (0.666_666_666_7, WrittenFraction::Fraction(r(2, 3))),
            (0.0625, WrittenFraction::Fraction(r(1, 16))),
            (0.123_4, WrittenFraction::Other),
            (0.866_025_403_784_438_6, WrittenFraction::Other),
        ] {
            assert_eq!(written_fraction(x), written, "{x}");
            assert_eq!(written_decimal(text(&x.to_string())), Ok(written), "{x}");
        }
        // Within 10⁻⁹, not at 10⁻⁹, in floating point and as a decimal.
        for (x, written) in [
            ("0.000000001", WrittenFraction::Other),
            ("0.0000000009", WrittenFraction::Fraction(r(0, 1))),
            ("0.3333333324", WrittenFraction::Fraction(r(1, 3))),
            ("0.3333333323", WrittenFraction::Other),
            ("-0.333333333", WrittenFraction::Fraction(r(-1, 3))),
        ] {
            assert_eq!(written_fraction(x.parse().unwrap()), written, "{x}");
            assert_eq!(written_decimal(text(x)), Ok(written), "{x}");
        }
        // At 10⁻⁹ itself the binary value lies within, the decimal does not.
        assert_eq!(
            written_fraction(0.875_000_001),
            WrittenFraction::Fraction(r(7, 8))
        );
        assert_eq!(
            written_decimal(text("0.875000001")),
            Ok(WrittenFraction::Other)
        );
        // 1.8·10¹⁹/2 does not fit; beside it no fraction of a small denominator.
        for x in ["9223372036854775808.0", "9000000000000000000.5"] {
            assert!(
                matches!(written_decimal(text(x)), Err(Error::Overflow { .. })),
                "{x}"
            );
        }
        assert_eq!(
            written_decimal(text("9000000000000000000.1234567")),
            Ok(WrittenFraction::Other)
        );
        // The most places a decimal of a text has.
        let long = format!("0.{}", "3".repeat(38));
        assert_eq!(
            written_decimal(text(&long)),
            Ok(WrittenFraction::Fraction(r(1, 3)))
        );
        // Decided on the decimal itself, where a double has no places left.
        assert_eq!(
            written_decimal(text("9007199254740993.0")),
            Ok(WrittenFraction::Fraction(r(9_007_199_254_740_993, 1)))
        );
    }

    /// The decimal written `text`, with a sign or without.
    fn text(text: &str) -> Decimal {
        match text.strip_prefix('-') {
            Some(number) => Decimal::from_text(number, true),
            None => Decimal::from_text(text, false),
        }
        .unwrap()
    }

    /// The decimal `digits`·10^(−`places`), written with all its places.
    fn written(digits: i128, places: u32) -> String {
        let unit = 10_i128.pow(places);
        let sign = if digits < 0 { "-" } else { "" };
        let width = usize::try_from(places).unwrap();
        let digits = digits.abs();
        format!("{sign}{}.{:0width$}", digits / unit, digits % unit)
    }

    #[test]
    fn a_rounded_third_or_sixth_of_two_or_three_places_is_no_written_fraction() {
        for places in 1..=3 {
            let unit = 10_i128.pow(places);
            for n in -2 * unit..=2 * unit {
                // The thirds and sixths whose rounding to the places n is, by their places.
                let rest = n.rem_euclid(unit);
                let sixths: &[(i128, i64)] = match places {
                    1 => &[],
                    2 => &[(17, 1), (33, 2), (67, 4), (83, 5)],
                    _ => &[(167, 1), (333, 2), (667, 4), (833, 5)],
                };
                let whole = i64::try_from(n.div_euclid(unit)).unwrap();
                let decimal = r(i64::try_from(n).unwrap(), i64::try_from(unit).unwrap());
                let expected = match sixths.iter().find(|(d, _)| *d == rest) {
                    Some((_, m)) => WrittenFraction::RoundedSixth {
                        sixth: r(6 * whole + m, 6),
                        decimal,
                    },
                    None => WrittenFraction::Fraction(decimal),
                };
                let x = written(n, places);
                assert_eq!(written_decimal(text(&x)), Ok(expected), "{x}");
                // In floating point 0.330 is 0.33, which has two places.
                if places < 3 || n % 10 != 0 {
                    assert_eq!(written_fraction(x.parse().unwrap()), expected, "{x}");
                }
            }
        }
        // The places written count, in floating point no zeros at the end; beside a rounded third
        // the number may be one computed.
        let third = |n, d| WrittenFraction::RoundedSixth {
            sixth: r(1, 3),
            decimal: r(n, d),
        };
        for (x, decimal, double) in [
            (
                "0.330",
                WrittenFraction::Fraction(r(33, 100)),
                third(33, 100),
            ),
            (
                "0.3300",
                WrittenFraction::Fraction(r(33, 100)),
                third(33, 100),
            ),
            (
                "0.3330",
                WrittenFraction::Fraction(r(333, 1000)),
                third(333, 1000),
            ),
            ("0.33", third(33, 100), third(33, 100)),
            ("0.3330000001", third(333, 1000), third(333, 1000)),
        ] {
            assert_eq!(written_decimal(text(x)), Ok(decimal), "{x}");
            assert_eq!(written_fraction(x.parse().unwrap()), double, "{x}");
        }
        // With four to eight places a rounded third is no fraction written to rounding, from
        // nine on it is the third.
        for places in 4..=17 {
            let x = written((10_i128.pow(places) - 1) / 3, places);
            let expected = if places < 9 {
                WrittenFraction::Other
            } else {
                WrittenFraction::Fraction(r(1, 3))
            };
            assert_eq!(written_decimal(text(&x)), Ok(expected), "{x}");
            assert_eq!(written_fraction(x.parse().unwrap()), expected, "{x}");
        }
    }

    #[test]
    fn a_double_is_read_as_its_shortest_decimal() {
        for (x, digits, places) in [
            (0.0, 0, 0),
            (-0.0, 0, 0),
            (0.333, 333, 3),
            (-0.25, -25, 2),
            (1.5, 15, 1),
            (100.0, 100, 0),
            (1e18, 1_000_000_000_000_000_000, 0),
            (1.0 / 3.0, 3_333_333_333_333_333, 16),
            (0.1 + 0.2, 30_000_000_000_000_004, 17),
            (5e-324, 5, 324),
            (1e-9, 1, 9),
        ] {
            assert_eq!(
                Decimal::from_f64(x),
                Ok(Decimal { digits, places }),
                "{x:?}"
            );
        }
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(Decimal::from_f64(x), Err(Error::NotFinite { .. })));
        }
        let least = 9_223_372_036_854_775_808.0;
        assert!(matches!(
            Decimal::from_f64(-least),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(
            Decimal::from_f64(9_223_372_036_854_774_784.0),
            Ok(Decimal {
                digits: 9_223_372_036_854_774_784,
                places: 0
            })
        );
        // The digits and the power of ten of a text lie below 2¹²⁷, as written.
        assert!(Decimal::from_text(&format!("0.{}", "3".repeat(38)), false).is_ok());
        assert!(Decimal::from_text(&format!("0.{}", "0".repeat(39)), false).is_err());
        assert!(Decimal::from_text(&format!("{}.5", "9".repeat(38)), false).is_err());
    }

    /// The translation the decimal `x` is written as, the same in floating point.
    fn translation(x: &str) -> Option<Rational> {
        let read = written_translation(text(x)).unwrap();
        let double = Decimal::from_f64(x.parse().unwrap()).unwrap();
        assert_eq!(written_translation(double), Ok(read), "{x}");
        read
    }

    #[test]
    fn every_multiple_of_a_24th_is_read_at_3_to_17_places_and_no_neighbour() {
        for m in -60_i64..=60 {
            for places in 3..=17 {
                // m/24 rounded to the places, half away from zero (no multiple is such a half).
                let unit = 10_i128.pow(places);
                let rounded = (2 * i128::from(m) * unit + 24).div_euclid(48);
                assert_eq!(
                    translation(&written(rounded, places)),
                    Some(r(m, 24)),
                    "{m}/24 to {places} places"
                );
                // Its neighbours of the same places are no translation, until the bound 10⁻⁹
                // holds them.
                for d in [-1, 1] {
                    let expected = match places {
                        ..9 => None,
                        // Which of the two lies within it differs from multiple to multiple.
                        9 => continue,
                        _ => Some(r(m, 24)),
                    };
                    assert_eq!(
                        translation(&written(rounded + d, places)),
                        expected,
                        "beside {m}/24 at {places} places"
                    );
                }
            }
        }
        // With one and two places only a multiple written exactly: the halves and the quarters.
        for (places, count) in [(1, 2), (2, 4), (3, 24)] {
            let read = (0..10_i128.pow(places))
                .filter(|&n| translation(&written(n, places)).is_some())
                .count();
            assert_eq!(read, count, "{places} places");
        }
        for (x, expected) in [
            ("0.33", None),
            // Cut off, not rounded; the wrong side of the last place.
            ("0.666", None),
            ("0.6666", None),
            ("0.337", None),
            ("0.1", None),
            // The bound 10⁻⁹ from nine places on.
            ("0.333333332", None),
            ("0.333333334", Some(r(1, 3))),
            ("0.3333333323", None),
            ("0.3333333324", Some(r(1, 3))),
            ("0.000000001", None),
            ("0.0000000009", Some(r(0, 1))),
            ("0.9999999999", Some(r(1, 1))),
            ("0.9999", None),
            // 1/3 and 2/3 computed in binary64, cut off and rounded up.
            ("0.6666666666666666", Some(r(2, 3))),
            ("0.33333333333333337", Some(r(1, 3))),
            ("12.0", Some(r(12, 1))),
            ("-7.125", Some(r(-57, 8))),
        ] {
            assert_eq!(translation(x), expected, "{x}");
        }
        assert_eq!(
            written_translation(Decimal::from_f64(5e-324).unwrap()),
            Ok(Some(r(0, 1)))
        );
        assert!(matches!(
            written_translation(text("9223372036854775807.5")),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(
            written_translation(text("4611686018427387903.5")),
            Ok(Some(r(i64::MAX, 2)))
        );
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

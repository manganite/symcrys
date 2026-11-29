//! `Rational` is exact: every result in range equals the exact value, in lowest terms with a
//! positive denominator, and every result out of range is an error, never a panic or a wrapped
//! value.

use proptest::prelude::*;
use symcrys_next::Error;
use symcrys_next::math::Rational;

/// Small fractions, whose exact arithmetic fits in i128 for the reference.
fn small() -> impl Strategy<Value = (i64, i64)> {
    (
        -(1_i64 << 30)..=(1 << 30),
        (1_i64..=(1 << 30)).prop_flat_map(|d| prop_oneof![Just(d), Just(-d)]),
    )
}

/// Any pair of 64-bit integers with a non-zero denominator.
fn any_fraction() -> impl Strategy<Value = (i64, i64)> {
    (
        any::<i64>(),
        any::<i64>().prop_filter("non-zero", |d| *d != 0),
    )
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The exact value `p/q` (q ≠ 0) as a canonical pair, or `None` beyond the range of `Rational`.
fn canonical(p: i128, q: i128) -> Option<(i64, i64)> {
    let g = gcd(p, q);
    let (mut p, mut q) = (p / g, q / g);
    if q < 0 {
        (p, q) = (-p, -q);
    }
    let fits = |x: i128| x.abs() <= i128::from(i64::MAX);
    (fits(p) && fits(q)).then(|| (i64::try_from(p).unwrap(), i64::try_from(q).unwrap()))
}

fn pair(x: Rational) -> (i64, i64) {
    (x.numer(), x.denom())
}

fn is_canonical(x: Rational) -> bool {
    x.denom() > 0 && gcd(i128::from(x.numer()), i128::from(x.denom())) == 1
}

proptest! {
    #[test]
    fn construction_is_exact_over_the_whole_range((n, d) in any_fraction()) {
        match (Rational::new(n, d), canonical(i128::from(n), i128::from(d))) {
            (Ok(x), Some(expected)) => {
                prop_assert!(is_canonical(x));
                prop_assert_eq!(pair(x), expected);
            }
            (Err(Error::Overflow { .. }), None) => {}
            (got, expected) => prop_assert!(false, "{n}/{d}: {got:?}, expected {expected:?}"),
        }
    }

    #[test]
    fn arithmetic_equals_the_exact_value(a in small(), b in small()) {
        let (x, y) = (Rational::new(a.0, a.1).unwrap(), Rational::new(b.0, b.1).unwrap());
        let (p, q) = (i128::from(x.numer()), i128::from(x.denom()));
        let (r, s) = (i128::from(y.numer()), i128::from(y.denom()));
        prop_assert_eq!(x.checked_add(y).map(pair).ok(), canonical(p * s + r * q, q * s));
        prop_assert_eq!(x.checked_sub(y).map(pair).ok(), canonical(p * s - r * q, q * s));
        prop_assert_eq!(x.checked_mul(y).map(pair).ok(), canonical(p * r, q * s));
        if r != 0 {
            prop_assert_eq!(x.checked_div(y).map(pair).ok(), canonical(p * s, q * r));
        }
        prop_assert_eq!(x.cmp(&y), (p * s).cmp(&(r * q)));
    }

    #[test]
    fn arithmetic_over_the_whole_range_is_canonical_or_an_overflow(a in any_fraction(), b in any_fraction()) {
        let (Ok(x), Ok(y)) = (Rational::new(a.0, a.1), Rational::new(b.0, b.1)) else {
            return Ok(());
        };
        for result in [x.checked_add(y), x.checked_sub(y), x.checked_mul(y), x.checked_div(y)] {
            match result {
                Ok(z) => prop_assert!(is_canonical(z), "{z:?}"),
                Err(Error::Overflow { .. } | Error::DivisionByZero { .. }) => {}
                Err(e) => prop_assert!(false, "{e}"),
            }
        }
        // Addition and multiplication are commutative, with the same error where they overflow.
        prop_assert_eq!(x.checked_add(y).ok(), y.checked_add(x).ok());
        prop_assert_eq!(x.checked_mul(y).ok(), y.checked_mul(x).ok());
        // A sum that fits gives back its terms.
        if let Ok(sum) = x.checked_add(y)
            && let Ok(back) = sum.checked_sub(y)
        {
            prop_assert_eq!(back, x);
        }
    }

    #[test]
    fn order_negation_and_reduction_modulo_one_agree((n, d) in any_fraction()) {
        let Ok(x) = Rational::new(n, d) else { return Ok(()) };
        prop_assert_eq!(-(-x), x);
        prop_assert_eq!(x.abs() >= Rational::ZERO, true);
        let f = x.fract();
        prop_assert!(Rational::ZERO <= f && f < Rational::ONE);
        prop_assert!(i128::from(x.floor()) * i128::from(x.denom()) <= i128::from(x.numer()));
        prop_assert!(i128::from(x.ceil()) * i128::from(x.denom()) >= i128::from(x.numer()));
        prop_assert!(x.ceil() - x.floor() == i64::from(!x.is_integer()));
        prop_assert_eq!(Rational::integer(x.floor()).unwrap().checked_add(f).ok(), Some(x));
    }

    #[test]
    fn text_reads_back_as_written((n, d) in any_fraction()) {
        let Ok(x) = Rational::new(n, d) else { return Ok(()) };
        prop_assert_eq!(x.to_string().parse::<Rational>(), Ok(x));
        prop_assert_eq!(format!("{n}/{d}").parse::<Rational>().ok(), Some(x));
    }

    #[test]
    fn conversion_to_f64_is_exact_for_small_fractions((n, d) in small()) {
        let x = Rational::new(n, d).unwrap();
        // Numerator and denominator below 2⁵³ convert exactly; the quotient is one correctly
        // rounded division.
        #[allow(clippy::cast_precision_loss)]
        let expected = x.numer() as f64 / x.denom() as f64;
        prop_assert_eq!(x.to_f64().to_bits(), expected.to_bits());
    }
}

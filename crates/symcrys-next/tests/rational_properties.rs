//! `Rational` is exact: every result in range equals the exact value, in lowest terms with a
//! positive denominator, and every result out of range is an error, never a panic or a wrapped
//! value.

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use symcrys_next::Error;
use symcrys_next::math::Rational;

/// Integers of every size: small ones, ones whose products stay in range or just leave it, any
/// 64-bit integer, and the ends of the range.
fn integer() -> impl Strategy<Value = i64> {
    prop_oneof![
        3 => -(1_i64 << 20)..=(1 << 20),
        3 => -(1_i64 << 40)..=(1 << 40),
        2 => any::<i64>(),
        2 => prop::sample::select(vec![
            i64::MIN, i64::MIN + 1, -(1 << 62), -(1 << 32) - 1, -2, -1, 0, 1, 2,
            (1 << 31) - 1, 1 << 32, 1 << 62, i64::MAX - 1, i64::MAX,
        ]),
    ]
}

/// A numerator and a non-zero denominator.
fn fraction() -> impl Strategy<Value = (i64, i64)> {
    (integer(), integer().prop_filter("non-zero", |d| *d != 0))
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The exact value `p/q` (q ≠ 0) as a canonical pair, or `None` beyond the range of `Rational`.
/// Every numerator and denominator below is a sum of two products of 64-bit integers, so i128
/// holds it exactly.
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

/// The exact results of the four operations on `x` and `y`, by the reference.
fn reference(x: Rational, y: Rational) -> [Option<(i64, i64)>; 4] {
    let (p, q) = (i128::from(x.numer()), i128::from(x.denom()));
    let (r, s) = (i128::from(y.numer()), i128::from(y.denom()));
    [
        canonical(p * s + r * q, q * s),
        canonical(p * s - r * q, q * s),
        canonical(p * r, q * s),
        (r != 0).then(|| canonical(p * s, q * r)).flatten(),
    ]
}

fn operations(x: Rational, y: Rational) -> [symcrys_next::Result<Rational>; 4] {
    [
        x.checked_add(y),
        x.checked_sub(y),
        x.checked_mul(y),
        x.checked_div(y),
    ]
}

#[test]
fn the_generated_operands_reach_results_in_range_and_overflows() {
    let mut runner = TestRunner::deterministic();
    let strategy = (fraction(), fraction());
    let (mut in_range, mut overflow) = (0, 0);
    for _ in 0..2000 {
        let (a, b) = strategy.new_tree(&mut runner).unwrap().current();
        let (Ok(x), Ok(y)) = (Rational::new(a.0, a.1), Rational::new(b.0, b.1)) else {
            continue;
        };
        for result in operations(x, y) {
            match result {
                Ok(z) if z.numer().unsigned_abs() > 1 << 40 => in_range += 1,
                Err(Error::Overflow { .. }) => overflow += 1,
                _ => {}
            }
        }
    }
    assert!(
        in_range > 500 && overflow > 500,
        "large results in range: {in_range}, overflows: {overflow}"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn construction_is_exact((n, d) in fraction()) {
        match (Rational::new(n, d), canonical(i128::from(n), i128::from(d))) {
            (Ok(x), Some(expected)) => prop_assert_eq!(pair(x), expected),
            (Err(Error::Overflow { .. }), None) => {}
            (got, expected) => prop_assert!(false, "{n}/{d}: {got:?}, expected {expected:?}"),
        }
    }

    #[test]
    fn arithmetic_equals_the_exact_value_or_overflows(a in fraction(), b in fraction()) {
        let (Ok(x), Ok(y)) = (Rational::new(a.0, a.1), Rational::new(b.0, b.1)) else {
            return Ok(());
        };
        for (got, expected) in operations(x, y).into_iter().zip(reference(x, y)) {
            match (got, expected) {
                (Ok(z), Some(e)) => prop_assert_eq!(pair(z), e),
                (Err(Error::Overflow { .. }), None) => {}
                (Err(Error::DivisionByZero { .. }), None) if y.is_zero() => {}
                (got, expected) => prop_assert!(false, "{x:?}, {y:?}: {got:?}, expected {expected:?}"),
            }
        }
        let (p, q) = (i128::from(x.numer()), i128::from(x.denom()));
        let (r, s) = (i128::from(y.numer()), i128::from(y.denom()));
        prop_assert_eq!(x.cmp(&y), (p * s).cmp(&(r * q)));
    }

    #[test]
    fn negation_and_reduction_modulo_one_are_exact((n, d) in fraction()) {
        let Ok(x) = Rational::new(n, d) else { return Ok(()) };
        prop_assert_eq!(-(-x), x);
        prop_assert_eq!((-x).checked_add(x), Ok(Rational::ZERO));
        let f = x.fract();
        prop_assert!(Rational::ZERO <= f && f < Rational::ONE);
        prop_assert!(i128::from(x.floor()) * i128::from(x.denom()) <= i128::from(x.numer()));
        prop_assert!(i128::from(x.ceil()) * i128::from(x.denom()) >= i128::from(x.numer()));
        prop_assert_eq!(x.ceil() - x.floor(), i64::from(!x.is_integer()));
        prop_assert_eq!(Rational::integer(x.floor()).unwrap().checked_add(f), Ok(x));
    }

    #[test]
    fn text_reads_back_as_written((n, d) in fraction()) {
        // The same value, or the same kind of error (the operation it names differs).
        match (format!("{n}/{d}").parse::<Rational>(), Rational::new(n, d)) {
            (Ok(read), Ok(x)) => {
                prop_assert_eq!(read, x);
                prop_assert_eq!(x.to_string().parse::<Rational>(), Ok(x));
            }
            (Err(Error::Overflow { .. }), Err(Error::Overflow { .. })) => {}
            (read, x) => prop_assert!(false, "{n}/{d}: read {read:?}, constructed {x:?}"),
        }
    }

    #[test]
    fn conversion_to_f64_is_correctly_rounded_up_to_2_pow_53(
        n in -(1_i64 << 53)..=(1 << 53),
        d in (1_i64..=(1 << 53)).prop_flat_map(|d| prop_oneof![Just(d), Just(-d)]),
    ) {
        let x = Rational::new(n, d).unwrap();
        let v = x.to_f64();
        #[allow(clippy::cast_precision_loss)]
        let (p, q) = (x.numer() as f64, x.denom() as f64);
        // For the correctly rounded quotient v of p/q, the residual p - v·q is exact in one fused
        // operation, and v is correctly rounded iff |p - v·q| ≤ q·ulp(v)/2, with ulp(v) a power of
        // two, so that the product is exact as well.
        let residual = (-v).mul_add(q, p);
        let ulp = if v == 0.0 { f64::from_bits(1) } else { f64::from_bits(v.abs().to_bits() + 1) - v.abs() };
        prop_assert!(residual.abs() <= q * ulp / 2.0, "{x:?} → {v:e}");
    }
}

//! Exact rational numbers of 64-bit integers.

use std::cmp::Ordering;
use std::fmt;
use std::ops::Neg;
use std::str::FromStr;

use super::integer::gcd_u128 as gcd;
use crate::error::{Error, Result};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "arithmetic of rationals";

/// An exact rational number `n/d` in lowest terms.
///
/// The denominator is positive, and numerator and denominator have a magnitude below 2⁶³ (so
/// `i64::MIN` never occurs and negation cannot fail). Equality and hashing are those of the value.
/// Arithmetic that can leave this range is `checked_*` and returns [`Error::Overflow`]; every
/// intermediate value is exact.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational {
    num: i64,
    den: i64,
}

impl Rational {
    /// Zero.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// One.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// The fraction `num/den` in lowest terms.
    ///
    /// # Errors
    ///
    /// [`Error::DivisionByZero`] for `den == 0`; [`Error::Overflow`] when the reduced numerator or
    /// denominator has the magnitude 2⁶³ (only for `i64::MIN`).
    pub fn new(num: i64, den: i64) -> Result<Self> {
        crate::error::named("Rational::new", || {
            if den == 0 {
                return Err(Error::DivisionByZero {
                    operation: OPERATION,
                });
            }
            Self::from_signed(
                (num < 0) != (den < 0),
                u128::from(num.unsigned_abs()),
                u128::from(den.unsigned_abs()),
                OPERATION,
            )
        })
    }

    /// The exact value of a finite `f64`, a fraction m/2^k in lowest terms (0.1 is
    /// 3602879701896397/2⁵⁵).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a number that is not finite; [`Error::Overflow`] where numerator or
    /// denominator does not fit (2⁶³ and more, 10⁻³⁰).
    pub fn from_f64(x: f64) -> Result<Self> {
        crate::error::named("Rational::from_f64", || {
            super::fraction::exact_value(x, OPERATION)
        })
    }

    /// The fraction `num/den` of wide integers in lowest terms.
    pub(crate) fn from_wide<const L: usize>(
        num: super::wide::Wide<L>,
        den: super::wide::Wide<L>,
        operation: &'static str,
    ) -> Result<Self> {
        if den.is_zero() {
            return Err(Error::DivisionByZero { operation });
        }
        let (negative, num, den) =
            super::wide::Wide::reduced_fraction(num, den).ok_or(Error::Overflow { operation })?;
        Self::from_signed(negative, u128::from(num), u128::from(den), operation)
    }

    /// The reduced fraction of the magnitudes `num/den` with the given sign; `den` is non-zero.
    fn from_signed(negative: bool, num: u128, den: u128, operation: &'static str) -> Result<Self> {
        debug_assert!(den != 0);
        let g = gcd(num, den);
        let (num, den) = (num / g, den / g);
        let limit = i64::MAX.unsigned_abs();
        if num > u128::from(limit) || den > u128::from(limit) {
            return Err(Error::Overflow { operation });
        }
        let num = i64::try_from(num).expect("checked against i64::MAX");
        let den = i64::try_from(den).expect("checked against i64::MAX");
        Ok(Self {
            num: if negative { -num } else { num },
            den,
        })
    }

    /// The numerator, of the sign of the number.
    #[must_use]
    pub const fn numer(self) -> i64 {
        self.num
    }

    /// The denominator, positive.
    #[must_use]
    pub const fn denom(self) -> i64 {
        self.den
    }

    /// Whether the number is an integer.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.den == 1
    }

    /// Whether the number is zero.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    /// The absolute value.
    #[must_use]
    pub const fn abs(self) -> Self {
        Self {
            num: self.num.abs(),
            den: self.den,
        }
    }

    /// `-1`, `0` or `1`, the sign of the number.
    #[must_use]
    pub const fn signum(self) -> i64 {
        self.num.signum()
    }

    /// The largest integer not above the number.
    #[must_use]
    pub const fn floor(self) -> i64 {
        self.num.div_euclid(self.den)
    }

    /// The smallest integer not below the number.
    #[must_use]
    pub const fn ceil(self) -> i64 {
        -(-self.num).div_euclid(self.den)
    }

    /// The fractional part `self - floor(self)`, in `[0, 1)`: the coordinate modulo 1.
    #[must_use]
    pub const fn fract(self) -> Self {
        // gcd(num, den) = 1 implies gcd(num mod den, den) = 1.
        Self {
            num: self.num.rem_euclid(self.den),
            den: self.den,
        }
    }

    /// The reciprocal.
    ///
    /// # Errors
    ///
    /// [`Error::DivisionByZero`] for zero.
    pub fn recip(self) -> Result<Self> {
        crate::error::named("Rational::recip", || {
            if self.num == 0 {
                return Err(Error::DivisionByZero {
                    operation: OPERATION,
                });
            }
            Ok(Self {
                num: self.den * self.num.signum(),
                den: self.num.abs(),
            })
        })
    }

    /// The exact sum.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when the sum in lowest terms does not fit.
    pub fn checked_add(self, other: Self) -> Result<Self> {
        crate::error::named("Rational::checked_add", || {
            let (a, b, c, d) = (
                i128::from(self.num),
                i128::from(self.den),
                i128::from(other.num),
                i128::from(other.den),
            );
            // The gcd of two positive denominators below 2⁶³ is below 2⁶³ as well.
            #[allow(clippy::cast_possible_wrap)]
            let g = gcd(b.unsigned_abs(), d.unsigned_abs()) as i128;
            let (b1, d1) = (b / g, d / g);
            // Each product has a magnitude below 2¹²⁶, so their sum has a magnitude below 2¹²⁷.
            let (t1, t2) = (a * d1, c * b1);
            let sum = t1 + t2;
            Self::from_signed(
                sum < 0,
                sum.unsigned_abs(),
                (b1 * d).unsigned_abs(),
                OPERATION,
            )
        })
    }

    /// The exact difference.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when the difference in lowest terms does not fit.
    pub fn checked_sub(self, other: Self) -> Result<Self> {
        crate::error::named("Rational::checked_sub", || {
            self.checked_add(-other).map_err(|_| Error::Overflow {
                operation: OPERATION,
            })
        })
    }

    /// The exact product.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when the product in lowest terms does not fit.
    pub fn checked_mul(self, other: Self) -> Result<Self> {
        crate::error::named("Rational::checked_mul", || {
            let a = u128::from(self.num.unsigned_abs());
            let b = u128::from(self.den.unsigned_abs());
            let c = u128::from(other.num.unsigned_abs());
            let d = u128::from(other.den.unsigned_abs());
            if a == 0 || c == 0 {
                return Ok(Self::ZERO);
            }
            let (g1, g2) = (gcd(a, d), gcd(c, b));
            Self::from_signed(
                (self.num < 0) != (other.num < 0),
                (a / g1) * (c / g2),
                (b / g2) * (d / g1),
                OPERATION,
            )
        })
    }

    /// The exact quotient.
    ///
    /// # Errors
    ///
    /// [`Error::DivisionByZero`] for a zero divisor; [`Error::Overflow`] when the quotient in lowest
    /// terms does not fit.
    pub fn checked_div(self, other: Self) -> Result<Self> {
        crate::error::named("Rational::checked_div", || {
            let recip = other.recip().map_err(|_| Error::DivisionByZero {
                operation: OPERATION,
            })?;
            self.checked_mul(recip).map_err(|_| Error::Overflow {
                operation: OPERATION,
            })
        })
    }

    /// The `f64` of the number, correctly rounded (ties to even): where numerator and denominator
    /// are at most 2⁵³ in magnitude they convert exactly and are divided once, otherwise the
    /// quotient is rounded from its exact value.
    #[must_use]
    pub fn to_f64(self) -> f64 {
        const EXACT: u64 = 1 << 53;
        if self.num.unsigned_abs() <= EXACT && self.den.unsigned_abs() <= EXACT {
            #[allow(clippy::cast_precision_loss)]
            return self.num as f64 / self.den as f64;
        }
        super::exact::BigFraction::of(self).to_f64()
    }
}

impl Default for Rational {
    fn default() -> Self {
        Self::ZERO
    }
}

impl Neg for Rational {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }
}

macro_rules! from_small_integer {
    ($($t:ty),*) => {$(
        impl From<$t> for Rational {
            fn from(n: $t) -> Self {
                Self {
                    num: i64::from(n),
                    den: 1,
                }
            }
        }
    )*};
}

from_small_integer!(i8, i16, i32, u8, u16, u32);

impl TryFrom<i64> for Rational {
    type Error = Error;

    /// The integer `n` as a rational.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for `i64::MIN`, whose magnitude is 2⁶³.
    fn try_from(n: i64) -> Result<Self> {
        crate::error::named("Rational::try_from", || {
            if n == i64::MIN {
                return Err(Error::Overflow {
                    operation: OPERATION,
                });
            }
            Ok(Self { num: n, den: 1 })
        })
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        // Products of two 64-bit integers are exact in i128.
        (i128::from(self.num) * i128::from(other.den))
            .cmp(&(i128::from(other.num) * i128::from(self.den)))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Rational {
    /// `n` for an integer, `n/d` otherwise; width, fill and alignment apply to the whole.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            f.pad(&self.num.to_string())
        } else {
            f.pad(&format!("{}/{}", self.num, self.den))
        }
    }
}

/// The same as [`Display`](fmt::Display): the value is the whole state.
impl fmt::Debug for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Rational {
    type Err = Error;

    /// Reads `n` or `n/d`: decimal integers, an optional sign on either, ASCII whitespace around
    /// them and around the bar. Each integer as written has a magnitude below 2¹²⁷; the fraction is
    /// then reduced (`"2/-4"` is `-1/2`) and must be in range.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a text of another form; [`Error::Overflow`] for an integer of 2¹²⁷ or
    /// more in magnitude, and where the reduced fraction does not fit; [`Error::DivisionByZero`]
    /// for a denominator of 0. The integers are read in their order, then the denominator is
    /// compared with 0.
    fn from_str(s: &str) -> Result<Self> {
        crate::error::named("Rational::from_str", || {
            let parse_error = || Error::Parse {
                operation: OPERATION,
                input: s.to_string(),
                expected: "an integer n or a fraction n/d of integers".into(),
            };
            let integer = |t: &str| -> Result<i128> {
                let t = t.trim_matches(|c: char| c.is_ascii_whitespace());
                let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(parse_error());
                }
                // Only the size of the integer can fail here: the text is a sign and digits. −2¹²⁷
                // fits an `i128`, and has the magnitude 2¹²⁷.
                t.parse::<i128>()
                    .ok()
                    .filter(|&n| n != i128::MIN)
                    .ok_or(Error::Overflow {
                        operation: OPERATION,
                    })
            };
            let (num, den) = match s.split_once('/') {
                Some((n, d)) => (integer(n)?, integer(d)?),
                None => (integer(s)?, 1),
            };
            if den == 0 {
                return Err(Error::DivisionByZero {
                    operation: OPERATION,
                });
            }
            Self::from_signed(
                (num < 0) != (den < 0),
                num.unsigned_abs(),
                den.unsigned_abs(),
                "rational parsing",
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quotient_beyond_two_to_the_53_is_rounded_once() {
        // Converted to doubles first, numerator and denominator would round the quotient twice
        // (1986977063.2633502).
        let r = Rational::new(587_739_936_949_243_097, 295_796_035).unwrap();
        assert_eq!(r.to_f64(), 1_986_977_063.263_35);
        assert_eq!(Rational::new(1, 3).unwrap().to_f64(), 1.0 / 3.0);
    }

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    #[test]
    fn construction_reduces_and_puts_the_sign_on_the_numerator() {
        assert_eq!(r(6, -4), r(-3, 2));
        assert_eq!((r(6, -4).numer(), r(6, -4).denom()), (-3, 2));
        assert_eq!(r(0, -7), Rational::ZERO);
        assert_eq!(
            Rational::new(1, 0),
            Err(Error::DivisionByZero {
                operation: "Rational::new"
            })
        );
        assert!(matches!(
            Rational::new(i64::MIN, 1),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(Rational::new(i64::MIN, 2), Ok(r(-(1 << 62), 1)));
        assert_eq!(Rational::new(i64::MIN, i64::MIN), Ok(Rational::ONE));
    }

    #[test]
    fn floor_ceil_and_fract_reduce_modulo_one() {
        assert_eq!((r(-7, 2).floor(), r(-7, 2).ceil()), (-4, -3));
        assert_eq!(r(-7, 2).fract(), r(1, 2));
        assert_eq!(r(7, 2).fract(), r(1, 2));
        assert_eq!(r(-3, 1).fract(), Rational::ZERO);
    }

    #[test]
    fn arithmetic_at_the_ends_of_the_range_is_exact_or_overflows() {
        let max = Rational::try_from(i64::MAX).unwrap();
        assert!(matches!(
            max.checked_add(Rational::ONE),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(max.checked_add(-max), Ok(Rational::ZERO));
        // Opposite terms over one denominator cancel exactly.
        let a = r(i64::MAX, i64::MAX - 1);
        let b = r(-(i64::MAX - 2), i64::MAX - 1);
        assert_eq!(a.checked_add(b), Ok(r(2, i64::MAX - 1)));
        assert_eq!(max.checked_mul(r(1, i64::MAX)), Ok(Rational::ONE));
        assert!(matches!(
            max.checked_mul(r(2, 1)),
            Err(Error::Overflow { .. })
        ));
        assert!(matches!(
            Rational::ONE.checked_div(Rational::ZERO),
            Err(Error::DivisionByZero { .. })
        ));
    }

    #[test]
    fn text_reads_and_writes_the_lowest_terms() {
        assert_eq!("2/-4".parse(), Ok(r(-1, 2)));
        assert_eq!(" +3 / 6 ".parse(), Ok(r(1, 2)));
        assert_eq!("-5".parse(), Ok(r(-5, 1)));
        assert_eq!(r(-1, 2).to_string(), "-1/2");
        assert_eq!(r(4, 2).to_string(), "2");
        assert_eq!(format!("[{:>6}]", r(1, 2)), "[   1/2]");
        assert_eq!(format!("[{:<4}]", r(-3, 1)), "[-3  ]");
        assert!(matches!(
            "\u{3000}1/2".parse::<Rational>(),
            Err(Error::Parse { .. })
        ));
        assert_eq!(
            format!("{}1/{}2", "0".repeat(40), "0".repeat(40)).parse(),
            Ok(r(1, 2))
        );
        assert!(matches!(
            "1/x".parse::<Rational>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!("1/".parse::<Rational>(), Err(Error::Parse { .. })));
        assert!(matches!(
            "--1".parse::<Rational>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!(
            "1/0".parse::<Rational>(),
            Err(Error::DivisionByZero { .. })
        ));
        assert!(matches!(
            "9223372036854775808".parse::<Rational>(),
            Err(Error::Overflow { .. })
        ));
        // Each part as written has a magnitude below 2¹²⁷, of either sign, though −2¹²⁷/2⁶⁵ is
        // −2⁶², and the integers are read in their order before the denominator is compared with 0.
        let (top, below) = (1_u128 << 127, (1_u128 << 127) - 1);
        for text in [
            format!("{top}/{}", 1_u128 << 65),
            format!("-{top}/{}", 1_u128 << 65),
            format!("1/-{top}"),
            format!("-{top}/0"),
        ] {
            assert!(
                matches!(text.parse::<Rational>(), Err(Error::Overflow { .. })),
                "{text}"
            );
        }
        assert_eq!(format!("-{below}/{below}").parse(), Ok(r(-1, 1)));
        assert!(matches!(
            format!("-{below}/0").parse::<Rational>(),
            Err(Error::DivisionByZero { .. })
        ));
        assert_eq!(
            "18446744073709551614/2".parse(),
            Ok(Rational::try_from(i64::MAX).unwrap())
        );
    }
}

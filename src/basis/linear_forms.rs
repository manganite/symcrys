//! Linear forms in letters, as ITA writes coordinates (`-x+y+1/2`), the images of a magnetic moment
//! (`u-v`), directions in letters (`[u,2u,w]`), symbolic Miller indices (`2k-h`), the bounds of an
//! asymmetric unit (`(1 + x)/2`) and the basis vectors of a change of coordinates (`a-b`,
//! `1/3(2a+b+c)`): one writer and one reader for all of them, whose parameters are the letters, the
//! kind of the coefficients (integers or fractions), the kind of the constant (an integer, a
//! fraction or none) and, for the writer, the order of the terms, as print writes each.
//!
//! A form is read as a sum of terms in any order: a letter with an optional coefficient before it
//! (`x`, `-2y`; with fractions as coefficients also `1/2a`), and a constant (`1/2`, `-1`) anywhere
//! among them, or `0` alone. Each letter stands once and the constant once, no coefficient is zero,
//! a constant that is zero (`x+0`, `x+0.000`) drops out, and the terms after the first begin with
//! their sign; a text the writer writes is read back as the same form. Every number of the text is
//! read as the value it denotes, and a value that does not fit the type of the form is an overflow.
//! With integer coefficients each written coefficient must fit as the coefficient of its letter,
//! and a fraction as a constant is read as a fraction is read, each part as written below 2¹²⁷;
//! with fractions as coefficients, those of a basis vector, each integer written in the form lies
//! below 2^[`BASIS_VECTOR_NUMBER_BITS`] (2²⁵⁶) and only the coefficients of the result must fit a
//! [`Rational`] (`2^200/2^200a`, both parts written in digits, is `a`). Each coefficient and the
//! constant of the result fit their types.
//!
//! A number is an integer or a fraction. A decimal (`0.5`) is read where the rule by which it is a
//! fraction is stated (`docs/process/conventions.md`): as the constant of a coordinate of an
//! operation ([`Translation`]) and as a component of an origin shift ([`read_fractions`]); anywhere
//! else it is refused as a decimal, but for a constant that is zero.
//!
//! A vector with fractions as coefficients is written as Vol. A1 (2006, p. 283) writes the basis
//! vectors of a change: with integer coefficients as it is, else with one fraction, the content of
//! the vector, before the form of integers it multiplies (`1/3(-a-2b+c)`, `2/3a`); and read in
//! that form, with a sign or nothing before the parentheses, a divisor after them (`(b+c)/2`) or a
//! fraction on each term (`1/2a+b`).
//!
//! A bound of an asymmetric unit is written as ITA 2016 Chapter 2.2 writes it, with spaces about its
//! signs, the constant first and the positive terms before the negative ones: with integer
//! coefficients as it is (`1/2 - x`, `2y`), else over one denominator (`(1 + x)/2`, `x/2`). It is
//! read in the forms of a vector, with a constant.

use std::fmt;

use crate::error::{
    Error, not_written_fraction_reason, not_written_translation_reason, rounded_sixth_reason,
};
use crate::math::exact::BigFraction;
use crate::math::fraction::{Decimal, WrittenFraction, written_decimal, written_translation};
use crate::math::integer::gcd_u128;
use crate::math::matrix::assert_small;
use crate::math::wide::{BigInt, Wide256};
use crate::math::{Matrix, Rational, Vector};
use crate::tolerances::BASIS_VECTOR_NUMBER_BITS;

/// The letters of the parameters of a point, in their order: those of a dimension N are the first N
/// (ITA 2016 § 2.1.3.16 writes x alone on a line).
pub(crate) const POINT_LETTERS: &str = "xyz";

/// The letters of the components of a magnetic moment, in their order, as ITA 2016 Table 3.6.3.2
/// (p. 862) writes the moment `[u,v,w]`: those of a dimension N are the first N.
pub(crate) const MOMENT_LETTERS: &str = "uvw";

/// The letters of the basis vectors of a coordinate system, in their order, as ITA 2016
/// eq. (1.5.1.8) (p. 83) writes a change of basis: those of a dimension N are the first N.
pub(crate) const BASIS_LETTERS: &str = "abc";

/// The first N letters of `alphabet`, those of a dimension N, as a text lists them: `x, y, z`.
pub(crate) fn letter_list<const N: usize>(alphabet: &str) -> String {
    alphabet[..N]
        .chars()
        .map(String::from)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The letters of the forms of a dimension N.
#[derive(Clone, Copy)]
pub(crate) struct FormLetters<const N: usize> {
    /// The letters of every dimension in their order; the first N are those of the forms, each
    /// standing for its parameter.
    alphabet: &'static str,
    /// A further letter that stands for a form of the others, with that form where the dimension
    /// has it: i = −(h + k) of hexagonal axes, where there are h and k.
    derived: Option<(char, Option<[i64; N]>)>,
}

impl<const N: usize> FormLetters<N> {
    /// The first N letters of `alphabet`, one for each of the dimensions 1, 2 and 3, and the
    /// letter `derived` for the form it stands for where the dimension has it. A dimension other
    /// than 1, 2 and 3 is refused at compile time.
    pub(crate) const fn new(
        alphabet: &'static str,
        derived: Option<(char, Option<[i64; N]>)>,
    ) -> Self {
        assert_small::<N>();
        Self { alphabet, derived }
    }

    /// The letters of the forms, the first N of the alphabet.
    fn letters(&self) -> &'static str {
        &self.alphabet[..N]
    }

    /// The place of a letter among the letters of the forms (`None` for the derived letter) and
    /// the coefficients of the form it stands for, or why it is not read: a letter of another
    /// dimension, or no letter of the forms at all.
    fn form_of(&self, letter: char) -> Result<(Option<usize>, [i64; N]), FormRefusal> {
        if let Some(j) = self.letters().find(letter) {
            let mut unit = [0; N];
            unit[j] = 1;
            return Ok((Some(j), unit));
        }
        match self.derived {
            Some((d, Some(form))) if d == letter => return Ok((None, form)),
            Some((d, None)) if d == letter => {
                return Err(FormRefusal::Foreign {
                    letter,
                    dimension: N,
                });
            }
            _ => {}
        }
        if self.alphabet.contains(letter) {
            Err(FormRefusal::Foreign {
                letter,
                dimension: N,
            })
        } else {
            Err(FormRefusal::Malformed)
        }
    }
}

/// Why a text is no linear form of its letters.
#[derive(Debug)]
pub(crate) enum FormRefusal {
    /// Not a sum of terms as the forms are written.
    Malformed,
    /// A letter stands twice in the form.
    RepeatedLetter {
        /// The letter.
        letter: char,
        /// The form as given.
        form: String,
    },
    /// The form has two constants.
    RepeatedConstant {
        /// The form as given.
        form: String,
    },
    /// A coefficient is zero, or the factor of a vector.
    ZeroCoefficient {
        /// The form as given.
        form: String,
    },
    /// A decimal where a number is an integer or a fraction.
    Decimal {
        /// The decimal as given.
        number: String,
        /// Whether the number may be a fraction, not an integer only.
        fraction: bool,
    },
    /// A decimal in the translation part of an operation that is no multiple of 1/24
    /// ([`written_translation`]).
    NotTranslation {
        /// The decimal as given.
        number: String,
    },
    /// A decimal in an origin shift that is no fraction written to rounding
    /// ([`written_decimal`]).
    NotWritten {
        /// The decimal as given.
        number: String,
    },
    /// A decimal in an origin shift that may be a third or a sixth, rounded, or itself.
    RoundedSixth {
        /// The decimal as given.
        number: String,
        /// The third or the sixth.
        sixth: Rational,
        /// The decimal as a fraction.
        decimal: Rational,
    },
    /// A constant in a form of a kind without one, a basis vector.
    Constant {
        /// The form as given.
        form: String,
    },
    /// A number other than 0 in the indices of a direction in letters.
    BesideLetters {
        /// The index as given.
        form: String,
    },
    /// A letter of the forms of another dimension.
    Foreign {
        /// The letter.
        letter: char,
        /// The dimension of the forms.
        dimension: usize,
    },
    /// A fraction has the denominator 0, or the divisor of a vector is 0.
    DivisionByZero,
    /// A written coefficient does not fit as the coefficient of its letter, or a coefficient or
    /// the constant of the form does not fit its type.
    Overflow,
}

impl FormRefusal {
    /// The refusal with `text` as the form it quotes, where the reader was given another writing of
    /// that text.
    fn of(mut self, text: &str) -> Self {
        if let Self::RepeatedLetter { form, .. }
        | Self::RepeatedConstant { form }
        | Self::ZeroCoefficient { form } = &mut self
        {
            *form = text.to_string();
        }
        self
    }

    /// The error of the refusal of `input` in `operation`: [`Error::Overflow`] for a number that
    /// does not fit, [`Error::DivisionByZero`] for a denominator of 0, otherwise [`Error::Parse`]
    /// with what the text should have been and, where the refusal says more, what is wrong with it.
    pub(crate) fn into_error(
        self,
        operation: &'static str,
        input: &str,
        expected: impl FnOnce() -> String,
    ) -> Error {
        let clause = match self {
            Self::Overflow => return Error::Overflow { operation },
            Self::DivisionByZero => return Error::DivisionByZero { operation },
            Self::Malformed => None,
            Self::RepeatedLetter { letter, form } => Some(format!(
                "{letter} stands twice in {form}, where each letter stands once: write it once, \
                 with the sum of its coefficients, or leave it out where the sum is zero"
            )),
            Self::RepeatedConstant { form } => Some(format!(
                "{form} has two constants, where there is one at most: write their sum, or none \
                 where the sum is zero"
            )),
            Self::ZeroCoefficient { form } => Some(format!(
                "{form} has a coefficient that is zero: leave out its term, and write a form that \
                 is zero as 0"
            )),
            Self::BesideLetters { form } => Some(format!(
                "{form} holds a number other than 0, which does not stand beside letters: write \
                 every index in letters or as 0, or every one as a number"
            )),
            Self::Decimal { number, fraction } => Some(if fraction {
                format!(
                    "{number} is a decimal, where a number is an integer or a fraction: write it \
                     as a fraction, such as 1/2 for 0.5"
                )
            } else {
                format!("{number} is a decimal, where a number is an integer")
            }),
            Self::NotTranslation { number } => Some(format!(
                "{number} {}: write any other number as a fraction, such as 1/10 for 0.1",
                not_written_translation_reason()
            )),
            Self::NotWritten { number } => Some(format!(
                "{number} {}: write any other number as a fraction",
                not_written_fraction_reason()
            )),
            Self::RoundedSixth {
                number,
                sixth,
                decimal,
            } => Some(format!(
                "{number} {}: write the one that is meant as a fraction",
                rounded_sixth_reason(sixth, decimal)
            )),
            Self::Constant { form } => Some(format!(
                "{form} has a constant term, which a basis vector does not have: the origin \
                 shift follows the semicolon"
            )),
            Self::Foreign { letter, dimension } => {
                Some(format!("{letter} is no letter of dimension {dimension}"))
            }
        };
        let expected = expected();
        Error::Parse {
            operation,
            input: input.to_string(),
            expected: match clause {
                Some(clause) => format!("{expected}; {clause}"),
                None => expected,
            }
            .into(),
        }
    }
}

/// A number of a form as it is written, a coefficient or a constant: its sign and its magnitude.
pub(crate) trait Written: Copy {
    /// `-1`, `0` or `1`, the sign.
    fn signum(self) -> i64;

    /// Whether the magnitude is 1, which a coefficient does not write.
    fn is_unit(self) -> bool;

    /// Writes the magnitude.
    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

/// A number of a form as it is read: an integer ([`i64`]), a fraction ([`Rational`]) or an exact
/// fraction ([`BigFraction`]) whose written parts lie below 2^[`BASIS_VECTOR_NUMBER_BITS`].
pub(crate) trait Number: Clone + Default {
    /// The number written `text`, decimal digits, and for a fraction also `n/d`, negated where
    /// `negative`; an integer below `least` does not fit, and a decimal `d.d` is refused.
    fn read(text: &str, negative: bool, least: i64) -> Result<Self, FormRefusal>;

    /// Whether the number is zero.
    fn is_zero(&self) -> bool;
}

/// The kind of the constant of a form: an integer ([`i64`]), a fraction ([`Rational`]), an exact
/// fraction ([`BigFraction`]), a component of the translation part of an operation
/// ([`Translation`]) or none ([`NoConstant`]).
pub(crate) trait Constant: Default {
    /// The constant written `text`, as [`Number::read`] reads it; `None` for a kind of form
    /// without a constant.
    fn read_constant(text: &str, negative: bool, least: i64) -> Option<Result<Self, FormRefusal>>;
}

/// The kind of the coefficients of a form: integers ([`i64`]), or exact fractions
/// ([`BigFraction`]) that the caller converts, each coefficient of the result the exact sum of
/// the written coefficients of the letters that add to it.
pub(crate) trait Coefficient: Number {
    /// The exact sum of coefficients on the way.
    type Sum: Clone + Default;

    /// `sum` plus `unit` times `coefficient`, `unit` an entry −1, 0 or 1 of the form of a letter.
    fn accumulate(sum: &Self::Sum, coefficient: &Self, unit: i64)
    -> Result<Self::Sum, FormRefusal>;

    /// The coefficient of the sum, where it fits.
    fn total(sum: Self::Sum, least: i64) -> Result<Self, FormRefusal>;
}

/// The kind of the constant of a form without one: the basis vectors of a change of coordinates,
/// whose origin shift is written apart.
#[derive(Clone, Copy, Default)]
pub(crate) struct NoConstant;

/// The constant of a coordinate of an operation, a component of its translation part: a fraction
/// written as one, or as a decimal ([`written_translation`]).
#[derive(Clone, Copy, Default)]
pub(crate) struct Translation(Rational);

impl From<Translation> for Rational {
    fn from(t: Translation) -> Self {
        t.0
    }
}

/// The number written `text`, `0` for one that is zero in any spelling, with zeros only but for a
/// denominator other than zero (`000`, `0/2`, `0.000`): zero is an integer, a fraction and a
/// decimal alike, whatever rule reads the others.
fn plain(text: &str) -> &str {
    let (number, denominator) = text.split_once('/').unwrap_or((text, "1"));
    let zero =
        number.bytes().any(|b| b == b'0') && number.bytes().all(|b| matches!(b, b'0' | b'.'));
    let divides = denominator.bytes().any(|b| b != b'0');
    if zero && divides { "0" } else { text }
}

/// Whether the number written `text` is a decimal, digits, a point and digits.
fn is_decimal(text: &str) -> bool {
    text.contains('.')
}

/// The decimal written `text` as it is given, with its sign.
fn given(text: &str, negative: bool) -> String {
    format!("{}{text}", if negative { "-" } else { "" })
}

/// The decimal written `text`, negated where `negative`.
fn decimal(text: &str, negative: bool) -> Result<Decimal, FormRefusal> {
    Decimal::from_text(text, negative).map_err(|_| FormRefusal::Overflow)
}

/// The integer `value` where it lies in `least` to `i64::MAX`, the range of a coefficient or an
/// integer constant of the forms.
fn fit(value: i128, least: i64) -> Result<i64, FormRefusal> {
    i64::try_from(value)
        .ok()
        .filter(|&v| v >= least)
        .ok_or(FormRefusal::Overflow)
}

impl Written for i64 {
    fn signum(self) -> i64 {
        i64::signum(self)
    }

    fn is_unit(self) -> bool {
        self.unsigned_abs() == 1
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.unsigned_abs())
    }
}

impl Number for i64 {
    fn read(text: &str, negative: bool, least: i64) -> Result<Self, FormRefusal> {
        if is_decimal(text) {
            return Err(FormRefusal::Decimal {
                number: given(text, negative),
                fraction: false,
            });
        }
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(FormRefusal::Malformed);
        }
        let magnitude = i128::from(magnitude(text)?);
        fit(if negative { -magnitude } else { magnitude }, least)
    }

    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl Constant for i64 {
    fn read_constant(text: &str, negative: bool, least: i64) -> Option<Result<Self, FormRefusal>> {
        Some(Number::read(text, negative, least))
    }
}

impl Coefficient for i64 {
    type Sum = i128;

    fn accumulate(sum: &i128, coefficient: &i64, unit: i64) -> Result<i128, FormRefusal> {
        // Each coefficient fits an i64 and each form of a letter has entries −1, 0 and 1, so that
        // the sums of the few letters are exact in i128.
        Ok(sum + i128::from(*coefficient) * i128::from(unit))
    }

    fn total(sum: i128, least: i64) -> Result<i64, FormRefusal> {
        fit(sum, least)
    }
}

impl Written for Rational {
    fn signum(self) -> i64 {
        Rational::signum(self)
    }

    fn is_unit(self) -> bool {
        self.abs() == Rational::ONE
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.abs())
    }
}

impl Number for Rational {
    fn read(text: &str, negative: bool, _least: i64) -> Result<Self, FormRefusal> {
        if is_decimal(text) {
            return Err(FormRefusal::Decimal {
                number: given(text, negative),
                fraction: true,
            });
        }
        // The text is digits, or digits, a bar and digits, read as a fraction is read: each part
        // as written below 2¹²⁷, the fraction reduced and in the range of a fraction. Only its
        // size or a zero denominator can fail.
        let value: Rational = text.parse().map_err(|e| match e {
            Error::Overflow { .. } => FormRefusal::Overflow,
            Error::DivisionByZero { .. } => FormRefusal::DivisionByZero,
            _ => FormRefusal::Malformed,
        })?;
        Ok(if negative { -value } else { value })
    }

    fn is_zero(&self) -> bool {
        Rational::is_zero(*self)
    }
}

impl Constant for Rational {
    fn read_constant(text: &str, negative: bool, least: i64) -> Option<Result<Self, FormRefusal>> {
        Some(Number::read(text, negative, least))
    }
}

impl Written for Translation {
    fn signum(self) -> i64 {
        Written::signum(self.0)
    }

    fn is_unit(self) -> bool {
        self.0.is_unit()
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_magnitude(f)
    }
}

impl Constant for Translation {
    fn read_constant(text: &str, negative: bool, least: i64) -> Option<Result<Self, FormRefusal>> {
        if !is_decimal(text) {
            return Rational::read_constant(text, negative, least).map(|r| r.map(Self));
        }
        let read = decimal(text, negative).and_then(|d| match written_translation(d) {
            Ok(Some(w)) => Ok(Self(w)),
            Ok(None) => Err(FormRefusal::NotTranslation {
                number: given(text, negative),
            }),
            Err(_) => Err(FormRefusal::Overflow),
        });
        Some(read)
    }
}

impl Number for BigFraction {
    fn read(text: &str, negative: bool, _least: i64) -> Result<Self, FormRefusal> {
        if is_decimal(text) {
            return Err(FormRefusal::Decimal {
                number: given(text, negative),
                fraction: true,
            });
        }
        // The text is digits, or digits, a bar and digits: each part read as the value it
        // denotes, below 2^BASIS_VECTOR_NUMBER_BITS.
        let (numerator, denominator) = text.split_once('/').unwrap_or((text, "1"));
        let numerator = bounded_integer(numerator)?;
        let numerator = if negative { numerator.neg() } else { numerator };
        BigFraction::new(numerator, bounded_integer(denominator)?)
            .ok_or(FormRefusal::DivisionByZero)
    }

    fn is_zero(&self) -> bool {
        BigFraction::is_zero(self)
    }
}

impl Constant for BigFraction {
    fn read_constant(text: &str, negative: bool, least: i64) -> Option<Result<Self, FormRefusal>> {
        Some(Number::read(text, negative, least))
    }
}

impl Coefficient for BigFraction {
    type Sum = BigFraction;

    fn accumulate(
        sum: &BigFraction,
        coefficient: &BigFraction,
        unit: i64,
    ) -> Result<BigFraction, FormRefusal> {
        Ok(match unit.signum() {
            0 => sum.clone(),
            1 => sum.add(coefficient),
            _ => sum.sub(coefficient),
        })
    }

    fn total(sum: BigFraction, _least: i64) -> Result<BigFraction, FormRefusal> {
        Ok(sum)
    }
}

impl Written for NoConstant {
    fn signum(self) -> i64 {
        0
    }

    fn is_unit(self) -> bool {
        false
    }

    fn write_magnitude(self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl Constant for NoConstant {
    fn read_constant(_: &str, _: bool, _: i64) -> Option<Result<Self, FormRefusal>> {
        None
    }
}

/// A coefficient of the form of integers that the content of a vector multiplies
/// ([`write_vector`]), beyond `i128` where the denominators of the vector make it so.
impl Written for Wide256 {
    fn signum(self) -> i64 {
        if self.is_zero() {
            0
        } else if self.is_negative() {
            -1
        } else {
            1
        }
    }

    fn is_unit(self) -> bool {
        self.abs() == Wide256::from_i64(1)
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.abs().to_decimal())
    }
}

/// The magnitude written in the decimal digits `digits`, leading zeros allowed: below 2⁶⁴, or
/// it fits no coefficient.
fn magnitude(digits: &str) -> Result<u64, FormRefusal> {
    digits.parse().map_err(|_| FormRefusal::Overflow)
}

/// The order in which the terms of a form are written.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TermOrder {
    /// In the order of the letters, the constant last, as ITA writes coordinates (`-x+y+1/2`);
    /// directions in letters too.
    Letters,
    /// The terms with a positive coefficient first, then those with a negative one, each part in
    /// the order of the letters with the constant last, as ITA writes symbolic Miller indices
    /// (`2k-h`, `1-2h`).
    PositiveFirst,
    /// The terms with a positive coefficient first, then those with a negative one, each part with
    /// the constant first and then in the order of the letters, with spaces about the signs between
    /// them, as ITA writes the bounds of an asymmetric unit (`1/2 - x`, `1 + x`).
    Spaced,
}

/// A term of a form being written: the coefficient of a letter, or the constant.
#[derive(Clone, Copy)]
enum Term<K, C> {
    Letter(K, char),
    Constant(C),
}

impl<K: Written, C: Written> Term<K, C> {
    fn signum(self) -> i64 {
        match self {
            Self::Letter(c, _) => c.signum(),
            Self::Constant(c) => c.signum(),
        }
    }
}

/// Writes the form with the `coefficients` of `letters` and the `constant` in the order `order`: a
/// coefficient other than ±1 before its letter, a term after the first with its sign, `0` for a
/// form without terms.
pub(crate) fn write_form<K: Written, C: Written>(
    f: &mut fmt::Formatter<'_>,
    coefficients: &[K],
    constant: C,
    letters: &str,
    order: TermOrder,
) -> fmt::Result {
    let spaced = order == TermOrder::Spaced;
    let constant_at = |first: bool| (spaced == first).then_some(Term::Constant(constant));
    let terms = || {
        let letters = coefficients
            .iter()
            .zip(letters.chars())
            .map(|(&c, letter)| Term::Letter(c, letter));
        constant_at(true)
            .into_iter()
            .chain(letters)
            .chain(constant_at(false))
            .filter(|t| t.signum() != 0)
    };
    // In the order of the letters all terms at once; positive first the positive ones, then the
    // negative ones.
    let positive_first = order != TermOrder::Letters;
    let first = terms().filter(|t| !positive_first || t.signum() > 0);
    let second = terms().filter(|t| positive_first && t.signum() < 0);
    let mut empty = true;
    for term in first.chain(second) {
        f.write_str(match (term.signum() < 0, empty, spaced) {
            (true, false, true) => " - ",
            (true, _, _) => "-",
            (false, true, _) => "",
            (false, false, true) => " + ",
            (false, false, false) => "+",
        })?;
        match term {
            Term::Letter(c, letter) if c.is_unit() => write!(f, "{letter}")?,
            Term::Letter(c, letter) => {
                c.write_magnitude(f)?;
                write!(f, "{letter}")?;
            }
            Term::Constant(c) => c.write_magnitude(f)?,
        }
        empty = false;
    }
    if empty {
        f.write_str("0")?;
    }
    Ok(())
}

/// The `N` forms of a matrix and a vector of constants written with `letters` in the order of the
/// letters, as ITA writes coordinates, separated by commas.
pub(crate) fn write_forms<const N: usize>(
    f: &mut fmt::Formatter<'_>,
    linear: &Matrix<i64, N>,
    constant: &Vector<Rational, N>,
    letters: &str,
) -> fmt::Result {
    for (i, (row, &c)) in linear.rows().iter().zip(constant.components()).enumerate() {
        if i > 0 {
            f.write_str(",")?;
        }
        write_form(f, row, c, letters, TermOrder::Letters)?;
    }
    Ok(())
}

/// Writes the vector with the fractions `vector` as coefficients of `letters`, in the order of the
/// letters and without a constant, as Vol. A1 (2006) writes a basis vector (p. 283): with
/// integer coefficients as it is (`a-b`, `2a+2b`); otherwise its content, the greatest common
/// divisor of the numerators over the least common multiple of the denominators, as a fraction
/// before the form of integers that it multiplies, which stands in parentheses where it has more
/// than one term (`1/3(-a-2b+c)`, `2/3a`, `-1/2b`). `0` for the zero vector.
pub(crate) fn write_vector<const N: usize>(
    f: &mut fmt::Formatter<'_>,
    vector: &Vector<Rational, N>,
    letters: &str,
) -> fmt::Result {
    let Some(content) = vector.content() else {
        return f.write_str("0");
    };
    if content.denominator == Wide256::from_i64(1) {
        let integers = vector.components().map(Rational::numer);
        return write_form(f, &integers, NoConstant, letters, TermOrder::Letters);
    }
    let factor = format!("{}/{}", content.numerator, content.denominator.to_decimal());
    let mut terms = content
        .primitive
        .iter()
        .zip(letters.chars())
        .filter(|(c, _)| !c.is_zero());
    // One term, whose coefficient in the form of integers is 1 or −1, stands without
    // parentheses.
    if let (Some((c, letter)), None) = (terms.next(), terms.next()) {
        let sign = if c.is_negative() { "-" } else { "" };
        return write!(f, "{sign}{factor}{letter}");
    }
    write!(f, "{factor}(")?;
    write_form(
        f,
        &content.primitive,
        NoConstant,
        letters,
        TermOrder::Letters,
    )?;
    f.write_str(")")
}

/// A bound of a coordinate of an asymmetric unit, a linear form in the other coordinates and a
/// constant over one denominator, all in lowest terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LinearBound<const N: usize> {
    coefficients: [i128; N],
    constant: i128,
    denominator: i128,
}

impl<const N: usize> LinearBound<N> {
    /// The bound (`coefficients`·x + `constant`)/`denominator`, for numbers of the size of an `i64`
    /// and a positive denominator.
    pub(crate) fn new(coefficients: [i128; N], constant: i128, denominator: i128) -> Self {
        let g = coefficients
            .iter()
            .chain([&constant])
            .fold(denominator.unsigned_abs(), |g, c| {
                gcd_u128(g, c.unsigned_abs())
            });
        let g = i128::try_from(g).expect("a divisor of a number of the size of an i64");
        Self {
            coefficients: coefficients.map(|c| c / g),
            constant: constant / g,
            denominator: denominator / g,
        }
    }
}

/// The quotient n/d of integers in lowest terms, d positive, as the constant of a [`LinearBound`].
#[derive(Clone, Copy)]
struct Quotient(i128, i128);

impl Written for i128 {
    fn signum(self) -> i64 {
        i64::from(self > 0) - i64::from(self < 0)
    }

    fn is_unit(self) -> bool {
        self.unsigned_abs() == 1
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.unsigned_abs())
    }
}

impl Written for Quotient {
    fn signum(self) -> i64 {
        Written::signum(self.0)
    }

    fn is_unit(self) -> bool {
        self.1 == 1 && self.0.is_unit()
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_magnitude(f)?;
        if self.1 == 1 {
            Ok(())
        } else {
            write!(f, "/{}", self.1)
        }
    }
}

/// Writes the bound with the first N of `letters` as ITA 2016 Chapter 2.2 writes those of an
/// asymmetric unit: where every coefficient is an integer, as it is, with a fraction as constant
/// (`2/3`, `1/2 - x`, `2y`); otherwise the integers over the denominator, in parentheses where they
/// have more than one term (`(1 + x)/2`, `x/2`).
pub(crate) fn write_bound<const N: usize>(
    f: &mut fmt::Formatter<'_>,
    bound: &LinearBound<N>,
    letters: &str,
) -> fmt::Result {
    let LinearBound {
        coefficients,
        constant,
        denominator,
    } = *bound;
    if coefficients.iter().all(|c| c % denominator == 0) {
        // The bound is in lowest terms, so that the constant over the denominator is as well.
        let constant = Quotient(constant, denominator);
        let coefficients = coefficients.map(|c| c / denominator);
        return write_form(f, &coefficients, constant, letters, TermOrder::Spaced);
    }
    let terms = coefficients.iter().chain([&constant]);
    let several = terms.filter(|&&c| c != 0).count() > 1;
    f.write_str(if several { "(" } else { "" })?;
    write_form(f, &coefficients, constant, letters, TermOrder::Spaced)?;
    f.write_str(if several { ")" } else { "" })?;
    write!(f, "/{denominator}")
}

/// The end of the number that starts at `start`: its decimal digits and, where a bar follows
/// them, the bar and the digits of a denominator, or where a point does, the point and the digits
/// of a decimal; `start` itself where no digit stands there.
fn number_end(bytes: &[u8], start: usize) -> Result<usize, FormRefusal> {
    let digits = |mut pos: usize| {
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
        }
        pos
    };
    let pos = digits(start);
    if pos > start && matches!(bytes.get(pos), Some(b'/' | b'.')) {
        let end = digits(pos + 1);
        if end == pos + 1 {
            return Err(FormRefusal::Malformed);
        }
        return Ok(end);
    }
    Ok(pos)
}

/// The form written `text` in the letters `letters`, its coefficients of the kind `K` summed
/// exactly, with the constant of the kind `C`; a letter that stands for a form of the others adds
/// that form. The coefficients and an integer constant of the type of the forms lie in `least` to
/// `i64::MAX` (`i64::MIN` for coordinates, −(2⁶³ − 1) for indices): each written coefficient as the
/// coefficient of its letter, and each coefficient and the constant of the result.
pub(crate) fn read_form<const N: usize, K: Coefficient, C: Constant>(
    text: &str,
    letters: &FormLetters<N>,
    least: i64,
) -> Result<([K; N], C), FormRefusal> {
    let mut sums: [K::Sum; N] = std::array::from_fn(|_| K::Sum::default());
    let mut constant: Option<C> = None;
    if text == "0" {
        return Ok((std::array::from_fn(|_| K::default()), C::default()));
    }
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Err(FormRefusal::Malformed);
    }
    // Whether each of the N letters, and the derived one, has been read.
    let mut used = [false; N];
    let mut used_derived = false;
    let mut pos = 0;
    while pos < bytes.len() {
        let negative = match bytes[pos] {
            b'-' => {
                pos += 1;
                true
            }
            b'+' if pos > 0 => {
                pos += 1;
                false
            }
            _ if pos > 0 => return Err(FormRefusal::Malformed),
            _ => false,
        };
        let start = pos;
        pos = number_end(bytes, pos)?;
        let number = &text[start..pos];
        match bytes.get(pos) {
            Some(&b) if b.is_ascii_alphabetic() => {
                let letter = char::from(b);
                pos += 1;
                let (place, form) = letters.form_of(letter)?;
                let seen = match place {
                    Some(j) => &mut used[j],
                    None => &mut used_derived,
                };
                if std::mem::replace(seen, true) {
                    return Err(FormRefusal::RepeatedLetter {
                        letter,
                        form: text.to_string(),
                    });
                }
                let written = if number.is_empty() { "1" } else { number };
                let coefficient = K::read(written, negative, least)?;
                if coefficient.is_zero() {
                    return Err(FormRefusal::ZeroCoefficient {
                        form: text.to_string(),
                    });
                }
                for (sum, unit) in sums.iter_mut().zip(form) {
                    *sum = K::accumulate(sum, &coefficient, unit)?;
                }
            }
            _ => {
                if number.is_empty() {
                    return Err(FormRefusal::Malformed);
                }
                let Some(value) = C::read_constant(plain(number), negative, least) else {
                    return Err(FormRefusal::Constant {
                        form: text.to_string(),
                    });
                };
                let value = value.map_err(|refusal| match (refusal, bytes.get(pos)) {
                    // A denominator that goes on (`1/0.0`, `1/0/2`) is not 0 but no number, as in
                    // the text of a fraction alone.
                    (FormRefusal::DivisionByZero, Some(b'/' | b'.')) => FormRefusal::Malformed,
                    (refusal, _) => refusal,
                })?;
                if constant.is_some() {
                    return Err(FormRefusal::RepeatedConstant {
                        form: text.to_string(),
                    });
                }
                constant = Some(value);
            }
        }
    }
    let mut coefficients: [K; N] = std::array::from_fn(|_| K::default());
    for (c, sum) in coefficients.iter_mut().zip(sums) {
        *c = K::total(sum, least)?;
    }
    Ok((coefficients, constant.unwrap_or_default()))
}

/// The `N` forms in `letters` with fractions as constants, of the kind `C`, separated by commas
/// with spaces allowed around them, as [`write_forms`] writes them: the matrix of their
/// coefficients, any `i64` among them, and the vector of their constants.
pub(crate) fn read_forms<const N: usize, C: Constant + Into<Rational>>(
    text: &str,
    letters: &FormLetters<N>,
) -> Result<(Matrix<i64, N>, Vector<Rational, N>), FormRefusal> {
    let parts: Vec<&str> = text.split(',').map(str::trim).collect();
    if parts.len() != N {
        return Err(FormRefusal::Malformed);
    }
    let mut rows = [[0_i64; N]; N];
    let mut constants = [Rational::default(); N];
    for ((row, c), part) in rows.iter_mut().zip(constants.iter_mut()).zip(parts) {
        let (coefficients, constant) = read_form::<N, i64, C>(part, letters, i64::MIN)?;
        (*row, *c) = (coefficients, constant.into());
    }
    Ok((Matrix::new(rows), Vector::new(constants)))
}

/// The integer written in the decimal digits `digits`, leading zeros allowed, where it lies below
/// 2^[`BASIS_VECTOR_NUMBER_BITS`]; else an overflow, decided from the number of its digits before
/// it is read where they are more than its bits over 3 and one (a number of d digits is at least
/// 10^(d − 1), above 2^(3(d − 1))), so that a text of any length costs time linear in its length.
fn bounded_integer(digits: &str) -> Result<BigInt, FormRefusal> {
    let significant = digits.trim_start_matches('0');
    let many =
        u64::try_from(significant.len()).map_or(true, |d| d > BASIS_VECTOR_NUMBER_BITS / 3 + 1);
    if many {
        return Err(FormRefusal::Overflow);
    }
    let value = BigInt::from_decimal(significant);
    if value.bits() > BASIS_VECTOR_NUMBER_BITS {
        return Err(FormRefusal::Overflow);
    }
    Ok(value)
}

/// The number written `text` alone, with a sign or without, split into the sign and the number:
/// digits, and for a fraction a bar and the digits of its denominator, for a decimal a point and
/// digits.
fn signed_number(text: &str) -> Result<(bool, &str), FormRefusal> {
    let (negative, number) = match text.strip_prefix('-') {
        Some(number) => (true, number),
        None => (false, text),
    };
    if number.is_empty() || number_end(number.as_bytes(), 0)? != number.len() {
        return Err(FormRefusal::Malformed);
    }
    Ok((negative, number))
}

/// The operation of an overflow on the way, which [`FormRefusal::Overflow`] replaces.
const OVERFLOW: &str = "reading of a linear form";

/// The exact fraction as a [`Rational`], where it is one.
fn rational(x: &BigFraction) -> Result<Rational, FormRefusal> {
    x.to_rational(OVERFLOW).map_err(|_| FormRefusal::Overflow)
}

/// A form with fractions as coefficients that a number multiplies, as [`read_multiple`] reads it:
/// the factor, not zero, the coefficients and the constant of the form.
type Multiple<const N: usize, C> = (BigFraction, [BigFraction; N], C);

/// The form written `text` in `letters` with integers or fractions as coefficients and a constant of
/// the kind `C`, alone or in parentheses with a factor, one scheme: before the parentheses a number
/// with its sign or without, a sign alone or nothing (`1/3(2a+b+c)`, `-(a+b)`, the factor −1;
/// `(a+b)`, the factor 1), and after them a divisor `/d` or nothing (`(b+c)/2`).
fn read_multiple<const N: usize, C: Constant>(
    text: &str,
    letters: &FormLetters<N>,
) -> Result<Multiple<N, C>, FormRefusal> {
    let one = BigFraction::of(Rational::ONE);
    let (factor, inner) = match text.split_once('(') {
        None => (one, text),
        Some((before, rest)) => {
            let (inner, after) = rest.rsplit_once(')').ok_or(FormRefusal::Malformed)?;
            let before = match before {
                "" => one.clone(),
                "-" => BigFraction::of(-Rational::ONE),
                number => {
                    let (negative, number) = signed_number(number)?;
                    BigFraction::read(number, negative, i64::MIN)?
                }
            };
            let after = if after.is_empty() {
                one
            } else {
                let divisor = after.strip_prefix('/').ok_or(FormRefusal::Malformed)?;
                one.div(&read_divisor(divisor)?)
                    .ok_or(FormRefusal::DivisionByZero)?
            };
            (before.mul(&after), inner)
        }
    };
    if factor.is_zero() {
        return Err(FormRefusal::ZeroCoefficient {
            form: text.to_string(),
        });
    }
    let (coefficients, constant) = read_form::<N, BigFraction, C>(inner, letters, i64::MIN)?;
    Ok((factor, coefficients, constant))
}

/// The divisor written `text` after a bar: an integer, or a decimal, which the reading of a fraction
/// refuses as one.
fn read_divisor(text: &str) -> Result<BigFraction, FormRefusal> {
    if text.is_empty() || text.contains('/') || number_end(text.as_bytes(), 0)? != text.len() {
        return Err(FormRefusal::Malformed);
    }
    BigFraction::read(text, false, i64::MIN)
}

/// The vector written `text` in `letters` with fractions as coefficients and without a constant,
/// as [`write_vector`] writes it and in the other spellings of print: a form whose coefficients
/// are integers or fractions (`a-b`, `1/2a+b`), or a form in parentheses with a factor
/// ([`read_multiple`]; `1/3(2a+b+c)`, Vol. A1 (2006) p. 283). Each written integer is read as the
/// value it denotes below 2^[`BASIS_VECTOR_NUMBER_BITS`], which every number [`write_vector`]
/// writes is (an overflow beyond), and each coefficient is computed exactly, the product of the
/// factor and the sum of the coefficients of its letter, an overflow where it is no [`Rational`]:
/// the content that [`write_vector`] writes, whose denominator may exceed 2⁶³, is read back.
pub(crate) fn read_vector<const N: usize>(
    text: &str,
    letters: &FormLetters<N>,
) -> Result<Vector<Rational, N>, FormRefusal> {
    let (factor, coefficients, NoConstant) = read_multiple(text, letters)?;
    let mut product = [Rational::ZERO; N];
    for (p, c) in product.iter_mut().zip(&coefficients) {
        *p = rational(&factor.mul(c))?;
    }
    Ok(Vector::new(product))
}

/// The text with each divisor after a letter moved into the coefficient before it, as the reader of
/// a form has it: `x/2` as `1/2x`, `2x/3` as `2/3x`. A decimal as a divisor is refused as one.
fn divisors_before_letters(text: &str) -> Result<String, FormRefusal> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(|c: char| c.is_ascii_alphabetic()) {
        let (before, from_letter) = rest.split_at(at);
        out.push_str(before);
        let (letter, after) = from_letter.split_at(1);
        rest = after;
        if let Some(divisor) = after.strip_prefix('/') {
            let divisor = &divisor[..number_end(divisor.as_bytes(), 0)?];
            if is_decimal(divisor) {
                return Err(FormRefusal::Decimal {
                    number: divisor.to_string(),
                    fraction: true,
                });
            }
            if !out.ends_with(|c: char| c.is_ascii_digit() || c == '.') {
                out.push('1');
            }
            out.push('/');
            out.push_str(divisor);
            rest = &after[divisor.len() + 1..];
        }
        out.push_str(letter);
    }
    Ok(out + rest)
}

/// A side of an inequality written `text` in `letters`, its coefficients and its constant exact: a
/// form as [`write_bound`] writes it, with integers or fractions as coefficients and as constant,
/// alone or in parentheses with a factor or a divisor ([`read_multiple`]). A term may have its
/// divisor after the letter (`x/2`). White space may stand about signs, bars and parentheses, but
/// neither within a number nor between a number and its letter. A refusal quotes the side as given,
/// without its white space.
pub(crate) fn read_bound<const N: usize>(
    text: &str,
    letters: &FormLetters<N>,
) -> Result<([BigFraction; N], BigFraction), FormRefusal> {
    let mut joined = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        let apart = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        if !apart(joined.chars().next_back()) && !apart(word.chars().next()) {
            return Err(FormRefusal::Malformed);
        }
        joined.push_str(word);
    }
    let form = divisors_before_letters(&joined)?;
    let (factor, coefficients, constant) =
        read_multiple::<N, BigFraction>(&form, letters).map_err(|refusal| refusal.of(&joined))?;
    Ok((coefficients.map(|c| factor.mul(&c)), factor.mul(&constant)))
}

/// The fraction that the decimal `number` of an origin shift is written to rounding, negated where
/// `negative`.
fn shift_of_decimal(number: &str, negative: bool) -> Result<Rational, FormRefusal> {
    match written_decimal(decimal(number, negative)?).map_err(|_| FormRefusal::Overflow)? {
        WrittenFraction::Fraction(f) => Ok(f),
        WrittenFraction::RoundedSixth { sixth, decimal } => Err(FormRefusal::RoundedSixth {
            number: given(number, negative),
            sixth,
            decimal,
        }),
        WrittenFraction::Other => Err(FormRefusal::NotWritten {
            number: given(number, negative),
        }),
    }
}

/// The `N` fractions written `text`, separated by commas, as [`Rational`] writes them: each `0`, or
/// digits with a sign or without, and for a fraction a bar and the digits of its denominator; or as
/// decimals, each the fraction it is written to rounding ([`written_decimal`]). A number that is
/// zero is read in every spelling, as the constant of a form is. Each is read as a fraction is
/// read: each part as written below 2¹²⁷, the value reduced; an overflow beyond, or where the value
/// is no [`Rational`].
pub(crate) fn read_fractions<const N: usize>(
    text: &str,
) -> Result<Vector<Rational, N>, FormRefusal> {
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() != N {
        return Err(FormRefusal::Malformed);
    }
    let mut values = [Rational::ZERO; N];
    for (value, part) in values.iter_mut().zip(parts) {
        let (negative, number) = signed_number(part)?;
        let number = plain(number);
        *value = if is_decimal(number) {
            shift_of_decimal(number, negative)?
        } else {
            Rational::read(number, negative, i64::MIN)?
        };
    }
    Ok(Vector::new(values))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A form written by [`write_form`].
    struct WrittenForm<'a, C>(&'a [i64], C, &'a str, TermOrder);

    impl<C: Written> fmt::Display for WrittenForm<'_, C> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write_form(f, self.0, self.1, self.2, self.3)
        }
    }

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    const POINTS: FormLetters<3> = FormLetters::new(POINT_LETTERS, None);
    const INDICES: FormLetters<3> = FormLetters::new("hkl", Some(('i', Some([-1, -1, 0]))));
    const LINE_INDICES: FormLetters<1> = FormLetters::new("hkl", Some(('i', None)));

    #[test]
    fn the_two_orders_write_the_same_terms() {
        let letters = POINT_LETTERS;
        let w = |c: &[i64], k: Rational, o| WrittenForm(c, k, letters, o).to_string();
        assert_eq!(w(&[-1, 1, 0], r(1, 2), TermOrder::Letters), "-x+y+1/2");
        assert_eq!(w(&[-1, 1, 0], r(1, 2), TermOrder::PositiveFirst), "y+1/2-x");
        assert_eq!(w(&[0, 0, 0], r(-1, 4), TermOrder::Letters), "-1/4");
        assert_eq!(w(&[0, 0, 0], r(0, 1), TermOrder::PositiveFirst), "0");
        assert_eq!(w(&[2, 0, -3], r(0, 1), TermOrder::Letters), "2x-3z");
        let i = |c: &[i64], k: i64| WrittenForm(c, k, "hkl", TermOrder::PositiveFirst).to_string();
        assert_eq!(i(&[-2, 0, 0], 1), "1-2h");
        assert_eq!(i(&[-1, 2, 1], -1), "2k+l-h-1");
        assert_eq!(i(&[i64::MIN, 0, 0], 0), "-9223372036854775808h");
    }

    #[test]
    fn terms_read_in_any_order_as_the_same_form() {
        let read = |t: &str| read_form::<3, i64, Rational>(t, &POINTS, i64::MIN).unwrap();
        let expected = ([-1, 1, 0], r(1, 2));
        for t in ["-x+y+1/2", "1/2-x+y", "y+1/2-x", "y-x+1/2"] {
            assert_eq!(read(t), expected, "{t}");
        }
        assert_eq!(read("0"), ([0; 3], Rational::ZERO));
        assert_eq!(read("1-2x"), ([-2, 0, 0], Rational::ONE));
        let index = |t: &str| read_form::<3, i64, i64>(t, &INDICES, -i64::MAX).unwrap();
        assert_eq!(index("2k-h"), ([-1, 2, 0], 0));
        assert_eq!(index("-h+2k"), ([-1, 2, 0], 0));
        assert_eq!(index("1-i"), ([1, 1, 0], 1));
        assert_eq!(index("h+i"), ([0, -1, 0], 0));
    }

    #[test]
    fn equivalent_spellings_read_as_the_same_form() {
        let read = |t: &str| read_form::<3, i64, Rational>(t, &POINTS, i64::MIN).unwrap();
        assert_eq!(read("1x+01/2"), read("x+1/2"));
        assert_eq!(read("x+2/4"), read("x+1/2"));
        assert_eq!(read("-02y+3"), read("-2y+3"));
        let index = |t: &str| read_form::<3, i64, i64>(t, &INDICES, -i64::MAX).unwrap();
        assert_eq!(index("01h"), ([1, 0, 0], 0));
        assert_eq!(index("h+k+i"), ([0; 3], 0));
        assert_eq!(index("1+2k-h"), ([-1, 2, 0], 1));
        let w = |c: &[i64], k: i64| WrittenForm(c, k, "hkl", TermOrder::PositiveFirst).to_string();
        assert_eq!(w(&[-1, 2, 0], 1), "2k+1-h");
        assert_eq!(w(&[1, 0, 0], -1), "h-1");
    }

    #[test]
    fn a_letter_or_a_constant_twice_a_zero_term_and_a_letter_of_another_dimension_are_refused() {
        let refusal = |t: &str| read_form::<3, i64, Rational>(t, &POINTS, i64::MIN).unwrap_err();
        assert!(matches!(
            refusal("x+x"),
            FormRefusal::RepeatedLetter { letter: 'x', .. }
        ));
        assert!(matches!(
            refusal("x-y+2x"),
            FormRefusal::RepeatedLetter { letter: 'x', .. }
        ));
        assert!(matches!(
            refusal("1/2+x+1/2"),
            FormRefusal::RepeatedConstant { .. }
        ));
        for zero in ["0x", "-0y+x", "x+0y", "0x+1/2"] {
            assert!(
                matches!(refusal(zero), FormRefusal::ZeroCoefficient { .. }),
                "{zero}"
            );
        }
        for bad in [
            "", "+x", "x+", "x++y", "xy", "1/2x", "x/2", "1/", "/2", "x 1", "q", "ȳ", "x+0/",
            "x+0.", "x+.0",
        ] {
            assert!(matches!(refusal(bad), FormRefusal::Malformed), "{bad}");
        }
        let plane = FormLetters::<2>::new(POINT_LETTERS, None);
        assert!(matches!(
            read_form::<2, i64, Rational>("x+z", &plane, i64::MIN),
            Err(FormRefusal::Foreign {
                letter: 'z',
                dimension: 2
            })
        ));
        assert!(matches!(
            read_form::<1, i64, i64>("-i", &LINE_INDICES, -i64::MAX),
            Err(FormRefusal::Foreign {
                letter: 'i',
                dimension: 1
            })
        ));
        assert!(matches!(
            read_form::<3, i64, i64>("1/2", &INDICES, -i64::MAX),
            Err(FormRefusal::Malformed)
        ));
    }

    #[test]
    fn a_denominator_of_zero_is_a_division_by_zero_where_a_fraction_is_read() {
        for text in ["1/0", "x+1/0", "-1/00+x", "x+0/0", "x-3/0"] {
            assert!(
                matches!(
                    read_form::<3, i64, Rational>(text, &POINTS, i64::MIN),
                    Err(FormRefusal::DivisionByZero)
                ),
                "{text}"
            );
            assert!(
                matches!(
                    read_form::<3, i64, Translation>(text, &POINTS, i64::MIN),
                    Err(FormRefusal::DivisionByZero)
                ),
                "{text}"
            );
            // An index is an integer, and a basis vector has no constant.
            let index = text.replace('x', "h");
            assert!(
                matches!(
                    read_form::<3, i64, i64>(&index, &INDICES, -i64::MAX),
                    Err(FormRefusal::Malformed)
                ),
                "{index}"
            );
            assert!(
                matches!(
                    read_vector(&text.replace('x', "a"), &BASIS),
                    Err(FormRefusal::Constant { .. })
                ),
                "{text}"
            );
        }
        for text in [
            "1/0a",
            "a+1/0b",
            "1/0(a+b)",
            "-1/0(a+b)",
            "(a+b)/0",
            "(a+b)/00",
        ] {
            assert!(
                matches!(read_vector(text, &BASIS), Err(FormRefusal::DivisionByZero)),
                "{text}"
            );
        }
        for text in ["1/0", "-1/0", "0/0"] {
            assert!(
                matches!(read_fractions::<1>(text), Err(FormRefusal::DivisionByZero)),
                "{text}"
            );
        }
        // A coefficient of a coordinate is an integer, and a denominator that goes on no number.
        for text in ["1/0x", "x+1/0.0", "1/0/2"] {
            assert!(
                matches!(
                    read_form::<3, i64, Rational>(text, &POINTS, i64::MIN),
                    Err(FormRefusal::Malformed)
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn a_constant_of_zero_is_read_in_every_spelling_and_drops_out() {
        let long = format!("x+0.{}", "0".repeat(100));
        for zero in [
            "x+0", "x-0", "0+x", "-0+x", "x+00", "x+0/1", "x-0/3", "x+0.0", "x+0.000", &long,
        ] {
            let x = [1, 0, 0];
            assert_eq!(
                read_form::<3, i64, Rational>(zero, &POINTS, i64::MIN).unwrap(),
                (x, Rational::ZERO),
                "{zero}"
            );
            let (form, constant) =
                read_form::<3, i64, Translation>(zero, &POINTS, i64::MIN).unwrap();
            assert_eq!((form, constant.0), (x, Rational::ZERO), "{zero}");
            // The constant of an index, an integer.
            assert_eq!(
                read_form::<3, i64, i64>(&zero.replace('x', "h"), &INDICES, -i64::MAX).unwrap(),
                (x, 0),
                "{zero}"
            );
            // A basis vector has no constant, zero or not.
            assert!(matches!(
                read_vector(&zero.replace('x', "a"), &BASIS),
                Err(FormRefusal::Constant { .. })
            ));
        }
        for zero in ["0", "-0", "00", "0.0"] {
            assert_eq!(
                read_form::<3, i64, Rational>(zero, &POINTS, i64::MIN).unwrap(),
                ([0; 3], Rational::ZERO),
                "{zero}"
            );
        }
        // It is the constant: a second one is refused.
        assert!(matches!(
            read_form::<3, i64, Rational>("x+0+1/2", &POINTS, i64::MIN),
            Err(FormRefusal::RepeatedConstant { .. })
        ));
    }

    #[test]
    fn a_value_that_does_not_fit_its_type_is_an_overflow() {
        let big = "9223372036854775808";
        let max = i64::MAX;
        let index = |t: &str| read_form::<3, i64, i64>(t, &INDICES, -i64::MAX);
        // An index holds coefficients and constants of magnitude below 2⁶³, each written
        // coefficient as the coefficient of its letter too, where i would cancel it.
        for beyond in [
            big.to_string(),
            format!("-{big}"),
            format!("-{big}h"),
            "99999999999999999999h".to_string(),
            format!("{big}h+{max}i"),
            format!("{max}h+{big}i"),
            format!("{big}k-{big}i"),
            format!("-{max}h+i"),
        ] {
            assert!(
                matches!(index(&beyond), Err(FormRefusal::Overflow)),
                "{beyond}"
            );
        }
        assert_eq!(index(&format!("{max}h+i")).unwrap(), ([max - 1, -1, 0], 0));
        assert_eq!(index(&format!("0{max}h")).unwrap(), ([max, 0, 0], 0));
        // A coordinate holds every i64 as a coefficient, −2⁶³ among them; 2⁶³ does not fit.
        let points = FormLetters::new(POINT_LETTERS, None);
        assert_eq!(
            read_forms::<1, Rational>(&format!("-{big}x"), &points)
                .unwrap()
                .0,
            Matrix::new([[i64::MIN]])
        );
        assert!(matches!(
            read_forms::<1, Rational>(&format!("{big}x"), &points),
            Err(FormRefusal::Overflow)
        ));
        // A fraction is read as a fraction is read: each part below 2¹²⁷ as written, the value
        // reduced and in range.
        assert_eq!(
            read_forms::<1, Rational>("x+18446744073709551614/2", &points)
                .unwrap()
                .1,
            Vector::new([Rational::new(max, 1).unwrap()])
        );
        assert!(matches!(
            read_forms::<1, Rational>(&format!("x+1/{big}"), &points),
            Err(FormRefusal::Overflow)
        ));
    }

    /// A vector written by [`write_vector`].
    struct WrittenVector<const N: usize>(Vector<Rational, N>);

    impl<const N: usize> fmt::Display for WrittenVector<N> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write_vector(f, &self.0, BASIS_LETTERS)
        }
    }

    const BASIS: FormLetters<3> = FormLetters::new(BASIS_LETTERS, None);

    #[test]
    fn a_vector_of_fractions_is_written_with_its_content_and_read_back() {
        let z = Rational::ZERO;
        assert_eq!(WrittenVector(Vector::new([z; 3])).to_string(), "0");
        for (v, written) in [
            ([r(1, 1), r(-1, 1), z], "a-b"),
            ([r(2, 1), r(2, 1), z], "2a+2b"),
            ([r(2, 3), z, z], "2/3a"),
            ([z, r(-1, 2), z], "-1/2b"),
            ([r(-1, 3), r(-2, 3), r(1, 3)], "1/3(-a-2b+c)"),
            ([r(1, 2), r(1, 3), z], "1/6(3a+2b)"),
        ] {
            let v = Vector::new(v);
            assert_eq!(WrittenVector(v).to_string(), written);
            assert_eq!(read_vector(written, &BASIS).unwrap(), v, "{written}");
        }
    }

    #[test]
    fn a_vector_is_read_with_a_fraction_on_each_term_before_it_or_after_it() {
        let expected = Vector::new([r(1, 2), r(1, 2), Rational::ZERO]);
        for text in [
            "1/2(a+b)",
            "(a+b)/2",
            "1/2a+1/2b",
            "1/2b+1/2a",
            "2/4(b+a)",
            "-1/2(-a-b)",
            "-(-a-b)/2",
            "(1/2a+1/2b)",
            "3(a+b)/6",
        ] {
            assert_eq!(read_vector(text, &BASIS).unwrap(), expected, "{text}");
        }
        // Before the parentheses a number, a sign or nothing: the factor 1 and −1.
        let sum = Vector::new([r(1, 1), r(1, 1), Rational::ZERO]);
        assert_eq!(read_vector("(a+b)", &BASIS).unwrap(), sum);
        assert_eq!(read_vector("-(a+b)", &BASIS).unwrap(), -sum);
        let refusal = |t: &str| read_vector(t, &BASIS).unwrap_err();
        for bad in [
            "+(a+b)", "--(a+b)", "1/2(a+b", "1/2a+b)", "(a+b)/", "(a+b)2", "(a+b)/-2", "((a+b))",
            "b/2", "x",
        ] {
            assert!(
                matches!(refusal(bad), FormRefusal::Malformed),
                "{bad}: {:?}",
                refusal(bad)
            );
        }
        assert!(matches!(refusal("a+1"), FormRefusal::Constant { .. }));
        assert!(matches!(
            refusal("0(a+b)"),
            FormRefusal::ZeroCoefficient { .. }
        ));
        assert!(matches!(refusal("d"), FormRefusal::Malformed));
        // A written integer is read as the value it denotes below 2²⁵⁶: a factor beyond 2⁶³ whose
        // products fit.
        let big = "36893488147419103232";
        assert_eq!(
            read_vector(&format!("1/{big}({big}a)"), &BASIS).unwrap(),
            Vector::new([Rational::ONE, Rational::ZERO, Rational::ZERO])
        );
        assert!(matches!(
            refusal(&format!("1/{big}a")),
            FormRefusal::Overflow
        ));
    }

    /// The decimal digits of 2ⁿ, by long multiplication, independently of the crate.
    fn power_of_two(n: u32) -> String {
        let mut digits = vec![1_u8];
        for _ in 0..n {
            let mut carry = 0;
            for d in &mut digits {
                let x = *d * 2 + carry;
                *d = x % 10;
                carry = x / 10;
            }
            if carry > 0 {
                digits.push(carry);
            }
        }
        digits.iter().rev().map(|d| char::from(b'0' + d)).collect()
    }

    /// The decimal digits of `digits` minus one, for a number that does not end in 0.
    fn less_one(digits: &str) -> String {
        let mut bytes = digits.as_bytes().to_vec();
        let last = bytes.len() - 1;
        bytes[last] -= 1;
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn a_written_integer_of_a_basis_vector_lies_below_two_to_the_256() {
        let top = power_of_two(256);
        let below = less_one(&top);
        assert_eq!(below.len(), 78);
        // On both sides of the bound, as a numerator, a denominator and a divisor; the value
        // reads where every part lies below the bound, whatever their size beyond 2⁶³.
        let unit = Vector::new([Rational::ONE, Rational::ZERO, Rational::ZERO]);
        let two_200 = power_of_two(200);
        for text in [
            format!("{two_200}/{two_200}a"),
            format!("{below}/{below}a"),
            format!("{below}/{below}(a)"),
            format!("{below}(a)/{below}"),
            format!("(0000{below}a)/{below}"),
        ] {
            assert_eq!(read_vector(&text, &BASIS).unwrap(), unit, "{text}");
        }
        for text in [
            format!("{top}/{top}a"),
            format!("{top}/{below}(a)"),
            format!("{below}(a)/{top}"),
            format!("1/2({top}a)"),
        ] {
            assert!(
                matches!(read_vector(&text, &BASIS), Err(FormRefusal::Overflow)),
                "{text}"
            );
        }
        assert_eq!(BASIS_VECTOR_NUMBER_BITS, 256);
    }

    #[test]
    fn the_components_of_a_shift_are_fractions_as_they_are_written() {
        assert_eq!(
            read_fractions::<3>("0,-1/4,3").unwrap(),
            Vector::new([Rational::ZERO, r(-1, 4), r(3, 1)])
        );
        assert_eq!(read_fractions::<1>("2/4").unwrap(), Vector::new([r(1, 2)]));
        for bad in ["0,0", "+1", "1/", "x", "", "1 "] {
            assert!(
                matches!(read_fractions::<1>(bad), Err(FormRefusal::Malformed)),
                "{bad}"
            );
        }
        for zero in ["0", "-0", "00", "0/2", "0.0", "-0.000", "0.0000000001"] {
            assert_eq!(read_fractions::<1>(zero).unwrap(), Vector::zero(), "{zero}");
        }
        assert!(matches!(
            read_fractions::<1>("36893488147419103232"),
            Err(FormRefusal::Overflow)
        ));
        // As a fraction is read: each part as written below 2¹²⁷, the value reduced.
        let top = power_of_two(127);
        let below = less_one(&top);
        assert_eq!(
            read_fractions::<1>(&format!("-{below}/{below}")).unwrap(),
            Vector::new([r(-1, 1)])
        );
        for beyond in [
            format!("{top}/{top}"),
            format!("1/{top}"),
            format!("-{top}"),
        ] {
            assert!(
                matches!(read_fractions::<1>(&beyond), Err(FormRefusal::Overflow)),
                "{beyond}"
            );
        }
    }
}

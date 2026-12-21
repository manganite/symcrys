//! Linear forms in letters, as ITA writes coordinates (`-x+y+1/2`), the images of a magnetic
//! moment (`u-v`) and symbolic Miller indices (`2k-h`): one writer and one reader for all of them,
//! whose parameters are the letters, the kind of the constant (an integer or a fraction) and, for
//! the writer, the order of the terms, as print writes each.
//!
//! A form is read as a sum of terms in any order: a letter with an optional integer coefficient
//! before it (`x`, `-2y`), and a constant (`1/2`, `-1`) anywhere among them, or `0` alone. Each
//! letter stands once and the constant once, no term is zero, and the terms after the first begin
//! with their sign; a text the writer writes is read back as the same form. Every number of the
//! text is read as the value it denotes, and a value that does not fit the type of the form is an
//! overflow: each written coefficient as the coefficient of its letter, each coefficient and the
//! constant of the result.

use std::fmt;

use crate::error::Error;
use crate::math::matrix::assert_small;
use crate::math::{Matrix, Rational, Vector};

/// The letters of the parameters of a point, in their order: those of a dimension N are the first N
/// (ITA 2016 § 2.1.3.16 writes x alone on a line).
pub(crate) const POINT_LETTERS: &str = "xyz";

/// The letters of the components of a magnetic moment, in their order, as ITA 2016 Table 3.6.3.2
/// (p. 862) writes the moment `[u,v,w]`: those of a dimension N are the first N.
pub(crate) const MOMENT_LETTERS: &str = "uvw";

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
    /// A term is zero.
    ZeroTerm {
        /// The form as given.
        form: String,
    },
    /// A letter of the forms of another dimension.
    Foreign {
        /// The letter.
        letter: char,
        /// The dimension of the forms.
        dimension: usize,
    },
    /// A written coefficient does not fit as the coefficient of its letter, or a coefficient or
    /// the constant of the form does not fit its type.
    Overflow,
}

impl FormRefusal {
    /// The error of the refusal of `input` in `operation`: [`Error::Overflow`] for a number that
    /// does not fit, otherwise [`Error::Parse`] with what the text should have been and, where the
    /// refusal says more, what is wrong with it.
    pub(crate) fn into_error(
        self,
        operation: &'static str,
        input: &str,
        expected: impl FnOnce() -> String,
    ) -> Error {
        let clause = match self {
            Self::Overflow => return Error::Overflow { operation },
            Self::Malformed => None,
            Self::RepeatedLetter { letter, form } => Some(format!(
                "{letter} stands twice in {form}, where each letter stands once: write it once, \
                 with the sum of its coefficients, or leave it out where the sum is zero"
            )),
            Self::RepeatedConstant { form } => Some(format!(
                "{form} has two constants, where there is one at most: write their sum, or none \
                 where the sum is zero"
            )),
            Self::ZeroTerm { form } => Some(format!(
                "{form} has a term that is zero: leave it out, and write a form that is zero \
                 as 0"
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

/// The kind of the constant of a form: an integer ([`i64`]) or a fraction ([`Rational`]).
pub(crate) trait Constant: Copy + Default {
    /// `-1`, `0` or `1`, the sign.
    fn signum(self) -> i64;

    /// Writes the magnitude.
    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result;

    /// The constant written `text`, decimal digits, and for a fraction `n/d`, negated where
    /// `negative`; an integer below `least` does not fit.
    fn read(text: &str, negative: bool, least: i64) -> Result<Self, FormRefusal>;
}

/// The integer `value` where it lies in `least` to `i64::MAX`, the range of a coefficient or an
/// integer constant of the forms.
fn fit(value: i128, least: i64) -> Result<i64, FormRefusal> {
    i64::try_from(value)
        .ok()
        .filter(|&v| v >= least)
        .ok_or(FormRefusal::Overflow)
}

impl Constant for i64 {
    fn signum(self) -> i64 {
        i64::signum(self)
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.unsigned_abs())
    }

    fn read(text: &str, negative: bool, least: i64) -> Result<Self, FormRefusal> {
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(FormRefusal::Malformed);
        }
        let magnitude = i128::from(magnitude(text)?);
        fit(if negative { -magnitude } else { magnitude }, least)
    }
}

impl Constant for Rational {
    fn signum(self) -> i64 {
        Rational::signum(self)
    }

    fn write_magnitude(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.abs())
    }

    fn read(text: &str, negative: bool, _least: i64) -> Result<Self, FormRefusal> {
        // The text is digits, or digits, a bar and digits, read as a fraction is read: each part
        // as written below 2¹²⁷, the fraction reduced and in the range of a fraction. Only its
        // size or a zero denominator can fail.
        let value: Rational = text.parse().map_err(|e| match e {
            Error::Overflow { .. } => FormRefusal::Overflow,
            _ => FormRefusal::Malformed,
        })?;
        Ok(if negative { -value } else { value })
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
    /// In the order of the letters, the constant last, as ITA writes coordinates (`-x+y+1/2`).
    Letters,
    /// The terms with a positive coefficient first, then those with a negative one, each part in
    /// the order of the letters with the constant last, as ITA writes symbolic Miller indices
    /// (`2k-h`, `1-2h`).
    PositiveFirst,
}

/// A term of a form being written: the coefficient of a letter, or the constant.
#[derive(Clone, Copy)]
enum Term<C> {
    Letter(i64, char),
    Constant(C),
}

impl<C: Constant> Term<C> {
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
pub(crate) fn write_form<C: Constant>(
    f: &mut fmt::Formatter<'_>,
    coefficients: &[i64],
    constant: C,
    letters: &str,
    order: TermOrder,
) -> fmt::Result {
    let terms = || {
        coefficients
            .iter()
            .zip(letters.chars())
            .map(|(&c, letter)| Term::Letter(c, letter))
            .chain([Term::Constant(constant)])
            .filter(|t| t.signum() != 0)
    };
    // In the order of the letters all terms at once; positive first the positive ones, then the
    // negative ones.
    let positive_first = order == TermOrder::PositiveFirst;
    let first = terms().filter(|t| !positive_first || t.signum() > 0);
    let second = terms().filter(|t| positive_first && t.signum() < 0);
    let mut empty = true;
    for term in first.chain(second) {
        if term.signum() < 0 {
            f.write_str("-")?;
        } else if !empty {
            f.write_str("+")?;
        }
        match term {
            Term::Letter(c, letter) if c.unsigned_abs() == 1 => write!(f, "{letter}")?,
            Term::Letter(c, letter) => write!(f, "{}{letter}", c.unsigned_abs())?,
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

/// The form written `text` in the letters `letters`, its coefficients summed exactly, with the
/// constant of the kind `C`; a letter that stands for a form of the others adds that form. The
/// coefficients and an integer constant of the type of the forms lie in `least` to `i64::MAX`
/// (`i64::MIN` for coordinates, −(2⁶³ − 1) for indices): each written coefficient as the
/// coefficient of its letter, and each coefficient and the constant of the result.
pub(crate) fn read_form<const N: usize, C: Constant>(
    text: &str,
    letters: &FormLetters<N>,
    least: i64,
) -> Result<([i64; N], C), FormRefusal> {
    let mut sums = [0_i128; N];
    let mut constant: Option<C> = None;
    if text == "0" {
        return Ok(([0; N], C::default()));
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
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
        }
        let digits = &text[start..pos];
        let zero = || FormRefusal::ZeroTerm {
            form: text.to_string(),
        };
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
                let magnitude = if digits.is_empty() {
                    1
                } else {
                    i128::from(magnitude(digits)?)
                };
                if magnitude == 0 {
                    return Err(zero());
                }
                let coefficient = fit(if negative { -magnitude } else { magnitude }, least)?;
                // Each coefficient fits an i64 and each form of a letter has entries −1, 0 and 1,
                // so that the sums of the few letters are exact in i128.
                for (sum, c) in sums.iter_mut().zip(form) {
                    *sum += i128::from(coefficient) * i128::from(c);
                }
            }
            next => {
                if digits.is_empty() {
                    return Err(FormRefusal::Malformed);
                }
                // A fraction n/d, its denominator digits.
                if next == Some(&b'/') {
                    pos += 1;
                    let denominator = pos;
                    while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                        pos += 1;
                    }
                    if pos == denominator {
                        return Err(FormRefusal::Malformed);
                    }
                }
                let value = C::read(&text[start..pos], negative, least)?;
                if value.signum() == 0 {
                    return Err(zero());
                }
                if constant.is_some() {
                    return Err(FormRefusal::RepeatedConstant {
                        form: text.to_string(),
                    });
                }
                constant = Some(value);
            }
        }
    }
    let mut coefficients = [0; N];
    for (c, sum) in coefficients.iter_mut().zip(sums) {
        *c = fit(sum, least)?;
    }
    Ok((coefficients, constant.unwrap_or_default()))
}

/// The `N` forms in `letters` with fractions as constants, separated by commas with spaces
/// allowed around them, as [`write_forms`] writes them: the matrix of their coefficients, any
/// `i64` among them, and the vector of their constants.
pub(crate) fn read_forms<const N: usize>(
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
        (*row, *c) = read_form::<N, Rational>(part, letters, i64::MIN)?;
    }
    Ok((Matrix::new(rows), Vector::new(constants)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A form written by [`write_form`].
    struct Written<'a, C>(&'a [i64], C, &'a str, TermOrder);

    impl<C: Constant> fmt::Display for Written<'_, C> {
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
        let w = |c: &[i64], k: Rational, o| Written(c, k, letters, o).to_string();
        assert_eq!(w(&[-1, 1, 0], r(1, 2), TermOrder::Letters), "-x+y+1/2");
        assert_eq!(w(&[-1, 1, 0], r(1, 2), TermOrder::PositiveFirst), "y+1/2-x");
        assert_eq!(w(&[0, 0, 0], r(-1, 4), TermOrder::Letters), "-1/4");
        assert_eq!(w(&[0, 0, 0], r(0, 1), TermOrder::PositiveFirst), "0");
        assert_eq!(w(&[2, 0, -3], r(0, 1), TermOrder::Letters), "2x-3z");
        let i = |c: &[i64], k: i64| Written(c, k, "hkl", TermOrder::PositiveFirst).to_string();
        assert_eq!(i(&[-2, 0, 0], 1), "1-2h");
        assert_eq!(i(&[-1, 2, 1], -1), "2k+l-h-1");
        assert_eq!(i(&[i64::MIN, 0, 0], 0), "-9223372036854775808h");
    }

    #[test]
    fn terms_read_in_any_order_as_the_same_form() {
        let read = |t: &str| read_form::<3, Rational>(t, &POINTS, i64::MIN).unwrap();
        let expected = ([-1, 1, 0], r(1, 2));
        for t in ["-x+y+1/2", "1/2-x+y", "y+1/2-x", "y-x+1/2"] {
            assert_eq!(read(t), expected, "{t}");
        }
        assert_eq!(read("0"), ([0; 3], Rational::ZERO));
        assert_eq!(read("1-2x"), ([-2, 0, 0], Rational::ONE));
        let index = |t: &str| read_form::<3, i64>(t, &INDICES, -i64::MAX).unwrap();
        assert_eq!(index("2k-h"), ([-1, 2, 0], 0));
        assert_eq!(index("-h+2k"), ([-1, 2, 0], 0));
        assert_eq!(index("1-i"), ([1, 1, 0], 1));
        assert_eq!(index("h+i"), ([0, -1, 0], 0));
    }

    #[test]
    fn equivalent_spellings_read_as_the_same_form() {
        let read = |t: &str| read_form::<3, Rational>(t, &POINTS, i64::MIN).unwrap();
        assert_eq!(read("1x+01/2"), read("x+1/2"));
        assert_eq!(read("x+2/4"), read("x+1/2"));
        assert_eq!(read("-02y+3"), read("-2y+3"));
        let index = |t: &str| read_form::<3, i64>(t, &INDICES, -i64::MAX).unwrap();
        assert_eq!(index("01h"), ([1, 0, 0], 0));
        assert_eq!(index("h+k+i"), ([0; 3], 0));
        assert_eq!(index("1+2k-h"), ([-1, 2, 0], 1));
        let w = |c: &[i64], k: i64| Written(c, k, "hkl", TermOrder::PositiveFirst).to_string();
        assert_eq!(w(&[-1, 2, 0], 1), "2k+1-h");
        assert_eq!(w(&[1, 0, 0], -1), "h-1");
    }

    #[test]
    fn a_letter_or_a_constant_twice_a_zero_term_and_a_letter_of_another_dimension_are_refused() {
        let refusal = |t: &str| read_form::<3, Rational>(t, &POINTS, i64::MIN).unwrap_err();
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
        for zero in ["x+0", "0x", "-0", "x-0/3", "00"] {
            assert!(
                matches!(refusal(zero), FormRefusal::ZeroTerm { .. }),
                "{zero}"
            );
        }
        for bad in [
            "", "+x", "x+", "x++y", "xy", "1/2x", "x/2", "1/", "/2", "x 1", "q", "ȳ",
        ] {
            assert!(matches!(refusal(bad), FormRefusal::Malformed), "{bad}");
        }
        assert!(matches!(refusal("1/0"), FormRefusal::Malformed));
        let plane = FormLetters::<2>::new(POINT_LETTERS, None);
        assert!(matches!(
            read_form::<2, Rational>("x+z", &plane, i64::MIN),
            Err(FormRefusal::Foreign {
                letter: 'z',
                dimension: 2
            })
        ));
        assert!(matches!(
            read_form::<1, i64>("-i", &LINE_INDICES, -i64::MAX),
            Err(FormRefusal::Foreign {
                letter: 'i',
                dimension: 1
            })
        ));
        assert!(matches!(
            read_form::<3, i64>("1/2", &INDICES, -i64::MAX),
            Err(FormRefusal::Malformed)
        ));
    }

    #[test]
    fn a_value_that_does_not_fit_its_type_is_an_overflow() {
        let big = "9223372036854775808";
        let max = i64::MAX;
        let index = |t: &str| read_form::<3, i64>(t, &INDICES, -i64::MAX);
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
            read_forms::<1>(&format!("-{big}x"), &points).unwrap().0,
            Matrix::new([[i64::MIN]])
        );
        assert!(matches!(
            read_forms::<1>(&format!("{big}x"), &points),
            Err(FormRefusal::Overflow)
        ));
        // A fraction is read as a fraction is read: each part below 2¹²⁷ as written, the value
        // reduced and in range.
        assert_eq!(
            read_forms::<1>("x+18446744073709551614/2", &points)
                .unwrap()
                .1,
            Vector::new([Rational::new(max, 1).unwrap()])
        );
        assert!(matches!(
            read_forms::<1>(&format!("x+1/{big}"), &points),
            Err(FormRefusal::Overflow)
        ));
    }
}

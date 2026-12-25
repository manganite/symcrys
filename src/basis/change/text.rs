//! The text form of a change of coordinates (`docs/process/conventions.md`, "Text form of changes
//! of coordinates"): the new basis vectors in the old ones, then after a semicolon the new origin
//! in the old coordinates, as ITA 2016 eq. (1.5.1.8) (p. 83) writes (P, p): `a-b,a+b,2c;0,0,1/2`.

use std::fmt;
use std::str::FromStr;

use super::CoordinateChange;
use crate::basis::linear_forms::{
    BASIS_LETTERS, FormLetters, FormRefusal, letter_list, read_fractions, read_vector, write_vector,
};
use crate::error::{Error, Result};
use crate::math::matrix::assert_small;
use crate::math::{Matrix, Rational, Vector};
use crate::notation::reading::normalised;

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of a change of coordinates";

impl<const N: usize> fmt::Display for CoordinateChange<N> {
    /// Writes the new basis vectors, the columns of P, as sums of the old ones a, b, c (in the
    /// plane a, b; on the line a), and after a semicolon the components of the shift of origin:
    /// `a-b,a+b,2c;0,0,1/2`.
    ///
    /// The shift is written also where it is zero. A basis vector with fractions is written with
    /// one fraction before it, `2/3a` or `1/3(2a+b+c)`.
    ///
    /// ```
    /// use symcrys::{CoordinateChange, Matrix, Rational, Vector};
    ///
    /// let (o, one, two) = (Rational::ZERO, Rational::ONE, Rational::from(2));
    /// let p = Matrix::new([[one, one, o], [-one, one, o], [o, o, two]]);
    /// let change = CoordinateChange::new(p, Vector::new([o, o, Rational::new(1, 2)?]))?;
    /// assert_eq!(change.to_string(), "a-b,a+b,2c;0,0,1/2");
    /// assert_eq!(CoordinateChange::<2>::identity().to_string(), "a,b;0,0");
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        assert_small::<N>();
        for j in 0..N {
            if j > 0 {
                f.write_str(",")?;
            }
            write_vector(f, &self.linear.column(j), BASIS_LETTERS)?;
        }
        f.write_str(";")?;
        for (i, x) in self.shift.components().iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            write!(f, "{x}")?;
        }
        Ok(())
    }
}

/// A change of the dimension `N` to show in the text of an error: the first basis vector half the
/// sum of the old ones, the others kept, and the origin shifted by 1/2 along the last basis vector.
fn example<const N: usize>() -> CoordinateChange<N> {
    let half = Rational::new(1, 2).expect("1/2 is a fraction");
    let mut linear = Matrix::<Rational, N>::identity();
    for i in 0..N {
        linear[(i, 0)] = half;
    }
    let mut shift = Vector::<Rational, N>::zero();
    shift[N - 1] = half;
    CoordinateChange::new(linear, shift).expect("the example has the determinant 1/2")
}

/// What the text of a change of the dimension `N` is, with an example.
fn expected<const N: usize>() -> String {
    let letters = letter_list::<N>(BASIS_LETTERS);
    format!(
        "a change of coordinates: the new basis vectors, one for each of {letters}, each a sum of \
         terms in them with integers or fractions as coefficients, or a fraction before such a \
         sum in parentheses, separated by commas where there are several, then a semicolon and \
         the origin shift, a fraction for each, such as {}",
        example::<N>()
    )
}

/// The text without parentheses around the whole of it, as ITA writes (P, p) in eq. (1.5.1.8)
/// (p. 83): the text itself where it has none, or where the parenthesis at its start closes
/// before its end.
fn without_outer_parentheses(text: &str) -> &str {
    let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) else {
        return text;
    };
    let mut depth = 0_usize;
    for c in inner.chars() {
        match c {
            '(' => depth += 1,
            ')' => match depth.checked_sub(1) {
                Some(d) => depth = d,
                None => return text,
            },
            _ => {}
        }
    }
    if depth == 0 { inner } else { text }
}

impl<const N: usize> FromStr for CoordinateChange<N> {
    type Err = Error;

    /// Reads a change as [`Display`](fmt::Display) writes it, `a-b,a+b,2c;0,0,1/2`, and in the
    /// spellings of print.
    ///
    /// These spellings are read as well, and change no value:
    ///
    /// - the whole in parentheses, `(a-b,a+b,2c;0,0,1/2)`, and a text without the shift, which is
    ///   then zero, `a-b,a+b,2c`;
    /// - a fraction on each term, `1/2a+b`, and a factor before parentheses or a divisor after
    ///   them, `1/3(2a+b+c)`, `-(a+b)`, `(b+c)/2`;
    /// - an overbar over a letter for a minus sign (`b,a,c̄`), a typographic minus sign, and the
    ///   terms of a basis vector in any order;
    /// - white space, but not between two digits, between a digit and a letter, beside a decimal
    ///   point or before an overbar;
    /// - a decimal in the shift, `a,b,c;0,0,0.25`, by the rule of [`read`](Self::read), but decided
    ///   on the digits written: `0.330` is 33/100, while the number 0.33 is refused there. A basis
    ///   vector has no decimals.
    ///
    /// The full rules: `docs/process/conventions.md`, "Text form of changes of coordinates".
    ///
    /// ```
    /// use symcrys::CoordinateChange;
    ///
    /// let change: CoordinateChange<3> = "(a − b, a + b, 2c; 0, 0, 1/2)".parse()?;
    /// assert_eq!(change.to_string(), "a-b,a+b,2c;0,0,1/2");
    /// let hexagonal: CoordinateChange<3> = "(b+c)/2,1/2a+b,c".parse()?;
    /// assert_eq!(hexagonal.to_string(), "1/2(b+c),1/2(a+2b),c;0,0,0");
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, with what is wrong: a letter that stands twice in a
    /// basis vector, a coefficient zero, a constant term or a decimal in a basis vector, a letter
    /// or a number of components of another dimension, a decimal of the shift that is no fraction
    /// written to rounding or a third or a sixth rounded to two or three places.
    /// [`Error::Singular`] for basis vectors that are linearly dependent; [`Error::DivisionByZero`]
    /// for a denominator or a divisor of 0; [`Error::Overflow`] for a number that does not fit.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CoordinateChange::from_str", || read(text))
    }
}

/// The change of the text, for [`CoordinateChange::from_str`].
fn read<const N: usize>(text: &str) -> Result<CoordinateChange<N>> {
    assert_small::<N>();
    let unread = |refusal: FormRefusal| refusal.into_error(OPERATION, text, expected::<N>);
    let normal = normalised(text, &[BASIS_LETTERS]).ok_or(FormRefusal::Malformed);
    let normal = normal.map_err(unread)?;
    let whole = without_outer_parentheses(&normal);
    let (basis, shift) = match whole.split_once(';') {
        Some((basis, shift)) => (basis, Some(shift)),
        None => (whole, None),
    };
    let vectors: Vec<&str> = basis.split(',').collect();
    if vectors.len() != N {
        return Err(unread(FormRefusal::Malformed));
    }
    let letters = FormLetters::<N>::new(BASIS_LETTERS, None);
    let mut linear = Matrix::<Rational, N>::zero();
    for (j, vector) in vectors.into_iter().enumerate() {
        let column = read_vector(vector, &letters).map_err(unread)?;
        for i in 0..N {
            linear[(i, j)] = column[i];
        }
    }
    let shift = match shift {
        Some(shift) => read_fractions::<N>(shift).map_err(unread)?,
        None => Vector::zero(),
    };
    CoordinateChange::new(linear, shift)
}

#[cfg(test)]
mod tests;

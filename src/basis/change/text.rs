//! The text form of a change of coordinates (`docs/conventions.md`, "Text form of changes of
//! coordinates"): the new basis vectors in the old ones, then after a semicolon the new origin in
//! the old coordinates, as ITA 2016 eq. (1.5.1.8) (p. 83) writes (P, p): `a-b,a+b,2c;0,0,1/2`.

use std::fmt;
use std::str::FromStr;

use super::CoordinateChange;
use crate::basis::linear_forms::{
    BASIS_LETTERS, FormLetters, FormRefusal, read_fractions, read_vector, write_vector,
};
use crate::error::{Error, Result};
use crate::math::matrix::assert_small;
use crate::math::{Matrix, Rational, Vector};
use crate::notation::reading::normalised;

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of a change of coordinates";

impl<const N: usize> fmt::Display for CoordinateChange<N> {
    /// As ITA 2016 eq. (1.5.1.8) (p. 83) writes (P, p): the new basis vectors, the columns of P,
    /// as sums of the old ones a, b, c (in the plane a, b; on the line a), separated by commas,
    /// then a semicolon and the components of the origin shift p, always written, without spaces:
    /// `a-b,a+b,2c;0,0,1/2`. A basis vector with integer coefficients is written as it is
    /// (`2a+2b`); otherwise as Vol. A1 (2006) writes it (p. 283), with one fraction before it, the
    /// greatest common divisor of the numerators over the least common multiple of the
    /// denominators, and the sum of integer multiples in parentheses where it has more than one
    /// term: `1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0`, `2/3a`. Every change is written
    /// exactly.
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
    let letters = BASIS_LETTERS[..N]
        .chars()
        .map(String::from)
        .collect::<Vec<_>>()
        .join(", ");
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

    /// Reads a change as [`Display`](fmt::Display) writes it, and tolerantly, as a pure
    /// normalisation of the spelling (`docs/conventions.md`, "Text form of changes of
    /// coordinates"): the text in parentheses, as ITA 2016 p. 83 prints (P, p)
    /// (`(a-b,a+b,2c;0,0,1/2)`); without the semicolon and the shift for the shift 0, as an
    /// empty column of the shift means in Vol. A1 (2006, p. 47); a fraction on each term of a
    /// basis vector (`1/2a+b`); a basis vector in parentheses with a factor, before them a number,
    /// a sign or nothing and after them a divisor or nothing (`1/3(2a+b+c)`, `-(a+b)`, `(b+c)/2`);
    /// white space anywhere but between a digit and a digit or a letter and before an overbar; a
    /// minus sign `−` or a hyphen `‐`, `‑` for `-`; an overbar over a letter for a minus sign
    /// before its term, as print writes it (`b,a,c̄`): a combining overline or macron or a spacing
    /// macron right after the letter, or `ā`; and the terms of a basis vector in any order. The
    /// basis vectors are the first N of a, b, c. A component of the shift is also read from a
    /// decimal: the fraction it is written to rounding (`a,b,c;0,0.25,0.3333333333`;
    /// `docs/conventions.md`, "Fractions written to rounding"), by the bounds of
    /// [`read`](Self::read), but decided on the digits and the places written, where a number in
    /// floating point has its binary value only (`0.330` is 33/100 here and refused there). The
    /// numbers of a basis vector are integers and fractions only: an entry of P is read from
    /// floating point within a tolerance, which a text does not give.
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
    /// [`Error::Parse`] for any other text, with what is wrong where a letter stands twice in a
    /// basis vector, a coefficient is zero, a basis vector has a constant term or a decimal, a
    /// letter is a basis vector of another dimension, or a decimal of the shift is no fraction
    /// written to rounding, a third or a sixth rounded to two or three places among them, which may
    /// be that or the decimal. [`Error::Singular`] where the basis vectors read are linearly
    /// dependent, det P = 0. Every number is read as the value it denotes: an integer written in
    /// a basis vector below 2²⁵⁶, above every number that [`Display`](fmt::Display) writes, which
    /// is below 2¹⁸⁹, and a component of the shift as [`Rational`] reads a fraction, each part as
    /// written below 2¹²⁷, or a zero of any length; [`Error::Overflow`] beyond these bounds, which bound the cost of
    /// reading, and where a value does not fit a [`Rational`]: a coefficient of a basis vector, a
    /// component of the shift, or an entry of Q = P⁻¹; [`Error::DivisionByZero`] for a denominator
    /// or a divisor of 0 (`1/0a`, `(a+b)/0`, `a;1/0`). Of several faults the first is reported: the
    /// basis vectors from left to right, each with its factor and its divisor before its sum, then
    /// the shift.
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

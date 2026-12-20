//! Coordinate triplets and doublets of ITA: the points M·(x, y, z) + c of a position or of the
//! location of a symmetry element, written `x,-x,z`, `-x+y,-x,0`, `x+1/2,-x` or `1/4,1/4`.

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};
use crate::math::{Matrix, Rational, Vector};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of coordinates";

/// The coordinates of ITA in `N` dimensions, such as `x,-x,z`, `-x+y,-x,0` or, in the plane,
/// `x+1/2,-x` and `1/4,1/4`: each coordinate a linear form in the parameters x, y (and z) with
/// integer coefficients plus a rational constant term; the point M·(x, y, z) + c, where the rows
/// of M are the coefficients and c the constant terms. Without constant terms they are the
/// positions of a point group; with them they are the positions and the locations of the symmetry
/// elements of a group with translations. A coordinate with a coefficient `i64::MIN` is written but
/// not read back.
///
/// `N` is 1, 2 or 3, the parameters the first N of x, y and z. The fields are public, so that
/// coordinates of another dimension can be built,
/// but reading, writing and [`from_linear`](Self::from_linear) refuse them at compile time:
///
/// ```compile_fail,E0080
/// use symcrys::Coordinates;
///
/// let four: Coordinates<4> = "x,y,z,0".parse().unwrap();
/// ```
///
/// ```compile_fail,E0080
/// use symcrys::{Coordinates, Matrix};
///
/// let four = Coordinates::<4>::from_linear(Matrix::identity());
/// ```
///
/// ```compile_fail,E0080
/// use symcrys::{Coordinates, Matrix, Rational, Vector};
///
/// let four = Coordinates::<4> {
///     linear: Matrix::identity(),
///     constant: Vector::new([Rational::ZERO; 4]),
/// };
/// let text = four.to_string();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Coordinates<const N: usize> {
    /// The coefficients of the parameters, one row per coordinate.
    pub linear: Matrix<i64, N>,
    /// The constant terms.
    pub constant: Vector<Rational, N>,
}

/// The letters of the parameters of a point, in their order: those of a dimension N are the first N
/// (ITA 2016 § 2.1.3.16 writes x alone on a line).
pub(crate) const POINT_LETTERS: &str = "xyz";

/// The letters of the components of a magnetic moment, in their order, as ITA 2016 Table 3.6.3.2
/// (p. 862) writes the moment `[u,v,w]`: those of a dimension N are the first N.
pub(crate) const MOMENT_LETTERS: &str = "uvw";

/// Refuses, at compile time, a dimension without letters for its parameters: 0, or more than
/// there are letters.
const fn assert_letters<const N: usize>() {
    const {
        assert!(
            N > 0 && N <= POINT_LETTERS.len(),
            "coordinates are written in one, two and three dimensions"
        );
    };
}

/// The letter of the parameter of column `j`.
fn letter(j: usize) -> char {
    char::from(POINT_LETTERS.as_bytes()[j])
}

/// The linear forms M·(p₁, …, pₙ) + c as ITA writes coordinates, the parameters named by the first
/// N of `letters`: the terms of each form in the order of the letters, a coefficient other than
/// ±1 before its letter, then the constant term, `0` for a form without terms; the forms separated
/// by commas.
pub(crate) fn write_forms<const N: usize>(
    f: &mut fmt::Formatter<'_>,
    linear: &Matrix<i64, N>,
    constant: &Vector<Rational, N>,
    letters: &str,
) -> fmt::Result {
    for (i, (row, constant)) in linear.rows().iter().zip(constant.components()).enumerate() {
        if i > 0 {
            f.write_str(",")?;
        }
        let mut empty = true;
        for (c, letter) in row.iter().zip(letters.chars()) {
            match *c {
                0 => continue,
                1 if empty => write!(f, "{letter}")?,
                1 => write!(f, "+{letter}")?,
                -1 => write!(f, "-{letter}")?,
                c if c > 0 && !empty => write!(f, "+{c}{letter}")?,
                c => write!(f, "{c}{letter}")?,
            }
            empty = false;
        }
        if !constant.is_zero() {
            if constant.signum() > 0 && !empty {
                f.write_str("+")?;
            }
            write!(f, "{constant}")?;
            empty = false;
        }
        if empty {
            f.write_str("0")?;
        }
    }
    Ok(())
}

/// The `N` linear forms that [`write_forms`] writes with `letters`, read back: forms separated by
/// commas, spaces allowed around the commas. `error` is the error of any other text.
pub(crate) fn read_forms<const N: usize>(
    text: &str,
    letters: &str,
    error: &impl Fn() -> Error,
) -> Result<(Matrix<i64, N>, Vector<Rational, N>)> {
    let parts: Vec<&str> = text.split(',').map(str::trim).collect();
    if parts.len() != N {
        return Err(error());
    }
    let mut rows = [[0_i64; N]; N];
    let mut constant = [Rational::default(); N];
    for ((row, c), part) in rows.iter_mut().zip(constant.iter_mut()).zip(parts) {
        (*row, *c) = read_coordinate(part, letters, error)?;
    }
    Ok((Matrix::new(rows), Vector::new(constant)))
}

impl<const N: usize> Coordinates<N> {
    /// The coordinates M·(x, y, z) without constant terms.
    pub fn from_linear(linear: Matrix<i64, N>) -> Self {
        assert_letters::<N>();
        Self {
            linear,
            constant: Vector::new([Rational::default(); N]),
        }
    }
}

impl<const N: usize> fmt::Display for Coordinates<N> {
    /// As ITA writes them: the terms of each coordinate in the order x, y, z, a coefficient other
    /// than ±1 before its letter, then the constant term, `0` for a coordinate without terms:
    /// `-x+y,-x,z`, `x,2x,0`, `x+1/2,-x`, `1/4,y`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        assert_letters::<N>();
        write_forms(f, &self.linear, &self.constant, POINT_LETTERS)
    }
}

/// One coordinate read, its parameters named by the first N of `letters`: the coefficients of the
/// parameters and the constant term.
fn read_coordinate<const N: usize>(
    part: &str,
    letters: &str,
    error: &impl Fn() -> Error,
) -> Result<([i64; N], Rational)> {
    let mut row = [0_i64; N];
    let mut constant: Option<Rational> = None;
    if part == "0" {
        return Ok((row, Rational::default()));
    }
    if part.is_empty() {
        return Err(error());
    }
    let mut rest = part;
    let mut first = true;
    while !rest.is_empty() {
        let (sign, after) = match rest.as_bytes()[0] {
            b'-' => (-1, &rest[1..]),
            b'+' if !first => (1, &rest[1..]),
            _ if first => (1, rest),
            _ => return Err(error()),
        };
        first = false;
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let next = after[digits..].chars().next();
        if next == Some('/') || next.is_none() || matches!(next, Some('+' | '-')) {
            // A constant term, an integer or a fraction n/d, ends the coordinate, as `Display`
            // writes it: whatever follows it is refused.
            let text = after;
            let (numerator, denominator) = text.split_once('/').unwrap_or((text, "1"));
            let decimal = |d: &str| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit());
            if !decimal(numerator) || !decimal(denominator) {
                return Err(error());
            }
            let value: Rational = text.parse().map_err(|_| error())?;
            if value.is_zero() {
                return Err(error());
            }
            constant = Some(if sign < 0 { -value } else { value });
            rest = "";
            continue;
        }
        let coefficient: i64 = if digits == 0 {
            1
        } else {
            after[..digits].parse().map_err(|_| error())?
        };
        let letter = next.ok_or_else(error)?;
        let column = letters
            .chars()
            .take(N)
            .position(|l| l == letter)
            .ok_or_else(error)?;
        if coefficient == 0 || row[column] != 0 {
            return Err(error());
        }
        row[column] = sign * coefficient;
        rest = &after[digits + letter.len_utf8()..];
    }
    Ok((row, constant.unwrap_or_default()))
}

impl<const N: usize> FromStr for Coordinates<N> {
    type Err = Error;

    /// Reads coordinates as [`Display`](fmt::Display) writes them, spaces allowed around the
    /// commas: `N` coordinates separated by commas, each a sum of terms such as `x`, `-2y` and at
    /// most one constant term such as `1/2` or `-1/4`, last, or `0`. The parameters are the first
    /// N of x, y and z.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Coordinates::from_str", || {
            assert_letters::<N>();
            let error = || Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: format!(
                    "one coordinate for each of the parameters {}, each a sum of terms in them \
                     and a constant, separated by commas where there are several, such as {}",
                    (0..N)
                        .map(letter)
                        .map(String::from)
                        .collect::<Vec<_>>()
                        .join(", "),
                    (0..N)
                        .map(|j| if j == 0 {
                            "-x+1/2".to_string()
                        } else {
                            letter(j).to_string()
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                )
                .into(),
            };
            let (linear, constant) = read_forms(text, POINT_LETTERS, &error)?;
            Ok(Self { linear, constant })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinates_with_constant_terms_read_back() {
        for t in [
            "x,-x,z",
            "x+1/2,-x,1/4",
            "-x+y,-x,0",
            "1/4,1/4,z-1/2",
            "-1/4,0,2x+1",
        ] {
            let read: Coordinates<3> = t.parse().unwrap();
            assert_eq!(read.to_string(), t);
        }
        for t in [
            "x+1/2,-x",
            "1/4,y",
            "1/4,1/4",
            "2x,x",
            "0,0",
            "-x+1/2,y+1/2",
        ] {
            let read: Coordinates<2> = t.parse().unwrap();
            assert_eq!(read.to_string(), t);
        }
        let read: Coordinates<2> = "x+1/2,-x".parse().unwrap();
        assert_eq!(read.linear, Matrix::new([[1, 0], [-1, 0]]));
        assert_eq!(
            read.constant,
            Vector::new([Rational::new(1, 2).unwrap(), Rational::default()])
        );
    }

    #[test]
    fn other_texts_are_refused() {
        for bad in [
            "x,z",
            "x,y,z",
            "x",
            "x+1/2+1/2,y",
            "1/0,y",
            "x+0,y",
            "x+1/,y",
            "x+/2,y",
            "1/2x,y",
            "x+-1/2,y",
            "x,y+1/-2",
            "+1/2,y",
            "1-x,y",
            "1+x,y",
            "1/2-x,y",
            "1/2+x,y",
            "-1/4+y,x",
            "1/2 x,y",
        ] {
            assert!(bad.parse::<Coordinates<2>>().is_err(), "{bad}");
        }
    }

    #[test]
    fn a_coordinate_on_a_line_is_in_x_alone() {
        for t in ["x", "-x+1/2", "2x-1/4", "0", "1/2"] {
            let read: Coordinates<1> = t.parse().unwrap();
            assert_eq!(read.to_string(), t);
        }
        let read: Coordinates<1> = "-x+1/2".parse().unwrap();
        assert_eq!(read.linear, Matrix::new([[-1]]));
        assert_eq!(read.constant, Vector::new([Rational::new(1, 2).unwrap()]));
        for bad in ["y", "z", "x,y", "x+y", "", "x,"] {
            assert!(bad.parse::<Coordinates<1>>().is_err(), "{bad}");
        }
        assert_eq!(
            Coordinates::<1>::from_linear(Matrix::new([[-1]])).to_string(),
            "-x"
        );
    }

    #[test]
    fn from_linear_has_no_constant_terms() {
        let t = Coordinates::<3>::from_linear(Matrix::new([[1, 0, 0], [-1, 0, 0], [0, 0, 1]]));
        assert_eq!(t.to_string(), "x,-x,z");
    }
}

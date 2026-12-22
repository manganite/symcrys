//! Coordinate triplets and doublets of ITA: the points M·(x, y, z) + c of a position or of the
//! location of a symmetry element, written `x,-x,z`, `-x+y,-x,0`, `x+1/2,-x` or `1/4,1/4`.

use std::fmt;
use std::str::FromStr;

use super::linear_forms::{FormLetters, POINT_LETTERS, read_forms, write_forms};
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
/// elements of a group with translations.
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

impl<const N: usize> FromStr for Coordinates<N> {
    type Err = Error;

    /// Reads coordinates as [`Display`](fmt::Display) writes them, spaces allowed around the
    /// commas: `N` coordinates separated by commas, each `0` or a sum of terms in any order, a
    /// parameter with an integer coefficient (`x`, `-2y`) and at most one constant (`1/2`, `-1/4`),
    /// each parameter once and no coefficient zero, the terms after the first with their sign:
    /// `-x+1/2` and `1/2-x` alike. The parameters are the first N of x, y and z.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, with what is wrong where a parameter or the constant
    /// stands twice, a coefficient is zero, a number is a decimal (`x+0.5`) or a letter is a
    /// parameter of another dimension. Every number is read as the value it denotes, a constant
    /// that is zero in every spelling (`x+0`, `x+0.000`), which drops out, and a fraction as
    /// [`Rational`] reads it (each part as written below 2¹²⁷, the value reduced:
    /// `x+18446744073709551614/2` is x + 2⁶³ − 1);
    /// [`Error::Overflow`] where a value does not fit: a written coefficient or a coefficient
    /// outside the range of `i64`, or a constant outside that of a [`Rational`];
    /// [`Error::DivisionByZero`] for a denominator of 0 (`x+1/0`). The first fault from left to
    /// right is reported.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Coordinates::from_str", || {
            assert_letters::<N>();
            let expected = || {
                format!(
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
            };
            let letters = FormLetters::new(POINT_LETTERS, None);
            let (linear, constant) = read_forms::<N, Rational>(text, &letters)
                .map_err(|refusal| refusal.into_error(OPERATION, text, expected))?;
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
            "x+1/,y",
            "x+/2,y",
            "1/2x,y",
            "x+-1/2,y",
            "x,y+1/-2",
            "+1/2,y",
            "x+x,y",
            "y-x+2y,x",
            "1/2+x+1/4,y",
            "0x,y",
            "1/2 x,y",
        ] {
            assert!(bad.parse::<Coordinates<2>>().is_err(), "{bad}");
        }
    }

    #[test]
    fn a_denominator_of_zero_is_a_division_by_zero() {
        for text in ["1/0,y", "x,y-1/00", "x+1/0,q", "1/0x,y"] {
            assert_eq!(
                text.parse::<Coordinates<2>>(),
                Err(Error::DivisionByZero {
                    operation: "Coordinates::from_str"
                }),
                "{text}"
            );
        }
        for text in ["1/0", "q,1/0"] {
            assert!(
                matches!(text.parse::<Coordinates<2>>(), Err(Error::Parse { .. })),
                "{text}"
            );
        }
    }

    #[test]
    fn the_terms_of_a_coordinate_read_in_any_order() {
        for (t, written) in [
            ("1-x,y", "-x+1,y"),
            ("1+x,y", "x+1,y"),
            ("1/2-x,y", "-x+1/2,y"),
            ("1/2+x,y", "x+1/2,y"),
            ("-1/4+y,x", "y-1/4,x"),
            ("y-x,1/2", "-x+y,1/2"),
            ("1/3+y-x , -x", "-x+y+1/3,-x"),
            ("x+0,y-0.000", "x,y"),
            ("0+x,-0/2", "x,0"),
        ] {
            let read: Coordinates<2> = t.parse().unwrap();
            assert_eq!(read.to_string(), written, "{t}");
            assert_eq!(written.parse(), Ok(read), "{t}");
        }
    }

    #[test]
    fn a_refusal_says_what_is_wrong() {
        let refusal = |t: &str| t.parse::<Coordinates<2>>().unwrap_err().to_string();
        let twice = refusal("x+x,y");
        assert!(
            twice.ends_with(
                "; x stands twice in x+x, where each letter stands once: write it once, with \
                 the sum of its coefficients, or leave it out where the sum is zero"
            ),
            "{twice}"
        );
        // A decimal is named as one, a coefficient also as no integer.
        for (text, number) in [("x+0.5,y", "0.5"), ("x-0.333,y", "-0.333")] {
            let decimal = refusal(text);
            assert!(
                decimal.ends_with(&format!(
                    "; {number} is a decimal, where a number is an integer or a fraction: write it \
                     as a fraction, such as 1/2 for 0.5"
                )),
                "{decimal}"
            );
        }
        assert!(refusal("0.5x,y").ends_with("; 0.5 is a decimal, where a number is an integer"));
        assert!(refusal("x+1/2-1/4,y").ends_with(
            "; x+1/2-1/4 has two constants, where there is one at most: write their sum, or \
             none where the sum is zero"
        ));
        assert!(refusal("x,y+0x").ends_with(
            "; y+0x has a coefficient that is zero: leave out its term, and write a form that is \
             zero as 0"
        ));
        assert!(refusal("x,z").ends_with("; z is no letter of dimension 2"));
        // Every coefficient that the type holds is read back, i64::MIN among them; beyond it, a
        // coefficient is an overflow.
        let least = Coordinates::<2> {
            linear: Matrix::new([[i64::MIN, 0], [0, 1]]),
            constant: Vector::new([Rational::new(-1, i64::MAX).unwrap(), Rational::default()]),
        };
        assert_eq!(least.to_string().parse(), Ok(least));
        // A fraction is read as a fraction is read: each part as written below 2¹²⁷, the value
        // reduced, here 2⁶³ − 1.
        let max: Coordinates<1> = "x+18446744073709551614/2".parse().unwrap();
        assert_eq!(
            max.constant,
            Vector::new([Rational::new(i64::MAX, 1).unwrap()])
        );
        assert!(matches!(
            "9223372036854775808x,y".parse::<Coordinates<2>>(),
            Err(Error::Overflow {
                operation: "Coordinates::from_str"
            })
        ));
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

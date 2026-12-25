//! Coordinate triplets and doublets of ITA: the points M·(x, y, z) + c of a position or of the
//! location of a symmetry element, written `x,-x,z`, `-x+y,-x,0`, `x+1/2,-x` or `1/4,1/4`.

use std::fmt;
use std::str::FromStr;

use super::linear_forms::{FormLetters, POINT_LETTERS, letter_list, read_forms, write_forms};
use crate::error::{Error, Result};
use crate::math::matrix::assert_small;
use crate::math::{Matrix, Rational, Real, Vector};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of coordinates";

/// As [`OPERATION`], of the point for given values.
const SUBSTITUTION: &str = "point of coordinates";

/// The coordinates of points in the parameters x, y, z, such as `x,-x,z` or `x+1/2,-x`: of the
/// points of a Wyckoff position or of a symmetry element.
///
/// Each coordinate is a sum of the parameters with integer coefficients and of a constant, a
/// fraction: the point M·(x, y, z) + c, with the coefficients of a coordinate in its row of M and
/// the constants in c. In the plane the parameters are x and y, on a line x.
///
/// `N` is 1, 2 or 3. The fields are public, so that coordinates of another dimension can be built,
/// but reading, writing, [`from_linear`](Self::from_linear) and [`substitute`](Self::substitute)
/// refuse them at compile time:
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
    /// The coefficients of the parameters, a row for each coordinate.
    pub linear: Matrix<i64, N>,
    /// The constant of each coordinate.
    pub constant: Vector<Rational, N>,
}

/// The letter of the parameter of column `j`.
fn letter(j: usize) -> char {
    char::from(POINT_LETTERS.as_bytes()[j])
}

impl<const N: usize> Coordinates<N> {
    /// The coordinates M·(x, y, z), with every constant zero.
    pub fn from_linear(linear: Matrix<i64, N>) -> Self {
        assert_small::<N>();
        Self {
            linear,
            constant: Vector::new([Rational::default(); N]),
        }
    }

    /// The point for given values of the parameters, M·(x, y, z) + c: 1/4,3/4 of `x,x+1/2` for
    /// x = 1/4. It is exact for fractions, in floating point for `f64`.
    ///
    /// The value of a parameter that does not occur plays no role, but is a number as the others.
    /// With some values, such as x = 0, the point can lie on a more special position than the
    /// coordinates say; this is not checked. The point is not reduced modulo the lattice.
    ///
    /// ```
    /// use symcrys::{Rational, Vector};
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// // The position 4c of p4gm, x,x+1/2.
    /// let c = PlaneGroup::P4gm.standard_setting().wyckoff_positions()[1].coordinates()[0];
    /// let quarter = Rational::new(1, 4)?;
    /// let point = c.substitute(Vector::new([quarter, Rational::ZERO]))?;
    /// assert_eq!(point, Vector::new([quarter, Rational::new(3, 4)?]));
    /// assert_eq!(c.substitute(Vector::new([0.125, 0.0]))?, Vector::new([0.125, 0.625]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an exact coordinate of the point does not fit, or for a
    /// coefficient `i64::MIN` of a parameter. For values in floating point, [`Error::NotFinite`]
    /// for a value that is not finite; [`Error::OutOfRange`] where a coordinate exceeds the range
    /// of `f64`, or is not zero and would round to zero.
    pub fn substitute<T: Real>(&self, values: Vector<T, N>) -> Result<Vector<T, N>> {
        crate::error::named("Coordinates::substitute", || {
            assert_small::<N>();
            T::affine_image(
                &self.linear.to_rational()?,
                values,
                &self.constant,
                SUBSTITUTION,
            )
        })
    }
}

impl<const N: usize> fmt::Display for Coordinates<N> {
    /// Writes the coordinates separated by commas: `x,2x,0`, `1/4,y`.
    ///
    /// The terms of a coordinate stand in the order x, y, z with the constant last, `-x+y+1/2`; a
    /// coordinate without terms is `0`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        assert_small::<N>();
        write_forms(f, &self.linear, &self.constant, POINT_LETTERS)
    }
}

impl<const N: usize> FromStr for Coordinates<N> {
    type Err = Error;

    /// Reads coordinates as [`Display`](fmt::Display) writes them, `-x+y,-x,z+1/3`, with the terms
    /// of a coordinate in any order (`1/2-x`) and with white space around the commas.
    ///
    /// A constant that is zero may be written, `x+0`. Other constants are integers and fractions,
    /// not decimals.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, with what is wrong where a parameter or the constant
    /// stands twice, a coefficient is zero, a number is a decimal (`x+0.5`) or a letter is a
    /// parameter of another dimension; [`Error::DivisionByZero`] for a denominator of 0;
    /// [`Error::Overflow`] for a number that does not fit.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Coordinates::from_str", || {
            assert_small::<N>();
            let expected = || {
                format!(
                    "one coordinate for each of the parameters {}, each a sum of terms in them \
                     and a constant, separated by commas where there are several, such as {}",
                    letter_list::<N>(POINT_LETTERS),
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
    fn a_point_is_exact_for_fractions_and_refused_where_it_does_not_fit() {
        let r = |n: i64, d: i64| Rational::new(n, d).unwrap();
        let c: Coordinates<3> = "-x+2y+1/2,x,1/3".parse().unwrap();
        // −1/4 + 2/3 + 1/2 = 11/12; z does not occur.
        assert_eq!(
            c.substitute(Vector::new([r(1, 4), r(1, 3), r(7, 1)])),
            Ok(Vector::new([r(11, 12), r(1, 4), r(1, 3)]))
        );
        assert_eq!(
            c.substitute(Vector::new([0.25, 0.5, 7.0])),
            Ok(Vector::new([1.25, 0.25, 1.0 / 3.0]))
        );
        let operation = "Coordinates::substitute";
        for values in [[f64::NAN, 0.0, 0.0], [0.0, 0.0, f64::INFINITY]] {
            assert_eq!(
                c.substitute(Vector::new(values)),
                Err(Error::NotFinite { operation })
            );
        }
        assert_eq!(
            c.substitute(Vector::new([0.0, f64::MAX, 0.0])),
            Err(Error::OutOfRange { operation })
        );
        assert!(matches!(
            c.substitute(Vector::new([
                Rational::ZERO,
                r(i64::MAX, 1),
                Rational::ZERO
            ])),
            Err(Error::Overflow { .. })
        ));
        let least = Coordinates::from_linear(Matrix::new([[i64::MIN]]));
        assert!(matches!(
            least.substitute(Vector::new([Rational::ONE])),
            Err(Error::Overflow { .. })
        ));
        // The coefficient itself is refused, whatever the value.
        assert!(matches!(
            least.substitute(Vector::new([0.0])),
            Err(Error::Overflow { .. })
        ));
    }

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
        for text in ["1/0,y", "x,y-1/00", "x+1/0,y"] {
            assert_eq!(
                text.parse::<Coordinates<2>>(),
                Err(Error::DivisionByZero {
                    operation: "Coordinates::from_str"
                }),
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

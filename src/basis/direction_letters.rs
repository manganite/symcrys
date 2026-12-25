//! Lattice directions in letters, as ITA writes the nonpolar directions of a class: `[u,2u,w]` for
//! the directions of a plane, `[u,v,w]` for all, and a single direction in numbers.

use std::fmt;
use std::str::FromStr;

use super::Uvw;
use super::linear_forms::{FormLetters, FormRefusal, TermOrder, read_form, write_form};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::math::exact::integer_rank;
use crate::math::integer::fit_i64;
use crate::math::matrix::assert_small;

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "directions in letters";

/// The letters of the indices of a direction, in their order: those of a dimension N are the first
/// N.
const DIRECTION_LETTERS: &str = "uvw";

/// Lattice directions in letters, such as `[u,2u,w]`: every direction that values of u, v and w
/// give, here those of a plane; or one direction in numbers, `[001]`.
///
/// The nonpolar directions of a class are given so
/// ([`Setting::nonpolar_directions`](crate::Setting::nonpolar_directions)). An index is a sum of
/// the letters with integer coefficients, `2u` or `u-v`. In the plane the letters are u and v, on a
/// line u.
///
/// `N` is 1, 2 or 3; reading and writing directions of another dimension is refused at compile
/// time:
///
/// ```compile_fail,E0080
/// use symcrys::SymbolicDirection;
///
/// let four: SymbolicDirection<4> = "[u,v,w,0]".parse().unwrap();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SymbolicDirection<const N: usize> {
    /// The coefficients of the letters, a row for each index; all zero for a single direction.
    linear: Matrix<i64, N>,
    /// The single direction; zero where there are letters.
    single: Uvw<N>,
}

impl<const N: usize> SymbolicDirection<N> {
    /// The directions of the columns of `linear`, one of which at least is not zero.
    pub(crate) fn from_linear(linear: Matrix<i64, N>) -> Self {
        assert_small::<N>();
        Self {
            linear,
            single: Uvw([0; N]),
        }
    }

    /// One direction, which is not zero.
    pub(crate) fn from_single(single: Uvw<N>) -> Self {
        assert_small::<N>();
        Self {
            linear: Matrix::zero(),
            single,
        }
    }

    /// The coefficients of u, v, w in each index, a row for each index: (1, 0, 0), (2, 0, 0) and
    /// (0, 0, 1) of `[u,2u,w]`. Every one is zero for a single direction.
    #[must_use]
    pub const fn coefficients(&self) -> &Matrix<i64, N> {
        &self.linear
    }

    /// The direction where it is a single one, without letters, such as `[001]`; `None` for
    /// directions in letters.
    #[must_use]
    pub fn single(&self) -> Option<Uvw<N>> {
        self.linear.is_zero().then_some(self.single)
    }

    /// The columns of the coefficients that are not zero, one vector for each letter that occurs;
    /// the single direction where there is none.
    fn vectors(&self) -> Vec<[i64; N]> {
        if let Some(single) = self.single() {
            return vec![single.0];
        }
        let rows = self.linear.rows();
        (0..N)
            .map(|j| std::array::from_fn(|i| rows[i][j]))
            .filter(|column: &[i64; N]| column.iter().any(|&x| x != 0))
            .collect()
    }

    /// Whether a direction is one of these, or a multiple of one, its opposite among them.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for all zeros; [`Error::Overflow`] for an index `i64::MIN`.
    pub fn contains(&self, direction: Uvw<N>) -> Result<bool> {
        crate::error::named("SymbolicDirection::contains", || {
            let operation = OPERATION;
            if direction.0.contains(&i64::MIN) {
                return Err(Error::Overflow { operation });
            }
            if direction.0.iter().all(|&x| x == 0) {
                return Err(Error::ZeroVector { operation });
            }
            let mut vectors = self.vectors();
            let dimension = integer_rank(&vectors);
            vectors.push(direction.0);
            Ok(integer_rank(&vectors) == dimension)
        })
    }

    /// The direction for given values of the letters: `[123]` for `[u,2u,w]` and u = 1, w = 3.
    ///
    /// A letter that does not occur is ignored, and a single direction is given as it is. The
    /// indices are not reduced to coprime ones.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for values with which every index is zero, which is no direction;
    /// [`Error::Overflow`] where an index does not fit.
    pub fn substitute(&self, values: Uvw<N>) -> Result<Uvw<N>> {
        crate::error::named("SymbolicDirection::substitute", || {
            let operation = OPERATION;
            if let Some(single) = self.single() {
                return Ok(single);
            }
            let mut uvw = [0; N];
            for (o, row) in uvw.iter_mut().zip(self.linear.rows()) {
                let mut sum = 0_i128;
                for (&coefficient, &value) in row.iter().zip(&values.0) {
                    sum = sum
                        .checked_add(i128::from(coefficient) * i128::from(value))
                        .ok_or(Error::Overflow { operation })?;
                }
                *o = fit_i64(sum)
                    .filter(|&x| x != i64::MIN)
                    .ok_or(Error::Overflow { operation })?;
            }
            if uvw.iter().all(|&x| x == 0) {
                return Err(Error::InvalidInput {
                    operation,
                    reason: "the values make every index zero, and indices that are all zero name \
                             no direction: pass values that leave an index not zero",
                });
            }
            Ok(Uvw(uvw))
        })
    }
}

impl<const N: usize> fmt::Display for SymbolicDirection<N> {
    /// Writes the indices in brackets, separated by commas where there are letters, `[u,2u,w]`,
    /// `[u,-u,0]`, and a single direction as a [`Uvw`] is written, `[1-10]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        assert_small::<N>();
        if let Some(single) = self.single() {
            return write!(f, "{single}");
        }
        for (i, row) in self.linear.rows().iter().enumerate() {
            f.write_str(if i == 0 { "[" } else { "," })?;
            write_form(f, row, 0_i64, &DIRECTION_LETTERS[..N], TermOrder::Letters)?;
        }
        f.write_str("]")
    }
}

/// The indices written side by side, as print writes them (`u2uw`, `-u0w`): each a sign or none,
/// then a letter with a coefficient of one digit or none, or a digit.
fn side_by_side(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut characters = text.chars().filter(|c| !c.is_whitespace()).peekable();
    while let Some(c) = characters.next() {
        part.push(c);
        // The digit of a coefficient stands before its letter; a 0 is an index.
        let of_a_letter =
            ('1'..='9').contains(&c) && characters.peek().is_some_and(char::is_ascii_alphabetic);
        if c != '-' && !of_a_letter {
            parts.push(std::mem::take(&mut part));
        }
    }
    if !part.is_empty() {
        parts.push(part);
    }
    parts
}

impl<const N: usize> FromStr for SymbolicDirection<N> {
    type Err = Error;

    /// Reads directions as [`Display`](fmt::Display) writes them, `[u,2u,w]`, and as print does,
    /// with the indices side by side, `[u2uw]`; a single direction as a [`Uvw`] is read, `[1-10]`.
    ///
    /// Numbers other than 0 stand beside no letters: `[1,v,w]` is refused, as its directions are not
    /// those of a plane through the origin.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, with what is wrong where a letter stands twice in an
    /// index, a coefficient is zero or a letter is one of another dimension; [`Error::ZeroVector`]
    /// where every index is zero; [`Error::Overflow`] for a number that does not fit.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("SymbolicDirection::from_str", || {
            assert_small::<N>();
            let letters: Vec<String> = DIRECTION_LETTERS[..N].chars().map(String::from).collect();
            let expected = || {
                format!(
                    "one index per axis ({N} in all) in [], each a sum of the letters {} or, in \
                     all of them, a number, such as [{}] or {}",
                    letters.join(", "),
                    letters.join(","),
                    Uvw::<N>(std::array::from_fn(|i| i64::from(i == 0))),
                )
            };
            let refused = |refusal: FormRefusal| refusal.into_error(OPERATION, text, expected);
            let malformed = || refused(FormRefusal::Malformed);
            let inner = text.trim();
            let inner = inner.strip_prefix('[').and_then(|t| t.strip_suffix(']'));
            let inner = inner.ok_or_else(malformed)?;
            if !inner.contains(char::is_alphabetic) {
                let single = Uvw::<N>::from_str(text).map_err(|_| malformed())?;
                if single.0.iter().all(|&x| x == 0) {
                    return Err(Error::ZeroVector {
                        operation: OPERATION,
                    });
                }
                return Ok(Self::from_single(single));
            }
            let mut parts: Vec<String> = inner
                .split(',')
                .map(|part| part.trim().to_string())
                .collect();
            if parts.len() != N {
                parts = side_by_side(inner);
            }
            if parts.len() != N {
                return Err(malformed());
            }
            let form_letters = FormLetters::<N>::new(DIRECTION_LETTERS, None);
            let mut rows = [[0_i64; N]; N];
            for (row, part) in rows.iter_mut().zip(&parts) {
                let (coefficients, constant) =
                    read_form::<N, i64, i64>(part, &form_letters, -i64::MAX).map_err(refused)?;
                if constant != 0 {
                    return Err(malformed());
                }
                *row = coefficients;
            }
            // An index that names a letter has a coefficient other than zero.
            Ok(Self::from_linear(Matrix::new(rows)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_in_letters_read_back_and_are_read_as_print_writes_them() {
        for (printed, written) in [
            ("[u2uw]", "[u,2u,w]"),
            ("[-2u-uw]", "[-2u,-u,w]"),
            ("[0-vw]", "[0,-v,w]"),
            ("[uv0]", "[u,v,0]"),
            ("[ u v w ]", "[u,v,w]"),
            ("[u-v, u, 3w]", "[u-v,u,3w]"),
            ("[1-10]", "[1-10]"),
            ("[10,-1,0]", "[10,-1,0]"),
        ] {
            let read: SymbolicDirection<3> = printed.parse().unwrap();
            assert_eq!(read.to_string(), written);
            assert_eq!(written.parse(), Ok(read));
        }
        assert_eq!(
            "[-2u]".parse::<SymbolicDirection<1>>().unwrap().to_string(),
            "[-2u]"
        );
        assert_eq!(
            "[u-u]".parse::<SymbolicDirection<2>>().unwrap().to_string(),
            "[u,-u]"
        );
        for text in [
            "u,v,w",
            "[u,v]",
            "[1,v,w]",
            "[u,v,w+1]",
            "[h,k,l]",
            "[u,,w]",
            "[uvw0]",
            "[]",
            "[u+u,v,w]",
            "[0v,u,w]",
            "[u,v,1/2w]",
        ] {
            let refused = text.parse::<SymbolicDirection<3>>();
            assert!(
                matches!(refused, Err(Error::Parse { .. })),
                "{text}: {refused:?}"
            );
        }
        assert!(matches!(
            "[000]".parse::<SymbolicDirection<3>>(),
            Err(Error::ZeroVector { .. })
        ));
        assert!(matches!(
            "[u,w]".parse::<SymbolicDirection<2>>(),
            Err(Error::Parse { .. })
        ));
        let large = "[9223372036854775808u,v,w]".parse::<SymbolicDirection<3>>();
        assert!(matches!(large, Err(Error::Overflow { .. })));
    }

    #[test]
    fn a_set_holds_the_directions_its_letters_give() {
        let plane: SymbolicDirection<3> = "[u,2u,w]".parse().unwrap();
        assert_eq!(plane.single(), None);
        for (uvw, held) in [
            ([1, 2, 5], true),
            ([-3, -6, 0], true),
            ([0, 0, 1], true),
            ([1, 1, 0], false),
        ] {
            assert_eq!(plane.contains(Uvw(uvw)), Ok(held), "{uvw:?}");
        }
        assert_eq!(plane.substitute(Uvw([1, 9, 3])), Ok(Uvw([1, 2, 3])));
        assert!(matches!(
            plane.substitute(Uvw([0, 1, 0])),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            plane.substitute(Uvw([i64::MAX, 0, 0])),
            Err(Error::Overflow { .. })
        ));
        assert!(matches!(
            plane.contains(Uvw([0, 0, 0])),
            Err(Error::ZeroVector { .. })
        ));
        assert!(matches!(
            plane.contains(Uvw([i64::MIN, 0, 0])),
            Err(Error::Overflow { .. })
        ));
        let line: SymbolicDirection<3> = "[-1-10]".parse().unwrap();
        assert_eq!(line.single(), Some(Uvw([-1, -1, 0])));
        assert_eq!(line.contains(Uvw([2, 2, 0])), Ok(true));
        assert_eq!(line.contains(Uvw([1, 0, 0])), Ok(false));
        assert_eq!(line.substitute(Uvw([0, 0, 0])), Ok(Uvw([-1, -1, 0])));
        // Letters that depend on each other span less than their number.
        let dependent: SymbolicDirection<3> = "[u+v,u+v,0]".parse().unwrap();
        assert_eq!(dependent.contains(Uvw([1, -1, 0])), Ok(false));
        assert_eq!(dependent.contains(Uvw([1, 1, 0])), Ok(true));
    }
}

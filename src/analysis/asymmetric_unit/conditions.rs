//! The text of an asymmetric unit, as print writes it: an inequality solved for one coordinate
//! (`x ≤ 1/2`, `y ≤ 1/2 - x`), and the conditions into which print joins the inequalities of a
//! unit, a double inequality (`0 ≤ x ≤ 1/2`) and a minimum (`y ≤ min(1 - x, 2x)`).
//!
//! One rule gives the printed text (`docs/process/conventions.md`, "Asymmetric units"): an
//! inequality is solved for the last coordinate with a positive coefficient, which it bounds from
//! above; where there is none, for the last coordinate it holds, which it bounds from below. An
//! upper bound joins the inequality before it where that one bounds the same coordinate, from below
//! or, unless it closes a double inequality, from above.

use std::fmt;
use std::str::FromStr;

use super::{AsymmetricUnit, Inequality};
use crate::basis::linear_forms::{
    FormLetters, FormRefusal, LinearBound, POINT_LETTERS, letter_list, read_bound, write_bound,
};
use crate::error::{Error, Result};
use crate::math::exact::{BigFraction, primitive_integers_of};
use crate::math::matrix::assert_small;

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of an inequality";

/// The sign between the sides of an inequality, as it is written.
const SIGN: &str = "≤";

/// The coordinate that an inequality bounds, and on which side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bounded {
    /// The index of the coordinate.
    coordinate: usize,
    /// Whether the bound is an upper one, `x ≤ 1/2`; otherwise a lower one, `0 ≤ x`.
    above: bool,
}

/// The letter of a coordinate.
fn letter(coordinate: usize) -> char {
    char::from(POINT_LETTERS.as_bytes()[coordinate])
}

impl<const N: usize> Inequality<N> {
    /// The coordinate for which the inequality is solved; none where every coefficient is zero.
    fn bounded(&self) -> Option<Bounded> {
        let last = |sign: i64| self.coefficients.iter().rposition(|a| a.signum() == sign);
        let upper = last(1).map(|coordinate| Bounded {
            coordinate,
            above: true,
        });
        upper.or_else(|| {
            last(-1).map(|coordinate| Bounded {
                coordinate,
                above: false,
            })
        })
    }

    /// The bound of the coordinate for which the inequality is solved: with a the coefficient of
    /// the coordinate, c/a less the other terms divided by a, an upper bound for a > 0, a lower one
    /// for a < 0. For an inequality without a coordinate the bound c itself.
    fn bound_of(&self, bounded: Option<Bounded>) -> LinearBound<N> {
        let divisor = bounded.map_or(1, |b| i128::from(self.coefficients[b.coordinate]));
        let sign = divisor.signum();
        LinearBound::new(
            std::array::from_fn(|j| {
                if bounded.is_some_and(|b| b.coordinate == j) {
                    0
                } else {
                    -sign * i128::from(self.coefficients[j])
                }
            }),
            sign * i128::from(self.bound),
            divisor.abs(),
        )
    }
}

impl<const N: usize> fmt::Display for Inequality<N> {
    /// Writes the inequality solved for one coordinate, as print writes it: `x ≤ 1/2`, `0 ≤ y`,
    /// `x ≤ 2y`, `y ≤ (1 + x)/2`.
    ///
    /// The coordinate is the last one with a positive coefficient, or, where there is none, the
    /// last one that occurs, which then has a lower bound. An inequality whose coefficients are all
    /// zero is written `0 ≤ c`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        assert_small::<N>();
        let bounded = self.bounded();
        let bound = self.bound_of(bounded);
        match bounded {
            Some(Bounded {
                coordinate,
                above: false,
            }) => {
                write_bound(f, &bound, POINT_LETTERS)?;
                write!(f, " {SIGN} {}", letter(coordinate))
            }
            Some(Bounded { coordinate, .. }) => {
                write!(f, "{} {SIGN} ", letter(coordinate))?;
                write_bound(f, &bound, POINT_LETTERS)
            }
            None => {
                write!(f, "0 {SIGN} ")?;
                write_bound(f, &bound, POINT_LETTERS)
            }
        }
    }
}

impl<const N: usize> FromStr for Inequality<N> {
    type Err = Error;

    /// Reads one inequality as [`Display`](fmt::Display) writes it, `x ≤ 1/2`, with `<=` for `≤` as
    /// well, and solved for any coordinate or for none: `2x ≤ 1`, `x - y <= 0`. White space may be
    /// left out, and may stand anywhere but within a number and between a number and its letter.
    ///
    /// Each side is a sum of terms in the coordinates and a constant, their numbers integers or
    /// fractions (`1/2 - x`, `1/2x` or `x/2`), or such a sum in parentheses with a number before
    /// them or a divisor after them (`(1 + x)/2`). The numbers read have no common factor:
    /// `2x ≤ 2` is `x ≤ 1`. A double inequality such as `0 ≤ x ≤ 1/2` is two inequalities and is
    /// refused, and so is a `min`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, with what is wrong where a coordinate or the constant
    /// stands twice on a side, a coefficient is zero, a number is a decimal or a letter is a
    /// coordinate of another dimension; [`Error::InvalidInput`] where no coordinate remains, as in
    /// `x ≤ x + 1`; [`Error::DivisionByZero`] for a denominator of 0; [`Error::Overflow`] where a
    /// number of the inequality has a magnitude of 2⁶³ or more, −2⁶³ included, which only a caller's
    /// fields can hold.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Inequality::from_str", || {
            assert_small::<N>();
            let expected = || {
                format!(
                    "one inequality in the coordinates {}, two sums of terms with {SIGN} or <= \
                     between them, such as x {SIGN} 1/2 (0 {SIGN} x {SIGN} 1/2 is two of them)",
                    letter_list::<N>(POINT_LETTERS)
                )
            };
            let refused = |refusal: FormRefusal| refusal.into_error(OPERATION, text, expected);
            let same_sign = text.replace("<=", SIGN);
            let sides: Vec<&str> = same_sign.split(SIGN).collect();
            let [left, right] = sides[..] else {
                return Err(refused(FormRefusal::Malformed));
            };
            let letters = FormLetters::<N>::new(POINT_LETTERS, None);
            let side = |side| read_bound(side, &letters).map_err(refused);
            let ((a, c), (b, d)) = (side(left)?, side(right)?);
            // l + c ≤ r + d is l − r ≤ d − c.
            let mut numbers: Vec<BigFraction> = a.iter().zip(&b).map(|(l, r)| l.sub(r)).collect();
            if numbers.iter().all(BigFraction::is_zero) {
                return Err(Error::InvalidInput {
                    operation: OPERATION,
                    reason: "no coordinate remains in the inequality, so that it bounds no \
                             region: pass one that holds a coordinate",
                });
            }
            numbers.push(d.sub(&c));
            let integers = primitive_integers_of(&numbers, OPERATION)?;
            Ok(Self {
                coefficients: std::array::from_fn(|j| integers[j]),
                bound: integers[N],
            })
        })
    }
}

/// A condition of an asymmetric unit as print writes it: one inequality, a double inequality such
/// as `0 ≤ x ≤ 1/2`, or a bound by the least of several values, `y ≤ min(1 - x, 2x)`.
///
/// Given by [`AsymmetricUnit::conditions`].
///
/// # Printed source
///
/// As of [`AsymmetricUnit`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct AsymmetricUnitCondition<const N: usize> {
    inequalities: Vec<Inequality<N>>,
}

impl<const N: usize> AsymmetricUnitCondition<N> {
    /// The inequalities of the condition, which hold together: one, the lower and the upper bound of
    /// a double inequality, or one for each value of a `min`.
    #[must_use]
    pub fn inequalities(&self) -> &[Inequality<N>] {
        &self.inequalities
    }

    /// Whether print joins the inequality to the condition: an upper bound of the coordinate that
    /// the condition bounds from below alone or from above alone.
    fn takes(&self, next: &Inequality<N>) -> bool {
        let (Some(last), Some(next)) = (
            self.inequalities.last().and_then(Inequality::bounded),
            next.bounded(),
        ) else {
            return false;
        };
        next.above && next.coordinate == last.coordinate && !(self.lower().is_some() && last.above)
    }

    /// The first inequality where it is a lower bound.
    fn lower(&self) -> Option<&Inequality<N>> {
        self.inequalities
            .first()
            .filter(|e| e.bounded().is_some_and(|b| !b.above))
    }
}

impl<const N: usize> fmt::Display for AsymmetricUnitCondition<N> {
    /// Writes the condition as print does, `0 ≤ x ≤ 1/2`, `x ≤ 2y`, `y ≤ min(1 - x, (1 + x)/2)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bounds = match self.lower() {
            Some(lower) => {
                write!(f, "{lower}")?;
                &self.inequalities[1..]
            }
            None => &self.inequalities[..],
        };
        let write = |f: &mut fmt::Formatter<'_>, e: &Inequality<N>| {
            write_bound(f, &e.bound_of(e.bounded()), POINT_LETTERS)
        };
        match bounds {
            [] => Ok(()),
            [upper] if self.lower().is_some() => {
                write!(f, " {SIGN} ")?;
                write(f, upper)
            }
            [one] => write!(f, "{one}"),
            [first, rest @ ..] => {
                let bounded = first.bounded().expect("a bound is of a coordinate");
                write!(f, "{} {SIGN} min(", letter(bounded.coordinate))?;
                write(f, first)?;
                for e in rest {
                    f.write_str(", ")?;
                    write(f, e)?;
                }
                f.write_str(")")
            }
        }
    }
}

impl<const N: usize> AsymmetricUnit<N> {
    /// The conditions of the unit as print writes them, each with its inequalities, in the order of
    /// [`inequalities`](Self::inequalities): for `p3` `0 ≤ x ≤ 2/3`, `0 ≤ y ≤ 2/3`,
    /// `x ≤ (1 + y)/2` and `y ≤ min(1 - x, (1 + x)/2)`.
    ///
    /// Each inequality of the unit belongs to one condition. The text of the unit is that of its
    /// conditions.
    ///
    /// ```
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// let unit = PlaneGroup::P31m.standard_setting().asymmetric_unit();
    /// let conditions = unit.conditions();
    /// assert_eq!(conditions[0].to_string(), "0 ≤ x ≤ 2/3");
    /// assert_eq!(conditions[0].inequalities(), &unit.inequalities()[..2]);
    /// assert_eq!(conditions[3].to_string(), "y ≤ min(1 - x, x)");
    ///
    /// // The half-strip of the frieze group p2mm has no upper bound of y.
    /// let unit = FriezeGroup::P2mm.standard_setting().asymmetric_unit();
    /// assert_eq!(unit.to_string(), "0 ≤ x ≤ 1/2; 0 ≤ y");
    /// ```
    #[must_use]
    pub fn conditions(&self) -> Vec<AsymmetricUnitCondition<N>> {
        let mut out: Vec<AsymmetricUnitCondition<N>> = Vec::new();
        for &e in self.inequalities() {
            match out.last_mut() {
                Some(last) if last.takes(&e) => last.inequalities.push(e),
                _ => out.push(AsymmetricUnitCondition {
                    inequalities: vec![e],
                }),
            }
        }
        out
    }
}

impl<const N: usize> fmt::Display for AsymmetricUnit<N> {
    /// Writes the [`conditions`](AsymmetricUnit::conditions) as print does, separated by
    /// semicolons: `0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y`.
    ///
    /// A coordinate that no condition bounds is free, as in the strip `0 ≤ x ≤ 1` of a frieze
    /// group.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, condition) in self.conditions().iter().enumerate() {
            if i > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{condition}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

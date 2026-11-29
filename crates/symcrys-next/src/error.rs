//! The error of every fallible operation of the crate: one variant per kind of failure, with the
//! data that describe it.

use std::fmt;

/// The result of a fallible operation of the crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Why an operation was refused.
///
/// Each variant names what went wrong and carries the data a caller needs to react to it; the
/// [`Display`](fmt::Display) form is a sentence for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An exact result, or a value on the way to it, does not fit the integers of the crate
    /// (magnitude below 2⁶³).
    Overflow {
        /// The operation whose result does not fit.
        operation: &'static str,
    },
    /// A matrix without inverse where one is needed: its determinant is zero, or, for an integral
    /// inverse, not `1` or `-1`.
    Singular {
        /// The operation that needs the inverse.
        operation: &'static str,
    },
    /// A division by zero.
    DivisionByZero {
        /// The operation that divides.
        operation: &'static str,
    },
    /// Text that does not have the expected form.
    Parse {
        /// The text as given.
        input: String,
        /// What the text should have been.
        expected: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow { operation } => write!(
                f,
                "{operation}: the exact result does not fit in a 64-bit integer"
            ),
            Self::Singular { operation } => {
                write!(f, "{operation}: the matrix has no such inverse")
            }
            Self::DivisionByZero { operation } => write!(f, "{operation}: division by zero"),
            Self::Parse { input, expected } => write!(f, "{input:?} is not {expected}"),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_variant_says_what_went_wrong() {
        assert_eq!(
            Error::Overflow {
                operation: "rational addition"
            }
            .to_string(),
            "rational addition: the exact result does not fit in a 64-bit integer"
        );
        assert_eq!(
            Error::DivisionByZero {
                operation: "rational division"
            }
            .to_string(),
            "rational division: division by zero"
        );
        assert_eq!(
            Error::Parse {
                input: "1/x".into(),
                expected: "a fraction n/d of integers"
            }
            .to_string(),
            "\"1/x\" is not a fraction n/d of integers"
        );
    }
}

//! Error types for `symcrys`.

use std::fmt;

/// Convenience result alias using [`SymcrysError`].
pub type Result<T> = std::result::Result<T, SymcrysError>;

/// Category of an input or domain error returned by `symcrys`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// A point-group, magnetic-group, or plane-group key could not be resolved or is ambiguous.
    InvalidKey,
    /// A setting index, symbol, or axis criterion is invalid for the group.
    InvalidSetting,
    /// A tolerance value is non-finite, non-positive, or at/above the kind's upper bound.
    InvalidTolerance,
    /// A matrix, basis, or cell violates geometric or algebraic requirements (e.g. singular, non-orthogonal, flat cell).
    InvalidGeometry,
    /// An operation, direction, point, or integer value violates domain constraints.
    InvalidInput,
    /// Time reversal was supplied to the crystallographic (non-magnetic) API.
    TimeReversalNotAllowed,
    /// An exact integer or rational computation exceeded safe bounds.
    ArithmeticOverflow,
}

/// Error returned when a caller passes invalid input to `symcrys`.
///
/// Maps directly to `RangeError` in the TypeScript API and `SymcrysError` (`ValueError`) in the
/// Python API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymcrysError {
    kind: ErrorKind,
    message: String,
}

impl SymcrysError {
    /// Creates a new [`SymcrysError`] with the given kind and diagnostic message.
    #[must_use]
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// Returns the error category.
    #[must_use]
    pub const fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Returns the human-readable error message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for SymcrysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SymcrysError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_exposes_kind_and_display_message() {
        let err = SymcrysError::new(ErrorKind::InvalidTolerance, "bad tolerance");
        assert_eq!(err.kind(), ErrorKind::InvalidTolerance);
        assert_eq!(err.message(), "bad tolerance");
        assert_eq!(err.to_string(), "bad tolerance");
    }
}

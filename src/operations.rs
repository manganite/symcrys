//! Point operations: Cartesian matrices, lattice-basis matrices, orthogonality validation, and composition.

use crate::cell::HasLatticeMatrix;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IntMat3, Mat3, matrices_equal, multiply, snap};
use crate::tolerances::EPSILON;

/// A crystallographic point operation without time reversal (for the 32 crystal classes).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Operation {
    /// Integer matrix `W` in the lattice basis of the setting.
    pub matrix: IntMat3,
    /// Orthogonal Cartesian 3×3 matrix `R = B · W · B⁻¹`, row-major.
    pub cartesian: Mat3,
}

impl HasLatticeMatrix for Operation {
    fn lattice_matrix(&self) -> IntMat3 {
        self.matrix
    }
}

/// A Cartesian point operation without time reversal (for functions taking caller-supplied
/// operations).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CartesianOperation {
    /// Orthogonal Cartesian 3×3 matrix, row-major.
    pub cartesian: Mat3,
}

impl CartesianOperation {
    /// Creates a [`CartesianOperation`] from a Cartesian matrix.
    #[must_use]
    pub const fn new(cartesian: Mat3) -> Self {
        Self { cartesian }
    }
}

impl From<Operation> for CartesianOperation {
    fn from(op: Operation) -> Self {
        Self {
            cartesian: op.cartesian,
        }
    }
}

impl From<&Operation> for CartesianOperation {
    fn from(op: &Operation) -> Self {
        Self {
            cartesian: op.cartesian,
        }
    }
}

impl From<Mat3> for CartesianOperation {
    fn from(cartesian: Mat3) -> Self {
        Self { cartesian }
    }
}

/// Internal unified point operation carrying `time_reversal` (serves both crystallographic and
/// magnetic point-group calculations).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RawCartesianOperation {
    pub cartesian: Mat3,
    pub time_reversal: bool,
}

impl RawCartesianOperation {
    #[inline]
    #[must_use]
    pub const fn spatial(cartesian: Mat3) -> Self {
        Self {
            cartesian,
            time_reversal: false,
        }
    }

    #[inline]
    #[must_use]
    pub const fn magnetic(cartesian: Mat3, time_reversal: bool) -> Self {
        Self {
            cartesian,
            time_reversal,
        }
    }
}

/// Checks that `m` is orthogonal (`m^T m = I` within `max(tolerance, EPSILON)` per entry).
pub(crate) fn check_orthogonal_within(m: Mat3, what: &str, tolerance: f64) -> Result<()> {
    let t = tolerance.max(EPSILON);
    let mut deviation = 0.0_f64;
    for i in 0..3 {
        for j in 0..3 {
            let dot = m[0][i] * m[0][j] + m[1][i] * m[1][j] + m[2][i] * m[2][j];
            let d = (dot - if i == j { 1.0 } else { 0.0 }).abs();
            if d.is_nan() {
                deviation = f64::NAN;
            } else if d > deviation {
                deviation = d;
            }
        }
    }
    if deviation < t {
        Ok(())
    } else {
        let hint = if deviation < 0.1 {
            format!(
                ": the largest entry of m^T m - I is {deviation:.2}; for matrices with rounding errors pass a larger tolerance"
            )
        } else {
            String::new()
        };
        Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("{what} is not an orthogonal (Cartesian) matrix within tolerance {t}{hint}"),
        ))
    }
}

/// Validates a slice of [`RawCartesianOperation`]s for orthogonality within `tolerance`.
pub(crate) fn check_cartesian_operations(
    operations: &[RawCartesianOperation],
    tolerance: f64,
) -> Result<()> {
    for (i, op) in operations.iter().enumerate() {
        check_orthogonal_within(op.cartesian, &format!("Operation {i}"), tolerance)?;
    }
    Ok(())
}

/// Composes two operations `a · b` (first `b`, then `a`), snapping the Cartesian matrix.
#[must_use]
pub(crate) fn compose(a: RawCartesianOperation, b: RawCartesianOperation) -> RawCartesianOperation {
    RawCartesianOperation {
        cartesian: snap(multiply(a.cartesian, b.cartesian)),
        time_reversal: a.time_reversal != b.time_reversal,
    }
}

/// True if two operations match in time reversal and Cartesian matrix within `EPSILON`.
#[must_use]
pub(crate) fn operations_equal(a: RawCartesianOperation, b: RawCartesianOperation) -> bool {
    a.time_reversal == b.time_reversal && matrices_equal(a.cartesian, b.cartesian)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::IDENTITY;

    #[test]
    fn orthogonality_check_accepts_identity_and_refuses_stretched() {
        assert!(check_orthogonal_within(IDENTITY, "I", EPSILON).is_ok());
        let bad = [[1.0 + 1e-4, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert!(check_orthogonal_within(bad, "bad", EPSILON).is_err());
    }
}

//! An orthogonal matrix checked once, to turn tensors into another Cartesian frame.

use super::operation::{at_least_epsilon, check_orthogonal, det};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::tolerances::{Operations, Tolerance};

/// An orthogonal matrix, proper or improper, checked once: the change of a right-handed
/// orthonormal frame, for instance to the frame of a surface, whose rows are the new axes in the
/// old frame.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct OrthogonalMatrix {
    matrix: Matrix<f64, 3>,
    proper: bool,
}

impl OrthogonalMatrix {
    /// The matrix, if it is orthogonal within the tolerance (at least `EPSILON`), per entry of
    /// `MᵀM − 1`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::NotOrthogonal`] (with index
    /// 0) for a matrix that is not orthogonal within the tolerance.
    pub fn new(
        matrix: impl Into<Matrix<f64, 3>>,
        tolerance: Tolerance<Operations>,
    ) -> Result<Self> {
        let matrix = matrix.into();
        if !matrix.is_finite() {
            return Err(Error::NotFinite {
                operation: "orthogonal matrix",
            });
        }
        check_orthogonal(&matrix, 0, at_least_epsilon(tolerance))?;
        Ok(Self {
            proper: det(matrix.rows()) > 0.0,
            matrix,
        })
    }

    /// The matrix.
    #[must_use]
    pub const fn matrix(&self) -> &Matrix<f64, 3> {
        &self.matrix
    }

    /// Whether the determinant is +1 (a rotation), not −1.
    #[must_use]
    pub const fn is_proper(&self) -> bool {
        self.proper
    }
}

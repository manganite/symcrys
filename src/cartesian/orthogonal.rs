//! An orthogonal matrix checked once, to turn tensors into another Cartesian frame.

use super::operation::{check_orthogonal, is_proper};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::tolerances::{Operations, Tolerance};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "orthogonal matrix";

/// An orthogonal matrix of N dimensions, proper or improper, checked once: the change of a
/// right-handed orthonormal frame, for instance to the frame of a surface, whose rows are the new
/// axes in the old frame.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct OrthogonalMatrix<const N: usize> {
    matrix: Matrix<f64, N>,
    proper: bool,
}

impl<const N: usize> OrthogonalMatrix<N> {
    /// The matrix, if it is orthogonal within [`EPSILON`](crate::EPSILON), as
    /// [`new_with`](Self::new_with) checks it.
    ///
    /// # Errors
    ///
    /// As [`new_with`](Self::new_with).
    pub fn new(matrix: impl Into<Matrix<f64, N>>) -> Result<Self> {
        crate::error::named("OrthogonalMatrix::new", || {
            Self::new_with(matrix, Tolerance::default())
        })
    }

    /// The matrix, if it is orthogonal within the tolerance, per entry of
    /// `MᵀM − 1`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::NotOrthogonal`] (with index
    /// 0) for a matrix that is not orthogonal within the tolerance.
    pub fn new_with(
        matrix: impl Into<Matrix<f64, N>>,
        tolerance: Tolerance<Operations>,
    ) -> Result<Self> {
        crate::error::named("OrthogonalMatrix::new_with", || {
            let matrix = matrix.into();
            if !matrix.is_finite() {
                return Err(Error::NotFinite {
                    operation: OPERATION,
                });
            }
            check_orthogonal(&matrix, 0, tolerance.value())?;
            Ok(Self {
                proper: is_proper(&matrix),
                matrix,
            })
        })
    }

    /// The matrix.
    #[must_use]
    pub const fn matrix(&self) -> &Matrix<f64, N> {
        &self.matrix
    }

    /// Whether the determinant is +1 (a rotation), not −1.
    #[must_use]
    pub const fn is_proper(&self) -> bool {
        self.proper
    }
}

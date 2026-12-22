//! An orthogonal matrix checked once, to turn tensors into another Cartesian frame.

use super::operation::{check_orthogonal, is_proper};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::tolerances::{Operations, Tolerance};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "orthogonal matrix";

/// An orthogonal matrix that leads from one right-handed Cartesian frame to another, such as that
/// of a surface: its rows are the new axes in the old frame.
///
/// It turns a property tensor into the new frame ([`Tensor::rotated`](crate::Tensor::rotated)). It
/// is a rotation or, with a determinant −1, a rotation combined with a reflection
/// ([`is_proper`](Self::is_proper)).
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct OrthogonalMatrix<const N: usize> {
    matrix: Matrix<f64, N>,
    proper: bool,
}

impl<const N: usize> OrthogonalMatrix<N> {
    /// The matrix, checked to be orthogonal within the tolerance [`EPSILON`](crate::EPSILON), 10⁻⁵.
    ///
    /// # Errors
    ///
    /// As [`new_with`](Self::new_with).
    pub fn new(matrix: impl Into<Matrix<f64, N>>) -> Result<Self> {
        crate::error::named("OrthogonalMatrix::new", || {
            Self::new_with(matrix, Tolerance::default())
        })
    }

    /// The matrix, checked to be orthogonal within a tolerance: every entry of `MᵀM − 1` is below
    /// it.
    ///
    /// # Errors
    ///
    /// [`Error::NotOrthogonal`], with the index 0, for a matrix that is not orthogonal within the
    /// tolerance; [`Error::NotFinite`] for an entry that is not finite.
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

    /// Whether the matrix is a rotation, of determinant 1 and not −1.
    #[must_use]
    pub const fn is_proper(&self) -> bool {
        self.proper
    }
}

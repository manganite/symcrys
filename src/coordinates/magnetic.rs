//! Coordinate transformations with magnetic affine operations.

use super::{
    CoordinateQuantities as SpatialCoordinateQuantities, CoordinateTransformation,
    InverseTransformation, change_of_coordinates_with as spatial_change_of_coordinates_with,
};
use crate::cell::HasLatticeMatrix;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IntMat3, Mat3, Vec3};
use crate::point_groups::magnetic::Operation;
use crate::tolerances::ToleranceOptions;

/// An affine magnetic operation `(W, w)` in the lattice basis (`x -> W x + w`), optionally
/// carrying `time_reversal`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AffineOperation {
    /// Integer linear part `W` (`det W = ±1`).
    pub matrix: IntMat3,
    /// Translation part `w`; defaults to `[0.0, 0.0, 0.0]`.
    pub translation: Option<Vec3>,
    /// Optional time-reversal flag; must be present on either all or none of a list.
    pub time_reversal: Option<bool>,
}

impl AffineOperation {
    /// Creates a linear-only affine operation (`translation: None`, `time_reversal: None`).
    #[must_use]
    pub const fn new(matrix: IntMat3) -> Self {
        Self {
            matrix,
            translation: None,
            time_reversal: None,
        }
    }

    /// Sets the translation part `w`.
    #[must_use]
    pub const fn with_translation(mut self, translation: Vec3) -> Self {
        self.translation = Some(translation);
        self
    }

    /// Sets `time_reversal`.
    #[must_use]
    pub const fn with_time_reversal(mut self, time_reversal: bool) -> Self {
        self.time_reversal = Some(time_reversal);
        self
    }
}

impl HasLatticeMatrix for AffineOperation {
    fn lattice_matrix(&self) -> IntMat3 {
        self.matrix
    }

    fn time_reversal(&self) -> bool {
        self.time_reversal.unwrap_or(false)
    }
}

impl From<crate::AffineOperation> for AffineOperation {
    fn from(op: crate::AffineOperation) -> Self {
        Self {
            matrix: op.matrix,
            translation: op.translation,
            time_reversal: None,
        }
    }
}

impl From<Operation> for AffineOperation {
    fn from(op: Operation) -> Self {
        Self {
            matrix: op.matrix,
            translation: None,
            time_reversal: Some(op.time_reversal),
        }
    }
}

/// Transformed magnetic affine operation `(W', w')` in the new coordinate system (`w'` not
/// reduced modulo the lattice).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TransformedOperation {
    /// `W' = P^{-1} W P`, exact integer matrix.
    pub matrix: IntMat3,
    /// `w' = P^{-1}(w + (W - I)p)`, not reduced modulo 1.
    pub translation: Vec3,
    /// Preserved `time_reversal` flag when supplied on input operations.
    pub time_reversal: Option<bool>,
}

impl HasLatticeMatrix for TransformedOperation {
    fn lattice_matrix(&self) -> IntMat3 {
        self.matrix
    }

    fn time_reversal(&self) -> bool {
        self.time_reversal.unwrap_or(false)
    }
}

/// Quantities to transform under [`change_of_coordinates`]; each field is optional.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateQuantities {
    /// Point coordinates `x`: `x' = P^{-1}(x - p)`.
    pub points: Option<Vec<Vec3>>,
    /// Vector/direction coefficients `[uvw]`: `[uvw]' = P^{-1}[uvw]`.
    pub directions: Option<Vec<Vec3>>,
    /// Miller indices `(hkl)` of planes: `(hkl)' = (hkl) P`.
    pub planes: Option<Vec<Vec3>>,
    /// Metric tensor `G`: `G' = P^T G P`.
    pub metric: Option<Mat3>,
    /// Magnetic affine operations `(W, w)`.
    pub operations: Option<Vec<AffineOperation>>,
}

impl CoordinateQuantities {
    /// Creates an empty [`CoordinateQuantities`] (only computes the inverse transformation).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            points: None,
            directions: None,
            planes: None,
            metric: None,
            operations: None,
        }
    }

    /// Sets `points`.
    #[must_use]
    pub fn with_points(mut self, points: Vec<Vec3>) -> Self {
        self.points = Some(points);
        self
    }

    /// Sets `directions`.
    #[must_use]
    pub fn with_directions(mut self, directions: Vec<Vec3>) -> Self {
        self.directions = Some(directions);
        self
    }

    /// Sets `planes`.
    #[must_use]
    pub fn with_planes(mut self, planes: Vec<Vec3>) -> Self {
        self.planes = Some(planes);
        self
    }

    /// Sets `metric`.
    #[must_use]
    pub const fn with_metric(mut self, metric: Mat3) -> Self {
        self.metric = Some(metric);
        self
    }

    /// Sets `operations`.
    #[must_use]
    pub fn with_operations(mut self, operations: Vec<AffineOperation>) -> Self {
        self.operations = Some(operations);
        self
    }
}

/// Result of [`change_of_coordinates`]: inverse transformation and each requested quantity.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateChange {
    /// Inverse transformation `(Q, q) = (P^{-1}, -P^{-1} p)`.
    pub inverse: InverseTransformation,
    /// Transformed points, if supplied.
    pub points: Option<Vec<Vec3>>,
    /// Transformed directions, if supplied.
    pub directions: Option<Vec<Vec3>>,
    /// Transformed plane Miller indices, if supplied.
    pub planes: Option<Vec<Vec3>>,
    /// Transformed metric tensor, if supplied.
    pub metric: Option<Mat3>,
    /// Transformed operations, if supplied.
    pub operations: Option<Vec<TransformedOperation>>,
}

/// Applies coordinate transformation `(P, p)` to quantities including magnetic affine operations
/// within the default coordinate-transformation tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `transformation` is invalid, any transformed `W'` is not
/// integral, or some input operations specify `time_reversal` while others omit it.
pub fn change_of_coordinates(
    transformation: &CoordinateTransformation,
    quantities: &CoordinateQuantities,
) -> Result<CoordinateChange> {
    change_of_coordinates_with(transformation, quantities, ToleranceOptions::default())
}

/// Applies coordinate transformation `(P, p)` to quantities including magnetic affine operations
/// within `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidInput`] if `transformation` is invalid, any transformed `W'` is not
/// integral, or some input operations specify `time_reversal` while others omit it.
pub fn change_of_coordinates_with(
    transformation: &CoordinateTransformation,
    quantities: &CoordinateQuantities,
    options: ToleranceOptions,
) -> Result<CoordinateChange> {
    let (spatial_ops, reversals) = match &quantities.operations {
        None => (None, Vec::new()),
        Some(ops) => {
            let first_with = ops.iter().position(|op| op.time_reversal.is_some());
            let first_without = ops.iter().position(|op| op.time_reversal.is_none());
            if let (Some(with_idx), Some(without_idx)) = (first_with, first_without) {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "change_of_coordinates: operation {with_idx} has time_reversal and operation {without_idx} has not: give time_reversal for every operation or for none"
                    ),
                ));
            }
            let spatial: Vec<crate::AffineOperation> = ops
                .iter()
                .map(|op| crate::AffineOperation {
                    matrix: op.matrix,
                    translation: op.translation,
                })
                .collect();
            let rev: Vec<Option<bool>> = ops.iter().map(|op| op.time_reversal).collect();
            (Some(spatial), rev)
        }
    };

    let spatial_q = SpatialCoordinateQuantities {
        points: quantities.points.clone(),
        directions: quantities.directions.clone(),
        planes: quantities.planes.clone(),
        metric: quantities.metric,
        operations: spatial_ops,
    };

    let spatial_change = spatial_change_of_coordinates_with(transformation, &spatial_q, options)?;
    let operations = spatial_change.operations.map(|ops| {
        ops.into_iter()
            .zip(reversals)
            .map(|(op, time_reversal)| TransformedOperation {
                matrix: op.matrix,
                translation: op.translation,
                time_reversal,
            })
            .collect()
    });

    Ok(CoordinateChange {
        inverse: spatial_change.inverse,
        points: spatial_change.points,
        directions: spatial_change.directions,
        planes: spatial_change.planes,
        metric: spatial_change.metric,
        operations,
    })
}

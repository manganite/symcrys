//! Crystallographic symmetry calculations following the _International Tables for Crystallography_ (ITC).
//!
//! `symcrys` provides point-group, magnetic point-group, plane-group, coordinate-transformation,
//! and property-tensor calculations with minimal stored generator data and zero required runtime
//! dependencies.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cell;
pub mod cell_transformation;
pub mod coordinates;
pub mod error;
pub mod indices;
mod integers;
pub mod lattice;
pub mod linalg;
mod rational;
pub mod tolerances;

/// Crate version from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use cell::{
    CellAngles, HasLatticeMatrix, IsValidCellOptions, LatticeParameters, angle_between_directions,
    angle_between_planes, face_normal, is_valid_cell, is_valid_cell_with, lattice_from_parameters,
    lattice_parameters, metric_tensor, reciprocal_basis, residual_operations_of,
    residual_operations_of_with,
};
pub use cell_transformation::{
    BravaisLattice, Cell, CellCentring, CellSetting, LatticeAxes, ORTHORHOMBIC_SETTINGS,
    OrthorhombicSetting, UniqueAxis, cell_transformation,
};
pub use coordinates::{
    AffineOperation, CoordinateChange, CoordinateQuantities, CoordinateTransformation,
    InverseTransformation, TransformedOperation, change_of_coordinates, change_of_coordinates_with,
};
pub use error::{ErrorKind, Result, SymcrysError};
pub use indices::{
    FourIndices, MillerValues, direction_from_four_indices, direction_to_four_indices,
    miller_indices, plane_from_four_indices, plane_to_four_indices, reduce_indices, zone_axis,
};
pub use lattice::{CrystalFamily, CrystalSystem, LatticeSystem, crystal_family};
pub use linalg::{IDENTITY, INVERSION, IntMat3, IntVec3, Mat3, Vec3};
pub use tolerances::{EPSILON, ToleranceKind, ToleranceOptions};

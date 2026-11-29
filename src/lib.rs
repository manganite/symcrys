//! Crystallographic symmetry calculations following the _International Tables for Crystallography_ (ITC).
//!
//! `symcrys` provides point-group, magnetic point-group, plane-group, coordinate-transformation,
//! and property-tensor calculations with minimal stored generator data and zero required runtime
//! dependencies.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cell;
pub mod cell_transformation;
mod closure;
pub mod coordinates;
pub mod error;
pub mod indices;
mod integers;
pub mod lattice;
pub mod linalg;
pub mod magnetic;
mod metric_check;
mod notation;
pub mod operations;
pub mod plane;
mod point_groups;
mod rational;
mod site_symmetry;
pub mod symmetry_directions;
mod tensors;
pub mod tolerances;

/// The examples of the README, run as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// Crate version from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use point_groups::crystallographic::{
    PointGroup, crystal_forms, crystal_forms_with, describe_operations, describe_operations_of,
    describe_operations_of_with, describe_operations_with, find_point_group, find_point_group_with,
    generators, generators_with, is_centrosymmetric_of, is_centrosymmetric_of_with,
    is_enantiomorphic_of, is_enantiomorphic_of_with, is_point_group_key, lattice_basis,
    lattice_basis_with, lattice_systems, operations, operations_with, orbit, orbit_of,
    orbit_of_with, orbit_with, point_group, point_group_of, point_group_of_with, point_groups,
    settings, site_symmetry, site_symmetry_of, site_symmetry_of_with, site_symmetry_with, symbol,
    symbol_with, symmetry_directions, symmetry_directions_with, wyckoff_position,
    wyckoff_position_with, wyckoff_positions, wyckoff_positions_with,
};

pub use tensors::crystallographic::{
    TENSOR_PROPERTIES, TensorProperty, allowed_properties, allowed_properties_of,
    allowed_properties_of_with, allows_property, allows_property_of, allows_property_of_with,
    from_voigt, from_voigt_with, rotate_tensor, rotate_tensor_with, rotate_tensors,
    rotate_tensors_with, tensor_form, tensor_form_of, tensor_form_of_with, tensor_form_with,
    tensor_property, to_voigt, to_voigt_with,
};

pub use cell::{
    CellAngles, HasLatticeMatrix, IsValidCellOptions, LatticeParameters, ResidualOperations,
    angle_between_directions, angle_between_planes, face_normal, is_valid_cell, is_valid_cell_with,
    lattice_from_parameters, lattice_parameters, metric_tensor, reciprocal_basis,
    residual_operations_of, residual_operations_of_with,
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
pub use operations::{CartesianOperation, Operation};
pub use point_groups::{
    AxesOptions, Axis, CRYSTAL_FORM_TYPE_KEYS, CRYSTAL_FORM_TYPES, CartesianAxis,
    CartesianOperationDescription, CrystalForm, CrystalFormType, CrystalFormTypeKey,
    DirectionElements, DirectionInput, DirectionOrbitEntry, DirectionSettingOptions,
    FaceOrbitEntry, IdentifiedPointGroup, OperationDescription, OperationKind, OrbitEntry,
    OrbitInput, OrbitPole, POINT_GROUP_KEYS, PointGroupInSetting, PointGroupKey, Setting,
    SettingOptions, SettingSelector, SymbolForm, SymbolOptions, SymmetryDirection, WyckoffPosition,
    crystal_form_type, holohedry,
};
pub use site_symmetry::SiteSymmetry;
pub use symmetry_directions::{Uvw, lattice_symmetry_directions};
pub use tensors::{
    IntrinsicSymmetry, RotationInput, TENSOR_PROPERTY_NAMES, TensorForm, TensorInput, TensorKind,
    TensorPropertyName, TensorSpec, VoigtArray, VoigtFactor, VoigtOptions,
};
pub use tolerances::{EPSILON, ToleranceKind, ToleranceOptions};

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
mod notation;
pub mod operations;
mod point_groups;
mod rational;
pub mod symmetry_directions;
pub mod tolerances;

/// Crate version from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

use std::str::FromStr;

use point_groups::core::{
    class_schoenflies, find_raw, generators_raw, lattice_systems_raw, operations_raw,
    point_group_raw, settings_raw, symbol_raw,
};
use point_groups::directions::lattice_basis_raw;
use point_groups::elements::{describe_operations_raw, symmetry_directions_raw};
use point_groups::keys::MagneticPointGroupKey;
use point_groups::properties::{is_centrosymmetric_of_raw, is_enantiomorphic_of_raw};

/// Metadata and derived symmetry properties of one of the 32 crystallographic point groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PointGroup {
    /// Canonical crystal-class key.
    pub key: PointGroupKey,
    /// Crystal system of this crystal class.
    pub crystal_system: CrystalSystem,
    /// Group order (number of symmetry operations).
    pub order: usize,
    /// True if spatial inversion `-1` belongs to the group.
    pub centrosymmetric: bool,
    /// True if a non-zero polar vector is fixed by every operation.
    pub polar: bool,
    /// True if every operation has proper rotation (`det > 0`).
    pub enantiomorphic: bool,
    /// Laue class of this crystal class.
    pub laue_class: PointGroupKey,
}

/// Returns `true` if `key` is the canonical key string of one of the 32 crystal classes.
#[must_use]
pub fn is_point_group_key(key: &str) -> bool {
    PointGroupKey::from_str(key).is_ok()
}

#[inline]
fn unwrap_infallible<T>(res: Result<T>) -> T {
    res.expect("valid enum key and default setting")
}

/// Returns metadata and symmetry properties of crystal class `key`.
#[must_use]
pub fn point_group(key: PointGroupKey) -> PointGroup {
    let raw = unwrap_infallible(point_group_raw(MagneticPointGroupKey::White(key)));
    PointGroup {
        key: raw.crystal_class,
        crystal_system: raw.crystal_system,
        order: raw.order,
        centrosymmetric: raw.centrosymmetric,
        polar: raw.polar,
        enantiomorphic: raw.enantiomorphic,
        laue_class: raw.laue_class,
    }
}

/// Returns all 32 crystal classes in canonical [`POINT_GROUP_KEYS`] order.
#[must_use]
pub fn point_groups() -> Vec<PointGroup> {
    POINT_GROUP_KEYS.iter().copied().map(point_group).collect()
}

/// Finds a crystal class by Hermann–Mauguin or Schoenflies symbol in the default setting.
///
/// Returns `Ok(None)` when no crystal class matches (including symbols of magnetic groups with
/// time reversal).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if the symbol uses Shubnikov notation or is ambiguous across
/// multiple classes.
pub fn find_point_group(symbol: &str) -> Result<Option<PointGroupInSetting<PointGroupKey>>> {
    find_point_group_with(symbol, AxesOptions::default())
}

/// Finds a crystal class by Hermann–Mauguin or Schoenflies symbol, disambiguating settings with
/// `options`.
///
/// Returns `Ok(None)` when no crystal class matches.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if the symbol uses Shubnikov notation, is ambiguous across
/// multiple classes, or conflicts with `options`.
pub fn find_point_group_with(
    symbol: &str,
    options: AxesOptions,
) -> Result<Option<PointGroupInSetting<PointGroupKey>>> {
    let matched = find_raw(symbol, true, options)?;
    Ok(matched.map(|m| {
        let MagneticPointGroupKey::White(key) = m.key else {
            unreachable!("classes_only match must be a white crystal class")
        };
        PointGroupInSetting {
            key,
            setting: m.setting,
        }
    }))
}

/// Returns all ITC settings of crystal class `key`.
#[must_use]
pub fn settings(key: PointGroupKey) -> Vec<Setting> {
    unwrap_infallible(settings_raw(MagneticPointGroupKey::White(key)))
}

/// Returns all operations of crystal class `key` in its ITC default setting.
#[must_use]
pub fn operations(key: PointGroupKey) -> Vec<Operation> {
    unwrap_infallible(operations_with(key, &SettingOptions::default()))
}

/// Returns all operations of crystal class `key` in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn operations_with(key: PointGroupKey, options: &SettingOptions) -> Result<Vec<Operation>> {
    Ok(operations_raw(MagneticPointGroupKey::White(key), options)?
        .into_iter()
        .map(|op| Operation {
            matrix: op.matrix,
            cartesian: op.cartesian,
        })
        .collect())
}

/// Returns the selected ITC generators of crystal class `key` in its ITC default setting.
#[must_use]
pub fn generators(key: PointGroupKey) -> Vec<Operation> {
    unwrap_infallible(generators_with(key, &SettingOptions::default()))
}

/// Returns the selected ITC generators of crystal class `key` in the setting selected by
/// `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn generators_with(key: PointGroupKey, options: &SettingOptions) -> Result<Vec<Operation>> {
    Ok(generators_raw(MagneticPointGroupKey::White(key), options)?
        .into_iter()
        .map(|op| Operation {
            matrix: op.matrix,
            cartesian: op.cartesian,
        })
        .collect())
}

/// Returns the short Hermann–Mauguin symbol of crystal class `key` in its ITC default setting.
#[must_use]
pub fn symbol(key: PointGroupKey) -> String {
    unwrap_infallible(symbol_with(key, &SymbolOptions::default()))
}

/// Returns a symbol of crystal class `key` according to `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn symbol_with(key: PointGroupKey, options: &SymbolOptions) -> Result<String> {
    let result = symbol_raw(MagneticPointGroupKey::White(key), options)?;
    if options.form == Some(SymbolForm::Schoenflies) {
        return Ok(class_schoenflies(key).to_string());
    }
    Ok(result)
}

/// Returns the lattice systems whose lattices crystal class `key` can act on.
#[must_use]
pub fn lattice_systems(key: PointGroupKey) -> &'static [LatticeSystem] {
    lattice_systems_raw(MagneticPointGroupKey::White(key))
}

/// Returns `true` if the group generated by `operations` contains the inversion `-1` within the
/// default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or the closure exceeds
/// the maximum finite group order.
pub fn is_centrosymmetric_of(operations: &[CartesianOperation]) -> Result<bool> {
    is_centrosymmetric_of_with(operations, ToleranceOptions::default())
}

/// Returns `true` if the group generated by `operations` contains the inversion `-1` within
/// `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or the closure exceeds the
/// maximum finite group order.
pub fn is_centrosymmetric_of_with(
    operations: &[CartesianOperation],
    options: ToleranceOptions,
) -> Result<bool> {
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    is_centrosymmetric_of_raw(&raw, options)
}

/// Returns `true` if every operation in the group generated by `operations` has proper rotation
/// (`det > 0`) within the default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or the closure exceeds
/// the maximum finite group order.
pub fn is_enantiomorphic_of(operations: &[CartesianOperation]) -> Result<bool> {
    is_enantiomorphic_of_with(operations, ToleranceOptions::default())
}

/// Returns `true` if every operation in the group generated by `operations` has proper rotation
/// (`det > 0`) within `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or the closure exceeds the
/// maximum finite group order.
pub fn is_enantiomorphic_of_with(
    operations: &[CartesianOperation],
    options: ToleranceOptions,
) -> Result<bool> {
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    is_enantiomorphic_of_raw(&raw, options)
}

/// Returns geometric descriptions of all operations of crystal class `key` in its ITC default
/// setting.
#[must_use]
pub fn describe_operations(key: PointGroupKey) -> Vec<OperationDescription> {
    unwrap_infallible(describe_operations_with(key, &SettingOptions::default()))
}

/// Returns geometric descriptions of all operations of crystal class `key` in the setting selected
/// by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn describe_operations_with(
    key: PointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<OperationDescription>> {
    Ok(
        describe_operations_raw(MagneticPointGroupKey::White(key), options)?
            .into_iter()
            .map(|d| OperationDescription {
                kind: d.kind,
                n: d.n,
                axis: d.axis,
                sense: d.sense,
            })
            .collect(),
    )
}

/// Returns the symmetry directions and elements of crystal class `key` in its ITC default
/// setting.
#[must_use]
pub fn symmetry_directions(key: PointGroupKey) -> Vec<SymmetryDirection> {
    unwrap_infallible(symmetry_directions_with(key, &SettingOptions::default()))
}

/// Returns the symmetry directions and elements of crystal class `key` in the setting selected by
/// `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn symmetry_directions_with(
    key: PointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<SymmetryDirection>> {
    symmetry_directions_raw(MagneticPointGroupKey::White(key), options)
}

/// Returns the conventional Cartesian basis `B` (columns `a, b, c`) of crystal class `key` in its
/// ITC default setting.
#[must_use]
pub fn lattice_basis(key: PointGroupKey) -> Mat3 {
    unwrap_infallible(lattice_basis_with(key, &SettingOptions::default()))
}

/// Returns the conventional Cartesian basis `B` (columns `a, b, c`) of crystal class `key` in the
/// setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn lattice_basis_with(key: PointGroupKey, options: &SettingOptions) -> Result<Mat3> {
    lattice_basis_raw(MagneticPointGroupKey::White(key), options)
}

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
pub use operations::{CartesianOperation, Operation};
pub use point_groups::{
    AxesOptions, Axis, DirectionElements, DirectionInput, OperationDescription, OperationKind,
    POINT_GROUP_KEYS, PointGroupInSetting, PointGroupKey, Setting, SettingOptions, SettingSelector,
    SymbolForm, SymbolOptions, SymmetryDirection, holohedry,
};
pub use symmetry_directions::{Uvw, lattice_symmetry_directions};
pub use tolerances::{EPSILON, ToleranceKind, ToleranceOptions};

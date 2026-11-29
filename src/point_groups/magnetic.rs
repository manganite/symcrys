//! Magnetic point-group API and operation types.

use std::str::FromStr;

use super::core::{
    find_raw, generators_raw, lattice_systems_raw, operations_raw, point_group_raw, settings_raw,
    symbol_raw,
};
use super::directions::lattice_basis_raw;
use super::elements::{describe_operations_raw, symmetry_directions_raw};
use super::identify::{describe_operations_of_raw, point_group_of_raw};
use super::keys::{MAGNETIC_POINT_GROUP_KEYS, MagneticPointGroupKey, PointGroupKey};
use super::orbits::{orbit_of_poles_raw, orbit_raw};
use super::properties::{is_centrosymmetric_of_raw, is_enantiomorphic_of_raw};
use super::wyckoff::site_symmetry_raw;
use super::{
    AxesOptions, Axis, CartesianAxis, DirectionInput, DirectionSettingOptions,
    IdentifiedPointGroup, OperationKind, OrbitEntry, OrbitInput, OrbitPole, PointGroupInSetting,
    PointGroupType, Setting, SettingOptions, SymbolOptions, SymmetryDirection,
};
use crate::cell::HasLatticeMatrix;
#[cfg(doc)]
use crate::error::ErrorKind;
use crate::error::Result;
use crate::lattice::{CrystalSystem, LatticeSystem};
use crate::linalg::{IntMat3, Mat3, Vec3};
use crate::operations::RawCartesianOperation;
use crate::site_symmetry::{SiteSymmetry, site_symmetry_of_raw};
use crate::tolerances::ToleranceOptions;

/// All 122 magnetic point-group keys (32 type I, 32 type II, 58 type III), in ITC order.
pub const POINT_GROUP_KEYS: &[MagneticPointGroupKey; 122] = &MAGNETIC_POINT_GROUP_KEYS;

/// Metadata and derived symmetry properties of a magnetic point group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PointGroup {
    /// Canonical magnetic point-group key.
    pub key: MagneticPointGroupKey,
    /// Magnetic point-group type (`I`, `II`, or `III`).
    #[cfg_attr(feature = "serde", serde(rename = "type"))]
    pub group_type: PointGroupType,
    /// Underlying geometric crystal class (one of the 32 white groups).
    pub crystal_class: PointGroupKey,
    /// Crystal system of `crystal_class`.
    pub crystal_system: CrystalSystem,
    /// Group order (number of magnetic operations).
    pub order: usize,
    /// True if pure spatial inversion `-1` (without time reversal) belongs to the group.
    pub centrosymmetric: bool,
    /// True if a non-zero polar vector is fixed by every spatial part.
    pub polar: bool,
    /// True if every operation has proper rotation (`det > 0`).
    pub enantiomorphic: bool,
    /// Laue class of the underlying geometric crystal class.
    pub laue_class: PointGroupKey,
}

/// A magnetic point operation in a point-group setting, carrying `time_reversal`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Operation {
    /// Integer matrix `W` in the lattice basis of the setting.
    pub matrix: IntMat3,
    /// Orthogonal Cartesian 3×3 matrix `R = B · W · B⁻¹`, row-major.
    pub cartesian: Mat3,
    /// True if the spatial operation is combined with time reversal `1'`.
    pub time_reversal: bool,
}

impl HasLatticeMatrix for Operation {
    fn lattice_matrix(&self) -> IntMat3 {
        self.matrix
    }

    fn time_reversal(&self) -> bool {
        self.time_reversal
    }
}

impl From<crate::Operation> for Operation {
    fn from(op: crate::Operation) -> Self {
        Self {
            matrix: op.matrix,
            cartesian: op.cartesian,
            time_reversal: false,
        }
    }
}

/// A Cartesian magnetic point operation for functions taking caller-supplied operations.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CartesianOperation {
    /// Orthogonal Cartesian 3×3 matrix, row-major.
    pub cartesian: Mat3,
    /// True if the spatial operation is combined with time reversal `1'`.
    pub time_reversal: bool,
}

impl CartesianOperation {
    /// Creates a [`CartesianOperation`] from a Cartesian matrix and `time_reversal` flag.
    #[must_use]
    pub const fn new(cartesian: Mat3, time_reversal: bool) -> Self {
        Self {
            cartesian,
            time_reversal,
        }
    }
}

impl From<Operation> for CartesianOperation {
    fn from(op: Operation) -> Self {
        Self {
            cartesian: op.cartesian,
            time_reversal: op.time_reversal,
        }
    }
}

impl From<&Operation> for CartesianOperation {
    fn from(op: &Operation) -> Self {
        Self {
            cartesian: op.cartesian,
            time_reversal: op.time_reversal,
        }
    }
}

impl From<crate::CartesianOperation> for CartesianOperation {
    fn from(op: crate::CartesianOperation) -> Self {
        Self {
            cartesian: op.cartesian,
            time_reversal: false,
        }
    }
}

/// Geometric description of a magnetic point operation (rotation/rotoinversion/reflection +
/// time reversal).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OperationDescription {
    /// Geometric operation kind (`Identity`, `Inversion`, `Rotation`, `Rotoinversion`, `Reflection`).
    pub kind: OperationKind,
    /// Order `n` of `n` or `-n` (`1` for identity/inversion, `2` for reflection).
    pub n: u8,
    /// Rotation/rotoinversion axis or mirror normal (`None` for identity/inversion).
    pub axis: Option<Axis>,
    /// Rotation sense `'+'` or `'-'` for `n >= 3`.
    pub sense: Option<char>,
    /// True if combined with time reversal.
    pub time_reversal: bool,
}

/// Geometric description of a Cartesian magnetic point operation (`describe_operations_of`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CartesianOperationDescription {
    /// Geometric operation kind (`Identity`, `Inversion`, `Rotation`, `Rotoinversion`, `Reflection`).
    pub kind: OperationKind,
    /// Order `n` of `n` or `-n` (`1` for identity/inversion, `2` for reflection).
    pub n: u8,
    /// Rotation/rotoinversion axis or mirror normal (`None` for identity/inversion).
    pub axis: Option<CartesianAxis>,
    /// Rotation sense `'+'` or `'-'` for `n >= 3`.
    pub sense: Option<char>,
    /// True if combined with time reversal.
    pub time_reversal: bool,
}

/// Returns `true` if `key` is the canonical key string of one of the 122 magnetic point groups.
#[must_use]
pub fn is_point_group_key(key: &str) -> bool {
    MagneticPointGroupKey::from_str(key).is_ok()
}

#[inline]
pub(crate) fn unwrap_infallible<T>(res: Result<T>) -> T {
    res.expect("valid MagneticPointGroupKey and default setting")
}

/// Returns metadata and symmetry properties of the magnetic point group `key`.
#[must_use]
pub fn point_group(key: MagneticPointGroupKey) -> PointGroup {
    let raw = unwrap_infallible(point_group_raw(key));
    PointGroup {
        key: raw.key,
        group_type: raw.group_type,
        crystal_class: raw.crystal_class,
        crystal_system: raw.crystal_system,
        order: raw.order,
        centrosymmetric: raw.centrosymmetric,
        polar: raw.polar,
        enantiomorphic: raw.enantiomorphic,
        laue_class: raw.laue_class,
    }
}

/// Returns all 122 magnetic point groups in canonical [`MAGNETIC_POINT_GROUP_KEYS`] order.
#[must_use]
pub fn point_groups() -> Vec<PointGroup> {
    MAGNETIC_POINT_GROUP_KEYS
        .iter()
        .copied()
        .map(point_group)
        .collect()
}

/// Finds a magnetic point group by Hermann–Mauguin or Schoenflies symbol in the default setting.
///
/// Returns `Ok(None)` when no group matches.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if the symbol uses Shubnikov notation or is ambiguous across
/// multiple point groups.
pub fn find_point_group(
    symbol: &str,
) -> Result<Option<PointGroupInSetting<MagneticPointGroupKey>>> {
    find_raw(symbol, false, AxesOptions::default())
}

/// Finds a magnetic point group by Hermann–Mauguin or Schoenflies symbol, disambiguating
/// settings with `options`.
///
/// Returns `Ok(None)` when no group matches.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if the symbol uses Shubnikov notation, is ambiguous across
/// multiple point groups, or conflicts with `options`.
pub fn find_point_group_with(
    symbol: &str,
    options: AxesOptions,
) -> Result<Option<PointGroupInSetting<MagneticPointGroupKey>>> {
    find_raw(symbol, false, options)
}

/// Returns all ITC settings of magnetic point group `key`.
#[must_use]
pub fn settings(key: MagneticPointGroupKey) -> Vec<Setting> {
    unwrap_infallible(settings_raw(key))
}

/// Returns all operations of magnetic point group `key` in its ITC default setting.
#[must_use]
pub fn operations(key: MagneticPointGroupKey) -> Vec<Operation> {
    unwrap_infallible(operations_with(key, &SettingOptions::default()))
}

/// Returns all operations of magnetic point group `key` in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn operations_with(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<Operation>> {
    Ok(operations_raw(key, options)?
        .iter()
        .map(|op| Operation {
            matrix: op.matrix,
            cartesian: op.cartesian,
            time_reversal: op.time_reversal,
        })
        .collect())
}

/// Returns the selected ITC generators of magnetic point group `key` in its ITC default setting.
#[must_use]
pub fn generators(key: MagneticPointGroupKey) -> Vec<Operation> {
    unwrap_infallible(generators_with(key, &SettingOptions::default()))
}

/// Returns the selected ITC generators of magnetic point group `key` in the setting selected by
/// `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn generators_with(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<Operation>> {
    Ok(generators_raw(key, options)?
        .into_iter()
        .map(|op| Operation {
            matrix: op.matrix,
            cartesian: op.cartesian,
            time_reversal: op.time_reversal,
        })
        .collect())
}

/// Returns the short Hermann–Mauguin symbol of magnetic point group `key` in its ITC default
/// setting.
#[must_use]
pub fn symbol(key: MagneticPointGroupKey) -> String {
    unwrap_infallible(symbol_with(key, &SymbolOptions::default()))
}

/// Returns a symbol of magnetic point group `key` according to `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn symbol_with(key: MagneticPointGroupKey, options: &SymbolOptions) -> Result<String> {
    symbol_raw(key, options)
}

/// Returns the lattice systems whose lattices magnetic point group `key` can act on.
#[must_use]
pub fn lattice_systems(key: MagneticPointGroupKey) -> &'static [LatticeSystem] {
    lattice_systems_raw(key)
}

/// Returns `true` if the magnetic group generated by `operations` contains pure spatial inversion
/// `-1` (without time reversal) within the default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or the closure exceeds
/// the maximum finite group order.
pub fn is_centrosymmetric_of(operations: &[CartesianOperation]) -> Result<bool> {
    is_centrosymmetric_of_with(operations, ToleranceOptions::default())
}

/// Returns `true` if the magnetic group generated by `operations` contains pure spatial inversion
/// `-1` (without time reversal) within `options.tolerance`.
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
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    is_centrosymmetric_of_raw(&raw, options)
}

/// Returns `true` if every operation in the magnetic group generated by `operations` has proper
/// rotation (`det > 0`) within the default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or the closure exceeds
/// the maximum finite group order.
pub fn is_enantiomorphic_of(operations: &[CartesianOperation]) -> Result<bool> {
    is_enantiomorphic_of_with(operations, ToleranceOptions::default())
}

/// Returns `true` if every operation in the magnetic group generated by `operations` has proper
/// rotation (`det > 0`) within `options.tolerance`.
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
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    is_enantiomorphic_of_raw(&raw, options)
}

/// Returns geometric descriptions of all operations of magnetic point group `key` in its ITC
/// default setting.
#[must_use]
pub fn describe_operations(key: MagneticPointGroupKey) -> Vec<OperationDescription> {
    unwrap_infallible(describe_operations_with(key, &SettingOptions::default()))
}

/// Returns geometric descriptions of all operations of magnetic point group `key` in the setting
/// selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn describe_operations_with(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<OperationDescription>> {
    Ok(describe_operations_raw(key, options)?
        .into_iter()
        .map(|d| OperationDescription {
            kind: d.kind,
            n: d.n,
            axis: d.axis,
            sense: d.sense,
            time_reversal: d.time_reversal,
        })
        .collect())
}

/// Returns the symmetry directions and elements of magnetic point group `key` in its ITC default
/// setting.
#[must_use]
pub fn symmetry_directions(key: MagneticPointGroupKey) -> Vec<SymmetryDirection> {
    unwrap_infallible(symmetry_directions_with(key, &SettingOptions::default()))
}

/// Returns the symmetry directions and elements of magnetic point group `key` in the setting
/// selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn symmetry_directions_with(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<SymmetryDirection>> {
    symmetry_directions_raw(key, options)
}

/// Returns the conventional Cartesian basis `B` (columns `a, b, c`) of magnetic point group `key`
/// in its ITC default setting.
#[must_use]
pub fn lattice_basis(key: MagneticPointGroupKey) -> Mat3 {
    unwrap_infallible(lattice_basis_with(key, &SettingOptions::default()))
}

/// Returns the conventional Cartesian basis `B` (columns `a, b, c`) of magnetic point group `key`
/// in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn lattice_basis_with(key: MagneticPointGroupKey, options: &SettingOptions) -> Result<Mat3> {
    lattice_basis_raw(key, options)
}

/// Identifies the magnetic point group generated by `operations` within the default operations
/// tolerance.
///
/// Returns `Ok(None)` when `operations` generate a finite non-crystallographic group.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn point_group_of(
    operations: &[CartesianOperation],
) -> Result<Option<IdentifiedPointGroup<MagneticPointGroupKey>>> {
    point_group_of_with(operations, ToleranceOptions::default())
}

/// Identifies the magnetic point group generated by `operations` within `options.tolerance`.
///
/// Returns `Ok(None)` when `operations` generate a finite non-crystallographic group.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn point_group_of_with(
    operations: &[CartesianOperation],
    options: ToleranceOptions,
) -> Result<Option<IdentifiedPointGroup<MagneticPointGroupKey>>> {
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    point_group_of_raw(&raw, options)
}

/// Geometrically describes each Cartesian magnetic operation in `operations` within the default
/// operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or not a crystallographic
/// point operation.
pub fn describe_operations_of(
    operations: &[CartesianOperation],
) -> Result<Vec<CartesianOperationDescription>> {
    describe_operations_of_with(operations, ToleranceOptions::default())
}

/// Geometrically describes each Cartesian magnetic operation in `operations` within
/// `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal or not a crystallographic
/// point operation.
pub fn describe_operations_of_with(
    operations: &[CartesianOperation],
    options: ToleranceOptions,
) -> Result<Vec<CartesianOperationDescription>> {
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    Ok(describe_operations_of_raw(&raw, options)?
        .into_iter()
        .map(|d| CartesianOperationDescription {
            kind: d.kind,
            n: d.n,
            axis: d.axis,
            sense: d.sense,
            time_reversal: d.time_reversal,
        })
        .collect())
}

/// Computes the exact orbit of face `(hkl)` or direction `[uvw]` under magnetic point group `key`
/// in its ITC default setting (time reversal plays no part).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `input` is `[0, 0, 0]` or
/// [`ErrorKind::ArithmeticOverflow`] if an orbit component does not fit in `i64`.
pub fn orbit(key: MagneticPointGroupKey, input: OrbitInput) -> Result<Vec<OrbitEntry>> {
    orbit_with(key, input, &SettingOptions::default())
}

/// Computes the exact orbit of face `(hkl)` or direction `[uvw]` under magnetic point group `key`
/// in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`, or
/// [`ErrorKind::InvalidInput`] if `input` is `[0, 0, 0]` or
/// [`ErrorKind::ArithmeticOverflow`] if an orbit component does not fit in `i64`.
pub fn orbit_with(
    key: MagneticPointGroupKey,
    input: OrbitInput,
    options: &SettingOptions,
) -> Result<Vec<OrbitEntry>> {
    orbit_raw(key, input, options)
}

/// Computes the orbit of Cartesian `direction` under a complete list of magnetic `operations`
/// within the default direction tolerance (time reversal does not move a direction).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or `operations` do not form a finite group.
pub fn orbit_of(operations: &[CartesianOperation], direction: Vec3) -> Result<Vec<OrbitPole>> {
    orbit_of_with(operations, direction, ToleranceOptions::default())
}

/// Computes the orbit of Cartesian `direction` under a complete list of magnetic `operations`
/// within `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or `operations` do not form a finite group.
pub fn orbit_of_with(
    operations: &[CartesianOperation],
    direction: Vec3,
    options: ToleranceOptions,
) -> Result<Vec<OrbitPole>> {
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    orbit_of_poles_raw(&raw, direction, options)
}

/// Computes the site symmetry of `direction` under magnetic point group `key` in its ITC default
/// setting (time reversal is ignored for directions).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `direction` is zero or non-finite.
pub fn site_symmetry(
    key: MagneticPointGroupKey,
    direction: DirectionInput,
) -> Result<SiteSymmetry> {
    site_symmetry_with(key, direction, &DirectionSettingOptions::default())
}

/// Computes the site symmetry of `direction` under magnetic point group `key` with setting and
/// tolerance `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`,
/// [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or non-finite.
pub fn site_symmetry_with(
    key: MagneticPointGroupKey,
    direction: DirectionInput,
    options: &DirectionSettingOptions,
) -> Result<SiteSymmetry> {
    site_symmetry_raw(key, direction, options)
}

/// Computes the site symmetry of Cartesian `direction` under a complete list of magnetic
/// `operations` within the default direction tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or `operations` do not form a finite group.
pub fn site_symmetry_of(
    operations: &[CartesianOperation],
    direction: Vec3,
) -> Result<SiteSymmetry> {
    site_symmetry_of_with(operations, direction, ToleranceOptions::default())
}

/// Computes the site symmetry of Cartesian `direction` under a complete list of magnetic
/// `operations` within `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or `operations` do not form a finite group.
pub fn site_symmetry_of_with(
    operations: &[CartesianOperation],
    direction: Vec3,
    options: ToleranceOptions,
) -> Result<SiteSymmetry> {
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    site_symmetry_of_raw(&raw, direction, options)
}

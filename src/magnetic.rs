//! Magnetic point-group API for all 122 magnetic point groups (types I, II, and III) with
//! time reversal.
//!
//! Functions and types here mirror the crystallographic top-level [`crate`] API, extending point
//! operations with `time_reversal` and [`PointGroupType`].

use std::str::FromStr;

use crate::coordinates::{
    CoordinateQuantities as SpatialCoordinateQuantities,
    change_of_coordinates_with as spatial_change_of_coordinates_with,
};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::operations::RawCartesianOperation;
use crate::point_groups::core::{
    find_raw, generators_raw, lattice_systems_raw, operations_raw, point_group_raw, settings_raw,
    symbol_raw,
};
use crate::point_groups::directions::lattice_basis_raw;
use crate::point_groups::elements::{describe_operations_raw, symmetry_directions_raw};
use crate::point_groups::identify::{describe_operations_of_raw, point_group_of_raw};
use crate::point_groups::orbits::{orbit_of_poles_raw, orbit_raw};
use crate::point_groups::properties::{is_centrosymmetric_of_raw, is_enantiomorphic_of_raw};
use crate::point_groups::wyckoff::site_symmetry_raw;
use crate::site_symmetry::site_symmetry_of_raw;
use crate::tensors::tensor_form::{
    rotate_tensor_raw, rotate_tensors_raw, tensor_form_of_raw, tensor_form_raw,
};
use crate::tensors::tensor_properties::{
    allowed_properties_magnetic_of_raw, allowed_properties_magnetic_raw, allows_property_of_raw,
    allows_property_raw,
};
use crate::tensors::voigt::{from_voigt_raw, to_voigt_raw};

pub use crate::linalg::{IntMat3, IntVec3, Mat3, Vec3};
pub use crate::tolerances::ToleranceOptions;

pub use crate::VERSION;
pub use crate::cell::{
    CellAngles, HasLatticeMatrix, IsValidCellOptions, LatticeParameters, angle_between_directions,
    angle_between_planes, face_normal, is_valid_cell, is_valid_cell_with, lattice_from_parameters,
    lattice_parameters, metric_tensor, reciprocal_basis, residual_operations_of,
    residual_operations_of_with,
};
pub use crate::cell_transformation::{
    BravaisLattice, Cell, CellCentring, CellSetting, LatticeAxes, ORTHORHOMBIC_SETTINGS,
    OrthorhombicSetting, UniqueAxis, cell_transformation,
};
pub use crate::coordinates::{CoordinateTransformation, InverseTransformation};
pub use crate::indices::{
    FourIndices, MillerValues, direction_from_four_indices, direction_to_four_indices,
    miller_indices, plane_from_four_indices, plane_to_four_indices, reduce_indices, zone_axis,
};
pub use crate::lattice::{CrystalFamily, CrystalSystem, LatticeSystem, crystal_family};
pub use crate::linalg::{IDENTITY, INVERSION};
pub use crate::point_groups::keys::{
    BLACK_WHITE_POINT_GROUP_KEYS, BlackWhitePointGroupKey, GREY_POINT_GROUP_KEYS,
    MAGNETIC_POINT_GROUP_KEYS, MagneticPointGroupKey, POINT_GROUP_KEYS as CRYSTAL_CLASS_KEYS,
    PointGroupKey,
};
pub use crate::point_groups::{
    AxesOptions, Axis, CRYSTAL_FORM_TYPE_KEYS, CRYSTAL_FORM_TYPES, CartesianAxis, CrystalForm,
    CrystalFormType, CrystalFormTypeKey, DirectionElements, DirectionInput, DirectionOrbitEntry,
    DirectionSettingOptions, FaceOrbitEntry, IdentifiedPointGroup, OperationKind, OrbitEntry,
    OrbitInput, OrbitPole, PointGroupInSetting, PointGroupType, Setting, SettingOptions,
    SettingSelector, SymbolForm, SymbolOptions, SymmetryDirection, crystal_form_type, holohedry,
};
pub use crate::site_symmetry::SiteSymmetry;
pub use crate::symmetry_directions::{Uvw, lattice_symmetry_directions};
pub use crate::tensors::{
    IntrinsicSymmetry, MAGNETIC_TENSOR_PROPERTY_NAMES as TENSOR_PROPERTY_NAMES,
    MagneticTensorInput as TensorInput, MagneticTensorPropertyName as TensorPropertyName,
    MagneticTensorSpec as TensorSpec, RotationInput, TensorForm, TensorKind, TimeParity,
    VoigtArray, VoigtFactor, VoigtOptions,
};
pub use crate::tolerances::{EPSILON, ToleranceKind};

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

/// Returns `true` if `key` is the canonical key string of one of the 122 magnetic point groups.
#[must_use]
pub fn is_point_group_key(key: &str) -> bool {
    MagneticPointGroupKey::from_str(key).is_ok()
}

#[inline]
fn unwrap_infallible<T>(res: Result<T>) -> T {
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
        .into_iter()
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

/// Metadata of a named magnetic tensor property (`pyroelectric`, ..., `piezomagnetic`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TensorProperty {
    /// Magnetic tensor specification (including `time_parity`).
    pub spec: TensorSpec,
    /// Physical quantity the tensor describes.
    pub description: &'static str,
}

/// Returns the [`TensorProperty`] definition for a magnetic named property.
#[must_use]
pub const fn tensor_property(name: TensorPropertyName) -> TensorProperty {
    let raw = name.raw_spec();
    TensorProperty {
        spec: TensorSpec {
            rank: raw.rank,
            kind: raw.kind,
            time_parity: raw.time_parity,
            intrinsic: raw.intrinsic,
        },
        description: name.description(),
    }
}

/// All 8 magnetic named tensor properties with their definitions.
pub const TENSOR_PROPERTIES: [(TensorPropertyName, TensorProperty); 8] = [
    (
        TensorPropertyName::Pyroelectric,
        tensor_property(TensorPropertyName::Pyroelectric),
    ),
    (
        TensorPropertyName::Ferroaxial,
        tensor_property(TensorPropertyName::Ferroaxial),
    ),
    (
        TensorPropertyName::Piezoelectric,
        tensor_property(TensorPropertyName::Piezoelectric),
    ),
    (
        TensorPropertyName::Gyrotropic,
        tensor_property(TensorPropertyName::Gyrotropic),
    ),
    (
        TensorPropertyName::Ferromagnetic,
        tensor_property(TensorPropertyName::Ferromagnetic),
    ),
    (
        TensorPropertyName::Ferrotoroidic,
        tensor_property(TensorPropertyName::Ferrotoroidic),
    ),
    (
        TensorPropertyName::Magnetoelectric,
        tensor_property(TensorPropertyName::Magnetoelectric),
    ),
    (
        TensorPropertyName::Piezomagnetic,
        tensor_property(TensorPropertyName::Piezomagnetic),
    ),
];

/// Returns `true` if magnetic point group `key` allows a non-zero tensor for `name`.
#[must_use]
pub fn allows_property(key: MagneticPointGroupKey, name: TensorPropertyName) -> bool {
    unwrap_infallible(allows_property_raw(key, name))
}

/// Returns all named tensor properties allowed by magnetic point group `key`.
#[must_use]
pub fn allowed_properties(key: MagneticPointGroupKey) -> Vec<TensorPropertyName> {
    unwrap_infallible(allowed_properties_magnetic_raw(key))
}

/// Returns `true` if the magnetic group generated by `operations` allows `name` within the
/// default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn allows_property_of(
    operations: &[CartesianOperation],
    name: TensorPropertyName,
) -> Result<bool> {
    allows_property_of_with(operations, name, ToleranceOptions::default())
}

/// Returns `true` if the magnetic group generated by `operations` allows `name` within
/// `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn allows_property_of_with(
    operations: &[CartesianOperation],
    name: TensorPropertyName,
    options: ToleranceOptions,
) -> Result<bool> {
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    allows_property_of_raw(&raw, name, options)
}

/// Returns all named tensor properties allowed by the magnetic group generated by `operations`
/// within the default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn allowed_properties_of(operations: &[CartesianOperation]) -> Result<Vec<TensorPropertyName>> {
    allowed_properties_of_with(operations, ToleranceOptions::default())
}

/// Returns all named tensor properties allowed by the magnetic group generated by `operations`
/// within `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn allowed_properties_of_with(
    operations: &[CartesianOperation],
    options: ToleranceOptions,
) -> Result<Vec<TensorPropertyName>> {
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    allowed_properties_magnetic_of_raw(&raw, options)
}

/// Computes the symmetry-reduced form of `tensor` under magnetic point group `key` in its ITC
/// default setting.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `tensor` has an invalid rank or incompatible intrinsic
/// symmetry.
pub fn tensor_form(
    key: MagneticPointGroupKey,
    tensor: impl Into<TensorInput>,
) -> Result<TensorForm> {
    tensor_form_with(key, tensor, &SettingOptions::default())
}

/// Computes the symmetry-reduced form of `tensor` under magnetic point group `key` in the setting
/// selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`, or
/// [`ErrorKind::InvalidInput`] if `tensor` has an invalid rank or incompatible intrinsic symmetry.
pub fn tensor_form_with(
    key: MagneticPointGroupKey,
    tensor: impl Into<TensorInput>,
    options: &SettingOptions,
) -> Result<TensorForm> {
    let (spec, _) = tensor.into().resolve();
    tensor_form_raw(key, spec, options)
}

/// Computes the symmetry-reduced form of `tensor` under the magnetic group generated by
/// `operations` within the default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `tensor` is invalid or `operations` do not close into an exact
/// finite group.
pub fn tensor_form_of(
    operations: &[CartesianOperation],
    tensor: impl Into<TensorInput>,
) -> Result<TensorForm> {
    tensor_form_of_with(operations, tensor, ToleranceOptions::default())
}

/// Computes the symmetry-reduced form of `tensor` under the magnetic group generated by
/// `operations` within `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `tensor` is invalid or `operations` do not close into an exact
/// finite group.
pub fn tensor_form_of_with(
    operations: &[CartesianOperation],
    tensor: impl Into<TensorInput>,
    options: ToleranceOptions,
) -> Result<TensorForm> {
    let (spec, _) = tensor.into().resolve();
    let raw: Vec<RawCartesianOperation> = operations
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect();
    tensor_form_of_raw(&raw, spec, options)
}

/// Expresses `tensor` in a Cartesian frame rotated by orthogonal `rotation` within the default
/// operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `rotation` is non-orthogonal,
/// [`ErrorKind::InvalidInput`] if `spec` or `tensor` has the wrong length or non-finite values, or
/// [`ErrorKind::ArithmeticOverflow`] if any rotated component overflows `f64`.
pub fn rotate_tensor(
    tensor: &[f64],
    rotation: Mat3,
    spec: impl Into<TensorInput>,
) -> Result<Vec<f64>> {
    rotate_tensor_with(tensor, rotation, spec, ToleranceOptions::default())
}

/// Expresses `tensor` in a Cartesian frame rotated by orthogonal `rotation` within
/// `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if `rotation` is non-orthogonal,
/// [`ErrorKind::InvalidInput`] if `spec` or `tensor` is invalid, or
/// [`ErrorKind::ArithmeticOverflow`] if any rotated component overflows `f64`.
pub fn rotate_tensor_with(
    tensor: &[f64],
    rotation: Mat3,
    spec: impl Into<TensorInput>,
    options: ToleranceOptions,
) -> Result<Vec<f64>> {
    let (raw_spec, _) = spec.into().resolve();
    rotate_tensor_raw(tensor, rotation, raw_spec, options)
}

/// Rotates a slice of tensors using either one shared rotation or one rotation per tensor within
/// the default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any rotation is non-orthogonal,
/// [`ErrorKind::InvalidInput`] if `spec`, `tensors`, or rotation counts mismatch, or
/// [`ErrorKind::ArithmeticOverflow`] if any rotated component overflows `f64`.
pub fn rotate_tensors(
    tensors: &[Vec<f64>],
    rotation: impl Into<RotationInput>,
    spec: impl Into<TensorInput>,
) -> Result<Vec<Vec<f64>>> {
    rotate_tensors_with(tensors, rotation, spec, ToleranceOptions::default())
}

/// Rotates a slice of tensors within `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidGeometry`] if any rotation is non-orthogonal,
/// [`ErrorKind::InvalidInput`] if `spec`, `tensors`, or rotation counts mismatch, or
/// [`ErrorKind::ArithmeticOverflow`] if any rotated component overflows `f64`.
pub fn rotate_tensors_with(
    tensors: &[Vec<f64>],
    rotation: impl Into<RotationInput>,
    spec: impl Into<TensorInput>,
    options: ToleranceOptions,
) -> Result<Vec<Vec<f64>>> {
    let (raw_spec, _) = spec.into().resolve();
    rotate_tensors_raw(tensors, &rotation.into(), raw_spec, options)
}

/// Contracts `tensor` into Voigt two-index notation with default options (`piezomagnetic` defaults
/// to factor `[2]`; other tensors require explicit factors via [`to_voigt_with`]).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `spec` lacks a symmetric index pair, factors are missing,
/// or `tensor` violates intrinsic symmetry, or [`ErrorKind::ArithmeticOverflow`] if a scaled Voigt
/// component overflows `f64`.
pub fn to_voigt(tensor: &[f64], spec: impl Into<TensorInput>) -> Result<VoigtArray> {
    to_voigt_with(tensor, spec, &VoigtOptions::default())
}

/// Contracts `tensor` into Voigt two-index notation using `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidInput`] if `spec` lacks a symmetric index pair, factors are missing/wrong,
/// or `tensor` violates intrinsic symmetry, or [`ErrorKind::ArithmeticOverflow`] if a scaled Voigt
/// component overflows `f64`.
pub fn to_voigt_with(
    tensor: &[f64],
    spec: impl Into<TensorInput>,
    options: &VoigtOptions,
) -> Result<VoigtArray> {
    let (raw_spec, prop) = spec.into().resolve();
    to_voigt_raw(tensor, raw_spec, prop, options)
}

/// Expands a Voigt array back into full flat Cartesian `3^rank` tensor components with default
/// options (`piezomagnetic` defaults to factor `[2]`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if factors are missing, the Voigt shape does not match `spec`,
/// or the values violate intrinsic symmetry.
pub fn from_voigt(voigt: &VoigtArray, spec: impl Into<TensorInput>) -> Result<Vec<f64>> {
    from_voigt_with(voigt, spec, &VoigtOptions::default())
}

/// Expands a Voigt array back into full flat Cartesian `3^rank` tensor components using `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidInput`] if `voigt` has the wrong shape or violates intrinsic symmetry.
pub fn from_voigt_with(
    voigt: &VoigtArray,
    spec: impl Into<TensorInput>,
    options: &VoigtOptions,
) -> Result<Vec<f64>> {
    let (raw_spec, prop) = spec.into().resolve();
    from_voigt_raw(voigt, raw_spec, prop, options)
}

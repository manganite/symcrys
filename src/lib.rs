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

/// Crate version from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

use std::str::FromStr;

use point_groups::core::{
    class_schoenflies, find_raw, generators_raw, lattice_systems_raw, operations_raw,
    point_group_raw, settings_raw, symbol_raw,
};
use point_groups::crystal_forms::crystal_forms_raw;
use point_groups::directions::lattice_basis_raw;
use point_groups::elements::{describe_operations_raw, symmetry_directions_raw};
use point_groups::identify::{describe_operations_of_raw, point_group_of_raw};
use point_groups::keys::MagneticPointGroupKey;
use point_groups::orbits::{orbit_of_poles_raw, orbit_raw};
use point_groups::properties::{is_centrosymmetric_of_raw, is_enantiomorphic_of_raw};
use point_groups::wyckoff::{site_symmetry_raw, wyckoff_position_raw, wyckoff_positions_raw};
use site_symmetry::site_symmetry_of_raw;
use tensors::tensor_form::{
    rotate_tensor_raw, rotate_tensors_raw, tensor_form_of_raw, tensor_form_raw,
};
use tensors::tensor_properties::{
    allowed_properties_class_of_raw, allowed_properties_class_raw, allows_property_of_raw,
    allows_property_raw,
};
use tensors::voigt::{from_voigt_raw, to_voigt_raw};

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

/// Identifies the crystal class generated by `operations` within the default operations tolerance.
///
/// Returns `Ok(None)` when `operations` generate a finite non-crystallographic group (e.g. order > 96
/// or 5-fold symmetry).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn point_group_of(
    operations: &[CartesianOperation],
) -> Result<Option<IdentifiedPointGroup<PointGroupKey>>> {
    point_group_of_with(operations, ToleranceOptions::default())
}

/// Identifies the crystal class generated by `operations` within `options.tolerance`.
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
) -> Result<Option<IdentifiedPointGroup<PointGroupKey>>> {
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    let matched = point_group_of_raw(&raw, options)?;
    Ok(matched.map(|m| {
        let MagneticPointGroupKey::White(key) = m.key else {
            unreachable!("spatial-only closure must identify a white crystal class")
        };
        IdentifiedPointGroup {
            key,
            setting: m.setting,
        }
    }))
}

/// Geometrically describes each Cartesian operation in `operations` within the default operations
/// tolerance.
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

/// Geometrically describes each Cartesian operation in `operations` within `options.tolerance`.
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
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    Ok(describe_operations_of_raw(&raw, options)?
        .into_iter()
        .map(|d| CartesianOperationDescription {
            kind: d.kind,
            n: d.n,
            axis: d.axis,
            sense: d.sense,
        })
        .collect())
}

/// Computes the exact orbit of face `(hkl)` or direction `[uvw]` under crystal class `key` in its
/// ITC default setting.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `input` is `[0, 0, 0]` or
/// [`ErrorKind::ArithmeticOverflow`] if an orbit component does not fit in `i64`.
pub fn orbit(key: PointGroupKey, input: OrbitInput) -> Result<Vec<OrbitEntry>> {
    orbit_with(key, input, &SettingOptions::default())
}

/// Computes the exact orbit of face `(hkl)` or direction `[uvw]` under crystal class `key` in the
/// setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`, or
/// [`ErrorKind::InvalidInput`] if `input` is `[0, 0, 0]` or
/// [`ErrorKind::ArithmeticOverflow`] if an orbit component does not fit in `i64`.
pub fn orbit_with(
    key: PointGroupKey,
    input: OrbitInput,
    options: &SettingOptions,
) -> Result<Vec<OrbitEntry>> {
    orbit_raw(MagneticPointGroupKey::White(key), input, options)
}

/// Computes the orbit of Cartesian `direction` under a complete list of `operations` within the
/// default direction tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or `operations` do not form a finite group.
pub fn orbit_of(operations: &[CartesianOperation], direction: Vec3) -> Result<Vec<OrbitPole>> {
    orbit_of_with(operations, direction, ToleranceOptions::default())
}

/// Computes the orbit of Cartesian `direction` under a complete list of `operations` within
/// `options.tolerance`.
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
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    orbit_of_poles_raw(&raw, direction, options)
}

/// Computes the site symmetry of `direction` under crystal class `key` in its ITC default setting.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `direction` is zero or non-finite.
pub fn site_symmetry(key: PointGroupKey, direction: DirectionInput) -> Result<SiteSymmetry> {
    site_symmetry_with(key, direction, &DirectionSettingOptions::default())
}

/// Computes the site symmetry of `direction` under crystal class `key` with setting and tolerance
/// `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`,
/// [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or non-finite.
pub fn site_symmetry_with(
    key: PointGroupKey,
    direction: DirectionInput,
    options: &DirectionSettingOptions,
) -> Result<SiteSymmetry> {
    site_symmetry_raw(MagneticPointGroupKey::White(key), direction, options)
}

/// Computes the site symmetry of Cartesian `direction` under a complete list of `operations` within
/// the default direction tolerance.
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

/// Computes the site symmetry of Cartesian `direction` under a complete list of `operations` within
/// `options.tolerance`.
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
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    site_symmetry_of_raw(&raw, direction, options)
}

/// Finds the Wyckoff position of `direction` in crystal class `key` in its ITC default setting.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `direction` is zero or non-finite.
pub fn wyckoff_position(key: PointGroupKey, direction: DirectionInput) -> Result<WyckoffPosition> {
    wyckoff_position_with(key, direction, &DirectionSettingOptions::default())
}

/// Finds the Wyckoff position of `direction` in crystal class `key` with setting and tolerance
/// `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`,
/// [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid, or
/// [`ErrorKind::InvalidInput`] if `direction` is zero or non-finite or matches no Wyckoff position.
pub fn wyckoff_position_with(
    key: PointGroupKey,
    direction: DirectionInput,
    options: &DirectionSettingOptions,
) -> Result<WyckoffPosition> {
    wyckoff_position_raw(key, direction, options)
}

/// Returns all Wyckoff positions of crystal class `key` for directions, in ITA order (general
/// position first), in its ITC default setting.
#[must_use]
pub fn wyckoff_positions(key: PointGroupKey) -> Vec<WyckoffPosition> {
    unwrap_infallible(wyckoff_positions_with(key, &SettingOptions::default()))
}

/// Returns all Wyckoff positions of crystal class `key` in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn wyckoff_positions_with(
    key: PointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<WyckoffPosition>> {
    wyckoff_positions_raw(key, options)
}

/// Returns all basic and limiting crystal forms of crystal class `key` in ITA order, in its ITC
/// default setting.
#[must_use]
pub fn crystal_forms(key: PointGroupKey) -> Vec<CrystalForm> {
    unwrap_infallible(crystal_forms_with(key, &SettingOptions::default()))
}

/// Returns all basic and limiting crystal forms of crystal class `key` in the setting selected by
/// `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`.
pub fn crystal_forms_with(
    key: PointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<CrystalForm>> {
    crystal_forms_raw(key, options)
}

/// Metadata of a named time-even tensor property (`pyroelectric`, `ferroaxial`, `piezoelectric`,
/// `gyrotropic`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TensorProperty {
    /// Tensor specification (without time reversal).
    pub spec: TensorSpec,
    /// Physical quantity the tensor describes.
    pub description: &'static str,
}

/// Returns the [`TensorProperty`] definition for a crystallographic named property.
#[must_use]
pub const fn tensor_property(name: TensorPropertyName) -> TensorProperty {
    let mp = match name {
        TensorPropertyName::Pyroelectric => tensors::MagneticTensorPropertyName::Pyroelectric,
        TensorPropertyName::Ferroaxial => tensors::MagneticTensorPropertyName::Ferroaxial,
        TensorPropertyName::Piezoelectric => tensors::MagneticTensorPropertyName::Piezoelectric,
        TensorPropertyName::Gyrotropic => tensors::MagneticTensorPropertyName::Gyrotropic,
    };
    let raw = mp.raw_spec();
    TensorProperty {
        spec: TensorSpec {
            rank: raw.rank,
            kind: raw.kind,
            intrinsic: raw.intrinsic,
        },
        description: mp.description(),
    }
}

/// All 4 crystallographic named tensor properties with their definitions.
pub const TENSOR_PROPERTIES: [(TensorPropertyName, TensorProperty); 4] = [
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
];

/// Returns `true` if crystal class `key` allows a non-zero tensor for the named property `name`.
#[must_use]
pub fn allows_property(key: PointGroupKey, name: TensorPropertyName) -> bool {
    let mp = match name {
        TensorPropertyName::Pyroelectric => tensors::MagneticTensorPropertyName::Pyroelectric,
        TensorPropertyName::Ferroaxial => tensors::MagneticTensorPropertyName::Ferroaxial,
        TensorPropertyName::Piezoelectric => tensors::MagneticTensorPropertyName::Piezoelectric,
        TensorPropertyName::Gyrotropic => tensors::MagneticTensorPropertyName::Gyrotropic,
    };
    unwrap_infallible(allows_property_raw(MagneticPointGroupKey::White(key), mp))
}

/// Returns all time-even named properties allowed by crystal class `key`, in [`TENSOR_PROPERTY_NAMES`] order.
#[must_use]
pub fn allowed_properties(key: PointGroupKey) -> Vec<TensorPropertyName> {
    unwrap_infallible(allowed_properties_class_raw(MagneticPointGroupKey::White(
        key,
    )))
}

/// Returns `true` if the crystal class generated by `operations` allows `name` within the default
/// operations tolerance.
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

/// Returns `true` if the crystal class generated by `operations` allows `name` within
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
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    allows_property_of_raw(&raw, name.into(), options)
}

/// Returns all time-even named properties allowed by the group generated by `operations` within
/// the default operations tolerance.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if any matrix is non-orthogonal, or
/// [`ErrorKind::InvalidInput`] if `operations` do not close into an exact finite group.
pub fn allowed_properties_of(operations: &[CartesianOperation]) -> Result<Vec<TensorPropertyName>> {
    allowed_properties_of_with(operations, ToleranceOptions::default())
}

/// Returns all time-even named properties allowed by the group generated by `operations` within
/// `options.tolerance`.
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
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
        .collect();
    allowed_properties_class_of_raw(&raw, options)
}

/// Computes the symmetry-reduced form of `tensor` under crystal class `key` in its ITC default
/// setting.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `tensor` has an invalid rank or incompatible intrinsic
/// symmetry.
pub fn tensor_form(key: PointGroupKey, tensor: impl Into<TensorInput>) -> Result<TensorForm> {
    tensor_form_with(key, tensor, &SettingOptions::default())
}

/// Computes the symmetry-reduced form of `tensor` under crystal class `key` in the setting selected
/// by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidKey`] if `options` does not select a valid setting of `key`, or
/// [`ErrorKind::InvalidInput`] if `tensor` has an invalid rank or incompatible intrinsic symmetry.
pub fn tensor_form_with(
    key: PointGroupKey,
    tensor: impl Into<TensorInput>,
    options: &SettingOptions,
) -> Result<TensorForm> {
    let (spec, _) = tensor.into().resolve();
    tensor_form_raw(MagneticPointGroupKey::White(key), spec, options)
}

/// Computes the symmetry-reduced form of `tensor` under the group generated by `operations` within
/// the default operations tolerance.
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

/// Computes the symmetry-reduced form of `tensor` under the group generated by `operations` within
/// `options.tolerance`.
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
    let raw: Vec<operations::RawCartesianOperation> = operations
        .iter()
        .map(|op| operations::RawCartesianOperation::spatial(op.cartesian))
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

/// Contracts `tensor` into Voigt two-index notation with default options (factors must be provided
/// via [`to_voigt_with`] for crystallographic tensors).
///
/// # Errors
///
/// Always returns [`ErrorKind::InvalidInput`] when factors are required (`to_voigt_with`).
pub fn to_voigt(tensor: &[f64], spec: impl Into<TensorInput>) -> Result<VoigtArray> {
    to_voigt_with(tensor, spec, &VoigtOptions::default())
}

/// Contracts `tensor` into Voigt two-index notation using `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if `options.tolerance` is invalid,
/// [`ErrorKind::InvalidInput`] if `spec` lacks a symmetric index pair, `factors` are missing/wrong,
/// or `tensor` violates the intrinsic index symmetry within tolerance, or
/// [`ErrorKind::ArithmeticOverflow`] if a scaled Voigt component overflows `f64`.
pub fn to_voigt_with(
    tensor: &[f64],
    spec: impl Into<TensorInput>,
    options: &VoigtOptions,
) -> Result<VoigtArray> {
    let (raw_spec, prop) = spec.into().resolve();
    to_voigt_raw(tensor, raw_spec, prop, options)
}

/// Expands a Voigt array back into full flat Cartesian `3^rank` tensor components with default
/// options.
///
/// # Errors
///
/// Always returns [`ErrorKind::InvalidInput`] when factors are required (`from_voigt_with`).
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

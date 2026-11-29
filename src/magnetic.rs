//! Magnetic point-group API for all 122 magnetic point groups (types I, II, and III) with
//! time reversal.
//!
//! Functions and types here mirror the crystallographic top-level [`crate`] API, extending point
//! operations with `time_reversal` and [`PointGroupType`].

pub use crate::linalg::{IntMat3, IntVec3, Mat3, Vec3};
pub use crate::tolerances::ToleranceOptions;

pub use crate::VERSION;
pub use crate::cell::{
    CellAngles, HasLatticeMatrix, IsValidCellOptions, LatticeParameters, ResidualOperations,
    angle_between_directions, angle_between_planes, face_normal, is_valid_cell, is_valid_cell_with,
    lattice_from_parameters, lattice_parameters, metric_tensor, reciprocal_basis,
    residual_operations_of, residual_operations_of_with,
};
pub use crate::cell_transformation::{
    BravaisLattice, Cell, CellCentring, CellSetting, LatticeAxes, ORTHORHOMBIC_SETTINGS,
    OrthorhombicSetting, UniqueAxis, cell_transformation,
};
pub use crate::coordinates::magnetic::{
    AffineOperation, CoordinateChange, CoordinateQuantities, TransformedOperation,
    change_of_coordinates, change_of_coordinates_with,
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

pub use crate::point_groups::magnetic::{
    CartesianOperation, CartesianOperationDescription, Operation, OperationDescription,
    POINT_GROUP_KEYS, PointGroup, describe_operations, describe_operations_of,
    describe_operations_of_with, describe_operations_with, find_point_group, find_point_group_with,
    generators, generators_with, is_centrosymmetric_of, is_centrosymmetric_of_with,
    is_enantiomorphic_of, is_enantiomorphic_of_with, is_point_group_key, lattice_basis,
    lattice_basis_with, lattice_systems, operations, operations_with, orbit, orbit_of,
    orbit_of_with, orbit_with, point_group, point_group_of, point_group_of_with, point_groups,
    settings, site_symmetry, site_symmetry_of, site_symmetry_of_with, site_symmetry_with, symbol,
    symbol_with, symmetry_directions, symmetry_directions_with,
};

pub use crate::tensors::magnetic::{
    TENSOR_PROPERTIES, TensorProperty, allowed_properties, allowed_properties_of,
    allowed_properties_of_with, allows_property, allows_property_of, allows_property_of_with,
    from_voigt, from_voigt_with, rotate_tensor, rotate_tensor_with, rotate_tensors,
    rotate_tensors_with, tensor_form, tensor_form_of, tensor_form_of_with, tensor_form_with,
    tensor_property, to_voigt, to_voigt_with,
};

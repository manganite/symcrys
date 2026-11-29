//! Point-group internals and public types shared across crystallographic and magnetic APIs.

pub(crate) mod black_white_data;
pub(crate) mod class_data;
pub(crate) mod class_symbols;
pub(crate) mod core;
pub(crate) mod crystal_forms;
pub(crate) mod crystallographic;
pub mod directions;
pub mod elements;
pub(crate) mod form_rows;
pub(crate) mod form_types;
pub(crate) mod generator_data;
pub(crate) mod identify;
pub mod keys;
pub(crate) mod magnetic;
pub(crate) mod magnetic_symbols;
pub(crate) mod orbits;
pub mod properties;
pub(crate) mod rotations;
pub(crate) mod shubnikov;
pub(crate) mod wyckoff;
pub(crate) mod wyckoff_rows;

pub use core::{
    AxesOptions, PointGroupInSetting, PointGroupType, Setting, SettingOptions, SettingSelector,
    SymbolForm, SymbolOptions,
};
pub use crystal_forms::CrystalForm;
pub use directions::{DirectionInput, DirectionSettingOptions};
pub use elements::{
    Axis, DirectionElements, OperationDescription, OperationKind, SymmetryDirection,
};
pub use form_types::{
    CRYSTAL_FORM_TYPE_KEYS, CRYSTAL_FORM_TYPES, CrystalFormType, CrystalFormTypeKey,
    crystal_form_type,
};
pub use identify::{CartesianAxis, CartesianOperationDescription, IdentifiedPointGroup};
pub use keys::{POINT_GROUP_KEYS, PointGroupKey};
pub use orbits::{DirectionOrbitEntry, FaceOrbitEntry, OrbitEntry, OrbitInput, OrbitPole};
pub use properties::holohedry;
pub use wyckoff::WyckoffPosition;

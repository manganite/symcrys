//! Point-group internals and public types shared across crystallographic and magnetic APIs.

pub(crate) mod black_white_data;
pub(crate) mod class_data;
pub(crate) mod class_symbols;
pub(crate) mod core;
pub mod directions;
pub mod elements;
pub(crate) mod generator_data;
pub mod keys;
pub(crate) mod magnetic_symbols;
pub mod properties;
pub(crate) mod rotations;
pub(crate) mod shubnikov;

pub use core::{
    AxesOptions, PointGroupInSetting, PointGroupType, Setting, SettingOptions, SettingSelector,
    SymbolForm, SymbolOptions,
};
pub use directions::DirectionInput;
pub use elements::{
    Axis, DirectionElements, OperationDescription, OperationKind, SymmetryDirection,
};
pub use keys::{POINT_GROUP_KEYS, PointGroupKey};
pub use properties::holohedry;

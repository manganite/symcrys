//! Property tensors, Voigt notation, and named physical tensor properties.

pub(crate) mod crystallographic;
pub(crate) mod magnetic;
pub(crate) mod property_table;
pub(crate) mod row_echelon;
pub(crate) mod tensor_form;
pub(crate) mod tensor_properties;
pub(crate) mod voigt;

pub use property_table::{
    MAGNETIC_TENSOR_PROPERTY_NAMES, MagneticTensorPropertyName, TENSOR_PROPERTY_NAMES,
    TensorPropertyName,
};
pub use tensor_form::{
    IntrinsicSymmetry, MagneticTensorInput, MagneticTensorSpec, RotationInput, TensorForm,
    TensorInput, TensorKind, TensorSpec, TimeParity,
};
pub use voigt::{VoigtArray, VoigtFactor, VoigtOptions};

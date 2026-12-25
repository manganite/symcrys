//! The forms of property tensors under a group: which Cartesian components a tensor of a given
//! kind may have and how they depend on each other (`docs/process/conventions.md`, "Tensors"), and
//! the named properties whose allowance is the question.

mod classes;
mod form;
mod orbits;
mod property;
mod spec;
mod value;
mod voigt;

pub use classes::ComponentClass;
pub use form::TensorForm;
pub(crate) use form::{Forms, TensorFamily, family};
pub use property::{MagneticTensorProperty, TensorProperty};
pub use spec::{
    IntrinsicSymmetry, MagneticTensorSpec, TensorKind, TensorRank, TensorSpec, TimeParity,
};
pub use value::Tensor;
pub use voigt::{Voigt, VoigtFactor};

#[cfg(test)]
mod tests;

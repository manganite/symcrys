//! The forms of property tensors under a group: which Cartesian components a tensor of a given
//! kind may have and how they depend on each other (symcrys `docs/conventions.md`, "Tensors"), and
//! the named properties whose allowance is the question.

mod form;
mod property;
mod spec;

pub use form::TensorForm;
pub use property::{MagneticTensorProperty, TensorProperty};
pub use spec::{
    IntrinsicSymmetry, MagneticTensorSpec, TensorKind, TensorRank, TensorSpec, TimeParity,
};

#[cfg(test)]
mod tests;

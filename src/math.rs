//! Numbers, matrices and vectors: exact rationals, integer, rational and floating-point matrices
//! and vectors of any small dimension, checked arithmetic, normal forms of integer matrices, the
//! reduction of lattice bases, and the validated tolerances of comparisons.

pub(crate) mod exact;
mod float;
pub(crate) mod fraction;
pub(crate) mod integer;
pub(crate) mod matrix;
pub(crate) mod normal_form;
pub(crate) mod rational;
pub(crate) mod reduction;
pub(crate) mod root3;
pub(crate) mod trig;
pub(crate) mod wide;

pub(crate) use float::{Ext, dot_ext, ext, mean, transform_tensor, unit_and_norm_ext, unit_ext};

pub use matrix::{Matrix, Real, Scalar, Vector};
pub use rational::Rational;

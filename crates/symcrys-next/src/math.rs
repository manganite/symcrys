//! Numbers, matrices and vectors: exact rationals, integer, rational and floating-point matrices
//! and vectors of any small dimension, checked arithmetic, normal forms of integer matrices, and the
//! validated tolerances of comparisons.

mod float;
pub mod matrix;
pub mod rational;
mod wide;

pub use matrix::{Matrix, Scalar, Vector};
pub use rational::Rational;

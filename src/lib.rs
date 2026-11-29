//! Crystallographic symmetry calculations following the _International Tables for Crystallography_ (ITC).
//!
//! `symcrys` provides point-group, magnetic point-group, plane-group, coordinate-transformation,
//! and property-tensor calculations with minimal stored generator data and zero required runtime
//! dependencies.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod error;
pub mod tolerances;

/// Crate version from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use error::{ErrorKind, Result, SymcrysError};
pub use tolerances::{EPSILON, ToleranceKind, ToleranceOptions};

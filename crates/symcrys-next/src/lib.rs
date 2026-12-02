//! Crystallographic symmetry following the _International Tables for Crystallography_ (ITC): the
//! new implementation of the crate `symcrys`, on one exact core for every family of groups.
//!
//! The layers depend on the ones above them in this list only:
//!
//! - [`math`]: exact and floating-point numbers, matrices and vectors, checked arithmetic;
//! - [`lattice`]: lattices, cells, indices, changes of basis and origin;
//! - [`op`]: symmetry operations in one, two and three dimensions, with or without translation
//!   and time reversal;
//! - [`group`]: finite groups and groups modulo a lattice of translations;
//! - [`catalogue`]: the groups ITC tabulates, from their generators;
//! - [`analysis`]: site symmetry, orbits, Wyckoff positions, forms, descriptions, asymmetric
//!   units, identification;
//! - [`cartesian`]: operations given as Cartesian matrices, and the Cartesian operations of the
//!   settings of the catalogue;
//! - [`tensor`]: the forms of property tensors;
//! - [`notation`]: reading and writing symbols.
//!
//! Every fallible operation returns [`Result`], whose [`Error`] names what went wrong.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod analysis;
pub mod cartesian;
pub mod catalogue;
pub mod error;
pub mod group;
pub mod lattice;
pub mod math;
pub mod notation;
pub mod op;
pub mod tensor;
pub mod tolerances;

pub use error::{ConventionalDefect, Error, GroupDefect, Result, ToleranceDefect};

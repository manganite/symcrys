//! The 122 magnetic point groups (ITC Vol. D Table 1.2.6.12, p. 66): the white groups, which are
//! the crystal classes, the grey groups, which hold time reversal itself, and the black-and-white
//! groups, in which it is combined with half of the operations.
//!
//! A key reads as the surface of a family reads it: `32` is the white group of the crystal class
//! `32`, and a crystal without magnetic order has the grey group `321'`. The groups have the
//! questions of the crystal classes, with the same names; what they share with the crystal classes
//! (operations with their time reversal, indices, lattices, Cartesian operations, tensors) is at
//! the root of the crate. Here are the groups and the tensor specifications and properties with a
//! time parity, which they and a caller's group with time reversal ask for.
//!
//! ```
//! use symcrys_next::magnetic::MagneticPointGroup;
//!
//! let group: MagneticPointGroup = "4/m'm'm'".parse()?;
//! assert_eq!(group.order(), 16);
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::catalogue::{BlackWhitePointGroup, MagneticPointGroup};
pub use crate::tensor::{MagneticTensorProperty, MagneticTensorSpec, TimeParity};

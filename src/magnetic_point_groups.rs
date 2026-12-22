//! The 122 magnetic point groups: the white groups, which are the crystal classes, the grey groups,
//! which hold time reversal itself, and the black-and-white groups, in which it is combined with
//! half of the operations.
//!
//! `32` is here the white group of the crystal class `32`, one symmetry that a magnetically ordered
//! crystal can have; a crystal without magnetic order has the grey group `321'`.
//!
//! Their crystal systems and axes are those of the [`crystal_classes`](crate::crystal_classes),
//! their results types of the crate root, as for the crystal classes.
//!
//! ```
//! use symcrys::magnetic_point_groups::MagneticPointGroup;
//!
//! let group: MagneticPointGroup = "4/m'm'm'".parse()?;
//! assert_eq!(group.order(), 16);
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::{BlackWhitePointGroup, MagneticPointGroup};

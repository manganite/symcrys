//! The 17 plane groups, the space groups of the plane.
//!
//! Their point groups are the [`plane_point_groups`](crate::plane_point_groups), their operations,
//! Wyckoff positions, symmetry elements and other results types of the crate root; a list of
//! operations of your own is an [`AffineGroup<2>`](crate::AffineGroup).
//!
//! ```
//! use symcrys::plane_groups::PlaneGroup;
//!
//! let p2mg: PlaneGroup = "pmg".parse()?;
//! assert_eq!(p2mg.standard_setting().symbol(), "p2mg");
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::PlaneGroup;

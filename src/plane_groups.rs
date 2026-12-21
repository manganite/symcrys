//! The 17 plane groups (ITA 2016 Chapter 2.2, pp. 176–192). Their point groups are the plane
//! point groups ([`plane_point_groups`](crate::plane_point_groups)), and their results (Wyckoff
//! positions, site symmetries, orbits, descriptions of operations, symmetry elements, Wyckoff
//! distances, asymmetric units) are the types of the crate root; a caller's group of operations of
//! the plane is an [`AffineGroup<2>`](crate::AffineGroup).
//!
//! ```
//! use symcrys::plane_groups::PlaneGroup;
//!
//! let p2mg: PlaneGroup = "pmg".parse()?;
//! assert_eq!(p2mg.standard_setting().symbol(), "p2mg");
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::PlaneGroup;

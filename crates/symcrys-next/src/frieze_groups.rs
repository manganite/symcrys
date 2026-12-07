//! The 7 frieze groups (ITC Vol. E, 2nd ed., 2010, Part 2, pp. 32–38): groups of two dimensions
//! whose translations are those of a line, ℤa, in the one setting the tables print, (ab). Their
//! point groups are settings of the plane point groups
//! ([`plane_point_groups`](crate::plane_point_groups)), and their results (Wyckoff positions, site
//! symmetries, orbits, descriptions of operations, Wyckoff distances, asymmetric units) are the
//! types of the crate root, as those of the plane groups are.
//!
//! ```
//! use symcrys_next::frieze_groups::FriezeGroup;
//!
//! let p2mg: FriezeGroup = "p2mg".parse()?;
//! assert_eq!(p2mg.default_setting().wyckoff_positions().len(), 3);
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::catalogue::FriezeGroup;

//! The 7 frieze groups, the symmetry groups of patterns of the plane that repeat along one
//! direction only.
//!
//! Their point groups are settings of the [`plane_point_groups`](crate::plane_point_groups), their
//! operations, Wyckoff positions and other results types of the crate root, as for the plane
//! groups.
//!
//! ```
//! use symcrys::frieze_groups::FriezeGroup;
//!
//! let p2mg: FriezeGroup = "p2mg".parse()?;
//! assert_eq!(p2mg.standard_setting().wyckoff_positions().len(), 3);
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::FriezeGroup;

//! The 2 line groups, the space groups of one dimension, `p1` and `pm` ≡ `p-1` (ITA 2016
//! § 2.1.3.16, p. 172), in the one setting each has. Their point groups are those of
//! [`line_point_groups`](crate::line_point_groups); the site symmetry and orbits of their points
//! are those of an [`AffineGroup`](crate::AffineGroup) of their operations.
//!
//! ```
//! use symcrys_next::line_groups::LineGroup;
//! use symcrys_next::line_point_groups::LinePointGroup;
//!
//! let pm: LineGroup = "pm".parse()?;
//! assert_eq!(pm.default_setting().point_group().key(), LinePointGroup::M);
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::catalogue::LineGroup;

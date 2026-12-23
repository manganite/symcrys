//! The 2 line groups, the space groups of the line: `p1`, with translations only, and `pm`, with
//! reflections as well.
//!
//! Their point groups are the [`line_point_groups`](crate::line_point_groups), their operations,
//! Wyckoff positions and other results types of the crate root, as for the plane groups.
//!
//! ```
//! use symcrys::line_groups::LineGroup;
//! use symcrys::line_point_groups::LinePointGroup;
//!
//! let pm: LineGroup = "pm".parse()?;
//! assert_eq!(pm.standard_setting().point_group().key(), LinePointGroup::M);
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::LineGroup;

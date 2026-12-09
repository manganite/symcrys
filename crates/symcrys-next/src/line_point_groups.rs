//! The 2 point groups of one dimension, `1` and `m` ≡ `-1` (ITA 2016 § 2.1.3.16, p. 172), with
//! the kinds of crystal forms of one dimension, the pedion and the pinacoid. One dimension has one
//! crystal family, one crystal system and one Bravais lattice, which need no name. Their results
//! (operations, Wyckoff positions, site symmetries, orbits, crystal forms, descriptions of
//! operations) are the generic types of the crate root.
//!
//! ```
//! use symcrys_next::line_point_groups::LinePointGroup;
//!
//! let m: LinePointGroup = "m".parse()?;
//! assert_eq!(m.default_setting().operations().len(), 2);
//! assert_eq!("-1".parse::<LinePointGroup>()?, m);
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::catalogue::{LineCrystalFormType, LinePointGroup};

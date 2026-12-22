//! The 2 point groups of the line, `1` and `m`, with their types of crystal form, the pedion and
//! the pinacoid. The line has one crystal system, one crystal family and one Bravais lattice, which
//! have no name.
//!
//! Their operations, Wyckoff positions, orbits and the other results are types of the crate root
//! ([`Setting`](crate::Setting), [`WyckoffPosition`](crate::WyckoffPosition), …).
//!
//! ```
//! use symcrys::line_point_groups::LinePointGroup;
//!
//! let m: LinePointGroup = "m".parse()?;
//! assert_eq!(m.standard_setting().operations().len(), 2);
//! assert_eq!("-1".parse::<LinePointGroup>()?, m);
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::{LineCrystalFormType, LinePointGroup};

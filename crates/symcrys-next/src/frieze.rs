//! The 7 frieze groups (ITC Vol. E, 2nd ed., 2010, Part 2, pp. 32–38): two-dimensional groups whose
//! translations are those of a line, ℤa, in the one setting the tables print, (ab). Their results
//! (Wyckoff positions, site symmetries, orbits, descriptions of operations, asymmetric units) are
//! the types of the crate root, generic in the dimension, as those of the plane groups are; their
//! Wyckoff distances are those of the plane groups,
//! [`plane::WyckoffDistance`](crate::plane::WyckoffDistance) with the options
//! [`plane::WyckoffDistanceOptions`](crate::plane::WyckoffDistanceOptions).
//!
//! ```
//! use symcrys_next::frieze::FriezeGroup;
//!
//! let p2mg: FriezeGroup = "p2mg".parse()?;
//! assert_eq!(p2mg.default_setting().wyckoff_positions().len(), 3);
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::catalogue::FriezeGroup;

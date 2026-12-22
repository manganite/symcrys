//! The 10 plane point groups, the crystallographic point groups of the plane, with what classifies
//! them: the crystal systems, the crystal families and the types of edge form of the plane. The
//! lattices of the plane are in [`lattices`](crate::lattices).
//!
//! Their operations, Wyckoff positions, orbits and the other results are types of the crate root
//! ([`Setting`](crate::Setting), [`WyckoffPosition`](crate::WyckoffPosition), …).
//!
//! ```
//! use symcrys::plane_point_groups::PlanePointGroup;
//!
//! let group: PlanePointGroup = "4mm".parse()?;
//! assert_eq!(group.standard_setting().operations().len(), 8);
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::{
    PlaneCrystalFamily, PlaneCrystalFormType, PlaneCrystalSystem, PlanePointGroup,
};

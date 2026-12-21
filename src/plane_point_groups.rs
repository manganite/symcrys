//! The 10 plane point groups, the point groups of two dimensions (ITA 2016 Table 3.2.3.1, pp.
//! 742–744), with what classifies them: crystal systems, crystal families and the types of edge
//! forms. The lattices of the plane (lattice systems, the 5 Bravais lattices, the parameters of a
//! cell) are in [`lattices`](crate::lattices). Their results (operations, Wyckoff positions, site
//! symmetries, orbits, crystal forms, descriptions of operations) are the generic types of the
//! crate root.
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

//! The 17 plane groups and the 10 plane point groups (ITA 2016 Chapter 2.2, pp. 176–192, and Table
//! 3.2.3.1, pp. 742–744), and the types only the plane has: crystal systems, Bravais lattices, cell
//! parameters, crystal form types and coordinate doublets of the plane, symmetry elements, Wyckoff
//! distances. Their other results (Wyckoff
//! positions, site symmetries, orbits, descriptions of operations, asymmetric units) are the types
//! of the crate root, generic in the dimension; a caller's group of operations of the plane is an
//! [`AffineGroup<2>`](crate::AffineGroup).
//!
//! ```
//! use symcrys_next::plane::PlaneGroup;
//!
//! let p2mg: PlaneGroup = "pmg".parse()?;
//! assert_eq!(p2mg.default_setting().symbol(), "p2mg");
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::analysis::{
    LineKind, PlaneSymmetryElements, RotationPoint, SymmetryLine, WyckoffDistance,
    WyckoffDistanceOptions,
};
pub use crate::catalogue::{PlaneCrystalFormType, PlaneCrystalSystem, PlaneGroup, PlanePointGroup};
pub use crate::lattice::{CoordinateDoublet, PlaneBravaisLattice, PlaneCellParameters};

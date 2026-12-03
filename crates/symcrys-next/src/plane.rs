//! The 17 plane groups and the 10 plane point groups (ITA 2016 Chapter 2.2 and Table 3.2.3.1), and
//! the types of every two-dimensional analysis, which the frieze groups ([`crate::frieze`]) share:
//! Wyckoff positions, site symmetries and orbits of points, descriptions of affine operations,
//! asymmetric units, symmetry elements, Wyckoff distances, and a caller's group of operations of
//! the plane.
//!
//! ```
//! use symcrys_next::plane::PlaneGroup;
//!
//! let p2mg: PlaneGroup = "pmg".parse()?;
//! assert_eq!(p2mg.default_setting().symbol(), "p2mg");
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::analysis::{
    AffineIdentified, AffineOperationDescription, AffineOperationKind, AffineSiteSymmetry,
    AffineWyckoffPosition, AsymmetricUnit, Inequality, LineKind, PlaneSymmetryElements, Point,
    RotationPoint, SymmetryLine, WyckoffDistance, WyckoffDistanceOptions,
};
pub use crate::catalogue::{PlaneCrystalFormType, PlaneCrystalSystem, PlaneGroup, PlanePointGroup};
pub use crate::group::AffineGroup;
pub use crate::lattice::{CoordinateDoublet, PlaneBravaisLattice, PlaneCellParameters};

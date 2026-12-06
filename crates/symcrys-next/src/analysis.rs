//! Questions asked of a group: site symmetry, orbits, Wyckoff positions, crystal forms, descriptions
//! of operations, symmetry directions, the asymmetric unit, the identification of a group, and the
//! operations that keep the metric of a cell.

pub(crate) mod asymmetric_unit;
pub(crate) mod classification;
pub(crate) mod descriptions;
pub(crate) mod distances;
pub(crate) mod elements;
pub(crate) mod forms;
pub(crate) mod identification;
pub(crate) mod orbits;
pub(crate) mod residual;
mod symmetry_elements;
pub(crate) mod wyckoff;

pub use asymmetric_unit::{AsymmetricUnit, Inequality};
pub use descriptions::{
    AffineOperationDescription, AffineOperationKind, DirectionElements, OperationDescription,
    OperationKind, Sense, SymmetryPosition,
};
pub use distances::{WyckoffDistance, WyckoffDistanceOptions};
pub use elements::lattice_symmetry_directions;
pub use forms::{CrystalForm, HhlCondition};
pub use identification::{AffineIdentified, LinearIdentified};
pub use orbits::{
    AffineOrbitEntry, AffineSiteSymmetry, Direction, OrbitEntry, Point, Site, SiteSymmetry,
};
pub use residual::residual_operations_of;
pub use symmetry_elements::{LineKind, PlaneSymmetryElements, RotationPoint, SymmetryLine};
pub use wyckoff::{AffineWyckoffPosition, WyckoffPosition};

//! Questions asked of a group: site symmetry, orbits, Wyckoff positions, crystal forms, descriptions
//! of operations, symmetry directions, the identification of a group, and the operations that keep
//! the metric of a cell.

pub mod descriptions;
pub(crate) mod elements;
pub mod forms;
pub mod orbits;
pub mod residual;
pub mod wyckoff;

pub use descriptions::{
    AffineOperationDescription, AffineOperationKind, DirectionElements, OperationDescription,
    OperationKind, Sense, SymmetryPosition,
};
pub use elements::lattice_symmetry_directions;
pub use forms::{CrystalForm, HhlCondition};
pub use orbits::{Direction, OrbitEntry, SiteSymmetry};
pub use residual::residual_operations_of;
pub use wyckoff::WyckoffPosition;

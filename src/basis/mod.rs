//! Bases and cells, and coordinates in them: validated lattice bases with their metric and
//! reciprocal basis, the Bravais lattices and their cells, cell parameters and their restrictions,
//! Miller and Bravais–Miller indices, angles, and exact changes of basis and origin. The lattice
//! items are public in the module [`lattices`](crate::lattices), the coordinates, indices and
//! changes of coordinates at the crate root.

mod cell;
mod cells;
mod change;
mod coordinates;
mod direction_letters;
pub(crate) mod linear_forms;
mod restrictions;
mod vectors;

pub use cell::{CellAngles, CellParameters, LatticeBasis, PlaneCellParameters};
pub use cells::{
    BodyCentredTetragonalCell, BravaisLattice, CellChoice, CentredCubicCell,
    CentredOrthorhombicCell, HexagonalCell, LatticeCell, MonoclinicCell, OrthorhombicSetting,
    PlaneBravaisLattice, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis,
};
pub use change::CoordinateChange;
pub use coordinates::Coordinates;
pub use direction_letters::SymbolicDirection;
pub use restrictions::{CellAngle, CellParameter, CellRestrictions};
pub(crate) use restrictions::{invariant_sum, restrictions_of};
pub(crate) mod indices;

pub use indices::{Hkl, Uvw};
pub use vectors::{DirectVector, ReciprocalVector};

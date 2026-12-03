//! Lattices and cells: validated bases with their metric and reciprocal basis, cell parameters,
//! Miller and Miller–Bravais indices, angles, and exact changes of basis and origin.

mod cell;
mod cells;
pub(crate) use cells::{Change, rhombohedral_change};
mod change;
mod coordinates;
mod restrictions;

pub use cell::{CellAngles, CellParameters, Lattice, PlaneCellParameters};
pub use cells::{
    BodyCentredTetragonalCell, BravaisLattice, CellChoice, CentredCubicCell,
    CentredOrthorhombicCell, HexagonalCell, LatticeCell, MonoclinicCell, OrthorhombicSetting,
    PlaneBravaisLattice, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis, cell_transformation,
};
pub use change::{CoordinateChange, OriginShift};
pub use coordinates::{CoordinateDoublet, CoordinateTriplet, Coordinates};
pub use restrictions::{CellAngle, CellParameter, CellRestrictions};
pub(crate) mod indices;

pub use indices::{Hkl, Uvw};

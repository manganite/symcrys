//! Lattices and cells: validated bases with their metric and reciprocal basis, cell parameters,
//! Miller and Miller–Bravais indices, angles, and exact changes of basis and origin.

mod cell;
mod cells;
pub(crate) use cells::{Change, rhombohedral_change};
mod change;
mod coordinates;

pub use cell::{
    CellAngles, CellParameter, CellParameters, CellRestrictions, Lattice, PlaneCellParameters,
};
pub use cells::{
    BodyCentredTetragonalCell, BravaisLattice, CellChoice, CentredCubicCell,
    CentredOrthorhombicCell, HexagonalCell, LatticeCell, MonoclinicCell, OrthorhombicSetting,
    PlaneBravaisLattice, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis, cell_transformation,
};
pub use change::{CoordinateChange, OriginShift};
pub use coordinates::{CoordinateDoublet, CoordinateTriplet, Coordinates};
pub mod indices;

pub use indices::{Hkl, Uvw};

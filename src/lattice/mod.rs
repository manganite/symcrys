//! Lattices and cells: validated bases with their metric and reciprocal basis, cell parameters,
//! Miller and Miller–Bravais indices, angles, and exact changes of basis and origin.

mod cell;
mod cells;
mod change;
mod coordinates;
mod restrictions;
mod vectors;

pub use cell::{CellAngles, CellParameters, Lattice, PlaneCellParameters};
pub use cells::{
    BodyCentredTetragonalCell, BravaisLattice, CellChoice, CentredCubicCell,
    CentredOrthorhombicCell, HexagonalCell, LatticeCell, MonoclinicCell, OrthorhombicSetting,
    PlaneBravaisLattice, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis,
};
pub use change::CoordinateChange;
pub use coordinates::Coordinates;
pub(crate) use coordinates::{MOMENT_LETTERS, POINT_LETTERS, read_forms, write_forms};
pub use restrictions::{CellAngle, CellParameter, CellRestrictions};
pub(crate) use restrictions::{invariant_sum, restrictions_of};
pub(crate) mod indices;

pub use indices::{Hkl, Uvw};
pub use vectors::{DirectVector, ReciprocalVector};

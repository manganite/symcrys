//! Lattices and cells: validated bases with their metric and reciprocal basis, cell parameters,
//! Miller and Miller–Bravais indices, angles, and exact changes of basis and origin.

mod cell;

pub use cell::{CellAngles, CellParameters, Lattice, PlaneCellParameters};
pub mod indices;

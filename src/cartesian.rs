//! Operations of N dimensions given as Cartesian matrices: closed and made exact once, then answered
//! exactly when they form a crystallographic group and through a Cartesian group made exact
//! otherwise. Their description, the group made exact, the site symmetry and orbits of directions
//! the tensor forms and the identification with a setting of the catalogue hold in every
//! dimension.
//!
//! Some questions of the group made exact are answered in floating point, without identifying it:
//! the fixed spaces of its operations by projectors (the site symmetry of directions), and whether
//! it is centrosymmetric, polar or enantiomorphic. The exact engines take integer matrices, and
//! Cartesian operations become integer matrices only in a lattice basis, which the identification
//! finds; identifying the group for each such question would cost more than the question.

mod directions;
mod exact_group;
mod frame;
mod group;
mod operation;
mod orthogonal;
mod sites;

#[cfg(test)]
pub(crate) use frame::cartesian_operations_in;
pub(crate) use frame::{Basis, changed, exact_metric, hexagonal, orthonormal, to_matrix};
pub use group::{CartesianGroup, CartesianIdentified};
pub(crate) use operation::is_proper;
pub use operation::{CartesianOp, CartesianOperationDescription};
pub use orthogonal::OrthogonalMatrix;
pub(crate) use sites::{CartesianFamily, CartesianSetting};

#[cfg(test)]
pub(crate) mod tests;

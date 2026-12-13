//! Operations of N dimensions given as Cartesian matrices: closed and idealised once, then answered
//! exactly when they form a crystallographic group and through an idealised Cartesian group
//! otherwise. Their description, the group made exact, the site symmetry and orbits of directions
//! the tensor forms and the identification with a setting of the catalogue hold in every
//! dimension.

mod directions;
mod frame;
mod group;
mod ideal;
mod operation;
mod orthogonal;
mod sites;

#[cfg(test)]
pub(crate) use frame::cartesian_operations_in;
pub(crate) use frame::{Basis, changed, hexagonal, orthonormal};
pub use group::{CartesianGroup, CartesianIdentified};
pub(crate) use operation::is_proper;
pub use operation::{CartesianOp, CartesianOperationDescription};
pub use orthogonal::OrthogonalMatrix;
pub(crate) use sites::CartesianFamily;

#[cfg(test)]
pub(crate) mod tests;

//! Operations of N dimensions given as Cartesian matrices: closed and idealised once, then answered
//! exactly when they form a crystallographic group and through an idealised Cartesian group
//! otherwise. Their description, the group made exact, the site symmetry and orbits of directions
//! the tensor forms and the identification with a setting of the catalogue hold in every
//! dimension.
//!
//! A caller's group is answered in floating point without being identified first: the fixed
//! spaces of its operations by projectors (the site symmetry of directions), and whether it is
//! centrosymmetric, polar or enantiomorphic, from its operations made exact. The exact engines
//! take integer matrices in the basis of a setting of the catalogue, which only the
//! identification gives; identifying the group on every such call would cost more than the
//! question, about a millisecond for m-3m.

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

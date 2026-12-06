//! Operations of N dimensions given as Cartesian matrices: closed and idealised once, then answered
//! exactly when they form a crystallographic group and through an idealised Cartesian group
//! otherwise. Their description, the group made exact, the site symmetry and orbits of directions
//! and the tensor forms hold in every dimension; the identification with a setting of the
//! catalogue is that of the point groups of three dimensions.

mod directions;
mod frame;
mod group;
mod ideal;
mod operation;
mod orthogonal;
mod sites;

pub use directions::{CartesianOrbitEntry, CartesianSiteSymmetry};
pub use group::{CartesianGroup, Identified};
pub(crate) use operation::is_proper;
pub use operation::{CartesianOp, CartesianOperationDescription};
pub use orthogonal::OrthogonalMatrix;
pub(crate) use sites::CartesianFamily;

#[cfg(test)]
mod tests;

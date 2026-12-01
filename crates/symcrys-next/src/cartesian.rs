//! Operations given as Cartesian matrices: closed and idealised once, then answered exactly when
//! they form a crystallographic group and through an idealised Cartesian group otherwise.

mod directions;
mod frame;
mod group;
mod ideal;
mod operation;
mod orthogonal;

pub use directions::{CartesianOrbitEntry, CartesianSiteSymmetry};
pub(crate) use group::MEMO_SLOTS;
pub use group::{CartesianGroup, Identified};
pub(crate) use operation::det;
pub use operation::{CartesianOp, CartesianOperationDescription};
pub use orthogonal::OrthogonalMatrix;

#[cfg(test)]
mod tests;

//! Operations given as Cartesian matrices: closed and idealised once, then answered exactly when
//! they form a crystallographic group and through an idealised Cartesian group otherwise.

mod frame;
mod group;
mod ideal;
mod operation;

pub use group::{CartesianGroup, Identified};
pub use operation::{CartesianOp, CartesianOperationDescription};

#[cfg(test)]
mod tests;

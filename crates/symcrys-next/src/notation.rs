//! Reading and writing symbols: Hermann–Mauguin, Schoenflies, Shubnikov and Seitz symbols, and
//! coordinate triplets.

mod descriptions;
mod forms;
mod frieze;
mod plane;
mod reading;
pub(crate) mod shubnikov;
pub(crate) mod symbols;
mod tensor;

pub(crate) use reading::{Family, settings_named};

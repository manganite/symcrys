//! Reading and writing symbols: Hermann–Mauguin, Schoenflies, Shubnikov and Seitz symbols, and
//! coordinate triplets.

mod descriptions;
mod forms;
mod frieze;
mod plane;
mod point;
mod reading;

pub(crate) use reading::settings_named;
mod tensor;

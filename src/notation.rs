//! Reading and writing symbols (Hermann–Mauguin, Schoenflies, Shubnikov and Seitz symbols),
//! coordinate triplets and the names of the vocabulary.

mod descriptions;
pub(crate) mod names;
pub(crate) mod reading;
pub(crate) mod shubnikov;
pub(crate) mod symbols;
mod tensor;

pub(crate) use reading::settings_named;

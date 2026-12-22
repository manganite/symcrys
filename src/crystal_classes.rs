//! The 32 crystal classes, the crystallographic point groups of space, with what classifies them:
//! the crystal systems, the crystal families and the types of crystal form. The lattices on which
//! they act are in [`lattices`](crate::lattices).
//!
//! Their operations, Wyckoff positions, orbits and the other results are types of the crate root
//! ([`Setting`](crate::Setting), [`WyckoffPosition`](crate::WyckoffPosition), …).
//!
//! ```
//! use symcrys::Uvw;
//! use symcrys::crystal_classes::CrystalClass;
//!
//! let class: CrystalClass = "m-3m".parse()?;
//! assert_eq!(class.order(), 48);
//! let site = class.standard_setting().site_symmetry(Uvw([1, 1, 0]))?;
//! assert_eq!(site.multiplicity, 12);
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::catalogue::{
    AxesChoice, CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem, Eigensymmetry,
    HhlCondition,
};

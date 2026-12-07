//! The 32 crystal classes, the point groups of three dimensions without time reversal (ITA 2016
//! Table 3.2.3.2, pp. 745–769), with the vocabulary of three dimensions: crystal systems, crystal
//! families, lattice systems, the axes of a trigonal setting and the kinds of crystal forms with
//! their eigensymmetries. Their results (operations, Wyckoff positions, site symmetries, orbits,
//! crystal forms, descriptions of operations, Cartesian operations, tensor forms) are the generic
//! types of the crate root.
//!
//! ```
//! use symcrys_next::Uvw;
//! use symcrys_next::crystal_classes::CrystalClass;
//!
//! let class: CrystalClass = "m-3m".parse()?;
//! assert_eq!(class.order(), 48);
//! let site = class.default_setting().site_symmetry(Uvw([1, 1, 0]))?;
//! assert_eq!(site.multiplicity, 12);
//! # Ok::<(), symcrys_next::Error>(())
//! ```

pub use crate::catalogue::{
    CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem, Eigensymmetry, LatticeAxes,
    LatticeSystem,
};

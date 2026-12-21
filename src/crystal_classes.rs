//! The 32 crystal classes, the point groups of three dimensions without time reversal (ITA 2016
//! Table 3.2.3.2, pp. 745–769), with what classifies them: crystal systems and crystal families,
//! the choices of a setting beyond its symbol, and the types of crystal forms with their
//! eigensymmetries. The lattices on which they act (lattice systems, Bravais lattices, cells and
//! their parameters, axial systems) are in [`lattices`](crate::lattices). Their results
//! (operations, Wyckoff positions, site symmetries, orbits, crystal forms, descriptions of
//! operations, Cartesian operations, tensor forms) are the generic types of the crate root.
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

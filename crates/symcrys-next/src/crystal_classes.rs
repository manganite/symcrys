//! The 32 crystal classes, the point groups of three dimensions without time reversal (ITA 2016
//! Table 3.2.3.2, pp. 745–769), with the vocabulary of three dimensions: crystal systems, crystal
//! families, lattice systems, the axes of a trigonal or hexagonal setting and the choices of a
//! setting beyond its symbol, the kinds of crystal forms with their eigensymmetries, the 14 Bravais lattices with their cells and the changes between them, and the
//! parameters of a cell. Their results (operations, Wyckoff positions, site symmetries, orbits,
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
    AxesChoice, CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem, Eigensymmetry,
    HhlCondition, LatticeAxes, LatticeSystem,
};
pub use crate::lattice::{
    BodyCentredTetragonalCell, BravaisLattice, CellAngles, CellChoice, CellParameters,
    CentredCubicCell, CentredOrthorhombicCell, HexagonalCell, LatticeCell, MonoclinicCell,
    OrthorhombicSetting, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis, cell_transformation,
};

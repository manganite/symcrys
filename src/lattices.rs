//! Lattices in one, two and three dimensions: the parameters of a cell, the basis of a lattice in
//! Cartesian coordinates, the Bravais lattices with their cells, and the lattice systems.
//!
//! - [`CellParameters`], [`PlaneCellParameters`] and [`CellAngles`] hold the parameters of a cell;
//!   [`CellRestrictions`] says which of them a point group in a setting fixes, each named by a
//!   [`CellParameter`] or a [`CellAngle`].
//! - [`LatticeBasis`] answers the metric tensor, the reciprocal basis, the vectors and angles of
//!   directions and faces, and which operations are symmetries of the lattice.
//! - [`BravaisLattice`] and [`PlaneBravaisLattice`] are the Bravais lattices, [`LatticeSystem`] and
//!   [`PlaneLatticeSystem`] their systems by point symmetry.
//! - [`LatticeCell`] is a cell of a Bravais lattice of space, with the change of coordinates to
//!   another cell of it; [`MonoclinicCell`], [`CentredOrthorhombicCell`],
//!   [`PrimitiveTetragonalCell`], [`BodyCentredTetragonalCell`], [`HexagonalCell`],
//!   [`RhombohedralCell`] and [`CentredCubicCell`] are the cells of each kind of lattice,
//!   [`UniqueAxis`], [`CellChoice`], [`OrthorhombicSetting`], [`RhombohedralSetting`] and
//!   [`TripleHexagonalCell`] the choices that name them.
//! - [`AxialSystem`] names the axes of a setting of a trigonal or hexagonal group.
//!
//! The crystal systems and crystal families, which classify point groups, are in
//! [`crystal_classes`](crate::crystal_classes) and
//! [`plane_point_groups`](crate::plane_point_groups). The conventions of the lattices, each with
//! its source, are stated in `docs/conventions.md`, "Classifications", "Changes of coordinates"
//! (the cells), "Cartesian frame" and "Metric of a cell".
//! ITA is the _International Tables for Crystallography_, Vol. A, 6th edition (2016).
//!
//! ```
//! use symcrys::lattices::{CellParameters, LatticeSystem};
//! use symcrys::crystal_classes::CrystalClass;
//!
//! let cell = CellParameters { a: 4.0, b: 4.0, c: 6.0, alpha: 90.0, beta: 90.0, gamma: 120.0 };
//! let basis = cell.lattice_basis()?;
//! assert!((basis.metric()?.rows()[0][1] + 8.0).abs() < 1e-12);
//! assert_eq!(LatticeSystem::Hexagonal.holohedry(), CrystalClass::_6OverMmm);
//! # Ok::<(), symcrys::Error>(())
//! ```

pub use crate::basis::{
    BodyCentredTetragonalCell, BravaisLattice, CellAngle, CellAngles, CellChoice, CellParameter,
    CellParameters, CellRestrictions, CentredCubicCell, CentredOrthorhombicCell, HexagonalCell,
    LatticeBasis, LatticeCell, MonoclinicCell, OrthorhombicSetting, PlaneBravaisLattice,
    PlaneCellParameters, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis,
};
pub use crate::catalogue::{AxialSystem, LatticeSystem, PlaneLatticeSystem};

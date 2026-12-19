//! Lattices, the second building block of the groups with translations beside the point groups
//! (ITA 2016 § 1.3.4.3, p. 36: "The Bravais groups of lattices provide a link between lattices and
//! point groups, the two building blocks of space groups"), in every dimension: what describes a
//! basis, a cell or a lattice.
//!
//! - the basis of a lattice ([`LatticeBasis`]), with its metric, its reciprocal basis, its
//!   directions, face normals and angles, and the operations of a list that its Bravais group
//!   holds, made from its matrix, from the parameters of a cell
//!   ([`CellParameters::lattice_basis`]) or for a setting in the Cartesian frame of the crate
//!   ([`Setting::lattice_basis`](crate::Setting::lattice_basis)); one lattice has infinitely many
//!   bases (ITA 2016 § 1.3.2.1, p. 22);
//! - the parameters of a cell ([`CellParameters`], [`PlaneCellParameters`], [`CellAngles`]), its
//!   single parameters and angles ([`CellParameter`], [`CellAngle`]), and the restrictions a point
//!   group in a setting puts on them ([`CellRestrictions`], ITA 2016 Table 2.1.1.1, p. 143);
//! - the Bravais lattices ([`BravaisLattice`], [`PlaneBravaisLattice`]) and the lattice systems
//!   ([`LatticeSystem`], [`PlaneLatticeSystem`]), the Bravais lattices of one holohedry (ITA 2016
//!   § 1.3.4.4.2 and Table 1.3.4.1, p. 39), with the holohedry as the map from the lattice system
//!   to its point group;
//! - the cells of the Bravais lattices of space and the changes between them ([`LatticeCell`] and
//!   its kinds of cells, ITA 2016 Table 1.5.1.1, pp. 77–80), with the choices that name them
//!   ([`UniqueAxis`], [`CellChoice`], [`OrthorhombicSetting`], [`RhombohedralSetting`]);
//! - the axial system of a setting of a trigonal or hexagonal class ([`AxialSystem`]).
//!
//! What classifies point groups (crystal systems, crystal families, the types of crystal forms)
//! is in the modules of the point groups ([`crystal_classes`](crate::crystal_classes),
//! [`plane_point_groups`](crate::plane_point_groups)); coordinates, indices and changes of
//! coordinates are at the crate root.
//!
//! A lattice system classifies lattices, not point groups: a class acts on the lattices of the
//! lattice systems of its crystal system ([`CrystalClass::lattice_systems`]), and the axes of a
//! setting ([`AxialSystem`]) choose its conventional coordinate system, on which its symmetry
//! directions and the restrictions on its cell depend, not a lattice system: a lattice hR is
//! rhombohedral on hexagonal axes as on rhombohedral ones. The four classifications and how the
//! crate uses each: `docs/conventions.md`, "Classifications".
//!
//! [`CrystalClass::lattice_systems`]: crate::crystal_classes::CrystalClass::lattice_systems
//!
//! ```
//! use symcrys::lattices::{AxialSystem, CellParameters, LatticeSystem};
//! use symcrys::crystal_classes::CrystalClass;
//!
//! let cell = CellParameters { a: 4.0, b: 4.0, c: 6.0, alpha: 90.0, beta: 90.0, gamma: 120.0 };
//! let basis = cell.lattice_basis()?;
//! assert!((basis.metric()?.rows()[0][1] + 8.0).abs() < 1e-12);
//! assert_eq!(LatticeSystem::Hexagonal.holohedry(), CrystalClass::_6OverMmm);
//!
//! // -3m acts on the lattices of both lattice systems of the hexagonal crystal family; its
//! // settings are on hexagonal or on rhombohedral axes.
//! let class = CrystalClass::Bar3M;
//! assert_eq!(class.lattice_systems(), [LatticeSystem::Hexagonal, LatticeSystem::Rhombohedral]);
//! assert_eq!(class.default_setting().axes(), Some(AxialSystem::Hexagonal));
//! assert_eq!(class.setting(3)?.axes(), Some(AxialSystem::Rhombohedral));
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

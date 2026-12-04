//! Crystallographic symmetry following the _International Tables for Crystallography_ (ITC): the
//! new implementation of the crate `symcrys`, on one exact core for every family of groups.
//!
//! The crate has four surfaces, one per family of groups, with the same names wherever the
//! notion is the same:
//!
//! - this root: the 32 crystal classes ([`CrystalClass`]) without time reversal, with their
//!   settings ([`Setting`]) and analyses (Wyckoff positions, site symmetry, orbits, crystal forms,
//!   descriptions of operations), and the types every family shares: numbers ([`Rational`]),
//!   matrices and vectors, symmetry operations and their time reversal, lattices, cells and
//!   indices, the affine analyses of groups with a lattice of translations (Wyckoff positions,
//!   site symmetries and orbits of points, descriptions of affine operations, asymmetric units, a
//!   caller's group [`AffineGroup`]), Cartesian operations and groups given by a caller, tensors,
//!   tolerances and errors;
//! - [`magnetic`]: the 122 magnetic point groups, and the tensor specifications and properties
//!   with a time parity, which they and a caller's group with time reversal ask for;
//! - [`plane`]: the 17 plane groups and the 10 plane point groups, and the types only the plane
//!   has; their results are otherwise the types of the root;
//! - [`frieze`]: the 7 frieze groups, whose results are the types of the root, but their point
//!   groups and crystal systems, which are those of the plane.
//!
//! The numeric bounds behind the results and messages of the crate are in [`tolerances`]. Every
//! fallible operation returns [`Result`], whose [`Error`] names what went wrong.
//!
//! With the feature `serde`, the value types implement `Serialize` and `Deserialize`. Keys,
//! rationals, indices, coordinates and the other types with a text form are written in it; a
//! setting is its key and its 1-based index. A value with an invariant (a setting, a rational, a
//! tolerance, a lattice, an operation, a group, a tensor) is checked when it is read, as its
//! constructor checks it. Results that only the crate makes (Wyckoff positions, crystal forms,
//! identifications, tensor forms) are written only; [`Error`] is not serialised.
//!
//! A group is a key; its setting ([`Setting`]) gives its operations and what they decide, each
//! computed once and handed out by reference:
//!
//! ```
//! use symcrys_next::{CrystalClass, Uvw};
//!
//! let class: CrystalClass = "m-3m".parse()?;
//! assert_eq!(class.order(), 48);
//! let setting = class.default_setting();
//! let site = setting.site_symmetry(Uvw([1, 1, 0]))?;
//! assert_eq!(site.multiplicity, 12);
//! # Ok::<(), symcrys_next::Error>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod analysis;
mod cartesian;
mod catalogue;
mod error;
mod group;
mod lattice;
mod math;
mod notation;
mod op;
#[cfg(feature = "serde")]
mod serde;
mod tensor;
pub mod tolerances;

pub mod frieze;
pub mod magnetic;
pub mod plane;

pub use error::{ConventionalDefect, Error, GroupDefect, Result, ToleranceDefect};
pub use math::{Matrix, Rational, Scalar, Vector};
pub use op::{AffineOp, Magnetic, NonMagnetic, PointOp, SymOp, TimeReversal, TranslationPart};
pub use tolerances::kinds::{
    Directions, EPSILON, IndexSymmetry, Metric, Operations, Points, Tolerance, ToleranceKind,
};

pub use catalogue::{
    CatalogueKey, CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem, Dimension,
    Eigensymmetry, FormTypes, LatticeAxes, LatticeSystem, Setting,
};

pub use analysis::{
    AffineIdentified, AffineOperationDescription, AffineOperationKind, AffineSiteSymmetry,
    AffineWyckoffPosition, AsymmetricUnit, CrystalForm, Direction, DirectionElements, HhlCondition,
    Inequality, LinearIdentified, OperationDescription, OperationKind, OrbitEntry, Point, Sense,
    Site, SiteSymmetry, SymmetryPosition, WyckoffPosition, lattice_symmetry_directions,
    residual_operations_of,
};

pub use lattice::indices::{
    IndexForm, MillerValues, SymbolicIndices, direction_from_four_indices,
    direction_to_four_indices, plane_from_four_indices, plane_to_four_indices, reduce_indices,
    zone_axis,
};
pub use lattice::{
    BodyCentredTetragonalCell, BravaisLattice, CellAngle, CellAngles, CellChoice, CellParameter,
    CellParameters, CellRestrictions, CentredCubicCell, CentredOrthorhombicCell, CoordinateChange,
    CoordinateTriplet, Coordinates, HexagonalCell, Hkl, Lattice, LatticeCell, MonoclinicCell,
    OriginShift, OrthorhombicSetting, PrimitiveTetragonalCell, RhombohedralCell,
    RhombohedralSetting, TripleHexagonalCell, UniqueAxis, Uvw, cell_transformation,
};

pub use group::AffineGroup;

pub use cartesian::{
    CartesianGroup, CartesianOp, CartesianOperationDescription, CartesianOrbitEntry,
    CartesianSiteSymmetry, Identified, OrthogonalMatrix,
};

pub use tensor::{
    IntrinsicSymmetry, Tensor, TensorForm, TensorKind, TensorProperty, TensorRank, TensorSpec,
    Voigt, VoigtFactor,
};

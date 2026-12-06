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
//!   caller's group [`AffineGroup`], the point group of a group as a map [`PointGroupMap`]),
//!   Cartesian operations and groups given by a caller, tensors,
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
//! With the feature `serde`, the value types implement `Serialize` and `Deserialize`, in forms for
//! self-describing formats (JSON, CBOR, `MessagePack` and the like):
//!
//! - Keys, [`Rational`] (`"1/3"`), [`Uvw`], [`Hkl`], [`Coordinates`], [`SymbolicIndices`],
//!   [`OperationDescription`], the names of lattices, settings, cell parameters, crystal form
//!   types, tensor kinds and properties are written in their text form, as `Display` writes it,
//!   and read as `FromStr` reads it. A value whose text form would be read back as another value
//!   (a description with public fields that no symbol writes) is refused when it is written.
//! - A [`Setting`] is `{"key": …, "setting": n}`, its index counted from 1; a tensor rank is its
//!   number; a tolerance is its value; a matrix is the list of its rows, a vector the list of its
//!   components, an array of a length `N` a list of exactly `N`. The variants of other enums are
//!   written in kebab-case (`"triclinic"`); those of [`LatticeCell`] by their Bravais symbol
//!   (`"hR"`).
//! - An operation ([`SymOp`], [`CartesianOp`]) has the fields `linear_part` (or `matrix`),
//!   `translation_part` where it is affine and `time_reversal`, a flag, where it is magnetic; a
//!   field the kind of operation does not have, `null` included, is refused, and so is one it
//!   lacks. An [`AffineGroup`] is the list of the operations it was given, a [`CartesianGroup`]
//!   `{"operations": …, "tolerance": …}`.
//! - A value with an invariant is read through its constructor, so that no invalid value comes
//!   into being: a setting the group has, a rational in range, a tolerance below its bound, a
//!   lattice of a basis, a change of coordinates of an invertible P, an operation with a
//!   unimodular W, a group within its bound, an [`OrthogonalMatrix`] at the largest tolerance of
//!   its kind. A [`Tensor`] is read by its form (its specification, 3ⁿ finite components): its
//!   index symmetry is checked where it is made with [`Tensor::new`], and
//!   [`rotated`](Tensor::rotated) keeps it only up to rounding.
//! - A type whose fields are public is read as it is written. Results that only the crate makes
//!   (Wyckoff positions, crystal forms, asymmetric units, identifications, tensor forms) and
//!   those that refer to the catalogue ([`plane::WyckoffDistance`], [`SymmetryPosition`]) are
//!   written only; [`Error`] is not serialised.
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
    AffineGroupKey, CatalogueKey, CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem,
    Dimension, Eigensymmetry, FormTypes, LatticeAxes, LatticeSystem, PointGroupKey, Setting,
};

pub use analysis::{
    AffineIdentified, AffineOperationDescription, AffineOperationKind, AffineOrbitEntry,
    AffineSiteSymmetry, AffineWyckoffPosition, AsymmetricUnit, CrystalForm, Direction,
    DirectionElements, HhlCondition, Inequality, LinearIdentified, OperationDescription,
    OperationKind, OrbitEntry, Point, Sense, Site, SiteSymmetry, SymmetryPosition, WyckoffPosition,
    lattice_symmetry_directions, residual_operations_of,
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
    OrthorhombicSetting, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis, Uvw, cell_transformation,
};

pub use group::{AffineGroup, PointGroupMap};

pub use cartesian::{
    CartesianGroup, CartesianOp, CartesianOperationDescription, CartesianOrbitEntry,
    CartesianSiteSymmetry, Identified, OrthogonalMatrix,
};

pub use tensor::{
    IntrinsicSymmetry, Tensor, TensorForm, TensorKind, TensorProperty, TensorRank, TensorSpec,
    Voigt, VoigtFactor,
};

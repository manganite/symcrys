//! Crystallographic symmetry following the _International Tables for Crystallography_ (ITC), on one
//! exact core for every family of groups.
//!
//! The crate is organised by the systematics of the groups. Its root holds what every family
//! shares, generic in the dimension: numbers ([`Rational`]), matrices and vectors, symmetry
//! operations and their time reversal, settings ([`Setting`]), coordinates and indices and the
//! changes of coordinates, the analyses of points under groups of every rank of lattice, the point
//! groups included (Wyckoff positions, site symmetries and orbits of points, Wyckoff distances,
//! symmetry elements), of the linear questions of point groups (site symmetry and orbits of
//! directions and faces, crystal forms, descriptions of operations) and of groups with a lattice of
//! translations (descriptions of affine operations, symmetry elements in a box, asymmetric units),
//! a caller's group [`AffineGroup`] and the point group of a group as a map [`PointGroupMap`],
//! Cartesian operations and groups given by a caller, tensors, tolerances and errors; and, of a
//! fixed dimension until they are generic, the symmetry elements of the plane and the symmetry
//! directions of the crystal systems of space. The lattices, the second building block of the
//! groups with translations beside the point groups (ITA 2016 § 1.3.4.3, p. 36), have the module
//! [`lattices`]: the basis of a lattice ([`LatticeBasis`](lattices::LatticeBasis)), cells and their
//! parameters and restrictions, the Bravais lattices and lattice systems of every dimension, the
//! cells of the Bravais lattices of space, and the axial systems. Each family of groups has a
//! module with its key and what classifies its groups, with the same names wherever the notion is
//! the same:
//!
//! - [`crystal_classes`]: the 32 crystal classes, the point groups of three dimensions, with
//!   crystal systems, crystal families, the choices of a setting beyond its symbol, and the types
//!   of crystal forms with their eigensymmetries;
//! - [`magnetic_point_groups`]: the 122 magnetic point groups;
//! - [`plane_point_groups`]: the 10 plane point groups, the point groups of two dimensions, with
//!   the crystal systems, the crystal families and the types of edge forms of the plane;
//! - [`plane_groups`]: the 17 plane groups;
//! - [`frieze_groups`]: the 7 frieze groups;
//! - [`line_point_groups`]: the 2 point groups of one dimension;
//! - [`line_groups`]: the 2 line groups, the space groups of one dimension.
//!
//! The numeric bounds behind the results and messages of the crate are in [`tolerances`]. Every
//! fallible operation returns [`Result`], whose [`Error`] names what went wrong.
//!
//! With the feature `serde`, the value types implement `Serialize` and `Deserialize`, in forms for
//! self-describing formats (JSON, CBOR, `MessagePack` and the like):
//!
//! - Keys, [`Rational`] (`"1/3"`), [`Uvw`], [`Hkl`], [`Uvtw`], [`Hkil`], [`Coordinates`],
//!   [`SymbolicIndices`], [`OperationDescription`], the names of lattices, settings, axial
//!   systems, crystal systems, crystal families, lattice systems, the kinds of operations and of
//!   symmetry elements, the senses of rotation, the cells of the lattices tP, tI, hP, cI and cF
//!   and the triple hexagonal cells, cell parameters, crystal form types, tensor kinds and
//!   properties are written in their text form, as `Display` writes it, and read as `FromStr`
//!   reads it. A value whose text form would be read back as another value (a description with
//!   public fields that no symbol writes) is refused when it is written.
//! - A [`Setting`] is `{"key": …, "setting": n}`, its number counted from 1; a tensor rank is its
//!   number; a tolerance is its value; a matrix is the list of its rows, a vector the list of its
//!   components, an array of a length `N` a list of exactly `N`. The variants of other enums are
//!   written in kebab-case (`"two"`); those of
//!   [`LatticeCell`](lattices::LatticeCell) by their Bravais symbol (`"hR"`).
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
//!   intrinsic symmetry is checked where it is made with [`Tensor::new`], and
//!   [`rotated`](Tensor::rotated) keeps it only up to rounding.
//! - A type whose fields are public is read as it is written. Results that only the crate makes
//!   (Wyckoff positions, crystal forms, asymmetric units, identifications, tensor forms) and
//!   those that refer to the catalogue ([`WyckoffDistance`], [`SymbolPosition`]) are
//!   written only; [`Error`] is not serialised.
//!
//! A group is a key; its setting ([`Setting`]) gives its operations and what they decide, each
//! computed once and handed out by reference:
//!
//! ```
//! use symcrys::Uvw;
//! use symcrys::crystal_classes::CrystalClass;
//!
//! let class: CrystalClass = "m-3m".parse()?;
//! assert_eq!(class.order(), 48);
//! let setting = class.standard_setting();
//! let site = setting.site_symmetry(Uvw([1, 1, 0]))?;
//! assert_eq!(site.multiplicity, 12);
//! # Ok::<(), symcrys::Error>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod analysis;
mod basis;
mod cartesian;
mod catalogue;
mod error;
mod group;
mod math;
mod notation;
mod op;
#[cfg(feature = "serde")]
mod serde;
mod tensor;
#[cfg(test)]
mod tests;
pub mod tolerances;

pub mod crystal_classes;
pub mod frieze_groups;
pub mod lattices;
pub mod line_groups;
pub mod line_point_groups;
pub mod magnetic_point_groups;
pub mod plane_groups;
pub mod plane_point_groups;

pub use error::{ConventionalDefect, Error, GroupDefect, Result, ToleranceDefect};
pub use math::{Matrix, Rational, Real, Scalar, Vector};
pub use op::{AffineOp, Magnetic, NonMagnetic, PointOp, SymOp, TimeReversal, TranslationPart};
pub use tolerances::kinds::{
    Components, Directions, EPSILON, MetricTensors, Operations, Points, Tolerance, ToleranceKind,
};

pub use catalogue::{
    AffineGroupKey, CatalogueKey, CrystalFormTypes, FamilyGroupMap, FormTypes, MagneticGroupKey,
    PointGroupKey, Setting, SettingQuery,
};

pub use analysis::{
    AffineIdentified, AffineOperationDescription, AffineOperationKind, AsymmetricUnit, CrystalForm,
    Direction, DirectionElements, Facet, Identified, Inequality, MagneticWyckoffPosition,
    OperationDescription, OperationKind, OrbitEntry, Point, Sense, Site, SiteSymmetry,
    SymbolPosition, SymmetryElement, SymmetryElementKind, WyckoffDistance, WyckoffDistanceOptions,
    WyckoffPosition,
};

pub use basis::indices::{Hkil, SymbolicIndex, SymbolicIndices, Uvtw};
pub use basis::{CoordinateChange, Coordinates, DirectVector, Hkl, ReciprocalVector, Uvw};

pub use group::{AffineGroup, PointGroupMap};

pub use cartesian::{
    CartesianGroup, CartesianIdentified, CartesianOp, CartesianOperationDescription,
    OrthogonalMatrix,
};

pub use tensor::{
    IntrinsicSymmetry, MagneticTensorProperty, MagneticTensorSpec, Tensor, TensorForm, TensorKind,
    TensorProperty, TensorRank, TensorSpec, TimeParity, Voigt, VoigtFactor,
};

/// The examples of the README, run as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

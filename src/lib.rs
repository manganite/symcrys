//! Crystallographic symmetry in one, two and three dimensions, following the _International Tables
//! for Crystallography_.
//!
//! A group is named by its Hermann–Mauguin symbol, read as a key of its family; a setting of it
//! ([`Setting`]) has its operations and answers what follows from them: Wyckoff positions, site
//! symmetry and orbits, symmetry elements, crystal forms and the forms of property tensors.
//! Operations in the basis of a lattice are exact, integer matrices with fractions as translations.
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
//!
//! # Where to find what
//!
//! Each family of groups has a module with its key and with what classifies its groups:
//!
//! - [`crystal_classes`]: the 32 crystal classes, the point groups of space, with the crystal
//!   systems, crystal families and types of crystal forms;
//! - [`magnetic_point_groups`]: the 122 magnetic point groups;
//! - [`plane_point_groups`]: the 10 point groups of the plane, with their crystal systems, crystal
//!   families and types of edge forms;
//! - [`plane_groups`]: the 17 plane groups;
//! - [`frieze_groups`]: the 7 frieze groups;
//! - [`line_point_groups`]: the 2 point groups of one dimension;
//! - [`line_groups`]: the 2 space groups of one dimension.
//!
//! The module [`lattices`] holds cells and their parameters, the basis of a lattice and the Bravais
//! lattices; the module [`tolerances`] the fixed bounds behind results and errors. What all
//! families share stands here at the root:
//!
//! - groups given by their operations: [`AffineGroup`] in the basis of a lattice,
//!   [`CartesianGroup`] as Cartesian matrices; the point group of a group with translations is a
//!   [`PointGroupMap`];
//! - operations: [`SymOp`], as [`PointOp`] without and as [`AffineOp`] with a translation, and
//!   [`CartesianOp`];
//! - directions and faces: [`Uvw`] and [`Hkl`], with four indices [`Uvtw`] and [`Hkil`]; the
//!   crystal form of a face, all faces equivalent to it: [`CrystalForm`];
//! - positions: [`WyckoffPosition`], [`SiteSymmetry`], [`OrbitEntry`], [`WyckoffDistance`],
//!   [`SymmetryElement`], [`AsymmetricUnit`];
//! - changes of coordinates: [`CoordinateChange`];
//! - property tensors: [`TensorProperty`] and [`TensorSpec`] say which tensor is asked,
//!   [`TensorForm`] is the answer, [`Tensor`] a tensor with its values;
//! - numbers: [`Rational`], [`Matrix`] and [`Vector`], and the [`Tolerance`] within which numbers
//!   in floating point are compared;
//! - [`Error`], with a variant per reason for which a value is refused.
//!
//! The space, rod and layer groups have no symbols and settings here; a space group can be given by
//! its operations.
//!
//! The guide, with every example in Rust, Python and TypeScript:
//! <https://manganite.github.io/symcrys/>.
//!
//! The conventions of the crate (settings, symbols, axes, tolerances), with their print sources:
//! <https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md>.
//!
//! # The feature `serde`
//!
//! With the feature `serde`, the value types implement `Serialize` and `Deserialize`, in forms for
//! self-describing formats (JSON, CBOR, `MessagePack` and the like):
//!
//! - Keys, [`Rational`] (`"1/3"`), [`Uvw`], [`Hkl`], [`Uvtw`], [`Hkil`], [`Coordinates`],
//!   [`Inequality`], [`SymbolicIndices`], [`OperationDescription`], the names of lattices,
//!   settings, axial systems, crystal systems, crystal families, lattice systems, the kinds of
//!   operations and of symmetry elements, the senses of rotation, the cells of the lattices tP, tI,
//!   hP, cI and cF and the triple hexagonal cells, cell parameters, crystal form types, tensor
//!   kinds and properties are written in their text form, as `Display` writes it, and read as
//!   `FromStr` reads it. A value whose text form would be read back as another value (a description
//!   with public fields that no symbol writes) is refused when it is written.
//! - A [`Setting`] is `{"key": …, "setting": n}`, its number counted from 1; a tensor rank is its
//!   number; a tolerance is its value; a matrix is the list of its rows, a vector the list of its
//!   components, an array of a length `N` a list of exactly `N`. The variants of other enums are
//!   written in kebab-case (`"two"`); those of [`LatticeCell`](lattices::LatticeCell) by their
//!   Bravais symbol (`"hR"`).
//! - An operation ([`SymOp`], [`CartesianOp`]) has the fields `linear_part` (or `matrix`),
//!   `translation_part` where it is affine and `time_reversal`, a flag, where it is magnetic; a
//!   field the kind of operation does not have, `null` included, is refused, and so is one it
//!   lacks. An [`AffineGroup`] is the list of the operations it was given, a [`CartesianGroup`]
//!   `{"operations": …, "tolerance": …}`.
//! - A value with an invariant is read through its constructor, so that no invalid value comes into
//!   being: a setting the group has, a rational in range, a tolerance below its bound, a lattice of
//!   a basis, a change of coordinates of an invertible P, an operation with a matrix of determinant
//!   1 or −1, a group within its bound, an [`OrthogonalMatrix`] at the largest tolerance of its
//!   kind. A [`Tensor`] is read by its specification and its Nⁿ finite components; their
//!   intrinsic symmetry, which [`Tensor::new`] checks, is not checked.
//! - A type whose fields are public is read as it is written. Results that only the crate makes
//!   (Wyckoff positions, crystal forms, asymmetric units, identifications, tensor forms) and those
//!   that refer to a setting ([`WyckoffDistance`], [`SymbolPosition`]) are written only; [`Error`]
//!   is not serialised.

#![doc(
    html_logo_url = "https://manganite.github.io/symcrys/_static/favicon.svg",
    html_favicon_url = "https://manganite.github.io/symcrys/_static/favicon.svg"
)]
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
    AffineIdentified, AffineOperationDescription, AffineOperationKind, AsymmetricUnit,
    AsymmetricUnitCondition, CrystalForm, Direction, DirectionElements, Facet, Identified,
    Inequality, MagneticWyckoffPosition, OperationDescription, OperationKind, OrbitEntry, Point,
    Sense, Site, SiteSymmetry, SymbolPosition, SymmetryElement, SymmetryElementKind,
    WyckoffDistance, WyckoffDistanceOptions, WyckoffPosition,
};

pub use basis::indices::{Hkil, SymbolicIndex, SymbolicIndices, Uvtw};
pub use basis::{
    CoordinateChange, Coordinates, DirectVector, Hkl, ReciprocalVector, SymbolicDirection, Uvw,
};

pub use group::{AffineGroup, PointGroupMap};

pub use cartesian::{
    CartesianGroup, CartesianIdentified, CartesianOp, CartesianOperationDescription,
    OrthogonalMatrix,
};

pub use tensor::{
    ComponentClass, IntrinsicSymmetry, MagneticTensorProperty, MagneticTensorSpec, Tensor,
    TensorForm, TensorKind, TensorProperty, TensorRank, TensorSpec, TimeParity, Voigt, VoigtFactor,
};

/// The examples of the README, run as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

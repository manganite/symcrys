//! `SymOp`, a symmetry operation (W, w) with or without time reversal, as one class of the package
//! generic over its time-reversal and translation parts (`crates/MAPPING.md`, rule G and
//! decision 4): it holds the crate's operation of its dimension and kind.

use pyo3::prelude::{Bound, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};

use symcrys::{
    AffineOp, Magnetic, NonMagnetic, PointOp, Rational, SymOp as Op, TimeReversal, TranslationPart,
    Vector,
};

use crate::boundary::{
    GivenAs, Kind, MatrixInput, Of, Place, Refusal, Result, Takes, VectorInput, by_dimension,
    count, dimension, flag, matrix_result, object, other_dimension, reduced, remedy, text,
    time_reversal_of, vector_result,
};
use crate::change::{AnyChange, CoordinateChange};
use crate::descriptions::AffineOperationDescription;
use crate::dimensions::Pick;
use crate::indices::{AnyHkl, AnyUvw, Hkl, Uvw};

/// An operation of the crate of every dimension and kind.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AnyOp {
    Point1(PointOp<1>),
    Point2(PointOp<2>),
    Point3(PointOp<3>),
    MagneticPoint1(PointOp<1, Magnetic>),
    MagneticPoint2(PointOp<2, Magnetic>),
    MagneticPoint3(PointOp<3, Magnetic>),
    Affine1(AffineOp<1>),
    Affine2(AffineOp<2>),
    Affine3(AffineOp<3>),
    MagneticAffine1(AffineOp<1, Magnetic>),
    MagneticAffine2(AffineOp<2, Magnetic>),
    MagneticAffine3(AffineOp<3, Magnetic>),
}

/// [`From`] and [`Pick`] of the operations of the crate of each dimension and kind.
macro_rules! of_kind {
    ($($v:ident: $ty:ty),* $(,)?) => {$(
        impl From<$ty> for AnyOp {
            fn from(op: $ty) -> Self {
                Self::$v(op)
            }
        }

        impl Pick<AnyOp> for $ty {
            fn pick(any: &AnyOp) -> Option<&Self> {
                match any {
                    AnyOp::$v(op) => Some(op),
                    _ => None,
                }
            }
        }
    )*};
}
of_kind!(
    Point1: PointOp<1>,
    Point2: PointOp<2>,
    Point3: PointOp<3>,
    MagneticPoint1: PointOp<1, Magnetic>,
    MagneticPoint2: PointOp<2, Magnetic>,
    MagneticPoint3: PointOp<3, Magnetic>,
    Affine1: AffineOp<1>,
    Affine2: AffineOp<2>,
    Affine3: AffineOp<3>,
    MagneticAffine1: AffineOp<1, Magnetic>,
    MagneticAffine2: AffineOp<2, Magnetic>,
    MagneticAffine3: AffineOp<3, Magnetic>,
);

/// Calls `$f::<N, T, W>(op, $args)` with the operation of `$any` of its dimension `N` and kind.
macro_rules! with_op {
    ($any:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match $any {
            AnyOp::Point1(op) => $f::<1, NonMagnetic, ()>(op, $($arg),*),
            AnyOp::Point2(op) => $f::<2, NonMagnetic, ()>(op, $($arg),*),
            AnyOp::Point3(op) => $f::<3, NonMagnetic, ()>(op, $($arg),*),
            AnyOp::MagneticPoint1(op) => $f::<1, Magnetic, ()>(op, $($arg),*),
            AnyOp::MagneticPoint2(op) => $f::<2, Magnetic, ()>(op, $($arg),*),
            AnyOp::MagneticPoint3(op) => $f::<3, Magnetic, ()>(op, $($arg),*),
            AnyOp::Affine1(op) => $f::<1, NonMagnetic, Vector<Rational, 1>>(op, $($arg),*),
            AnyOp::Affine2(op) => $f::<2, NonMagnetic, Vector<Rational, 2>>(op, $($arg),*),
            AnyOp::Affine3(op) => $f::<3, NonMagnetic, Vector<Rational, 3>>(op, $($arg),*),
            AnyOp::MagneticAffine1(op) => $f::<1, Magnetic, Vector<Rational, 1>>(op, $($arg),*),
            AnyOp::MagneticAffine2(op) => $f::<2, Magnetic, Vector<Rational, 2>>(op, $($arg),*),
            AnyOp::MagneticAffine3(op) => $f::<3, Magnetic, Vector<Rational, 3>>(op, $($arg),*),
        }
    };
}

/// Calls `$f::<N, T, W>($args)` for the dimension `$n`, 1, 2 or 3, and the kind `($magnetic,
/// $affine)`: with time reversal where `$magnetic`, with a translation part where `$affine`.
macro_rules! by_kind {
    ($n:expr, ($magnetic:expr, $affine:expr), $f:ident($($arg:expr),* $(,)?)) => {
        match ($n, $magnetic, $affine) {
            (1, false, false) => $f::<1, NonMagnetic, ()>($($arg),*),
            (2, false, false) => $f::<2, NonMagnetic, ()>($($arg),*),
            (_, false, false) => $f::<3, NonMagnetic, ()>($($arg),*),
            (1, true, false) => $f::<1, Magnetic, ()>($($arg),*),
            (2, true, false) => $f::<2, Magnetic, ()>($($arg),*),
            (_, true, false) => $f::<3, Magnetic, ()>($($arg),*),
            (1, false, true) => $f::<1, NonMagnetic, Vector<Rational, 1>>($($arg),*),
            (2, false, true) => $f::<2, NonMagnetic, Vector<Rational, 2>>($($arg),*),
            (_, false, true) => $f::<3, NonMagnetic, Vector<Rational, 3>>($($arg),*),
            (1, true, true) => $f::<1, Magnetic, Vector<Rational, 1>>($($arg),*),
            (2, true, true) => $f::<2, Magnetic, Vector<Rational, 2>>($($arg),*),
            (_, true, true) => $f::<3, Magnetic, Vector<Rational, 3>>($($arg),*),
        }
    };
}

/// A time-reversal part of the crate as the package gives it: `None` for an operation without
/// one, a `bool` for an operation of a magnetic group (decision 4).
pub(crate) trait Reversal: TimeReversal {
    /// Whether the operations carry a time-reversal part.
    const IS_MAGNETIC: bool;
    /// The part of the flag `reverses`, which the kind has where it is magnetic.
    fn of_flag(reverses: Option<bool>) -> Self;
    /// The flag of the part, `None` for an operation without one.
    fn flag(self) -> Option<bool>;
}

impl Reversal for NonMagnetic {
    const IS_MAGNETIC: bool = false;
    fn of_flag(_: Option<bool>) -> Self {
        NonMagnetic
    }
    fn flag(self) -> Option<bool> {
        None
    }
}

impl Reversal for Magnetic {
    const IS_MAGNETIC: bool = true;
    fn of_flag(reverses: Option<bool>) -> Self {
        Magnetic(reverses.unwrap_or(false))
    }
    fn flag(self) -> Option<bool> {
        Some(self.0)
    }
}

/// A translation part of the crate as the package gives it: `None` for a point operation, the
/// vector of an affine one (decision 4).
pub(crate) trait Translation<const N: usize>: TranslationPart<N> {
    /// Whether the operations carry a translation part.
    const IS_AFFINE: bool;
    /// The part of the vector `w`, which the kind has where it is affine.
    fn of_vector(w: Option<Vector<Rational, N>>) -> Self;
    /// The vector of the part, `None` for a point operation.
    fn part_vector(&self) -> Option<Vector<Rational, N>>;
}

impl<const N: usize> Translation<N> for () {
    const IS_AFFINE: bool = false;
    fn of_vector(_: Option<Vector<Rational, N>>) -> Self {}
    fn part_vector(&self) -> Option<Vector<Rational, N>> {
        None
    }
}

impl<const N: usize> Translation<N> for Vector<Rational, N> {
    const IS_AFFINE: bool = true;
    fn of_vector(w: Option<Vector<Rational, N>>) -> Self {
        w.unwrap_or_else(Vector::zero)
    }
    fn part_vector(&self) -> Option<Vector<Rational, N>> {
        Some(*self)
    }
}

impl AnyOp {
    /// The dimension of the operation, whether it carries time reversal and whether it has a
    /// translation part.
    pub(crate) fn kind(&self) -> (usize, bool, bool) {
        fn of<const N: usize, T: Reversal, W: Translation<N>>(
            op: &Op<N, T, W>,
        ) -> (usize, bool, bool) {
            kind_of(op)
        }
        with_op!(self, of())
    }
}

/// The kind of an operation, as a refusal names it: `a point operation without time reversal`, …
pub(crate) fn kind_text(magnetic: bool, affine: bool) -> String {
    format!(
        "{} operation {}",
        if affine { "an affine" } else { "a point" },
        if magnetic {
            "of a magnetic group"
        } else {
            "without time reversal"
        }
    )
}

/// The dimension and the kind of an operation of the type `SymOp<N, T, W>`.
fn kind_of<const N: usize, T: Reversal, W: Translation<N>>(_: &Op<N, T, W>) -> (usize, bool, bool) {
    (N, T::IS_MAGNETIC, W::IS_AFFINE)
}

/// What a refusal of the length of an argument names as of the dimension of the operation.
const THE_OPERATION: &str = "the operation";

/// The operation of the parts that a caller gives, of the dimension `N` and the kind `T`, `W`.
fn made<const N: usize, T: Reversal, W: Translation<N>>(
    linear: MatrixInput<'_>,
    translation: Option<VectorInput<'_>>,
    time_reversal: Option<bool>,
    operation: &'static str,
) -> Result<AnyOp>
where
    Op<N, T, W>: Into<AnyOp>,
{
    let w = linear.matrix::<i64, N>(THE_OPERATION)?;
    let t = translation
        .map(|t| t.vector::<Rational, N>(THE_OPERATION))
        .transpose()?;
    Ok(Op::new(w, W::of_vector(t), T::of_flag(time_reversal))
        .of(operation)?
        .into())
}

/// The affine operation that the crate reads from floating point, of the dimension `N` and the
/// kind that the time reversal given states.
fn read<const N: usize>(
    linear: MatrixInput<'_>,
    translation: VectorInput<'_>,
    time_reversal: Option<bool>,
    operation: &'static str,
) -> Result<AnyOp>
where
    AffineOp<N>: Into<AnyOp>,
    AffineOp<N, Magnetic>: Into<AnyOp>,
{
    let w = linear.matrix::<i64, N>(THE_OPERATION)?;
    let t = translation.vector::<f64, N>(THE_OPERATION)?;
    Ok(match time_reversal {
        None => AffineOp::read(w, t, NonMagnetic).of(operation)?.into(),
        Some(reverses) => AffineOp::read(w, t, Magnetic(reverses))
            .of(operation)?
            .into(),
    })
}

/// The identity of the dimension `N` and the kind `T`, `W`.
fn identity<const N: usize, T: Reversal, W: Translation<N>>() -> AnyOp
where
    Op<N, T, W>: Into<AnyOp>,
{
    Op::<N, T, W>::identity().into()
}

/// The operation of the type `SymOp<N, T, W>` that the crate reads from `text`.
fn parsed<const N: usize, T: Reversal, W: Translation<N>>(
    text: &str,
) -> symcrys::Result<Op<N, T, W>> {
    text.parse()
}

/// The operation of the text read as `SymOp<N, T, W>`, `None` where the crate does not read it so.
fn read_as<const N: usize, T: Reversal, W: Translation<N>>(text: &str) -> Option<AnyOp>
where
    Op<N, T, W>: Into<AnyOp>,
{
    parsed::<N, T, W>(text).ok().map(Into::into)
}

/// The refusal of a text that is no operation of the kind: the crate's error of reading it as
/// `SymOp<N, T, W>`, `N` the dimension of its coordinates ([`coordinates_of`]).
fn unread<const N: usize, T: Reversal, W: Translation<N>>(
    text: &str,
    operation: &'static str,
) -> Result<AnyOp>
where
    Op<N, T, W>: Into<AnyOp>,
{
    Ok(parsed::<N, T, W>(text).of(operation)?.into())
}

/// Whether the crate reads `text` as `SymOp<N, T, W>`.
fn reads<const N: usize, T: Reversal, W: Translation<N>>(text: &str) -> bool {
    parsed::<N, T, W>(text).is_ok()
}

/// Whether the crate reads `entry`, a last entry without white space, as a time reversal: as the
/// entry after the coordinate of an operation of a magnetic group of the line, so that the
/// spellings of +1 and −1 are the crate's (`docs/conventions.md`, "Text form of operations").
fn is_time_reversal(entry: &str) -> bool {
    parsed::<1, Magnetic, ()>(&format!("x,{entry}")).is_ok()
}

/// The dimension in which the crate is asked for its refusal of a text that it reads in none:
/// the number of the entries separated by commas before a `[`, but for a last entry ±1 without a
/// moment, which the crate reads as a time reversal in either kind (an operation without time
/// reversal is refused for it); three where that number is not 1, 2 or 3. It decides only the
/// dimension of the error, nothing that the crate reads (decision 4).
fn coordinates_of(text: &str) -> usize {
    let (coordinates, moment) = match text.split_once('[') {
        Some((coordinates, _)) => (coordinates, true),
        None => (text, false),
    };
    let entries: Vec<String> = coordinates
        .split(',')
        .map(|entry| entry.chars().filter(|c| !c.is_whitespace()).collect())
        .collect();
    let reversal =
        !moment && entries.len() > 1 && entries.last().is_some_and(|last| is_time_reversal(last));
    match entries.len() - usize::from(reversal) {
        n @ 1..=3 => n,
        _ => 3,
    }
}

/// The sentence on the options of a text that the crate refuses as an operation of the kind
/// `(magnetic, affine)` and reads, in a dimension of 1, 2 or 3, as one of another kind: the first
/// of the other time reversal, the translation part where the kind has none, and both, with the
/// options that state it, as a caller writes them in Python. `None` where the crate reads it in no
/// other kind.
fn kind_remedy(text: &str, magnetic: bool, affine: bool) -> Option<String> {
    let mut kinds = vec![(!magnetic, affine)];
    if !affine {
        kinds.extend([(magnetic, true), (!magnetic, true)]);
    }
    let (m, a) = kinds
        .into_iter()
        .find(|&(m, a)| (1..=3).any(|n| by_kind!(n, (m, a), reads(text))))?;
    let options: Vec<String> = [("affine", a, affine), ("magnetic", m, magnetic)]
        .into_iter()
        .filter(|&(_, read, stated)| read != stated)
        .map(|(name, read, _)| format!("{name}={}", if read { "True" } else { "False" }))
        .collect();
    Some(remedy(
        &format!("as {}", kind_text(m, a)),
        &options.join(", "),
    ))
}

/// The readers of the options of a kind, `affine` and `magnetic`, of each function that takes
/// them, as [`flag`] reads them: each its own function, as `PyO3` calls a reader of an argument
/// with the value alone, so that a refusal names the function and the option.
macro_rules! option_readers {
    ($($reader:ident: $operation:literal, $argument:literal;)*) => {$(
        #[doc = concat!("The option `", $argument, "` of `", $operation, "`, a `bool`.")]
        fn $reader(value: &Bound<'_, PyAny>) -> PyResult<bool> {
            Ok(flag(value, Place::argument($operation, $argument))?)
        }
    )*};
}
option_readers! {
    identity_affine: "SymOp.identity", "affine";
    identity_magnetic: "SymOp.identity", "magnetic";
    parse_affine: "SymOp.parse", "affine";
    parse_magnetic: "SymOp.parse", "magnetic";
}

/// A symmetry operation (W, w) in the basis of a lattice, which carries the point x to Wx + w.
///
/// An operation of a point group has the linear part W alone; one of a group with translations
/// always has a translation part w too, also where it is zero. An operation of a magnetic group
/// also states whether it is combined with time reversal. The operations of a group are given by
/// its settings (`Setting.operations`), an operation of your own is made from its parts or from its
/// text (`parse`).
///
/// Parameters
/// ----------
/// linear : array_like of int
///     The linear part W, a square matrix of 1, 2 or 3 rows with the determinant 1 or −1.
/// translation : array_like of int and Fraction, optional
///     The translation part w, a component for each row of W. Where it is not given, the operation
///     is a point operation, without a translation part.
/// time_reversal : bool, optional
///     For an operation of a magnetic group: whether it is combined with time reversal. Where it is
///     not given, the operation is one of a group without time reversal.
///
/// Raises
/// ------
/// NotUnimodularError
///     For a matrix of another determinant than 1 and −1.
/// OverflowError
///     For an integer or a part of a fraction of magnitude 2⁶³ or more.
/// ValueError
///     For a matrix that is not square of 1, 2 or 3 rows, or a translation of another length.
/// TypeError
///     For an entry of W that is no `int`, an entry of w that is neither an `int` nor a `Fraction`,
///     or a time reversal that is no `bool`.
///
/// See Also
/// --------
/// SymOp.parse : An operation from its text.
/// SymOp.read : An operation with a translation part in floating point.
/// SymOp.describe : What an operation is, and where its symmetry element lies.
/// CartesianOp : An operation in Cartesian coordinates.
///
/// Notes
/// -----
/// ``str()`` writes the general position, the coordinates of the image of the point x, y, z:
/// ``x,-y,z+1/2``. An operation of a magnetic group adds the image of the magnetic moment, in whose
/// signs time reversal shows: ``-x,y,-z [u,-v,w]`` for 2′ along b.
///
/// Products are exact, and so are the images of directions, faces and points in fractions. Two
/// operations are equal where they have the same parts with the same values; the translation parts
/// are not compared modulo the lattice.
///
/// For annotations, `PointOp` and `AffineOp` name the operations without and with a translation
/// part, each for the type of its time reversal, `None` or `bool`.
///
/// Guide: <https://manganite.github.io/symcrys/operations.html#operations>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#text-form-of-operations>.
///
/// Examples
/// --------
/// The rotation by 90° about c, a point operation. It carries the point x, y, z to −y, x, z:
///
/// >>> from symcrys import SymOp
/// >>> fourfold = SymOp([[0, -1, 0], [1, 0, 0], [0, 0, 1]])
/// >>> str(fourfold)
/// '-y,x,z'
///
/// With a translation of c/4 it is the screw rotation 4₁:
///
/// >>> from fractions import Fraction
/// >>> screw = SymOp(fourfold.linear_part(), [0, 0, Fraction(1, 4)])
/// >>> str(screw)
/// '-y,x,z+1/4'
///
/// The rotation by 180° about b combined with time reversal, 2′. The rotation alone keeps the
/// component v of a magnetic moment along b, and time reversal turns it round:
///
/// >>> str(SymOp([[-1, 0, 0], [0, 1, 0], [0, 0, -1]], time_reversal=True))
/// '-x,y,-z [u,-v,w]'
///
/// The text is read back as the same operation. That it has a translation part is stated:
///
/// >>> SymOp.parse("-y,x,z+1/4", affine=True) == screw
/// True
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash, generic)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SymOp(pub(crate) AnyOp);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl SymOp {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (linear, translation = None, *, time_reversal = None))]
    fn new(
        linear: &Bound<'_, PyAny>,
        translation: Option<&Bound<'_, PyAny>>,
        time_reversal: Option<&Bound<'_, PyAny>>,
    ) -> Result<Self> {
        const OPERATION: &str = "SymOp";
        let place = Place::argument(OPERATION, "linear");
        let linear = MatrixInput::read(linear, place, Takes::Integer)?;
        let n = dimension(linear.len(), place, GivenAs::Rows)?;
        let translation = translation
            .filter(|t| !t.is_none())
            .map(|t| VectorInput::read(t, Place::argument(OPERATION, "translation"), Takes::Exact))
            .transpose()?;
        let time_reversal = time_reversal_of(time_reversal, OPERATION)?;
        let (magnetic, affine) = (time_reversal.is_some(), translation.is_some());
        by_kind!(
            n,
            (magnetic, affine),
            made(linear, translation, time_reversal, OPERATION)
        )
        .map(Self)
    }

    /// The operation of a linear part and a translation part in floating point, as other programs
    /// give the operations of a space group.
    ///
    /// Parameters
    /// ----------
    /// linear : array_like of int
    ///     The linear part W, as in the constructor.
    /// translation : array_like of float
    ///     The translation part. Each component is read as a multiple of 1/24, given exactly (0.5),
    ///     rounded to three decimals or more, or computed in double precision: 0.333 and
    ///     0.3333333333333333 are 1/3.
    /// time_reversal : bool, optional
    ///     Whether the operation is combined with time reversal, as in the constructor. Where it is
    ///     not given, the operation is one of a group without time reversal.
    ///
    /// Returns
    /// -------
    /// SymOp
    ///     The operation, its translation part in fractions.
    ///
    /// Raises
    /// ------
    /// NotWrittenTranslationError
    ///     For a component that is no such multiple, such as 0.33 or 0.1.
    /// NotFiniteError
    ///     For a component that is not finite.
    /// NotUnimodularError
    ///     For a linear part of another determinant than 1 and −1.
    /// OverflowError
    ///     For an entry of W or a component of the translation of magnitude 2⁶³ or more, or for a
    ///     component that is an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a matrix that is not square of 1, 2 or 3 rows, or a translation of another length.
    /// TypeError
    ///     For an entry of W that is no `int`, a component that is neither a `float` nor an `int`,
    ///     or a time reversal that is no `bool`.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.read : A change of coordinates in floating point.
    ///
    /// Notes
    /// -----
    /// A translation that is no multiple of 1/24 is given as a `Fraction` to the constructor.
    ///
    /// Examples
    /// --------
    /// The screw rotation 3₁ about c on hexagonal axes, its translation of c/3 rounded to six
    /// decimals:
    ///
    /// >>> from symcrys import SymOp
    /// >>> op = SymOp.read([[0, -1, 0], [1, -1, 0], [0, 0, 1]], [0, 0, 0.333333])
    /// >>> str(op)
    /// '-y,x-y,z+1/3'
    ///
    /// A reflection of the line combined with time reversal, about the point 1/4:
    ///
    /// >>> str(SymOp.read([[-1]], [0.5], time_reversal=True))
    /// '-x+1/2 [-u]'
    #[staticmethod]
    #[pyo3(signature = (linear, translation, *, time_reversal = None))]
    fn read(
        linear: &Bound<'_, PyAny>,
        translation: &Bound<'_, PyAny>,
        time_reversal: Option<&Bound<'_, PyAny>>,
    ) -> Result<Self> {
        const OPERATION: &str = "SymOp.read";
        let place = Place::argument(OPERATION, "linear");
        let linear = MatrixInput::read(linear, place, Takes::Integer)?;
        let n = dimension(linear.len(), place, GivenAs::Rows)?;
        let place = Place::argument(OPERATION, "translation");
        let translation = VectorInput::read(translation, place, Takes::Real)?;
        let time_reversal = time_reversal_of(time_reversal, OPERATION)?;
        by_dimension!(n, read(linear, translation, time_reversal, OPERATION)).map(Self)
    }

    /// The identity of a `dimension`, 1, 2 or 3, without time reversal.
    ///
    /// Parameters
    /// ----------
    /// dimension : int
    ///     1, 2 or 3.
    /// affine : bool, optional
    ///     With `True` the operation has a translation part, which is zero. Where it is not given,
    ///     it is a point operation.
    /// magnetic : bool, optional
    ///     With `True` the operation is one of a magnetic group, whose time reversal is `False`.
    ///     Where it is not given, it is one of a group without time reversal.
    ///
    /// Returns
    /// -------
    /// SymOp
    ///     The identity with these parts.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a dimension other than 1, 2 and 3.
    /// TypeError
    ///     For a dimension that is no `int`, or an option that is no `bool`.
    ///
    /// Examples
    /// --------
    /// The identity of a point group of space:
    ///
    /// >>> from symcrys import SymOp
    /// >>> str(SymOp.identity(3))
    /// 'x,y,z'
    ///
    /// That of a plane group has a translation part:
    ///
    /// >>> [str(w) for w in SymOp.identity(2, affine=True).translation_part()]
    /// ['0', '0']
    ///
    /// That of a magnetic point group leaves the magnetic moment u, v, w unchanged:
    ///
    /// >>> str(SymOp.identity(3, magnetic=True))
    /// 'x,y,z [u,v,w]'
    #[staticmethod]
    #[pyo3(signature = (dimension, *, affine = false, magnetic = false))]
    fn identity(
        dimension: &Bound<'_, PyAny>,
        #[pyo3(from_py_with = identity_affine)] affine: bool,
        #[pyo3(from_py_with = identity_magnetic)] magnetic: bool,
    ) -> Result<Self> {
        const OPERATION: &str = "SymOp.identity";
        let place = Place::argument(OPERATION, "dimension");
        let n = self::dimension(count(dimension, place)?, place, GivenAs::Argument)?;
        Ok(Self(by_kind!(n, (magnetic, affine), identity())))
    }

    /// Reads an operation from the coordinates of the image of a point, as ``str()`` writes it,
    /// ``x,-y,z+1/2``, and in the spellings of print and of other programs.
    ///
    /// Parameters
    /// ----------
    /// text : str
    ///     The text. Its number of coordinates gives the dimension.
    /// affine : bool, optional
    ///     With `True` an operation with a translation part is read, and a point operation where it
    ///     is not given.
    /// magnetic : bool, optional
    ///     With `True` an operation of a magnetic group is read, with the image of the magnetic
    ///     moment in brackets or the entry for time reversal last, and one of a group without time
    ///     reversal where it is not given.
    ///
    /// Returns
    /// -------
    /// SymOp
    ///     The operation, with the parts that the options state.
    ///
    /// Raises
    /// ------
    /// ParseError
    ///     For a text that is no operation with these parts; where it is one with others, the
    ///     message names the options to pass.
    /// NotUnimodularError
    ///     For a linear part of another determinant than 1 and −1.
    /// DivisionByZeroError
    ///     For a denominator of 0.
    /// OverflowError
    ///     For a number that does not fit.
    /// TypeError
    ///     For a text that is no `str`, or an option that is no `bool`.
    ///
    /// See Also
    /// --------
    /// SymOp.read : An operation whose translation part is in floating point.
    ///
    /// Notes
    /// -----
    /// These spellings are read as well, and change no value:
    ///
    /// - an overbar over a letter for a minus sign (``x̄+1/2,ȳ,z``), a typographic minus sign, and
    ///   the terms of a coordinate in any order (``1/2-x``);
    /// - white space, but not between two digits, between a digit and a letter, beside a decimal
    ///   point or before an overbar;
    /// - a constant term that is zero (``x+0,y+0.000``), in a point operation too;
    /// - a decimal in the translation part that is a multiple of 1/24, exact (``x+0.5``) or rounded
    ///   to three places or more (``z+0.333`` is ``z+1/3``), as `read` reads it;
    /// - for an operation of a magnetic group, a last entry in place of the moment, ``-1`` with
    ///   time reversal and ``+1`` without (``-x,y,-z,-1``).
    ///
    /// Examples
    /// --------
    /// The threefold rotation about c on hexagonal axes, and its matrix:
    ///
    /// >>> from symcrys import SymOp
    /// >>> SymOp.parse("-y,x-y,z").linear_part()
    /// array([[ 0, -1,  0],
    ///        [ 1, -1,  0],
    ///        [ 0,  0,  1]])
    ///
    /// The glide reflection of the space group P2₁/c, normal to b with the glide vector c/2. It has
    /// a translation part, which the option states:
    ///
    /// >>> str(SymOp.parse("x, 1/2-y, 1/2+z", affine=True))
    /// 'x,-y+1/2,z+1/2'
    ///
    /// A decimal is read as the fraction it is rounded from:
    ///
    /// >>> str(SymOp.parse("-y,x-y,z+0.333", affine=True))
    /// '-y,x-y,z+1/3'
    ///
    /// The reflection m′ normal to b, as programs write it, with the entry −1 for time reversal,
    /// and as the International Tables do, with the image of the magnetic moment:
    ///
    /// >>> op = SymOp.parse("x,-y,z,-1", magnetic=True)
    /// >>> str(op)
    /// 'x,-y,z [u,-v,w]'
    /// >>> SymOp.parse("x,-y,z [u,-v,w]", magnetic=True) == op
    /// True
    #[staticmethod]
    #[pyo3(signature = (text, *, affine = false, magnetic = false))]
    fn parse(
        text: &Bound<'_, PyAny>,
        #[pyo3(from_py_with = parse_affine)] affine: bool,
        #[pyo3(from_py_with = parse_magnetic)] magnetic: bool,
    ) -> Result<Self> {
        const OPERATION: &str = "SymOp.parse";
        let input = self::text(text, Place::argument(OPERATION, "text"))?;
        for n in 1..=3 {
            if let Some(op) = by_kind!(n, (magnetic, affine), read_as(&input)) {
                return Ok(Self(op));
            }
        }
        let n = coordinates_of(&input);
        by_kind!(n, (magnetic, affine), unread(&input, OPERATION))
            .map(Self)
            .map_err(|refusal| refusal.remedied(|| kind_remedy(&input, magnetic, affine)))
    }

    /// The linear part W, an integer matrix.
    ///
    /// Returns
    /// -------
    /// ndarray of int
    ///     The matrix. Its columns are the images of the basis vectors.
    ///
    /// Examples
    /// --------
    /// The threefold rotation about c on hexagonal axes carries a to b, the first column, and b to
    /// −a − b, the second:
    ///
    /// >>> from symcrys import SymOp
    /// >>> SymOp.parse("-y,x-y,z").linear_part()
    /// array([[ 0, -1,  0],
    ///        [ 1, -1,  0],
    ///        [ 0,  0,  1]])
    fn linear_part<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize, T: Reversal, W: Translation<N>>(
            op: &Op<N, T, W>,
            py: Python<'py>,
        ) -> Result<Bound<'py, PyAny>> {
            matrix_result(py, op.linear_part())
        }
        with_op!(&self.0, of(py))
    }

    /// The translation part w, an array of `Fraction`; `None` for a point operation.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or None
    ///     The components along the basis vectors.
    ///
    /// Examples
    /// --------
    /// The translation of the screw rotation 2₁ along b, half a period, and an operation without a
    /// translation part:
    ///
    /// >>> from symcrys import SymOp
    /// >>> screw = SymOp.parse("-x,y+1/2,-z", affine=True)
    /// >>> [str(component) for component in screw.translation_part()]
    /// ['0', '1/2', '0']
    /// >>> SymOp.parse("-x,y,-z").translation_part() is None
    /// True
    fn translation_part<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        fn of<'py, const N: usize, T: Reversal, W: Translation<N>>(
            op: &Op<N, T, W>,
            py: Python<'py>,
        ) -> Result<Option<Bound<'py, PyAny>>> {
            op.translation_part()
                .part_vector()
                .map(|w| vector_result(py, &w))
                .transpose()
        }
        with_op!(&self.0, of(py))
    }

    /// Whether an operation of a magnetic group is combined with time reversal; `None` for an
    /// operation of a group without time reversal.
    ///
    /// Returns
    /// -------
    /// bool or None
    ///     `True` for a primed operation such as 2′, `False` for an unprimed one of a magnetic
    ///     group.
    ///
    /// See Also
    /// --------
    /// SymOp.has_time_reversal : The same question with `False` in place of `None`.
    ///
    /// Examples
    /// --------
    /// The operations 2′ and 2 of a magnetic group, and 2 of a group without time reversal:
    ///
    /// >>> from symcrys import SymOp
    /// >>> SymOp.parse("-x,-y,z,-1", magnetic=True).time_reversal()
    /// True
    /// >>> SymOp.parse("-x,-y,z,+1", magnetic=True).time_reversal()
    /// False
    /// >>> SymOp.parse("-x,-y,z").time_reversal() is None
    /// True
    fn time_reversal(&self) -> Option<bool> {
        fn of<const N: usize, T: Reversal, W: Translation<N>>(op: &Op<N, T, W>) -> Option<bool> {
            op.time_reversal().flag()
        }
        with_op!(&self.0, of())
    }

    /// Whether the operation is combined with time reversal; `False` for an operation of a group
    /// without time reversal.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a primed operation such as 2′.
    ///
    /// See Also
    /// --------
    /// SymOp.time_reversal : The same, `None` for a group without time reversal.
    ///
    /// Examples
    /// --------
    /// Half of the operations of the magnetic point group ``4'`` are combined with time reversal,
    /// the two rotations by 90°:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> for op in MagneticPointGroup("4'").standard_setting().operations():
    /// ...     print(op, op.has_time_reversal())
    /// x,y,z [u,v,w] False
    /// -x,-y,z [-u,-v,w] False
    /// -y,x,z [v,-u,-w] True
    /// y,-x,z [-v,u,-w] True
    fn has_time_reversal(&self) -> bool {
        fn of<const N: usize, T: Reversal, W: Translation<N>>(op: &Op<N, T, W>) -> bool {
            op.has_time_reversal()
        }
        with_op!(&self.0, of())
    }

    /// The product of two operations, `other` applied first: (W₁, w₁)(W₂, w₂) = (W₁W₂, W₁w₂ + w₁).
    ///
    /// Parameters
    /// ----------
    /// other : SymOp
    ///     The operation applied first, of the same dimension and with the same parts.
    ///
    /// Returns
    /// -------
    /// SymOp
    ///     The product. It is combined with time reversal where one of the two is and the other is
    ///     not. Its translation part is not reduced modulo the lattice.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where an entry of the product does not fit.
    /// ValueError
    ///     For an operation of another dimension.
    /// TypeError
    ///     For a value that is no `SymOp`, or an operation with other parts: with a translation
    ///     part and without, of a magnetic group and not.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.then : Two changes of coordinates, the first step first.
    ///
    /// Examples
    /// --------
    /// The rotation by 90° applied twice is the one by 180°:
    ///
    /// >>> from symcrys import SymOp
    /// >>> fourfold = SymOp.parse("-y,x")
    /// >>> str(fourfold.compose(fourfold))
    /// '-x,-y'
    ///
    /// The order matters. The rotation after a reflection, and the reflection after the rotation,
    /// are reflections in the two diagonals:
    ///
    /// >>> mirror = SymOp.parse("-x,y")
    /// >>> str(fourfold.compose(mirror)), str(mirror.compose(fourfold))
    /// ('-y,-x', 'y,x')
    ///
    /// The screw rotation 2₁ applied twice is the lattice translation b:
    ///
    /// >>> screw = SymOp.parse("-x,y+1/2,-z", affine=True)
    /// >>> str(screw.compose(screw))
    /// 'x,y+1,z'
    fn compose(&self, other: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "SymOp.compose";
        fn of<const N: usize, T: Reversal, W: Translation<N>>(
            op: &Op<N, T, W>,
            other: &AnyOp,
        ) -> Result<AnyOp>
        where
            Op<N, T, W>: Pick<AnyOp> + Into<AnyOp>,
        {
            match <Op<N, T, W>>::pick(other) {
                Some(other) => Ok(op.compose(other).of(OPERATION)?.into()),
                None => Err(other_kind(&(N, T::IS_MAGNETIC, W::IS_AFFINE), other)),
            }
        }
        let other =
            crate::boundary::instance::<Self>(other, Place::argument(OPERATION, "other"), "SymOp")?;
        with_op!(&self.0, of(&other.get().0)).map(Self)
    }

    /// The inverse (W⁻¹, −W⁻¹w), with the same time reversal.
    ///
    /// Returns
    /// -------
    /// SymOp
    ///     The inverse, with the same parts. Its translation part is not reduced modulo the
    ///     lattice.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where an entry of the inverse does not fit.
    ///
    /// Examples
    /// --------
    /// The inverse of the rotation by +90° is the one by −90°, that of the screw rotation 4₁ also
    /// goes back by c/4:
    ///
    /// >>> from symcrys import SymOp
    /// >>> str(SymOp.parse("-y,x,z").inverse())
    /// 'y,-x,z'
    /// >>> str(SymOp.parse("-y,x,z+1/4", affine=True).inverse())
    /// 'y,-x,z-1/4'
    fn inverse(&self) -> Result<Self> {
        fn of<const N: usize, T: Reversal, W: Translation<N>>(op: &Op<N, T, W>) -> Result<AnyOp>
        where
            Op<N, T, W>: Into<AnyOp>,
        {
            Ok(op.inverse().of("SymOp.inverse")?.into())
        }
        with_op!(&self.0, of()).map(Self)
    }

    /// The image Wx + w of the point `x`, an array-like: exact for `int` and `Fraction`, in
    /// floating point for `float`, also with `int` beside it.
    ///
    /// Parameters
    /// ----------
    /// x : array_like
    ///     The coordinates of the point in the basis of the operation: exact, `int` and `Fraction`,
    ///     or in floating point, `float`.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or ndarray of float
    ///     The image, exact for a point given exactly.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// OutOfRangeError
    ///     Where a coordinate of the image in floating point exceeds the range of a `float`, or is
    ///     not zero and would round to zero.
    /// OverflowError
    ///     For an integer or a part of a fraction of magnitude 2⁶³ or more, given or in the image,
    ///     or, beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a point of another dimension.
    /// TypeError
    ///     For a value that is no array-like of numbers, or one that mixes `Fraction` and `float`.
    ///
    /// See Also
    /// --------
    /// Setting.orbit : The images of a point under a group, with translations those in one cell.
    ///
    /// Examples
    /// --------
    /// The screw rotation 2₁ along b, x̄, y + 1/2, z̄, applied to a point in fractions:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys import SymOp
    /// >>> screw = SymOp.parse("-x,y+1/2,-z", affine=True)
    /// >>> image = screw.point([Fraction(1, 4), Fraction(1, 3), 0])
    /// >>> [str(coordinate) for coordinate in image]
    /// ['-1/4', '5/6', '0']
    ///
    /// To the coordinates of an atom in floating point:
    ///
    /// >>> screw.point([0.25, 0.125, 0.0625])
    /// array([-0.25  ,  0.625 , -0.0625])
    fn point<'py>(&self, py: Python<'py>, x: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "SymOp.point";
        fn of<'py, const N: usize, T: Reversal, W: Translation<N>>(
            op: &Op<N, T, W>,
            py: Python<'py>,
            x: VectorInput<'_>,
        ) -> Result<Bound<'py, PyAny>> {
            match x.kind()? {
                Kind::Exact => {
                    let x = x.vector::<Rational, N>(THE_OPERATION)?;
                    vector_result(py, &op.point(x).of(OPERATION)?)
                }
                Kind::Float => {
                    let x = x.vector::<f64, N>(THE_OPERATION)?;
                    vector_result(py, &op.point(x).of(OPERATION)?)
                }
            }
        }
        let x = VectorInput::read(x, Place::argument(OPERATION, "x"), Takes::Number)?;
        with_op!(&self.0, of(py, x))
    }

    /// The image W[uvw] of a lattice direction, a `Uvw`; the translation part does not act on it.
    ///
    /// Parameters
    /// ----------
    /// uvw : Uvw
    ///     The direction, of the dimension of the operation.
    ///
    /// Returns
    /// -------
    /// Uvw
    ///     The image. Its indices are not reduced.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where an index of the image does not fit.
    /// ValueError
    ///     For a direction of another dimension.
    /// TypeError
    ///     For a value that is no `Uvw`.
    ///
    /// See Also
    /// --------
    /// Setting.orbit : All images of a direction under a point group.
    ///
    /// Examples
    /// --------
    /// The threefold rotation about c on hexagonal axes carries the direction [100], along a, to
    /// [010], along b:
    ///
    /// >>> from symcrys import SymOp, Uvw
    /// >>> threefold = SymOp.parse("-y,x-y,z")
    /// >>> str(threefold.direction(Uvw(1, 0, 0)))
    /// '[010]'
    fn direction<'py>(&self, py: Python<'py>, uvw: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "SymOp.direction";
        fn of<'py, const N: usize, T: Reversal, W: Translation<N>>(
            op: &Op<N, T, W>,
            py: Python<'py>,
            uvw: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            symcrys::Uvw<N>: Pick<AnyUvw> + Into<AnyUvw>,
        {
            let place = Place::argument(OPERATION, "uvw");
            let uvw = Uvw::of_dimension::<N>(uvw, place, THE_OPERATION)?;
            Uvw::result(py, op.direction(uvw).of(OPERATION)?)
        }
        with_op!(&self.0, of(py, uvw))
    }

    /// The image of a face, an `Hkl`: (hkl)W⁻¹.
    ///
    /// Parameters
    /// ----------
    /// hkl : Hkl
    ///     The face, of the dimension of the operation.
    ///
    /// Returns
    /// -------
    /// Hkl
    ///     The image. Its indices are not reduced.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where an index of the image does not fit.
    /// ValueError
    ///     For a face of another dimension.
    /// TypeError
    ///     For a value that is no `Hkl`.
    ///
    /// See Also
    /// --------
    /// Setting.orbit : All images of a face under a point group.
    ///
    /// Notes
    /// -----
    /// Miller indices are coordinates in the reciprocal basis, so that they change with the inverse
    /// of W, not with W: a direction that lies in the face lies in its image after the operation.
    /// The translation part does not act on a face.
    ///
    /// Examples
    /// --------
    /// The threefold rotation about c on hexagonal axes carries the face (100) to (-110), whereas
    /// it carries the direction [100] to [010]:
    ///
    /// >>> from symcrys import Hkl, SymOp
    /// >>> threefold = SymOp.parse("-y,x-y,z")
    /// >>> image = threefold.face(Hkl(1, 0, 0))
    /// >>> str(image)
    /// '(-110)'
    ///
    /// With four indices the two faces, (10-10) and (-1100), show that they are equivalent:
    ///
    /// >>> str(Hkl(1, 0, 0).to_hkil()), str(image.to_hkil())
    /// ('(10-10)', '(-1100)')
    fn face<'py>(&self, py: Python<'py>, hkl: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "SymOp.face";
        fn of<'py, const N: usize, T: Reversal, W: Translation<N>>(
            op: &Op<N, T, W>,
            py: Python<'py>,
            hkl: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            symcrys::Hkl<N>: Pick<AnyHkl> + Into<AnyHkl>,
        {
            let place = Place::argument(OPERATION, "hkl");
            let hkl = Hkl::of_dimension::<N>(hkl, place, THE_OPERATION)?;
            Hkl::result(py, op.face(hkl).of(OPERATION)?)
        }
        with_op!(&self.0, of(py, hkl))
    }

    /// What the operation is, an `AffineOperationDescription`: its kind, its linear part, the
    /// location of its symmetry element, and its screw or glide vector.
    ///
    /// Any operation with a translation part and without time reversal is described, such as a
    /// product or an operation of a site-symmetry group.
    ///
    /// Returns
    /// -------
    /// AffineOperationDescription
    ///     The description of the operation as it is given and not modulo the lattice: ``x+1,y`` is
    ///     a translation, not the identity.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     Where the linear part is no operation of a crystallographic point group, such as
    ///     ``x+y,y``.
    /// OverflowError
    ///     Where a field of the description does not fit.
    /// TypeError
    ///     For a point operation or an operation of a magnetic group.
    ///
    /// See Also
    /// --------
    /// Setting.describe_operations : The operations of a setting, point groups included.
    ///
    /// Notes
    /// -----
    /// The operation belongs to no setting, so that the sign of its axis can differ from that in a
    /// setting (`OperationDescription.axis`).
    ///
    /// Examples
    /// --------
    /// The operation x̄, y + 1/2, z̄ + 1/2 of the space group P2₁/c is a screw rotation about the
    /// axis 0, y, 1/4 with the screw vector b/2:
    ///
    /// >>> from symcrys import SymOp
    /// >>> screw = SymOp.parse("-x,y+1/2,-z+1/2", affine=True).describe()
    /// >>> str(screw.kind), str(screw.location)
    /// ('screw rotation', '0,y,1/4')
    /// >>> [str(component) for component in screw.intrinsic_translation]
    /// ['0', '1/2', '0']
    ///
    /// The operation x, ȳ + 1/2, z + 1/2 of the same group is a glide reflection in the plane x,
    /// 1/4, z:
    ///
    /// >>> glide = SymOp.parse("x,-y+1/2,z+1/2", affine=True).describe()
    /// >>> str(glide.kind), str(glide.location)
    /// ('glide reflection', 'x,1/4,z')
    fn describe<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "SymOp.describe";
        match &self.0 {
            AnyOp::Affine1(op) => {
                AffineOperationDescription::result(py, op.describe().of(OPERATION)?)
            }
            AnyOp::Affine2(op) => {
                AffineOperationDescription::result(py, op.describe().of(OPERATION)?)
            }
            AnyOp::Affine3(op) => {
                AffineOperationDescription::result(py, op.describe().of(OPERATION)?)
            }
            other => {
                let (_, magnetic, affine) = other.kind();
                Err(Refusal::Type(format!(
                    "{OPERATION}: symcrys describes {}, where this one is {}",
                    kind_text(false, true),
                    kind_text(magnetic, affine)
                )))
            }
        }
    }

    /// The operation in the coordinate system to which a change (P, p) leads: W′ = P⁻¹WP and w′ =
    /// P⁻¹(w + (W − I)p), with the same time reversal.
    ///
    /// Parameters
    /// ----------
    /// change : CoordinateChange
    ///     The change, of the dimension of the operation; for a point operation one without a shift
    ///     of origin. A point operation fixes the origin, and from another one it would have a
    ///     translation part.
    ///
    /// Returns
    /// -------
    /// SymOp
    ///     The operation in the new coordinates, with the same parts. Its translation part is not
    ///     reduced modulo the lattice.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     Where W′ is no integer matrix, as the operation does not keep the lattice of the new
    ///     basis vectors.
    /// NotChangeOfBasisError
    ///     For a point operation and a change with a shift of origin.
    /// OverflowError
    ///     Where an entry does not fit.
    /// ValueError
    ///     For a change of another dimension.
    /// TypeError
    ///     For a value that is no `CoordinateChange`.
    ///
    /// See Also
    /// --------
    /// Setting.change_from_standard : The change from the standard setting to another one.
    ///
    /// Examples
    /// --------
    /// The reflection x̄, y of a square lattice on the axes a − b and a + b, turned by 45°,
    /// exchanges the new axes and reverses them:
    ///
    /// >>> from symcrys import CoordinateChange, SymOp
    /// >>> diagonal = CoordinateChange.parse("a-b,a+b")
    /// >>> str(SymOp.parse("-x,y").transformed(diagonal))
    /// '-y,-x'
    ///
    /// With its origin moved onto the reflection line x = 1/4, an operation with a translation part
    /// loses it:
    ///
    /// >>> op = SymOp.parse("-x+1/2,y", affine=True)
    /// >>> str(op.transformed(CoordinateChange.parse("a,b;1/4,0")))
    /// '-x,y'
    fn transformed(&self, change: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "SymOp.transformed";
        fn changed<const N: usize, T: Reversal, W: Translation<N> + Transformed<N, T>>(
            op: &Op<N, T, W>,
            change: &Bound<'_, PyAny>,
        ) -> Result<AnyOp>
        where
            symcrys::CoordinateChange<N>: Pick<AnyChange>,
            Op<N, T, W>: Into<AnyOp>,
        {
            let place = Place::argument(OPERATION, "change");
            let change = CoordinateChange::of_dimension::<N>(change, place, "the operation")?;
            Ok(W::transformed(op, &change).of(OPERATION)?.into())
        }
        with_op!(&self.0, changed(change)).map(Self)
    }

    fn __str__(&self) -> String {
        fn of<const N: usize, T: Reversal, W: Translation<N>>(op: &Op<N, T, W>) -> String {
            op.to_string()
        }
        with_op!(&self.0, of())
    }

    /// The parts of the operation, as the constructor takes them.
    fn __repr__(slf: &Bound<'_, Self>) -> PyResult<String> {
        let (linear, translation, time_reversal) = slf.get().parts(slf.py())?;
        let mut parts = vec![linear.repr()?.to_string()];
        if let Some(t) = translation {
            parts.push(t.repr()?.to_string());
        }
        if let Some(t) = time_reversal {
            parts.push(format!(
                "time_reversal={}",
                if t { "True" } else { "False" }
            ));
        }
        Ok(format!("SymOp({})", parts.join(", ")))
    }

    /// The class and the parts, which its constructor takes, by which `pickle` and `copy` make
    /// the operation again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let (linear, translation, time_reversal) = slf.get().parts(py)?;
        let mut arguments = vec![linear];
        if let Some(t) = translation {
            arguments.push(t);
        }
        let keywords: Vec<(&str, Bound<'_, PyAny>)> = match time_reversal {
            Some(t) => vec![("time_reversal", object(py, t)?)],
            None => vec![],
        };
        reduced(&slf.get_type(), arguments, &keywords)
    }
}

impl SymOp {
    /// The linear part and the translation part as nested lists, as the constructor takes them,
    /// and the time reversal.
    #[allow(clippy::type_complexity)]
    fn parts<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<(Bound<'py, PyAny>, Option<Bound<'py, PyAny>>, Option<bool>)> {
        let linear = self.linear_part(py)?.call_method0("tolist")?;
        let translation = self
            .translation_part(py)?
            .map(|t| t.call_method0("tolist"))
            .transpose()?;
        Ok((linear, translation, self.time_reversal()))
    }

    /// The object of an operation of a result.
    pub(crate) fn result(py: Python<'_>, op: impl Into<AnyOp>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(op.into()))?.into_any())
    }

    /// The operations of a result as a `list`.
    pub(crate) fn list<'py, O: Copy + Into<AnyOp>>(
        py: Python<'py>,
        ops: &[O],
    ) -> Result<Bound<'py, PyAny>> {
        crate::boundary::list(py, ops.iter().copied(), |op| Self::result(py, op))
    }
}

/// The refusal of an operation `other` of another kind or dimension than `this`, `(N, magnetic,
/// affine)`, in a product.
fn other_kind(this: &(usize, bool, bool), other: &AnyOp) -> Refusal {
    let (n, magnetic, affine) = other.kind();
    if (magnetic, affine) == (this.1, this.2) {
        let place = Place::argument("SymOp.compose", "other");
        other_dimension(place, n, "this operation", this.0)
    } else {
        Refusal::Type(format!(
            "SymOp.compose: other is {}, where this one is {}",
            kind_text(magnetic, affine),
            kind_text(this.1, this.2)
        ))
    }
}

/// The change of coordinates of an operation of the crate by the kind of its translation part:
/// a point operation by a change of basis (`PointOp::transformed`), an affine one by any change
/// (`AffineOp::transformed`).
pub(crate) trait Transformed<const N: usize, T: TimeReversal>:
    TranslationPart<N> + Sized
{
    /// The operation `op` in the coordinates that `change` leads to.
    fn transformed(
        op: &Op<N, T, Self>,
        change: &symcrys::CoordinateChange<N>,
    ) -> symcrys::Result<Op<N, T, Self>>;
}

impl<const N: usize, T: TimeReversal> Transformed<N, T> for () {
    fn transformed(
        op: &PointOp<N, T>,
        change: &symcrys::CoordinateChange<N>,
    ) -> symcrys::Result<PointOp<N, T>> {
        op.transformed(change)
    }
}

impl<const N: usize, T: TimeReversal> Transformed<N, T> for Vector<Rational, N> {
    fn transformed(
        op: &AffineOp<N, T>,
        change: &symcrys::CoordinateChange<N>,
    ) -> symcrys::Result<AffineOp<N, T>> {
        op.transformed(change)
    }
}

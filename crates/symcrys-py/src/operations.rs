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
/// The linear part W is an integer matrix of determinant 1 or −1, the translation part w a column
/// of fractions. An operation of a point group has no translation part; one of a group with
/// translations always has one, also where it is zero. An operation of a magnetic group also states
/// whether it is combined with time reversal. Products are exact, and so are the images of
/// directions, faces and points in fractions.
///
/// Made from its parts, where a part that is left out does not exist. The linear part is `linear`,
/// a square array-like of `int` of 1, 2 or 3 rows. Without a `translation`, an array-like of `int`
/// and `Fraction`, it is a point operation, and without a `time_reversal`, `True` or `False`, an
/// operation of a group without time reversal. In annotations, `PointOp` and `AffineOp` name the
/// operations without and with a translation part, each for the type of its time reversal, `None`
/// or `bool`.
///
/// ``str()`` writes a general position, the coordinates of the image of the point x, y, z:
/// ``x,-y,z+1/2``. An operation of a magnetic group adds the image of the magnetic moment, in whose
/// signs time reversal shows: ``-x,y,-z [u,-v,w]`` for 2′ along b. `parse` reads the text.
///
/// Raises `NotUnimodularError` for a determinant other than 1 and −1, `ValueError` for a matrix
/// that is not square of 1, 2 or 3 rows or a translation of another length, `TypeError` for an
/// entry that is no `int` or, in the translation, no `Fraction`, or a time reversal that is no
/// `bool`, and `OverflowError` for an integer or a fraction beyond the 64-bit integers.
///
/// Guide: <https://manganite.github.io/symcrys/operations.html#operations>.
///
/// >>> from fractions import Fraction
/// >>> op = SymOp([[-1, 0], [0, 1]], [Fraction(1, 2), 0])
/// >>> str(op)
/// '-x+1/2,y'
/// >>> op.point([Fraction(1, 4), Fraction(1, 3)])
/// array([Fraction(1, 4), Fraction(1, 3)], dtype=object)
/// >>> SymOp.parse("-x+1/2,y", affine=True) == op
/// True
/// >>> str(SymOp([[0, -1], [1, 0]]))
/// '-y,x'
/// >>> str(SymOp([[-1]], time_reversal=True))
/// '-x [-u]'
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
    /// Each component of `translation`, an array-like of `float`, is read as a multiple of 1/24,
    /// given exactly (0.5), rounded to three decimals or more, or computed in double precision:
    /// 0.333 and 0.3333333333333333 are 1/3. Any other number is refused; such a translation is
    /// given as a `Fraction` to the constructor. `linear` and `time_reversal` are as in the
    /// constructor.
    ///
    /// Raises `NotWrittenTranslationError` for a component that is no such multiple, such as 0.33
    /// or 0.1, `NotFiniteError` for one that is not finite, `OverflowError` for one that does not
    /// fit, `ValueError` for a translation of another length, `TypeError` for an entry that is no
    /// `float` or `int`, and the errors of the constructor for `linear` and `time_reversal`.
    ///
    /// >>> str(SymOp.read([[0, -1, 0], [1, -1, 0], [0, 0, 1]], [0.0, 0.0, 0.333333]))
    /// '-y,x-y,z+1/3'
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
    /// It is a point operation; with ``affine=True`` it has a translation part, which is zero, and
    /// with ``magnetic=True`` it is an operation of a magnetic group.
    ///
    /// Raises `ValueError` for a dimension other than 1, 2 and 3, and `TypeError` for a dimension
    /// that is no `int` or an option that is no `bool`.
    ///
    /// >>> str(SymOp.identity(3))
    /// 'x,y,z'
    /// >>> SymOp.identity(2, affine=True).translation_part()
    /// array([Fraction(0, 1), Fraction(0, 1)], dtype=object)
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
    /// The text gives the dimension, and the options say which parts are read: a point operation,
    /// with ``affine=True`` an operation with a translation part, with ``magnetic=True`` one of a
    /// magnetic group. These spellings are read as well, and change no value:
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
    /// Raises `ParseError` for a text that is no operation with these parts; where it is one with
    /// others, the message names the options to pass. Raises `NotUnimodularError` for a linear part
    /// of a determinant other than 1 and −1, `DivisionByZeroError` for a denominator of 0,
    /// `OverflowError` for a number that does not fit, and `TypeError` for a text that is no `str`
    /// or an option that is no `bool`.
    ///
    /// >>> SymOp.parse("-y,x-y,z").linear_part()
    /// array([[ 0, -1,  0],
    ///        [ 1, -1,  0],
    ///        [ 0,  0,  1]])
    /// >>> SymOp.parse("x,-y,-1", magnetic=True).time_reversal()
    /// True
    /// >>> str(SymOp.parse("-y,x-y,z+0.333", affine=True))
    /// '-y,x-y,z+1/3'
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
    /// >>> SymOp.parse("-y,x").linear_part()
    /// array([[ 0, -1],
    ///        [ 1,  0]])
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
    /// >>> SymOp.parse("x+1/2,-y", affine=True).translation_part()
    /// array([Fraction(1, 2), Fraction(0, 1)], dtype=object)
    /// >>> SymOp.parse("x,-y").translation_part() is None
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
    /// >>> SymOp.parse("-x,-1", magnetic=True).time_reversal()
    /// True
    /// >>> SymOp.parse("-x").time_reversal() is None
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
    /// >>> SymOp.parse("-x,-1", magnetic=True).has_time_reversal()
    /// True
    fn has_time_reversal(&self) -> bool {
        fn of<const N: usize, T: Reversal, W: Translation<N>>(op: &Op<N, T, W>) -> bool {
            op.has_time_reversal()
        }
        with_op!(&self.0, of())
    }

    /// The product of two operations, `other` applied first: (W₁, w₁)(W₂, w₂) = (W₁W₂, W₁w₂ + w₁).
    ///
    /// It is combined with time reversal where one of the two is and the other is not. The
    /// translation part is not reduced modulo the lattice.
    ///
    /// Raises `TypeError` for an operation with other parts (with a translation part and without,
    /// of a magnetic group and not), `ValueError` for one of another dimension, and `OverflowError`
    /// where an entry of the product does not fit.
    ///
    /// >>> four = SymOp.parse("-y,x")
    /// >>> str(four.compose(four))
    /// '-x,-y'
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
    /// The translation part is not reduced modulo the lattice.
    ///
    /// Raises `OverflowError` where an entry of the inverse does not fit.
    ///
    /// >>> str(SymOp.parse("-y,x").inverse())
    /// 'y,-x'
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
    /// Raises `ValueError` for a point of another dimension, `TypeError` for a value that is no
    /// array-like of numbers or that mixes `Fraction` and `float`, and `OverflowError` where an
    /// exact coordinate does not fit. For a point in floating point, raises `NotFiniteError` for a
    /// coordinate that is not finite and `OutOfRangeError` where a coordinate of the image exceeds
    /// the range of a `float`, or is not zero and would round to zero.
    ///
    /// >>> op = SymOp.parse("-y,x")
    /// >>> op.point([1, 0])
    /// array([Fraction(0, 1), Fraction(1, 1)], dtype=object)
    /// >>> op.point([1.0, 0.0])
    /// array([0., 1.])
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
    /// Raises `TypeError` for a value that is no `Uvw`, `ValueError` for one of another dimension,
    /// and `OverflowError` where an index of the image does not fit.
    ///
    /// >>> SymOp.parse("-y,x,z").direction(Uvw(1, 0, 0))
    /// Uvw(0, 1, 0)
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
    /// Miller indices are coordinates in the reciprocal basis, so that they change with the inverse
    /// of W, not with W: a direction that lies in the face lies in its image after the operation.
    /// The translation part does not act on a face.
    ///
    /// Raises `TypeError` for a value that is no `Hkl`, `ValueError` for one of another dimension,
    /// and `OverflowError` where an index of the image does not fit.
    ///
    /// >>> SymOp.parse("-y,x,z").face(Hkl(1, 0, 0))
    /// Hkl(0, 1, 0)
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
    /// product or an operation of a site-symmetry group, as it is given and not modulo the lattice:
    /// ``x+1,y`` is a translation, not the identity. It belongs to no setting, so that the sign of
    /// its axis can differ from that in a setting (`OperationDescription.axis`).
    ///
    /// Raises `InvalidInputError` where the linear part is no operation of a crystallographic point
    /// group, such as ``x+y,y``, `OverflowError` where a field of the description does not fit, and
    /// `TypeError` for a point operation or an operation of a magnetic group.
    ///
    /// >>> glide = SymOp.parse("-x+1,y+1/2", affine=True).describe()
    /// >>> glide.kind, str(glide.location)
    /// (<AffineOperationKind.GlideReflection: 'glide reflection'>, '1/2,y')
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

    /// The operation in the coordinate system to which a change (P, p) leads: W′ = P⁻¹WP and
    /// w′ = P⁻¹(w + (W − I)p), with the same time reversal.
    ///
    /// The translation part is not reduced modulo the lattice. A point operation takes a change
    /// without a shift of origin: it fixes the origin, and from another one it would have a
    /// translation part.
    ///
    /// Raises `InvalidInputError` where W′ is no integer matrix, as the operation does not keep the
    /// lattice of the new basis vectors, `NotChangeOfBasisError` for a point operation and a change
    /// with a shift of origin, `OverflowError` where an entry does not fit, `TypeError` for a value
    /// that is no `CoordinateChange`, and `ValueError` for one of another dimension.
    ///
    /// >>> change = CoordinateChange([[0, 1], [1, 0]], [0, 0])
    /// >>> str(SymOp.parse("-x,y").transformed(change))
    /// 'x,-y'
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

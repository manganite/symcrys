//! The conversions of the boundary (`crates/MAPPING.md`, rule N and decision 8): integers of
//! Python as the crate's 64-bit integers, refused as an overflow beyond them; `Fraction` as the
//! crate's `Rational`, refused as an overflow where a part reaches 2⁶³ in magnitude; array-likes,
//! a `NumPy` array or nested sequences, as the crate's vectors and matrices, exact or in floating
//! point by the types of their entries; and the vectors and matrices of a result as `NumPy` arrays
//! that are not writeable. The refusals of the boundary, and those of the crate with the operation
//! named as the caller called it, are [`Refusal`]s, raised as the errors of Python (rule X).

use numpy::{Element, PyArray1, PyArrayMethods, PyUntypedArray};
use pyo3::IntoPyObjectExt;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::{
    Borrowed, Bound, FromPyObject, IntoPyObject, Py, PyAny, PyAnyMethods, PyErr, Python,
};
use pyo3::sync::PyOnceLock;
use pyo3::types::{
    PyBool, PyBytes, PyDict, PyDictMethods, PyFloat, PyFloatMethods, PyInt, PySequence,
    PySequenceMethods, PyString, PyStringMethods, PyType, PyTypeMethods,
};
use symcrys::{Matrix, Rational, Vector};

use crate::errors;

/// Why the boundary refuses a call, raised as the error of Python that
/// [`From<Refusal> for PyErr`](Refusal#impl-From<Refusal>-for-PyErr) makes of it (rule X).
#[derive(Debug)]
pub(crate) enum Refusal {
    /// A value of the wrong type: a `TypeError` with the binding's text.
    Type(String),
    /// A value of the wrong shape, length or dimension: a `ValueError` with the binding's text.
    Value(String),
    /// A value the crate refuses, in the public function `operation` of the package, as the caller
    /// called it.
    Crate {
        error: symcrys::Error,
        operation: &'static str,
    },
    /// An integer or a fraction beyond those the crate holds: the crate's `Overflow` of
    /// `operation`, with the binding's text (rule N).
    Overflow {
        operation: &'static str,
        message: String,
    },
    /// An error that Python raised on the way (an item of a caller's sequence that raises), raised
    /// as it is.
    Python(PyErr),
}

impl From<Refusal> for PyErr {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Type(message) => PyTypeError::new_err(message),
            Refusal::Value(message) => PyValueError::new_err(message),
            Refusal::Crate { error, operation } => {
                Python::attach(|py| errors::raised(py, error, operation))
            }
            Refusal::Overflow { operation, message } => {
                Python::attach(|py| errors::overflow(py, operation, message))
            }
            Refusal::Python(error) => error,
        }
    }
}

/// The result of a function of the boundary.
pub(crate) type Result<T> = std::result::Result<T, Refusal>;

/// A result of the crate in the public function `operation` of the package: its error a
/// [`Refusal::Crate`].
pub(crate) trait Of<T> {
    /// The result, its error named by `operation`.
    fn of(self, operation: &'static str) -> Result<T>;
}

impl<T> Of<T> for symcrys::Result<T> {
    fn of(self, operation: &'static str) -> Result<T> {
        self.map_err(|error| Refusal::Crate { error, operation })
    }
}

impl From<PyErr> for Refusal {
    fn from(error: PyErr) -> Self {
        Refusal::Python(error)
    }
}

/// Where an input is: the argument of the function as the caller passed it, and the entry of an
/// array-like, for the text of a refusal.
#[derive(Clone, Copy)]
pub(crate) struct Place<'a> {
    /// The public function of the package, as the caller called it (`CoordinateChange.point`).
    pub(crate) operation: &'static str,
    /// The name of the argument (`x`, `linear`).
    pub(crate) argument: &'a str,
    /// The row of a matrix, where the entry is one.
    row: Option<usize>,
    /// The entry of a vector or of a row.
    entry: Option<usize>,
}

impl<'a> Place<'a> {
    /// The argument `argument` of `operation`.
    pub(crate) const fn argument(operation: &'static str, argument: &'a str) -> Self {
        Self {
            operation,
            argument,
            row: None,
            entry: None,
        }
    }

    /// The row `row` of the argument.
    const fn row(self, row: usize) -> Self {
        Self {
            row: Some(row),
            ..self
        }
    }

    /// The entry `entry` of the argument or of its row.
    const fn entry(self, entry: usize) -> Self {
        Self {
            entry: Some(entry),
            ..self
        }
    }
}

impl std::fmt::Display for Place<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(entry) = self.entry {
            write!(f, "entry {entry} of ")?;
        }
        if let Some(row) = self.row {
            write!(f, "row {row} of ")?;
        }
        write!(f, "{}", self.argument)
    }
}

/// The name of the type of a value of Python, as a refusal names it (`float`, `str`,
/// `numpy.float32`).
pub(crate) fn type_name(value: &Bound<'_, PyAny>) -> String {
    let ty = value.get_type();
    let name = ty
        .qualname()
        .map_or_else(|_| "an object".to_owned(), |n| n.to_string());
    match ty.module() {
        Ok(module) if module.to_str().is_ok_and(|m| m != "builtins") => format!("{module}.{name}"),
        _ => name,
    }
}

/// The largest magnitude of the numerator and the denominator of a `Rational`, 2⁶³ − 1: the crate
/// holds fractions whose parts lie below 2⁶³ in magnitude.
const LARGEST_PART: i64 = i64::MAX;

/// A text on the integers the crate holds, for the refusal of an integer beyond them.
const INTEGERS: &str = "beyond −2⁶³ to 2⁶³ − 1, the integers that the crate holds";

/// A text on the fractions the crate holds, for the refusal of a fraction beyond them.
const FRACTIONS: &str = concat!(
    "beyond the fractions that the crate holds, ",
    "whose numerator and denominator lie below 2⁶³ in magnitude"
);

/// `n` and the noun of what it counts, in the singular for 1 (`1 entry`, `2 rows`).
fn counted(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

/// `fractions.Fraction`, imported once.
static FRACTION: PyOnceLock<Py<PyType>> = PyOnceLock::new();

/// The class `fractions.Fraction`.
fn fraction_class(py: Python<'_>) -> Result<&Bound<'_, PyType>> {
    Ok(FRACTION.import(py, "fractions", "Fraction")?)
}

/// `numpy.bool_`, imported once.
static NUMPY_BOOL: PyOnceLock<Py<PyType>> = PyOnceLock::new();

/// The class of `NumPy`'s booleans, `numpy.bool_`, which Python also reads as an integer.
fn numpy_bool(py: Python<'_>) -> Result<&Bound<'_, PyType>> {
    Ok(NUMPY_BOOL.import(py, "numpy", "bool_")?)
}

/// An integer of a caller at `place`: an `int`, or an object that Python reads as an integer
/// (`numpy.int64`), not a `bool`; beyond the 64-bit integers of the crate, an overflow (rule N).
pub(crate) fn integer(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<i64> {
    match read_entry(value, place)? {
        Entry::Integer(n) => Ok(n),
        _ => Err(Refusal::Type(format!(
            "{}: {place} must be an int, not {}",
            place.operation,
            type_name(value)
        ))),
    }
}

/// An index or a count of a caller at `place` (a dimension): a non-negative integer, as
/// [`integer`] reads it.
pub(crate) fn count(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<usize> {
    let n = integer(value, place)?;
    usize::try_from(n).map_err(|_| {
        Refusal::Value(format!(
            "{}: {place} is {n}, where an index or a count is 0 or more",
            place.operation
        ))
    })
}

/// A keyword argument of a caller whose default is the crate's (a tolerance, whose default is
/// `EPSILON`): the value as given, which the function that takes it reads, or none where the
/// caller gives none, so that the crate applies its default. The signature of the function shows
/// its default as `...`, as it is no value that the binding writes (rule O).
#[derive(Default)]
pub(crate) struct Keyword<'py>(pub(crate) Option<Bound<'py, PyAny>>);

impl<'a, 'py> FromPyObject<'a, 'py> for Keyword<'py> {
    type Error = PyErr;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> std::result::Result<Self, PyErr> {
        Ok(Self(Some(obj.to_owned())))
    }
}

/// A number of a caller at `place`: a `float` or an integer, as a floating-point number.
pub(crate) fn float(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<f64> {
    match read_entry(value, place)? {
        Entry::Float(x) => Ok(x),
        // Rounded to the nearest `f64`, ties to even, as Python converts an `int` to a `float`.
        #[allow(clippy::cast_precision_loss)]
        Entry::Integer(n) => Ok(n as f64),
        Entry::Fraction(_) => Err(Refusal::Type(format!(
            "{}: {place} must be a float, not {}",
            place.operation,
            type_name(value)
        ))),
    }
}

/// An entry of an array-like of a caller, as its type gives it (decision 8).
#[derive(Clone, Copy)]
pub(crate) enum Entry {
    /// An `int`, or an object that Python reads as an integer (`numpy.int64`): exact.
    Integer(i64),
    /// A `Fraction`: exact.
    Fraction(Rational),
    /// A `float` (`numpy.float64` included): floating point.
    Float(f64),
}

/// The entry `value` at `place`, refused where it is of no type of decision 8: an integer or a
/// fraction beyond those the crate holds is an overflow (rule N), and `bool` (also `NumPy`'s) is no
/// number.
fn read_entry(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Entry> {
    let py = value.py();
    let wrong_type = || {
        Refusal::Type(format!(
            "{}: {place} must be an int, a Fraction or a float, not {}",
            place.operation,
            type_name(value)
        ))
    };
    if value.is_instance_of::<PyBool>() || value.is_instance(numpy_bool(py)?)? {
        return Err(wrong_type());
    }
    if let Ok(x) = value.cast::<PyFloat>() {
        return Ok(Entry::Float(x.value()));
    }
    if value.is_instance(fraction_class(py)?)? {
        let part = |name: &str| -> Result<i64> {
            let part = value.getattr(name)?;
            part.extract::<i64>()
                .ok()
                .filter(|n| n.unsigned_abs() <= LARGEST_PART.unsigned_abs())
                .ok_or_else(|| Refusal::Overflow {
                    operation: place.operation,
                    message: format!(
                        "{}: {place} is {value}, {FRACTIONS}: pass a fraction whose parts lie \
                         below it",
                        place.operation
                    ),
                })
        };
        let (numerator, denominator) = (part("numerator")?, part("denominator")?);
        return Rational::new(numerator, denominator)
            .of(place.operation)
            .map(Entry::Fraction);
    }
    let integer = if value.is_instance_of::<PyInt>() {
        value.clone()
    } else if value.hasattr("__index__")? {
        value.call_method0("__index__")?
    } else {
        return Err(wrong_type());
    };
    integer
        .extract::<i64>()
        .map(Entry::Integer)
        .map_err(|_| Refusal::Overflow {
            operation: place.operation,
            message: format!(
                "{}: {place} is {integer}, {INTEGERS}: pass an integer within them",
                place.operation
            ),
        })
}

/// The sequence of an array-like at `place`: a sequence, not a text, or a `NumPy` array as the
/// nested lists of its entries as Python reads them (`tolist`), so that the type of each entry
/// decides as in a sequence (decision 8).
fn sequence<'py>(
    value: &Bound<'py, PyAny>,
    place: Place<'_>,
    of_what: &str,
) -> Result<Bound<'py, PySequence>> {
    let refused = |value: &Bound<'py, PyAny>| {
        Refusal::Type(format!(
            "{}: {place} must be {of_what}, not {}",
            place.operation,
            type_name(value)
        ))
    };
    let value = if value.cast::<PyUntypedArray>().is_ok() {
        value.call_method0("tolist")?
    } else {
        value.clone()
    };
    if value.is_instance_of::<PyString>() || value.is_instance_of::<PyBytes>() {
        return Err(refused(&value));
    }
    value
        .cast::<PySequence>()
        .cloned()
        .map_err(|_| refused(&value))
}

/// The entries of a one-dimensional array-like at `place`.
fn vector_entries(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Vec<Entry>> {
    let sequence = sequence(value, place, "a sequence of numbers or an array")?;
    let length = sequence.len()?;
    (0..length)
        .map(|i| read_entry(&sequence.get_item(i)?, place.entry(i)))
        .collect()
}

/// The rows of a two-dimensional array-like at `place`, each of the length of the number of rows.
fn matrix_entries(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Vec<Vec<Entry>>> {
    let sequence = sequence(value, place, "a sequence of rows or an array")?;
    let rows = sequence.len()?;
    (0..rows)
        .map(|i| {
            let row = vector_entries(&sequence.get_item(i)?, place.row(i))?;
            if row.len() == rows {
                Ok(row)
            } else {
                Err(Refusal::Value(format!(
                    "{}: {} has {}, where {place} has {}: pass a square matrix",
                    place.operation,
                    place.row(i),
                    counted(row.len(), "entry", "entries"),
                    counted(rows, "row", "rows"),
                )))
            }
        })
        .collect()
}

/// Whether entries are exact or in floating point (decision 8).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Every entry an `int` or a `Fraction`.
    Exact,
    /// At least one `float`, and no `Fraction`.
    Float,
}

/// The kind of the entries at `place`: floating point where one is a `float`, a `Fraction` beside
/// a `float` refused.
fn kind_of<'e>(entries: impl IntoIterator<Item = &'e Entry>, place: Place<'_>) -> Result<Kind> {
    let (mut fraction, mut float) = (false, false);
    for entry in entries {
        match entry {
            Entry::Integer(_) => {}
            Entry::Fraction(_) => fraction = true,
            Entry::Float(_) => float = true,
        }
    }
    match (fraction, float) {
        (true, true) => Err(Refusal::Type(format!(
            "{}: {place} holds Fraction and float entries: pass exact entries (int, Fraction) or \
             floating-point ones (float, int)",
            place.operation
        ))),
        (_, true) => Ok(Kind::Float),
        _ => Ok(Kind::Exact),
    }
}

/// The value of an entry of the kind of an array-like.
pub(crate) trait FromEntry: Sized {
    /// The entry at `place` as a value of this type, refused where it is of another kind.
    fn from_entry(entry: Entry, place: Place<'_>) -> Result<Self>;
}

impl FromEntry for Rational {
    fn from_entry(entry: Entry, place: Place<'_>) -> Result<Self> {
        match entry {
            Entry::Fraction(r) => Ok(r),
            Entry::Integer(n) => Rational::try_from(n).map_err(|_| Refusal::Overflow {
                operation: place.operation,
                message: format!(
                    "{}: {place} is {n}, {FRACTIONS}: pass an integer of smaller magnitude",
                    place.operation
                ),
            }),
            Entry::Float(_) => Err(Refusal::Type(format!(
                "{}: {place} must be an int or a Fraction, not float",
                place.operation
            ))),
        }
    }
}

impl FromEntry for f64 {
    fn from_entry(entry: Entry, place: Place<'_>) -> Result<Self> {
        match entry {
            Entry::Float(x) => Ok(x),
            // Rounded to the nearest `f64`, ties to even, as Python converts an `int` to a
            // `float` and NumPy an array of `int` and `float`.
            #[allow(clippy::cast_precision_loss)]
            Entry::Integer(n) => Ok(n as f64),
            Entry::Fraction(_) => Err(Refusal::Type(format!(
                "{}: {place} must be a float or an int, not fractions.Fraction",
                place.operation
            ))),
        }
    }
}

/// A one-dimensional array-like of a caller, read as its entries give it.
pub(crate) struct VectorInput<'a> {
    entries: Vec<Entry>,
    place: Place<'a>,
}

impl<'a> VectorInput<'a> {
    /// The array-like `value`, the argument at `place`.
    pub(crate) fn read(value: &Bound<'_, PyAny>, place: Place<'a>) -> Result<Self> {
        Ok(Self {
            entries: vector_entries(value, place)?,
            place,
        })
    }

    /// Exact or in floating point, by its entries (decision 8).
    pub(crate) fn kind(&self) -> Result<Kind> {
        kind_of(&self.entries, self.place)
    }

    /// The vector of the dimension `N` with entries of the type `T`; another number of entries is
    /// refused, a `ValueError` that names `what` as of the dimension `N`.
    pub(crate) fn vector<T: FromEntry, const N: usize>(self, what: &str) -> Result<Vector<T, N>> {
        let place = self.place;
        if self.entries.len() != N {
            return Err(Refusal::Value(format!(
                "{}: {place} has {}, where {what} is of dimension {N}",
                place.operation,
                counted(self.entries.len(), "entry", "entries")
            )));
        }
        let values = self
            .entries
            .into_iter()
            .enumerate()
            .map(|(i, e)| T::from_entry(e, place.entry(i)))
            .collect::<Result<Vec<T>>>()?;
        let array: [T; N] = values
            .try_into()
            .unwrap_or_else(|_| unreachable!("the length is checked above"));
        Ok(Vector::from(array))
    }
}

/// A square two-dimensional array-like of a caller, read as its entries give it.
pub(crate) struct MatrixInput<'a> {
    rows: Vec<Vec<Entry>>,
    place: Place<'a>,
}

impl<'a> MatrixInput<'a> {
    /// The array-like `value`, the argument at `place`; rows of another length than the number of
    /// rows are refused.
    pub(crate) fn read(value: &Bound<'_, PyAny>, place: Place<'a>) -> Result<Self> {
        Ok(Self {
            rows: matrix_entries(value, place)?,
            place,
        })
    }

    /// The number of its rows.
    pub(crate) fn len(&self) -> usize {
        self.rows.len()
    }

    /// The matrix of the dimension `N` with entries of the type `T`; another number of rows is
    /// refused, a `ValueError` that names `what` as of the dimension `N`.
    pub(crate) fn matrix<T: FromEntry, const N: usize>(self, what: &str) -> Result<Matrix<T, N>> {
        let place = self.place;
        if self.rows.len() != N {
            return Err(Refusal::Value(format!(
                "{}: {place} has {}, where {what} is of dimension {N}",
                place.operation,
                counted(self.rows.len(), "row", "rows")
            )));
        }
        let rows = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(i, row)| {
                VectorInput {
                    entries: row,
                    place: place.row(i),
                }
                .vector::<T, N>(what)
                .map(<[T; N]>::from)
            })
            .collect::<Result<Vec<[T; N]>>>()?;
        let array: [[T; N]; N] = rows
            .try_into()
            .unwrap_or_else(|_| unreachable!("the number of rows is checked above"));
        Ok(Matrix::from(array))
    }
}

/// How a caller gives a dimension.
#[derive(Clone, Copy)]
pub(crate) enum GivenAs {
    /// The number of the rows of a matrix.
    Rows,
    /// An argument of its own (`dimension`).
    Argument,
}

/// The dimension `n`, 1, 2 or 3, of which the crate has its types, of the data at `place` (its
/// number of rows, `Rows`) or given as the argument at `place` (`Argument`); another is refused
/// with a `ValueError`.
pub(crate) fn dimension(n: usize, place: Place<'_>, given_as: GivenAs) -> Result<usize> {
    if (1..=3).contains(&n) {
        return Ok(n);
    }
    let given = match given_as {
        GivenAs::Rows => format!("{place} has {}", counted(n, "row", "rows")),
        GivenAs::Argument => format!("{place} is {n}"),
    };
    Err(Refusal::Value(format!(
        "{}: {given}, where the crate takes the dimensions 1, 2 and 3",
        place.operation
    )))
}

/// Calls `$f::<N>($args)` for the dimension `$n`, 1, 2 or 3, which [`dimension`] has checked.
macro_rules! by_dimension {
    ($n:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match $n {
            1 => $f::<1>($($arg),*),
            2 => $f::<2>($($arg),*),
            _ => $f::<3>($($arg),*),
        }
    };
}
pub(crate) use by_dimension;

/// An entry of a result, as the entry of a `NumPy` array: an `int64`, a `float64` or, for a
/// `Rational`, a `Fraction` in an array of `object` (rule N).
pub(crate) trait ToEntry: Copy {
    /// The element of the `NumPy` array.
    type Element: Element;

    /// The entry as an element.
    fn to_element(self, py: Python<'_>) -> Result<Self::Element>;
}

impl ToEntry for i64 {
    type Element = i64;

    fn to_element(self, _: Python<'_>) -> Result<i64> {
        Ok(self)
    }
}

impl ToEntry for f64 {
    type Element = f64;

    fn to_element(self, _: Python<'_>) -> Result<f64> {
        Ok(self)
    }
}

impl ToEntry for Rational {
    type Element = Py<PyAny>;

    fn to_element(self, py: Python<'_>) -> Result<Py<PyAny>> {
        Ok(fraction(py, self)?.unbind())
    }
}

/// A `Rational` of a result as a `Fraction`.
pub(crate) fn fraction(py: Python<'_>, r: Rational) -> Result<Bound<'_, PyAny>> {
    Ok(fraction_class(py)?.call1((r.numer(), r.denom()))?)
}

/// The entries as a `NumPy` array of the shape `shape`, not writeable (rule N).
fn array<'py, T: ToEntry>(
    py: Python<'py>,
    entries: impl IntoIterator<Item = T>,
    shape: &[usize],
) -> Result<Bound<'py, PyAny>> {
    let elements = entries
        .into_iter()
        .map(|e| e.to_element(py))
        .collect::<Result<Vec<_>>>()?;
    let array = PyArray1::from_vec(py, elements).reshape(shape)?.into_any();
    let options = PyDict::new(py);
    options.set_item("write", false)?;
    array.call_method("setflags", (), Some(&options))?;
    Ok(array)
}

/// A vector of a result as a one-dimensional `NumPy` array, not writeable (rule N).
pub(crate) fn vector_result<'py, T: ToEntry, const N: usize>(
    py: Python<'py>,
    v: &Vector<T, N>,
) -> Result<Bound<'py, PyAny>> {
    array(py, <[T; N]>::from(*v), &[N])
}

/// A matrix of a result as a two-dimensional `NumPy` array, not writeable (rule N).
pub(crate) fn matrix_result<'py, T: ToEntry, const N: usize>(
    py: Python<'py>,
    m: &Matrix<T, N>,
) -> Result<Bound<'py, PyAny>> {
    array(py, <[[T; N]; N]>::from(*m).into_iter().flatten(), &[N, N])
}

/// A value of the boundary as an object of Python.
pub(crate) fn object<'py, T: IntoPyObject<'py>>(
    py: Python<'py>,
    value: T,
) -> Result<Bound<'py, PyAny>> {
    Ok(value.into_bound_py_any(py)?)
}

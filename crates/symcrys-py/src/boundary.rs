//! The conversions of the boundary (`crates/MAPPING.md`, rule N and decision 8): integers of
//! Python as the crate's 64-bit integers, refused as an overflow beyond them; `Fraction` as the
//! crate's `Rational`, refused as an overflow where a part reaches 2⁶³ in magnitude; array-likes,
//! a `NumPy` array or nested sequences, as the crate's vectors and matrices, exact or in floating
//! point by the types of their entries; and the vectors and matrices of a result as `NumPy` arrays
//! that are not writeable. The refusals of the boundary, and those of the crate with the operation
//! named as the caller called it, are [`Refusal`]s, raised as the errors of Python (rule X).

use numpy::{
    Element, PyArray1, PyArrayDescr, PyArrayDescrMethods, PyArrayMethods, PyUntypedArray,
    PyUntypedArrayMethods,
};
use pyo3::IntoPyObjectExt;
use pyo3::exceptions::{PyException, PyTypeError, PyValueError};
use pyo3::prelude::{
    Borrowed, Bound, FromPyObject, IntoPyObject, Py, PyAny, PyAnyMethods, PyErr, Python,
};
use pyo3::sync::PyOnceLock;
use pyo3::types::{
    PyBool, PyBoolMethods, PyBytes, PyBytesMethods, PyDict, PyDictMethods, PyFloat, PyFloatMethods,
    PyFrozenSet, PyFrozenSetMethods, PyInt, PyList, PyListMethods, PySequence, PySequenceMethods,
    PyString, PyStringMethods, PyTuple, PyType, PyTypeMethods,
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
    /// called it, followed by the binding's sentence on a remedy in its own API where there is one
    /// ([`Refusal::remedied`]).
    Crate {
        error: symcrys::Error,
        operation: &'static str,
        remedy: Option<String>,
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
            Refusal::Crate {
                error,
                operation,
                remedy,
            } => Python::attach(|py| errors::raised(py, error, operation, remedy.as_deref())),
            Refusal::Overflow { operation, message } => {
                Python::attach(|py| errors::overflow(py, operation, message))
            }
            Refusal::Python(error) => error,
        }
    }
}

impl Refusal {
    /// The refusal of the crate with the binding's sentence on a remedy that lies in the
    /// binding's own API (an option, an argument), written after the crate's text, which it never
    /// changes (`crates/MAPPING.md`, rule X): `remedy` is asked only of a refusal of the crate, and
    /// only where it is one; any other refusal is kept as it is. Every such sentence of the
    /// package passes here.
    pub(crate) fn remedied(self, remedy: impl FnOnce() -> Option<String>) -> Self {
        match self {
            Self::Crate {
                error,
                operation,
                remedy: None,
            } => Self::Crate {
                error,
                operation,
                remedy: remedy(),
            },
            other => other,
        }
    }
}

/// The binding's sentence on a remedy in its own API ([`Refusal::remedied`]): what the crate reads
/// the input as, which the binding has asked the crate, and what to pass for it, written as the
/// caller writes it in Python (`crates/MAPPING.md`, rule X).
pub(crate) fn remedy(read: &str, pass: &str) -> String {
    format!("symcrys reads it {read}: pass {pass}")
}

/// The sentence on the argument `name` (`the dimension`, `the family`) of a text that the crate
/// refuses in the value given and reads in the values `read`, each asked of the crate; `None`
/// where it reads it in none.
pub(crate) fn remedy_of_argument(name: &str, read: &[String]) -> Option<String> {
    match read {
        [] => None,
        [value] => Some(remedy(
            &format!("in {name} {value}"),
            &format!("{value} as {name}"),
        )),
        [rest @ .., last] => Some(remedy(
            &format!("in {name} {} or {last}", rest.join(", ")),
            &format!("one of them as {name}"),
        )),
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
        self.map_err(|error| Refusal::Crate {
            error,
            operation,
            remedy: None,
        })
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
    pub(crate) const fn entry(self, entry: usize) -> Self {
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
const INTEGERS: &str = "beyond −2⁶³ to 2⁶³ − 1, the integers that symcrys holds";

/// A text on the fractions the crate holds, for the refusal of an integer beyond them where a
/// fraction is asked.
const FRACTIONS: &str = concat!(
    "beyond the fractions that symcrys holds, ",
    "whose numerator and denominator lie below 2⁶³ in magnitude"
);

/// A text on the parts of the fractions the crate holds, for the refusal of the numerator or the
/// denominator of a `Fraction` beyond them.
const PARTS: &str = concat!(
    "beyond −(2⁶³ − 1) to 2⁶³ − 1, ",
    "the numerators and denominators of the fractions that symcrys holds"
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

/// `numbers.Number`, imported once: the numbers of Python and of `NumPy`.
static NUMBER: PyOnceLock<Py<PyType>> = PyOnceLock::new();

/// `numpy.floating`, imported once: the floating-point scalars of `NumPy`, of every precision.
static NUMPY_FLOATING: PyOnceLock<Py<PyType>> = PyOnceLock::new();

/// `numpy.timedelta64`, imported once: a duration, which `NumPy` counts among its integers.
static NUMPY_TIMEDELTA: PyOnceLock<Py<PyType>> = PyOnceLock::new();

/// `numpy.datetime64`, imported once: a time, which has `__array__` as every scalar of `NumPy`.
static NUMPY_DATETIME: PyOnceLock<Py<PyType>> = PyOnceLock::new();

/// `numpy.asanyarray`, imported once.
static ASANYARRAY: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

/// `numpy.asarray`, imported once.
static ASARRAY: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

/// Whether `value` is of a class registered as a number (`numbers.Number`), `NumPy`'s duration
/// `numpy.timedelta64` among them.
fn is_registered_number(value: &Bound<'_, PyAny>) -> Result<bool> {
    Ok(value.is_instance(NUMBER.import(value.py(), "numbers", "Number")?)?)
}

/// Whether `value` is a number of Python or of `NumPy` (`numbers.Number`), of any type; a duration
/// (`numpy.timedelta64`) is none.
pub(crate) fn is_number(value: &Bound<'_, PyAny>) -> Result<bool> {
    let duration = NUMPY_TIMEDELTA.import(value.py(), "numpy", "timedelta64")?;
    Ok(is_registered_number(value)? && !value.is_instance(duration)?)
}

/// Whether `value` is a sequence or an object that `NumPy` reads as an array (`__array__`), not a
/// text, a number, or a time or duration of `NumPy`.
pub(crate) fn is_sequence(value: &Bound<'_, PyAny>) -> Result<bool> {
    if value.is_instance_of::<PyString>()
        || value.is_instance_of::<PyBytes>()
        || is_registered_number(value)?
        || value.is_instance(NUMPY_DATETIME.import(value.py(), "numpy", "datetime64")?)?
    {
        return Ok(false);
    }
    Ok(value.cast::<PySequence>().is_ok() || value.hasattr("__array__")?)
}

/// The types of `Fraction` and of the scalars of `NumPy`, made once.
static PLAIN: PyOnceLock<Py<PyFrozenSet>> = PyOnceLock::new();

/// Whether `value` is of a type of Python or of `NumPy` itself, no subclass of one, and so without
/// a unit: most entries are, which are told from the others here without a look at an attribute.
fn is_plain(value: &Bound<'_, PyAny>) -> Result<bool> {
    if value.cast_exact::<PyFloat>().is_ok() || value.cast_exact::<PyInt>().is_ok() {
        return Ok(true);
    }
    let py = value.py();
    let plain = PLAIN.get_or_try_init(py, || -> Result<_> {
        let scalars = py.import("numpy")?.getattr("sctypeDict")?;
        let mut types = scalars
            .call_method0("values")?
            .try_iter()?
            .collect::<pyo3::PyResult<Vec<_>>>()?;
        types.push(fraction_class(py)?.clone().into_any());
        Ok(PyFrozenSet::new(py, types)?.unbind())
    })?;
    Ok(plain.bind(py).contains(value.get_type())?)
}

/// Whether `unit`, what `value` has as its attribute `unit` or `units`, is a unit of measurement: an
/// object with powers that is no number, text or sequence and no array, but for a unit that is
/// itself a single value of the class of `value`. A column or a coordinate of this name, a text
/// and `None` are none.
fn is_unit(unit: &Bound<'_, PyAny>, value: &Bound<'_, PyAny>) -> Result<bool> {
    if !unit.get_type().hasattr("__pow__")? || is_registered_number(unit)? {
        return Ok(false);
    }
    if !is_sequence(unit)? {
        return Ok(!unit.is_instance_of::<PyString>());
    }
    Ok(unit
        .cast::<PyUntypedArray>()
        .is_ok_and(|array| array.ndim() == 0)
        && unit.cast_exact::<PyUntypedArray>().is_err()
        && unit.get_type().is(value.get_type()))
}

/// Whether the unit `unit` is that of a plain number: equal to its power 0 and written as that is,
/// which a dimensionless unit with a scale (nm/Å) or a name (radian) is not.
fn is_plain_unit(unit: &Bound<'_, PyAny>) -> pyo3::PyResult<bool> {
    let one = unit.pow(0, unit.py().None())?;
    Ok(unit.eq(&one)? && unit.str()?.to_str()? == one.str()?.to_str()?)
}

/// The result of a look at an object of a caller that the caller has not asked for: `None` where it
/// raises an exception, but for one that no program catches as an error (`KeyboardInterrupt`).
fn if_any<T>(py: Python<'_>, result: pyo3::PyResult<T>) -> Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.is_instance_of::<PyException>(py) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// What `value`, an object other than an array of `NumPy`, holds as its attribute `data` (the
/// array of xarray).
fn data_of<'py>(value: &Bound<'py, PyAny>) -> Result<Option<Bound<'py, PyAny>>> {
    if value.cast::<PyUntypedArray>().is_ok() {
        return Ok(None);
    }
    Ok(if_any(value.py(), value.getattr_opt("data"))?.flatten())
}

/// The unit of `value`, its attribute `unit` or `units` (Astropy, pint, unyt), and whether it is
/// that of a plain number.
fn unit_of<'py>(value: &Bound<'py, PyAny>) -> Result<Option<(Bound<'py, PyAny>, bool)>> {
    let mut plain = None;
    for name in ["unit", "units"] {
        let Some(unit) = value.getattr_opt(name)? else {
            continue;
        };
        if !is_unit(&unit, value)? {
            continue;
        }
        // A unit without a power 0 is no unit of a plain number.
        if if_any(value.py(), is_plain_unit(&unit))? != Some(true) {
            return Ok(Some((unit, false)));
        }
        plain = Some((unit, true));
    }
    Ok(plain)
}

/// Refuses the value at `place` where it has a unit other than that of a plain number
/// ([`unit_of`]), which its conversion to numbers drops: a `TypeError`, as for a duration of
/// `NumPy`, since the unit says what kind of value all its numbers are. Whether it has that of a
/// plain number is the result.
fn refuse_unit(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<bool> {
    let unit = match unit_of(value)? {
        None => return Ok(false),
        Some((_, true)) => return Ok(true),
        Some((unit, false)) => unit,
    };
    let written = if_any(value.py(), unit.str())?.map_or(String::new(), |u| format!(" ({u})"));
    Err(Refusal::Type(format!(
        "{}: {place} has a unit{written}: pass plain numbers in the unit asked for, for \
         coordinates the ratios to the cell edges, both in the same unit",
        place.operation
    )))
}

/// Refuses the array `array` that `NumPy` has made of `value` at `place`, an object that is no
/// array of `NumPy` itself, where it holds a floating-point number of magnitude 2⁵³ or more, also
/// where the object held it as one: integers beside floating-point numbers (a table of pandas)
/// become such numbers, rounded, and nothing tells them from others. An overflow, as such an
/// integer is in a sequence (rule N).
fn refuse_rounded(
    value: &Bound<'_, PyAny>,
    array: &Bound<'_, PyUntypedArray>,
    place: Place<'_>,
) -> Result<()> {
    const BOUND: f64 = 9_007_199_254_740_992.0;
    let refuse = |entries: &Bound<'_, PyAny>, place: Place<'_>| -> Result<()> {
        for (i, entry) in entries.try_iter()?.enumerate() {
            let entry = entry?;
            let x = entry.extract::<f64>()?;
            if x.is_finite() && x.abs() >= BOUND {
                return Err(Refusal::Overflow {
                    operation: place.operation,
                    message: format!(
                        "{}: {} is {entry} in the array that NumPy makes of the {}, where an \
                         integer beyond 2**53 is rounded and not told from a float: pass \
                         numpy.asarray of it to take the numbers as they are, or, where all are \
                         integers or fractions, an array of the type object",
                        place.operation,
                        place.entry(i),
                        type_name(value)
                    ),
                });
            }
        }
        Ok(())
    };
    if array.dtype().kind() != b'f' {
        return Ok(());
    }
    match array.ndim() {
        1 => refuse(array.call_method0("tolist")?.as_any(), place),
        2 => array
            .call_method0("tolist")?
            .try_iter()?
            .enumerate()
            .try_for_each(|(i, row)| refuse(&row?, place.row(i))),
        _ => Ok(()),
    }
}

/// Whether an array of the type `dtype` holds booleans alone, or records of them.
fn is_boolean_type(dtype: &Bound<'_, PyArrayDescr>) -> Result<bool> {
    let Some(names) = dtype.names() else {
        return Ok(dtype.kind() == b'b');
    };
    for name in names {
        if !is_boolean_type(&dtype.get_field(&name)?.0.base())? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether an entry of `array` is masked by the mask of `value`, the array itself or an object with
/// a unit that it was made of. A subclass of `numpy.ndarray` has its mask as the attribute `mask`,
/// which pint passes on from the array it holds: what `NumPy` reads as booleans, for an array of records as records of them,
/// one for each entry or a single one for all. An attribute `mask` of another type or shape is no
/// mask, as is a column of an array of records that has this name.
fn has_masked_entry(value: &Bound<'_, PyAny>, array: &Bound<'_, PyUntypedArray>) -> Result<bool> {
    let py = array.py();
    let Some(mask) = value.getattr_opt("mask")? else {
        return Ok(false);
    };
    let mask = match ASARRAY.import(py, "numpy", "asarray")?.call1((mask,)) {
        Ok(mask) => mask.cast_into::<PyUntypedArray>().map_err(PyErr::from)?,
        // What `NumPy` reads as no array is no mask.
        Err(error)
            if error.is_instance_of::<PyValueError>(py)
                || error.is_instance_of::<PyTypeError>(py) =>
        {
            return Ok(false);
        }
        Err(error) => return Err(error.into()),
    };
    if !(mask.ndim() == 0 || mask.shape() == array.shape())
        || mask.dtype().has_fields() != array.dtype().has_fields()
        || !is_boolean_type(&mask.dtype())?
    {
        return Ok(false);
    }
    let bytes = mask
        .call_method0("tobytes")?
        .cast_into::<PyBytes>()
        .map_err(PyErr::from)?;
    Ok(bytes.as_bytes().iter().any(|&b| b != 0))
}

/// Refuses the value at `place` where it is an array of `NumPy` with a masked entry
/// (`numpy.ma.MaskedArray`, the constant `numpy.ma.masked`), which its caller has marked as
/// missing: a `ValueError`, as the class is taken where no entry is masked. The mask is read
/// before the array is converted, which drops it.
fn refuse_masked(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<()> {
    let Ok(array) = value.cast::<PyUntypedArray>() else {
        return Ok(());
    };
    refuse_mask_of(value, array, place)
}

/// Refuses the array `array` at `place` with an entry masked by the mask of `value`
/// ([`has_masked_entry`]), as [`refuse_masked`] does.
fn refuse_mask_of(
    value: &Bound<'_, PyAny>,
    array: &Bound<'_, PyUntypedArray>,
    place: Place<'_>,
) -> Result<()> {
    if !has_masked_entry(value, array)? {
        return Ok(());
    }
    let masked = if array.ndim() == 0 {
        "is masked, a missing value: pass a value for it"
    } else {
        "has masked entries, which are missing values: pass a value for each"
    };
    Err(Refusal::Value(format!(
        "{}: {place} {masked}",
        place.operation
    )))
}

/// Whether `value` is read as an array ([`array_of`]): an array of `NumPy`, also of a subclass that
/// is registered as a sequence, or an object with `__array__` that is no sequence.
fn is_array(value: &Bound<'_, PyAny>) -> Result<bool> {
    Ok(value.cast::<PyUntypedArray>().is_ok()
        || value.cast::<PySequence>().is_err() && is_sequence(value)?)
}

/// The array that `NumPy` reads in `value` at `place`, an object with `__array__`, as a plain
/// `numpy.ndarray`; one with a unit ([`refuse_unit`]), with a masked entry ([`refuse_masked`]) or
/// with a number that may be a rounded integer ([`refuse_rounded`]) is refused. Every array of a caller is
/// read here.
fn array_of<'py>(
    value: &Bound<'py, PyAny>,
    place: Place<'_>,
) -> Result<Bound<'py, PyUntypedArray>> {
    if let Ok(array) = value.cast_exact::<PyUntypedArray>() {
        return Ok(array.clone());
    }
    let py = value.py();
    let foreign = value.cast::<PyUntypedArray>().is_err();
    let has_unit = refuse_unit(value, place)?;
    // An object that holds an array with a unit gives the plain numbers of it (xarray).
    let data = data_of(value)?;
    let data_has_unit = match &data {
        Some(data) => refuse_unit(data, place)?,
        None => false,
    };
    // The numbers of pint, whose conversion warns of the unit also where there is none.
    let magnitude = if foreign && has_unit {
        if_any(py, value.getattr_opt("magnitude"))?.flatten()
    } else {
        None
    };
    let array = ASANYARRAY
        .import(py, "numpy", "asanyarray")?
        .call1((magnitude.as_ref().unwrap_or(value),))?;
    if array.cast_exact::<PyUntypedArray>().is_err() {
        refuse_unit(&array, place)?;
        refuse_masked(&array, place)?;
    }
    let array = ASARRAY
        .import(py, "numpy", "asarray")?
        .call1((array,))?
        .cast_into::<PyUntypedArray>()
        .map_err(PyErr::from)?;
    if foreign {
        // The conversion of an object with a unit drops its mask, as that of an array does.
        if has_unit {
            refuse_mask_of(value, &array, place)?;
        }
        if data_has_unit && let Some(data) = &data {
            refuse_mask_of(data, &array, place)?;
        }
        refuse_rounded(value, &array, place)?;
    }
    Ok(array)
}

/// The entries or rows of an array of at least one dimension: as Python reads them (`tolist`), but
/// those of an array of times or durations as `NumPy` has them (`numpy.datetime64`,
/// `numpy.timedelta64`), which [`read_entry`] refuses in every unit, where `tolist` gives integers
/// in some.
fn listed<'py>(array: &Bound<'py, PyUntypedArray>) -> Result<Bound<'py, PySequence>> {
    if matches!(array.dtype().kind(), b'M' | b'm') {
        let items = array.try_iter()?.collect::<pyo3::PyResult<Vec<_>>>()?;
        return Ok(PyList::new(array.py(), items)?.into_sequence());
    }
    Ok(array
        .call_method0("tolist")?
        .cast_into::<PySequence>()
        .map_err(PyErr::from)?)
}

/// The numbers that an input takes, which its refusal of another type names.
#[derive(Clone, Copy)]
pub(crate) enum Takes {
    /// An integer: an `int`, or an object that Python reads as one (`numpy.int64`).
    Integer,
    /// Floating point: a `float` of any precision of `NumPy` (`numpy.float32`), or an integer.
    Real,
    /// Exact numbers: an integer or a `Fraction`.
    Exact,
    /// Exact numbers or floating point, which the entries tell apart (decision 8).
    Number,
}

impl Takes {
    /// The types that the input takes, as a refusal names them.
    const fn text(self) -> &'static str {
        match self {
            Takes::Integer => "an int",
            Takes::Real => "a float or an int",
            Takes::Exact => "an int or a Fraction",
            Takes::Number => "an int, a Fraction or a float",
        }
    }

    /// Whether the input takes fractions.
    const fn admits_fractions(self) -> bool {
        matches!(self, Takes::Exact | Takes::Number)
    }

    /// Whether the input takes `entry`.
    const fn admits(self, entry: &Entry) -> bool {
        match entry {
            Entry::Integer(_) => true,
            Entry::Float(_) => matches!(self, Takes::Real | Takes::Number),
            Entry::Fraction(_) => self.admits_fractions(),
        }
    }
}

/// An integer of a caller at `place`: an `int`, or an object that Python reads as an integer
/// (`numpy.int64`), not a `bool`; beyond the 64-bit integers of the crate, an overflow (rule N).
pub(crate) fn integer(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<i64> {
    match read_entry(value, place, Takes::Integer)? {
        Entry::Integer(n) => Ok(n),
        _ => unreachable!("an integer input admits integers only"),
    }
}

/// An index or a count of a caller at `place` (a dimension): a non-negative integer, as
/// [`integer`] reads it.
pub(crate) fn count(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<usize> {
    let n = integer(value, place)?;
    usize::try_from(n).map_err(|_| {
        Refusal::Value(format!(
            "{}: {place} is {n}, below every count and index",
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

/// The tolerance that a caller passes to `operation` as the keyword `tolerance`, a number; `None`
/// where it passes none, so that the crate applies its default (rule O).
pub(crate) fn tolerance_of(tolerance: Keyword<'_>, operation: &'static str) -> Result<Option<f64>> {
    tolerance
        .0
        .map(|t| float(&t, Place::argument(operation, "tolerance")))
        .transpose()
}

/// The hash of a value of the crate, `hash()` of the object that holds it: equal for equal values.
pub(crate) fn hashed(value: &impl std::hash::Hash) -> u64 {
    use std::hash::Hasher;
    let mut hasher = std::hash::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// A number of a caller at `place`: a `float` of any precision or an integer, as a
/// floating-point number.
pub(crate) fn float(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<f64> {
    f64::from_entry(read_entry(value, place, Takes::Real)?, place)
}

/// An entry of an array-like of a caller, as its type gives it (decision 8).
#[derive(Clone, Copy)]
pub(crate) enum Entry {
    /// An `int`, or an object that Python reads as an integer (`numpy.int64`): exact.
    Integer(i64),
    /// A `Fraction`: exact.
    Fraction(Rational),
    /// A `float`, or a floating-point scalar of `NumPy` of any precision: floating point.
    Float(f64),
}

/// Whether `value` is a boolean, a `bool` or `NumPy`'s `numpy.bool_`, which Python also reads as
/// an integer and the package reads as no number.
fn is_boolean(value: &Bound<'_, PyAny>) -> Result<bool> {
    Ok(value.is_instance_of::<PyBool>() || value.is_instance(numpy_bool(value.py())?)?)
}

/// The integer that `value`, no boolean ([`is_boolean`]), is, as an `int`: an `int`, or an object
/// whose `__index__` gives an `int` that is no `bool` (`numpy.int64`); `None` for any other type,
/// and where `__index__` gives no such `int`, of which Python's `operator.index` refuses the most.
fn integer_of<'py>(value: &Bound<'py, PyAny>) -> Result<Option<Bound<'py, PyAny>>> {
    if value.is_instance_of::<PyInt>() {
        return Ok(Some(value.clone()));
    }
    if !value.hasattr("__index__")? {
        return Ok(None);
    }
    let index = value.call_method0("__index__")?;
    Ok((index.is_instance_of::<PyInt>() && !index.is_instance_of::<PyBool>()).then_some(index))
}

/// The number `value` at `place`, of the types that the input `takes`: another type is a
/// `TypeError` that names them, a sequence where a number is asked a `ValueError` (a wrong shape),
/// a masked entry one that says so ([`refuse_masked`]), one with a unit a `TypeError` that says so
/// ([`refuse_unit`]), an integer or a fraction beyond those the crate holds an overflow (rule N);
/// `bool` (also `NumPy`'s) is no number. A floating-point scalar of `NumPy` is converted as Python
/// converts it to a `float` (exactly from `numpy.float32`). A `Fraction` where the input takes none
/// is of the wrong type, whatever its parts. The parts of a `Fraction`, which a subclass gives
/// through its own properties, are integers as [`integer_of`] reads them, no boolean; a part of
/// another type is a `TypeError`, and one beyond the crate an overflow, each naming the part.
fn read_entry(value: &Bound<'_, PyAny>, place: Place<'_>, takes: Takes) -> Result<Entry> {
    let py = value.py();
    let wrong_type = || {
        Refusal::Type(format!(
            "{}: {place} must be {}, not {}",
            place.operation,
            takes.text(),
            type_name(value)
        ))
    };
    if !is_plain(value)? {
        refuse_unit(value, place)?;
    }
    if is_boolean(value)? {
        return Err(wrong_type());
    }
    if is_sequence(value)? {
        if let Some(data) = data_of(value)? {
            refuse_unit(&data, place)?;
        }
        refuse_masked(value, place)?;
        return Err(Refusal::Value(format!(
            "{}: {place} is a sequence or an array, where a number is asked",
            place.operation
        )));
    }
    let entry = if let Ok(x) = value.cast::<PyFloat>() {
        Entry::Float(x.value())
    } else if value.is_instance(NUMPY_FLOATING.import(py, "numpy", "floating")?)? {
        Entry::Float(value.call_method0("__float__")?.extract::<f64>()?)
    } else if value.is_instance(fraction_class(py)?)? {
        // A fraction where none is taken is of the wrong type, whatever its parts.
        if !takes.admits_fractions() {
            return Err(wrong_type());
        }
        let part = |name: &str| -> Result<i64> {
            let part = value.getattr(name)?;
            let integer = if is_boolean(&part)? {
                None
            } else {
                integer_of(&part)?
            };
            let Some(integer) = integer else {
                return Err(Refusal::Type(format!(
                    "{}: the {name} of {place} must be an int, not {}",
                    place.operation,
                    type_name(&part)
                )));
            };
            integer
                .extract::<i64>()
                .ok()
                .filter(|n| n.unsigned_abs() <= LARGEST_PART.unsigned_abs())
                .ok_or_else(|| Refusal::Overflow {
                    operation: place.operation,
                    message: format!(
                        "{}: the {name} of {place} is {integer}, {PARTS}: pass a fraction whose \
                         parts lie within them",
                        place.operation
                    ),
                })
        };
        let (numerator, denominator) = (part("numerator")?, part("denominator")?);
        Entry::Fraction(Rational::new(numerator, denominator).of(place.operation)?)
    } else {
        let Some(integer) = integer_of(value)? else {
            return Err(wrong_type());
        };
        Entry::Integer(integer.extract::<i64>().map_err(|_| Refusal::Overflow {
            operation: place.operation,
            message: format!(
                "{}: {place} is {integer}, {INTEGERS}: pass an integer within them",
                place.operation
            ),
        })?)
    };
    if takes.admits(&entry) {
        Ok(entry)
    } else {
        Err(wrong_type())
    }
}

/// What an array-like is, for the reading of its shape.
#[derive(Clone, Copy)]
enum Shape {
    /// A vector, of one dimension.
    Vector,
    /// A matrix, of two dimensions.
    Matrix,
    /// A row of a matrix, of one dimension.
    Row,
}

impl Shape {
    /// What it is, as a refusal names it.
    const fn noun(self) -> &'static str {
        match self {
            Shape::Vector => "a vector",
            Shape::Matrix => "a matrix",
            Shape::Row => "a row",
        }
    }

    /// The number of its dimensions.
    const fn dimensions(self) -> usize {
        match self {
            Shape::Vector | Shape::Row => 1,
            Shape::Matrix => 2,
        }
    }
}

/// The sequence of an array-like at `place` of the shape `shape`: a sequence, not a text, or an
/// object that `NumPy` reads as an array (`__array__`: an array, a series of pandas) of the number
/// of dimensions of the shape, as the nested lists of its entries ([`listed`]), so that the type
/// of each entry decides as in a sequence (decision 8). A number, an array of another number of
/// dimensions (a wrong shape) and one with a masked entry ([`array_of`]) is a `ValueError`; any
/// other value, and one with a unit, a `TypeError`.
fn sequence<'py>(
    value: &Bound<'py, PyAny>,
    place: Place<'_>,
    shape: Shape,
) -> Result<Bound<'py, PySequence>> {
    let noun = shape.noun();
    if is_number(value)? {
        return Err(Refusal::Value(format!(
            "{}: {place} is a number, where {noun} is asked",
            place.operation
        )));
    }
    let refused = |value: &Bound<'py, PyAny>| {
        Refusal::Type(format!(
            "{}: {place} must be {noun}, a sequence or an array, not {}",
            place.operation,
            type_name(value)
        ))
    };
    if value.is_instance_of::<PyString>() || value.is_instance_of::<PyBytes>() {
        return Err(refused(value));
    }
    if is_array(value)? {
        let array = array_of(value, place)?;
        let dimensions = array.ndim();
        if dimensions != shape.dimensions() {
            return Err(Refusal::Value(format!(
                "{}: {place} is an array of {}, where {noun} has {}",
                place.operation,
                counted(dimensions, "dimension", "dimensions"),
                counted(shape.dimensions(), "dimension", "dimensions"),
            )));
        }
        return listed(&array);
    }
    if value.cast_exact::<PyList>().is_err() && value.cast_exact::<PyTuple>().is_err() {
        refuse_unit(value, place)?;
    }
    value
        .cast::<PySequence>()
        .cloned()
        .map_err(|_| refused(value))
}

/// The entries of a one-dimensional array-like at `place`, of the shape `shape`, which `takes`.
fn vector_entries(
    value: &Bound<'_, PyAny>,
    place: Place<'_>,
    shape: Shape,
    takes: Takes,
) -> Result<Vec<Entry>> {
    let sequence = sequence(value, place, shape)?;
    let length = sequence.len()?;
    (0..length)
        .map(|i| read_entry(&sequence.get_item(i)?, place.entry(i), takes))
        .collect()
}

/// The rows of a two-dimensional array-like at `place`, which `takes`, each of the length of the
/// number of rows.
fn matrix_entries(
    value: &Bound<'_, PyAny>,
    place: Place<'_>,
    takes: Takes,
) -> Result<Vec<Vec<Entry>>> {
    let sequence = sequence(value, place, Shape::Matrix)?;
    let rows = sequence.len()?;
    (0..rows)
        .map(|i| {
            let row = vector_entries(&sequence.get_item(i)?, place.row(i), Shape::Row, takes)?;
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

impl FromEntry for i64 {
    fn from_entry(entry: Entry, place: Place<'_>) -> Result<Self> {
        match entry {
            Entry::Integer(n) => Ok(n),
            // An input of integers takes integers only (`Takes::Integer`).
            Entry::Fraction(_) | Entry::Float(_) => Err(Refusal::Type(format!(
                "{}: {place} must be an int",
                place.operation
            ))),
        }
    }
}

impl FromEntry for f64 {
    fn from_entry(entry: Entry, place: Place<'_>) -> Result<Self> {
        match entry {
            Entry::Float(x) => Ok(x),
            // An integer that a `float` holds; any other is refused, never rounded (rule N).
            Entry::Integer(n) => {
                #[allow(clippy::cast_precision_loss)]
                let x = n as f64;
                #[allow(clippy::cast_possible_truncation)]
                let exact = x as i128 == i128::from(n);
                if exact {
                    return Ok(x);
                }
                Err(Refusal::Overflow {
                    operation: place.operation,
                    message: format!(
                        "{}: {place} is {n}, an integer beyond 2**53 that no float holds: pass a \
                         float",
                        place.operation
                    ),
                })
            }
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
    /// The array-like `value`, the argument at `place`, of the numbers it `takes`.
    pub(crate) fn read(value: &Bound<'_, PyAny>, place: Place<'a>, takes: Takes) -> Result<Self> {
        Ok(Self {
            entries: vector_entries(value, place, Shape::Vector, takes)?,
            place,
        })
    }

    /// The number of its entries.
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Exact or in floating point, by its entries (decision 8).
    pub(crate) fn kind(&self) -> Result<Kind> {
        kind_of(&self.entries, self.place)
    }

    /// The entries as values of the type `T`, as many as there are (the components of a tensor).
    pub(crate) fn values<T: FromEntry>(self) -> Result<Vec<T>> {
        let place = self.place;
        self.entries
            .into_iter()
            .enumerate()
            .map(|(i, e)| T::from_entry(e, place.entry(i)))
            .collect()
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

/// An array-like of floating-point numbers of a caller of one or of two dimensions, as the caller
/// shaped it (the array of Voigt's notation, decision 9).
pub(crate) enum RealArray {
    /// One dimension: the entries.
    Vector(Vec<f64>),
    /// Two dimensions: the rows, each of its own length, which the function that reads it checks.
    Rows(Vec<Vec<f64>>),
}

/// The array-like `value` at `place` of `float` (`int` entries allowed) of one or two dimensions:
/// an array of the number of dimensions it has, a sequence of two where its first entry is a
/// sequence and no array of 0 dimensions (`numpy.ma.masked`), which is an entry; an array of
/// another number of dimensions, and one with a masked entry, is a `ValueError`.
pub(crate) fn real_array(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<RealArray> {
    let rows = |sequence: &Bound<'_, PySequence>| -> Result<RealArray> {
        (0..sequence.len()?)
            .map(|i| {
                vector_entries(
                    &sequence.get_item(i)?,
                    place.row(i),
                    Shape::Row,
                    Takes::Real,
                )?
                .into_iter()
                .enumerate()
                .map(|(j, e)| f64::from_entry(e, place.row(i).entry(j)))
                .collect::<Result<Vec<f64>>>()
            })
            .collect::<Result<Vec<_>>>()
            .map(RealArray::Rows)
    };
    let vector = |value: &Bound<'_, PyAny>| -> Result<RealArray> {
        Ok(RealArray::Vector(
            VectorInput::read(value, place, Takes::Real)?.values::<f64>()?,
        ))
    };
    if is_array(value)? {
        let array = array_of(value, place)?;
        return match array.ndim() {
            1 => vector(&array),
            2 => rows(&listed(&array)?),
            n => Err(Refusal::Value(format!(
                "{}: {place} is an array of {}, where an array of 1 or 2 dimensions is asked",
                place.operation,
                counted(n, "dimension", "dimensions"),
            ))),
        };
    }
    let is_row = |first: &Bound<'_, PyAny>| -> Result<bool> {
        let scalar = |array: &Bound<'_, PyUntypedArray>| array.ndim() == 0;
        Ok(is_sequence(first)? && !first.cast::<PyUntypedArray>().is_ok_and(scalar))
    };
    if let Ok(sequence) = value.cast::<PySequence>()
        && !value.is_instance_of::<PyString>()
        && sequence.len()? > 0
        && is_row(&sequence.get_item(0)?)?
    {
        return rows(&self::sequence(value, place, Shape::Matrix)?);
    }
    vector(value)
}

/// A square two-dimensional array-like of a caller, read as its entries give it.
pub(crate) struct MatrixInput<'a> {
    rows: Vec<Vec<Entry>>,
    place: Place<'a>,
}

impl<'a> MatrixInput<'a> {
    /// The array-like `value`, the argument at `place`, of the numbers it `takes`; rows of another
    /// length than the number of rows are refused.
    pub(crate) fn read(value: &Bound<'_, PyAny>, place: Place<'a>, takes: Takes) -> Result<Self> {
        Ok(Self {
            rows: matrix_entries(value, place, takes)?,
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
    /// The number of the entries of a vector.
    Entries,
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
        GivenAs::Entries => format!("{place} has {}", counted(n, "entry", "entries")),
        GivenAs::Argument => format!("{place} is {n}"),
    };
    Err(Refusal::Value(format!(
        "{}: {given}, where symcrys takes the dimensions 1, 2 and 3",
        place.operation
    )))
}

/// The refusal of the value at `place`, of the dimension `given`, where `what` (`the setting`) is
/// of the dimension `asked`: a `ValueError`.
pub(crate) fn other_dimension(place: Place<'_>, given: usize, what: &str, asked: usize) -> Refusal {
    Refusal::Value(format!(
        "{}: {place} is of dimension {given}, where {what} is of dimension {asked}",
        place.operation
    ))
}

/// The refusal of the question `operation` of the `what` (`faces`) of the spaces of the dimensions
/// `of`, for which alone the crate answers it, asked of a value of the dimension `given`: a
/// `ValueError` (decision 17).
pub(crate) fn not_asked_of(operation: &str, what: &str, of: &[usize], given: usize) -> Refusal {
    let spaces: Vec<&str> = of
        .iter()
        .map(|n| match n {
            1 => "of the line",
            2 => "of the plane",
            _ => "of space",
        })
        .collect();
    let dimensions: Vec<String> = of.iter().map(usize::to_string).collect();
    Refusal::Value(format!(
        "{operation}: a question of the {what} {}, of dimension {}, where this one is of dimension \
         {given}",
        spaces.join(" and "),
        dimensions.join(" and ")
    ))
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
pub(crate) fn array<'py, T: ToEntry>(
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

/// A text as `repr()` of Python writes it, in its quotes, for the `repr` of a value.
pub(crate) fn quoted(text: &str) -> String {
    Python::attach(|py| {
        PyString::new(py, text)
            .repr()
            .map_or_else(|_| format!("'{text}'"), |r| r.to_string())
    })
}

/// A text of a caller at `place`: a `str`, else a `TypeError`.
pub(crate) fn text(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<String> {
    match value.cast::<PyString>() {
        Ok(text) => Ok(text.to_str()?.to_owned()),
        Err(_) => Err(Refusal::Type(format!(
            "{}: {place} must be a str, not {}",
            place.operation,
            type_name(value)
        ))),
    }
}

/// A flag of a caller at `place`: a `bool`, also `NumPy`'s (`numpy.bool_`), as a number is also
/// one of `NumPy` (rule N); else a `TypeError`.
pub(crate) fn flag(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<bool> {
    if let Ok(flag) = value.cast::<PyBool>() {
        return Ok(flag.is_true());
    }
    if value.is_instance(numpy_bool(value.py())?)? {
        return Ok(value.is_truthy()?);
    }
    Err(Refusal::Type(format!(
        "{}: {place} must be a bool, not {}",
        place.operation,
        type_name(value)
    )))
}

/// The option `time_reversal` of an operation of a caller: a `bool`, or `None` for an operation
/// without time reversal (decision 4).
pub(crate) fn time_reversal_of(
    value: Option<&Bound<'_, PyAny>>,
    operation: &'static str,
) -> Result<Option<bool>> {
    value
        .filter(|t| !t.is_none())
        .map(|t| flag(t, Place::argument(operation, "time_reversal")))
        .transpose()
}

/// An object of the class `T` of the package that a caller passes at `place`, whose name in
/// Python is `class`: else a `TypeError`.
pub(crate) fn instance<'a, 'py, T: pyo3::PyClass>(
    value: &'a Bound<'py, PyAny>,
    place: Place<'_>,
    class: &str,
) -> Result<&'a Bound<'py, T>> {
    value.cast::<T>().map_err(|_| {
        Refusal::Type(format!(
            "{}: {place} must be {} {class}, not {}",
            place.operation,
            article(class),
            type_name(value)
        ))
    })
}

/// The objects of the class `T` of the package in the sequence `value` that a caller passes at
/// `place`, whose name in Python is `class`, each as `value_of` gives it, read by
/// [`sequence_of`].
pub(crate) fn instances<
    T: pyo3::PyClass<Frozen = pyo3::pyclass::boolean_struct::True> + Sync,
    V,
>(
    value: &Bound<'_, PyAny>,
    place: Place<'_>,
    class: &str,
    value_of: impl Fn(&T) -> V,
) -> Result<Vec<V>> {
    sequence_of(value, place, class, |item, place| {
        Ok(value_of(instance::<T>(item, place, class)?.get()))
    })
}

/// The entries of the sequence `value` of objects of `class` that a caller passes at `place`, each
/// as `read` reads it at its place, which refuses an entry of another class: a text or a value that
/// is no sequence, an array included, is a `TypeError`, and one that is masked, or that has a
/// masked entry, a `ValueError` ([`refuse_masked`]).
pub(crate) fn sequence_of<V>(
    value: &Bound<'_, PyAny>,
    place: Place<'_>,
    class: &str,
    read: impl Fn(&Bound<'_, PyAny>, Place<'_>) -> Result<V>,
) -> Result<Vec<V>> {
    let refused = || {
        Refusal::Type(format!(
            "{}: {place} must be a sequence of {class}, not {}",
            place.operation,
            type_name(value)
        ))
    };
    if value.is_instance_of::<PyString>() || value.is_instance_of::<PyBytes>() {
        return Err(refused());
    }
    refuse_masked(value, place)?;
    let sequence = value.cast::<PySequence>().map_err(|_| refused())?;
    (0..sequence.len()?)
        .map(|i| {
            let item = sequence.get_item(i)?;
            refuse_masked(&item, place.entry(i))?;
            read(&item, place.entry(i))
        })
        .collect()
}

/// The dimension of the operations at `place` that a group of a caller is made of, all of one,
/// each of the dimension that `dimensions` gives in their order: an empty list, which gives none,
/// and operations of different dimensions are a `ValueError` (decision 2).
pub(crate) fn dimension_of_list(
    dimensions: impl IntoIterator<Item = usize>,
    place: Place<'_>,
) -> Result<usize> {
    let mut dimensions = dimensions.into_iter();
    let Some(n) = dimensions.next() else {
        return Err(Refusal::Value(format!(
            "{}: {place} is empty, and the dimension of a group is that of its operations: pass \
             at least the identity",
            place.operation
        )));
    };
    match dimensions.position(|m| m != n) {
        None => Ok(n),
        Some(i) => Err(Refusal::Value(format!(
            "{}: {} is of another dimension than {}, of dimension {n}: the operations of a group \
             are of one dimension",
            place.operation,
            place.entry(i + 1),
            place.entry(0)
        ))),
    }
}

/// The indefinite article of a name (`an Hkl`, `a Uvw`), as it is spoken: `an` before a vowel
/// sound, the letters H and O included.
pub(crate) fn article(name: &str) -> &'static str {
    match name.chars().next() {
        Some('A' | 'E' | 'I' | 'O' | 'H' | 'a' | 'e' | 'i' | 'o') => "an",
        _ => "a",
    }
}

/// The values as a `list` of Python, each converted by `convert`.
pub(crate) fn list<'py, T>(
    py: Python<'py>,
    values: impl IntoIterator<Item = T>,
    mut convert: impl FnMut(T) -> Result<Bound<'py, PyAny>>,
) -> Result<Bound<'py, PyAny>> {
    let items = values
        .into_iter()
        .map(&mut convert)
        .collect::<Result<Vec<_>>>()?;
    Ok(pyo3::types::PyList::new(py, items)?.into_any())
}

/// What `__reduce__` of a value of the package gives: the constructor `class` called with the
/// positional `arguments` and, where there are any, the keyword arguments `keywords`, by which
/// `pickle` and `copy` make the value again (through `copyreg.__newobj_ex__` where there are
/// keywords, as `object.__reduce_ex__` does).
pub(crate) fn reduced<'py>(
    class: &Bound<'py, PyType>,
    arguments: Vec<Bound<'py, PyAny>>,
    keywords: &[(&str, Bound<'py, PyAny>)],
) -> pyo3::PyResult<Bound<'py, PyAny>> {
    let py = class.py();
    let arguments = pyo3::types::PyTuple::new(py, arguments)?;
    if keywords.is_empty() {
        return (class, arguments).into_bound_py_any(py);
    }
    let options = PyDict::new(py);
    for (name, value) in keywords {
        options.set_item(name, value)?;
    }
    let newobj = py.import("copyreg")?.getattr("__newobj_ex__")?;
    (newobj, (class, arguments, options)).into_bound_py_any(py)
}

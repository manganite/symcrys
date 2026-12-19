//! The errors of the crate as the exceptions of the package (`crates/MAPPING.md`, rule X): the
//! class `<Variant>Error` of the variant, a subclass of `SymcrysError`, made with the crate's text,
//! the operation named as the caller called it in Python, and the fields of the variant; and the
//! defects of the errors (`GroupDefect`, `ToleranceDefect`, `ConventionalDefect`) as the classes of
//! their variants (rule D), in both directions. The classes are those of the module
//! `symcrys._errors` of the layer in Python.

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyErr, PyModule, PyResult, Python};
use pyo3::pyfunction;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyTuple, PyTypeMethods};
use symcrys::{ConventionalDefect, Error, GroupDefect, ToleranceDefect};

use crate::boundary::{Place, Result, count, float, fraction, object};

/// The module of the exceptions and the defects, `symcrys._errors`, imported once.
static ERRORS: PyOnceLock<Py<PyModule>> = PyOnceLock::new();

/// The module `symcrys._errors`.
fn module(py: Python<'_>) -> PyResult<&Bound<'_, PyModule>> {
    ERRORS
        .get_or_try_init(py, || Ok(py.import("symcrys._errors")?.unbind()))
        .map(|m| m.bind(py))
}

/// The error with `operation` as the name of its operation, where its variant names one: the
/// public function of the package as the caller called it (rule X).
fn named(error: Error, operation: &'static str) -> Error {
    match error {
        Error::Overflow { .. } => Error::Overflow { operation },
        Error::Singular { .. } => Error::Singular { operation },
        Error::NotFinite { .. } => Error::NotFinite { operation },
        Error::OutOfRange { .. } => Error::OutOfRange { operation },
        Error::ZeroVector { .. } => Error::ZeroVector { operation },
        Error::InvalidInput { reason, .. } => Error::InvalidInput { operation, reason },
        Error::DivisionByZero { .. } => Error::DivisionByZero { operation },
        other => other,
    }
}

/// The exception of the error `error` of the crate, refused in the public function `operation` of
/// the package: the class of its variant, made with the crate's text, the operation named as the
/// caller called it, followed by the binding's sentence on a remedy where there is one, and the
/// fields of the variant.
pub(crate) fn raised(
    py: Python<'_>,
    error: Error,
    operation: &'static str,
    remedy: Option<&str>,
) -> PyErr {
    let error = named(error, operation);
    let message = match remedy {
        Some(remedy) => format!("{error}; {remedy}"),
        None => error.to_string(),
    };
    exception(py, &error, message).unwrap_or_else(|e| e)
}

/// The crate's `Overflow` of `operation` with the binding's text `message`: an integer or a
/// fraction of a caller beyond those the crate holds (rule N).
pub(crate) fn overflow(py: Python<'_>, operation: &'static str, message: String) -> PyErr {
    exception(py, &Error::Overflow { operation }, message).unwrap_or_else(|e| e)
}

/// The exception of the class of the variant of `error`, with the text `message` and the fields of
/// the variant. A variant of the error or of a defect in it that the crate adds (both are
/// `#[non_exhaustive]`) before the package has its class is a `SymcrysError` with the text alone,
/// one scheme for both, which the coverage test then asks for.
fn exception(py: Python<'_>, error: &Error, message: String) -> PyResult<PyErr> {
    let (class, fields) = fields(py, error)?.unwrap_or(("SymcrysError", Vec::new()));
    let mut arguments = vec![object(py, message).map_err(PyErr::from)?];
    arguments.extend(fields);
    let instance = module(py)?
        .getattr(class)?
        .call1(PyTuple::new(py, arguments)?)?;
    Ok(PyErr::from_value(instance))
}

/// The name of the class of a variant of the error and its fields as objects of Python, in the
/// order of the constructor of the class.
type Variant<'py> = (&'static str, Vec<Bound<'py, PyAny>>);

/// The class of the variant of `error` and its fields; `None` where the package does not know
/// the variant of the error or of a defect in it.
// One arm per variant: the match grows with the variants.
#[allow(clippy::too_many_lines)]
fn fields<'py>(py: Python<'py>, error: &Error) -> PyResult<Option<Variant<'py>>> {
    macro_rules! of {
        ($($value:expr),* $(,)?) => {
            vec![$(object(py, $value).map_err(PyErr::from)?),*]
        };
    }
    Ok(Some(match error {
        Error::Overflow { operation } => ("OverflowError", of![*operation]),
        Error::Singular { operation } => ("SingularError", of![*operation]),
        Error::NotFinite { operation } => ("NotFiniteError", of![*operation]),
        Error::OutOfRange { operation } => ("OutOfRangeError", of![*operation]),
        Error::ZeroVector { operation } => ("ZeroVectorError", of![*operation]),
        Error::DivisionByZero { operation } => ("DivisionByZeroError", of![*operation]),
        Error::InvalidInput { operation, reason } => {
            ("InvalidInputError", of![*operation, *reason])
        }
        Error::NotUnimodular { determinant } => ("NotUnimodularError", of![determinant.as_str()]),
        Error::NotRational {
            entry,
            tolerance,
            largest_denominator,
        } => (
            "NotRationalError",
            of![*entry, *tolerance, *largest_denominator],
        ),
        Error::NotInteger { row, column, entry } => (
            "NotIntegerError",
            vec![
                object(py, *row)?,
                object(py, *column)?,
                fraction(py, *entry)?,
            ],
        ),
        Error::NotChangeOfBasis => ("NotChangeOfBasisError", vec![]),
        Error::NotWrittenFraction { component, value } => {
            ("NotWrittenFractionError", of![*component, *value])
        }
        Error::InvalidTolerance { value, kind, bound } => {
            ("InvalidToleranceError", of![*value, *kind, *bound])
        }
        Error::Parse { input, expected } => ("ParseError", of![input.as_str(), expected.as_ref()]),
        Error::NotGroup(defect) => match group_defect(py, *defect)? {
            Some(d) => ("NotGroupError", vec![d]),
            None => return Ok(None),
        },
        Error::OrderExceeded { bound } => ("OrderExceededError", of![*bound]),
        Error::MetricNotKept { index, deviation } => {
            ("MetricNotKeptError", of![*index, *deviation])
        }
        Error::SymmetryElementsExceeded { count, bound } => {
            ("SymmetryElementsExceededError", of![*count, *bound])
        }
        Error::Ambiguous { input, candidates } => {
            ("AmbiguousError", of![input.as_str(), candidates.clone()])
        }
        Error::UnknownSetting { number, count } => ("UnknownSettingError", of![*number, *count]),
        Error::NotOrthogonal { index, deviation } => {
            ("NotOrthogonalError", of![*index, *deviation])
        }
        Error::NotCrystallographic { index, deviation } => {
            ("NotCrystallographicError", of![*index, *deviation])
        }
        Error::NotCrystallographicOrder { index, deviation } => {
            ("NotCrystallographicOrderError", of![*index, *deviation])
        }
        Error::NoGroupWithin(defect) => match tolerance_defect(py, *defect)? {
            Some(d) => ("NoGroupWithinError", vec![d]),
            None => return Ok(None),
        },
        Error::ToleranceBelowDeviation {
            tolerance,
            operator_deviation,
        } => (
            "ToleranceBelowDeviationError",
            of![*tolerance, *operator_deviation],
        ),
        Error::NotConventional(defect) => (
            "NotConventionalError",
            vec![match conventional_defect(py, *defect)? {
                Some(d) => d,
                None => return Ok(None),
            }],
        ),
        Error::NotClosed {
            left,
            right,
            product,
        } => ("NotClosedError", of![*left, *right, *product]),
        Error::FormUnresolved { dimension, pivots } => {
            ("FormUnresolvedError", of![*dimension, *pivots])
        }
        Error::NotIntrinsicallySymmetric {
            component,
            partner,
            deviation,
        } => (
            "NotIntrinsicallySymmetricError",
            of![*component, *partner, *deviation],
        ),
        _ => return Ok(None),
    }))
}

/// The variant `variant` of the defect class `class` of `symcrys._errors`, made of `fields`.
fn defect<'py>(
    py: Python<'py>,
    class: &str,
    variant: &str,
    fields: Vec<Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    module(py)?
        .getattr(class)?
        .getattr(variant)?
        .call1(PyTuple::new(py, fields)?)
}

/// A [`GroupDefect`] as its class of the package.
fn group_defect(py: Python<'_>, d: GroupDefect) -> PyResult<Option<Bound<'_, PyAny>>> {
    let (variant, fields) = match d {
        GroupDefect::IdentityMissing => ("IdentityMissing", vec![]),
        GroupDefect::Duplicate { first, second } => {
            ("Duplicate", vec![object(py, first)?, object(py, second)?])
        }
        GroupDefect::ProductMissing { left, right } => (
            "ProductMissing",
            vec![object(py, left)?, object(py, right)?],
        ),
        _ => return Ok(None),
    };
    defect(py, "GroupDefect", variant, fields).map(Some)
}

/// A [`ToleranceDefect`] as its class of the package.
fn tolerance_defect(py: Python<'_>, d: ToleranceDefect) -> PyResult<Option<Bound<'_, PyAny>>> {
    let (variant, fields) = match d {
        ToleranceDefect::NearCopies { first, second } => {
            ("NearCopies", vec![object(py, first)?, object(py, second)?])
        }
        ToleranceDefect::Unsettled => ("Unsettled", vec![]),
        ToleranceDefect::Residual {
            orthogonality,
            closure,
        } => (
            "Residual",
            vec![object(py, orthogonality)?, object(py, closure)?],
        ),
        ToleranceDefect::FarFrom { index, deviation } => {
            ("FarFrom", vec![object(py, index)?, object(py, deviation)?])
        }
        _ => return Ok(None),
    };
    defect(py, "ToleranceDefect", variant, fields).map(Some)
}

/// A [`ConventionalDefect`] as its class of the package.
fn conventional_defect(
    py: Python<'_>,
    d: ConventionalDefect,
) -> PyResult<Option<Bound<'_, PyAny>>> {
    let (variant, fields) = match d {
        ConventionalDefect::Translation { index } => ("Translation", vec![object(py, index)?]),
        ConventionalDefect::LinearParts => ("LinearParts", vec![]),
        _ => return Ok(None),
    };
    defect(py, "ConventionalDefect", variant, fields).map(Some)
}

/// The text of a defect, a variant of `GroupDefect`, `ToleranceDefect` or `ConventionalDefect`,
/// as the crate writes it (`Display`): `str()` of the defect. A field that a caller gave the
/// variant is read as the crate holds it, an index or a count as a non-negative integer, a number
/// as a float.
#[pyfunction]
pub(crate) fn defect_text(value: &Bound<'_, PyAny>) -> PyResult<String> {
    let name = value.get_type().qualname()?.to_string();
    // The field `field` of the variant `variant`, read as an index or as a number.
    let index = |variant: &'static str, field: &str| -> Result<usize> {
        count(&value.getattr(field)?, Place::argument(variant, field))
    };
    let number = |variant: &'static str, field: &str| -> Result<f64> {
        float(&value.getattr(field)?, Place::argument(variant, field))
    };
    let text = match name.as_str() {
        "GroupDefect.IdentityMissing" => GroupDefect::IdentityMissing.to_string(),
        "GroupDefect.Duplicate" => {
            let v = "GroupDefect.Duplicate";
            GroupDefect::Duplicate {
                first: index(v, "first")?,
                second: index(v, "second")?,
            }
            .to_string()
        }
        "GroupDefect.ProductMissing" => {
            let v = "GroupDefect.ProductMissing";
            GroupDefect::ProductMissing {
                left: index(v, "left")?,
                right: index(v, "right")?,
            }
            .to_string()
        }
        "ToleranceDefect.NearCopies" => {
            let v = "ToleranceDefect.NearCopies";
            ToleranceDefect::NearCopies {
                first: index(v, "first")?,
                second: index(v, "second")?,
            }
            .to_string()
        }
        "ToleranceDefect.Unsettled" => ToleranceDefect::Unsettled.to_string(),
        "ToleranceDefect.Residual" => {
            let v = "ToleranceDefect.Residual";
            ToleranceDefect::Residual {
                orthogonality: number(v, "orthogonality")?,
                closure: number(v, "closure")?,
            }
            .to_string()
        }
        "ToleranceDefect.FarFrom" => {
            let v = "ToleranceDefect.FarFrom";
            ToleranceDefect::FarFrom {
                index: index(v, "index")?,
                deviation: number(v, "deviation")?,
            }
            .to_string()
        }
        "ConventionalDefect.Translation" => ConventionalDefect::Translation {
            index: index("ConventionalDefect.Translation", "index")?,
        }
        .to_string(),
        "ConventionalDefect.LinearParts" => ConventionalDefect::LinearParts.to_string(),
        _ => {
            return Err(PyTypeError::new_err(format!(
                "a defect of GroupDefect, ToleranceDefect or ConventionalDefect, not {name}"
            )));
        }
    };
    Ok(text)
}

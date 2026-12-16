//! The boundary of the native module: the checks of the numbers and texts a caller passes, the
//! conversion of results into numbers of JavaScript, and the refusals, which the layer in
//! TypeScript throws as the errors of the language (`crates/MAPPING.md`, rules N and X).
//!
//! Every function of the native module is called by one function of the layer in TypeScript and
//! names it, as its caller called it (`Rational.parse`; the class for a constructor), in the
//! errors that leave it.

use std::borrow::Cow;
use std::fmt::Debug;

use serde::Serialize;
use symcrys::{ConventionalDefect, Error, GroupDefect, Rational, ToleranceDefect};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

/// The largest integer that a `number` of JavaScript holds exactly, and every integer below it:
/// 2⁵³ − 1 (`Number.MAX_SAFE_INTEGER`). An integer of larger magnitude is refused as an overflow,
/// in the input and in a result (rule N).
const LARGEST_SAFE_INTEGER: u64 = (1 << 53) - 1;

#[wasm_bindgen(typescript_custom_section)]
const REFUSAL: &str = r#"
/** A refusal of the native module, which the layer in TypeScript throws as an error of the
 * language: a `TypeError`, a `RangeError` or a `SymcrysError` of the kind and data given. */
export type Refusal =
  | { error: 'TypeError'; message: string }
  | { error: 'RangeError'; message: string }
  | { error: 'SymcrysError'; kind: string; data: Record<string, unknown>; message: string };
"#;

/// A value refused at the boundary or by the crate.
pub(crate) enum Refusal {
    /// A value of the wrong type: a `TypeError`, with the text of the binding.
    Type(String),
    /// A value of the wrong shape, length, dimension or range: a `RangeError`, with the text of
    /// the binding.
    Range(String),
    /// A value the crate refuses, or an integer beyond the numbers of JavaScript: a
    /// `SymcrysError` of the variant, with the operation named as the caller called it.
    Crate(Error, &'static str),
}

impl Refusal {
    /// The refusal of an error of the crate in `operation`, for `map_err`.
    pub(crate) fn of(operation: &'static str) -> impl FnOnce(Error) -> Self {
        move |error| Self::Crate(error, operation)
    }

    /// An integer beyond the numbers of JavaScript, or of the crate, in the operation.
    fn overflow(operation: &'static str) -> Self {
        Self::Crate(Error::Overflow { operation }, operation)
    }
}

impl From<Refusal> for JsValue {
    fn from(refusal: Refusal) -> Self {
        let thrown = match refusal {
            Refusal::Type(message) => Thrown::TypeError { message },
            Refusal::Range(message) => Thrown::RangeError { message },
            Refusal::Crate(error, operation) => thrown(error, operation),
        };
        to_js(&thrown)
    }
}

/// A value of the boundary as plain data of JavaScript: objects, arrays, numbers and strings.
pub(crate) fn to_js<T: Serialize>(value: &T) -> JsValue {
    // The types of the boundary hold numbers that a `number` holds (`f64`), strings, booleans,
    // options and lists, which serialise without failure; the error of the serialiser, which
    // would name the value it cannot write, is thrown as it is otherwise.
    serde_wasm_bindgen::to_value(value).unwrap_or_else(Into::into)
}

/// A refusal as the layer in TypeScript reads it (`Refusal` of the declarations above).
// The variants are named after the error classes of JavaScript they become.
#[allow(clippy::enum_variant_names)]
#[derive(Serialize)]
#[serde(tag = "error")]
enum Thrown {
    TypeError {
        message: String,
    },
    RangeError {
        message: String,
    },
    SymcrysError {
        kind: Cow<'static, str>,
        data: Data,
        message: String,
    },
}

/// The error of the crate as the caller in TypeScript reads it: its variant, its fields and the
/// crate's text, with the operation named as the caller called it. An error whose fields hold an
/// integer beyond the numbers of JavaScript is refused as an overflow of the operation (rule N).
fn thrown(error: Error, operation: &'static str) -> Thrown {
    let error = named(error, operation);
    match fields(&error) {
        Ok((kind, data)) => Thrown::SymcrysError {
            kind,
            data,
            message: error.to_string(),
        },
        Err(()) => thrown(Error::Overflow { operation }, operation),
    }
}

/// The error with `operation` as the name of its operation, where its variant names one.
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

/// The fields of a variant of [`Error`], named as in TypeScript (`camelCase`), each number a
/// `number`; `data` of a `SymcrysError`.
#[derive(Serialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
enum Data {
    Operation {
        operation: &'static str,
    },
    InvalidInput {
        operation: &'static str,
        reason: &'static str,
    },
    NotUnimodular {
        determinant: String,
    },
    NotRational {
        entry: f64,
        tolerance: f64,
        largest_denominator: f64,
    },
    NotInteger {
        row: f64,
        column: f64,
        entry: Parts,
    },
    NotWrittenFraction {
        component: f64,
        value: f64,
    },
    InvalidTolerance {
        value: f64,
        kind: &'static str,
        bound: f64,
    },
    Parse {
        input: String,
        expected: String,
    },
    NotAGroup {
        group_defect: Defect,
    },
    OrderExceeded {
        bound: f64,
    },
    Deviation {
        index: f64,
        deviation: f64,
    },
    ElementsExceeded {
        count: f64,
        bound: f64,
    },
    Ambiguous {
        input: String,
        candidates: Vec<String>,
    },
    UnknownSetting {
        index: f64,
        count: f64,
    },
    RotationOrder {
        index: Option<f64>,
        deviation: f64,
    },
    NoGroupWithin {
        tolerance_defect: Defect,
    },
    ToleranceBelowDeviation {
        tolerance: f64,
        deviation: f64,
    },
    NotConventional {
        conventional_defect: Defect,
    },
    NotClosed {
        left: f64,
        right: f64,
        product: f64,
    },
    FormUnresolved {
        dimension: f64,
        pivots: f64,
    },
    NotIndexSymmetric {
        component: f64,
        partner: f64,
        deviation: f64,
    },
    /// A variant without fields.
    None {},
}

/// A variant of [`GroupDefect`], [`ToleranceDefect`] or [`ConventionalDefect`] as TypeScript reads
/// it: an object told apart by `kind`, the name of the variant, with its fields.
#[derive(Serialize)]
#[serde(untagged)]
enum Defect {
    Pair {
        kind: Cow<'static, str>,
        first: f64,
        second: f64,
    },
    Product {
        kind: Cow<'static, str>,
        left: f64,
        right: f64,
    },
    Residual {
        kind: Cow<'static, str>,
        orthogonality: f64,
        closure: f64,
    },
    FarFrom {
        kind: Cow<'static, str>,
        index: f64,
        deviation: f64,
    },
    Element {
        kind: Cow<'static, str>,
        index: f64,
    },
    Unit {
        kind: Cow<'static, str>,
    },
}

/// The numerator and the denominator of a [`Rational`], `RationalParts` in TypeScript.
#[derive(Serialize)]
pub(crate) struct Parts {
    numerator: f64,
    denominator: f64,
}

impl Parts {
    /// The parts of `r`; `Err` where one is beyond the numbers of JavaScript.
    fn of(r: Rational) -> Result<Self, ()> {
        Ok(Self {
            numerator: exact(r.numer())?,
            denominator: exact(r.denom())?,
        })
    }
}

/// The parts of a rational result of `operation` (rule N).
pub(crate) fn parts(r: Rational, operation: &'static str) -> Result<Parts, Refusal> {
    Parts::of(r).map_err(|()| Refusal::overflow(operation))
}

/// An integer result of `operation` as a `number` (rule N).
pub(crate) fn integer_result(n: i64, operation: &'static str) -> Result<f64, Refusal> {
    exact(n).map_err(|()| Refusal::overflow(operation))
}

/// The `number` that holds `n` exactly; `Err` beyond ±(2⁵³ − 1).
fn exact(n: i64) -> Result<f64, ()> {
    if n.unsigned_abs() > LARGEST_SAFE_INTEGER {
        return Err(());
    }
    // Exact: the magnitude is at most 2⁵³ − 1.
    #[allow(clippy::cast_precision_loss)]
    Ok(n as f64)
}

/// A count or an index of the crate as a `number`; `Err` beyond 2⁵³ − 1.
fn count(n: usize) -> Result<f64, ()> {
    i64::try_from(n).map_err(|_| ()).and_then(exact)
}

/// A count of the crate as a `number`; `Err` beyond 2⁵³ − 1.
fn count_u64(n: u64) -> Result<f64, ()> {
    i64::try_from(n).map_err(|_| ()).and_then(exact)
}

/// The variant of an error and its fields; `Err` where a field is an integer beyond the numbers
/// of JavaScript.
// One arm per variant: the match grows with the variants.
#[allow(clippy::too_many_lines)]
fn fields(error: &Error) -> Result<(Cow<'static, str>, Data), ()> {
    let (kind, data) = match error {
        Error::Overflow { operation } => ("Overflow", Data::Operation { operation }),
        Error::Singular { operation } => ("Singular", Data::Operation { operation }),
        Error::NotFinite { operation } => ("NotFinite", Data::Operation { operation }),
        Error::OutOfRange { operation } => ("OutOfRange", Data::Operation { operation }),
        Error::ZeroVector { operation } => ("ZeroVector", Data::Operation { operation }),
        Error::DivisionByZero { operation } => ("DivisionByZero", Data::Operation { operation }),
        Error::InvalidInput { operation, reason } => {
            ("InvalidInput", Data::InvalidInput { operation, reason })
        }
        Error::NotUnimodular { determinant } => (
            "NotUnimodular",
            Data::NotUnimodular {
                determinant: determinant.clone(),
            },
        ),
        Error::NotRational {
            entry,
            tolerance,
            largest_denominator,
        } => (
            "NotRational",
            Data::NotRational {
                entry: *entry,
                tolerance: *tolerance,
                largest_denominator: exact(*largest_denominator)?,
            },
        ),
        Error::NotInteger { row, column, entry } => (
            "NotInteger",
            Data::NotInteger {
                row: count(*row)?,
                column: count(*column)?,
                entry: Parts::of(*entry)?,
            },
        ),
        Error::NotChangeOfBasis => ("NotChangeOfBasis", Data::None {}),
        Error::NotWrittenFraction { component, value } => (
            "NotWrittenFraction",
            Data::NotWrittenFraction {
                component: count(*component)?,
                value: *value,
            },
        ),
        Error::InvalidTolerance { value, kind, bound } => (
            "InvalidTolerance",
            Data::InvalidTolerance {
                value: *value,
                kind,
                bound: *bound,
            },
        ),
        Error::Parse { input, expected } => (
            "Parse",
            Data::Parse {
                input: input.clone(),
                expected: expected.to_string(),
            },
        ),
        Error::NotAGroup(defect) => (
            "NotAGroup",
            Data::NotAGroup {
                group_defect: Defect::of_group(*defect)?,
            },
        ),
        Error::OrderExceeded { bound } => (
            "OrderExceeded",
            Data::OrderExceeded {
                bound: count(*bound)?,
            },
        ),
        Error::MetricNotKept { index, deviation } => (
            "MetricNotKept",
            Data::Deviation {
                index: count(*index)?,
                deviation: *deviation,
            },
        ),
        Error::ElementsExceeded { count: n, bound } => (
            "ElementsExceeded",
            Data::ElementsExceeded {
                count: count_u64(*n)?,
                bound: count(*bound)?,
            },
        ),
        Error::Ambiguous { input, candidates } => (
            "Ambiguous",
            Data::Ambiguous {
                input: input.clone(),
                candidates: candidates.clone(),
            },
        ),
        Error::UnknownSetting { index, count: n } => (
            "UnknownSetting",
            Data::UnknownSetting {
                index: count(*index)?,
                count: count(*n)?,
            },
        ),
        Error::NotOrthogonal { index, deviation } => (
            "NotOrthogonal",
            Data::Deviation {
                index: count(*index)?,
                deviation: *deviation,
            },
        ),
        Error::NotCrystallographic { index, deviation } => (
            "NotCrystallographic",
            Data::Deviation {
                index: count(*index)?,
                deviation: *deviation,
            },
        ),
        Error::RotationOrder { index, deviation } => (
            "RotationOrder",
            Data::RotationOrder {
                index: index.map(count).transpose()?,
                deviation: *deviation,
            },
        ),
        Error::NoGroupWithin(defect) => (
            "NoGroupWithin",
            Data::NoGroupWithin {
                tolerance_defect: Defect::of_tolerance(*defect)?,
            },
        ),
        Error::ToleranceBelowDeviation {
            tolerance,
            deviation,
        } => (
            "ToleranceBelowDeviation",
            Data::ToleranceBelowDeviation {
                tolerance: *tolerance,
                deviation: *deviation,
            },
        ),
        Error::NotConventional(defect) => (
            "NotConventional",
            Data::NotConventional {
                conventional_defect: Defect::of_conventional(*defect)?,
            },
        ),
        Error::NotClosed {
            left,
            right,
            product,
        } => (
            "NotClosed",
            Data::NotClosed {
                left: count(*left)?,
                right: count(*right)?,
                product: count(*product)?,
            },
        ),
        Error::FormUnresolved { dimension, pivots } => (
            "FormUnresolved",
            Data::FormUnresolved {
                dimension: count(*dimension)?,
                pivots: count(*pivots)?,
            },
        ),
        Error::NotIndexSymmetric {
            component,
            partner,
            deviation,
        } => (
            "NotIndexSymmetric",
            Data::NotIndexSymmetric {
                component: count(*component)?,
                partner: count(*partner)?,
                deviation: *deviation,
            },
        ),
        // A variant that the crate adds (`Error` is `#[non_exhaustive]`): its name, without data,
        // until it has its arm here, which the coverage test asks for with its row and its kind.
        other => return Ok((variant(other).into(), Data::None {})),
    };
    Ok((kind.into(), data))
}

impl Defect {
    /// A variant of [`GroupDefect`]; `Err` where an index is beyond the numbers of JavaScript.
    fn of_group(defect: GroupDefect) -> Result<Self, ()> {
        Ok(match defect {
            GroupDefect::MissingIdentity => Self::Unit {
                kind: "MissingIdentity".into(),
            },
            GroupDefect::Duplicate { first, second } => Self::Pair {
                kind: "Duplicate".into(),
                first: count(first)?,
                second: count(second)?,
            },
            GroupDefect::ProductMissing { left, right } => Self::Product {
                kind: "ProductMissing".into(),
                left: count(left)?,
                right: count(right)?,
            },
            other => Self::Unit {
                kind: variant(&other).into(),
            },
        })
    }

    /// A variant of [`ToleranceDefect`]; `Err` where an index is beyond the numbers of
    /// JavaScript.
    fn of_tolerance(defect: ToleranceDefect) -> Result<Self, ()> {
        Ok(match defect {
            ToleranceDefect::NearCopies { first, second } => Self::Pair {
                kind: "NearCopies".into(),
                first: count(first)?,
                second: count(second)?,
            },
            ToleranceDefect::Unsettled => Self::Unit {
                kind: "Unsettled".into(),
            },
            ToleranceDefect::Residual {
                orthogonality,
                closure,
            } => Self::Residual {
                kind: "Residual".into(),
                orthogonality,
                closure,
            },
            ToleranceDefect::FarFrom { index, deviation } => Self::FarFrom {
                kind: "FarFrom".into(),
                index: count(index)?,
                deviation,
            },
            other => Self::Unit {
                kind: variant(&other).into(),
            },
        })
    }

    /// A variant of [`ConventionalDefect`]; `Err` where an index is beyond the numbers of
    /// JavaScript.
    fn of_conventional(defect: ConventionalDefect) -> Result<Self, ()> {
        Ok(match defect {
            ConventionalDefect::Translation { index } => Self::Element {
                kind: "Translation".into(),
                index: count(index)?,
            },
            ConventionalDefect::LinearParts => Self::Unit {
                kind: "LinearParts".into(),
            },
            other => Self::Unit {
                kind: variant(&other).into(),
            },
        })
    }
}

/// The name of the variant of an enum of the crate, the first word of its `Debug` form: for a
/// variant that the binding does not know yet (the enums of errors are `#[non_exhaustive]`).
fn variant<T: Debug>(value: &T) -> String {
    format!("{value:?}")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// A number the caller passes as the argument `name` of `operation`.
pub(crate) fn number(value: &JsValue, name: &str, operation: &str) -> Result<f64, Refusal> {
    value.as_f64().ok_or_else(|| {
        Refusal::Type(format!(
            "{operation}: {name} must be a number, not {}",
            type_of(value)
        ))
    })
}

/// A text the caller passes as the argument `name` of `operation`.
pub(crate) fn text(value: &JsValue, name: &str, operation: &str) -> Result<String, Refusal> {
    value.as_string().ok_or_else(|| {
        Refusal::Type(format!(
            "{operation}: {name} must be a string, not {}",
            type_of(value)
        ))
    })
}

/// An integer the caller passes as the argument `name` of `operation`: a `TypeError` where it is
/// no number or no integer (`NaN` and the infinities included), an overflow beyond ±(2⁵³ − 1),
/// where a `number` no longer holds every integer (rule N).
pub(crate) fn integer(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<i64, Refusal> {
    integer_of(number(value, name, operation)?, name, operation)
}

/// The integer `x`, the argument `name` of `operation`, as [`integer`] reads it.
pub(crate) fn integer_of(x: f64, name: &str, operation: &'static str) -> Result<i64, Refusal> {
    if !x.is_finite() || x.fract() != 0.0 {
        return Err(Refusal::Type(format!(
            "{operation}: {name} must be an integer, not {}",
            js_number(x)
        )));
    }
    // 2⁵³ − 1 is exact in an `f64`.
    #[allow(clippy::cast_precision_loss)]
    let largest = LARGEST_SAFE_INTEGER as f64;
    if x.abs() > largest {
        return Err(Refusal::overflow(operation));
    }
    // Exact: an integer of magnitude at most 2⁵³ − 1.
    #[allow(clippy::cast_possible_truncation)]
    Ok(x as i64)
}

/// A count or an index the caller passes as the argument `name` of `operation`: an integer as
/// [`integer_of`] reads it, and a `RangeError` where it is negative or beyond the counts of the
/// crate (`usize`).
pub(crate) fn index_of(x: f64, name: &str, operation: &'static str) -> Result<usize, Refusal> {
    let n = integer_of(x, name, operation)?;
    usize::try_from(n).map_err(|_| {
        Refusal::Range(format!(
            "{operation}: {name} must be an integer from 0 to {}, not {n}",
            usize::MAX
        ))
    })
}

/// The type of a value as JavaScript's `typeof` names it, `null` for `null`.
fn type_of(value: &JsValue) -> String {
    if value.is_null() {
        return "null".to_owned();
    }
    value
        .js_typeof()
        .as_string()
        .unwrap_or_else(|| "a value of no type of JavaScript".to_owned())
}

/// A `number` as JavaScript writes it where Rust writes it otherwise: `NaN`, `Infinity`,
/// `-Infinity`; the shortest digits that read back as the number otherwise.
fn js_number(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_owned()
    } else if x.is_infinite() {
        if x > 0.0 { "Infinity" } else { "-Infinity" }.to_owned()
    } else {
        format!("{x:?}")
    }
}

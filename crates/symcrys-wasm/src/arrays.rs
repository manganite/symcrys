//! The arrays of the boundary (`crates/MAPPING.md`, rule N): the arrays of numbers, of rationals
//! and of arrays that a caller passes, read entry by entry with the checks of [`crate::boundary`],
//! their length the dimension of the data (decision 2); and the arrays of a result, as numbers
//! and as the parts of rationals.

use serde::Deserialize;
use symcrys::{Matrix, Rational, Vector};
use wasm_bindgen::JsValue;

use crate::boundary::{Refusal, integer, integer_result, number, parts, serde_reason, type_of};
use crate::conversion::Parts;

/// The dimension of a matrix, vector or list of indices whose length is not 1, 2 or 3.
const DIMENSIONS: &str = "the crate computes in 1, 2 and 3 dimensions";

/// A value of JavaScript as it is, an entry of an array.
#[derive(Deserialize)]
pub(crate) struct Item(#[serde(with = "serde_wasm_bindgen::preserve")] pub(crate) JsValue);

/// The entries of the array that the caller passes as `name`: a `TypeError` where it is no array.
pub(crate) fn entries(
    value: &JsValue,
    name: &str,
    operation: &str,
) -> Result<Vec<JsValue>, Refusal> {
    if !value.is_array() {
        return Err(Refusal::Type(format!(
            "{operation}: {name} must be an array, not {}",
            type_of(value)
        )));
    }
    serde_wasm_bindgen::from_value::<Vec<Item>>(value.clone())
        .map(|items| items.into_iter().map(|item| item.0).collect())
        .map_err(|e| {
            Refusal::Type(format!(
                "{operation}: {name} is an array that is not read: {}",
                serde_reason(&e)
            ))
        })
}

/// The integers of the array `name` (rule N).
pub(crate) fn integers(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Vec<i64>, Refusal> {
    entries(value, name, operation)?
        .iter()
        .enumerate()
        .map(|(j, x)| integer(x, &format!("entry {j} of {name}"), operation))
        .collect()
}

/// The numbers of the array `name`, finite or not: the crate refuses what it cannot take.
pub(crate) fn numbers(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    entries(value, name, operation)?
        .iter()
        .enumerate()
        .map(|(j, x)| number(x, &format!("entry {j} of {name}"), operation))
        .collect()
}

/// The fields of a rational: those of a `Rational` of the package or of its JSON form.
#[derive(Deserialize)]
struct RationalFields {
    numerator: Item,
    denominator: Item,
}

/// The rational `name`: an object with the integers `numerator` and `denominator`, a `Rational`
/// of the package or its JSON form, read by the crate.
pub(crate) fn rational(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Rational, Refusal> {
    let refused = || {
        Refusal::Type(format!(
            "{operation}: {name} must be a Rational, an object of a numerator and a denominator, \
             not {}",
            type_of(value)
        ))
    };
    if !value.is_object() || value.is_array() {
        return Err(refused());
    }
    let fields: RationalFields =
        serde_wasm_bindgen::from_value(value.clone()).map_err(|_| refused())?;
    let n = integer(
        &fields.numerator.0,
        &format!("the numerator of {name}"),
        operation,
    )?;
    let d = integer(
        &fields.denominator.0,
        &format!("the denominator of {name}"),
        operation,
    )?;
    Rational::new(n, d).map_err(Refusal::of(operation))
}

/// The rationals of the array `name`.
pub(crate) fn rationals(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Vec<Rational>, Refusal> {
    entries(value, name, operation)?
        .iter()
        .enumerate()
        .map(|(j, x)| rational(x, &format!("entry {j} of {name}"), operation))
        .collect()
}

/// The rows of the matrix `name`, each read by `row`.
pub(crate) fn rows<T>(
    value: &JsValue,
    name: &str,
    operation: &'static str,
    row: impl Fn(&JsValue, &str, &'static str) -> Result<Vec<T>, Refusal>,
) -> Result<Vec<Vec<T>>, Refusal> {
    entries(value, name, operation)?
        .iter()
        .enumerate()
        .map(|(i, x)| row(x, &format!("row {i} of {name}"), operation))
        .collect()
}

/// How many entries `name` holds, as a refusal says it: "there are 2 entries in the indices".
pub(crate) fn entries_in(n: usize, name: &str) -> String {
    if n == 1 {
        format!("there is 1 entry in {name}")
    } else {
        format!("there are {n} entries in {name}")
    }
}

/// The dimension of the data `name` of length `n`: 1, 2 or 3, else a `RangeError`.
pub(crate) fn dimension(n: usize, name: &str, operation: &str) -> Result<usize, Refusal> {
    if (1..=3).contains(&n) {
        Ok(n)
    } else {
        Err(Refusal::Range(format!(
            "{operation}: {}, and {DIMENSIONS}: pass 1, 2 or 3 entries, one per axis",
            entries_in(n, name)
        )))
    }
}

/// The dimension a caller passes as a number to `operation`: 1, 2 or 3, else a `RangeError`.
pub(crate) fn dimension_given(n: usize, operation: &str) -> Result<usize, Refusal> {
    if (1..=3).contains(&n) {
        Ok(n)
    } else {
        Err(Refusal::Range(format!(
            "{operation}: the dimension is {n}, and {DIMENSIONS}: pass 1, 2 or 3"
        )))
    }
}

/// The entries of `name` as an array of length `N`, the dimension of what it is passed to: a
/// `RangeError` for another length.
pub(crate) fn array<T, const N: usize>(
    values: Vec<T>,
    name: &str,
    operation: &str,
) -> Result<[T; N], Refusal> {
    let n = values.len();
    values.try_into().map_err(|_| {
        Refusal::Range(format!(
            "{operation}: {}, and the dimension is {N}: pass {N} entries",
            entries_in(n, name)
        ))
    })
}

/// The rows of `name` as a matrix of `N` × `N` entries, `N` the dimension of what it is passed
/// to: a `RangeError` for another shape.
pub(crate) fn square<T, const N: usize>(
    rows: Vec<Vec<T>>,
    name: &str,
    operation: &str,
) -> Result<Matrix<T, N>, Refusal> {
    let mut out = Vec::with_capacity(N);
    for (i, row) in rows.into_iter().enumerate() {
        out.push(array::<T, N>(
            row,
            &format!("row {i} of {name}"),
            operation,
        )?);
    }
    Ok(Matrix::from(array::<[T; N], N>(out, name, operation)?))
}

/// The vector of the entries of `name`, of length `N`.
pub(crate) fn vector<T, const N: usize>(
    values: Vec<T>,
    name: &str,
    operation: &str,
) -> Result<Vector<T, N>, Refusal> {
    Ok(Vector::from(array::<T, N>(values, name, operation)?))
}

/// Integers of a result of `operation` as `number`s (rule N).
pub(crate) fn integers_result(
    values: impl IntoIterator<Item = i64>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    values
        .into_iter()
        .map(|n| integer_result(n, operation))
        .collect()
}

/// The parts of the rationals of a result of `operation` (rule N).
pub(crate) fn rationals_result(
    values: impl IntoIterator<Item = Rational>,
    operation: &'static str,
) -> Result<Vec<Parts>, Refusal> {
    values.into_iter().map(|r| parts(r, operation)).collect()
}

/// Calls `$f::<N>($args)` for the dimension `$n`, 1, 2 or 3, of the data `$name` of
/// `$operation`, and refuses another with a `RangeError`; `$f<T>(…)` calls `$f::<T<N>, N>(…)`
/// with the type `T<N>` of the crate of that dimension.
macro_rules! by_dimension {
    ($n:expr, $name:expr, $operation:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match $crate::arrays::dimension($n, $name, $operation)? {
            1 => $f::<1>($($arg),*),
            2 => $f::<2>($($arg),*),
            _ => $f::<3>($($arg),*),
        }
    };
    ($n:expr, $name:expr, $operation:expr, $f:ident<$t:ident>($($arg:expr),* $(,)?)) => {
        match $crate::arrays::dimension($n, $name, $operation)? {
            1 => $f::<$t<1>, 1>($($arg),*),
            2 => $f::<$t<2>, 2>($($arg),*),
            _ => $f::<$t<3>, 3>($($arg),*),
        }
    };
}
pub(crate) use by_dimension;

/// The dimensions other than `$n`, of 1, 2 and 3, in which the crate reads `$text` as `$t<N>`,
/// each asked of the crate, written for the sentence on the argument `dimension` of a refusal
/// (`boundary::remedy_of_argument`).
macro_rules! dimensions_reading {
    ($n:expr, $t:ident, $text:expr) => {{
        let n: usize = $n;
        let text: &str = $text;
        [
            (1, text.parse::<$t<1>>().is_ok()),
            (2, text.parse::<$t<2>>().is_ok()),
            (3, text.parse::<$t<3>>().is_ok()),
        ]
        .into_iter()
        .filter(|&(d, reads)| d != n && reads)
        .map(|(d, _)| d.to_string())
        .collect::<Vec<String>>()
    }};
}
pub(crate) use dimensions_reading;

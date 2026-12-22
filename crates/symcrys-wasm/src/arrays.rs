//! The arrays of the boundary (`crates/MAPPING.md`, rule N): the arrays of numbers, of rationals
//! and of arrays that a caller passes, which the layer wrote as flat data, checked
//! (`crate::flat::Input`), their length the dimension of the data (decision 2), checked here; the
//! arrays of other values that a caller passes, read entry by entry; and the arrays of a result,
//! as numbers and as the parts of rationals.

use serde::Deserialize;
use symcrys::{Matrix, Rational, Vector};
use wasm_bindgen::JsValue;

use crate::boundary::{Refusal, integer, integer_result, parts, serde_reason, type_of};
use crate::conversion::Parts;
use crate::flat::Input;

/// The dimension of a matrix, vector or list of indices whose length is not 1, 2 or 3.
const DIMENSIONS: &str = "the crate computes in 1, 2 and 3 dimensions";

/// A value of JavaScript as it is, an entry of an array.
#[derive(Deserialize)]
pub(crate) struct Item(#[serde(with = "serde_wasm_bindgen::preserve")] pub(crate) JsValue);

/// The entries of the array of values other than numbers that the caller passes as `name` (the
/// names of members, objects): a `TypeError` where it is no array.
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

/// The integers of the list that the layer wrote, an argument of `operation`.
pub(crate) fn integers(data: &[f64], operation: &'static str) -> Result<Vec<i64>, Refusal> {
    Input::read(data, operation, |r| Ok(r.integers()))
}

/// The numbers of the list that the layer wrote, an argument of `operation`, finite or not: the
/// crate refuses what it cannot take.
pub(crate) fn numbers(data: &[f64], operation: &'static str) -> Result<Vec<f64>, Refusal> {
    Input::read(data, operation, |r| Ok(r.numbers()))
}

/// The rationals of the list that the layer wrote, an argument of `operation`.
pub(crate) fn rationals(data: &[f64], operation: &'static str) -> Result<Vec<Rational>, Refusal> {
    Input::read(data, operation, Input::rationals)
}

/// The rows of integers of the matrix that the layer wrote, an argument of `operation`.
pub(crate) fn integer_rows(
    data: &[f64],
    operation: &'static str,
) -> Result<Vec<Vec<i64>>, Refusal> {
    Input::read(data, operation, |r| r.list(|r| Ok(r.integers())))
}

/// The rows of numbers of the matrix that the layer wrote, an argument of `operation`.
pub(crate) fn number_rows(data: &[f64], operation: &'static str) -> Result<Vec<Vec<f64>>, Refusal> {
    Input::read(data, operation, |r| r.list(|r| Ok(r.numbers())))
}

/// The rows of rationals of the matrix that the layer wrote, an argument of `operation`.
pub(crate) fn rational_rows(
    data: &[f64],
    operation: &'static str,
) -> Result<Vec<Vec<Rational>>, Refusal> {
    Input::read(data, operation, |r| r.list(Input::rationals))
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

/// The dimension that a caller, or an instance, passes as a number to `operation`: an integer as
/// [`integer`] reads it, and a `RangeError` for any but 1, 2 and 3, negative ones included, in
/// one text.
pub(crate) fn dimension_given(value: &JsValue, operation: &'static str) -> Result<usize, Refusal> {
    dimension_named(value, "the dimension", operation)
}

/// The dimension of the field `dimension` of the JSON form that `operation` reads, as
/// [`dimension_given`] reads that of a caller.
pub(crate) fn dimension_field(value: &JsValue, operation: &'static str) -> Result<usize, Refusal> {
    dimension_named(value, "dimension", operation)
}

/// The dimension `name` of [`dimension_given`] and [`dimension_field`].
fn dimension_named(value: &JsValue, name: &str, operation: &'static str) -> Result<usize, Refusal> {
    let n = integer(value, name, operation)?;
    match usize::try_from(n) {
        Ok(d @ 1..=3) => Ok(d),
        _ => Err(Refusal::Range(format!(
            "{operation}: {name} is {n}, and {DIMENSIONS}: pass 1, 2 or 3"
        ))),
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
            "{operation}: {}, and the dimension is {N}: pass {}",
            entries_in(n, name),
            if N == 1 {
                "1 entry".to_owned()
            } else {
                format!("{N} entries")
            }
        ))
    })
}

/// The refusal of `operation` for `name`, a value of the package of dimension `n` (an `Hkl`, a
/// `Uvw`, an operation, a change, an orthogonal matrix, a lattice basis), passed where the
/// dimension is `expected`, that of the receiver or of the values it is passed with: a
/// `RangeError` (decision 17), in one text for every value of the package; a plain array that a
/// caller writes is refused by [`array()`] and [`square`] instead.
pub(crate) fn other_dimension(name: &str, n: usize, expected: usize, operation: &str) -> Refusal {
    Refusal::Range(format!(
        "{operation}: {name} is of dimension {n}, and the dimension is {expected}: pass one of \
         dimension {expected}"
    ))
}

/// The data of `name`, a value of the package whose dimension is their length (the indices of an
/// `Hkl` or a `Uvw`), in the dimension `N`: [`other_dimension`] for another.
pub(crate) fn of_value<T, const N: usize>(
    values: Vec<T>,
    name: &str,
    operation: &str,
) -> Result<[T; N], Refusal> {
    let n = values.len();
    values
        .try_into()
        .map_err(|_| other_dimension(name, n, N, operation))
}

/// The rows of `name`, a value of the package whose dimension is their number (the matrix of an
/// operation, of a change, of a lattice basis), in the dimension `N`: [`other_dimension`] for
/// another number of rows; rows of another length, which a caller writes in a plain array where
/// it makes the value, by [`square`].
pub(crate) fn square_of_value<T, const N: usize>(
    rows: Vec<Vec<T>>,
    name: &str,
    rows_name: &str,
    operation: &str,
) -> Result<Matrix<T, N>, Refusal> {
    if rows.len() != N {
        return Err(other_dimension(name, rows.len(), N, operation));
    }
    square(rows, rows_name, operation)
}

/// The refusal of `operation`, a method that the crate has for `values` only, named with their
/// dimensions (`"indices of dimension 3"`, `"groups of dimension 1 and 2"`), asked of a value of
/// dimension `n`: a `RangeError` (decision 17), in one text for every such method, the layer's
/// included (`onlyOf` of `ts/values.ts`).
pub(crate) fn only_of(values: &str, n: usize, operation: &str) -> Refusal {
    Refusal::Range(format!(
        "{operation}: the crate has this for {values} only, not of dimension {n}"
    ))
}

/// What a list of operations is to the caller, by which a refusal names its entries.
#[derive(Clone, Copy)]
pub(crate) enum Listed<'a> {
    /// An argument: `operation 1`.
    Argument,
    /// The field of this name of a JSON form: `entry 1 of operations`.
    Field(&'a str),
}

impl Listed<'_> {
    /// The entry `i` of the list.
    pub(crate) fn entry(self, i: usize) -> String {
        match self {
            Self::Argument => format!("operation {i}"),
            Self::Field(name) => format!("entry {i} of {name}"),
        }
    }
}

/// The dimension of the operations of a list that `operation` makes a group of, all of one, each
/// given by `dimension`: a `RangeError` for an empty list, which gives none (of a JSON form the
/// layer refuses it, `jsonFilled` of `ts/arguments.ts`), and for operations of different
/// dimensions (decision 2), in one text for every group of a caller.
pub(crate) fn dimension_of_list<T>(
    ops: &[T],
    dimension: impl Fn(&T) -> usize,
    listed: Listed,
    operation: &str,
) -> Result<usize, Refusal> {
    let Some(first) = ops.first() else {
        return Err(Refusal::Range(format!(
            "{operation}: the list of operations is empty, and the dimension is that of the \
             operations: pass at least the identity"
        )));
    };
    let n = dimension(first);
    if let Some(i) = ops.iter().position(|op| dimension(op) != n) {
        return Err(Refusal::Range(format!(
            "{operation}: {} is of dimension {}, {} of dimension {n}: the operations of a group \
             are of one dimension",
            listed.entry(i),
            dimension(&ops[i]),
            listed.entry(0)
        )));
    }
    Ok(n)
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

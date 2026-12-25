//! The lattice directions in letters of the crate for the class `SymbolicDirection` of the layer in
//! TypeScript (`crates/MAPPING.md`, "Crystal forms and indices"), and the polar axes and nonpolar
//! directions of a setting, which are given by them. The class holds the text and the dimension of
//! its value, which pass the boundary with each question and which the crate reads again; every
//! answer is the crate's.

use symcrys::{SymbolicDirection, Uvw};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    by_dimension, dimension_field, dimension_given, dimensions_reading, integers, integers_result,
    of_value,
};
use crate::boundary::{Refusal, remedy_of_argument, text};
use crate::flat::{Flat, encode_fields};
use crate::settings::{by_setting, setting_of};

/// The text and the dimension of directions in letters as the fields of a flat result.
struct Parts {
    text: String,
    dimension: f64,
}

encode_fields!(Parts { text, dimension });

impl Parts {
    fn of<const N: usize>(directions: &SymbolicDirection<N>) -> Self {
        // N is 1, 2 or 3.
        #[allow(clippy::cast_precision_loss)]
        let dimension = N as f64;
        Self {
            text: directions.to_string(),
            dimension,
        }
    }
}

/// The directions of the text in the dimension `N`.
fn read<const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<SymbolicDirection<N>, Refusal> {
    text.parse().map_err(Refusal::of(operation))
}

/// `parse(text, dimension)` and `fromJSON`.
fn made<const N: usize>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    Flat::of(&Parts::of(&read::<N>(text, operation)?), operation)
}

/// The text and the dimension that a caller or an instance passes.
fn given(
    input: &JsValue,
    dimension: &JsValue,
    operation: &'static str,
) -> Result<(String, usize), Refusal> {
    Ok((
        text(input, "the text", operation)?,
        dimension_given(dimension, operation)?,
    ))
}

/// `coefficients()`.
fn coefficients<const N: usize>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    Flat::of(read::<N>(text, operation)?.coefficients(), operation)
}

/// `single()`.
fn single<const N: usize>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    Flat::of(&read::<N>(text, operation)?.single(), operation)
}

/// The indices of an `Uvw` of the dimension of the directions, named `name`.
fn uvw<const N: usize>(
    indices: Vec<i64>,
    name: &str,
    operation: &'static str,
) -> Result<Uvw<N>, Refusal> {
    Ok(Uvw(of_value::<i64, N>(indices, name, operation)?))
}

/// `contains(direction)`.
fn contains<const N: usize>(
    text: &str,
    direction: Vec<i64>,
    operation: &'static str,
) -> Result<bool, Refusal> {
    let direction = uvw::<N>(direction, "the direction", operation)?;
    let directions = read::<N>(text, operation)?;
    directions
        .contains(direction)
        .map_err(Refusal::of(operation))
}

/// `substitute(values)`.
fn substitute<const N: usize>(
    text: &str,
    values: Vec<i64>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let values = uvw::<N>(values, "the values", operation)?;
    let directions = read::<N>(text, operation)?;
    let given = directions
        .substitute(values)
        .map_err(Refusal::of(operation))?;
    Flat::of(&integers_result(given.0, operation)?, operation)
}

/// `equals(other)`: directions of different dimensions are values of different types, never equal.
fn equal<const N: usize>(
    text: &str,
    other: &(String, usize),
    operation: &'static str,
) -> Result<bool, Refusal> {
    let this = read::<N>(text, operation)?;
    Ok(other.1 == N && this == read::<N>(&other.0, operation)?)
}

/// `SymbolicDirection.parse(text, dimension)`: the directions the crate reads.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`, with the dimensions in which the
/// crate reads the text where it reads it in others.
#[wasm_bindgen]
pub fn symbolic_direction_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicDirection.parse";
    let (input, n) = given(input, dimension, OPERATION)?;
    Ok(
        by_dimension!(n, "the dimension", OPERATION, made(&input, OPERATION)).map_err(
            |refusal| {
                refusal.remedied(|| {
                    remedy_of_argument(
                        "the dimension",
                        &dimensions_reading!(n, SymbolicDirection, &input),
                    )
                })
            },
        )?,
    )
}

/// `SymbolicDirection.fromJSON(json)`: the directions of the fields of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`.
#[wasm_bindgen]
pub fn symbolic_direction_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicDirection.fromJSON";
    let (input, n) = (
        text(input, "text", OPERATION)?,
        dimension_field(dimension, OPERATION)?,
    );
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        made(&input, OPERATION)
    )?)
}

/// `coefficients()` of `SymbolicDirection`: the coefficients of u, v, w in each index, by rows.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_direction_coefficients(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicDirection.coefficients";
    let (input, n) = given(input, dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        coefficients(&input, OPERATION)
    )?)
}

/// `single()` of `SymbolicDirection`: the single direction, `undefined` for directions in letters.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_direction_single(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicDirection.single";
    let (input, n) = given(input, dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        single(&input, OPERATION)
    )?)
}

/// `contains(direction)` of `SymbolicDirection`: whether some values of the letters give it.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a direction of another dimension, and the
/// refusals of [`SymbolicDirection::contains`].
#[wasm_bindgen]
pub fn symbolic_direction_contains(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] direction: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "SymbolicDirection.contains";
    let (input, n) = given(input, dimension, OPERATION)?;
    let direction = integers(direction, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        contains(&input, direction, OPERATION)
    )?)
}

/// `substitute(values)` of `SymbolicDirection`: the direction for the values u, v, w of an `Uvw`.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for values of another dimension, and the
/// refusals of [`SymbolicDirection::substitute`].
#[wasm_bindgen]
pub fn symbolic_direction_substitute(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] values: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicDirection.substitute";
    let (input, n) = given(input, dimension, OPERATION)?;
    let values = integers(values, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        substitute(&input, values, OPERATION)
    )?)
}

/// `equals(other)` of `SymbolicDirection` (`Eq` of the crate).
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_direction_equals(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] other_input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] other_dimension: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "SymbolicDirection.equals";
    let (input, n) = given(input, dimension, OPERATION)?;
    let other = given(other_input, other_dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        equal(&input, &other, OPERATION)
    )?)
}

/// `polarAxes()` of `Setting`: the polar axes of a point group.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_polar_axes(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "polarAxes", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let axes: Vec<Uvw<N>> = setting.polar_axes();
        Ok(Flat::of(&axes, OPERATION)?)
    })
}

/// `nonpolarDirections()` of `Setting`: the sets of nonpolar directions of a point group,
/// equivalent ones together.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_nonpolar_directions(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "nonpolarDirections", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let sets: Vec<Vec<SymbolicDirection<N>>> = setting.nonpolar_directions();
        let parts: Vec<Vec<Parts>> = sets
            .iter()
            .map(|equivalent| equivalent.iter().map(Parts::of).collect())
            .collect();
        Ok(Flat::of(&parts, OPERATION)?)
    })
}

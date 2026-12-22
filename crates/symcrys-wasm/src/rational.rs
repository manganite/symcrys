//! [`Rational`] for the class `Rational` of the layer in TypeScript (`crates/MAPPING.md`,
//! decision 7): every value is made, read, compared and written by the crate. A rational passes
//! the boundary as its parts, `RationalParts`; the instance methods receive the parts of their
//! instance, which the crate reads again as a fraction in lowest terms.

use symcrys::Rational;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, integer, integer_result, number, order, parts, text};
use crate::flat::Flat;

#[wasm_bindgen(typescript_custom_section)]
const PARTS: &str = r"
/** The numerator and the denominator of a rational in lowest terms, the denominator positive. */
export interface RationalParts { numerator: number; denominator: number }
";

/// The rational `numerator/denominator` of the caller, read by the crate.
fn read(
    numerator: &JsValue,
    denominator: &JsValue,
    operation: &'static str,
) -> Result<Rational, Refusal> {
    read_named(
        [numerator, denominator],
        ["the numerator", "the denominator"],
        operation,
    )
}

/// The rational of the numerator and the denominator `parts`, named `names`, read by the crate.
fn read_named(
    parts: [&JsValue; 2],
    names: [&str; 2],
    operation: &'static str,
) -> Result<Rational, Refusal> {
    let n = integer(parts[0], names[0], operation)?;
    let d = integer(parts[1], names[1], operation)?;
    Rational::new(n, d).map_err(Refusal::of(operation))
}

/// The parts of `r`, a result of `operation`.
fn result(r: Rational, operation: &'static str) -> Result<Vec<f64>, JsValue> {
    Ok(Flat::of(&parts(r, operation)?, operation)?)
}

/// `new Rational(numerator, denominator)`: the fraction in lowest terms.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`].
#[wasm_bindgen]
pub fn rational_new(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Rational";
    result(read(numerator, denominator, OPERATION)?, OPERATION)
}

/// `Rational.fromJSON(json)`: the fraction of the fields of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`].
#[wasm_bindgen]
pub fn rational_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] denominator: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Rational.fromJSON";
    let read = read_named(
        [numerator, denominator],
        ["numerator", "denominator"],
        OPERATION,
    )?;
    result(read, OPERATION)
}

/// `Rational.from(n)`: the integer as a rational.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's conversion `TryFrom<i64>` of `Rational`.
#[wasm_bindgen]
pub fn rational_from(
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Rational.from";
    let n = integer(n, "n", OPERATION)?;
    result(
        Rational::try_from(n).map_err(Refusal::of(OPERATION))?,
        OPERATION,
    )
}

/// `Rational.fromNumber(x)`: the exact value of a floating-point number.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::from_f64`].
#[wasm_bindgen]
pub fn rational_from_number(
    #[wasm_bindgen(unchecked_param_type = "number")] x: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Rational.fromNumber";
    let x = number(x, "x", OPERATION)?;
    result(
        Rational::from_f64(x).map_err(Refusal::of(OPERATION))?,
        OPERATION,
    )
}

/// `Rational.parse(text)`: the rational the text writes.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`.
#[wasm_bindgen]
pub fn rational_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Rational.parse";
    result(
        text(input, "the text", OPERATION)?
            .parse::<Rational>()
            .map_err(Refusal::of(OPERATION))?,
        OPERATION,
    )
}

/// `Rational.ZERO`.
///
/// # Errors
///
/// None: zero is a number of JavaScript.
#[wasm_bindgen]
pub fn rational_zero() -> Result<Vec<f64>, JsValue> {
    result(Rational::ZERO, "Rational.ZERO")
}

/// `Rational.ONE`.
///
/// # Errors
///
/// None: one is a number of JavaScript.
#[wasm_bindgen]
pub fn rational_one() -> Result<Vec<f64>, JsValue> {
    result(Rational::ONE, "Rational.ONE")
}

/// `toString()`: the text of the crate, `n` or `n/d`.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen]
pub fn rational_to_string(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
) -> Result<String, JsValue> {
    Ok(read(numerator, denominator, "Rational.toString")?.to_string())
}

/// `toNumber()`: the nearest `number`, as the crate rounds it.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen]
pub fn rational_to_number(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
) -> Result<f64, JsValue> {
    Ok(read(numerator, denominator, "Rational.toNumber")?.to_f64())
}

/// `isInteger()`.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen]
pub fn rational_is_integer(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
) -> Result<bool, JsValue> {
    Ok(read(numerator, denominator, "Rational.isInteger")?.is_integer())
}

/// `isZero()`.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen]
pub fn rational_is_zero(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
) -> Result<bool, JsValue> {
    Ok(read(numerator, denominator, "Rational.isZero")?.is_zero())
}

/// `floor()`: the largest integer not above the number.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen]
pub fn rational_floor(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "Rational.floor";
    Ok(integer_result(
        read(numerator, denominator, OPERATION)?.floor(),
        OPERATION,
    )?)
}

/// `ceil()`: the smallest integer not below the number.
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen]
pub fn rational_ceil(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "Rational.ceil";
    Ok(integer_result(
        read(numerator, denominator, OPERATION)?.ceil(),
        OPERATION,
    )?)
}

/// `equals(other)`: whether the two are the same number (`Eq` of the crate).
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen]
pub fn rational_equals(
    #[wasm_bindgen(unchecked_param_type = "number")] numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] denominator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] other_numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] other_denominator: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "Rational.equals";
    let a = read(numerator, denominator, OPERATION)?;
    let b = read(other_numerator, other_denominator, OPERATION)?;
    Ok(a == b)
}

/// `Rational.compare(a, b)`: -1, 0 or 1 as `a` is below, equal to or above `b` (`Ord` of the
/// crate).
///
/// # Errors
///
/// The refusals of the boundary and of [`Rational::new`] for parts that are no rational.
#[wasm_bindgen(unchecked_return_type = "-1 | 0 | 1")]
pub fn rational_compare(
    #[wasm_bindgen(unchecked_param_type = "number")] a_numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] a_denominator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b_numerator: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b_denominator: &JsValue,
) -> Result<i32, JsValue> {
    const OPERATION: &str = "Rational.compare";
    let a = read(a_numerator, a_denominator, OPERATION)?;
    let b = read(b_numerator, b_denominator, OPERATION)?;
    Ok(order(&a, &b))
}

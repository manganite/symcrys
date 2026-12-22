//! The boundary of the native module: the checks of the numbers and texts a caller passes, the
//! conversion of results into numbers of JavaScript, and the refusals, which the layer in
//! TypeScript throws as the errors of the language (`crates/MAPPING.md`, rules N and X; the
//! conversions that need no JavaScript are in [`crate::conversion`]).
//!
//! Every function of the native module is called by one function of the layer in TypeScript and
//! names it, as its caller called it (`Rational.parse`; the class for a constructor), in the
//! errors that leave it.

use std::borrow::Cow;
use std::cmp::Ordering;

use serde::Serialize;
use symcrys::{Error, Rational};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::conversion::{Data, LARGEST_SAFE_INTEGER, Parts, exact, fields, js_number, variant};

#[wasm_bindgen(typescript_custom_section)]
const REFUSAL: &str = r#"
/** A refusal of the native module, which the layer in TypeScript throws as an error of the
 * language: a `TypeError`, a `RangeError` or a `SymcrysError` of the kind and data given; an
 * `Error` where an input that the layer wrote is not read as written, which no caller causes. */
export type Refusal =
  | { error: 'Error'; message: string }
  | { error: 'TypeError'; message: string }
  | { error: 'RangeError'; message: string }
  | { error: 'SymcrysError'; kind: string; data: Record<string, unknown>; message: string };
"#;

/// What the integers of JavaScript are, in the texts of the overflows of the boundary.
const SAFE_INTEGERS: &str =
    "beyond ±(2⁵³ − 1) = ±9007199254740991, the integers that a number of JavaScript holds exactly";

/// A value refused at the boundary or by the crate.
pub(crate) enum Refusal {
    /// A value of the wrong type: a `TypeError`, with the text of the binding.
    Type(String),
    /// A value of the wrong shape, length, dimension or range: a `RangeError`, with the text of
    /// the binding.
    Range(String),
    /// A value the crate refuses: a `SymcrysError` of the variant, with the operation named as
    /// the caller called it and the crate's text, followed by the binding's sentence on a remedy
    /// in its own API where there is one ([`Refusal::remedied`]).
    Crate {
        /// The crate's error.
        error: Error,
        /// The operation, as the caller called it.
        operation: &'static str,
        /// The binding's sentence on the remedy, after the crate's text.
        remedy: Option<String>,
    },
    /// An integer beyond ±(2⁵³ − 1) in the input, a result or an error of `operation`: a
    /// `SymcrysError` of the kind `Overflow`, as the crate's variant, with the text of the binding.
    Overflow {
        /// The operation, as the caller called it.
        operation: &'static str,
        /// The text of the binding.
        message: String,
    },
    /// An input that the layer wrote and that is not read as written (`flat::Input`, or a value
    /// that only the layer passes), which no input of a caller causes: an `Error`, with the text
    /// of the binding, made by [`Refusal::mismatch`] only.
    Mismatch(String),
}

impl Refusal {
    /// The refusal of an error of the crate in `operation`, for `map_err`.
    pub(crate) fn of(operation: &'static str) -> impl FnOnce(Error) -> Self {
        move |error| Self::Crate {
            error,
            operation,
            remedy: None,
        }
    }

    /// The refusal of the crate with the binding's sentence on a remedy that lies in the
    /// binding's own API (an option, an argument, a type of the language), written after the
    /// crate's text, which it never changes (`crates/MAPPING.md`, rule X): `remedy` is asked
    /// only of a refusal of the crate, and only where it is one; any other refusal is kept as it
    /// is. Every such sentence of the package passes here.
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

    /// The refusal of a value that the layer passed to `operation` and that the native module
    /// does not read as the layer wrote it, `what` saying which: an `Error`, which no input of a
    /// caller causes (decision 20), in one text for every such value.
    pub(crate) fn mismatch(operation: &str, what: impl std::fmt::Display) -> Self {
        Self::Mismatch(format!(
            "{operation}: {what}: the layer and the native module of the package do not match"
        ))
    }

    /// An integer of a result of `operation` beyond ±(2⁵³ − 1).
    pub(crate) fn result_overflow(operation: &'static str) -> Self {
        Self::Overflow {
            operation,
            message: format!(
                "{operation}: an integer of the result lies {SAFE_INTEGERS}, and is not rounded: \
                 pass input whose result lies within them"
            ),
        }
    }
}

impl From<Refusal> for JsValue {
    fn from(refusal: Refusal) -> Self {
        let thrown = match refusal {
            Refusal::Mismatch(message) => Thrown::Error { message },
            Refusal::Type(message) => Thrown::TypeError { message },
            Refusal::Range(message) => Thrown::RangeError { message },
            Refusal::Crate {
                error,
                operation,
                remedy,
            } => thrown(error, operation, remedy.as_deref()),
            Refusal::Overflow { operation, message } => Thrown::SymcrysError {
                kind: "Overflow".into(),
                data: Data::Operation { operation },
                message,
            },
        };
        to_js(&thrown)
    }
}

/// A value of the boundary as plain data of JavaScript, objects, arrays, numbers and strings,
/// through `serde-wasm-bindgen`: the refusals, and the results that are irregular objects (the
/// tagged unions of the cells, the eigensymmetry, the constants of the tolerances); every other
/// result is flat data (`crate::flat`).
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
    Error {
        message: String,
    },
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
/// crate's text, with the operation named as the caller called it, followed by the binding's
/// sentence on a remedy in its own API where there is one. An error whose fields hold an integer
/// beyond ±(2⁵³ − 1) is refused as an overflow of the operation (rule N), whose text quotes the
/// crate's.
fn thrown(error: Error, operation: &'static str, remedy: Option<&str>) -> Thrown {
    let error = error.with_operation(operation);
    let message = |text: String| match remedy {
        Some(remedy) => format!("{text}; {remedy}"),
        None => text,
    };
    match fields(&error) {
        Ok(Some((kind, data))) => Thrown::SymcrysError {
            kind: kind.into(),
            data,
            message: message(error.to_string()),
        },
        Ok(None) => Thrown::SymcrysError {
            kind: variant(&error).into(),
            data: Data::Operation {
                operation: error.operation(),
            },
            message: message(error.to_string()),
        },
        Err(_) => Thrown::SymcrysError {
            kind: "Overflow".into(),
            data: Data::Operation { operation },
            message: message(format!(
                "{operation}: the crate refuses the input as {} (\"{error}\"), and an integer of \
                 that error lies {SAFE_INTEGERS}",
                variant(&error)
            )),
        },
    }
}

/// The binding's sentence on a remedy in its own API (`Refusal::remedied`): what the crate reads
/// the input as, which the binding has asked the crate, and what to pass for it, written as the
/// caller writes it in TypeScript (`crates/MAPPING.md`, rule X).
pub(crate) fn remedy(read: &str, pass: &str) -> String {
    format!("the crate reads it {read}: pass {pass}")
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

/// The parts of a rational result of `operation` (rule N).
pub(crate) fn parts(r: Rational, operation: &'static str) -> Result<Parts, Refusal> {
    Parts::of(r).map_err(|_| Refusal::result_overflow(operation))
}

/// An integer result of `operation` as a `number` (rule N).
pub(crate) fn integer_result(n: i64, operation: &'static str) -> Result<f64, Refusal> {
    exact(n).map_err(|_| Refusal::result_overflow(operation))
}

/// A count or an index of a result of `operation` as a `number` (rule N).
pub(crate) fn count_result(n: usize, operation: &'static str) -> Result<f64, Refusal> {
    i64::try_from(n)
        .map_err(|_| Refusal::result_overflow(operation))
        .and_then(|n| integer_result(n, operation))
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

/// A text that the layer passes as `name` to `operation`, never a caller (the family of a key, the
/// kind of an argument): a mismatch ([`Refusal::mismatch`]) for a value that is no string.
pub(crate) fn layer_text(value: &JsValue, name: &str, operation: &str) -> Result<String, Refusal> {
    value.as_string().ok_or_else(|| {
        Refusal::mismatch(
            operation,
            format!("{name} must be a string, not {}", type_of(value)),
        )
    })
}

/// A boolean the caller passes as the argument or option `name` of `operation`: `None` where it
/// passes none (`undefined`), a `TypeError` for a value that is no boolean.
pub(crate) fn flag(value: &JsValue, name: &str, operation: &str) -> Result<Option<bool>, Refusal> {
    if value.is_undefined() {
        return Ok(None);
    }
    value.as_bool().map(Some).ok_or_else(|| {
        Refusal::Type(format!(
            "{operation}: {name} must be a boolean, not {}",
            type_of(value)
        ))
    })
}

/// The tolerance a caller passes in the options of `operation`: `None` where it passes none
/// (`undefined`), so that the crate takes its default; the crate validates the number.
pub(crate) fn tolerance(value: &JsValue, operation: &str) -> Result<Option<f64>, Refusal> {
    tolerance_named(value, tolerance_name(false), operation)
}

/// How a refusal names a tolerance: as an option, or as the field of a JSON form (`from_json`).
pub(crate) fn tolerance_name(from_json: bool) -> &'static str {
    if from_json {
        "tolerance"
    } else {
        "the tolerance"
    }
}

/// The tolerance `name` ([`tolerance_name`]) that `operation` takes, as [`tolerance`] reads it.
pub(crate) fn tolerance_named(
    value: &JsValue,
    name: &str,
    operation: &str,
) -> Result<Option<f64>, Refusal> {
    if value.is_undefined() {
        return Ok(None);
    }
    number(value, name, operation).map(Some)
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
fn integer_of(x: f64, name: &str, operation: &'static str) -> Result<i64, Refusal> {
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
        return Err(Refusal::Overflow {
            operation,
            message: format!(
                "{operation}: {name} is {}, {SAFE_INTEGERS}: pass an integer within them",
                js_number(x)
            ),
        });
    }
    // Exact: an integer of magnitude at most 2⁵³ − 1.
    #[allow(clippy::cast_possible_truncation)]
    Ok(x as i64)
}

/// The integer `n`, the argument `name` of `operation`, as a value of a field that the crate holds
/// as a `u8` (an n of a description or of a symmetry element): a `RangeError` beyond 0 to 255, in
/// one text for every such field.
pub(crate) fn byte_of(n: i64, name: &str, operation: &str) -> Result<u8, Refusal> {
    u8::try_from(n).map_err(|_| {
        Refusal::Range(format!(
            "{operation}: {name} must be an integer from 0 to 255, not {n}"
        ))
    })
}

/// A count or an index the caller passes as the argument `name` of `operation`: an integer as
/// [`integer`] reads it, and a `RangeError` where it is negative or beyond the counts of the
/// crate (`usize`).
pub(crate) fn index_of(x: f64, name: &str, operation: &'static str) -> Result<usize, Refusal> {
    count_given(integer_of(x, name, operation)?, name, operation)
}

/// A count or an index, the integer `n` that a caller passes as `name` to `operation`, checked as
/// an integer (by [`index_of`], or by the layer in an input of flat data): a `RangeError` where it
/// is negative, in the text of the layer for a negative count or index of a JSON form
/// (`jsonInteger` of `ts/arguments.ts`), which states no least value, as a number counted from 1
/// (a setting) is a count of the crate as well; or beyond the counts of the crate (`usize`, below
/// 2³² in WebAssembly), which no list in the memory of the module reaches, so that the text names
/// no bound of the platform.
pub(crate) fn count_given(n: i64, name: &str, operation: &'static str) -> Result<usize, Refusal> {
    if n < 0 {
        return Err(Refusal::Range(format!(
            "{operation}: {name} is {n}, below every count and index"
        )));
    }
    usize::try_from(n).map_err(|_| {
        Refusal::Range(format!(
            "{operation}: {name} is {n}, more than the entries of any list in the memory of the module"
        ))
    })
}

/// The reason that `serde-wasm-bindgen` gives for a value it does not read, without the name of
/// the class of its error.
pub(crate) fn serde_reason(error: &serde_wasm_bindgen::Error) -> String {
    let text = error.to_string();
    text.strip_prefix("Error: ").unwrap_or(&text).to_owned()
}

#[wasm_bindgen]
extern "C" {
    /// `Object.getPrototypeOf(value)`, which throws for a proxy whose trap throws.
    #[wasm_bindgen(js_namespace = Object, js_name = getPrototypeOf, catch)]
    fn prototype_of(value: &JsValue) -> Result<JsValue, JsValue>;
    /// `Reflect.get(target, key)`, which throws for a target that is no object or a getter that
    /// throws.
    #[wasm_bindgen(js_namespace = Reflect, js_name = get, catch)]
    fn property(target: &JsValue, key: &JsValue) -> Result<JsValue, JsValue>;
}

/// The name of the class of an object, the name of the constructor of its prototype, where it has
/// one other than `Object`.
fn class_name(value: &JsValue) -> Option<String> {
    let prototype = prototype_of(value).ok()?;
    let constructor = property(&prototype, &JsValue::from_str("constructor")).ok()?;
    let name = property(&constructor, &JsValue::from_str("name"))
        .ok()?
        .as_string()?;
    (!name.is_empty() && name != "Object").then_some(name)
}

/// A value of a caller as a refusal names it, as the layer in TypeScript does (`describe` of
/// `ts/values.ts`): its `typeof`, `null`, an array, an instance of its class, or an object.
pub(crate) fn type_of(value: &JsValue) -> String {
    if value.is_null() {
        return "null".to_owned();
    }
    if value.is_array() {
        return "an array".to_owned();
    }
    if value.is_object() {
        return class_name(value).map_or_else(
            || "an object".to_owned(),
            |name| format!("an instance of {name}"),
        );
    }
    value
        .js_typeof()
        .as_string()
        .unwrap_or_else(|| "a value of no type of JavaScript".to_owned())
}

/// -1, 0 or 1 as `a` is below, equal to or above `b`, the order of `Array.prototype.sort`.
pub(crate) fn order<T: Ord>(a: &T, b: &T) -> i32 {
    match a.cmp(b) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// The operation that [`checked_integer`] names, which the function of the layer that calls it,
/// within its own name, replaces by that name (`within` of the layer).
const CHECKER: &str = "Input.integer";

/// An integer that the layer checks as the integers of a caller are checked (rule N): an integer
/// of a JSON form, and an entry of an array of integers that is no integer within ±(2⁵³ − 1),
/// which the writer of the input (`Input` of `ts/flat.ts`) passes here to be refused, so that
/// every integer of a caller is refused by [`integer`]. The errors name [`CHECKER`], which the
/// layer renames.
///
/// # Errors
///
/// A `TypeError` for a value that is no integer; an overflow beyond ±(2⁵³ − 1).
#[wasm_bindgen]
pub fn checked_integer(
    #[wasm_bindgen(unchecked_param_type = "unknown")] value: &JsValue,
    name: &str,
) -> Result<f64, JsValue> {
    let n = integer(value, name, CHECKER)?;
    Ok(integer_result(n, CHECKER)?)
}

/// An integer of a JSON form that the layer reads as a field that the crate holds as a `u8` (the
/// n of a symmetry element, the orders of `DirectionElements`), as [`checked_integer`] and then
/// [`byte_of`] read it: one function for every such field, whose errors name [`CHECKER`], which the
/// layer renames.
///
/// # Errors
///
/// A `TypeError` for a value that is no integer; an overflow beyond ±(2⁵³ − 1); a `RangeError`
/// beyond 0 to 255.
#[wasm_bindgen]
pub fn checked_byte(
    #[wasm_bindgen(unchecked_param_type = "unknown")] value: &JsValue,
    name: &str,
) -> Result<f64, JsValue> {
    let n = integer(value, name, CHECKER)?;
    Ok(f64::from(byte_of(n, name, CHECKER)?))
}

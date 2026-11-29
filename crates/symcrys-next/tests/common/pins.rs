//! The pins and fixtures of symcrys under `tests/pins/`, in the version `tests/pins/SOURCE.md`
//! records.

use serde_json::Value;

/// A file of pins: its note, the revision it was captured from, and the pins.
pub struct PinFile {
    /// How the pins were captured and what they are.
    pub note: String,
    /// The revision of symcrys they were captured from.
    pub revision: String,
    /// The pins, in the order of the file.
    pub pins: Vec<Value>,
}

/// The JSON of a file under `tests/pins/`.
pub fn json(name: &str) -> Value {
    let text = super::read(&format!("tests/pins/{name}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("tests/pins/{name}: {e}"))
}

/// A file of pins (`*.pins.json`) under `tests/pins/`.
pub fn pin_file(name: &str) -> PinFile {
    let value = json(name);
    let text = |key: &str| {
        value[key]
            .as_str()
            .unwrap_or_else(|| panic!("{name}: no {key}"))
            .to_string()
    };
    PinFile {
        note: text("note"),
        revision: text("revision"),
        pins: value["pins"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: no pins"))
            .clone(),
    }
}

/// The answer a pin of `api.pins.json` records.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The value returned (numbers rounded to 12 decimals, `undefined` as `null`).
    Value(Value),
    /// The error thrown: its class (`RangeError`) and message.
    Error {
        /// The class of the error.
        class: String,
        /// The message of the error.
        message: String,
    },
}

/// A call of the API of symcrys with its answer.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiPin {
    /// The entry point: `symcrys`, `symcrys/magnetic` or `symcrys/plane`.
    pub entry: String,
    /// The name of the export.
    pub name: String,
    /// The arguments; `None` for a constant.
    pub args: Option<Vec<Value>>,
    /// The answer.
    pub outcome: Outcome,
}

/// Every pin of `api.pins.json`, in the order of the file.
pub fn api_pins() -> Vec<ApiPin> {
    pin_file("api.pins.json")
        .pins
        .into_iter()
        .enumerate()
        .map(|(i, pin)| {
            let text = |key: &str| {
                pin[key]
                    .as_str()
                    .unwrap_or_else(|| panic!("api pin {i}: no {key}"))
                    .to_string()
            };
            let outcome = match (pin.get("value"), pin.get("error")) {
                (Some(value), None) => Outcome::Value(value.clone()),
                (None, Some(_)) => Outcome::Error {
                    class: text("error"),
                    message: text("message"),
                },
                _ => panic!("api pin {i}: neither a value nor an error, or both"),
            };
            ApiPin {
                entry: text("entry"),
                name: text("name"),
                args: pin
                    .get("args")
                    .map(|a| a.as_array().expect("args are an array").clone()),
                outcome,
            }
        })
        .collect()
}

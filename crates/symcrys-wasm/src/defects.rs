//! The text forms of [`GroupDefect`], [`ToleranceDefect`] and [`ConventionalDefect`], the functions
//! `format` of their namespaces in TypeScript (rules D and T): the defect, an object told apart by
//! `kind`, is read into the crate's and written by its `Display`.

use serde::Deserialize;
use serde::de::DeserializeOwned;
use symcrys::{ConventionalDefect, GroupDefect, ToleranceDefect};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, index_of, serde_reason};

/// A defect of the caller as the type `T` of the boundary reads it: a `TypeError` where it is no
/// object of a variant of `kind` with its fields.
fn read<T: DeserializeOwned>(
    defect: JsValue,
    family: &str,
    operation: &'static str,
) -> Result<T, Refusal> {
    serde_wasm_bindgen::from_value(defect).map_err(|e| {
        Refusal::Type(format!(
            "{operation}: the defect is no {family}, an object of a variant named by `kind` with \
             its fields: {}",
            serde_reason(&e)
        ))
    })
}

/// [`GroupDefect`] as the caller passes it.
#[derive(Deserialize)]
#[serde(tag = "kind")]
enum GroupDefectInput {
    MissingIdentity,
    Duplicate { first: f64, second: f64 },
    ProductMissing { left: f64, right: f64 },
}

/// `GroupDefect.format(defect)`: the crate's text of the defect.
///
/// # Errors
///
/// A `TypeError` for a value that is no `GroupDefect`; the refusals of the boundary for its
/// indices.
#[wasm_bindgen]
pub fn group_defect_format(
    #[wasm_bindgen(unchecked_param_type = "unknown")] defect: JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "GroupDefect.format";
    let defect = match read(defect, "GroupDefect", OPERATION)? {
        GroupDefectInput::MissingIdentity => GroupDefect::MissingIdentity,
        GroupDefectInput::Duplicate { first, second } => GroupDefect::Duplicate {
            first: index_of(first, "first", OPERATION)?,
            second: index_of(second, "second", OPERATION)?,
        },
        GroupDefectInput::ProductMissing { left, right } => GroupDefect::ProductMissing {
            left: index_of(left, "left", OPERATION)?,
            right: index_of(right, "right", OPERATION)?,
        },
    };
    Ok(defect.to_string())
}

/// [`ToleranceDefect`] as the caller passes it.
#[derive(Deserialize)]
#[serde(tag = "kind")]
enum ToleranceDefectInput {
    NearCopies { first: f64, second: f64 },
    Unsettled,
    Residual { orthogonality: f64, closure: f64 },
    FarFrom { index: f64, deviation: f64 },
}

/// `ToleranceDefect.format(defect)`: the crate's text of the defect.
///
/// # Errors
///
/// A `TypeError` for a value that is no `ToleranceDefect`; the refusals of the boundary for its
/// indices.
#[wasm_bindgen]
pub fn tolerance_defect_format(
    #[wasm_bindgen(unchecked_param_type = "unknown")] defect: JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "ToleranceDefect.format";
    let defect = match read(defect, "ToleranceDefect", OPERATION)? {
        ToleranceDefectInput::NearCopies { first, second } => ToleranceDefect::NearCopies {
            first: index_of(first, "first", OPERATION)?,
            second: index_of(second, "second", OPERATION)?,
        },
        ToleranceDefectInput::Unsettled => ToleranceDefect::Unsettled,
        ToleranceDefectInput::Residual {
            orthogonality,
            closure,
        } => ToleranceDefect::Residual {
            orthogonality,
            closure,
        },
        ToleranceDefectInput::FarFrom { index, deviation } => ToleranceDefect::FarFrom {
            index: index_of(index, "index", OPERATION)?,
            deviation,
        },
    };
    Ok(defect.to_string())
}

/// [`ConventionalDefect`] as the caller passes it.
#[derive(Deserialize)]
#[serde(tag = "kind")]
enum ConventionalDefectInput {
    Translation { index: f64 },
    LinearParts,
}

/// `ConventionalDefect.format(defect)`: the crate's text of the defect.
///
/// # Errors
///
/// A `TypeError` for a value that is no `ConventionalDefect`; the refusals of the boundary for
/// its index.
#[wasm_bindgen]
pub fn conventional_defect_format(
    #[wasm_bindgen(unchecked_param_type = "unknown")] defect: JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "ConventionalDefect.format";
    let defect = match read(defect, "ConventionalDefect", OPERATION)? {
        ConventionalDefectInput::Translation { index } => ConventionalDefect::Translation {
            index: index_of(index, "index", OPERATION)?,
        },
        ConventionalDefectInput::LinearParts => ConventionalDefect::LinearParts,
    };
    Ok(defect.to_string())
}

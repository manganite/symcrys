//! The text forms of [`GroupDefect`], [`ToleranceDefect`] and [`ConventionalDefect`], the functions
//! `format` of their namespaces in TypeScript (rules D and T): the defect, an object told apart by
//! `kind`, is read into the crate's and written by its `Display`.

use symcrys::{ConventionalDefect, GroupDefect, ToleranceDefect};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, index_of};
use crate::objects::Object;

/// The defect of the caller, an object of a variant named by `kind` with its fields, read by
/// `read`: a `TypeError` where it is none.
fn defect<T>(
    value: &JsValue,
    family: &str,
    operation: &'static str,
    read: impl FnOnce(&Object) -> Result<T, String>,
) -> Result<T, Refusal> {
    Object::read(value).and_then(|o| read(&o)).map_err(|reason| {
        Refusal::Type(format!(
            "{operation}: the defect is no {family}, an object of a variant named by `kind` with \
             its fields: {reason}"
        ))
    })
}

/// An index of a defect, the field `name` of `o`.
fn index(o: &Object, name: &str) -> Result<f64, String> {
    o.number(name)
}

/// `GroupDefect.format(defect)`: the crate's text of the defect.
///
/// # Errors
///
/// A `TypeError` for a value that is no `GroupDefect`; the refusals of the boundary for its
/// indices.
#[wasm_bindgen]
pub fn group_defect_format(
    #[wasm_bindgen(unchecked_param_type = "unknown")] value: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "GroupDefect.format";
    let variants = ["IdentityMissing", "Duplicate", "ProductMissing"];
    let (kind, a, b) = defect(value, "GroupDefect", OPERATION, |o| {
        Ok(match o.kind(&variants)? {
            "IdentityMissing" => (0, 0.0, 0.0),
            "Duplicate" => (1, index(o, "first")?, index(o, "second")?),
            _ => (2, index(o, "left")?, index(o, "right")?),
        })
    })?;
    let defect = match kind {
        0 => GroupDefect::IdentityMissing,
        1 => GroupDefect::Duplicate {
            first: index_of(a, "first", OPERATION)?,
            second: index_of(b, "second", OPERATION)?,
        },
        _ => GroupDefect::ProductMissing {
            left: index_of(a, "left", OPERATION)?,
            right: index_of(b, "right", OPERATION)?,
        },
    };
    Ok(defect.to_string())
}

/// `ToleranceDefect.format(defect)`: the crate's text of the defect.
///
/// # Errors
///
/// A `TypeError` for a value that is no `ToleranceDefect`; the refusals of the boundary for its
/// indices.
#[wasm_bindgen]
pub fn tolerance_defect_format(
    #[wasm_bindgen(unchecked_param_type = "unknown")] value: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "ToleranceDefect.format";
    let variants = ["NearCopies", "Unsettled", "Residual", "FarFrom"];
    let (kind, a, b) = defect(value, "ToleranceDefect", OPERATION, |o| {
        Ok(match o.kind(&variants)? {
            "NearCopies" => (0, index(o, "first")?, index(o, "second")?),
            "Unsettled" => (1, 0.0, 0.0),
            "Residual" => (2, o.number("orthogonality")?, o.number("closure")?),
            _ => (3, index(o, "index")?, o.number("deviation")?),
        })
    })?;
    let defect = match kind {
        0 => ToleranceDefect::NearCopies {
            first: index_of(a, "first", OPERATION)?,
            second: index_of(b, "second", OPERATION)?,
        },
        1 => ToleranceDefect::Unsettled,
        2 => ToleranceDefect::Residual {
            orthogonality: a,
            closure: b,
        },
        _ => ToleranceDefect::FarFrom {
            index: index_of(a, "index", OPERATION)?,
            deviation: b,
        },
    };
    Ok(defect.to_string())
}

/// `ConventionalDefect.format(defect)`: the crate's text of the defect.
///
/// # Errors
///
/// A `TypeError` for a value that is no `ConventionalDefect`; the refusals of the boundary for
/// its index.
#[wasm_bindgen]
pub fn conventional_defect_format(
    #[wasm_bindgen(unchecked_param_type = "unknown")] value: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "ConventionalDefect.format";
    let variants = ["Translation", "LinearParts"];
    let translation = defect(value, "ConventionalDefect", OPERATION, |o| {
        Ok(match o.kind(&variants)? {
            "Translation" => Some(index(o, "index")?),
            _ => None,
        })
    })?;
    let defect = match translation {
        Some(i) => ConventionalDefect::Translation {
            index: index_of(i, "index", OPERATION)?,
        },
        None => ConventionalDefect::LinearParts,
    };
    Ok(defect.to_string())
}

//! The text forms of [`GroupDefect`], [`ToleranceDefect`] and [`ConventionalDefect`], the functions
//! `format` of their namespaces in TypeScript (rules D and T): the defect, an object told apart by
//! `kind`, is read into the crate's and written by its `Display`.

use symcrys::{ConventionalDefect, GroupDefect, ToleranceDefect};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, index_of};
use crate::objects::Object;

/// The defect that the caller passes to `operation`, an object of a variant named by `kind` with
/// its fields.
fn defect(value: &JsValue, operation: &'static str) -> Result<Object, Refusal> {
    Object::read(value, "the defect", operation)
}

/// An index of a defect, the field `name` of `o`.
fn index(o: &Object, name: &str, operation: &'static str) -> Result<usize, Refusal> {
    index_of(o.number(name)?, &o.name_of(name), operation)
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
    let o = defect(value, OPERATION)?;
    let index = |name| index(&o, name, OPERATION);
    let defect = match o.kind(&["IdentityMissing", "Duplicate", "ProductMissing"])? {
        "IdentityMissing" => GroupDefect::IdentityMissing,
        "Duplicate" => GroupDefect::Duplicate {
            first: index("first")?,
            second: index("second")?,
        },
        _ => GroupDefect::ProductMissing {
            left: index("left")?,
            right: index("right")?,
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
    let o = defect(value, OPERATION)?;
    let index = |name| index(&o, name, OPERATION);
    let defect = match o.kind(&["NearCopies", "Unsettled", "Residual", "FarFrom"])? {
        "NearCopies" => ToleranceDefect::NearCopies {
            first: index("first")?,
            second: index("second")?,
        },
        "Unsettled" => ToleranceDefect::Unsettled,
        "Residual" => ToleranceDefect::Residual {
            orthogonality: o.number("orthogonality")?,
            closure: o.number("closure")?,
        },
        _ => ToleranceDefect::FarFrom {
            index: index("index")?,
            deviation: o.number("deviation")?,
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
    let o = defect(value, OPERATION)?;
    let defect = match o.kind(&["Translation", "LinearParts"])? {
        "Translation" => ConventionalDefect::Translation {
            index: index(&o, "index", OPERATION)?,
        },
        _ => ConventionalDefect::LinearParts,
    };
    Ok(defect.to_string())
}

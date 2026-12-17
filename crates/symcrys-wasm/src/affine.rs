//! The descriptions of the operations of the groups with translations for the classes of the
//! layer in TypeScript (`crates/MAPPING.md`, "Descriptions of operations"): the description of an
//! affine operation (`SymOp::describe`) and of the operations of a setting of a group with
//! translations, as the plain data of their fields. A description that an instance passes back
//! (`lineDirection()`) is read as the crate's struct again; every answer is the crate's.

use serde::{Deserialize, Serialize};
use symcrys::{AffineOperationDescription, AffineOperationKind, NonMagnetic, Rational, Vector};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::analyses::{DescriptionParts, GivenDescription, dimension_of};
use crate::arrays::{Item, by_dimension, integers_result, rationals, rationals_result, vector};
use crate::boundary::{Refusal, serde_reason, type_of};
use crate::conversion::Parts;
use crate::flat::{Flat, encode_fields};
use crate::indices::{CoordinatesParts, GivenCoordinates};
use crate::names::{Member, member, named};
use crate::operations::Given;
use crate::settings::{by_affine_setting, setting_of};

named!(AffineOperationKind {
    Identity,
    Translation,
    Rotation,
    ScrewRotation,
    Inversion,
    Rotoinversion,
    Reflection,
    GlideReflection
});

#[wasm_bindgen(typescript_custom_section)]
const AFFINE_PARTS: &str = r"
/** The fields of a description of an affine operation, its linear part as the parts of a
 * description of a point operation. */
export interface AffineDescriptionParts {
  kind: string;
  linear: DescriptionParts;
  translation?: RationalParts[];
  location?: CoordinatesParts;
  intrinsicTranslation?: RationalParts[];
  inversionPoint?: RationalParts[];
}
";

/// [`AffineOperationDescription`] at the boundary (`AffineDescriptionParts`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AffineDescriptionParts {
    kind: Member<AffineOperationKind>,
    linear: DescriptionParts,
    #[serde(skip_serializing_if = "Option::is_none")]
    translation: Option<Vec<Parts>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<CoordinatesParts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    intrinsic_translation: Option<Vec<Parts>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inversion_point: Option<Vec<Parts>>,
}

encode_fields!(AffineDescriptionParts {
    kind,
    linear,
    translation,
    location,
    intrinsic_translation,
    inversion_point
});

impl AffineDescriptionParts {
    /// The parts of `d`, a result of `operation`.
    pub(crate) fn of<const N: usize>(
        d: &AffineOperationDescription<N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        let vector = |v: Option<Vector<Rational, N>>| {
            v.map(|v| rationals_result(*v.components(), operation))
                .transpose()
        };
        Ok(Self {
            kind: Member(d.kind),
            linear: DescriptionParts::of(&d.linear, operation)?,
            translation: vector(d.translation)?,
            location: d
                .location
                .map(|l| CoordinatesParts::of(&l, operation))
                .transpose()?,
            intrinsic_translation: vector(d.intrinsic_translation)?,
            inversion_point: vector(d.inversion_point)?,
        })
    }
}

/// `describeOperations()` of a setting of a group with translations: the descriptions of its
/// operations, in their order.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_describe_affine_operations(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_affine_setting!(family, "describeOperations", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let list: &[AffineOperationDescription<N>] = setting.describe_operations();
        let parts = list
            .iter()
            .map(|d| AffineDescriptionParts::of(d, OPERATION))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Flat::of(&parts))
    })
}

/// `describe()` of an affine operation without time reversal.
fn described<const N: usize>(given: Given, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    let op = given.typed::<N, NonMagnetic, Vector<Rational, N>>("the operation", operation)?;
    let d = op.describe().map_err(Refusal::of(operation))?;
    Ok(Flat::of(&AffineDescriptionParts::of(&d, operation)?))
}

/// `describe()` of `SymOp`: the description of an affine operation without time reversal, as ITA
/// describes it, without a setting.
///
/// # Errors
///
/// A `TypeError` for a point operation or one with time reversal; the crate's refusals.
#[wasm_bindgen]
pub fn sym_op_describe(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.describe";
    let given = Given::read(op, "the operation", OPERATION)?;
    if given.kind() != (false, true) {
        return Err(Refusal::Type(format!(
            "{OPERATION}: is asked of an affine operation without time reversal"
        ))
        .into());
    }
    Ok(by_dimension!(
        given.dimension(),
        "the linear part",
        OPERATION,
        described(given, OPERATION)
    )?)
}

/// The fields of a description of an affine operation that an instance passes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fields {
    kind: Item,
    linear: Item,
    #[serde(default)]
    translation: Option<Item>,
    #[serde(default)]
    location: Option<Item>,
    #[serde(default)]
    intrinsic_translation: Option<Item>,
    #[serde(default)]
    inversion_point: Option<Item>,
}

/// The fields of a location that an instance passes.
#[derive(Deserialize)]
struct LocationFields {
    linear: Item,
    constant: Item,
}

/// The vector `item` of `operation`, named `name`, where it is present.
fn present<const N: usize>(
    item: Option<&Item>,
    name: &str,
    operation: &'static str,
) -> Result<Option<Vector<Rational, N>>, Refusal> {
    item.filter(|i| !i.0.is_undefined())
        .map(|i| vector(rationals(&i.0, name, operation)?, name, operation))
        .transpose()
}

/// `lineDirection()`: the description of the crate of the fields, in the dimension `N`.
fn line_direction<const N: usize>(
    fields: &Fields,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let location = match fields.location.as_ref().filter(|l| !l.0.is_undefined()) {
        None => None,
        Some(l) => {
            let parts: LocationFields =
                serde_wasm_bindgen::from_value(l.0.clone()).map_err(|e| {
                    Refusal::Type(format!(
                        "{operation}: the location is no object of its fields: {}",
                        serde_reason(&e)
                    ))
                })?;
            Some(
                GivenCoordinates::read(
                    &parts.linear.0,
                    &parts.constant.0,
                    [
                        "the linear part of the location",
                        "the constant terms of the location",
                    ],
                    operation,
                )?
                .coordinates::<N>(operation)?,
            )
        }
    };
    let d = AffineOperationDescription {
        kind: member(&fields.kind.0, "the kind", operation)?,
        linear: GivenDescription::read(&fields.linear.0, "the linear part", operation)?
            .typed::<N>(operation)?,
        translation: present(fields.translation.as_ref(), "the translation", operation)?,
        location,
        intrinsic_translation: present(
            fields.intrinsic_translation.as_ref(),
            "the intrinsic translation",
            operation,
        )?,
        inversion_point: present(
            fields.inversion_point.as_ref(),
            "the inversion point",
            operation,
        )?,
    };
    let direction = d
        .line_direction()
        .map(|u| integers_result(u.0, operation))
        .transpose()?;
    Ok(Flat::of(&direction))
}

/// `lineDirection()` of `AffineOperationDescription`: the indices of the direction of the line of
/// a reflection or glide reflection of the plane; none otherwise.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn affine_operation_description_line_direction(
    #[wasm_bindgen(unchecked_param_type = "unknown")] description: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "AffineOperationDescription.lineDirection";
    if !description.is_object() || description.is_array() {
        return Err(Refusal::Type(format!(
            "{OPERATION}: the description must be an object of its fields, not {}",
            type_of(description)
        ))
        .into());
    }
    let fields: Fields = serde_wasm_bindgen::from_value(description.clone()).map_err(|e| {
        Refusal::Type(format!(
            "{OPERATION}: the description is no object of its fields: {}",
            serde_reason(&e)
        ))
    })?;
    let n = dimension_of(n, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        line_direction(&fields, OPERATION)
    )?)
}

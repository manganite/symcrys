//! The descriptions of the operations of the groups with translations for the classes of the
//! layer in TypeScript (`crates/MAPPING.md`, "Descriptions of operations"): the description of an
//! affine operation (`SymOp::describe`) and of the operations of a setting of a group with
//! translations, as flat data (`crate::flat`). A description that an instance passes back
//! (`lineDirection()`, `symbol()`) is read as the crate's struct again; every answer is the crate's.

use symcrys::{
    AffineOperationDescription, AffineOperationKind, Coordinates, NonMagnetic, Rational, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::analyses::{DescriptionParts, GivenDescription};
use crate::arrays::{
    by_dimension, dimension_given, integers_result, only_of, rationals_result, vector,
};
use crate::boundary::Refusal;
use crate::conversion::Parts;
use crate::flat::{Flat, Input, encode_fields};
use crate::indices::GivenCoordinates;
use crate::names::{Member, Named, format_function, member, member_named, named, parse_function};
use crate::operations::Given;
use crate::settings::{by_setting, setting_of};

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
format_function!(
    affine_operation_kind_format,
    AffineOperationKind,
    "AffineOperationKind.format"
);
parse_function!(
    affine_operation_kind_parse,
    AffineOperationKind,
    "AffineOperationKind.parse"
);

/// `AffineOperationDescription.fromJSON(json)`: the kind of the operation, read by its name as
/// every member (`crate::names`).
///
/// # Errors
///
/// A `TypeError` for a value that is no string or names no member.
#[wasm_bindgen]
pub fn affine_operation_kind_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] kind: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "AffineOperationDescription.fromJSON";
    Ok(member::<AffineOperationKind>(kind, "kind", OPERATION)?
        .name()
        .to_owned())
}

/// [`AffineOperationDescription`] as the fields of a flat result, in their order.
pub(crate) struct AffineDescriptionParts<const N: usize> {
    kind: Member<AffineOperationKind>,
    linear: DescriptionParts,
    translation: Option<Vec<Parts>>,
    location: Option<Coordinates<N>>,
    intrinsic_translation: Option<Vec<Parts>>,
    inversion_point: Option<Vec<Parts>>,
}

encode_fields!(AffineDescriptionParts<const N> {
    kind,
    linear,
    translation,
    location,
    intrinsic_translation,
    inversion_point
});

impl<const N: usize> AffineDescriptionParts<N> {
    /// The parts of `d`, a result of `operation`.
    pub(crate) fn of(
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
            location: d.location,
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
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_describe_affine_operations(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "describeOperations", affine, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let list: &[AffineOperationDescription<N>] = setting.describe_operations();
        let parts = list
            .iter()
            .map(|d| AffineDescriptionParts::of(d, OPERATION))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Flat::of(&parts, OPERATION)?)
    })
}

/// `describe()` of an affine operation without time reversal.
fn described<const N: usize>(given: Given, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    let op = given.typed::<N, NonMagnetic, Vector<Rational, N>>("the operation", operation)?;
    let d = op.describe().map_err(Refusal::of(operation))?;
    Flat::of(&AffineDescriptionParts::of(&d, operation)?, operation)
}

/// `describe()` of `SymOp`: the description of an affine operation without time reversal, as ITA
/// describes it, without a setting.
///
/// # Errors
///
/// A `TypeError` for a point operation or one with time reversal, which says which it is; the
/// crate's refusals.
#[wasm_bindgen]
pub fn sym_op_describe(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] op: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.describe";
    let given = Given::read(op, OPERATION)?;
    let (time_reversal, translation) = given.kind();
    if !translation || time_reversal {
        let which = if translation {
            "has a time reversal"
        } else {
            "is a point operation"
        };
        return Err(Refusal::Type(format!(
            "{OPERATION}: is asked of an affine operation without time reversal; this one {which}"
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

/// A description of an affine operation that an instance passes, as the layer wrote it
/// (`fieldsInput` of `ts/descriptions.ts`): its kind as the name of its member, the
/// description of its linear part, its translation part, the location of its element, its
/// intrinsic translation and its inversion point, each but the kind and the linear part an option.
struct Fields {
    kind: AffineOperationKind,
    linear: GivenDescription,
    translation: Option<Vec<Rational>>,
    location: Option<GivenCoordinates>,
    intrinsic_translation: Option<Vec<Rational>>,
    inversion_point: Option<Vec<Rational>>,
}

impl Fields {
    /// The fields of the input `data` of `operation`.
    fn read(data: &[f64], operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, |r| {
            Ok(Self {
                kind: member_named(&r.text(), "kind", operation)?,
                linear: GivenDescription::read_from(r)?,
                translation: r.option(Input::rationals)?,
                location: r.option(GivenCoordinates::read_from)?,
                intrinsic_translation: r.option(Input::rationals)?,
                inversion_point: r.option(Input::rationals)?,
            })
        })
    }
}

/// The vector `given` of `operation`, named `name`, where it is present.
fn present<const N: usize>(
    given: Option<Vec<Rational>>,
    name: &str,
    operation: &'static str,
) -> Result<Option<Vector<Rational, N>>, Refusal> {
    given.map(|v| vector(v, name, operation)).transpose()
}

impl Fields {
    /// The description of the crate of the fields, in the dimension `N`.
    fn description<const N: usize>(
        self,
        operation: &'static str,
    ) -> Result<AffineOperationDescription<N>, Refusal> {
        Ok(AffineOperationDescription {
            kind: self.kind,
            linear: self.linear.typed::<N>(operation)?,
            translation: present(self.translation, "the translation", operation)?,
            location: self
                .location
                .map(|l| l.coordinates::<N>(operation))
                .transpose()?,
            intrinsic_translation: present(
                self.intrinsic_translation,
                "the intrinsic translation",
                operation,
            )?,
            inversion_point: present(self.inversion_point, "the inversion point", operation)?,
        })
    }
}

/// `lineDirection()` in the dimension `N`.
fn line_direction<const N: usize>(
    fields: Fields,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let direction = fields
        .description::<N>(operation)?
        .line_direction()
        .map(|u| integers_result(u.0, operation))
        .transpose()?;
    Flat::of(&direction, operation)
}

/// `lineDirection()` of `AffineOperationDescription`: the indices of the direction of the line of
/// a reflection or glide reflection of the plane; none otherwise.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn affine_operation_description_line_direction(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] description: &[f64],
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "AffineOperationDescription.lineDirection";
    let fields = Fields::read(description, OPERATION)?;
    let n = dimension_given(n, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        line_direction(fields, OPERATION)
    )?)
}

/// `symbol()` of `AffineOperationDescription`: the crate's symbol of an operation of the plane or
/// the line.
///
/// # Errors
///
/// A `RangeError` for an operation of space (decision 17); the refusals of the boundary for the
/// fields of an instance that is none.
#[wasm_bindgen]
pub fn affine_operation_description_symbol(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] description: &[f64],
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "AffineOperationDescription.symbol";
    let fields = Fields::read(description, OPERATION)?;
    Ok(match dimension_given(n, OPERATION)? {
        1 => fields.description::<1>(OPERATION)?.symbol(),
        2 => fields.description::<2>(OPERATION)?.symbol(),
        n => return Err(only_of("operations of dimension 1 and 2", n, OPERATION).into()),
    })
}

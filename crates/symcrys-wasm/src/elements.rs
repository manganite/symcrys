//! The symmetry elements and the asymmetric units of the settings for the classes of the layer in
//! TypeScript (`crates/MAPPING.md`, "Symmetry elements and asymmetric units"): the elements of a
//! setting and those that meet a box, and the asymmetric unit of a group with translations, as flat
//! data (`crate::flat`). An element that an instance passes back (`dimension()`) is read as
//! the crate's struct again; every answer is the crate's.

use symcrys::{
    AsymmetricUnit, AsymmetricUnitCondition, Coordinates, Facet, Inequality, Rational,
    SymmetryElement, SymmetryElementKind, Uvw, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    array, by_dimension, dimension_given, dimensions_reading, integers_result, rationals,
    rationals_result, vector,
};
use crate::boundary::{Refusal, count_result, remedy_of_argument, text};
use crate::conversion::Parts;
use crate::flat::{Encode, Flat, Input, encode_fields};
use crate::indices::GivenCoordinates;
use crate::names::{
    Member, Named, compare_function, format_function, member, member_named, named, parse_function,
};
use crate::settings::{by_setting, setting_of};

named!(SymmetryElementKind {
    Mirror,
    Glide,
    Rotation,
    Screw,
    Rotoinversion,
    Centre
});
compare_function!(
    symmetry_element_kind_compare,
    SymmetryElementKind,
    "SymmetryElementKind.compare"
);
format_function!(
    symmetry_element_kind_format,
    SymmetryElementKind,
    "SymmetryElementKind.format"
);
parse_function!(
    symmetry_element_kind_parse,
    SymmetryElementKind,
    "SymmetryElementKind.parse"
);

/// `SymmetryElement.fromJSON(json)`: the kind of the element, read by its name as every member
/// (`crate::names`).
///
/// # Errors
///
/// A `TypeError` for a value that is no string or names no member.
#[wasm_bindgen]
pub fn symmetry_element_kind_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] kind: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "SymmetryElement.fromJSON";
    Ok(member::<SymmetryElementKind>(kind, "kind", OPERATION)?
        .name()
        .to_owned())
}

/// [`SymmetryElement`] as the fields of a flat result, in their order.
struct ElementParts<const N: usize> {
    kind: Member<SymmetryElementKind>,
    n: f64,
    location: Coordinates<N>,
    axis: Option<Vec<f64>>,
    intrinsic_translation: Option<Vec<Parts>>,
    inversion_point: Option<Vec<Parts>>,
    has_time_reversal: bool,
}

encode_fields!(ElementParts<const N> {
    kind,
    n,
    location,
    axis,
    intrinsic_translation,
    inversion_point,
    has_time_reversal
});

/// The parts of the elements of a list, a result of `operation`.
fn elements<const N: usize>(
    list: &[SymmetryElement<N>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let vector = |v: Option<Vector<Rational, N>>| {
        v.map(|v| rationals_result(*v.components(), operation))
            .transpose()
    };
    let parts = list
        .iter()
        .map(|e| {
            Ok(ElementParts {
                kind: Member(e.kind),
                n: f64::from(e.n),
                location: e.location,
                axis: e
                    .axis
                    .map(|a| integers_result(a.0, operation))
                    .transpose()?,
                intrinsic_translation: vector(e.intrinsic_translation)?,
                inversion_point: vector(e.inversion_point)?,
                has_time_reversal: e.has_time_reversal,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Flat::of(&parts, operation)
}

/// `symmetryElements()` of `Setting`: the symmetry elements of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_symmetry_elements(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "symmetryElements", every, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let list: &[SymmetryElement<N>] = setting.symmetry_elements();
        Ok(elements(list, OPERATION)?)
    })
}

/// `symmetryElementsIn(lower, upper)` of `Setting`: the translates of the symmetry elements of a
/// group with translations that meet the box of the corners given.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the corners; a `RangeError` for a
/// corner of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_symmetry_elements_in(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] lower: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] upper: &[f64],
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "symmetryElementsIn", affine, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let corner = |value: &[f64], name: &str| {
            vector::<Rational, N>(rationals(value, OPERATION)?, name, OPERATION)
        };
        let lower = corner(lower, "lower")?;
        let upper = corner(upper, "upper")?;
        let list = setting
            .symmetry_elements_in(lower, upper)
            .map_err(Refusal::of(OPERATION))?;
        Ok(elements(&list, OPERATION)?)
    })
}

/// A symmetry element that an instance passes, as the layer wrote it (`elementInput` of
/// `ts/elements.ts`): its kind as the name of its member, n, its location, its axis, its intrinsic
/// translation, its inversion point and its time reversal.
struct ElementFields {
    kind: SymmetryElementKind,
    n: u8,
    location: GivenCoordinates,
    axis: Option<Vec<i64>>,
    intrinsic_translation: Option<Vec<Rational>>,
    inversion_point: Option<Vec<Rational>>,
    has_time_reversal: bool,
}

impl ElementFields {
    /// The fields of the input `data` of `operation`.
    fn read(data: &[f64], operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, |r| {
            Ok(Self {
                kind: member_named(&r.text(), "kind", operation)?,
                n: r.byte(),
                location: GivenCoordinates::read_from(r)?,
                axis: r.option(|r| Ok(r.integers()))?,
                intrinsic_translation: r.option(Input::rationals)?,
                inversion_point: r.option(Input::rationals)?,
                has_time_reversal: r.boolean(),
            })
        })
    }
}

/// `dimension()`: the element of the crate of the fields, in the dimension `N`.
fn element_dimension<const N: usize>(
    fields: ElementFields,
    operation: &'static str,
) -> Result<f64, Refusal> {
    let vector_of = |v: Vec<Rational>, name: &str| vector::<Rational, N>(v, name, operation);
    let element = SymmetryElement {
        kind: fields.kind,
        n: fields.n,
        location: fields.location.coordinates::<N>(operation)?,
        axis: fields
            .axis
            .map(|a| array::<i64, N>(a, "the axis", operation))
            .transpose()?
            .map(Uvw),
        intrinsic_translation: fields
            .intrinsic_translation
            .map(|v| vector_of(v, "the intrinsic translation"))
            .transpose()?,
        inversion_point: fields
            .inversion_point
            .map(|v| vector_of(v, "the inversion point"))
            .transpose()?,
        has_time_reversal: fields.has_time_reversal,
    };
    count_result(element.dimension(), operation)
}

/// `dimension()` of `SymmetryElement`: the dimension of its geometric element.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn symmetry_element_dimension(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] element: &[f64],
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "SymmetryElement.dimension";
    let fields = ElementFields::read(element, OPERATION)?;
    let n = dimension_given(n, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        element_dimension(fields, OPERATION)
    )?)
}

/// An inequality of an asymmetric unit as a result: its coefficients and its bound.
impl<const N: usize> Encode for Inequality<N> {
    fn encode(&self, out: &mut Flat) {
        self.coefficients.encode(out);
        self.bound.encode(out);
    }
}

/// The factors and the bound of an inequality as a caller or an instance passes them, written by
/// `writeInequality` of `ts/elements.ts`.
struct GivenInequality {
    coefficients: Vec<i64>,
    bound: i64,
}

impl GivenInequality {
    /// The inequality of the input `data` of `operation`.
    fn read(data: &[f64], operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, |r| {
            Ok(Self {
                coefficients: r.integers(),
                bound: r.integer(),
            })
        })
    }

    /// The inequality in the dimension `N`.
    fn inequality<const N: usize>(self, operation: &'static str) -> Result<Inequality<N>, Refusal> {
        Ok(Inequality {
            coefficients: array(self.coefficients, "coefficients", operation)?,
            bound: self.bound,
        })
    }
}

/// `new Inequality({ coefficients, bound })` and `Inequality.fromJSON(json)`, the `operation`.
fn inequality_made<const N: usize>(
    given: GivenInequality,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(&given.inequality::<N>(operation)?, operation)
}

/// `new Inequality({ coefficients, bound })`: the inequality a·x ≤ c.
///
/// # Errors
///
/// The refusals of the boundary for the number of the coefficients.
#[wasm_bindgen]
pub fn inequality_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] inequality: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Inequality";
    let given = GivenInequality::read(inequality, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "coefficients",
        OPERATION,
        inequality_made(given, OPERATION)
    )?)
}

/// `Inequality.fromJSON(json)`: the inequality of the fields of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary for the number of the coefficients.
#[wasm_bindgen]
pub fn inequality_from_json(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] inequality: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Inequality.fromJSON";
    let given = GivenInequality::read(inequality, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "coefficients",
        OPERATION,
        inequality_made(given, OPERATION)
    )?)
}

/// `Inequality.parse(text, dimension)` in the dimension `N`.
fn inequality_parsed<const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let inequality: Inequality<N> = text.parse().map_err(Refusal::of(operation))?;
    Flat::of(&inequality, operation)
}

/// `Inequality.parse(text, dimension)`: the inequality the crate reads.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`, with the dimensions in which the
/// crate reads the text where it reads it in others.
#[wasm_bindgen]
pub fn inequality_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Inequality.parse";
    let input = text(input, "the text", OPERATION)?;
    let n = dimension_given(dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        inequality_parsed(&input, OPERATION)
    )
    .map_err(|refusal| {
        refusal.remedied(|| {
            remedy_of_argument("the dimension", &dimensions_reading!(n, Inequality, &input))
        })
    })?)
}

/// `toString()` of `Inequality` in the dimension `N`.
fn inequality_written<const N: usize>(
    given: GivenInequality,
    operation: &'static str,
) -> Result<String, Refusal> {
    Ok(given.inequality::<N>(operation)?.to_string())
}

/// `toString()` of `Inequality`: the crate's text.
///
/// # Errors
///
/// The refusals of the boundary for an instance that is none.
#[wasm_bindgen]
pub fn inequality_to_string(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] inequality: &[f64],
) -> Result<String, JsValue> {
    const OPERATION: &str = "Inequality.toString";
    let given = GivenInequality::read(inequality, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "coefficients",
        OPERATION,
        inequality_written(given, OPERATION)
    )?)
}

/// A condition of an asymmetric unit as a result: its text and its inequalities.
impl<const N: usize> Encode for AsymmetricUnitCondition<N> {
    fn encode(&self, out: &mut Flat) {
        self.to_string().encode(out);
        self.inequalities().encode(out);
    }
}

/// A facet of an asymmetric unit as a result: its inequality and its vertices.
impl Encode for Facet {
    fn encode(&self, out: &mut Flat) {
        self.inequality.encode(out);
        self.vertices.encode(out);
    }
}

/// An asymmetric unit as a result: its text, its inequalities, vertices, facets, directions and
/// conditions, and its edges, of the plane only.
impl<const N: usize> Encode for AsymmetricUnit<N>
where
    AsymmetricUnit<N>: Edges,
{
    fn encode(&self, out: &mut Flat) {
        self.to_string().encode(out);
        self.inequalities().encode(out);
        self.vertices().encode(out);
        self.facets().encode(out);
        self.directions().encode(out);
        self.conditions().encode(out);
        self.edges_of().encode(out);
    }
}

/// The edges of an asymmetric unit, which the crate gives in the plane only.
trait Edges {
    /// The edges, in the plane; none otherwise.
    fn edges_of(&self) -> Option<Vec<usize>>;
}

impl Edges for AsymmetricUnit<2> {
    fn edges_of(&self) -> Option<Vec<usize>> {
        Some(self.edges())
    }
}

impl Edges for AsymmetricUnit<1> {
    fn edges_of(&self) -> Option<Vec<usize>> {
        None
    }
}

/// `asymmetricUnit()` of `Setting`: the asymmetric unit of a group with translations.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_asymmetric_unit(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "asymmetricUnit", affine, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let unit: &AsymmetricUnit<N> = setting.asymmetric_unit();
        Ok(Flat::of(unit, OPERATION)?)
    })
}

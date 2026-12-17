//! The symmetry elements and the asymmetric units of the settings for the classes of the layer in
//! TypeScript (`crates/MAPPING.md`, "Symmetry elements and asymmetric units"): the elements of a
//! setting and those that meet a box, and the asymmetric unit of a group with translations, as the
//! plain data of their fields. An element that an instance passes back (`dimension()`) is read as
//! the crate's struct again; every answer is the crate's.

use serde::{Deserialize, Serialize};
use symcrys::{AsymmetricUnit, Rational, SymmetryElement, SymmetryElementKind, Uvw, Vector};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::analyses::{dimension_of, indices_result};
use crate::arrays::{
    Item, array, by_dimension, integers, integers_result, rationals, rationals_result, vector,
};
use crate::boundary::{Refusal, count_result, integer, serde_reason, type_of};
use crate::conversion::Parts;
use crate::flat::{Flat, encode_fields};
use crate::indices::{CoordinatesParts, GivenCoordinates};
use crate::names::{Member, compare_function, member, named};
use crate::settings::{by_affine_setting, by_any_setting, setting_of};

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

#[wasm_bindgen(typescript_custom_section)]
const ELEMENT_PARTS: &str = r"
/** The fields of a symmetry element, its location as the parts of `Coordinates`, its axis by its
 * indices. */
export interface ElementParts {
  kind: string;
  n: number;
  location: CoordinatesParts;
  axis?: number[];
  intrinsicTranslation?: RationalParts[];
  inversionPoint?: RationalParts[];
  hasTimeReversal: boolean;
}
/** An inequality of an asymmetric unit. */
export interface InequalityParts { coefficients: number[]; bound: number }
/** A facet of an asymmetric unit. */
export interface FacetParts { inequality: number; vertices: number[] }
/** The data of an asymmetric unit, its edges in the plane only. */
export interface UnitParts {
  inequalities: InequalityParts[];
  vertices: RationalParts[][];
  facets: FacetParts[];
  directions: number[][];
  edges?: number[];
}
";

/// [`SymmetryElement`] at the boundary (`ElementParts`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ElementParts {
    kind: Member<SymmetryElementKind>,
    n: f64,
    location: CoordinatesParts,
    #[serde(skip_serializing_if = "Option::is_none")]
    axis: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    intrinsic_translation: Option<Vec<Parts>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inversion_point: Option<Vec<Parts>>,
    has_time_reversal: bool,
}

encode_fields!(ElementParts {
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
                location: CoordinatesParts::of(&e.location, operation)?,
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
    Ok(Flat::of(&parts))
}

/// `symmetryElements()` of `Setting`: the symmetry elements of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_symmetry_elements(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "symmetryElements", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let list: &[SymmetryElement<N>] = setting.symmetry_elements();
        Ok(elements(list, OPERATION)?)
    })
}

/// `symmetryElementsIn(lower, upper)` of `Setting`: the translates of the symmetry elements of a
/// group with translations that meet the box of the corners given.
///
/// # Errors
///
/// The refusals of the boundary for the key, the index and the corners; a `RangeError` for a
/// corner of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_symmetry_elements_in(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] lower: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] upper: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_affine_setting!(family, "symmetryElementsIn", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let corner = |value: &JsValue, name: &str| {
            vector::<Rational, N>(rationals(value, name, OPERATION)?, name, OPERATION)
        };
        let lower = corner(lower, "lower")?;
        let upper = corner(upper, "upper")?;
        let list = setting
            .symmetry_elements_in(lower, upper)
            .map_err(Refusal::of(OPERATION))?;
        Ok(elements(&list, OPERATION)?)
    })
}

/// The fields of a symmetry element that an instance passes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ElementFields {
    kind: Item,
    n: Item,
    location: Item,
    #[serde(default)]
    axis: Option<Item>,
    #[serde(default)]
    intrinsic_translation: Option<Item>,
    #[serde(default)]
    inversion_point: Option<Item>,
    has_time_reversal: Item,
}

/// The fields of a location that an instance passes.
#[derive(Deserialize)]
struct LocationFields {
    linear: Item,
    constant: Item,
}

/// The value of an optional field where it is present and not `undefined`.
fn present(item: Option<&Item>) -> Option<&JsValue> {
    item.filter(|i| !i.0.is_undefined()).map(|i| &i.0)
}

/// `dimension()`: the element of the crate of the fields, in the dimension `N`.
fn element_dimension<const N: usize>(
    fields: &ElementFields,
    operation: &'static str,
) -> Result<f64, Refusal> {
    let refused = |name: &str, e: &serde_wasm_bindgen::Error| {
        Refusal::Type(format!(
            "{operation}: {name} is no object of its fields: {}",
            serde_reason(e)
        ))
    };
    let location: LocationFields = serde_wasm_bindgen::from_value(fields.location.0.clone())
        .map_err(|e| refused("the location", &e))?;
    let n = integer(&fields.n.0, "n", operation)?;
    let element = SymmetryElement {
        kind: member(&fields.kind.0, "the kind", operation)?,
        n: u8::try_from(n).map_err(|_| {
            Refusal::Range(format!(
                "{operation}: n must be an integer from 0 to 255, not {n}"
            ))
        })?,
        location: GivenCoordinates::read(
            &location.linear.0,
            &location.constant.0,
            [
                "the linear part of the location",
                "the constant terms of the location",
            ],
            operation,
        )?
        .coordinates::<N>(operation)?,
        axis: present(fields.axis.as_ref())
            .map(|a| array::<i64, N>(integers(a, "the axis", operation)?, "the axis", operation))
            .transpose()?
            .map(Uvw),
        intrinsic_translation: present(fields.intrinsic_translation.as_ref())
            .map(|v| {
                vector(
                    rationals(v, "the intrinsic translation", operation)?,
                    "the intrinsic translation",
                    operation,
                )
            })
            .transpose()?,
        inversion_point: present(fields.inversion_point.as_ref())
            .map(|v| {
                vector(
                    rationals(v, "the inversion point", operation)?,
                    "the inversion point",
                    operation,
                )
            })
            .transpose()?,
        has_time_reversal: fields.has_time_reversal.0.as_bool().ok_or_else(|| {
            Refusal::Type(format!(
                "{operation}: hasTimeReversal must be a boolean, not {}",
                type_of(&fields.has_time_reversal.0)
            ))
        })?,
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
    #[wasm_bindgen(unchecked_param_type = "unknown")] element: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "SymmetryElement.dimension";
    if !element.is_object() || element.is_array() {
        return Err(Refusal::Type(format!(
            "{OPERATION}: the element must be an object of its fields, not {}",
            type_of(element)
        ))
        .into());
    }
    let fields: ElementFields = serde_wasm_bindgen::from_value(element.clone()).map_err(|e| {
        Refusal::Type(format!(
            "{OPERATION}: the element is no object of its fields: {}",
            serde_reason(&e)
        ))
    })?;
    let n = dimension_of(n, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        element_dimension(&fields, OPERATION)
    )?)
}

/// An inequality of an asymmetric unit at the boundary (`InequalityParts`).
#[derive(Serialize)]
struct InequalityParts {
    coefficients: Vec<f64>,
    bound: f64,
}

encode_fields!(InequalityParts {
    coefficients,
    bound
});

/// A facet of an asymmetric unit at the boundary (`FacetParts`).
#[derive(Serialize)]
struct FacetParts {
    inequality: f64,
    vertices: Vec<f64>,
}

encode_fields!(FacetParts {
    inequality,
    vertices
});

/// [`AsymmetricUnit`] at the boundary (`UnitParts`).
#[derive(Serialize)]
struct UnitParts {
    inequalities: Vec<InequalityParts>,
    vertices: Vec<Vec<Parts>>,
    facets: Vec<FacetParts>,
    directions: Vec<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    edges: Option<Vec<f64>>,
}

encode_fields!(UnitParts {
    inequalities,
    vertices,
    facets,
    directions,
    edges
});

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

impl UnitParts {
    /// The parts of `unit`, a result of `operation`.
    fn of<const N: usize>(
        unit: &AsymmetricUnit<N>,
        operation: &'static str,
    ) -> Result<Self, Refusal>
    where
        AsymmetricUnit<N>: Edges,
    {
        Ok(Self {
            inequalities: unit
                .inequalities()
                .iter()
                .map(|e| {
                    Ok(InequalityParts {
                        coefficients: integers_result(e.coefficients, operation)?,
                        bound: crate::boundary::integer_result(e.bound, operation)?,
                    })
                })
                .collect::<Result<_, Refusal>>()?,
            vertices: unit
                .vertices()
                .iter()
                .map(|v| rationals_result(*v.components(), operation))
                .collect::<Result<_, _>>()?,
            facets: unit
                .facets()
                .iter()
                .map(|f| {
                    Ok(FacetParts {
                        inequality: count_result(f.inequality, operation)?,
                        vertices: indices_result(&f.vertices, operation)?,
                    })
                })
                .collect::<Result<_, Refusal>>()?,
            directions: unit
                .directions()
                .iter()
                .map(|d| integers_result(*d.components(), operation))
                .collect::<Result<_, _>>()?,
            edges: unit
                .edges_of()
                .map(|e| indices_result(&e, operation))
                .transpose()?,
        })
    }
}

/// `asymmetricUnit()` of `Setting`: the asymmetric unit of a group with translations.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_asymmetric_unit(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_affine_setting!(family, "asymmetricUnit", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let unit: &AsymmetricUnit<N> = setting.asymmetric_unit();
        Ok(Flat::of(&UnitParts::of(unit, OPERATION)?))
    })
}

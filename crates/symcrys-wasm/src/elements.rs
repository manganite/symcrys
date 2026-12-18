//! The symmetry elements and the asymmetric units of the settings for the classes of the layer in
//! TypeScript (`crates/MAPPING.md`, "Symmetry elements and asymmetric units"): the elements of a
//! setting and those that meet a box, and the asymmetric unit of a group with translations, as flat
//! data (`crate::flat`). An element that an instance passes back (`dimension()`) is read as
//! the crate's struct again; every answer is the crate's.

use symcrys::{
    AsymmetricUnit, Coordinates, Rational, SymmetryElement, SymmetryElementKind, Uvw, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::analyses::indices_result;
use crate::arrays::dimension_given;
use crate::arrays::{array, by_dimension, integers_result, rationals, rationals_result, vector};
use crate::boundary::{Refusal, count_result};
use crate::conversion::Parts;
use crate::flat::{Flat, Input, encode_fields};
use crate::indices::GivenCoordinates;
use crate::names::{Member, compare_function, member_named, named};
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
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_symmetry_elements(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "symmetryElements", every, |K, N, OPERATION| {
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
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] lower: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] upper: &[f64],
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "symmetryElementsIn", affine, |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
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
    n: i64,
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
                kind: member_named(&r.text(), "the kind", operation)?,
                n: r.integer(),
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
    let n = fields.n;
    let vector_of = |v: Vec<Rational>, name: &str| vector::<Rational, N>(v, name, operation);
    let element = SymmetryElement {
        kind: fields.kind,
        n: u8::try_from(n).map_err(|_| {
            Refusal::Range(format!(
                "{operation}: n must be an integer from 0 to 255, not {n}"
            ))
        })?,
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

/// An inequality of an asymmetric unit as the fields of a flat result, in their order.
struct InequalityParts {
    coefficients: Vec<f64>,
    bound: f64,
}

encode_fields!(InequalityParts {
    coefficients,
    bound
});

/// A facet of an asymmetric unit as the fields of a flat result, in their order.
struct FacetParts {
    inequality: f64,
    vertices: Vec<f64>,
}

encode_fields!(FacetParts {
    inequality,
    vertices
});

/// [`AsymmetricUnit`] as the fields of a flat result, in their order.
struct UnitParts {
    inequalities: Vec<InequalityParts>,
    vertices: Vec<Vec<Parts>>,
    facets: Vec<FacetParts>,
    directions: Vec<Vec<f64>>,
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
    by_setting!(family, "asymmetricUnit", affine, |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let unit: &AsymmetricUnit<N> = setting.asymmetric_unit();
        Ok(Flat::of(&UnitParts::of(unit, OPERATION)?, OPERATION)?)
    })
}

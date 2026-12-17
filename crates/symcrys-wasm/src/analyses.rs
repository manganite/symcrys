//! The analyses of the settings of the point groups for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Descriptions of operations", "Site symmetry, orbits and Wyckoff
//! positions", "Symmetry elements and asymmetric units", "Crystal forms and indices"): the
//! descriptions of the operations, the symmetry directions, the site symmetry and the orbit of a
//! lattice direction or a face, the point group of a site symmetry, and the crystal forms. Each
//! result passes the boundary as the plain data of its fields; a value of the layer that the crate
//! made of public fields (`OperationDescription`, `SiteSymmetry`) passes them back, and the crate
//! reads them again. Every answer is the crate's.

use serde::{Deserialize, Serialize};
use symcrys::crystal_classes::CrystalClass;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{
    AffineGroupKey, AffineIdentified, CrystalForm, Dimension, DirectionElements, FormTypes, Hkl,
    Identified, NonMagnetic, OperationDescription, OperationKind, OrbitEntry, PointGroupKey,
    Rational, Sense, Site, SiteSymmetry, SymOp, SymmetryPosition, Uvw, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{Item, array, dimension, integers, integers_result, rationals_result, rows};
use crate::boundary::{
    Refusal, count_result, index_of, integer, number, serde_reason, text, type_of,
};
use crate::change::ChangeParts;
use crate::conversion::Parts;
use crate::flat::{Encode, Flat, encode_fields};
use crate::indices::SymbolicParts;
use crate::names::{Member, Named, named};
use crate::operations::{self, Given, OperationParts, Reversal, Translation};
use crate::settings::{by_point_setting, setting_of};

named!(OperationKind {
    Identity,
    Inversion,
    Rotation,
    Rotoinversion,
    Reflection
});
named!(Sense { Plus, Minus });

#[wasm_bindgen(typescript_custom_section)]
const ANALYSIS_PARTS: &str = r"
/** The fields of a description of an operation, its axis by its indices, and its dimension. */
export interface DescriptionParts {
  kind: string;
  n: number;
  axis?: number[];
  sense?: string;
  hasTimeReversal: boolean;
  dimension: number;
}
/** The elements along a symmetry direction: the direction by its indices; the rotations in
 * space only. */
export interface ElementsParts {
  direction: number[];
  hasMirror: boolean;
  rotation?: number;
  rotoinversion?: number;
}
/** A position of the symmetry directions of a setting. */
export interface PositionParts { position: number; symbol?: string; directions: ElementsParts[] }
/** The fields of a site symmetry, the site by its indices or its coordinates. */
export interface SiteParts {
  site: number[] | RationalParts[];
  operations: number[];
  group: OperationParts[];
  translations: number[][];
  multiplicity: number;
  isGeneral: boolean;
}
/** An entry of an orbit, the image by its indices or its coordinates. */
export interface EntryParts { image: number[] | RationalParts[]; operations: number[] }
/** A point group identified: its family, its key by its ordinal, the index of its setting where
 * it has one, the change and the correspondence. */
export interface IdentifiedParts {
  family: string;
  key: number;
  setting?: number;
  change: ChangeParts;
  correspondence: number[];
}
/** The fields of a crystal form, its kind by the name of its variant. */
export interface FormParts3 {
  letter: string;
  multiplicity: number;
  siteSymmetrySymbol: string;
  isBasic: boolean;
  formType: string;
  millerIndices: SymbolicParts;
}
";

/// The indices of a list of 0-based indices of the crate, a result of `operation`.
pub(crate) fn indices_result(
    values: &[usize],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    values.iter().map(|&i| count_result(i, operation)).collect()
}

/// [`OperationDescription`] at the boundary (`DescriptionParts`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DescriptionParts {
    kind: Member<OperationKind>,
    n: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    axis: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sense: Option<Member<Sense>>,
    has_time_reversal: bool,
    dimension: f64,
}

encode_fields!(DescriptionParts {
    kind,
    n,
    axis,
    sense,
    has_time_reversal,
    dimension
});

impl DescriptionParts {
    /// The parts of `d`, a result of `operation`.
    pub(crate) fn of<const N: usize>(
        d: &OperationDescription<N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            kind: Member(d.kind),
            n: f64::from(d.n),
            axis: d
                .axis
                .map(|a| integers_result(a.0, operation))
                .transpose()?,
            sense: d.sense.map(Member),
            has_time_reversal: d.has_time_reversal,
            dimension: count_result(N, operation)?,
        })
    }
}

/// The fields of a description that a caller or an instance passes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DescriptionFields {
    kind: Item,
    n: Item,
    #[serde(default)]
    axis: Option<Item>,
    #[serde(default)]
    sense: Option<Item>,
    has_time_reversal: Item,
}

/// A description as a caller or an instance passes it, of any dimension.
pub(crate) struct GivenDescription {
    kind: OperationKind,
    n: u8,
    axis: Option<Vec<i64>>,
    sense: Option<Sense>,
    has_time_reversal: bool,
}

impl GivenDescription {
    /// The description `value`, an object of its fields, the argument `name` of `operation`.
    pub(crate) fn read(
        value: &JsValue,
        name: &str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        let refused = |reason: String| {
            Refusal::Type(format!(
                "{operation}: {name} must be a description of an operation, an object of its \
                 kind, n, axis, sense and time reversal: {reason}"
            ))
        };
        if !value.is_object() || value.is_array() {
            return Err(refused(type_of(value)));
        }
        let fields: DescriptionFields =
            serde_wasm_bindgen::from_value(value.clone()).map_err(|e| refused(serde_reason(&e)))?;
        let n = integer(&fields.n.0, "n", operation)?;
        let n = u8::try_from(n).map_err(|_| {
            Refusal::Range(format!(
                "{operation}: n must be an integer from 0 to 255, not {n}"
            ))
        })?;
        let present = |item: Option<Item>| item.filter(|i| !i.0.is_undefined()).map(|i| i.0);
        Ok(Self {
            kind: crate::names::member(&fields.kind.0, "the kind", operation)?,
            n,
            axis: present(fields.axis)
                .map(|a| integers(&a, "the axis", operation))
                .transpose()?,
            sense: present(fields.sense)
                .map(|s| crate::names::member(&s, "the sense", operation))
                .transpose()?,
            has_time_reversal: fields.has_time_reversal.0.as_bool().ok_or_else(|| {
                Refusal::Type(format!(
                    "{operation}: hasTimeReversal must be a boolean, not {}",
                    type_of(&fields.has_time_reversal.0)
                ))
            })?,
        })
    }

    /// The description of the crate in the dimension `N`.
    pub(crate) fn typed<const N: usize>(
        self,
        operation: &'static str,
    ) -> Result<OperationDescription<N>, Refusal> {
        Ok(OperationDescription {
            kind: self.kind,
            n: self.n,
            axis: self
                .axis
                .map(|a| array::<i64, N>(a, "the axis", operation).map(Uvw))
                .transpose()?,
            sense: self.sense,
            has_time_reversal: self.has_time_reversal,
        })
    }
}

/// The dimension 1, 2 or 3 that an instance or a caller passes to `operation`.
pub(crate) fn dimension_of(value: &JsValue, operation: &'static str) -> Result<usize, Refusal> {
    crate::arrays::dimension_given(
        index_of(
            number(value, "the dimension", operation)?,
            "the dimension",
            operation,
        )?,
        operation,
    )
}

/// `OperationDescription.parse(text, dimension)`.
fn description_read<const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let d: OperationDescription<N> = text.parse().map_err(Refusal::of(operation))?;
    Ok(Flat::of(&DescriptionParts::of(&d, operation)?))
}

/// `OperationDescription.parse(text, dimension)`: the fields of the description the crate reads
/// from a Seitz symbol of a point operation of the dimension.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`.
#[wasm_bindgen]
pub fn operation_description_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "OperationDescription.parse";
    let input = text(input, "the text", OPERATION)?;
    let n = dimension_of(n, OPERATION)?;
    Ok(crate::arrays::by_dimension!(
        n,
        "the dimension",
        OPERATION,
        description_read(&input, OPERATION)
    )?)
}

/// `OperationDescription.fromJSON(json)`.
fn description_made<const N: usize>(
    given: GivenDescription,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Ok(Flat::of(&DescriptionParts::of(
        &given.typed::<N>(operation)?,
        operation,
    )?))
}

/// `OperationDescription.fromJSON(json)`: the fields of the description of the JSON form, made by
/// the crate's struct in the dimension the form gives.
///
/// # Errors
///
/// The refusals of the boundary for the fields, their types and the dimension.
#[wasm_bindgen]
pub fn operation_description_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] json: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] n: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "OperationDescription.fromJSON";
    let given = GivenDescription::read(json, "the JSON form", OPERATION)?;
    let n = dimension_of(n, OPERATION)?;
    Ok(crate::arrays::by_dimension!(
        n,
        "the dimension",
        OPERATION,
        description_made(given, OPERATION)
    )?)
}

/// `toString()` of `OperationDescription`.
fn description_written<const N: usize>(
    given: GivenDescription,
    operation: &'static str,
) -> Result<String, Refusal> {
    Ok(given.typed::<N>(operation)?.to_string())
}

/// `toString()` of `OperationDescription`: the crate's text, the Seitz symbol written plainly.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn operation_description_to_string(
    #[wasm_bindgen(unchecked_param_type = "unknown")] description: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "OperationDescription.toString";
    let given = GivenDescription::read(description, "the description", OPERATION)?;
    let n = dimension_of(n, OPERATION)?;
    Ok(crate::arrays::by_dimension!(
        n,
        "the dimension",
        OPERATION,
        description_written(given, OPERATION)
    )?)
}

/// `equals(other)` of `OperationDescription`.
fn description_equal<const N: usize>(
    a: GivenDescription,
    b: GivenDescription,
    operation: &'static str,
) -> Result<bool, Refusal> {
    Ok(a.typed::<N>(operation)? == b.typed::<N>(operation)?)
}

/// `equals(other)` of `OperationDescription`: descriptions of different dimensions are values of
/// different types, never equal.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn operation_description_equals(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] a_dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b_dimension: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "OperationDescription.equals";
    let a = GivenDescription::read(a, "the description", OPERATION)?;
    let b = GivenDescription::read(b, "the other description", OPERATION)?;
    let n = dimension_of(a_dimension, OPERATION)?;
    if dimension_of(b_dimension, OPERATION)? != n {
        return Ok(false);
    }
    Ok(crate::arrays::by_dimension!(
        n,
        "the dimension",
        OPERATION,
        description_equal(a, b, OPERATION)
    )?)
}

/// The descriptions of a list, a result of `operation`.
fn descriptions<const N: usize>(
    list: &[OperationDescription<N>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let parts = list
        .iter()
        .map(|d| DescriptionParts::of(d, operation))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Flat::of(&parts))
}

/// `describeOperations()` of `Setting`: the descriptions of the operations of a point group, in
/// their order.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_describe_operations(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_point_setting!(family, "describeOperations", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let list: &[OperationDescription<N>] = setting.describe_operations();
        Ok(descriptions(list, OPERATION)?)
    })
}

/// The rotations about a direction, which the crate gives in space only.
trait Rotations {
    /// The highest rotation and rotoinversion about the direction, in space; none otherwise.
    fn rotations(&self) -> (Option<u8>, Option<u8>);
}

impl Rotations for DirectionElements<3> {
    fn rotations(&self) -> (Option<u8>, Option<u8>) {
        (self.rotation(), self.rotoinversion())
    }
}

impl Rotations for DirectionElements<2> {
    fn rotations(&self) -> (Option<u8>, Option<u8>) {
        (None, None)
    }
}

impl Rotations for DirectionElements<1> {
    fn rotations(&self) -> (Option<u8>, Option<u8>) {
        (None, None)
    }
}

/// [`DirectionElements`] at the boundary (`ElementsParts`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ElementsParts {
    direction: Vec<f64>,
    has_mirror: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    rotation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rotoinversion: Option<f64>,
}

encode_fields!(ElementsParts {
    direction,
    has_mirror,
    rotation,
    rotoinversion
});

/// [`SymmetryPosition`] at the boundary (`PositionParts`).
#[derive(Serialize)]
struct PositionParts {
    position: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    symbol: Option<String>,
    directions: Vec<ElementsParts>,
}

encode_fields!(PositionParts {
    position,
    symbol,
    directions
});

/// The positions of the symmetry directions, a result of `operation`.
fn positions<const N: usize>(
    list: &[SymmetryPosition<N>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal>
where
    DirectionElements<N>: Rotations,
{
    let parts = list
        .iter()
        .map(|p| {
            Ok(PositionParts {
                position: count_result(p.position, operation)?,
                symbol: p.symbol.map(str::to_owned),
                directions: p
                    .directions
                    .iter()
                    .map(|e| {
                        let (rotation, rotoinversion) = e.rotations();
                        Ok(ElementsParts {
                            direction: integers_result(e.direction().0, operation)?,
                            has_mirror: e.has_mirror(),
                            rotation: rotation.map(f64::from),
                            rotoinversion: rotoinversion.map(f64::from),
                        })
                    })
                    .collect::<Result<_, Refusal>>()?,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(Flat::of(&parts))
}

/// `symmetryDirections()` of `Setting`: the positions of the symmetry directions of a point
/// group, with the elements along each direction.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_symmetry_directions(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_point_setting!(family, "symmetryDirections", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let list: &[SymmetryPosition<N>] = setting.symmetry_directions();
        Ok(positions(list, OPERATION)?)
    })
}

/// A site or an image at the boundary: the indices of a lattice direction or a face and the
/// coordinates of a point in floating point as numbers, those of an exact point as the parts of
/// their rationals.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum SiteValue {
    /// Indices, or coordinates in floating point.
    Numbers(Vec<f64>),
    /// Exact coordinates.
    Rationals(Vec<Parts>),
}

impl Encode for SiteValue {
    fn encode(&self, out: &mut Flat) {
        match self {
            Self::Numbers(v) => v.encode(out),
            Self::Rationals(v) => v.encode(out),
        }
    }
}

/// A kind of site of the crate as the boundary gives it.
pub(crate) trait Value {
    /// The value at the boundary, a result of `operation`.
    fn value(&self, operation: &'static str) -> Result<SiteValue, Refusal>;
}

impl<const N: usize> Value for Uvw<N> {
    fn value(&self, operation: &'static str) -> Result<SiteValue, Refusal> {
        integers_result(self.0, operation).map(SiteValue::Numbers)
    }
}

impl<const N: usize> Value for Hkl<N> {
    fn value(&self, operation: &'static str) -> Result<SiteValue, Refusal> {
        integers_result(self.0, operation).map(SiteValue::Numbers)
    }
}

impl<const N: usize> Value for Vector<Rational, N> {
    fn value(&self, operation: &'static str) -> Result<SiteValue, Refusal> {
        rationals_result(*self.components(), operation).map(SiteValue::Rationals)
    }
}

impl<const N: usize> Value for Vector<f64, N> {
    fn value(&self, _: &'static str) -> Result<SiteValue, Refusal> {
        Ok(SiteValue::Numbers(self.components().to_vec()))
    }
}

/// [`SiteSymmetry`] at the boundary (`SiteParts`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SiteParts {
    site: SiteValue,
    operations: Vec<f64>,
    group: Vec<OperationParts>,
    translations: Vec<Vec<f64>>,
    multiplicity: f64,
    is_general: bool,
}

encode_fields!(SiteParts {
    site,
    operations,
    group,
    translations,
    multiplicity,
    is_general
});

impl SiteParts {
    /// The parts of `s`, a result of `operation`.
    pub(crate) fn of<X, const N: usize, T: Reversal, W: Translation<N>>(
        s: &SiteSymmetry<X, SymOp<N, T, W>>,
        operation: &'static str,
    ) -> Result<Self, Refusal>
    where
        X: Site<Translation = Vector<i64, N>> + Value,
    {
        Ok(Self {
            site: s.site.value(operation)?,
            operations: indices_result(&s.operations, operation)?,
            group: s
                .group
                .iter()
                .map(|op| operations::parts(op, operation))
                .collect::<Result<_, _>>()?,
            translations: s
                .translations
                .iter()
                .map(|t| integers_result(*t.components(), operation))
                .collect::<Result<_, _>>()?,
            multiplicity: count_result(s.multiplicity, operation)?,
            is_general: s.is_general,
        })
    }
}

/// [`OrbitEntry`] at the boundary (`EntryParts`).
#[derive(Serialize)]
struct EntryParts {
    image: SiteValue,
    operations: Vec<f64>,
}

encode_fields!(EntryParts { image, operations });

/// The entries of an orbit, a result of `operation`.
pub(crate) fn entries<X: Value>(
    orbit: &[OrbitEntry<X>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let parts = orbit
        .iter()
        .map(|e| {
            Ok(EntryParts {
                image: e.image.value(operation)?,
                operations: indices_result(&e.operations, operation)?,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(Flat::of(&parts))
}

/// Whether the site a caller passes is a face (`hkl`) or a lattice direction (`uvw`).
pub(crate) fn is_face(kind: &JsValue, operation: &'static str) -> Result<bool, Refusal> {
    match text(kind, "the kind of the site", operation)?.as_str() {
        "uvw" => Ok(false),
        "hkl" => Ok(true),
        other => Err(Refusal::Type(format!(
            "{operation}: the kind of the site is uvw or hkl, not {other}"
        ))),
    }
}

/// `siteSymmetry(x)` of `Setting`: the site symmetry of a lattice direction (`uvw`) or a face
/// (`hkl`) under a point group.
///
/// # Errors
///
/// The refusals of the boundary for the key, the index and the indices; a `RangeError` for a
/// site of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_site_symmetry(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'uvw' | 'hkl'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "readonly number[]")] site: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_point_setting!(family, "siteSymmetry", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let face = is_face(kind, OPERATION)?;
        let indices = array::<i64, N>(
            integers(site, "the indices of the site", OPERATION)?,
            "the indices of the site",
            OPERATION,
        )?;
        let parts = if face {
            SiteParts::of(
                &setting
                    .site_symmetry(Hkl(indices))
                    .map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?
        } else {
            SiteParts::of(
                &setting
                    .site_symmetry(Uvw(indices))
                    .map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?
        };
        Ok(Flat::of(&parts))
    })
}

/// `orbit(x)` of `Setting`: the orbit of a lattice direction (`uvw`) or a face (`hkl`) under a
/// point group.
///
/// # Errors
///
/// The refusals of the boundary for the key, the index and the indices; a `RangeError` for a
/// site of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_orbit(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'uvw' | 'hkl'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "readonly number[]")] site: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_point_setting!(family, "orbit", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let face = is_face(kind, OPERATION)?;
        let indices = array::<i64, N>(
            integers(site, "the indices of the site", OPERATION)?,
            "the indices of the site",
            OPERATION,
        )?;
        if face {
            let orbit = setting
                .orbit(Hkl(indices))
                .map_err(Refusal::of(OPERATION))?;
            Ok(entries(&orbit, OPERATION)?)
        } else {
            let orbit = setting
                .orbit(Uvw(indices))
                .map_err(Refusal::of(OPERATION))?;
            Ok(entries(&orbit, OPERATION)?)
        }
    })
}

/// [`Identified`] at the boundary (`IdentifiedParts`).
#[derive(Serialize)]
pub(crate) struct IdentifiedParts {
    family: &'static str,
    key: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    setting: Option<f64>,
    change: ChangeParts,
    correspondence: Vec<f64>,
}

encode_fields!(IdentifiedParts {
    family,
    key,
    setting,
    change,
    correspondence
});

impl IdentifiedParts {
    /// The parts of `identified`, of a key of `family`, a result of `operation`.
    pub(crate) fn of<K: PointGroupKey + std::fmt::Display, const N: usize>(
        identified: &Identified<K, N>,
        family: &'static str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            family,
            key: crate::keys::key_result(identified.key(), operation)?,
            setting: identified
                .setting()
                .map(|s| count_result(s.index(), operation))
                .transpose()?,
            change: ChangeParts::of(identified.change(), operation)?,
            correspondence: indices_result(identified.correspondence(), operation)?,
        })
    }

    /// The parts of a group with translations identified, of a key of `family`, a result of
    /// `operation`: the same fields as those of a point group.
    pub(crate) fn of_affine<K: AffineGroupKey + std::fmt::Display, const N: usize>(
        identified: &AffineIdentified<K, N>,
        family: &'static str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            family,
            key: crate::keys::key_result(identified.key(), operation)?,
            setting: identified
                .setting()
                .map(|s| count_result(s.index(), operation))
                .transpose()?,
            change: ChangeParts::of(identified.change(), operation)?,
            correspondence: indices_result(identified.correspondence(), operation)?,
        })
    }
}

/// The fields of a site symmetry that an instance passes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SiteFields {
    site: Item,
    operations: Item,
    group: Item,
    translations: Item,
    multiplicity: Item,
    is_general: Item,
}

/// The kinds of site a site symmetry holds, as the layer names them.
#[derive(Clone, Copy)]
enum SiteKind {
    /// A lattice direction.
    Uvw,
    /// A face.
    Hkl,
    /// An exact point.
    Exact,
    /// A point in floating point.
    Float,
}

/// The kind of the site of a site symmetry that an instance passes to `operation`.
fn site_kind(kind: &JsValue, operation: &'static str) -> Result<SiteKind, Refusal> {
    match text(kind, "the kind of the site", operation)?.as_str() {
        "uvw" => Ok(SiteKind::Uvw),
        "hkl" => Ok(SiteKind::Hkl),
        "exact" => Ok(SiteKind::Exact),
        "float" => Ok(SiteKind::Float),
        other => Err(Refusal::Type(format!(
            "{operation}: the kind of the site is uvw, hkl, exact or float, not {other}"
        ))),
    }
}

/// The fields of a site symmetry that an instance passes, but its site, read in the dimension `N`,
/// its operations those of the type `SymOp<N, NonMagnetic, W>`, of a point group or of a group
/// with translations.
struct GivenSite<const N: usize, W> {
    operations: Vec<usize>,
    group: Vec<SymOp<N, NonMagnetic, W>>,
    translations: Vec<Vector<i64, N>>,
    multiplicity: usize,
    is_general: bool,
}

impl<const N: usize, W: Translation<N>> GivenSite<N, W> {
    /// The fields of `operation`, but the site.
    fn read(fields: &SiteFields, operation: &'static str) -> Result<Self, Refusal> {
        let count = |value: &JsValue, name: &str| {
            index_of(number(value, name, operation)?, name, operation)
        };
        let operations = crate::arrays::entries(&fields.operations.0, "the operations", operation)?
            .iter()
            .map(|i| count(i, "an index of the operations"))
            .collect::<Result<Vec<_>, _>>()?;
        let group = operations::given_list(&fields.group.0, "the group", operation)?
            .into_iter()
            .map(|op: Given| op.typed::<N, NonMagnetic, W>("an operation of the group", operation))
            .collect::<Result<Vec<_>, _>>()?;
        let translations = rows(
            &fields.translations.0,
            "the translations",
            operation,
            integers,
        )?
        .into_iter()
        .map(|t| array::<i64, N>(t, "a translation", operation).map(Vector::from))
        .collect::<Result<Vec<_>, _>>()?;
        let is_general = fields.is_general.0.as_bool().ok_or_else(|| {
            Refusal::Type(format!(
                "{operation}: isGeneral must be a boolean, not {}",
                type_of(&fields.is_general.0)
            ))
        })?;
        Ok(Self {
            operations,
            group,
            translations,
            multiplicity: count(&fields.multiplicity.0, "the multiplicity")?,
            is_general,
        })
    }

    /// The site symmetry of the crate of the site and the fields.
    fn of<X: Site<Translation = Vector<i64, N>>>(
        self,
        site: X,
    ) -> SiteSymmetry<X, SymOp<N, NonMagnetic, W>> {
        SiteSymmetry {
            site,
            operations: self.operations,
            group: self.group,
            translations: self.translations,
            multiplicity: self.multiplicity,
            is_general: self.is_general,
        }
    }
}

/// The point group of a site symmetry of the fields `$fields`, of the dimension `$n`, whose key is
/// `$K` of the family `$family`: its site of the kind `$kind`, its operations affine where
/// `$affine`.
macro_rules! point_group_of {
    ($fields:expr, $kind:expr, $affine:expr, $n:literal, $K:ty, $family:literal, $op:expr) => {{
        let fields = &$fields;
        let site = &fields.site.0;
        let indices = || array::<i64, $n>(integers(site, "the site", $op)?, "the site", $op);
        let point = |name| {
            crate::vectors::Coefficients::read(&JsValue::from_str(name), site, "the site", $op)?
                .fixed::<$n>("the site", $op)
        };
        let of_affine = if $affine {
            Some(GivenSite::<$n, Vector<Rational, $n>>::read(fields, $op)?)
        } else {
            None
        };
        let of_point = if $affine {
            None
        } else {
            Some(GivenSite::<$n, ()>::read(fields, $op)?)
        };
        macro_rules! identified {
            ($site:expr) => {
                match (of_affine, of_point) {
                    (Some(given), _) => given.of($site).point_group(),
                    (_, Some(given)) => given.of($site).point_group(),
                    (None, None) => unreachable!("the operations are read as one kind"),
                }
            };
        }
        let identified: Identified<$K, $n> = match $kind {
            SiteKind::Uvw => identified!(Uvw(indices()?)),
            SiteKind::Hkl => identified!(Hkl(indices()?)),
            SiteKind::Exact => match point("exact")? {
                crate::vectors::Fixed::Exact(v) => identified!(v),
                _ => unreachable!("an exact point is read as one"),
            },
            SiteKind::Float => match point("float")? {
                crate::vectors::Fixed::Float(v) => identified!(v),
                _ => unreachable!("a point in floating point is read as one"),
            },
        }
        .map_err(Refusal::of($op))?;
        IdentifiedParts::of(&identified, $family, $op)?
    }};
}

/// `pointGroup()` of `SiteSymmetry`: the point group of the site symmetry of a lattice direction
/// (`uvw`), a face (`hkl`) or a point (`exact`, `float`), of a point group or of a group with
/// translations (`affine`), identified as a point group of the catalogue of its dimension.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none; the crate's refusals.
#[wasm_bindgen]
pub fn site_symmetry_point_group(
    #[wasm_bindgen(unchecked_param_type = "'uvw' | 'hkl' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "boolean")] affine: bool,
    #[wasm_bindgen(unchecked_param_type = "unknown")] site_symmetry: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SiteSymmetry.pointGroup";
    let kind = site_kind(kind, OPERATION)?;
    if !site_symmetry.is_object() || site_symmetry.is_array() {
        return Err(Refusal::Type(format!(
            "{OPERATION}: the site symmetry must be an object of its fields, not {}",
            type_of(site_symmetry)
        ))
        .into());
    }
    let fields: SiteFields =
        serde_wasm_bindgen::from_value(site_symmetry.clone()).map_err(|e| {
            Refusal::Type(format!(
                "{OPERATION}: the site symmetry is no object of its fields: {}",
                serde_reason(&e)
            ))
        })?;
    let n = dimension(
        crate::arrays::entries(&fields.site.0, "the site", OPERATION)?.len(),
        "the site",
        OPERATION,
    )?;
    let parts = match n {
        1 => point_group_of!(
            fields,
            kind,
            affine,
            1,
            LinePointGroup,
            "LinePointGroup",
            OPERATION
        ),
        2 => point_group_of!(
            fields,
            kind,
            affine,
            2,
            PlanePointGroup,
            "PlanePointGroup",
            OPERATION
        ),
        _ => point_group_of!(
            fields,
            kind,
            affine,
            3,
            CrystalClass,
            "CrystalClass",
            OPERATION
        ),
    };
    Ok(Flat::of(&parts))
}

/// The kinds of crystal form of the dimension `N`, by the names of their variants.
trait FormTypeName {
    /// The name of the variant.
    fn type_name(self) -> &'static str;
}

impl<T: Named> FormTypeName for T {
    fn type_name(self) -> &'static str {
        self.name()
    }
}

/// [`CrystalForm`] at the boundary (`FormParts3`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FormParts {
    letter: String,
    multiplicity: f64,
    site_symmetry_symbol: String,
    is_basic: bool,
    form_type: &'static str,
    miller_indices: SymbolicParts,
}

encode_fields!(FormParts {
    letter,
    multiplicity,
    site_symmetry_symbol,
    is_basic,
    form_type,
    miller_indices
});

/// The crystal forms of a setting, a result of `operation`.
fn forms<const N: usize>(
    list: &[CrystalForm<N>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal>
where
    Dimension<N>: FormTypes,
    <Dimension<N> as FormTypes>::FormType: FormTypeName,
{
    let parts = list
        .iter()
        .map(|f| {
            Ok(FormParts {
                letter: f.letter().to_string(),
                multiplicity: count_result(f.multiplicity(), operation)?,
                site_symmetry_symbol: f.site_symmetry_symbol().to_owned(),
                is_basic: f.is_basic(),
                form_type: f.form_type().type_name(),
                miller_indices: SymbolicParts::of(f.miller_indices()),
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(Flat::of(&parts))
}

/// `crystalForms()` of `Setting`: the crystal forms of a crystal class, a plane point group or a
/// point group of the line, in the order of the crate.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_crystal_forms(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_point_setting!(family, "crystalForms", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let list: &[CrystalForm<N>] = setting.crystal_forms();
        Ok(forms(list, OPERATION)?)
    })
}

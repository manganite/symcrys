//! The analyses of the settings of the point groups for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Descriptions of operations", "Site symmetry, orbits and Wyckoff
//! positions", "Symmetry elements and asymmetric units", "Crystal forms and indices"): the
//! descriptions of the operations, the symmetry directions, the site symmetry and the orbit of a
//! lattice direction or a face, the point group of a site symmetry, and the crystal forms. Each
//! result passes the boundary as flat data (`crate::flat`); a value of the layer that the crate
//! made of public fields (`OperationDescription`, `SiteSymmetry`) passes them back, and the crate
//! reads them again. Every answer is the crate's.

use serde::Deserialize;
use symcrys::{
    AffineGroupKey, AffineIdentified, CrystalForm, Dimension, DirectionElements, FormTypes, Hkl,
    Identified, Magnetic, NonMagnetic, OperationDescription, OperationKind, OrbitEntry,
    PointGroupKey, Rational, Sense, Site, SiteSymmetry, SymOp, SymmetryPosition, Uvw, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{Item, array, dimension, dimensions_reading, integers, integers_result, rows};
use crate::boundary::{
    Refusal, count_result, index_of, integer, number, remedy_of_argument, serde_reason, text,
    type_of,
};
use crate::change::ChangeParts;
use crate::flat::{Encode, Flat, encode_fields};
use crate::indices::SymbolicParts;
use crate::names::{Member, Named, named};
use crate::operations::{self, Given, Reversal, Translation};
use crate::settings::{Family, by_setting, setting_of};

named!(OperationKind {
    Identity,
    Inversion,
    Rotation,
    Rotoinversion,
    Reflection
});
named!(Sense { Plus, Minus });

/// The indices of a list of 0-based indices of the crate, a result of `operation`.
pub(crate) fn indices_result(
    values: &[usize],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    values.iter().map(|&i| count_result(i, operation)).collect()
}

/// [`OperationDescription`] as the fields of a flat result, in their order.
pub(crate) struct DescriptionParts {
    kind: Member<OperationKind>,
    n: f64,
    axis: Option<Vec<f64>>,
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
    Flat::of(&DescriptionParts::of(&d, operation)?, operation)
}

/// `OperationDescription.parse(text, dimension)`: the fields of the description the crate reads
/// from a Seitz symbol of a point operation of the dimension.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`, with the dimensions in which the
/// crate reads the text where it reads it in others.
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
    )
    .map_err(|refusal| {
        refusal.remedied(|| {
            remedy_of_argument(
                "the dimension",
                &dimensions_reading!(n, OperationDescription, &input),
            )
        })
    })?)
}

/// `OperationDescription.fromJSON(json)`.
fn description_made<const N: usize>(
    given: GivenDescription,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(
        &DescriptionParts::of(&given.typed::<N>(operation)?, operation)?,
        operation,
    )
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
    Flat::of(&parts, operation)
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
    by_setting!(family, "describeOperations", point, |K, N, OPERATION| {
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

/// [`DirectionElements`] as the fields of a flat result, in their order.
struct ElementsParts {
    direction: Vec<f64>,
    has_mirror: bool,
    rotation: Option<f64>,
    rotoinversion: Option<f64>,
}

encode_fields!(ElementsParts {
    direction,
    has_mirror,
    rotation,
    rotoinversion
});

/// [`SymmetryPosition`] as the fields of a flat result, in their order.
struct PositionParts {
    position: f64,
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
    Flat::of(&parts, operation)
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
    by_setting!(family, "symmetryDirections", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let list: &[SymmetryPosition<N>] = setting.symmetry_directions();
        Ok(positions(list, OPERATION)?)
    })
}

/// A site symmetry as a result: the site, the indices of the operations that fix it, the
/// site-symmetry group, the lattice translations, the multiplicity and whether it is general.
impl<X, O> Encode for SiteSymmetry<X, O>
where
    X: Site + Encode,
    X::Translation: Encode,
    O: Encode,
{
    fn encode(&self, out: &mut Flat) {
        self.site.encode(out);
        self.operations.encode(out);
        self.group.encode(out);
        self.translations.encode(out);
        self.multiplicity.encode(out);
        self.is_general.encode(out);
    }
}

/// An entry of an orbit as a result: the image and the indices of the operations.
impl<X: Encode> Encode for OrbitEntry<X> {
    fn encode(&self, out: &mut Flat) {
        self.image.encode(out);
        self.operations.encode(out);
    }
}

/// The entries of an orbit, a result of `operation`.
pub(crate) fn entries<X: Encode>(
    orbit: &[OrbitEntry<X>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(orbit, operation)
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
    by_setting!(family, "siteSymmetry", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let face = is_face(kind, OPERATION)?;
        let indices = array::<i64, N>(
            integers(site, "the indices of the site", OPERATION)?,
            "the indices of the site",
            OPERATION,
        )?;
        if face {
            let site = setting
                .site_symmetry(Hkl(indices))
                .map_err(Refusal::of(OPERATION))?;
            Ok(Flat::of(&site, OPERATION)?)
        } else {
            let site = setting
                .site_symmetry(Uvw(indices))
                .map_err(Refusal::of(OPERATION))?;
            Ok(Flat::of(&site, OPERATION)?)
        }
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
    by_setting!(family, "orbit", point, |K, N, OPERATION| {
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

/// [`Identified`] as the fields of a flat result, in their order.
pub(crate) struct IdentifiedParts {
    family: &'static str,
    key: f64,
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
    /// The parts of `identified`, a result of `operation`.
    pub(crate) fn of<K: PointGroupKey + Family + std::fmt::Display, const N: usize>(
        identified: &Identified<K, N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            family: K::NAME,
            key: crate::keys::key_result(identified.key(), operation)?,
            setting: identified
                .setting()
                .map(|s| count_result(s.index(), operation))
                .transpose()?,
            change: ChangeParts::of(identified.change(), operation)?,
            correspondence: indices_result(identified.correspondence(), operation)?,
        })
    }

    /// The parts of a group with translations identified, a result of `operation`: the same
    /// fields as those of a point group.
    pub(crate) fn of_affine<K: AffineGroupKey + Family + std::fmt::Display, const N: usize>(
        identified: &AffineIdentified<K, N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            family: K::NAME,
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
/// its operations those of the type `SymOp<N, T, W>`, of a point group or of a group with
/// translations, without or with time reversal.
struct GivenSite<const N: usize, T, W> {
    operations: Vec<usize>,
    group: Vec<SymOp<N, T, W>>,
    translations: Vec<Vector<i64, N>>,
    multiplicity: usize,
    is_general: bool,
}

impl<const N: usize, T: Reversal, W: Translation<N>> GivenSite<N, T, W> {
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
            .map(|op: Given| op.typed::<N, T, W>("an operation of the group", operation))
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
    fn of<X: Site<Translation = Vector<i64, N>>>(self, site: X) -> SiteSymmetry<X, SymOp<N, T, W>> {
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

/// The point group of a site symmetry of the fields `$fields`, of the dimension `$n`: its site of
/// the kind `$kind`, its operations of the time reversal `$t`, affine where `$affine`.
macro_rules! point_group_of {
    ($fields:expr, $kind:expr, $affine:expr, $n:literal, $t:ty, $op:expr) => {{
        let fields = &$fields;
        let site = &fields.site.0;
        let indices = || array::<i64, $n>(integers(site, "the site", $op)?, "the site", $op);
        let point = |name| {
            crate::vectors::Coefficients::read(&JsValue::from_str(name), site, "the site", $op)?
                .fixed::<$n>("the site", $op)
        };
        let of_affine = if $affine {
            Some(GivenSite::<$n, $t, Vector<Rational, $n>>::read(
                fields, $op,
            )?)
        } else {
            None
        };
        let of_point = if $affine {
            None
        } else {
            Some(GivenSite::<$n, $t, ()>::read(fields, $op)?)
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
        let identified: Identified<_, $n> = match $kind {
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
        IdentifiedParts::of(&identified, $op)?
    }};
}

/// `pointGroup()` of `SiteSymmetry`: the point group of the site symmetry of a lattice direction
/// (`uvw`), a face (`hkl`) or a point (`exact`, `float`), of a point group or of a group with
/// translations (`affine`), its operations without or with time reversal (`magnetic`),
/// identified as a point group of the catalogue of its dimension, a magnetic point group where
/// they carry time reversal.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none; a `RangeError` for
/// operations with time reversal of the line or the plane, of which the crate has no magnetic
/// family; the crate's refusals.
#[wasm_bindgen]
pub fn site_symmetry_point_group(
    #[wasm_bindgen(unchecked_param_type = "'uvw' | 'hkl' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "boolean")] affine: bool,
    #[wasm_bindgen(unchecked_param_type = "boolean")] magnetic: bool,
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
    let parts = match (n, magnetic) {
        (1, false) => point_group_of!(fields, kind, affine, 1, NonMagnetic, OPERATION),
        (2, false) => point_group_of!(fields, kind, affine, 2, NonMagnetic, OPERATION),
        (_, false) => point_group_of!(fields, kind, affine, 3, NonMagnetic, OPERATION),
        (3, true) => point_group_of!(fields, kind, affine, 3, Magnetic, OPERATION),
        (n, true) => {
            return Err(Refusal::Range(format!(
                "{OPERATION}: the magnetic point groups are of space: the crate identifies a \
                 group with time reversal of dimension 3 only, not {n}"
            ))
            .into());
        }
    };
    Ok(Flat::of(&parts, OPERATION)?)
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

/// [`CrystalForm`] as the fields of a flat result, in their order.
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
    Flat::of(&parts, operation)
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
    by_setting!(family, "crystalForms", plain_point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let list: &[CrystalForm<N>] = setting.crystal_forms();
        Ok(forms(list, OPERATION)?)
    })
}

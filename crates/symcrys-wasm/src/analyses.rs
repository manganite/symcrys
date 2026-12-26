//! The analyses of the settings of the point groups for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Descriptions of operations", "Site symmetry, orbits and Wyckoff
//! positions", "Symmetry elements and asymmetric units", "Crystal forms and indices"): the
//! descriptions of the operations, the symmetry directions, the site symmetry and the orbit of a
//! lattice direction or a face, the point group of a site symmetry, and the crystal forms. Each
//! result passes the boundary as flat data (`crate::flat`); a value of the layer that the crate
//! made of public fields (`OperationDescription`, `SiteSymmetry`) passes them back, and the crate
//! reads them again. Every answer is the crate's.

use symcrys::crystal_classes::CrystalFormType;
use symcrys::line_point_groups::LineCrystalFormType;
use symcrys::plane_point_groups::PlaneCrystalFormType;
use symcrys::{
    AffineGroupKey, AffineIdentified, CatalogueKey, CoordinateChange, CrystalForm,
    CrystalFormTypes, DirectionElements, FormTypes, Hkl, Identified, Magnetic, NonMagnetic,
    OperationDescription, OperationKind, OrbitEntry, PointGroupKey, Rational, Sense, Site,
    SiteSymmetry, SymbolPosition, Uvw, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    array, dimension, dimension_field, dimension_given, dimensions_reading, integers,
    integers_result, of_value,
};
use crate::boundary::{
    Refusal, byte_of, count_given, count_result, layer_text, remedy_of_argument, text,
};
use crate::cartesian::magnetic_refused;
use crate::flat::{Encode, Flat, Input, encode_fields};
use crate::indices::SymbolicParts;
use crate::names::{Member, Named, format_function, member, member_named, named, parse_function};
use crate::operations::Given;
use crate::settings::{Family, by_setting, setting_of};
use crate::vectors::{Coefficients, Fixed};

named!(OperationKind {
    Identity,
    Inversion,
    Rotation,
    Rotoinversion,
    Reflection
});
named!(Sense { Plus, Minus });
format_function!(sense_format, Sense, "Sense.format");
parse_function!(sense_parse, Sense, "Sense.parse");
format_function!(operation_kind_format, OperationKind, "OperationKind.format");
parse_function!(operation_kind_parse, OperationKind, "OperationKind.parse");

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

/// A description as a caller or an instance passes it, of any dimension.
pub(crate) struct GivenDescription {
    kind: OperationKind,
    n: u8,
    axis: Option<Vec<i64>>,
    sense: Option<Sense>,
    has_time_reversal: bool,
}

impl GivenDescription {
    /// The description that the layer wrote (`writeDescription` of `ts/descriptions.ts`): its
    /// kind and its sense as the names of their members, n, the axis and the time reversal.
    pub(crate) fn read_from(r: &mut Input) -> Result<Self, Refusal> {
        let operation = r.operation();
        let kind = member_named(&r.text(), "kind", operation)?;
        let n = byte_of(r.integer(), "n", operation)?;
        Ok(Self {
            kind,
            n,
            axis: r.option(|r| Ok(r.integers()))?,
            sense: r
                .option(|r| Ok(r.text()))?
                .map(|s| member_named(&s, "sense", operation))
                .transpose()?,
            has_time_reversal: r.boolean(),
        })
    }

    /// The description of the input `data` of `operation`.
    pub(crate) fn read(data: &[f64], operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, Self::read_from)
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
                .map(|a| array::<i64, N>(a, "axis", operation).map(Uvw))
                .transpose()?,
            sense: self.sense,
            has_time_reversal: self.has_time_reversal,
        })
    }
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
    let n = dimension_given(n, OPERATION)?;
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

/// `OperationDescription.fromJSON(json)`: the description, which the crate reads back from the
/// Seitz symbol that it writes of the fields; a `RangeError` for fields of which it does not: those
/// of no point operation of the dimension (an axis of the identity, a reflection without one, the
/// zero direction, another n than that of the kind), and an axis that the crate writes otherwise,
/// its indices not coprime or none of them positive.
fn description_made<const N: usize>(
    given: GivenDescription,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let d = given.typed::<N>(operation)?;
    let symbol = d.to_string();
    if symbol.parse::<OperationDescription<N>>().ok() != Some(d) {
        return Err(Refusal::Range(format!(
            "{operation}: the fields are not the description of a point operation of dimension {N} \
             as symcrys writes one: written as {symbol}, they do not read back as they are"
        )));
    }
    Flat::of(&DescriptionParts::of(&d, operation)?, operation)
}

/// `OperationDescription.fromJSON(json)`: the fields of the description of the JSON form, made by
/// the crate in the dimension the form gives.
///
/// # Errors
///
/// The refusals of the boundary for the fields, their types and the dimension, and for fields that
/// do not read back.
#[wasm_bindgen]
pub fn operation_description_from_json(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] json: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] n: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "OperationDescription.fromJSON";
    let given = GivenDescription::read(json, OPERATION)?;
    let n = dimension_field(n, OPERATION)?;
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
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] description: &[f64],
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "OperationDescription.toString";
    let given = GivenDescription::read(description, OPERATION)?;
    let n = dimension_given(n, OPERATION)?;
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
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] a: &[f64],
    #[wasm_bindgen(unchecked_param_type = "number")] a_dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] b: &[f64],
    #[wasm_bindgen(unchecked_param_type = "number")] b_dimension: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "OperationDescription.equals";
    let a = GivenDescription::read(a, OPERATION)?;
    let b = GivenDescription::read(b, OPERATION)?;
    let n = dimension_given(a_dimension, OPERATION)?;
    if dimension_given(b_dimension, OPERATION)? != n {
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
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_describe_operations(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "describeOperations", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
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

/// [`SymbolPosition`] as the fields of a flat result, in their order.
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
    list: &[SymbolPosition<N>],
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

/// `symbolPositions()` of `Setting`: the positions of the Hermann–Mauguin symbol of a setting of
/// a point group along its symmetry directions, with the elements along each direction.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_symbol_positions(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "symbolPositions", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let list: &[SymbolPosition<N>] = setting.symbol_positions();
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

/// Whether the site a caller passes is a face or a lattice direction, as the layer names them, by
/// their classes: any other kind is a mismatch, which no caller causes.
pub(crate) fn is_face(kind: &JsValue, operation: &'static str) -> Result<bool, Refusal> {
    match layer_text(kind, "the kind of the site", operation)?.as_str() {
        "Uvw" => Ok(false),
        "Hkl" => Ok(true),
        other => Err(Refusal::mismatch(
            operation,
            format!("the kind of the site is Uvw or Hkl, not {other}"),
        )),
    }
}

/// `siteSymmetry(x)` of `Setting`: the site symmetry of a lattice direction (`Uvw`) or a face
/// (`Hkl`) under a point group.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the indices; a `RangeError` for a
/// site of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_site_symmetry(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'Uvw' | 'Hkl'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] site: &[f64],
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "siteSymmetry", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let face = is_face(kind, OPERATION)?;
        let indices = of_value::<i64, N>(integers(site, OPERATION)?, "the site", OPERATION)?;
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

/// `orbit(x)` of `Setting`: the orbit of a lattice direction (`Uvw`) or a face (`Hkl`) under a
/// point group.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the indices; a `RangeError` for a
/// site of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_orbit(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'Uvw' | 'Hkl'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] site: &[f64],
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "orbit", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let face = is_face(kind, OPERATION)?;
        let indices = of_value::<i64, N>(integers(site, OPERATION)?, "the site", OPERATION)?;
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
pub(crate) struct IdentifiedParts<const N: usize> {
    family: &'static str,
    key: f64,
    setting: Option<f64>,
    change: CoordinateChange<N>,
    correspondence: Vec<f64>,
}

encode_fields!(IdentifiedParts<const N> {
    family,
    key,
    setting,
    change,
    correspondence
});

impl<const N: usize> IdentifiedParts<N> {
    /// The parts of `identified`, a result of `operation`.
    pub(crate) fn of<K: PointGroupKey + Family + std::fmt::Display>(
        identified: &Identified<K, N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Self::of_fields(
            identified.key(),
            identified.setting().map(symcrys::Setting::number),
            identified.change_from_standard(),
            identified.correspondence(),
            operation,
        )
    }

    /// The parts of a group with translations identified, a result of `operation`: the same
    /// fields as those of a point group.
    pub(crate) fn of_affine<K: AffineGroupKey + Family + std::fmt::Display>(
        identified: &AffineIdentified<K, N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Self::of_fields(
            identified.key(),
            identified.setting().map(symcrys::Setting::number),
            identified.change_from_standard(),
            identified.correspondence(),
            operation,
        )
    }

    /// The parts of the fields of a group identified, its key, the number of its setting, the
    /// change and the correspondence, a result of `operation`.
    fn of_fields<K: CatalogueKey + Family>(
        key: K,
        setting: Option<usize>,
        change: &CoordinateChange<N>,
        correspondence: &[usize],
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            family: K::NAME,
            key: crate::keys::key_result(key, operation)?,
            setting: setting.map(|n| count_result(n, operation)).transpose()?,
            change: *change,
            correspondence: indices_result(correspondence, operation)?,
        })
    }
}

/// The site symmetry that an instance passes, as the layer wrote it (`SiteSymmetry.pointGroup` of
/// `ts/sites.ts`): its site, of the kind given, and the rest of its fields.
struct SiteFields {
    site: Coefficients,
    rest: SiteRest<Given>,
}

/// The fields of a site symmetry after its site: the indices of its operations, its group, of
/// operations `G` as the layer wrote them, the lattice translations, its multiplicity and whether
/// it is general.
pub(crate) struct SiteRest<G> {
    operations: Vec<i64>,
    pub(crate) group: Vec<G>,
    translations: Vec<Vec<i64>>,
    multiplicity: i64,
    is_general: bool,
}

impl<G> SiteRest<G> {
    /// The fields that the layer wrote next, each operation of the group read by `read`.
    pub(crate) fn read_from(
        r: &mut Input,
        read: impl FnMut(&mut Input) -> Result<G, Refusal>,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            operations: r.integers(),
            group: r.list(read)?,
            translations: r.list(|r| Ok(r.integers()))?,
            multiplicity: r.integer(),
            is_general: r.boolean(),
        })
    }
}

impl SiteFields {
    /// The fields of the input `data` of `operation`, the site of the kind `kind`.
    fn read(data: &[f64], kind: SiteKind, operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, |r| {
            let site = match kind {
                SiteKind::Uvw | SiteKind::Hkl => Coefficients::Indices(r.integers()),
                SiteKind::Exact => Coefficients::Exact(r.rationals()?),
                SiteKind::Float => Coefficients::Float(r.numbers()),
            };
            Ok(Self {
                site,
                rest: SiteRest::read_from(r, Given::read_from)?,
            })
        })
    }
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

/// The kind of the site of a site symmetry that an instance passes to `operation`, as the layer
/// names it: any other kind is a mismatch, which no caller causes.
fn site_kind(kind: &JsValue, operation: &'static str) -> Result<SiteKind, Refusal> {
    match layer_text(kind, "the kind of the site", operation)?.as_str() {
        "Uvw" => Ok(SiteKind::Uvw),
        "Hkl" => Ok(SiteKind::Hkl),
        "exact" => Ok(SiteKind::Exact),
        "float" => Ok(SiteKind::Float),
        other => Err(Refusal::mismatch(
            operation,
            format!("the kind of the site is Uvw, Hkl, exact or float, not {other}"),
        )),
    }
}

/// The fields of a site symmetry that an instance passes, but its site, read in the dimension `N`,
/// its operations those of the type `O` of the crate (`SymOp<N, T, W>`, of a point group or of a
/// group with translations, without or with time reversal; `CartesianOp<N, T>`, of a Cartesian
/// group).
pub(crate) struct GivenSite<const N: usize, O> {
    operations: Vec<usize>,
    group: Vec<O>,
    translations: Vec<Vector<i64, N>>,
    multiplicity: usize,
    is_general: bool,
}

impl<const N: usize, O> GivenSite<N, O> {
    /// The fields of `operation`, but the site, as the crate's types, each operation of the group
    /// read by `typed`, which names it by the name it is given.
    pub(crate) fn read<G>(
        rest: SiteRest<G>,
        operation: &'static str,
        typed: impl Fn(G, &str, &'static str) -> Result<O, Refusal>,
    ) -> Result<Self, Refusal> {
        let operations = rest
            .operations
            .into_iter()
            .map(|i| count_given(i, "an index of the operations", operation))
            .collect::<Result<Vec<_>, _>>()?;
        let group = rest
            .group
            .into_iter()
            .map(|op| typed(op, "an operation of the group", operation))
            .collect::<Result<Vec<_>, _>>()?;
        let translations = rest
            .translations
            .into_iter()
            .map(|t| array::<i64, N>(t, "a translation", operation).map(Vector::from))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            operations,
            group,
            translations,
            multiplicity: count_given(rest.multiplicity, "the multiplicity", operation)?,
            is_general: rest.is_general,
        })
    }

    /// The site symmetry of the crate of the site and the fields.
    pub(crate) fn of<X: Site<Translation = Vector<i64, N>>>(self, site: X) -> SiteSymmetry<X, O> {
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
        let SiteFields { site, rest } = $fields;
        let site = site.fixed::<$n>("the site", $op)?;
        let (of_affine, of_point) = if $affine {
            let typed = Given::typed::<$n, $t, Vector<Rational, $n>>;
            (Some(GivenSite::<$n, _>::read(rest, $op, typed)?), None)
        } else {
            let typed = Given::typed::<$n, $t, ()>;
            (None, Some(GivenSite::<$n, _>::read(rest, $op, typed)?))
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
        let identified: Identified<_, $n> = match (site, $kind) {
            (Fixed::Indices(i), SiteKind::Hkl) => identified!(Hkl(i)),
            (Fixed::Indices(i), _) => identified!(Uvw(i)),
            (Fixed::Exact(v), _) => identified!(v),
            (Fixed::Float(v), _) => identified!(v),
        }
        .map_err(Refusal::of($op))?;
        Flat::of(&IdentifiedParts::of(&identified, $op)?, $op)?
    }};
}

/// `pointGroup()` of `SiteSymmetry`: the point group of the site symmetry of a lattice direction
/// (`Uvw`), a face (`Hkl`) or a point (`exact`, `float`), of a point group or of a group with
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
    #[wasm_bindgen(unchecked_param_type = "'Uvw' | 'Hkl' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "boolean")] affine: bool,
    #[wasm_bindgen(unchecked_param_type = "boolean")] magnetic: bool,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] site_symmetry: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SiteSymmetry.pointGroup";
    let kind = site_kind(kind, OPERATION)?;
    let fields = SiteFields::read(site_symmetry, kind, OPERATION)?;
    let n = dimension(fields.site.len(), "the site", OPERATION)?;
    let parts = match (n, magnetic) {
        (1, false) => point_group_of!(fields, kind, affine, 1, NonMagnetic, OPERATION),
        (2, false) => point_group_of!(fields, kind, affine, 2, NonMagnetic, OPERATION),
        (_, false) => point_group_of!(fields, kind, affine, 3, NonMagnetic, OPERATION),
        (3, true) => point_group_of!(fields, kind, affine, 3, Magnetic, OPERATION),
        (n, true) => return Err(magnetic_refused(n, OPERATION).into()),
    };
    Ok(parts)
}

/// The types of crystal form of the dimension `N`, by the names of their variants.
trait FormTypeName {
    /// The name of the variant.
    fn type_name(self) -> &'static str;
}

impl<T: Named> FormTypeName for T {
    fn type_name(self) -> &'static str {
        self.name()
    }
}

/// `CrystalForm.fromJSON(json)`: the type of crystal form of the dimension of the form, read by
/// its name as every member (`crate::names`): of space, of the plane or of the line.
///
/// # Errors
///
/// A `TypeError` for a value that is no string or names no type of form of the dimension; a
/// `RangeError` for a dimension other than 1, 2 or 3, which no instance passes.
#[wasm_bindgen]
pub fn crystal_form_type_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] form_type: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "CrystalForm.fromJSON";
    let name = |n: usize| -> Result<&'static str, Refusal> {
        Ok(match n {
            1 => member::<LineCrystalFormType>(form_type, "formType", OPERATION)?.name(),
            2 => member::<PlaneCrystalFormType>(form_type, "formType", OPERATION)?.name(),
            _ => member::<CrystalFormType>(form_type, "formType", OPERATION)?.name(),
        })
    };
    Ok(name(dimension_given(dimension, OPERATION)?)?.to_owned())
}

/// [`CrystalForm`] as the fields of a flat result, in their order.
struct FormParts {
    letter: String,
    multiplicity: f64,
    face_symmetry_symbol: String,
    face_symmetry_operations: Vec<usize>,
    is_basic: bool,
    form_type: &'static str,
    miller_indices: SymbolicParts,
}

encode_fields!(FormParts {
    letter,
    multiplicity,
    face_symmetry_symbol,
    face_symmetry_operations,
    is_basic,
    form_type,
    miller_indices
});

impl FormParts {
    /// The parts of a crystal form, a result of `operation`.
    fn of<const N: usize>(f: &CrystalForm<N>, operation: &'static str) -> Result<Self, Refusal>
    where
        CrystalFormTypes<N>: FormTypes,
        <CrystalFormTypes<N> as FormTypes>::FormType: FormTypeName,
    {
        Ok(Self {
            letter: f.letter().to_string(),
            multiplicity: count_result(f.multiplicity(), operation)?,
            face_symmetry_symbol: f.face_symmetry_symbol().to_owned(),
            face_symmetry_operations: f.face_symmetry_operations().to_vec(),
            is_basic: f.is_basic(),
            form_type: f.form_type().type_name(),
            miller_indices: SymbolicParts::of(f.miller_indices()),
        })
    }
}

/// `crystalForms()` of `Setting`: the crystal forms of a crystal class, a plane point group or a
/// point group of the line, in the order of the crate.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_crystal_forms(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "crystalForms", plain_point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let list: &[CrystalForm<N>] = setting.crystal_forms();
        let parts = list
            .iter()
            .map(|f| FormParts::of(f, OPERATION))
            .collect::<Result<Vec<_>, Refusal>>()?;
        Ok(Flat::of(&parts, OPERATION)?)
    })
}

/// `crystalForm(face)` of `Setting`: the crystal form that a face makes under a crystal class, a
/// plane point group or a point group of the line.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the indices; a `RangeError` for a face
/// of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_crystal_form(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] face: &[f64],
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "crystalForm", plain_point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let indices = of_value::<i64, N>(integers(face, OPERATION)?, "the face", OPERATION)?;
        let form = setting
            .crystal_form(Hkl(indices))
            .map_err(Refusal::of(OPERATION))?;
        Ok(Flat::of(&FormParts::of(form, OPERATION)?, OPERATION)?)
    })
}

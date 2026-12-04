//! The entry point `symcrys/plane`: the 17 plane groups and the 10 plane point groups, a caller's
//! operations of the plane, the lattice of the plane and its changes of coordinates, through the
//! surface `plane` and the crate root. `EPSILON` is that of `symcrys`.

use serde_json::{Map, Value, json};
use symcrys_next::plane::{
    LineKind, PlaneCellParameters, PlaneCrystalSystem, PlaneGroup, PlanePointGroup,
    PlaneSymmetryElements, WyckoffDistance, WyckoffDistanceOptions,
};
use symcrys_next::{
    AffineGroup, AffineOp, AffineOperationDescription, AffineOperationKind, AffineSiteSymmetry,
    AffineWyckoffPosition, CatalogueKey, CellAngle, CellParameter, ConventionalDefect,
    CoordinateChange, Coordinates, CrystalForm, Directions, Error, Hkl, Lattice, Matrix, Metric,
    NonMagnetic, Operations, OrbitEntry, PointOp, Points, Rational, Setting, SiteSymmetry,
    Tolerance, Uvw, Vector, WyckoffPosition, residual_operations_of,
};

use super::symcrys::{kind_name, sense_name, unimodular};
use super::{
    Answer, Reply, arg, check_fields, field, integer, integer_matrix, js_json, js_number, matrix,
    number, numbers, refuse, tolerance, unknown_fields,
};

/// The first words of the entries of `tests/pins/DEVIATIONS.md` that the layer answers with.
mod deviation {
    /// The points of a plane group.
    pub const POINTS: &str =
        "`siteSymmetry`, `orbit` and `wyckoffPosition` of a plane group with a `{ point }`";
    /// The directions, edges and forms of a plane point group.
    pub const DIRECTIONS: &str =
        "`siteSymmetry`, `orbit` and `wyckoffPosition` of a plane point group with a `{ uv }`";
    /// A caller's operations of the plane.
    pub const CALLER: &str = "A caller's operations of the plane are an `AffineGroup<2>`";
    /// The symmetry elements.
    pub const ELEMENTS: &str =
        "`symmetryElements` of a plane group is `symmetry_elements` of its setting";
    /// The Wyckoff distances.
    pub const DISTANCES: &str =
        "`wyckoffDistances` of a plane group is `wyckoff_distances` of its setting";
    /// An operation changed with the coordinate system.
    pub const OPERATION: &str = "An operation (`SymOp`) has an integer matrix W";
}

/// The largest coordinate of a point of the plane symcrys takes, in magnitude (`MAX_COORDINATE`).
const MAX_COORDINATE: f64 = 1e6;

/// The largest component of a direction or an edge of the plane symcrys takes, in magnitude
/// (`MAX_INDEX`, ⌊(2⁵³ − 1)/2⌋).
const MAX_INDEX: i64 = 4_503_599_627_370_495;

/// The largest integer symcrys reads as one (`Number.MAX_SAFE_INTEGER`, 2⁵³ − 1).
const SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// The largest denominator of a translation of a caller symcrys reads (`nearestFraction`).
const TRANSLATION_DENOMINATOR: i64 = 12;

/// The answer of the crate to a call of an export of `symcrys/plane`; `None` for an export the
/// layer does not map.
pub fn call(name: &str, args: Option<&[Value]>) -> Option<Reply> {
    let a = |i| arg(args, i);
    Some(match name {
        // The same constant as in `symcrys`.
        "EPSILON" => return super::symcrys::call(name, args),
        // Constants.
        "CRYSTAL_FORM_TYPES" => Err(Answer::Deviation(deviation::DIRECTIONS)),
        "PLANE_GROUP_KEYS" => Ok(PlaneGroup::ALL.iter().map(ToString::to_string).collect()),
        "POINT_GROUP_KEYS" => Ok(PlanePointGroup::ALL
            .iter()
            .map(ToString::to_string)
            .collect()),
        // The catalogue.
        "isPlaneGroupKey" => Ok(json!(group_key(a(0)).is_some())),
        "isPointGroupKey" => Ok(json!(point_key(a(0)).is_some())),
        "findPlaneGroup" => find::<PlaneGroup>(a(0)),
        "findPointGroup" => find::<PlanePointGroup>(a(0)),
        "planeGroup" => only_group(a(0), name).map(plane_group),
        "pointGroup" => only_point_group(a(0), name).map(point_group),
        "planeGroups" => Ok(PlaneGroup::ALL.iter().map(|&g| plane_group(g)).collect()),
        "pointGroups" => Ok(PlanePointGroup::ALL
            .iter()
            .map(|&p| point_group(p))
            .collect()),
        "settings" => settings(a(0)),
        "symbol" => symbol(a(0), a(1)),
        "operations" => operations(a(0), a(1), Selection::All),
        "generators" => operations(a(0), a(1), Selection::Generators),
        "describeOperations" => describe_operations(a(0), a(1)),
        "wyckoffPositions" => wyckoff_positions(a(0), a(1)),
        "crystalForms" => crystal_forms(a(0), a(1)),
        // Points, directions and edges of a key.
        "siteSymmetry" | "orbit" | "wyckoffPosition" => site(name, a(0), a(1), a(2)),
        "wyckoffDistances" => wyckoff_distances(a(0), a(1), a(2)),
        "symmetryElements" => symmetry_elements(a(0), a(1)),
        "asymmetricUnit" => only_group(a(0), name).map(asymmetric_unit),
        // A caller's operations.
        "describeOperationsOf" => describe_operations_of(a(0), a(1)),
        "pointGroupOf" | "planeGroupOf" => identify(name, a(0), a(1)),
        "siteSymmetryOf" | "orbitOf" => site_of(name, a(0), a(1), a(2)),
        "residualOperationsOf" => residual_operations(a(0), a(1), a(2)),
        // The lattice.
        "cellRestrictions" => cell_restrictions(a(0)),
        "latticeFromParameters" => lattice_from_parameters(a(0)),
        "latticeParameters" => lattice(a(0)).map(|l| {
            let p = l.parameters();
            json!({ "a": p.a, "b": p.b, "gamma": p.gamma })
        }),
        "metricTensor" => lattice(a(0)).and_then(|l| Ok(json!(l.metric()?.rows()))),
        "reciprocalBasis" => lattice(a(0)).and_then(|l| Ok(json!(l.reciprocal()?.rows()))),
        "changeOfCoordinates" => change_of_coordinates(a(0), a(1), a(2)),
        _ => return None,
    })
}

/// The argument that holds the options of an export of `symcrys/plane`, and the keys it takes
/// (symcrys `checkOptions`).
pub fn options_of(name: &str) -> Option<(usize, &'static [&'static str])> {
    const TOLERANCE: &[&str] = &["tolerance"];
    Some(match name {
        "symbol" => (1, &["setting", "form"]),
        "operations" | "generators" | "describeOperations" | "wyckoffPositions"
        | "crystalForms" => (1, &["setting"]),
        "siteSymmetry" | "orbit" | "wyckoffPosition" => (2, &["setting", "tolerance"]),
        "wyckoffDistances" => (2, &["basis", "tolerance"]),
        "symmetryElements" => (1, &["box"]),
        "describeOperationsOf" | "pointGroupOf" | "planeGroupOf" => (1, TOLERANCE),
        "siteSymmetryOf" | "orbitOf" | "residualOperationsOf" | "changeOfCoordinates" => {
            (2, TOLERANCE)
        }
        _ => return None,
    })
}

// --- keys and settings ---------------------------------------------------------------------------

/// The key of a family of the plane a text names: read by the crate, and written back as the same
/// text (symcrys takes a key as it writes it, not another symbol of the group).
fn read_key<K: CatalogueKey + std::str::FromStr + ToString>(v: &Value) -> Option<K> {
    let t = v.as_str()?;
    let k: K = t.parse().ok()?;
    (k.to_string() == t).then_some(k)
}

fn group_key(v: &Value) -> Option<PlaneGroup> {
    read_key(v)
}

fn point_key(v: &Value) -> Option<PlanePointGroup> {
    read_key(v)
}

/// A key of either family.
#[derive(Clone, Copy)]
enum Key {
    Group(PlaneGroup),
    Point(PlanePointGroup),
}

/// The refusal of a value that is no key, as symcrys words it (`unknownKey`).
fn unknown(v: &Value, what: &str) -> Answer {
    refuse(format!("Unknown {what}: {}", js_json(v)))
}

/// The key of a plane group or a plane point group.
fn either(v: &Value) -> Result<Key, Answer> {
    group_key(v)
        .map(Key::Group)
        .or_else(|| point_key(v).map(Key::Point))
        .ok_or_else(|| unknown(v, "plane group or plane point group"))
}

/// The key of a plane group, for the export `who` that takes only one (symcrys `groupKey`).
fn only_group(v: &Value, who: &str) -> Result<PlaneGroup, Answer> {
    if let Some(g) = group_key(v) {
        return Ok(g);
    }
    if let Some(p) = point_key(v) {
        return Err(refuse(format!(
            "{who} takes the key of a plane group, not of the point group {p}"
        )));
    }
    Err(unknown(v, "plane group"))
}

/// The key of a plane point group, for the export `who` that takes only one (symcrys `pointKey`).
fn only_point_group(v: &Value, who: &str) -> Result<PlanePointGroup, Answer> {
    if let Some(p) = point_key(v) {
        return Ok(p);
    }
    if let Some(g) = group_key(v) {
        return Err(refuse(format!(
            "{who} takes the key of a plane point group; {g} is a plane group (planeGroup)"
        )));
    }
    Err(unknown(v, "plane point group"))
}

/// The setting of a key the option `setting` chooses: the default where it is absent, by its
/// 1-based index, or by a symbol, read by the crate as a setting of the same group. A value that
/// names no setting of the key is refused with symcrys's message (`settingOf`, `exact`).
fn setting_of<K>(k: K, options: &Value, what: &str, symbols: &str) -> Result<Setting<K>, Answer>
where
    K: CatalogueKey + std::fmt::Display + Settings,
    Setting<K>: std::str::FromStr,
{
    let none = |shown: String| refuse(format!("The {what} {k} has no setting {shown}"));
    match options.get("setting") {
        None => Ok(k.default_setting()),
        Some(Value::String(symbol)) => symbol
            .parse::<Setting<K>>()
            .ok()
            .filter(|s| s.key() == k)
            .ok_or_else(|| {
                refuse(format!(
                    "The {what} {k} has no setting {} ({symbols})",
                    js_json(&json!(symbol))
                ))
            }),
        Some(n) => match integer(n).ok().and_then(|i| usize::try_from(i).ok()) {
            Some(index) => k.setting(index).map_err(|e| match e {
                Error::UnknownSetting { .. } => none(js_json(n)),
                e => e.into(),
            }),
            None => Err(none(js_json(n))),
        },
    }
}

/// The settings of a key of the plane, as the catalogue gives them.
trait Settings: Sized {
    /// The default setting.
    fn default_setting(self) -> Setting<Self>;
    /// The setting with the 1-based index.
    fn setting(self, index: usize) -> symcrys_next::Result<Setting<Self>>;
}

impl Settings for PlaneGroup {
    fn default_setting(self) -> Setting<Self> {
        PlaneGroup::default_setting(self)
    }
    fn setting(self, index: usize) -> symcrys_next::Result<Setting<Self>> {
        PlaneGroup::setting(self, index)
    }
}

impl Settings for PlanePointGroup {
    fn default_setting(self) -> Setting<Self> {
        PlanePointGroup::default_setting(self)
    }
    fn setting(self, index: usize) -> symcrys_next::Result<Setting<Self>> {
        PlanePointGroup::setting(self, index)
    }
}

/// The setting of a plane group the options choose.
fn group_setting(g: PlaneGroup, options: &Value) -> Result<Setting<PlaneGroup>, Answer> {
    let s = g.default_setting();
    let symbols = format!(
        "its symbols: {}, {}",
        s.symbol(),
        s.full_symbol().replace(' ', "")
    );
    setting_of(g, options, "plane group", &symbols)
}

/// The setting of a plane point group the options choose.
fn point_setting(p: PlanePointGroup, options: &Value) -> Result<Setting<PlanePointGroup>, Answer> {
    let symbols = p
        .settings()
        .iter()
        .map(|s| s.symbol())
        .collect::<Vec<_>>()
        .join(", ");
    setting_of(
        p,
        options,
        "plane point group",
        &format!("settings: {symbols}"),
    )
}

// --- the catalogue -------------------------------------------------------------------------------

/// The group and setting a symbol names, `null` for a symbol of no group; anything but a string is
/// refused.
fn find<K>(symbol: &Value) -> Reply
where
    K: CatalogueKey + std::fmt::Display,
    Setting<K>: std::str::FromStr<Err = Error>,
{
    let Value::String(t) = symbol else {
        return Err(refuse(format!(
            "A symbol is a string, not {}",
            js_json(symbol)
        )));
    };
    match t.parse::<Setting<K>>() {
        Ok(s) => Ok(json!({ "key": s.key().to_string(), "setting": s.index() })),
        Err(Error::Parse { .. }) => Ok(Value::Null),
        Err(e) => Err(e.into()),
    }
}

/// The name symcrys gives a crystal system of the plane.
fn system_name(s: PlaneCrystalSystem) -> &'static str {
    match s {
        PlaneCrystalSystem::Oblique => "oblique",
        PlaneCrystalSystem::Rectangular => "rectangular",
        PlaneCrystalSystem::Square => "square",
        PlaneCrystalSystem::Hexagonal => "hexagonal",
    }
}

/// The crystal systems of the plane, in the order of ITA.
const SYSTEMS: [PlaneCrystalSystem; 4] = [
    PlaneCrystalSystem::Oblique,
    PlaneCrystalSystem::Rectangular,
    PlaneCrystalSystem::Square,
    PlaneCrystalSystem::Hexagonal,
];

/// A vector of rationals as numbers.
fn rational(v: &Vector<Rational, 2>) -> Value {
    json!(v.map(Rational::to_f64).components())
}

fn plane_group(g: PlaneGroup) -> Value {
    let point = g.point_group();
    json!({
        "key": g.to_string(),
        "number": g.number(),
        "pointGroup": point.key().to_string(),
        "pointGroupSetting": point.index(),
        "crystalSystem": system_name(g.crystal_system()),
        "bravaisLattice": g.bravais_lattice().to_string(),
        "pattersonSymmetry": g.patterson_symmetry().to_string(),
        "centringTranslations": g.centring_translations().iter().map(rational).collect::<Vec<_>>(),
        "originSiteSymmetry": g.origin_site_symmetry(),
    })
}

fn point_group(p: PlanePointGroup) -> Value {
    json!({
        "key": p.to_string(),
        "crystalSystem": system_name(p.crystal_system()),
        "order": p.order(),
        "laueClass": p.laue_class().to_string(),
    })
}

fn settings(k: &Value) -> Reply {
    let list = |index: usize, symbol: &str, default: bool| json!({ "index": index, "symbol": symbol, "isDefault": default });
    if let Some(g) = group_key(k) {
        return Ok(g
            .settings()
            .iter()
            .map(|s| list(s.index(), s.symbol(), s.is_default()))
            .collect());
    }
    Ok(only_point_group(k, "settings")?
        .settings()
        .iter()
        .map(|s| list(s.index(), s.symbol(), s.is_default()))
        .collect())
}

/// The symbol of a setting, short (the default, also for a form given as `null`) or full; the
/// form is read first, as symcrys reads it.
fn symbol(k: &Value, options: &Value) -> Reply {
    let full = match field(options, "form") {
        Value::Null => false,
        Value::String(f) if f == "short" => false,
        Value::String(f) if f == "full" => true,
        other => {
            return Err(refuse(format!(
                "Unknown symbol form: {} (short or full)",
                js_json(other)
            )));
        }
    };
    Ok(json!(match either(k)? {
        Key::Group(g) => {
            let s = group_setting(g, options)?;
            if full { s.full_symbol() } else { s.symbol() }
        }
        Key::Point(p) => {
            let s = point_setting(p, options)?;
            if full { s.full_symbol() } else { s.symbol() }
        }
    }))
}

#[derive(Clone, Copy)]
enum Selection {
    All,
    Generators,
}

/// Operations as symcrys writes them: the matrix W and the translation, zero for a plane point
/// group, whose operations have none.
fn operations(k: &Value, options: &Value, which: Selection) -> Reply {
    Ok(match either(k)? {
        Key::Group(g) => {
            let s = group_setting(g, options)?;
            let ops = match which {
                Selection::All => s.operations(),
                Selection::Generators => s.generators(),
            };
            ops.iter().map(affine_record).collect()
        }
        Key::Point(p) => {
            let s = point_setting(p, options)?;
            let ops = match which {
                Selection::All => s.operations(),
                Selection::Generators => s.generators(),
            };
            ops.iter()
                .map(|op| json!({ "matrix": op.linear_part().rows(), "translation": [0, 0] }))
                .collect()
        }
    })
}

fn affine_record(op: &AffineOp<2>) -> Value {
    json!({
        "matrix": op.linear_part().rows(),
        "translation": rational(op.translation_part()),
    })
}

// --- descriptions --------------------------------------------------------------------------------

fn affine_kind_name(kind: AffineOperationKind) -> Result<&'static str, Answer> {
    Ok(match kind {
        AffineOperationKind::Identity => "identity",
        AffineOperationKind::Translation => "translation",
        AffineOperationKind::Rotation => "rotation",
        AffineOperationKind::Reflection => "reflection",
        AffineOperationKind::GlideReflection => "glide-reflection",
        other => return Err(refuse(format!("no operation of the plane is a {other:?}"))),
    })
}

/// The description of an operation of the plane as symcrys writes it: the location of its symmetry
/// element as `point` (the constant of its coordinates) and `direction` (their column).
fn description(d: &AffineOperationDescription<2>) -> Result<Value, Answer> {
    let mut v = json!({ "kind": affine_kind_name(d.kind)?, "n": d.linear.n });
    if let Some(sense) = d.linear.sense {
        v["sense"] = json!(sense_name(sense));
    }
    if let Some(t) = d.translation {
        v["translation"] = rational(&t);
    }
    if let Some(location) = d.location {
        v["point"] = rational(&location.constant);
    }
    if let Some(direction) = d.line_direction() {
        v["direction"] = json!(direction.0);
    }
    if let Some(axis) = d.linear.axis {
        v["axis"] = json!({ "lattice": axis.0 });
    }
    if let Some(g) = d.glide {
        v["glide"] = rational(&g);
    }
    Ok(v)
}

/// The descriptions of a setting. A plane point group is described by the linear parts
/// (`Setting::describe_operations`); symcrys gives besides the location of each element, that of
/// the operation without translation (`AffineOp::describe`).
fn describe_operations(k: &Value, options: &Value) -> Reply {
    match either(k)? {
        Key::Group(g) => group_setting(g, options)?
            .describe_operations()
            .iter()
            .map(description)
            .collect(),
        Key::Point(p) => {
            let s = point_setting(p, options)?;
            s.operations()
                .iter()
                .zip(s.describe_operations())
                .map(|(op, d)| {
                    let located = op.to_affine().describe()?;
                    let mut v = json!({ "kind": kind_name(d.kind), "n": d.n });
                    if let Some(sense) = d.sense {
                        v["sense"] = json!(sense_name(sense));
                    }
                    if let Some(location) = located.location {
                        v["point"] = rational(&location.constant);
                    }
                    if let Some(direction) = located.line_direction() {
                        v["direction"] = json!(direction.0);
                    }
                    if let Some(axis) = d.axis {
                        v["axis"] = json!({ "lattice": axis.0 });
                    }
                    Ok(v)
                })
                .collect()
        }
    }
}

// --- Wyckoff positions and forms -----------------------------------------------------------------

fn affine_position(p: &AffineWyckoffPosition<2>) -> Value {
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    })
}

fn direction_position(p: &WyckoffPosition<2>) -> Value {
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "millerIndices": p.miller_indices().to_string(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    })
}

fn wyckoff_positions(k: &Value, options: &Value) -> Reply {
    Ok(match either(k)? {
        Key::Group(g) => group_setting(g, options)?
            .wyckoff_positions()
            .iter()
            .map(affine_position)
            .collect(),
        Key::Point(p) => point_setting(p, options)?
            .wyckoff_positions()
            .iter()
            .map(direction_position)
            .collect(),
    })
}

fn crystal_form(f: &CrystalForm<2>) -> Value {
    let mut v = json!({
        "letter": f.letter().to_string(),
        "multiplicity": f.multiplicity(),
        "siteSymmetry": f.site_symmetry(),
        "basic": f.is_basic(),
        "formType": f.form_type().to_string(),
        "millerIndices": f.miller_indices().to_string(),
    });
    if let Some(c) = f.condition() {
        v["condition"] = json!(c.to_string());
    }
    v
}

fn crystal_forms(k: &Value, options: &Value) -> Reply {
    let p = only_point_group(k, "crystalForms")?;
    Ok(point_setting(p, options)?
        .crystal_forms()
        .iter()
        .map(crystal_form)
        .collect())
}

// --- points, directions and edges ----------------------------------------------------------------

/// What a function of a site takes, by its one field: a point, a lattice direction `[uv]` or an
/// edge `(hk)`, the last two checked as symcrys checks them (`readInput`, `checkVector`).
enum SiteInput<'a> {
    Point(&'a Value),
    Uv(Vector2),
    Hk(Vector2),
}

/// The components of a direction or an edge, and whether one lies beyond symcrys's bound.
#[derive(Clone, Copy)]
struct Vector2 {
    components: [i64; 2],
    beyond: Option<&'static str>,
}

fn site_input<'a>(v: &'a Value, who: &str) -> Result<SiteInput<'a>, Answer> {
    let one = v
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.iter().next())
        .filter(|(k, _)| ["point", "uv", "hk"].contains(&k.as_str()));
    let Some((name, value)) = one else {
        return Err(refuse(format!(
            "{who} takes a point {{ point }} (lattice coordinates x, y), a lattice direction \
             {{ uv }} or an edge {{ hk }}, by one field, not {}",
            js_json(v)
        )));
    };
    if name == "point" {
        return Ok(SiteInput::Point(value));
    }
    let what = if name == "uv" {
        "A lattice direction [uv]"
    } else {
        "An edge (hk)"
    };
    let not_two = || {
        refuse(format!(
            "{what} is two integers, not both zero, not {}",
            js_json(value)
        ))
    };
    let components = super::integers::<2>(value).map_err(|_| not_two())?;
    if components
        .iter()
        .any(|x| x.unsigned_abs() > SAFE_INTEGER.unsigned_abs())
        || components == [0, 0]
    {
        return Err(not_two());
    }
    let beyond = components
        .iter()
        .any(|x| x.unsigned_abs() > MAX_INDEX.unsigned_abs())
        .then_some(what);
    let vector = Vector2 { components, beyond };
    Ok(if name == "uv" {
        SiteInput::Uv(vector)
    } else {
        SiteInput::Hk(vector)
    })
}

/// A point of the plane, two numbers (symcrys `checkPlanePoint`).
fn plane_point(v: &Value) -> Result<[f64; 2], Answer> {
    numbers::<2>(v).map_err(|_| {
        refuse(format!(
            "A point of the plane has two finite coordinates, not {}",
            js_json(v)
        ))
    })
}

fn point_site(s: &AffineSiteSymmetry<2, Vector<f64, 2>>) -> Value {
    json!({
        "operations": s.operations,
        "point": s.point.components(),
        "multiplicity": s.multiplicity,
        "general": s.general,
    })
}

fn direction_site(s: &SiteSymmetry) -> Value {
    json!({
        "operations": s.operations,
        "multiplicity": s.multiplicity,
        "general": s.general,
    })
}

fn point_orbit(orbit: &[OrbitEntry<Vector<f64, 2>>]) -> Value {
    orbit
        .iter()
        .map(|e| json!({ "point": e.image.components(), "operations": e.operations }))
        .collect()
}

fn vector_orbit<D>(
    orbit: &[OrbitEntry<D>],
    name: &str,
    components: impl Fn(&D) -> [i64; 2],
) -> Value {
    orbit
        .iter()
        .map(|e| {
            let mut v = Map::new();
            v.insert(name.into(), json!(components(&e.image)));
            v.insert("operations".into(), json!(e.operations));
            Value::Object(v)
        })
        .collect()
}

/// The answer for a direction or an edge with a component beyond symcrys's bound: the recorded
/// deviation where the crate answers, symcrys's refusal where it does not.
fn beyond_index(reply: &Reply, input: &Value, what: &str) -> Reply {
    match reply {
        Ok(_) => Err(Answer::Deviation(deviation::DIRECTIONS)),
        Err(_) => Err(refuse(format!(
            "{what} has components of at most {MAX_INDEX} in magnitude, so that its images are \
             exact, not {}",
            js_json(input)
        ))),
    }
}

/// Whether a point in floating point lies, for a position of the setting, within rounding of the
/// tolerance: there the crate's exact decision and symcrys's in doubles can differ. The distances
/// are the crate's, per coordinate, as the tolerance measures them.
fn at_the_boundary(s: Setting<PlaneGroup>, x: [f64; 2], t: Tolerance<Points>) -> bool {
    let rounding = 8.0 * f64::EPSILON * (1.0 + x[0].abs().max(x[1].abs()));
    s.wyckoff_distances(Vector::new(x)).is_ok_and(|distances| {
        distances
            .iter()
            .any(|d| (d.distance - t.value()).abs() <= rounding)
    })
}

/// `siteSymmetry`, `orbit` and `wyckoffPosition` of a key: of a point under a plane group, of a
/// direction or an edge under a plane point group, checked in symcrys's order (`readKeyInput`).
fn site(who: &str, k: &Value, input: &Value, options: &Value) -> Reply {
    let input = site_input(input, who)?;
    let key = match (group_key(k), point_key(k), &input) {
        (Some(_), _, SiteInput::Uv(_) | SiteInput::Hk(_)) => {
            let field = if matches!(input, SiteInput::Uv(_)) {
                "uv"
            } else {
                "hk"
            };
            return Err(refuse(format!(
                "{who} of a plane group takes a point {{ point }}, not {{ {field} }} (that is for \
                 a plane point group)"
            )));
        }
        (_, Some(_), SiteInput::Point(_)) => {
            return Err(refuse(format!(
                "{who} of a plane point group takes a lattice direction {{ uv }} or an edge \
                 {{ hk }}, not a point (that is for a plane group)"
            )));
        }
        (Some(g), _, _) => Key::Group(g),
        (_, Some(p), _) => Key::Point(p),
        _ => return Err(unknown(k, "plane group or plane point group")),
    };
    match (key, input) {
        (Key::Group(g), SiteInput::Point(p)) => {
            let t: Tolerance<Points> = tolerance(options)?;
            let s = group_setting(g, options)?;
            let x = plane_point(p)?;
            let point = Vector::new(x);
            let reply = match who {
                "siteSymmetry" => s.site_symmetry_with(point, t).map(|c| point_site(&c)),
                "orbit" => s.orbit_with(point, t).map(|o| point_orbit(&o)),
                _ => s.wyckoff_position_with(point, t).map(affine_position),
            };
            let reply = reply.map_err(Answer::from)?;
            if x.iter().any(|c| c.abs() > MAX_COORDINATE) || at_the_boundary(s, x, t) {
                return Err(Answer::Deviation(deviation::POINTS));
            }
            Ok(reply)
        }
        (Key::Point(p), SiteInput::Uv(d)) => {
            let _: Tolerance<Directions> = tolerance(options)?;
            let s = point_setting(p, options)?;
            let u = Uvw(d.components);
            let reply = match who {
                "siteSymmetry" => s.site_symmetry(u).map(|c| direction_site(&c)),
                "orbit" => s.orbit(u).map(|o| vector_orbit(&o, "uv", |u| u.0)),
                _ => s.wyckoff_position(u).map(direction_position),
            }
            .map_err(Answer::from);
            match d.beyond {
                Some(what) => beyond_index(&reply, &json!(d.components), what),
                None => reply,
            }
        }
        (Key::Point(p), SiteInput::Hk(d)) => {
            let _: Tolerance<Directions> = tolerance(options)?;
            let s = point_setting(p, options)?;
            let h = Hkl(d.components);
            let reply = match who {
                "siteSymmetry" => s.site_symmetry(h).map(|c| direction_site(&c)),
                "orbit" => s.orbit(h).map(|o| vector_orbit(&o, "hk", |h| h.0)),
                _ => s.wyckoff_position(h).map(direction_position),
            }
            .map_err(Answer::from);
            match d.beyond {
                Some(what) => beyond_index(&reply, &json!(d.components), what),
                None => reply,
            }
        }
        _ => unreachable!("the kind of input is checked against the key above"),
    }
}

// --- Wyckoff distances ---------------------------------------------------------------------------

/// A basis of the plane, its columns a and b, refused as symcrys refuses one that is no 2 × 2
/// matrix of numbers (`planeBasisColumns`); a singular one is refused by the crate.
fn basis(v: &Value, who: &str) -> Result<Lattice<2>, Answer> {
    let m = matrix::<2>(v).map_err(|_| {
        refuse(format!(
            "{who}: the basis must be a 2 × 2 matrix of finite numbers, not {}",
            js_json(v)
        ))
    })?;
    Lattice::new(m).map_err(|e| match e {
        Error::Singular { .. } => refuse(format!("{who}: singular basis {}", js_json(v))),
        e => e.into(),
    })
}

fn distance_record(d: &WyckoffDistance<Vector<f64, 2>, f64>) -> Value {
    let mut v = affine_position(d.position);
    v["point"] = json!(d.point.components());
    v["distance"] = json!(d.distance);
    v
}

/// The distance per coordinate of two points modulo the lattice, the larger of the two coordinate
/// differences to the nearest translate, as the crate measures a distance without a basis.
fn apart(p: &Vector<Rational, 2>, q: &Vector<Rational, 2>) -> symcrys_next::Result<Rational> {
    let mut largest = Rational::ZERO;
    for k in 0..2 {
        let f = p[k].checked_sub(q[k])?.fract();
        largest = largest.max(f.min(Rational::ONE.checked_sub(f)?));
    }
    Ok(largest)
}

/// Whether two points of a position are exactly equally near the given point x, measured per
/// coordinate: an operation of the site symmetry of x maps the point of a position the crate names
/// onto another point of the position, modulo the lattice, as near to x. symcrys names one of
/// them by the order of its loops, the crate the least. Points, distances and images are the
/// crate's, exact.
fn tie(s: Setting<PlaneGroup>, x: [f64; 2]) -> symcrys_next::Result<bool> {
    let q = Vector::new([Rational::from_f64(x[0])?, Rational::from_f64(x[1])?]);
    let site = s.site_symmetry(q)?;
    for d in s.wyckoff_distances(q)? {
        for &i in &site.operations {
            let image = s.operations()[i].point(&d.point)?;
            let other = image.map(Rational::fract) != d.point.map(Rational::fract);
            if other && apart(&q, &image)? == d.distance {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether symcrys's reduction of the basis in doubles (Lagrange and Gauss) needs in its first
/// step a multiple of the shorter edge beyond 2⁵³, a·b/(a·a) from the crate's metric: symcrys
/// refuses such a basis as too oblique.
fn too_oblique(l: &Lattice<2>) -> bool {
    l.metric().is_ok_and(|g| {
        let g = g.rows();
        let shorter = g[0][0].min(g[1][1]);
        (g[0][1] / shorter).abs() >= 2f64.powi(53)
    })
}

fn wyckoff_distances(k: &Value, input: &Value, options: &Value) -> Reply {
    const WHO: &str = "wyckoffDistances";
    let g = only_group(k, WHO)?;
    let t: Tolerance<Metric> = tolerance(options)?;
    let s = g.default_setting();
    let mut with = WyckoffDistanceOptions::default().tolerance(t);
    let mut oblique = false;
    if let Some(b) = options.get("basis") {
        let l = basis(b, WHO)?;
        oblique = too_oblique(&l);
        with = with.basis(l);
    }
    let point = match input.as_object() {
        Some(o) if o.len() == 1 && o.contains_key("point") => &o["point"],
        _ => {
            return Err(refuse(format!(
                "{WHO} takes a point by its field point (lattice coordinates x, y), not {}",
                js_json(input)
            )));
        }
    };
    // The basis is checked against the group before the point, as symcrys checks it: where the
    // point is refused, the crate is asked at the origin first.
    let x = match plane_point(point) {
        Ok(x) => x,
        Err(refusal) => {
            s.wyckoff_distances_with(Vector::zero(), &with)
                .map_err(|e| kept(e, g, s, options, t))?;
            return Err(refusal);
        }
    };
    let distances = s
        .wyckoff_distances_with(Vector::new(x), &with)
        .map_err(|e| kept(e, g, s, options, t))?;
    // A tie is decided per coordinate; with a basis the distances are Euclidean.
    let tied = options.get("basis").is_none() && tie(s, x).unwrap_or(false);
    if oblique || tied || x.iter().any(|c| c.abs() > MAX_COORDINATE) {
        return Err(Answer::Deviation(deviation::DISTANCES));
    }
    Ok(distances.iter().map(distance_record).collect())
}

/// A basis whose metric an operation of the group does not keep, with symcrys's message; any
/// other refusal as it is.
fn kept(
    e: Error,
    g: PlaneGroup,
    s: Setting<PlaneGroup>,
    options: &Value,
    t: Tolerance<Metric>,
) -> Answer {
    const WHO: &str = "wyckoffDistances";
    match e {
        Error::MetricNotKept { index, .. } => {
            let system = system_name(g.crystal_system());
            refuse(format!(
                "{WHO}: the basis {} contradicts the cell restrictions of {g} ({system}; \
                 cellRestrictions('{system}')): the operation {} of the group does not keep its \
                 metric within the tolerance {}; pass a basis of the conventional cell",
                js_json(field(options, "basis")),
                js_json(&json!(s.operations()[index].linear_part().rows())),
                js_number(t.value()),
            ))
        }
        e => e.into(),
    }
}

// --- symmetry elements and the asymmetric unit ---------------------------------------------------

fn elements(e: &PlaneSymmetryElements) -> Value {
    json!({
        "rotationPoints": e
            .rotation_points
            .iter()
            .map(|p| json!({ "n": p.n, "point": rational(&p.point) }))
            .collect::<Vec<_>>(),
        "lines": e
            .lines
            .iter()
            .map(|l| json!({
                "kind": if l.kind == LineKind::Mirror { "mirror" } else { "glide" },
                "direction": l.direction().0,
                "axis": { "lattice": l.normal.0 },
                "glide": rational(&l.glide.unwrap_or(Vector::zero())),
                "point": rational(&l.point()),
            }))
            .collect::<Vec<_>>(),
    })
}

/// The symmetry elements modulo the lattice, or those that meet a box: its corners in floating
/// point read as the fractions they are.
fn symmetry_elements(k: &Value, options: &Value) -> Reply {
    let g = only_group(k, "symmetryElements")?;
    let s = g.default_setting();
    let Some(b) = options.get("box") else {
        return Ok(elements(s.symmetry_elements()));
    };
    let not_a_box = || {
        refuse(format!(
            "A box is two corners [[x0, y0], [x1, y1]] with x0 <= x1 and y0 <= y1, not {}",
            js_json(b)
        ))
    };
    let corners = matrix::<2>(b).map_err(|_| not_a_box())?;
    let corner = |c: [f64; 2]| -> Result<Vector<Rational, 2>, Answer> {
        Ok(Vector::new([
            Rational::from_f64(c[0])?,
            Rational::from_f64(c[1])?,
        ]))
    };
    match s.symmetry_elements_in(corner(corners[0])?, corner(corners[1])?) {
        Ok(e) => Ok(elements(&e)),
        Err(Error::InvalidInput { .. }) => Err(not_a_box()),
        Err(Error::ElementsExceeded { .. }) => Err(Answer::Deviation(deviation::ELEMENTS)),
        Err(e) => Err(e.into()),
    }
}

fn asymmetric_unit(g: PlaneGroup) -> Value {
    let unit = g.default_setting().asymmetric_unit();
    json!({
        "inequalities": unit
            .inequalities()
            .iter()
            .map(|e| json!([e.coefficients[0], e.coefficients[1], e.bound]))
            .collect::<Vec<_>>(),
        "vertices": unit.vertices().iter().map(rational).collect::<Vec<_>>(),
        "edges": unit.edges(),
    })
}

// --- a caller's operations -----------------------------------------------------------------------

/// The fields of an operation record of the plane.
const OPERATION_FIELDS: [&str; 2] = ["matrix", "translation"];

/// Whether another fraction of denominator at most 12 than the translation `x` lies within `t`
/// of it, so that symcrys refuses it as ambiguous (`nearestFraction`).
fn ambiguous(x: Rational, t: f64) -> bool {
    (1..=TRANSLATION_DENOMINATOR).any(|q| {
        let Ok(scaled) = Rational::integer(q).and_then(|q| x.checked_mul(q)) else {
            return false;
        };
        // |x·q − p| < t·q < 2 for a fraction p/q within t of x.
        let p0 = scaled.floor();
        [
            p0.checked_sub(1),
            Some(p0),
            p0.checked_add(1),
            p0.checked_add(2),
        ]
        .into_iter()
        .flatten()
        .any(|p| {
            Rational::new(p, q)
                .is_ok_and(|f| f != x && f.checked_sub(x).is_ok_and(|d| d.abs().to_f64() < t))
        })
    })
}

/// A caller's operation `{ matrix, translation }`, read exactly: W of integers, w the fraction its
/// number is. Where symcrys reads another operation or refuses one the crate takes (an entry of W
/// within `t` of an integer; a translation that is no fraction of denominator at most 12, which
/// symcrys sets to the nearest one or refuses, or one within `t` of another such fraction), the
/// answer is the recorded deviation.
fn caller_operation(o: &Value, i: usize, who: &str, t: f64) -> Result<AffineOp<2>, Answer> {
    check_fields(o, &OPERATION_FIELDS, &format!("{who}: operation {i}"))?;
    let (Ok(m), Ok(w)) = (
        matrix::<2>(field(o, "matrix")),
        numbers::<2>(field(o, "translation")),
    ) else {
        return Err(refuse(format!(
            "Not an operation of the plane {{ matrix (2 × 2), translation (2) }}: {}",
            js_json(o)
        )));
    };
    if m.iter().flatten().any(|x| (x - x.round()).abs() >= t) {
        return Err(refuse(format!(
            "The matrix of a plane operation has integer entries, not {}",
            js_json(field(o, "matrix"))
        )));
    }
    let Ok(m) = integer_matrix::<2>(field(o, "matrix")) else {
        return Err(Answer::Deviation(deviation::CALLER));
    };
    // A number whose exact value does not fit is no fraction of denominator at most 12 either.
    let exact = |x: f64| Rational::from_f64(x).map_err(|_| Answer::Deviation(deviation::CALLER));
    let w = [exact(w[0])?, exact(w[1])?];
    if w.iter()
        .any(|&x| x.denom() > TRANSLATION_DENOMINATOR || ambiguous(x, t))
    {
        return Err(Answer::Deviation(deviation::CALLER));
    }
    Ok(AffineOp::new(Matrix::new(m), Vector::new(w), NonMagnetic)?)
}

/// A caller's list of operations of the plane, read with the tolerance `t`.
fn caller_operations(v: &Value, who: &str, t: f64) -> Result<Vec<AffineOp<2>>, Answer> {
    let Value::Array(records) = v else {
        return Err(refuse(format!(
            "{who} takes a list of operations {{ matrix, translation }}, not {}",
            js_json(v)
        )));
    };
    records
        .iter()
        .enumerate()
        .map(|(i, o)| caller_operation(o, i, who, t))
        .collect()
}

/// Each operation described, in the caller's order (`AffineOp::describe`).
fn describe_operations_of(ops: &Value, options: &Value) -> Reply {
    let t: Tolerance<Operations> = tolerance(options)?;
    if !ops.is_array() {
        return Err(refuse(
            "describeOperationsOf takes a list of operations { matrix, translation }",
        ));
    }
    caller_operations(ops, "describeOperationsOf", t.value())?
        .iter()
        .map(|op| description(&op.describe()?))
        .collect()
}

/// The point group or the plane group of a caller's operations: key and setting.
fn identify(who: &str, ops: &Value, options: &Value) -> Reply {
    let t: Tolerance<Operations> = tolerance(options)?;
    let group = AffineGroup::new(&caller_operations(ops, who, t.value())?)?;
    let (key, setting) = if who == "pointGroupOf" {
        let found = group.point_group();
        (found.key().to_string(), found.setting().map(Setting::index))
    } else {
        let found = group.plane_group().map_err(|e| conventional(e, &group))?;
        (found.key().to_string(), found.setting().map(Setting::index))
    };
    let mut v = json!({ "key": key });
    if let Some(index) = setting {
        v["setting"] = json!(index);
    }
    Ok(v)
}

/// Operations in no conventional cell, with symcrys's message: the translation besides the integer
/// translations as a coordinate doublet, or the point group of the linear parts; any other refusal
/// as it is.
fn conventional(e: Error, group: &AffineGroup<2>) -> Answer {
    let tail = "give them in a conventional cell of their lattice";
    match e {
        Error::NotConventional(ConventionalDefect::Translation { index }) => {
            let t = Coordinates {
                linear: Matrix::identity(),
                constant: *group.reduced_operations()[index].translation_part(),
            };
            refuse(format!(
                "The operations hold the translation {t} besides the integer translations: {tail}"
            ))
        }
        Error::NotConventional(ConventionalDefect::LinearParts) => refuse(format!(
            "The linear parts of the operations are those of the plane point group {}, but in no \
             conventional cell: give the operations in a conventional cell of their lattice",
            group.point_group().key()
        )),
        e => e.into(),
    }
}

/// `siteSymmetryOf` and `orbitOf`: of a point, a direction or an edge under the group of a
/// caller's whole list, its operations read within `EPSILON` and the point within the tolerance of
/// the options. The empty list, and a list that is not the whole group, which the crate closes,
/// are the recorded deviation.
fn site_of(who: &str, ops: &Value, input: &Value, options: &Value) -> Reply {
    let input = site_input(input, who)?;
    let points: Option<Tolerance<Points>> = match input {
        SiteInput::Point(_) => Some(tolerance(options)?),
        SiteInput::Uv(_) | SiteInput::Hk(_) => {
            let _: Tolerance<Directions> = tolerance(options)?;
            None
        }
    };
    let operations = caller_operations(ops, who, symcrys_next::EPSILON)?;
    if operations.is_empty() {
        if let SiteInput::Point(p) = input {
            plane_point(p)?;
        }
        return Err(Answer::Deviation(deviation::CALLER));
    }
    let group = AffineGroup::new(&operations)?;
    if !group.is_complete() {
        return Err(Answer::Deviation(deviation::CALLER));
    }
    let orbit = who == "orbitOf";
    Ok(match input {
        SiteInput::Point(p) => {
            let x = Vector::new(plane_point(p)?);
            let t = points.expect("a tolerance of a point");
            if orbit {
                point_orbit(&group.orbit_with(x, t)?)
            } else {
                point_site(&group.site_symmetry_with(x, t)?)
            }
        }
        SiteInput::Uv(d) => {
            let u = Uvw(d.components);
            if orbit {
                vector_orbit(&group.orbit(u)?, "uv", |u| u.0)
            } else {
                direction_site(&group.site_symmetry(u)?)
            }
        }
        SiteInput::Hk(d) => {
            let h = Hkl(d.components);
            if orbit {
                vector_orbit(&group.orbit(h)?, "hk", |h| h.0)
            } else {
                direction_site(&group.site_symmetry(h)?)
            }
        }
    })
}

/// The operations a lattice keeps: the indices the crate gives, and the caller's records at them,
/// the basis, the records and their time reversal checked first, as symcrys checks them
/// (`planeResidualOperations`).
fn residual_operations(ops: &Value, b: &Value, options: &Value) -> Reply {
    const WHO: &str = "residualOperationsOf";
    let t: Tolerance<Metric> = tolerance(options)?;
    let lattice = basis(b, WHO)?;
    let Value::Array(records) = ops else {
        return Err(refuse(format!("{WHO}: operations must be a list")));
    };
    let matrices = records
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let m = field(o, "matrix");
            if matrix::<2>(m).is_err() {
                return Err(refuse(format!(
                    "{WHO}: operation {i} has no 2 × 2 matrix of finite numbers"
                )));
            }
            let w = integer_matrix::<2>(m).map_err(|_| {
                refuse(format!(
                    "{WHO}: the matrix of operation {i} is not an integer matrix in the lattice \
                     basis: {}",
                    js_json(m)
                ))
            })?;
            match o.get("timeReversal") {
                None | Some(Value::Bool(false)) => Ok(w),
                Some(other) => Err(refuse(format!(
                    "{WHO}: operation {i} has timeReversal {}; the plane has no time reversal \
                     (leave timeReversal out or set it false)",
                    js_json(other)
                ))),
            }
        })
        .collect::<Result<Vec<_>, Answer>>()?;
    let operations = matrices
        .into_iter()
        .enumerate()
        .map(|(i, w)| {
            PointOp::new(Matrix::new(w), (), NonMagnetic).map_err(|e| match e {
                Error::NotUnimodular { determinant } => refuse(format!(
                    "{WHO}: the matrix of operation {i} has the determinant {determinant}, not \
                     ±1: it is no operation of a lattice: {}",
                    js_json(field(&records[i], "matrix"))
                )),
                e => e.into(),
            })
        })
        .collect::<Result<Vec<PointOp<2>>, Answer>>()?;
    let indices = residual_operations_of(&operations, &lattice, t)?;
    Ok(json!({
        "operations": indices.iter().map(|&i| records[i].clone()).collect::<Vec<_>>(),
        "indices": indices,
    }))
}

// --- the lattice ---------------------------------------------------------------------------------

/// The name symcrys gives a cell parameter.
fn parameter_name(p: CellParameter) -> &'static str {
    match p {
        CellParameter::A => "a",
        CellParameter::B => "b",
        CellParameter::C => "c",
        CellParameter::Alpha => "alpha",
        CellParameter::Beta => "beta",
        CellParameter::Gamma => "gamma",
    }
}

fn angle_name(a: CellAngle) -> &'static str {
    parameter_name(CellParameter::from(a))
}

fn cell_restrictions(system: &Value) -> Reply {
    let Some(s) = SYSTEMS
        .into_iter()
        .find(|&s| system.as_str() == Some(system_name(s)))
    else {
        return Err(refuse(format!(
            "Unknown crystal system of the plane: {} ({})",
            js_json(system),
            SYSTEMS.map(system_name).join(", ")
        )));
    };
    let r = s.cell_restrictions();
    let names = |ps: &[CellParameter]| ps.iter().map(|&p| parameter_name(p)).collect::<Vec<_>>();
    Ok(json!({
        "parameters": names(&r.parameters),
        "equal": r.equal.iter().map(|set| names(set)).collect::<Vec<_>>(),
        "angles": r
            .fixed_angles
            .iter()
            .map(|&(a, degrees)| (angle_name(a).to_string(), json!(degrees)))
            .collect::<Map<String, Value>>(),
        "nonAcute": r.non_acute.iter().map(|&a| angle_name(a)).collect::<Vec<_>>(),
    }))
}

fn lattice_from_parameters(p: &Value) -> Reply {
    check_fields(
        p,
        &["a", "b", "gamma"],
        "latticeFromParameters: the record of the parameters",
    )?;
    let n = |name: &str| number(field(p, name));
    let cell = PlaneCellParameters {
        a: n("a")?,
        b: n("b")?,
        gamma: n("gamma")?,
    };
    Ok(json!(cell.lattice()?.basis().rows()))
}

fn lattice(v: &Value) -> Result<Lattice<2>, Answer> {
    Ok(Lattice::new(matrix::<2>(v)?)?)
}

/// A quantity changed in floating point.
type Map2 = fn(&CoordinateChange<2>, &Vector<f64, 2>) -> symcrys_next::Result<Vector<f64, 2>>;

/// A change of coordinates of the plane and the quantities it changes: the inverse, and each kind
/// of quantity given, the operations exactly.
fn change_of_coordinates(transformation: &Value, quantities: &Value, options: &Value) -> Reply {
    const WHO: &str = "changeOfCoordinates";
    const QUANTITIES: [&str; 5] = ["points", "directions", "planes", "metric", "operations"];
    let t: Tolerance<Operations> = tolerance(options)?;
    if let Some(k) = unknown_fields(transformation, &["linearPart", "originShift"]).first() {
        return Err(refuse(format!(
            "{WHO}: unknown field {k} of the transformation (linearPart, originShift)"
        )));
    }
    if let Some(k) = unknown_fields(quantities, &QUANTITIES).first() {
        return Err(refuse(format!(
            "{WHO}: unknown quantity {k} ({})",
            QUANTITIES.join(", ")
        )));
    }
    let linear = Matrix::new(matrix::<2>(field(transformation, "linearPart"))?);
    let shift = match field(transformation, "originShift") {
        Value::Null => [0.0; 2],
        v => numbers(v)?,
    };
    let change = CoordinateChange::from_f64(&linear, &Vector::new(shift), t)?;
    let back = change.inverse()?;
    let mut out = json!({
        "inverse": {
            "linearPart": back.linear_part().map(Rational::to_f64).rows(),
            "originShift": back.origin_shift().to_f64().components(),
        },
    });
    let maps: [(&str, Map2); 3] = [
        ("points", CoordinateChange::point_f64),
        ("directions", CoordinateChange::direction_f64),
        ("planes", CoordinateChange::plane_f64),
    ];
    for (name, map) in maps {
        if let Value::Array(given) = field(quantities, name) {
            out[name] = given
                .iter()
                .map(|x| Ok(json!(map(&change, &Vector::new(numbers(x)?))?.components())))
                .collect::<Result<Value, Answer>>()?;
        }
    }
    if let g @ Value::Array(_) = field(quantities, "metric") {
        out["metric"] = json!(change.metric(&Matrix::new(matrix::<2>(g)?))?.rows());
    }
    if let Value::Array(ops) = field(quantities, "operations") {
        out["operations"] = ops
            .iter()
            .enumerate()
            .map(|(n, o)| {
                check_fields(o, &OPERATION_FIELDS, &format!("{WHO}: operation {n}"))?;
                let w = match field(o, "translation") {
                    Value::Null => [0.0; 2],
                    v => numbers(v)?,
                };
                let op = AffineOp::new(
                    Matrix::new(operation_matrix(field(o, "matrix"), t.value())?),
                    Vector::new([Rational::from_f64(w[0])?, Rational::from_f64(w[1])?]),
                    NonMagnetic,
                )
                .map_err(|e| unimodular(e, WHO, n, field(o, "matrix")))?;
                let changed = op.transformed(&change)?;
                Ok(json!({
                    "matrix": changed.linear_part().rows(),
                    "translation": rational(changed.translation_part()),
                }))
            })
            .collect::<Result<Value, Answer>>()?;
    }
    Ok(out)
}

/// The integer matrix W of an operation record of the plane. Entries within the tolerance of
/// integers, which symcrys reads as those integers, are the recorded deviation: the crate takes W
/// as integers.
fn operation_matrix(v: &Value, t: f64) -> Result<[[i64; 2]; 2], Answer> {
    integer_matrix::<2>(v).map_err(|refusal| match matrix::<2>(v) {
        Ok(m) if m.iter().flatten().all(|x| (x - x.round()).abs() < t) => {
            Answer::Deviation(deviation::OPERATION)
        }
        _ => refusal,
    })
}

/// The message symcrys gives where the crate refuses a call of `symcrys/plane`: formatted from the
/// data of the error and the arguments of the call, numbers as JavaScript writes them; the others
/// as for `symcrys`.
pub fn message(name: &str, args: Option<&[Value]>, error: &Error) -> String {
    let a = |i| arg(args, i);
    match (name, error) {
        (
            "changeOfCoordinates",
            Error::NotRational {
                entry,
                tolerance,
                largest_denominator,
            },
        ) => format!(
            "changeOfCoordinates: the linear part P is not rational within the tolerance {}: its \
             entry {} is no fraction with a denominator of at most {largest_denominator}. P is a \
             change of basis between lattice bases (entries such as 1, 1/2, 1/3)",
            js_number(*tolerance),
            js_number(*entry),
        ),
        ("changeOfCoordinates", Error::Singular { .. }) => {
            "changeOfCoordinates: the linear part P is singular (det P = 0)".into()
        }
        ("metricTensor" | "reciprocalBasis" | "latticeParameters", Error::Singular { .. }) => {
            format!("{name}: singular basis {}", js_json(a(0)))
        }
        (_, Error::InvalidTolerance { value, bound, .. }) => format!(
            "The tolerance must be a number above 0 and below {}, not {}",
            js_number(*bound),
            js_number(*value)
        ),
        _ => super::symcrys::message(name, args, error),
    }
}

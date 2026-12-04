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
    AffineWyckoffPosition, CatalogueKey, CellAngle, CellParameter, ConventionalDefect, Coordinates,
    CrystalForm, Directions, Error, Hkl, Lattice, Matrix, Metric, NonMagnetic, Operations,
    OrbitEntry, PointOp, Points, Rational, Setting, SiteSymmetry, Tolerance, Uvw, Vector,
    WyckoffPosition, residual_operations_of,
};

use super::symcrys::{kind_name, sense_name};
use super::{
    Answer, Reply, SAFE_INTEGER, arg, check_fields, field, integer, integer_matrix, js_json,
    js_number, matrix, number, numbers, refuse, tolerance,
};

/// The first words of the entries of `tests/pins/DEVIATIONS.md` that the layer answers with.
pub mod deviation {
    /// The setting of a plane group named by a symbol.
    pub const SETTING: &str = "The setting of a plane group named by a symbol";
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

/// The binary exponent of the largest ratio of the edges of a basis symcrys takes for the Wyckoff
/// distances (2²⁰⁰⁰).
const EDGE_RATIO_EXPONENT: f64 = 2000.0;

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
        "changeOfCoordinates" => super::change_of_coordinates::<2, NonMagnetic>(
            args,
            &OPERATION_FIELDS,
            &|_, _| Ok(NonMagnetic),
            false,
        ),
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

/// The setting of a plane group the options choose. symcrys takes as a symbol of it only its key
/// and its full symbol, spaces left out; another symbol the crate reads as the group (a short
/// symbol of 1952, `pmg`) is the recorded deviation.
fn group_setting(g: PlaneGroup, options: &Value) -> Result<Setting<PlaneGroup>, Answer> {
    let s = g.default_setting();
    let full = s.full_symbol().replace(' ', "");
    let symbols = format!("its symbols: {}, {full}", s.symbol());
    let found = setting_of(g, options, "plane group", &symbols)?;
    if let Some(Value::String(symbol)) = options.get("setting") {
        let compact: String = symbol.split_whitespace().collect();
        if compact != s.symbol() && compact != full {
            return Err(Answer::Deviation(deviation::SETTING));
        }
    }
    Ok(found)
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
    if components.iter().any(|x| x.unsigned_abs() >= 1 << 53) || components == [0, 0] {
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
/// deviation `entry` where the crate answers, symcrys's refusal where it does not.
fn beyond_index(reply: &Reply, input: &Value, what: &str, entry: &'static str) -> Reply {
    match reply {
        Ok(_) => Err(Answer::Deviation(entry)),
        Err(_) => Err(refuse(format!(
            "{what} has components of at most {MAX_INDEX} in magnitude, so that its images are \
             exact, not {}",
            js_json(input)
        ))),
    }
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
            if x.iter().any(|c| c.abs() > MAX_COORDINATE) {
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
                Some(what) => {
                    beyond_index(&reply, &json!(d.components), what, deviation::DIRECTIONS)
                }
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
                Some(what) => {
                    beyond_index(&reply, &json!(d.components), what, deviation::DIRECTIONS)
                }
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

/// The Wyckoff distances, checked in symcrys's order: the key, the tolerance, the basis (its
/// shape, the ratio of its edges, its metric against the group), then the point.
fn wyckoff_distances(k: &Value, input: &Value, options: &Value) -> Reply {
    const WHO: &str = "wyckoffDistances";
    let g = only_group(k, WHO)?;
    let t: Tolerance<Metric> = tolerance(options)?;
    let s = g.default_setting();
    let mut with = WyckoffDistanceOptions::default().tolerance(t);
    if let Some(b) = options.get("basis") {
        let l = basis(b, WHO)?;
        // symcrys refuses edges that differ by a factor beyond 2²⁰⁰⁰ where the group has a
        // position besides the general one; the crate takes any.
        let p = l.parameters();
        if (p.a.log2() - p.b.log2()).abs() > EDGE_RATIO_EXPONENT && s.wyckoff_positions().len() > 1
        {
            return Err(Answer::Deviation(deviation::DISTANCES));
        }
        with = with.basis(l);
        s.wyckoff_distances_with(Vector::zero(), &with)
            .map_err(|e| kept(e, g, s, options, t))?;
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
    let x = plane_point(point)?;
    let distances = s
        .wyckoff_distances_with(Vector::new(x), &with)
        .map_err(|e| kept(e, g, s, options, t))?;
    if x.iter().any(|c| c.abs() > MAX_COORDINATE) {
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

/// The largest number of rotation points, and of lines, symcrys lists in a box (`MAX_ELEMENTS`).
const MAX_ELEMENTS: f64 = 1e6;

/// The step between the translates of a line along `d` in the value `−d_y·x + d_x·y`: 1, or the
/// least positive shift a centring translation makes (symcrys `lineStep`).
fn line_step(d: [i64; 2], centrings: &[Vector<Rational, 2>]) -> Rational {
    let mut step = Rational::ONE;
    for t in centrings {
        let shift = Rational::integer(-d[1])
            .and_then(|a| a.checked_mul(t[0]))
            .and_then(|a| Rational::integer(d[0])?.checked_mul(t[1])?.checked_add(a))
            .map(Rational::fract);
        if let Ok(shift) = shift
            && !shift.is_zero()
            && shift < step
        {
            step = shift;
        }
    }
    step
}

/// Whether symcrys refuses a box of the elements of a plane group before it lists them, by its
/// estimates (`planeElementsInBox`) or because its exact arithmetic leaves the safe integers: of
/// the rotation points, the classes modulo the lattice times the centrings times
/// (x₁ − x₀ + 2)(y₁ − y₀ + 2); of the lines, per class the range of `−d_y·x + d_x·y` over the corners
/// in steps, plus one; each more than `MAX_ELEMENTS`. The safe integers are left where a
/// coordinate of the box, in units of the denominators of an element, reaches 2⁵³. The classes are
/// the elements of the setting modulo the lattice, as the crate gives them.
fn box_refused(g: PlaneGroup, lower: [f64; 2], upper: [f64; 2]) -> bool {
    let classes = g.default_setting().symmetry_elements();
    let centrings = g.centring_translations();
    #[allow(clippy::cast_precision_loss)]
    let (rotations, taus) = (
        classes.rotation_points.len() as f64,
        (centrings.len() + 1) as f64,
    );
    let estimate = rotations * taus * (upper[0] - lower[0] + 2.0) * (upper[1] - lower[1] + 2.0);
    let corners = [lower, [lower[0], upper[1]], [upper[0], lower[1]], upper];
    let reach = 2.0
        + lower
            .iter()
            .chain(&upper)
            .fold(0.0_f64, |m, x| m.max(x.abs()));
    #[allow(clippy::cast_precision_loss)]
    let denominator = |v: &Vector<Rational, 2>| v[0].denom().max(v[1].denom()) as f64;
    let mut lines = 0.0;
    let mut unsafe_lines = false;
    for l in &classes.lines {
        let [dx, dy] = l.direction().0;
        #[allow(clippy::cast_precision_loss)]
        let (dx, dy) = (dx as f64, dy as f64);
        let values = corners.map(|c| -dy * c[0] + dx * c[1]);
        let range = values.iter().fold(f64::MIN, |m, &v| m.max(v))
            - values.iter().fold(f64::MAX, |m, &v| m.min(v));
        let step = line_step(l.direction().0, centrings);
        lines += range / step.to_f64() + 1.0;
        #[allow(clippy::cast_precision_loss)]
        let scale = (dx.abs() + dy.abs()) * denominator(&l.point()).max(step.denom() as f64);
        unsafe_lines |= reach * scale > SAFE_INTEGER;
    }
    let unsafe_points = classes.rotation_points.iter().any(|p| {
        std::iter::once(Vector::zero())
            .chain(centrings.iter().copied())
            .any(|t| {
                p.point
                    .checked_add(&t)
                    .is_ok_and(|q| reach * denominator(&q) > SAFE_INTEGER)
            })
    });
    estimate > MAX_ELEMENTS || lines > MAX_ELEMENTS || unsafe_lines || unsafe_points
}

/// The symmetry elements modulo the lattice, or those that meet a box: its corners in floating
/// point read as the fractions they are. A box symcrys refuses before it lists the elements
/// (`box_refused`), one the crate refuses as meeting more elements than its bound, and one whose
/// corner is no fraction of the crate are the recorded deviation.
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
    if !(corners[0][0] <= corners[1][0] && corners[0][1] <= corners[1][1]) {
        return Err(not_a_box());
    }
    if box_refused(g, corners[0], corners[1]) {
        return Err(Answer::Deviation(deviation::ELEMENTS));
    }
    let corner = |c: [f64; 2]| -> Result<Vector<Rational, 2>, Answer> {
        let exact =
            |x: f64| Rational::from_f64(x).map_err(|_| Answer::Deviation(deviation::ELEMENTS));
        Ok(Vector::new([exact(c[0])?, exact(c[1])?]))
    };
    match s.symmetry_elements_in(corner(corners[0])?, corner(corners[1])?) {
        Ok(e) => Ok(elements(&e)),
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

/// Whether symcrys finds, besides the translation `x` (a fraction of denominator at most 12),
/// another fraction n/d within `t` of it and so refuses it as ambiguous: as its `nearestFraction`
/// looks, n is ⌊x·d⌋ or ⌈x·d⌉ for each d from 1 to 12, compared in floating point.
fn ambiguous(x: Rational, t: f64) -> bool {
    let value = x.to_f64();
    (1..=TRANSLATION_DENOMINATOR).any(|d| {
        #[allow(clippy::cast_precision_loss)]
        let d_f = d as f64;
        let scaled = value * d_f;
        [scaled.floor(), scaled.ceil()].into_iter().any(|n| {
            if n.abs() > SAFE_INTEGER || (value - n / d_f).abs() >= t {
                return false;
            }
            // A safe integer, exactly.
            #[allow(clippy::cast_possible_truncation)]
            let n = n as i64;
            Rational::new(n, d).is_ok_and(|f| f != x)
        })
    })
}

/// A caller's operation `{ matrix, translation }`, read exactly: W of integers, w the fraction its
/// number is. Where symcrys reads another operation or refuses one the crate takes (an entry of W
/// within `t` of an integer; a translation that is no fraction of denominator at most 12, which
/// symcrys sets to the nearest one or refuses, or one within `t` of another such fraction), the
/// answer is the recorded deviation. An entry of W beyond the safe integers, and for the exports
/// that read a group (`who` other than `describeOperationsOf`) a determinant other than ±1, are
/// refused with symcrys's messages.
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
    let near = m.iter().flatten().any(|x| (x.round() - x).abs() > 0.0);
    // A number whose exact value does not fit is no fraction of denominator at most 12 either.
    let exact = |x: f64| Rational::from_f64(x).map_err(|_| Answer::Deviation(deviation::CALLER));
    let w = [exact(w[0])?, exact(w[1])?];
    if w.iter()
        .any(|&x| x.denom() > TRANSLATION_DENOMINATOR || ambiguous(x, t))
    {
        return Err(Answer::Deviation(deviation::CALLER));
    }
    if let Some(x) = m.iter().flatten().find(|x| x.round().abs() > SAFE_INTEGER) {
        return Err(refuse(format!(
            "A matrix entry must be a safe integer, not {}",
            js_number(x.round())
        )));
    }
    if near {
        return Err(Answer::Deviation(deviation::CALLER));
    }
    let m = integer_matrix::<2>(field(o, "matrix")).expect("safe integers");
    AffineOp::new(Matrix::new(m), Vector::new(w), NonMagnetic).map_err(|e| match e {
        Error::NotUnimodular { determinant } if who != "describeOperationsOf" => refuse(format!(
            "Determinant {determinant} is not ±1: {}",
            js_json(field(o, "matrix"))
        )),
        e => e.into(),
    })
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
    let operations = caller_operations(ops, who, t.value())?;
    let group = match AffineGroup::new(&operations) {
        Ok(group) => group,
        // symcrys's `pointGroupOf` closes the linear parts alone: where they are a group and the
        // translations make the closure exceed the bound, the crate's refusal is the recorded
        // deviation.
        Err(Error::OrderExceeded { .. })
            if who == "pointGroupOf" && AffineGroup::new(&linear_parts(&operations)).is_ok() =>
        {
            return Err(Answer::Deviation(deviation::CALLER));
        }
        Err(e) => return Err(e.into()),
    };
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

/// The operations without their translations.
fn linear_parts(operations: &[AffineOp<2>]) -> Vec<AffineOp<2>> {
    operations
        .iter()
        .map(|op| {
            AffineOp::new(*op.linear_part(), Vector::zero(), NonMagnetic)
                .expect("the linear part of an operation is unimodular")
        })
        .collect()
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
    // Coordinates and components beyond symcrys's bounds are the recorded deviation where the
    // crate answers.
    match input {
        SiteInput::Point(p) => {
            let x = plane_point(p)?;
            let t = points.expect("a tolerance of a point");
            let point = Vector::new(x);
            let reply = if orbit {
                point_orbit(&group.orbit_with(point, t)?)
            } else {
                point_site(&group.site_symmetry_with(point, t)?)
            };
            if x.iter().any(|c| c.abs() > MAX_COORDINATE) {
                return Err(Answer::Deviation(deviation::CALLER));
            }
            Ok(reply)
        }
        SiteInput::Uv(d) => {
            let u = Uvw(d.components);
            let reply = if orbit {
                group.orbit(u).map(|o| vector_orbit(&o, "uv", |u| u.0))
            } else {
                group.site_symmetry(u).map(|s| direction_site(&s))
            }
            .map_err(Answer::from);
            match d.beyond {
                Some(what) => beyond_index(&reply, &json!(d.components), what, deviation::CALLER),
                None => reply,
            }
        }
        SiteInput::Hk(d) => {
            let h = Hkl(d.components);
            let reply = if orbit {
                group.orbit(h).map(|o| vector_orbit(&o, "hk", |h| h.0))
            } else {
                group.site_symmetry(h).map(|s| direction_site(&s))
            }
            .map_err(Answer::from);
            match d.beyond {
                Some(what) => beyond_index(&reply, &json!(d.components), what, deviation::CALLER),
                None => reply,
            }
        }
    }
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
        ("metricTensor" | "reciprocalBasis" | "latticeParameters", Error::Singular { .. }) => {
            format!("{name}: singular basis {}", js_json(a(0)))
        }
        _ => super::symcrys::message(name, args, error),
    }
}

//! The entry point `symcrys/plane`: the 17 plane groups and the 10 plane point groups, a caller's
//! operations of the plane, the lattice of the plane and its changes of coordinates, through the
//! modules `plane_groups` and `plane_point_groups` and the crate root. `EPSILON` is that of
//! `symcrys`.

use serde_json::{Map, Value, json};
use symcrys::lattices::{CellAngle, CellParameter, LatticeBasis, PlaneCellParameters};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::{PlaneCrystalSystem, PlanePointGroup};
use symcrys::{
    AffineGroup, AffineOp, AffineOperationDescription, AffineOperationKind, CatalogueKey,
    CrystalForm, Error, Hkl, Matrix, MetricTensors, NonMagnetic, OrbitEntry, PointGroupMap,
    PointOp, Points, Rational, Setting, SiteSymmetry, SymmetryElement, SymmetryElementKind,
    Tolerance, Uvw, Vector, WyckoffDistance, WyckoffDistanceOptions, WyckoffPosition,
};

use super::root::{kind_name, sense_name};
use super::{
    Answer, Reply, arg, field, integer, integer_matrix, joined, matrix, not_compared, number,
    numbers, tolerance,
};

/// The answer of the crate to a call of an export of `symcrys/plane`; `None` for an export the
/// layer does not map.
pub fn call(name: &str, args: Option<&[Value]>) -> Option<Reply> {
    let a = |i| arg(args, i);
    Some(match name {
        // The same constant as in `symcrys`.
        "EPSILON" => return super::root::call(name, args),
        // Constants.
        "CRYSTAL_FORM_TYPES" => Ok(symcrys::plane_point_groups::PlaneCrystalFormType::ALL
            .iter()
            .map(|t| (joined(t), json!({ "edges": t.edges() })))
            .collect::<serde_json::Map<String, Value>>()
            .into()),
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
        "planeGroup" => only_group(a(0)).map(plane_group),
        "pointGroup" => only_point_group(a(0)).map(point_group),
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
        "asymmetricUnit" => only_group(a(0)).map(asymmetric_unit),
        // A caller's operations.
        "describeOperationsOf" => describe_operations_of(a(0)),
        "pointGroupOf" | "planeGroupOf" => identify(name, a(0)),
        "siteSymmetryOf" | "orbitOf" => site_of(name, a(0), a(1), a(2)),
        "residualOperationsOf" => operations_in_bravais_group(a(0), a(1), a(2)),
        // The lattice.
        "cellRestrictions" => cell_restrictions(a(0)),
        "latticeFromParameters" => lattice_from_parameters(a(0)),
        "latticeParameters" => lattice(a(0)).map(|l| {
            let p = l.parameters();
            json!({ "a": p.a, "b": p.b, "gamma": p.gamma })
        }),
        "metricTensor" => lattice(a(0)).and_then(|l| Ok(json!(l.metric()?.rows()))),
        "reciprocalBasis" => lattice(a(0)).and_then(|l| Ok(json!(l.reciprocal()?.rows()))),
        "changeOfCoordinates" => {
            super::change_of_coordinates::<2, NonMagnetic>(args, &|_| Ok(NonMagnetic), false)
        }
        _ => return None,
    })
}

// --- keys and settings ---------------------------------------------------------------------------

/// The key of a family of the plane a text names: read by the crate, and written back as the same
/// text. A key of a pin is the key as it is written; another symbol of the group is no key.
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

/// The key of a plane group or a plane point group.
fn either(v: &Value) -> Result<Key, Answer> {
    group_key(v)
        .map(Key::Group)
        .or_else(|| point_key(v).map(Key::Point))
        .ok_or_else(not_compared)
}

/// The key of a plane group.
fn only_group(v: &Value) -> Result<PlaneGroup, Answer> {
    group_key(v).ok_or_else(not_compared)
}

/// The key of a plane point group.
fn only_point_group(v: &Value) -> Result<PlanePointGroup, Answer> {
    point_key(v).ok_or_else(not_compared)
}

/// The setting of a key the option `setting` chooses: the standard setting where it is absent, by
/// its 1-based index, or by a symbol, read by the crate as a setting of the same group.
fn setting_of<K>(k: K, options: &Value) -> Result<Setting<K>, Answer>
where
    K: CatalogueKey + std::fmt::Display + Settings,
    Setting<K>: std::str::FromStr,
{
    match options.get("setting") {
        None => Ok(k.standard_setting()),
        Some(Value::String(symbol)) => symbol
            .parse::<Setting<K>>()
            .ok()
            .filter(|s| s.key() == k)
            .ok_or_else(not_compared),
        Some(n) => {
            let number = integer(n)
                .ok()
                .and_then(|i| usize::try_from(i).ok())
                .ok_or_else(not_compared)?;
            Ok(k.setting(number)?)
        }
    }
}

/// The settings of a key of the plane, as the catalogue gives them.
trait Settings: Sized {
    /// The standard setting.
    fn standard_setting(self) -> Setting<Self>;
    /// The setting with the 1-based index.
    fn setting(self, index: usize) -> symcrys::Result<Setting<Self>>;
}

impl Settings for PlaneGroup {
    fn standard_setting(self) -> Setting<Self> {
        PlaneGroup::standard_setting(self)
    }
    fn setting(self, index: usize) -> symcrys::Result<Setting<Self>> {
        PlaneGroup::setting(self, index)
    }
}

impl Settings for PlanePointGroup {
    fn standard_setting(self) -> Setting<Self> {
        PlanePointGroup::standard_setting(self)
    }
    fn setting(self, index: usize) -> symcrys::Result<Setting<Self>> {
        PlanePointGroup::setting(self, index)
    }
}

/// The setting of a plane group the options choose.
fn group_setting(g: PlaneGroup, options: &Value) -> Result<Setting<PlaneGroup>, Answer> {
    setting_of(g, options)
}

/// The setting of a plane point group the options choose.
fn point_setting(p: PlanePointGroup, options: &Value) -> Result<Setting<PlanePointGroup>, Answer> {
    setting_of(p, options)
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
        return Err(not_compared());
    };
    match t.parse::<Setting<K>>() {
        Ok(s) => Ok(json!({ "key": s.key().to_string(), "setting": s.number() })),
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
    let point = g.standard_setting().point_group();
    json!({
        "key": g.to_string(),
        "number": g.number(),
        "pointGroup": point.key().to_string(),
        "pointGroupSetting": point.number(),
        "crystalSystem": system_name(g.crystal_system()),
        "bravaisLattice": g.bravais_lattice().to_string(),
        "pattersonSymmetry": g.patterson_symmetry().to_string(),
        "centringTranslations": g.centring_translations().iter().map(rational).collect::<Vec<_>>(),
        "originSiteSymmetry": g
            .standard_setting()
            .wyckoff_position(Vector::<Rational, 2>::zero())
            .expect("the origin has a Wyckoff position")
            .site_symmetry_symbol(),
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
    let list = |index: usize, symbol: &str, standard: bool| json!({ "index": index, "symbol": symbol, "isDefault": standard });
    if let Some(g) = group_key(k) {
        return Ok(g
            .settings()
            .iter()
            .map(|s| list(s.number(), s.symbol(), s.is_standard()))
            .collect());
    }
    Ok(only_point_group(k)?
        .settings()
        .iter()
        .map(|s| list(s.number(), s.symbol(), s.is_standard()))
        .collect())
}

/// The symbol of a setting, short (the default, also for a form given as `null`) or full; the
/// form is not compared otherwise.
fn symbol(k: &Value, options: &Value) -> Reply {
    let full = match field(options, "form") {
        Value::Null => false,
        Value::String(f) if f == "short" => false,
        Value::String(f) if f == "full" => true,
        _ => return Err(not_compared()),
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
        _ => return Err(not_compared()),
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
    if let Some(g) = d.intrinsic_translation {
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
                    // symcrys locates the element of a point operation through the origin.
                    let affine = AffineOp::new(
                        *op.linear_part(),
                        Vector::new([Rational::ZERO; 2]),
                        NonMagnetic,
                    )?;
                    let located = affine.describe()?;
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

fn affine_position(p: &WyckoffPosition<2>) -> Value {
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry_symbol(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    })
}

/// A Wyckoff position of a plane point group as symcrys gives it: with the first edge of the
/// position, that of its basic form; the origin `o`, a position of no edge, without.
fn point_group_position(s: Setting<PlanePointGroup>, p: &WyckoffPosition<2>) -> Value {
    let mut v = affine_position(p);
    if let Some(f) = s
        .crystal_forms()
        .iter()
        .find(|f| f.letter() == p.letter() && f.is_basic())
    {
        v["millerIndices"] = json!(f.miller_indices().to_string());
    }
    v
}

fn wyckoff_positions(k: &Value, options: &Value) -> Reply {
    Ok(match either(k)? {
        Key::Group(g) => group_setting(g, options)?
            .wyckoff_positions()
            .iter()
            .map(affine_position)
            .collect(),
        Key::Point(p) => {
            let s = point_setting(p, options)?;
            s.wyckoff_positions()
                .iter()
                .map(|position| point_group_position(s, position))
                .collect()
        }
    })
}

fn crystal_form(f: &CrystalForm<2>) -> Value {
    json!({
        "letter": f.letter().to_string(),
        "multiplicity": f.multiplicity(),
        "siteSymmetry": f.face_symmetry_symbol(),
        "basic": f.is_basic(),
        "formType": joined(f.form_type()),
        "millerIndices": f.miller_indices().to_string(),
    })
}

fn crystal_forms(k: &Value, options: &Value) -> Reply {
    let p = only_point_group(k)?;
    Ok(point_setting(p, options)?
        .crystal_forms()
        .iter()
        .map(crystal_form)
        .collect())
}

// --- points, directions and edges ----------------------------------------------------------------

/// What a function of a site takes, by its one field: a point, a lattice direction `[uv]` or an
/// edge `(hk)`.
enum SiteInput<'a> {
    Point(&'a Value),
    Uv([i64; 2]),
    Hk([i64; 2]),
}

fn site_input(v: &Value) -> Result<SiteInput<'_>, Answer> {
    let one = v
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.iter().next());
    match one {
        Some((name, value)) if name == "point" => Ok(SiteInput::Point(value)),
        Some((name, value)) if name == "uv" => Ok(SiteInput::Uv(super::integers::<2>(value)?)),
        Some((name, value)) if name == "hk" => Ok(SiteInput::Hk(super::integers::<2>(value)?)),
        _ => Err(not_compared()),
    }
}

/// A point of the plane, two numbers.
fn plane_point(v: &Value) -> Result<[f64; 2], Answer> {
    numbers::<2>(v).map_err(|_| not_compared())
}

fn point_site<O>(s: &SiteSymmetry<Vector<f64, 2>, O>) -> Value {
    json!({
        "operations": s.operations,
        "point": s.site.components(),
        "multiplicity": s.multiplicity,
        "general": s.is_general,
    })
}

fn direction_site<D: symcrys::Site, O>(s: &SiteSymmetry<D, O>) -> Value {
    json!({
        "operations": s.operations,
        "multiplicity": s.multiplicity,
        "general": s.is_general,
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

/// `siteSymmetry`, `orbit` and `wyckoffPosition` of a key: of a point under a plane group, of a
/// direction or an edge under a plane point group.
fn site(who: &str, k: &Value, input: &Value, options: &Value) -> Reply {
    let input = site_input(input)?;
    Ok(match (either(k)?, input) {
        (Key::Group(g), SiteInput::Point(p)) => {
            let t: Tolerance<Points> = tolerance(options)?;
            let s = group_setting(g, options)?;
            let point = Vector::new(plane_point(p)?);
            match who {
                "siteSymmetry" => point_site(&s.site_symmetry_with(point, t)?),
                "orbit" => point_orbit(&s.orbit_with(point, t)?),
                _ => affine_position(s.wyckoff_position_with(point, t)?),
            }
        }
        (Key::Point(p), SiteInput::Uv(d)) => {
            let s = point_setting(p, options)?;
            let u = Uvw(d);
            match who {
                "siteSymmetry" => direction_site(&s.site_symmetry(u)?),
                "orbit" => vector_orbit(&s.orbit(u)?, "uv", |u| u.0),
                // The point u,v, which a point group moves as it moves the direction.
                _ => {
                    let point = Vector::new([Rational::try_from(d[0])?, Rational::try_from(d[1])?]);
                    point_group_position(s, s.wyckoff_position(point)?)
                }
            }
        }
        (Key::Point(p), SiteInput::Hk(d)) => {
            let s = point_setting(p, options)?;
            let h = Hkl(d);
            match who {
                "siteSymmetry" => direction_site(&s.site_symmetry(h)?),
                "orbit" => vector_orbit(&s.orbit(h)?, "hk", |h| h.0),
                _ => {
                    return Err(Answer::NotCompared(
                        super::NO_POSITION_OF_A_DIRECTION.into(),
                    ));
                }
            }
        }
        _ => return Err(not_compared()),
    })
}

// --- Wyckoff distances ---------------------------------------------------------------------------

/// A basis of the plane, its columns a and b.
fn basis(v: &Value) -> Result<LatticeBasis<2>, Answer> {
    Ok(LatticeBasis::new(matrix::<2>(v)?)?)
}

fn distance_record(d: &WyckoffDistance<2, Vector<f64, 2>, f64>) -> Value {
    let mut v = affine_position(d.position);
    v["point"] = json!(d.point.components());
    v["distance"] = json!(d.distance);
    v
}

/// The Wyckoff distances of a point, in the basis the options give.
fn wyckoff_distances(k: &Value, input: &Value, options: &Value) -> Reply {
    let g = only_group(k)?;
    let t: Tolerance<MetricTensors> = tolerance(options)?;
    let s = g.standard_setting();
    // The tolerance is that of the metric, and goes with a basis only.
    let mut with = WyckoffDistanceOptions::default();
    if let Some(b) = options.get("basis") {
        with = with.lattice_basis(basis(b)?).tolerance(t);
    }
    let point = match input.as_object() {
        Some(o) if o.len() == 1 && o.contains_key("point") => &o["point"],
        _ => return Err(not_compared()),
    };
    let x = plane_point(point)?;
    let distances = s.wyckoff_distances_with(Vector::new(x), with)?;
    Ok(distances.iter().map(distance_record).collect())
}

// --- symmetry elements and the asymmetric unit ---------------------------------------------------

fn elements(e: &[SymmetryElement<2>]) -> Value {
    let direction = |e: &SymmetryElement<2>| {
        let rows = e.location.linear.rows();
        let column = usize::from(rows[0][0] == 0 && rows[1][0] == 0);
        [rows[0][column], rows[1][column]]
    };
    json!({
        "rotationPoints": e
            .iter()
            .filter(|p| p.dimension() == 0)
            .map(|p| json!({ "n": p.n, "point": rational(&p.location.constant) }))
            .collect::<Vec<_>>(),
        "lines": e
            .iter()
            .filter(|l| l.dimension() == 1)
            .map(|l| json!({
                "kind": if l.kind == SymmetryElementKind::Mirror { "mirror" } else { "glide" },
                "direction": direction(l),
                "axis": { "lattice": l.axis.map(|a| a.0) },
                "glide": rational(&l.intrinsic_translation.unwrap_or(Vector::zero())),
                "point": rational(&l.location.constant),
            }))
            .collect::<Vec<_>>(),
    })
}

/// The symmetry elements modulo the lattice, or those that meet a box: its corners in floating
/// point read as the fractions they are.
fn symmetry_elements(k: &Value, options: &Value) -> Reply {
    let g = only_group(k)?;
    let s = g.standard_setting();
    let Some(b) = options.get("box") else {
        return Ok(elements(s.symmetry_elements()));
    };
    let corners = matrix::<2>(b)?;
    let corner = |c: [f64; 2]| -> Result<Vector<Rational, 2>, Answer> {
        Ok(Vector::new([
            Rational::from_f64(c[0])?,
            Rational::from_f64(c[1])?,
        ]))
    };
    Ok(elements(&s.symmetry_elements_in(
        corner(corners[0])?,
        corner(corners[1])?,
    )?))
}

fn asymmetric_unit(g: PlaneGroup) -> Value {
    let unit = g.standard_setting().asymmetric_unit();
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

/// A caller's operation `{ matrix, translation }`, read exactly: W of integers, w the fraction its
/// number is.
fn caller_operation(o: &Value) -> Result<AffineOp<2>, Answer> {
    let m = integer_matrix::<2>(field(o, "matrix"))?;
    let w = numbers::<2>(field(o, "translation"))?;
    let w = [Rational::from_f64(w[0])?, Rational::from_f64(w[1])?];
    Ok(AffineOp::new(Matrix::new(m), Vector::new(w), NonMagnetic)?)
}

/// A caller's list of operations of the plane.
fn caller_operations(v: &Value) -> Result<Vec<AffineOp<2>>, Answer> {
    let Value::Array(records) = v else {
        return Err(not_compared());
    };
    records.iter().map(caller_operation).collect()
}

/// Each operation described, in the caller's order (`AffineOp::describe`).
fn describe_operations_of(ops: &Value) -> Reply {
    caller_operations(ops)?
        .iter()
        .map(|op| description(&op.describe()?))
        .collect()
}

/// The point group or the plane group of a caller's operations: key and setting.
fn identify(who: &str, ops: &Value) -> Reply {
    let operations = caller_operations(ops)?;
    let group = AffineGroup::new(&operations)?;
    let (key, setting) = if who == "pointGroupOf" {
        let found = group.point_group()?;
        (
            found.key().to_string(),
            found.setting().map(Setting::number),
        )
    } else {
        let found = group.space_group()?;
        (
            found.key().to_string(),
            found.setting().map(Setting::number),
        )
    };
    let mut v = json!({ "key": key });
    if let Some(index) = setting {
        v["setting"] = json!(index);
    }
    Ok(v)
}

/// `siteSymmetryOf` and `orbitOf`: of a point, a direction or an edge under the group of a
/// caller's list, the point within the tolerance of the options.
fn site_of(who: &str, ops: &Value, input: &Value, options: &Value) -> Reply {
    let input = site_input(input)?;
    let group = AffineGroup::new(&caller_operations(ops)?)?;
    let orbit = who == "orbitOf";
    Ok(match input {
        SiteInput::Point(p) => {
            let t: Tolerance<Points> = tolerance(options)?;
            let point = Vector::new(plane_point(p)?);
            if orbit {
                point_orbit(&group.orbit_with(point, t)?)
            } else {
                point_site(&group.site_symmetry_with(point, t)?)
            }
        }
        SiteInput::Uv(d) => {
            let map = group.point_group_map();
            if orbit {
                vector_orbit(&in_group(map, map.orbit(Uvw(d))?), "uv", |u| u.0)
            } else {
                direction_site(&in_group(map, [map.site_symmetry(Uvw(d))?])[0])
            }
        }
        SiteInput::Hk(d) => {
            let map = group.point_group_map();
            if orbit {
                vector_orbit(&in_group(map, map.orbit(Hkl(d))?), "hk", |h| h.0)
            } else {
                direction_site(&in_group(map, [map.site_symmetry(Hkl(d))?])[0])
            }
        }
    })
}

/// The operations of the group of a direction's site symmetry or orbit entries, asked of its
/// point group: the cosets of the operations of the point group, ascending.
fn in_group<E: HasOperations>(
    map: &PointGroupMap<2>,
    entries: impl IntoIterator<Item = E>,
) -> Vec<E> {
    entries
        .into_iter()
        .map(|mut e| {
            let mut operations: Vec<usize> =
                e.operations().iter().flat_map(|&i| map.coset(i)).collect();
            operations.sort_unstable();
            *e.operations() = operations;
            e
        })
        .collect()
}

trait HasOperations {
    fn operations(&mut self) -> &mut Vec<usize>;
}

impl<X: symcrys::Site, O> HasOperations for SiteSymmetry<X, O> {
    fn operations(&mut self) -> &mut Vec<usize> {
        &mut self.operations
    }
}

impl<D> HasOperations for OrbitEntry<D> {
    fn operations(&mut self) -> &mut Vec<usize> {
        &mut self.operations
    }
}

/// The operations a lattice keeps: the indices the crate gives, and the caller's records at them.
fn operations_in_bravais_group(ops: &Value, b: &Value, options: &Value) -> Reply {
    let t: Tolerance<MetricTensors> = tolerance(options)?;
    let lattice = basis(b)?;
    let Value::Array(records) = ops else {
        return Err(not_compared());
    };
    let operations = records
        .iter()
        .map(|o| {
            if !matches!(o.get("timeReversal"), None | Some(Value::Bool(false))) {
                return Err(not_compared());
            }
            let w = integer_matrix::<2>(field(o, "matrix"))?;
            Ok(PointOp::new(Matrix::new(w), (), NonMagnetic)?)
        })
        .collect::<Result<Vec<PointOp<2>>, Answer>>()?;
    let indices = lattice.operations_in_bravais_group_with(&operations, t)?;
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
        return Err(not_compared());
    };
    // The restrictions of the system are those of every setting of each of its groups.
    let r = PlanePointGroup::ALL
        .iter()
        .find(|g| g.crystal_system() == s)
        .expect("every crystal system of the plane has a plane point group")
        .standard_setting()
        .cell_restrictions();
    let names = |ps: &[CellParameter]| ps.iter().map(|&p| parameter_name(p)).collect::<Vec<_>>();
    Ok(json!({
        "parameters": names(&r.parameters),
        "equal": r.equal_parameters.iter().map(|set| names(set)).collect::<Vec<_>>(),
        "angles": r
            .fixed_angles
            .iter()
            .map(|&(a, degrees)| (angle_name(a).to_string(), json!(degrees)))
            .collect::<Map<String, Value>>(),
        "nonAcute": r.non_acute_angles.iter().map(|&a| angle_name(a)).collect::<Vec<_>>(),
    }))
}

fn lattice_from_parameters(p: &Value) -> Reply {
    let n = |name: &str| number(field(p, name));
    let cell = PlaneCellParameters {
        a: n("a")?,
        b: n("b")?,
        gamma: n("gamma")?,
    };
    Ok(json!(cell.lattice_basis()?.basis().rows()))
}

fn lattice(v: &Value) -> Result<LatticeBasis<2>, Answer> {
    Ok(LatticeBasis::new(matrix::<2>(v)?)?)
}

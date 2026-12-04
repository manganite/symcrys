//! The entry point `symcrys`: the 32 crystal classes, the lattice and its indices, changes of
//! coordinates, and tensors without time reversal, through the API of the crate root.

use serde_json::{Map, Value, json};
use symcrys_next::{
    AffineOp, BodyCentredTetragonalCell, BravaisLattice, CartesianOperationDescription,
    CatalogueKey, CellAngles, CellChoice, CellParameters, CentredCubicCell,
    CentredOrthorhombicCell, CoordinateChange, CrystalClass, CrystalForm, Direction, Directions,
    EPSILON, Error, HexagonalCell, Hkl, IntrinsicSymmetry, Lattice, LatticeCell, Matrix,
    MillerValues, MonoclinicCell, NonMagnetic, OperationDescription, OperationKind, OrbitEntry,
    OrthogonalMatrix, OrthorhombicSetting, PointOp, PrimitiveTetragonalCell, Rational,
    RhombohedralCell, RhombohedralSetting, Sense, Setting, SiteSymmetry, SymbolicIndices,
    SymmetryPosition, Tensor, TensorForm, TensorKind, TensorProperty, TensorRank, TensorSpec,
    Tolerance, TripleHexagonalCell, UniqueAxis, Uvw, Vector, Voigt, VoigtFactor, WyckoffPosition,
    cell_transformation, direction_from_four_indices, direction_to_four_indices,
    lattice_symmetry_directions, plane_from_four_indices, plane_to_four_indices, reduce_indices,
    residual_operations_of, zone_axis,
};

use super::{
    Answer, CRYSTAL_SYSTEMS, Reply, SETTING_KEYS, arg, axes_name, cartesian_group, check_fields,
    check_unitary, count, crystal_family_name, crystal_system, crystal_system_name, field, integer,
    integer_matrix, integers, js_json, js_number, key, lattice_system, lattice_system_name, list,
    matrix, number, numbers, operation_matrix, refuse, rows, setting, text, tolerance,
    unique_axis_name, unknown_fields,
};

/// The answer of the crate to a call of an export of `symcrys`; `None` for an export the layer
/// does not map.
pub fn call(name: &str, args: Option<&[Value]>) -> Option<Reply> {
    let a = |i| arg(args, i);
    Some(match name {
        // Constants.
        "CRYSTAL_FORM_TYPES" => Err(Answer::Deviation(
            "The eigensymmetry of a kind of crystal form is an `Eigensymmetry`",
        )),
        "EPSILON" => Ok(json!(EPSILON)),
        "LATTICE_SYMMETRY_DIRECTIONS" => lattice_symmetry_directions_by_family(),
        "POINT_GROUP_KEYS" => Ok(CrystalClass::ALL.iter().map(ToString::to_string).collect()),
        "TENSOR_PROPERTIES" => Err(Answer::Deviation(
            "`TENSOR_PROPERTIES` of symcrys gives each property with its specification",
        )),
        // The catalogue.
        "isPointGroupKey" => Ok(is_point_group_key(a(0))),
        "findPointGroup" => find_point_group(a(0), a(1)),
        "pointGroup" => key(a(0)).map(point_group),
        "pointGroups" => Ok(CrystalClass::ALL.iter().map(|&c| point_group(c)).collect()),
        "settings" => key(a(0)).map(settings),
        "operations" => class_setting(a(0), a(1)).map(|s| operations(s, s.operations())),
        "generators" => class_setting(a(0), a(1)).map(|s| operations(s, s.generators())),
        "symbol" => symbol(a(0), a(1)),
        "latticeSystems" => key::<CrystalClass>(a(0)).map(|c| {
            c.lattice_systems()
                .iter()
                .map(|&l| lattice_system_name(l))
                .collect()
        }),
        "crystalFamily" => crystal_system(a(0)).map(|s| json!(crystal_family_name(s.family()))),
        "holohedry" => lattice_system(a(0)).map(|l| json!(l.holohedry().to_string())),
        "latticeBasis" => class_setting(a(0), a(1)).map(|s| rows(s.lattice_basis().rows())),
        // Descriptions.
        "describeOperations" => describe_operations(a(0), a(1)),
        "symmetryDirections" => symmetry_directions(a(0), a(1)),
        // Directions and faces.
        "siteSymmetry" => site_symmetry(a(0), a(1), a(2)),
        "orbit" => orbit(a(0), a(1), a(2)),
        "wyckoffPositions" => {
            class_setting(a(0), a(1)).map(|s| s.wyckoff_positions().iter().map(wyckoff).collect())
        }
        "wyckoffPosition" => wyckoff_position(a(0), a(1), a(2)),
        "crystalForms" => {
            class_setting(a(0), a(1)).map(|s| s.crystal_forms().iter().map(crystal_form).collect())
        }
        // A caller's Cartesian operations.
        "pointGroupOf" => point_group_of(a(0), a(1)),
        "describeOperationsOf" => describe_operations_of(a(0), a(1)),
        "isCentrosymmetricOf" => cartesian_group(a(0), a(1)).map(|g| json!(g.is_centrosymmetric())),
        "isEnantiomorphicOf" => cartesian_group(a(0), a(1)).map(|g| json!(g.is_enantiomorphic())),
        "siteSymmetryOf" => site_symmetry_of(a(0), a(1), a(2)),
        "orbitOf" => orbit_of(a(0), a(1), a(2)),
        "residualOperationsOf" => residual_operations(a(0), a(1), a(2)),
        // Tensors.
        "tensorForm" => tensor_form(a(0), a(1), a(2)),
        "allowsProperty" => allows_property(a(0), a(1)),
        "allowedProperties" => {
            key::<CrystalClass>(a(0)).map(|c| property_names(c.allowed_properties()))
        }
        "tensorFormOf" => tensor_form_of(a(0), a(1), a(2)),
        "allowsPropertyOf" => allows_property_of(a(0), a(1), a(2)),
        "allowedPropertiesOf" => {
            cartesian_group(a(0), a(1)).map(|g| property_names(g.allowed_properties()))
        }
        "rotateTensor" => rotate_tensor(a(0), a(1), a(2), a(3)),
        "rotateTensors" => rotate_tensors(a(0), a(1), a(2), a(3)),
        "toVoigt" => to_voigt(a(0), a(1), a(2)),
        "fromVoigt" => from_voigt(a(0), a(1), a(2)),
        // Indices.
        "reduceIndices" => integers::<3>(a(0)).and_then(|h| Ok(json!(reduce_indices(h)?))),
        "planeToFourIndices" => {
            integers::<3>(a(0)).and_then(|h| Ok(json!(plane_to_four_indices(Hkl(h))?)))
        }
        "planeFromFourIndices" => {
            integers::<4>(a(0)).and_then(|h| Ok(json!(plane_from_four_indices(h)?.0)))
        }
        "directionToFourIndices" => {
            integers::<3>(a(0)).and_then(|u| Ok(json!(direction_to_four_indices(Uvw(u))?)))
        }
        "directionFromFourIndices" => {
            integers::<4>(a(0)).and_then(|u| Ok(json!(direction_from_four_indices(u)?.0)))
        }
        "zoneAxis" => zone(a(0), a(1)),
        "millerIndices" => miller_indices(a(0), a(1)),
        // The lattice.
        "latticeFromParameters" => lattice_from_parameters(a(0)),
        "latticeParameters" => lattice_parameters(a(0)),
        "metricTensor" => lattice(a(0)).and_then(|l| Ok(rows(l.metric()?.rows()))),
        "reciprocalBasis" => lattice(a(0)).and_then(|l| Ok(rows(l.reciprocal()?.rows()))),
        "angleBetweenDirections" => lattice(a(0)).and_then(|l| {
            Ok(json!(l.angle_between_directions(
                numbers(a(1))?,
                numbers(a(2))?
            )?))
        }),
        "angleBetweenPlanes" => lattice(a(0)).and_then(|l| {
            Ok(json!(
                l.angle_between_planes(numbers(a(1))?, numbers(a(2))?)?
            ))
        }),
        "faceNormal" => {
            lattice(a(0)).and_then(|l| Ok(json!(l.face_normal(numbers(a(1))?)?.components())))
        }
        "isValidCell" => is_valid_cell(a(0), a(1)),
        "cellTransformation" => cell_change(a(0), a(1), a(2)),
        "changeOfCoordinates" => change_of_coordinates(a(0), a(1), a(2)),
        _ => return None,
    })
}

/// The check of time reversal on the records of the exports that make it before they read their
/// options (`residualOperationsOf`, `changeOfCoordinates`).
pub fn records_first(name: &str, args: Option<&[Value]>) -> Result<(), Answer> {
    match (name, arg(args, 0), arg(args, 1)) {
        ("residualOperationsOf", Value::Array(records), _) => check_unitary(records),
        ("changeOfCoordinates", _, quantities) => match field(quantities, "operations") {
            Value::Array(ops) => check_unitary(ops).map_err(|e| match e {
                Answer::Error(m) => Answer::Error(format!("changeOfCoordinates: {m}")),
                other => other,
            }),
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

/// The argument that holds the options of an export of `symcrys`, and the keys it takes (symcrys
/// `checkOptions`).
pub fn options_of(name: &str) -> Option<(usize, &'static [&'static str])> {
    const TOLERANCE: &[&str] = &["tolerance"];
    Some(match name {
        "findPointGroup" => (1, &["axes", "uniqueAxis"]),
        "operations" | "generators" | "latticeBasis" | "describeOperations"
        | "symmetryDirections" | "wyckoffPositions" | "crystalForms" => (1, SETTING_KEYS),
        "symbol" => (1, &["setting", "axes", "uniqueAxis", "form"]),
        "siteSymmetry" | "wyckoffPosition" => (2, &["setting", "axes", "uniqueAxis", "tolerance"]),
        "orbit" | "tensorForm" => (2, SETTING_KEYS),
        "pointGroupOf"
        | "describeOperationsOf"
        | "isCentrosymmetricOf"
        | "isEnantiomorphicOf"
        | "allowedPropertiesOf" => (1, TOLERANCE),
        "siteSymmetryOf"
        | "orbitOf"
        | "residualOperationsOf"
        | "tensorFormOf"
        | "allowsPropertyOf"
        | "changeOfCoordinates" => (2, TOLERANCE),
        "rotateTensor" | "rotateTensors" => (3, TOLERANCE),
        "toVoigt" | "fromVoigt" => (2, &["factors", "tolerance"]),
        "isValidCell" => (1, &["minVolumeRatio"]),
        _ => return None,
    })
}

// --- the catalogue -------------------------------------------------------------------------------

/// The setting of a class an option object chooses.
fn class_setting(k: &Value, options: &Value) -> Result<Setting<CrystalClass>, Answer> {
    setting(key::<CrystalClass>(k)?, options)
}

/// Whether a value is the key of a class; anything but a string is not.
fn is_point_group_key(t: &Value) -> Value {
    json!(
        t.as_str()
            .is_some_and(|t| { t.parse::<CrystalClass>().is_ok_and(|c| c.to_string() == t) })
    )
}

/// The class a symbol names, with the setting it and the criteria choose: a symbol of a setting,
/// or a symbol of the class alone (Schoenflies), whose default setting the criteria may change;
/// `null` for a symbol of no class.
fn find_point_group(symbol: &Value, options: &Value) -> Reply {
    let t = text(symbol)?;
    let options = match options {
        Value::Null => Map::new(),
        o => o
            .as_object()
            .ok_or_else(|| refuse(format!("not an option object: {o}")))?
            .clone(),
    };
    // A symbol of a setting, else of the class alone; `null` where it names no class. A refusal
    // other than "no such symbol" is the answer.
    let found = match t.parse::<Setting<CrystalClass>>() {
        Ok(s) => {
            let mut with_symbol = options;
            with_symbol.insert("setting".into(), json!(t));
            setting(s.key(), &Value::Object(with_symbol))?
        }
        Err(Error::Parse { .. }) => match t.parse::<CrystalClass>() {
            Ok(c) => setting(c, &Value::Object(options))?,
            Err(Error::Parse { .. }) => return Ok(Value::Null),
            Err(e) => return Err(e.into()),
        },
        Err(e) => return Err(e.into()),
    };
    Ok(json!({ "key": found.key().to_string(), "setting": found.index() }))
}

fn point_group(c: CrystalClass) -> Value {
    json!({
        "key": c.to_string(),
        "crystalSystem": crystal_system_name(c.crystal_system()),
        "order": c.order(),
        "centrosymmetric": c.is_centrosymmetric(),
        "polar": c.is_polar(),
        "enantiomorphic": c.is_enantiomorphic(),
        "laueClass": c.laue_class().to_string(),
    })
}

fn settings(c: CrystalClass) -> Value {
    c.settings()
        .iter()
        .map(|s| {
            let mut v = json!({
                "index": s.index(),
                "symbol": s.symbol(),
                "fullSymbol": s.full_symbol(),
                "isDefault": s.is_default(),
            });
            if let Some(u) = s.unique_axis() {
                v["uniqueAxis"] = json!(unique_axis_name(u));
            }
            if let Some(a) = s.axes() {
                v["axes"] = json!(axes_name(a));
            }
            v
        })
        .collect()
}

/// Operations of a setting as symcrys writes them: the matrix W and its Cartesian form, the one
/// [`Setting::cartesian_operations`] gives for the same operation.
fn operations(s: Setting<CrystalClass>, ops: &[PointOp<3>]) -> Value {
    let all = s.operations();
    let cartesian = s.cartesian_operations();
    ops.iter()
        .map(|op| {
            let i = all
                .iter()
                .position(|o| o == op)
                .expect("a generator is an operation of its setting");
            json!({
                "matrix": op.linear_part().rows(),
                "cartesian": cartesian[i].matrix().rows(),
            })
        })
        .collect()
}

fn symbol(k: &Value, options: &Value) -> Reply {
    let s = class_setting(k, options)?;
    let c = s.key();
    Ok(json!(match field(options, "form") {
        Value::Null => s.symbol(),
        form => match text(form)? {
            "short" => s.symbol(),
            "full" => s.full_symbol(),
            "schoenflies" => c.schoenflies(),
            "shubnikov" => c.shubnikov(),
            other => return Err(refuse(format!("no form {other}"))),
        },
    }))
}

/// `LATTICE_SYMMETRY_DIRECTIONS`: the directions of each crystal family, those of its crystal
/// systems, which must agree.
fn lattice_symmetry_directions_by_family() -> Reply {
    let mut by_family = Map::new();
    for system in CRYSTAL_SYSTEMS {
        let directions: Value = lattice_symmetry_directions(system)
            .iter()
            .map(|set| set.iter().map(|d| json!(d.0)).collect::<Value>())
            .collect();
        let family = crystal_family_name(system.family());
        if let Some(other) = by_family.insert(family.to_string(), directions.clone())
            && other != directions
        {
            return Err(refuse(format!(
                "the crystal systems of the family {family} differ"
            )));
        }
    }
    Ok(Value::Object(by_family))
}

// --- descriptions --------------------------------------------------------------------------------

/// The lattice of the basis of a setting.
fn setting_lattice(s: Setting<CrystalClass>) -> Lattice<3> {
    Lattice::new(s.lattice_basis()).expect("the basis of a setting is a lattice")
}

/// Indices as numbers, for the functions of a lattice: exact, or refused above 2⁵³ in magnitude,
/// where a double does not hold every integer.
pub(super) fn float(indices: [i64; 3]) -> Result<[f64; 3], Answer> {
    // Safe integers of JavaScript: below 2⁵³ in magnitude.
    if indices.iter().all(|x| x.unsigned_abs() < 1 << 53) {
        #[allow(clippy::cast_precision_loss)]
        Ok(indices.map(|x| x as f64))
    } else {
        Err(refuse(format!(
            "indices beyond 2^53 have no exact double: {indices:?}"
        )))
    }
}

/// A lattice direction with its Cartesian unit vector in the basis of the setting.
pub(super) fn axis(l: &Lattice<3>, u: Uvw) -> Result<Value, Answer> {
    Ok(json!({ "lattice": u.0, "cartesian": l.direction(float(u.0)?)?.components() }))
}

pub(super) fn kind_name(kind: OperationKind) -> &'static str {
    match kind {
        OperationKind::Identity => "identity",
        OperationKind::Inversion => "inversion",
        OperationKind::Rotation => "rotation",
        OperationKind::Rotoinversion => "rotoinversion",
        OperationKind::Reflection => "reflection",
    }
}

pub(super) fn sense_name(sense: Sense) -> &'static str {
    match sense {
        Sense::Plus => "+",
        Sense::Minus => "-",
    }
}

pub(super) fn description(d: &OperationDescription, l: &Lattice<3>) -> Result<Value, Answer> {
    let mut v = json!({ "kind": kind_name(d.kind), "n": d.n });
    if let Some(u) = d.axis {
        v["axis"] = axis(l, u)?;
    }
    if let Some(s) = d.sense {
        v["sense"] = json!(sense_name(s));
    }
    Ok(v)
}

fn describe_operations(k: &Value, options: &Value) -> Reply {
    let s = class_setting(k, options)?;
    let l = setting_lattice(s);
    s.describe_operations()
        .iter()
        .map(|d| description(d, &l))
        .collect()
}

pub(super) fn symmetry_position(p: &SymmetryPosition, l: &Lattice<3>) -> Result<Value, Answer> {
    let directions = p
        .directions
        .iter()
        .map(|e| {
            let mut v = axis(l, e.direction)?;
            v["rotation"] = json!(e.rotation);
            v["rotoinversion"] = json!(e.rotoinversion);
            v["mirror"] = json!(e.mirror);
            Ok(v)
        })
        .collect::<Result<Vec<_>, Answer>>()?;
    let mut v = json!({ "position": p.position, "directions": directions });
    if let Some(symbol) = p.symbol {
        v["symbol"] = json!(symbol);
    }
    Ok(v)
}

fn symmetry_directions(k: &Value, options: &Value) -> Reply {
    let s = class_setting(k, options)?;
    let l = setting_lattice(s);
    s.symmetry_directions()
        .iter()
        .map(|p| symmetry_position(p, &l))
        .collect()
}

// --- directions and faces ------------------------------------------------------------------------

/// A direction input of symcrys: `{ uvw }`, `{ hkl }` or `{ cartesian }`.
pub(super) enum DirectionInput {
    Uvw(Uvw),
    Hkl(Hkl),
    Cartesian([f64; 3]),
}

pub(super) fn direction_input(v: &Value) -> Result<DirectionInput, Answer> {
    let fields = v
        .as_object()
        .filter(|o| o.len() == 1)
        .ok_or_else(|| refuse(format!("not one of uvw, hkl, cartesian: {v}")))?;
    let (name, value) = fields.iter().next().expect("one field");
    match name.as_str() {
        "uvw" => Ok(DirectionInput::Uvw(Uvw(integers(value)?))),
        "hkl" => Ok(DirectionInput::Hkl(Hkl(integers(value)?))),
        "cartesian" => Ok(DirectionInput::Cartesian(numbers(value)?)),
        other => Err(refuse(format!("no direction field {other}"))),
    }
}

pub(super) fn site(s: &SiteSymmetry, direction: &[f64; 3]) -> Value {
    json!({
        "operations": s.operations,
        "direction": direction,
        "multiplicity": s.multiplicity,
        "general": s.general,
    })
}

/// The site symmetry of a direction in a setting: of a lattice direction or a face exactly, with
/// its Cartesian unit vector (`Lattice::direction`, `Lattice::face_normal`); of a Cartesian
/// direction within the tolerance (`Setting::site_symmetry_with`).
fn site_symmetry(k: &Value, input: &Value, options: &Value) -> Reply {
    let s = class_setting(k, options)?;
    let t: Tolerance<Directions> = tolerance(options)?;
    let l = setting_lattice(s);
    Ok(match direction_input(input)? {
        DirectionInput::Uvw(u) => {
            site(&s.site_symmetry(u)?, l.direction(float(u.0)?)?.components())
        }
        DirectionInput::Hkl(h) => site(
            &s.site_symmetry(h)?,
            l.face_normal(float(h.0)?)?.components(),
        ),
        DirectionInput::Cartesian(v) => {
            let c = s.site_symmetry_with(Vector::new(v), t)?;
            json!({
                "operations": c.operations,
                "direction": c.direction.components(),
                "multiplicity": c.multiplicity,
                "general": c.general,
            })
        }
    })
}

pub(super) fn orbit_entries<D: Direction>(orbit: &[OrbitEntry<D>], name: &str) -> Value {
    orbit
        .iter()
        .map(|e| {
            let mut v = Map::new();
            v.insert(name.into(), json!(e.image.components()));
            v.insert("operations".into(), json!(e.operations));
            Value::Object(v)
        })
        .collect()
}

fn orbit(k: &Value, input: &Value, options: &Value) -> Reply {
    let s = class_setting(k, options)?;
    match direction_input(input)? {
        DirectionInput::Uvw(u) => Ok(orbit_entries(&s.orbit(u)?, "uvw")),
        DirectionInput::Hkl(h) => Ok(orbit_entries(&s.orbit(h)?, "hkl")),
        // symcrys refuses it; the crate answers (`orbit_with`) where it can.
        DirectionInput::Cartesian(v) => match s.orbit_with(Vector::new(v), Tolerance::default()) {
            Ok(_) => Err(Answer::Deviation(
                "A Cartesian direction on a setting of a point group",
            )),
            Err(_) => Err(refuse(
                "orbit gives faces or lattice directions, exactly; for a Cartesian vector use \
                 orbitOf with the operations of the key",
            )),
        },
    }
}

fn wyckoff(p: &WyckoffPosition) -> Value {
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "millerIndices": p.miller_indices().to_string(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    })
}

fn wyckoff_position(k: &Value, input: &Value, options: &Value) -> Reply {
    let s = class_setting(k, options)?;
    let t: Tolerance<Directions> = tolerance(options)?;
    match direction_input(input)? {
        DirectionInput::Uvw(u) => Ok(wyckoff(s.wyckoff_position(u)?)),
        DirectionInput::Hkl(h) => Ok(wyckoff(s.wyckoff_position(h)?)),
        DirectionInput::Cartesian(v) => Ok(wyckoff(s.wyckoff_position_with(Vector::new(v), t)?)),
    }
}

fn crystal_form(f: &CrystalForm) -> Value {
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

// --- a caller's Cartesian operations -------------------------------------------------------------

fn point_group_of(ops: &Value, options: &Value) -> Reply {
    let g = cartesian_group(ops, options)?;
    Ok(match g.point_group() {
        None => Value::Null,
        Some(p) => {
            let mut v = json!({ "key": p.key().to_string() });
            if let Some(s) = p.setting() {
                v["setting"] = json!(s.index());
            }
            v
        }
    })
}

pub(super) fn cartesian_description(d: &CartesianOperationDescription) -> Value {
    let mut v = json!({ "kind": kind_name(d.kind), "n": d.n });
    if let Some(a) = d.axis {
        v["axis"] = json!({ "cartesian": a.components() });
    }
    if let Some(s) = d.sense {
        v["sense"] = json!(sense_name(s));
    }
    v
}

/// Each operation of the caller described, in the caller's order (`CartesianOp::describe`).
fn describe_operations_of(ops: &Value, options: &Value) -> Reply {
    let t = tolerance(options)?;
    // The crate describes one operation, index 0; the index of the caller's list is set here.
    super::cartesian_operations(ops)?
        .iter()
        .enumerate()
        .map(|(i, op)| {
            let d = op.describe(t).map_err(|e| match e {
                Error::NotOrthogonal { deviation, .. } => Error::NotOrthogonal {
                    index: i,
                    deviation,
                },
                Error::NotCrystallographic { deviation, .. } => Error::NotCrystallographic {
                    index: i,
                    deviation,
                },
                e => e,
            })?;
            Ok(cartesian_description(&d))
        })
        .collect()
}

/// The group of a caller's operations, made and asked with the one tolerance of the options.
fn site_symmetry_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let g = cartesian_group(ops, options)?;
    let s = g.site_symmetry(&Vector::new(numbers(direction)?), tolerance(options)?)?;
    Ok(json!({
        "operations": s.operations,
        "direction": s.direction.components(),
        "multiplicity": s.multiplicity,
        "general": s.general,
    }))
}

fn orbit_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let g = cartesian_group(ops, options)?;
    let orbit = g.orbit(&Vector::new(numbers(direction)?), tolerance(options)?)?;
    Ok(orbit
        .iter()
        .map(|e| json!({ "direction": e.image.components(), "operations": e.operations }))
        .collect())
}

/// The operations a lattice keeps: the indices the crate gives, and the caller's records at them.
fn residual_operations(ops: &Value, basis: &Value, options: &Value) -> Reply {
    let records = list(ops)?;
    check_unitary(records)?;
    let operations = records
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let matrix = field(o, "matrix");
            PointOp::new(Matrix::new(integer_matrix::<3>(matrix)?), (), NonMagnetic).map_err(|e| {
                match e {
                    Error::NotUnimodular { determinant } => Answer::Error(format!(
                        "residualOperationsOf: the matrix of operation {i} has the determinant \
                         {determinant}, not ±1: it is no operation of a lattice: {}",
                        js_json(matrix)
                    )),
                    e => e.into(),
                }
            })
        })
        .collect::<Result<Vec<PointOp<3>>, Answer>>()?;
    let lattice = Lattice::new(matrix::<3>(basis)?)?;
    let indices = residual_operations_of(&operations, &lattice, tolerance(options)?)?;
    Ok(json!({
        "operations": indices.iter().map(|&i| records[i].clone()).collect::<Vec<_>>(),
        "indices": indices,
    }))
}

// --- tensors -------------------------------------------------------------------------------------

/// A tensor specification: the name of a property, or `{ rank, kind, intrinsic }` with the time
/// parity even where it is given.
fn spec(v: &Value) -> Result<TensorSpec, Answer> {
    if let Value::String(name) = v {
        return Ok(name.parse::<TensorProperty>()?.spec());
    }
    if let Some(first) = unknown_fields(v, &["rank", "kind", "timeParity", "intrinsic"]).first() {
        return Err(refuse(format!(
            "Unknown field {first} of a tensor specification (rank, kind, timeParity, intrinsic)"
        )));
    }
    match field(v, "timeParity") {
        Value::Null => {}
        p if text(p)? == "even" => {}
        p => {
            return Err(refuse(format!(
                "the time parity {p}: a crystal class takes time-even tensors"
            )));
        }
    }
    Ok(TensorSpec::new(
        TensorRank::new(count(field(v, "rank"))?)?,
        text(field(v, "kind"))?.parse::<TensorKind>()?,
        text(field(v, "intrinsic"))?.parse::<IntrinsicSymmetry>()?,
    )?)
}

pub(super) fn form(f: &TensorForm) -> Value {
    json!({
        "rank": f.rank().value(),
        "basis": f.basis(),
        "parameters": f.parameters(),
        "relations": f.relations(),
        "largestCoefficient": f.largest_coefficient(),
    })
}

fn tensor_form(k: &Value, s: &Value, options: &Value) -> Reply {
    let setting = class_setting(k, options)?;
    Ok(form(setting.tensor_form(spec(s)?)))
}

fn tensor_form_of(ops: &Value, s: &Value, options: &Value) -> Reply {
    let g = cartesian_group(ops, options)?;
    Ok(form(g.tensor_form(spec(s)?)?))
}

/// The tensor properties of a crystal class with their specifications, as symcrys writes
/// `TENSOR_PROPERTIES`, without the description in words, which the crate does not hold.
pub fn tensor_properties() -> Value {
    TensorProperty::ALL
        .iter()
        .map(|p| {
            let s = p.spec();
            let spec = json!({
                "rank": s.rank().value(),
                "kind": s.kind().to_string(),
                "intrinsic": s.intrinsic().to_string(),
            });
            (p.to_string(), json!({ "spec": spec }))
        })
        .collect::<serde_json::Map<String, Value>>()
        .into()
}

fn property(v: &Value) -> Result<TensorProperty, Answer> {
    Ok(text(v)?.parse()?)
}

fn property_names(properties: &[TensorProperty]) -> Value {
    properties.iter().map(ToString::to_string).collect()
}

fn allows_property(k: &Value, name: &Value) -> Reply {
    Ok(json!(
        key::<CrystalClass>(k)?.allows_property(property(name)?)
    ))
}

fn allows_property_of(ops: &Value, name: &Value, options: &Value) -> Reply {
    Ok(json!(
        cartesian_group(ops, options)?.allows_property(property(name)?)
    ))
}

pub(super) fn tensor(v: &Value, spec: TensorSpec) -> Result<Tensor, Answer> {
    let components = list(v)?
        .iter()
        .map(number)
        .collect::<Result<Vec<f64>, Answer>>()?;
    Ok(Tensor::new(spec, components, Tolerance::default())?)
}

/// A rotation, orthogonal within the tolerance of the options.
pub(super) fn rotation(v: &Value, options: &Value) -> Result<OrthogonalMatrix, Answer> {
    Ok(OrthogonalMatrix::new(matrix::<3>(v)?, tolerance(options)?)?)
}

fn rotate_tensor(t: &Value, r: &Value, s: &Value, options: &Value) -> Reply {
    let rotated = tensor(t, spec(s)?)?.rotated(&rotation(r, options)?)?;
    Ok(json!(rotated.components()))
}

/// Each tensor rotated by one matrix, or by the matrix of the same index.
fn rotate_tensors(ts: &Value, r: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?;
    let tensors = list(ts)?;
    let one = matrix::<3>(r).is_ok();
    let rotations = if one {
        vec![rotation(r, options)?; tensors.len()]
    } else {
        let rs = list(r)?;
        if rs.len() != tensors.len() {
            return Err(refuse("one matrix, or one per tensor"));
        }
        rs.iter()
            .map(|r| rotation(r, options))
            .collect::<Result<Vec<_>, Answer>>()?
    };
    tensors
        .iter()
        .zip(&rotations)
        .map(|(t, r)| Ok(json!(tensor(t, spec)?.rotated(r)?.components())))
        .collect()
}

pub(super) fn factors(options: &Value) -> Result<Vec<VoigtFactor>, Answer> {
    match field(options, "factors") {
        Value::Null => Err(refuse("give the factors of the index pairs")),
        v => list(v)?
            .iter()
            .map(|f| match integer(f)? {
                1 => Ok(VoigtFactor::One),
                2 => Ok(VoigtFactor::Two),
                other => Err(refuse(format!("a factor is 1 or 2, not {other}"))),
            })
            .collect(),
    }
}

pub(super) fn voigt_value(v: &Voigt) -> Value {
    match v {
        Voigt::Vector(x) => json!(x),
        Voigt::ThreeBySix(m) => json!(m),
        Voigt::SixByThree(m) => json!(m),
        Voigt::SixBySix(m) => json!(m),
    }
}

/// A Voigt array by its shape: 6 numbers, or 3 × 6, 6 × 3 or 6 × 6 rows.
pub(super) fn voigt(v: &Value) -> Result<Voigt, Answer> {
    let outer = list(v)?;
    if outer.first().is_some_and(Value::is_number) {
        return Ok(Voigt::Vector(numbers(v)?));
    }
    let width = outer
        .first()
        .map_or(0, |r| r.as_array().map_or(0, Vec::len));
    let row = |i: usize| -> &Value { &outer[i] };
    match (outer.len(), width) {
        (3, 6) => Ok(Voigt::ThreeBySix([
            numbers(row(0))?,
            numbers(row(1))?,
            numbers(row(2))?,
        ])),
        (6, 3) => {
            let mut m = [[0.0; 3]; 6];
            for (i, r) in m.iter_mut().enumerate() {
                *r = numbers(row(i))?;
            }
            Ok(Voigt::SixByThree(m))
        }
        (6, 6) => Ok(Voigt::SixBySix(matrix::<6>(v)?)),
        _ => Err(refuse(format!("no Voigt array: {v}"))),
    }
}

fn to_voigt(t: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?;
    let t = Tensor::new(
        spec,
        list(t)?
            .iter()
            .map(number)
            .collect::<Result<Vec<f64>, Answer>>()?,
        tolerance(options)?,
    )?;
    Ok(voigt_value(&t.to_voigt(&factors(options)?)?))
}

fn from_voigt(v: &Value, s: &Value, options: &Value) -> Reply {
    let t = Tensor::from_voigt(
        spec(s)?,
        &voigt(v)?,
        &factors(options)?,
        tolerance(options)?,
    )?;
    Ok(json!(t.components()))
}

// --- indices -------------------------------------------------------------------------------------

fn zone(h1: &Value, h2: &Value) -> Reply {
    Ok(match zone_axis(Hkl(integers(h1)?), Hkl(integers(h2)?))? {
        Some(u) => json!(u.0),
        None => Value::Null,
    })
}

fn miller_indices(symbolic: &Value, values: &Value) -> Reply {
    let letter = |l: &str| -> Result<Option<i64>, Answer> {
        match field(values, l) {
            Value::Null => Ok(None),
            v => integer(v).map(Some),
        }
    };
    let values = MillerValues {
        h: letter("h")?,
        k: letter("k")?,
        l: letter("l")?,
    };
    let indices: SymbolicIndices = text(symbolic)?.parse()?;
    Ok(json!(indices.substitute(values)?))
}

// --- the lattice ---------------------------------------------------------------------------------

pub(super) fn lattice(basis: &Value) -> Result<Lattice<3>, Answer> {
    Ok(Lattice::new(matrix::<3>(basis)?)?)
}

fn parameters(v: &Value) -> Result<CellParameters, Answer> {
    check_fields(
        v,
        &["a", "b", "c", "alpha", "beta", "gamma"],
        "latticeFromParameters: the record of the parameters",
    )?;
    let n = |name: &str| number(field(v, name));
    Ok(CellParameters {
        a: n("a")?,
        b: n("b")?,
        c: n("c")?,
        alpha: n("alpha")?,
        beta: n("beta")?,
        gamma: n("gamma")?,
    })
}

fn lattice_from_parameters(p: &Value) -> Reply {
    Ok(rows(parameters(p)?.lattice()?.basis().rows()))
}

fn lattice_parameters(basis: &Value) -> Reply {
    let p = lattice(basis)?.parameters();
    Ok(json!({
        "a": p.a, "b": p.b, "c": p.c, "alpha": p.alpha, "beta": p.beta, "gamma": p.gamma,
    }))
}

fn is_valid_cell(angles: &Value, options: &Value) -> Reply {
    check_fields(
        angles,
        &["alpha", "beta", "gamma", "a", "b", "c"],
        "isValidCell: the record of the angles",
    )?;
    let n = |name: &str| number(field(angles, name));
    let angles = CellAngles {
        alpha: n("alpha")?,
        beta: n("beta")?,
        gamma: n("gamma")?,
    };
    Ok(json!(match field(options, "minVolumeRatio") {
        Value::Null => angles.is_cell()?,
        r => angles.is_cell_with_volume_ratio(number(r)?)?,
    }))
}

/// A cell named by the fields of symcrys's `Cell`, a field left out taking the value of the
/// conventional cell in the standard setting (symcrys `docs/conventions.md`, "Cells of a lattice").
pub fn cell(lattice: BravaisLattice, fields: &Value) -> Result<LatticeCell, Answer> {
    use BravaisLattice as L;
    let name = |n: &str| -> Result<Option<&str>, Answer> {
        match field(fields, n) {
            Value::Null => Ok(None),
            v => text(v).map(Some),
        }
    };
    let index = match field(fields, "cell") {
        Value::Null => None,
        v => Some(count(v)?),
    };
    let centring = name("centring")?;
    let setting = name("setting")?;
    let no_cell = || refuse(format!("no {lattice} cell {fields}"));
    // A field it does not take, or one given as null, names no cell (symcrys `cellKey`).
    if !unknown_fields(fields, cell_fields(lattice)).is_empty()
        || fields
            .as_object()
            .is_some_and(|o| o.values().any(Value::is_null))
    {
        return Err(no_cell());
    }
    Ok(match lattice {
        L::MP | L::MS => {
            if !matches!(centring, None | Some("P")) {
                return Err(no_cell());
            }
            let m = MonoclinicCell {
                unique_axis: name("uniqueAxis")?.map_or(Ok(UniqueAxis::default()), str::parse)?,
                cell_choice: match field(fields, "cellChoice") {
                    Value::Null => CellChoice::One,
                    v => CellChoice::try_from(u8::try_from(count(v)?).map_err(|_| no_cell())?)?,
                },
            };
            if lattice == L::MP {
                LatticeCell::MP(m)
            } else {
                LatticeCell::MS(m)
            }
        }
        L::OP | L::OS | L::OI | L::OF => {
            let s = setting.map_or(Ok(OrthorhombicSetting::default()), str::parse)?;
            let own = match lattice {
                L::OP => "P",
                L::OS => "C",
                L::OI => "I",
                _ => "F",
            };
            let c = match (centring, index) {
                // The primitive cell is given for the setting abc only.
                (Some("P"), None) if lattice != L::OP && s == OrthorhombicSetting::default() => {
                    CentredOrthorhombicCell::Primitive
                }
                (None, None) => CentredOrthorhombicCell::Setting(s),
                (Some(c), None) if c == own => CentredOrthorhombicCell::Setting(s),
                _ => return Err(no_cell()),
            };
            match lattice {
                L::OP => LatticeCell::OP(s),
                L::OS => LatticeCell::OS(s),
                L::OI => LatticeCell::OI(c),
                _ => LatticeCell::OF(c),
            }
        }
        L::TP => LatticeCell::TP(match (centring, index) {
            (Some("C"), Some(1)) => PrimitiveTetragonalCell::C1,
            (Some("C"), Some(2)) => PrimitiveTetragonalCell::C2,
            (None | Some("P"), None) => PrimitiveTetragonalCell::Conventional,
            _ => return Err(no_cell()),
        }),
        L::TI => LatticeCell::TI(match (centring, index) {
            (Some("F"), Some(1)) => BodyCentredTetragonalCell::F1,
            (Some("F"), Some(2)) => BodyCentredTetragonalCell::F2,
            (Some("P"), None) => BodyCentredTetragonalCell::Primitive,
            (None | Some("I"), None) => BodyCentredTetragonalCell::Conventional,
            _ => return Err(no_cell()),
        }),
        L::HP => LatticeCell::HP(hexagonal_cell(centring, index).ok_or_else(no_cell)?),
        L::HR => LatticeCell::HR(
            rhombohedral_cell(centring, index, name("axes")?, setting)?.ok_or_else(no_cell)?,
        ),
        L::CI | L::CF => {
            let own = if lattice == L::CI { "I" } else { "F" };
            let c = match (centring, index) {
                (Some("P"), None) => CentredCubicCell::Primitive,
                (None, None) => CentredCubicCell::Conventional,
                (Some(c), None) if c == own => CentredCubicCell::Conventional,
                _ => return Err(no_cell()),
            };
            if lattice == L::CI {
                LatticeCell::CI(c)
            } else {
                LatticeCell::CF(c)
            }
        }
        L::AP | L::CP => match centring {
            None | Some("P") => lattice.conventional_cell(),
            _ => return Err(no_cell()),
        },
    })
}

/// The fields a cell of the lattice takes (symcrys `fieldsOf`).
fn cell_fields(lattice: BravaisLattice) -> &'static [&'static str] {
    use BravaisLattice as L;
    match lattice {
        L::MP => &["uniqueAxis", "cellChoice", "centring"],
        L::MS => &["uniqueAxis", "cellChoice"],
        L::OS => &["setting"],
        L::OP | L::OI | L::OF => &["setting", "centring"],
        L::TP | L::TI | L::HP => &["centring", "cell"],
        L::HR => &["axes", "cell", "setting", "centring"],
        _ => &["centring"],
    }
}

/// A cell of the hexagonal lattice hP by its centring and index.
fn hexagonal_cell(centring: Option<&str>, index: Option<usize>) -> Option<HexagonalCell> {
    use HexagonalCell as H;
    Some(match (centring, index) {
        (Some("C"), Some(1)) => H::C1,
        (Some("C"), Some(2)) => H::C2,
        (Some("C"), Some(3)) => H::C3,
        (Some("H"), Some(1)) => H::H1,
        (Some("H"), Some(2)) => H::H2,
        (Some("H"), Some(3)) => H::H3,
        (Some("D"), Some(1)) => H::D1,
        (Some("D"), Some(2)) => H::D2,
        (None | Some("P"), None) => H::Conventional,
        _ => return None,
    })
}

/// A cell of the rhombohedral lattice hR by its centring, index, axes and setting.
fn rhombohedral_cell(
    centring: Option<&str>,
    index: Option<usize>,
    axes: Option<&str>,
    setting: Option<&str>,
) -> Result<Option<RhombohedralCell>, Answer> {
    use RhombohedralCell as R;
    // A centred cell takes its index alone; rhombohedral axes have one cell; axes are hexagonal
    // or rhombohedral.
    if (centring.is_some() && (axes.is_some() || setting.is_some()))
        || !matches!(axes, None | Some("hexagonal" | "rhombohedral"))
    {
        return Ok(None);
    }
    Ok(Some(match (centring, index, axes) {
        (Some("C"), Some(1), _) => R::C1,
        (Some("C"), Some(2), _) => R::C2,
        (Some("C"), Some(3), _) => R::C3,
        (Some("A"), Some(1), _) => R::A1,
        (Some("A"), Some(2), _) => R::A2,
        (Some("A"), Some(3), _) => R::A3,
        (None, None, Some("rhombohedral")) if setting.is_none() => R::Rhombohedral,
        (None, _, Some("rhombohedral")) => return Ok(None),
        (None, k, _) => R::Hexagonal(
            match k {
                None | Some(1) => TripleHexagonalCell::R1,
                Some(2) => TripleHexagonalCell::R2,
                Some(3) => TripleHexagonalCell::R3,
                Some(_) => return Ok(None),
            },
            setting.map_or(Ok(RhombohedralSetting::Obverse), str::parse)?,
        ),
        _ => return Ok(None),
    }))
}

fn cell_change(lattice: &Value, from: &Value, to: &Value) -> Reply {
    let lattice: BravaisLattice = text(lattice)?.parse()?;
    let change = cell_transformation(cell(lattice, from)?, cell(lattice, to)?)?;
    Ok(json!({ "linearPart": change.linear_part().map(Rational::to_f64).rows() }))
}

/// A quantity changed in floating point.
type Map3 = fn(&CoordinateChange<3>, &Vector<f64, 3>) -> symcrys_next::Result<Vector<f64, 3>>;

/// A change of coordinates and the quantities it changes: the inverse, and each kind of quantity
/// given, the operations exactly.
fn change_of_coordinates(transformation: &Value, quantities: &Value, options: &Value) -> Reply {
    const WHO: &str = "changeOfCoordinates";
    const QUANTITIES: [&str; 5] = ["points", "directions", "planes", "metric", "operations"];
    if let Value::Array(ops) = field(quantities, "operations") {
        check_unitary(ops).map_err(|e| match e {
            Answer::Error(m) => Answer::Error(format!("{WHO}: {m}")),
            other => other,
        })?;
    }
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
    let linear = Matrix::new(matrix::<3>(field(transformation, "linearPart"))?);
    let shift = match field(transformation, "originShift") {
        Value::Null => [0.0; 3],
        v => numbers(v)?,
    };
    let change = CoordinateChange::from_f64(&linear, &Vector::new(shift), tolerance(options)?)?;
    let back = change.inverse()?;
    let mut out = json!({
        "inverse": {
            "linearPart": back.linear_part().map(Rational::to_f64).rows(),
            "originShift": back.origin_shift().to_f64().components(),
        },
    });
    let maps: [(&str, Map3); 3] = [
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
        out["metric"] = rows(change.metric(&Matrix::new(matrix::<3>(g)?))?.rows());
    }
    if let Value::Array(ops) = field(quantities, "operations") {
        out["operations"] = ops
            .iter()
            .enumerate()
            .map(|(n, o)| {
                check_fields(
                    o,
                    &["matrix", "translation", "cartesian", "timeReversal"],
                    &format!("{WHO}: operation {n}"),
                )?;
                let w = match field(o, "translation") {
                    Value::Null => [0.0; 3],
                    t => numbers(t)?,
                };
                let w = w
                    .map(Rational::from_f64)
                    .into_iter()
                    .collect::<symcrys_next::Result<Vec<Rational>>>()?;
                let op = AffineOp::new(
                    Matrix::new(operation_matrix(field(o, "matrix"), options)?),
                    Vector::new([w[0], w[1], w[2]]),
                    NonMagnetic,
                )
                .map_err(|e| unimodular(e, WHO, n, field(o, "matrix")))?;
                let changed = op.transformed(&change)?;
                Ok(json!({
                    "matrix": changed.linear_part().rows(),
                    "translation": changed.translation_part().map(Rational::to_f64).components(),
                }))
            })
            .collect::<Result<Value, Answer>>()?;
    }
    Ok(out)
}

/// A matrix W of a changed operation that is not unimodular, with symcrys's message; any other
/// refusal as it is.
pub(super) fn unimodular(e: Error, who: &str, n: usize, matrix: &Value) -> Answer {
    match e {
        Error::NotUnimodular { .. } => Answer::Error(format!(
            "{who}: the matrix W of operation {n} has det W = ±1, not {}",
            js_json(matrix)
        )),
        e => e.into(),
    }
}

/// The message symcrys gives where the crate refuses a call: formatted from the data of the error
/// and the arguments of the call, numbers as JavaScript writes them; for an error no pin of
/// symcrys names, the export followed by the crate's own message.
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
             change of basis between lattice bases (entries such as 1, 1/2, 1/3); to turn a tensor \
             by a rotation, use rotateTensor",
            js_number(*tolerance),
            js_number(*entry),
        ),
        (
            "residualOperationsOf",
            Error::NotClosed {
                left,
                right,
                product,
            },
        ) => {
            let tolerance = a(2)
                .get("tolerance")
                .and_then(Value::as_f64)
                .unwrap_or(EPSILON);
            format!(
                "residualOperationsOf: the kept operations are not closed under products: \
                 operation {left} and operation {right} keep the metric within the tolerance {}, \
                 their product, operation {product}, does not; the tolerance lies between two \
                 distortions of the cell {}: pass a smaller one to keep fewer operations or a \
                 larger one to keep more",
                js_number(tolerance),
                js_json(a(1)),
            )
        }
        (
            "metricTensor"
            | "reciprocalBasis"
            | "changeOfCoordinates"
            | "rotateTensor"
            | "rotateTensors"
            | "toVoigt"
            | "fromVoigt",
            Error::OutOfRange { .. },
        ) => format!(
            "{name}: the result cannot be represented: it, or a value on the way to it, lies \
             beyond the range of a double (about 1.8e308)"
        ),
        (name, error) => format!("{name}: {error}"),
    }
}

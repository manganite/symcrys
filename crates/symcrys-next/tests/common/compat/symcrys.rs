//! The entry point `symcrys`: the 32 crystal classes, the lattice and its indices, changes of
//! coordinates, and tensors without time reversal, through the API of the crate root.

use serde_json::{Map, Value, json};
use symcrys_next::crystal_classes::{
    BodyCentredTetragonalCell, BravaisLattice, CellAngles, CellChoice, CellParameters,
    CentredCubicCell, CentredOrthorhombicCell, CrystalClass, CrystalSystem, HexagonalCell,
    LatticeCell, MonoclinicCell, OrthorhombicSetting, PrimitiveTetragonalCell, RhombohedralCell,
    RhombohedralSetting, TripleHexagonalCell, UniqueAxis, cell_transformation,
};
use symcrys_next::{
    CartesianOperationDescription, CatalogueKey, CrystalForm, Direction, Directions, EPSILON,
    Error, Hkl, IntrinsicSymmetry, Lattice, Matrix, MillerValues, NonMagnetic,
    OperationDescription, OperationKind, OrbitEntry, OrthogonalMatrix, PointOp, Rational, Sense,
    Setting, SiteSymmetry, SymbolicIndices, SymmetryPosition, Tensor, TensorForm, TensorKind,
    TensorProperty, TensorRank, TensorSpec, Tolerance, Uvw, Vector, Voigt, VoigtFactor,
    WyckoffPosition, direction_from_four_indices, direction_to_four_indices,
    plane_from_four_indices, plane_to_four_indices, reduce_indices, residual_operations_of_with,
    zone_axis,
};

use super::{
    Answer, CRYSTAL_SYSTEMS, Reply, arg, axes_name, cartesian_group, check_unitary, count,
    crystal_family_name, crystal_system, crystal_system_name, field, integer, integers, key,
    lattice_system, lattice_system_name, list, matrix, not_compared, number, numbers, rows,
    setting, text, tolerance, unique_axis_name,
};

/// The answer of the crate to a call of an export of `symcrys`; `None` for an export the layer
/// does not map.
pub fn call(name: &str, args: Option<&[Value]>) -> Option<Reply> {
    let a = |i| arg(args, i);
    Some(match name {
        // Constants.
        "CRYSTAL_FORM_TYPES" => Ok(crystal_form_types()),
        "EPSILON" => Ok(json!(EPSILON)),
        "LATTICE_SYMMETRY_DIRECTIONS" => lattice_symmetry_directions_by_family(),
        "POINT_GROUP_KEYS" => Ok(CrystalClass::ALL.iter().map(ToString::to_string).collect()),
        "TENSOR_PROPERTIES" => Ok(tensor_properties()),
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
        "wyckoffPositions" => class_setting(a(0), a(1)).map(|s| {
            s.wyckoff_positions()
                .iter()
                .map(|p| wyckoff(s, p))
                .collect()
        }),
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
        "changeOfCoordinates" => change_of_coordinates(args),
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
        o => o.as_object().ok_or_else(not_compared)?.clone(),
    };
    // A symbol of a setting, else of the class alone; `null` where it names no class.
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
            // The pins give the axes of a trigonal group only. The crate's reader answers the
            // hexagonal axes of a hexagonal group as well: a reader of the API, no deviation in a
            // computed result.
            if let Some(a) = s
                .axes()
                .filter(|_| s.key().crystal_system() == CrystalSystem::Trigonal)
            {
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
            _ => return Err(not_compared()),
        },
    }))
}

/// `LATTICE_SYMMETRY_DIRECTIONS`: the directions of each crystal family, those of its crystal
/// systems, which must agree.
fn lattice_symmetry_directions_by_family() -> Reply {
    let mut by_family = Map::new();
    for system in CRYSTAL_SYSTEMS {
        // The directions of the default setting of a class of the system, those of its lattices.
        let class = CrystalClass::ALL
            .iter()
            .find(|c| c.crystal_system() == system)
            .expect("a system has classes");
        let directions: Value = class
            .default_setting()
            .symmetry_directions()
            .iter()
            .map(|p| {
                p.directions
                    .iter()
                    .map(|d| json!(d.direction.0))
                    .collect::<Value>()
            })
            .collect();
        let family = crystal_family_name(system.family());
        if let Some(other) = by_family.insert(family.to_string(), directions.clone())
            && other != directions
        {
            return Err(not_compared());
        }
    }
    Ok(Value::Object(by_family))
}

// --- descriptions --------------------------------------------------------------------------------

/// The lattice of the basis of a setting.
fn setting_lattice(s: Setting<CrystalClass>) -> Lattice<3> {
    Lattice::new(s.lattice_basis()).expect("the basis of a setting is a lattice")
}

/// Indices as numbers, for the functions of a lattice: exact below 2⁵³ in magnitude, the nearest
/// beyond.
#[allow(clippy::unnecessary_wraps)]
pub(super) fn float(indices: [i64; 3]) -> Result<[f64; 3], Answer> {
    #[allow(clippy::cast_precision_loss)]
    Ok(indices.map(|x| x as f64))
}

/// A lattice direction with its Cartesian unit vector in the basis of the setting.
pub(super) fn axis(l: &Lattice<3>, u: Uvw<3>) -> Result<Value, Answer> {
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

pub(super) fn description(d: &OperationDescription<3>, l: &Lattice<3>) -> Result<Value, Answer> {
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

pub(super) fn symmetry_position(p: &SymmetryPosition<3>, l: &Lattice<3>) -> Result<Value, Answer> {
    let directions = p
        .directions
        .iter()
        .map(|e| {
            let mut v = axis(l, e.direction)?;
            v["rotation"] = json!(e.rotation);
            v["rotoinversion"] = json!(e.rotoinversion);
            v["mirror"] = json!(e.has_mirror);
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
    Uvw(Uvw<3>),
    Hkl(Hkl<3>),
    Cartesian([f64; 3]),
}

pub(super) fn direction_input(v: &Value) -> Result<DirectionInput, Answer> {
    let fields = v
        .as_object()
        .filter(|o| o.len() == 1)
        .ok_or_else(not_compared)?;
    let (name, value) = fields.iter().next().expect("one field");
    match name.as_str() {
        "uvw" => Ok(DirectionInput::Uvw(Uvw(integers(value)?))),
        "hkl" => Ok(DirectionInput::Hkl(Hkl(integers(value)?))),
        "cartesian" => Ok(DirectionInput::Cartesian(numbers(value)?)),
        _ => Err(not_compared()),
    }
}

pub(super) fn site<D: symcrys_next::Site>(s: &SiteSymmetry<D>, direction: &[f64; 3]) -> Value {
    json!({
        "operations": s.operations,
        "direction": direction,
        "multiplicity": s.multiplicity,
        "general": s.is_general,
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
            let c = s.cartesian_group().site_symmetry_with(Vector::new(v), t)?;
            json!({
                "operations": c.operations,
                "direction": c.site.components(),
                "multiplicity": c.multiplicity,
                "general": c.is_general,
            })
        }
    })
}

pub(super) fn orbit_entries<D: Direction<3>>(orbit: &[OrbitEntry<D>], name: &str) -> Value {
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
        DirectionInput::Cartesian(_) => Err(not_compared()),
    }
}

/// A Wyckoff position of a setting as symcrys gives it: with the first face of the position, that
/// of its basic crystal form; the origin `o`, a position of no face, without.
fn wyckoff(s: Setting<CrystalClass>, p: &WyckoffPosition<3>) -> Value {
    let mut v = json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    });
    if let Some(f) = s
        .crystal_forms()
        .iter()
        .find(|f| f.letter() == p.letter() && f.is_basic())
    {
        v["millerIndices"] = json!(f.miller_indices().to_string());
    }
    v
}

/// The Wyckoff position of a lattice direction `[uvw]`: that of the point u,v,w, which a point
/// group moves as it moves the direction. The crate answers no position of a face or of a
/// Cartesian direction: the faces of a position are those of its crystal forms.
fn wyckoff_position(k: &Value, input: &Value, options: &Value) -> Reply {
    let s = class_setting(k, options)?;
    match direction_input(input)? {
        DirectionInput::Uvw(u) => {
            let mut point = [Rational::ZERO; 3];
            for (p, &x) in point.iter_mut().zip(&u.0) {
                *p = Rational::integer(x)?;
            }
            let point = Vector::new(point);
            Ok(wyckoff(s, s.wyckoff_position(point)?))
        }
        DirectionInput::Hkl(_) | DirectionInput::Cartesian(_) => Err(Answer::NotCompared(
            super::NO_POSITION_OF_A_DIRECTION.into(),
        )),
    }
}

fn crystal_form(f: &CrystalForm<3>) -> Value {
    let mut v = json!({
        "letter": f.letter().to_string(),
        "multiplicity": f.multiplicity(),
        "siteSymmetry": f.site_symmetry(),
        "basic": f.is_basic(),
        "formType": f.form_type().to_string(),
        "millerIndices": f.miller_indices().to_string(),
    });
    if let Some(c) = f.form_type().hhl_condition() {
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

pub(super) fn cartesian_description(d: &CartesianOperationDescription<3>) -> Value {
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
    super::cartesian_operations(ops)?
        .iter()
        .map(|op| Ok(cartesian_description(&op.describe_with(t)?)))
        .collect()
}

/// The group of a caller's operations, made and asked with the one tolerance of the options.
fn site_symmetry_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let t: Tolerance<Directions> = tolerance(options)?;
    let g = super::directions_group(&super::cartesian_operations(ops)?, options)?;
    let s = g.site_symmetry_with(Vector::new(numbers(direction)?), t)?;
    Ok(json!({
        "operations": s.operations,
        "direction": s.site.components(),
        "multiplicity": s.multiplicity,
        "general": s.is_general,
    }))
}

fn orbit_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let t: Tolerance<Directions> = tolerance(options)?;
    let g = super::directions_group(&super::cartesian_operations(ops)?, options)?;
    let orbit = g.orbit_with(Vector::new(numbers(direction)?), t)?;
    Ok(orbit
        .iter()
        .map(|e| json!({ "direction": e.image.components(), "operations": e.operations }))
        .collect())
}

/// The operations a lattice keeps: the indices the crate gives, and the caller's records at them.
fn residual_operations(ops: &Value, basis: &Value, options: &Value) -> Reply {
    let records = list(ops)?;
    check_unitary(records)?;
    let tolerance = tolerance(options)?;
    let operations = records
        .iter()
        .map(|o| {
            let w = super::integer_matrix::<3>(field(o, "matrix"))?;
            Ok(PointOp::new(Matrix::new(w), (), NonMagnetic)?)
        })
        .collect::<Result<Vec<PointOp<3>>, Answer>>()?;
    let lattice = Lattice::new(matrix::<3>(basis)?)?;
    let indices = residual_operations_of_with(&operations, &lattice, tolerance)?;
    Ok(json!({
        "operations": indices.iter().map(|&i| records[i].clone()).collect::<Vec<_>>(),
        "indices": indices,
    }))
}

// --- tensors -------------------------------------------------------------------------------------

/// A tensor specification: the name of a property, or `{ rank, kind, intrinsic }` with the time
/// parity even where it is given.
fn spec(v: &Value) -> Result<TensorSpec, Answer> {
    if v.is_string() {
        return Ok(property(v)?.spec());
    }
    if !v.is_object() {
        return Err(not_compared());
    }
    match field(v, "timeParity") {
        Value::Null => {}
        p if text(p)? == "even" => {}
        _ => return Err(not_compared()),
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
        "largestCoefficient": f.basis().iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs())),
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

/// The kinds of crystal forms with their number of faces and eigensymmetry, without their names.
pub fn crystal_form_types() -> Value {
    symcrys_next::crystal_classes::CrystalFormType::ALL
        .iter()
        .map(|t| {
            let record = json!({
                "faces": t.faces(),
                "eigensymmetry": t.eigensymmetry().to_string(),
            });
            (t.to_string(), record)
        })
        .collect::<serde_json::Map<String, Value>>()
        .into()
}

/// The tensor properties with their specifications, without their descriptions.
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

/// A property of the crystal classes by its name.
fn property(v: &Value) -> Result<TensorProperty, Answer> {
    v.as_str()
        .and_then(|t| t.parse().ok())
        .ok_or_else(not_compared)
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
    let property = property(name)?;
    Ok(json!(
        cartesian_group(ops, options)?.allows_property(property)
    ))
}

pub(super) fn tensor(v: &Value, spec: TensorSpec) -> Result<Tensor<3>, Answer> {
    let components = list(v)?
        .iter()
        .map(number)
        .collect::<Result<Vec<f64>, Answer>>()?;
    Ok(Tensor::<3>::new(spec, components)?)
}

/// A rotation, orthogonal within the tolerance of the options.
pub(super) fn rotation(v: &Value, options: &Value) -> Result<OrthogonalMatrix<3>, Answer> {
    Ok(OrthogonalMatrix::new_with(
        matrix::<3>(v)?,
        tolerance(options)?,
    )?)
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
            return Err(not_compared());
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
        Value::Null => Err(not_compared()),
        v => list(v)?
            .iter()
            .map(|f| match integer(f)? {
                1 => Ok(VoigtFactor::One),
                2 => Ok(VoigtFactor::Two),
                _ => Err(not_compared()),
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
        _ => Err(not_compared()),
    }
}

fn to_voigt(t: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?;
    let t = Tensor::<3>::new_with(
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
    let t = Tensor::<3>::from_voigt_with(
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
    let indices: SymbolicIndices<3> = text(symbolic)?.parse()?;
    Ok(json!(indices.substitute(values)?))
}

// --- the lattice ---------------------------------------------------------------------------------

pub(super) fn lattice(basis: &Value) -> Result<Lattice<3>, Answer> {
    Ok(Lattice::new(matrix::<3>(basis)?)?)
}

fn parameters(v: &Value) -> Result<CellParameters, Answer> {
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
    let n = |name: &str| number(field(angles, name));
    let angles = CellAngles {
        alpha: n("alpha")?,
        beta: n("beta")?,
        gamma: n("gamma")?,
    };
    Ok(json!(match field(options, "minVolumeRatio") {
        Value::Null => angles.is_cell()?,
        // A ratio of symcrys's own, applied here to the cell the crate accepts.
        r =>
            angles.is_cell()?
                && crate::common::volume_ratio(angles.alpha, angles.beta, angles.gamma) > number(r)?,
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
    let no_cell = || not_compared();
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

/// A change of coordinates and the quantities it changes, the operations without time reversal.
fn change_of_coordinates(args: Option<&[Value]>) -> Reply {
    super::change_of_coordinates::<3, NonMagnetic>(args, &|_| Ok(NonMagnetic), false)
}

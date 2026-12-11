//! The entry point `symcrys/magnetic`: the 122 magnetic point groups, their tensors with a time
//! parity and a caller's operations with time reversal, through the module `magnetic_point_groups`
//! and the crate root. The lattice, its indices and cells are those of `symcrys`.

use serde_json::{Value, json};
use symcrys_next::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys_next::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys_next::{
    CartesianGroup, CartesianOp, CatalogueKey, IntrinsicSymmetry, Lattice, Magnetic,
    MagneticTensorProperty, MagneticTensorSpec, Matrix, PointOp, Setting, Tensor, TensorKind,
    TensorRank, TensorSpec, Tolerance, Vector, VoigtFactor, residual_operations_of_with,
};

use super::symcrys::{
    DirectionInput, cartesian_description, description, direction_input, factors, float, form,
    orbit_entries, rotation, site, symmetry_position, tensor, voigt, voigt_value,
};
use super::{
    Answer, Reply, arg, axes_name, count, crystal_system_name, field, key, lattice_system_name,
    list, matrix, not_compared, numbers, rows, setting, text, tolerance, unique_axis_name,
};

/// The answer of the crate to a call of an export of `symcrys/magnetic`; `None` for an export
/// the layer does not map.
pub fn call(name: &str, args: Option<&[Value]>) -> Option<Reply> {
    let a = |i| arg(args, i);
    Some(match name {
        // The lattice, its indices and cells: the same functions as in `symcrys`.
        "EPSILON"
        | "LATTICE_SYMMETRY_DIRECTIONS"
        | "crystalFamily"
        | "holohedry"
        | "reduceIndices"
        | "planeToFourIndices"
        | "planeFromFourIndices"
        | "directionToFourIndices"
        | "directionFromFourIndices"
        | "zoneAxis"
        | "millerIndices"
        | "latticeFromParameters"
        | "latticeParameters"
        | "metricTensor"
        | "reciprocalBasis"
        | "angleBetweenDirections"
        | "angleBetweenPlanes"
        | "faceNormal"
        | "isValidCell"
        | "cellTransformation" => return super::symcrys::call(name, args),
        // Constants.
        "POINT_GROUP_KEYS" => Ok(MagneticPointGroup::ALL
            .iter()
            .map(ToString::to_string)
            .collect()),
        "CRYSTAL_CLASS_KEYS" => Ok(CrystalClass::ALL.iter().map(ToString::to_string).collect()),
        "GREY_POINT_GROUP_KEYS" => Ok(CrystalClass::ALL
            .iter()
            .map(|&c| MagneticPointGroup::Grey(c).to_string())
            .collect()),
        "BLACK_WHITE_POINT_GROUP_KEYS" => Ok(BlackWhitePointGroup::ALL
            .iter()
            .map(ToString::to_string)
            .collect()),
        "TENSOR_PROPERTIES" => Ok(tensor_properties()),
        // The catalogue.
        // Anything but a string is not a key.
        "isPointGroupKey" => Ok(json!(a(0).as_str().is_some_and(|t| {
            t.parse::<MagneticPointGroup>()
                .is_ok_and(|g| g.to_string() == t)
        }))),
        "findPointGroup" => find_point_group(a(0), a(1)),
        "pointGroup" => key(a(0)).map(point_group),
        "pointGroups" => Ok(MagneticPointGroup::ALL
            .iter()
            .map(|&g| point_group(g))
            .collect()),
        "settings" => key(a(0)).map(settings),
        "operations" => group_setting(a(0), a(1)).map(|s| operations(s, s.operations())),
        "generators" => group_setting(a(0), a(1)).map(|s| operations(s, s.generators())),
        "symbol" => symbol(a(0), a(1)),
        "latticeSystems" => key::<MagneticPointGroup>(a(0)).map(|g| {
            g.lattice_systems()
                .iter()
                .map(|&l| lattice_system_name(l))
                .collect()
        }),
        "latticeBasis" => group_setting(a(0), a(1)).map(|s| rows(s.lattice_basis().rows())),
        // Descriptions.
        "describeOperations" => describe_operations(a(0), a(1)),
        "symmetryDirections" => symmetry_directions(a(0), a(1)),
        // Directions and faces.
        "siteSymmetry" => site_symmetry(a(0), a(1), a(2)),
        "orbit" => orbit(a(0), a(1), a(2)),
        // A caller's Cartesian operations.
        "pointGroupOf" => point_group_of(a(0), a(1)),
        "describeOperationsOf" => describe_operations_of(a(0), a(1)),
        "isCentrosymmetricOf" => group(a(0), a(1)).map(|g| json!(g.is_centrosymmetric())),
        "isEnantiomorphicOf" => group(a(0), a(1)).map(|g| json!(g.is_enantiomorphic())),
        "siteSymmetryOf" => site_symmetry_of(a(0), a(1), a(2)),
        "orbitOf" => orbit_of(a(0), a(1), a(2)),
        "residualOperationsOf" => residual_operations(a(0), a(1), a(2)),
        // Tensors.
        "tensorForm" => tensor_form(a(0), a(1), a(2)),
        "allowsProperty" => allows_property(a(0), a(1)),
        "allowedProperties" => {
            key::<MagneticPointGroup>(a(0)).map(|g| property_names(g.allowed_properties()))
        }
        "tensorFormOf" => tensor_form_of(a(0), a(1), a(2)),
        "allowsPropertyOf" => allows_property_of(a(0), a(1), a(2)),
        "allowedPropertiesOf" => group(a(0), a(1)).map(|g| property_names(g.allowed_properties())),
        "rotateTensor" => rotate_tensor(a(0), a(1), a(2), a(3)),
        "rotateTensors" => rotate_tensors(a(0), a(1), a(2), a(3)),
        "toVoigt" => to_voigt(a(0), a(1), a(2)),
        "fromVoigt" => from_voigt(a(0), a(1), a(2)),
        "changeOfCoordinates" => change_of_coordinates(args),
        _ => return None,
    })
}

// --- the catalogue -------------------------------------------------------------------------------

/// The setting of a magnetic point group an option object chooses.
fn group_setting(k: &Value, options: &Value) -> Result<Setting<MagneticPointGroup>, Answer> {
    setting(key::<MagneticPointGroup>(k)?, options)
}

/// The group a symbol names, with the setting it and the criteria choose; `null` for a symbol of
/// no group.
fn find_point_group(symbol: &Value, options: &Value) -> Reply {
    let t = text(symbol)?;
    let mut options = match options {
        Value::Null => serde_json::Map::new(),
        o => o.as_object().ok_or_else(not_compared)?.clone(),
    };
    let found = match t.parse::<Setting<MagneticPointGroup>>() {
        Ok(s) => {
            options.insert("setting".into(), json!(t));
            setting(s.key(), &Value::Object(options))?
        }
        Err(symcrys_next::Error::Parse { .. }) => match t.parse::<MagneticPointGroup>() {
            Ok(g) => setting(g, &Value::Object(options))?,
            Err(symcrys_next::Error::Parse { .. }) => return Ok(Value::Null),
            Err(e) => return Err(e.into()),
        },
        Err(e) => return Err(e.into()),
    };
    Ok(json!({ "key": found.key().to_string(), "setting": found.index() }))
}

fn point_group(g: MagneticPointGroup) -> Value {
    json!({
        "key": g.to_string(),
        "type": match g {
            MagneticPointGroup::White(_) => "I",
            MagneticPointGroup::Grey(_) => "II",
            MagneticPointGroup::BlackWhite(_) => "III",
        },
        "crystalClass": g.crystal_class().to_string(),
        "crystalSystem": crystal_system_name(g.crystal_system()),
        "order": g.order(),
        "centrosymmetric": g.is_centrosymmetric(),
        "polar": g.is_polar(),
        "enantiomorphic": g.is_enantiomorphic(),
        "laueClass": g.laue_class().to_string(),
    })
}

fn settings(g: MagneticPointGroup) -> Value {
    g.settings()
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

/// Operations of a setting as symcrys writes them: the matrix W, its Cartesian form and the time
/// reversal.
fn operations(s: Setting<MagneticPointGroup>, ops: &[PointOp<3, Magnetic>]) -> Value {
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
                "timeReversal": op.has_time_reversal(),
            })
        })
        .collect()
}

fn symbol(k: &Value, options: &Value) -> Reply {
    let s = group_setting(k, options)?;
    let g = s.key();
    Ok(json!(match field(options, "form") {
        Value::Null => s.symbol(),
        form => match text(form)? {
            "short" => s.symbol(),
            "full" => s.full_symbol(),
            "schoenflies" => g.schoenflies(),
            "shubnikov" => g.shubnikov(),
            _ => return Err(not_compared()),
        },
    }))
}

// --- descriptions --------------------------------------------------------------------------------

/// The lattice of the basis of a setting.
fn setting_lattice(s: Setting<MagneticPointGroup>) -> Lattice<3> {
    Lattice::new(s.lattice_basis()).expect("the basis of a setting is a lattice")
}

fn describe_operations(k: &Value, options: &Value) -> Reply {
    let s = group_setting(k, options)?;
    let l = setting_lattice(s);
    s.describe_operations()
        .iter()
        .map(|d| {
            let mut v = description(d, &l)?;
            v["timeReversal"] = json!(d.has_time_reversal);
            Ok(v)
        })
        .collect()
}

fn symmetry_directions(k: &Value, options: &Value) -> Reply {
    let s = group_setting(k, options)?;
    let l = setting_lattice(s);
    s.symmetry_directions()
        .iter()
        .map(|p| symmetry_position(p, &l))
        .collect()
}

// --- directions and faces ------------------------------------------------------------------------

fn site_symmetry(k: &Value, input: &Value, options: &Value) -> Reply {
    let s = group_setting(k, options)?;
    let t: Tolerance<symcrys_next::Directions> = tolerance(options)?;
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

fn orbit(k: &Value, input: &Value, options: &Value) -> Reply {
    let s = group_setting(k, options)?;
    match direction_input(input)? {
        DirectionInput::Uvw(u) => Ok(orbit_entries(&s.orbit(u)?, "uvw")),
        DirectionInput::Hkl(h) => Ok(orbit_entries(&s.orbit(h)?, "hkl")),
        DirectionInput::Cartesian(_) => Err(not_compared()),
    }
}

// --- a caller's Cartesian operations -------------------------------------------------------------

/// The time reversal of a record: `false` where it is absent and `optional` holds.
fn time_reversal(o: &Value, optional: bool) -> Result<Magnetic, Answer> {
    match o.get("timeReversal") {
        None if optional => Ok(Magnetic(false)),
        Some(Value::Bool(t)) => Ok(Magnetic(*t)),
        _ => Err(not_compared()),
    }
}

/// A caller's Cartesian operations with their time reversal, `false` where it is absent and
/// `optional` holds.
fn cartesian_operations(
    v: &Value,
    optional: bool,
) -> Result<Vec<CartesianOp<3, Magnetic>>, Answer> {
    list(v)?
        .iter()
        .map(|o| {
            let m = matrix::<3>(field(o, "cartesian"))?;
            Ok(CartesianOp::new(m, time_reversal(o, optional)?)?)
        })
        .collect()
}

/// The group of a caller's operations, each with its time reversal, made with the tolerance of
/// the options.
fn group(operations: &Value, options: &Value) -> Result<CartesianGroup<3, Magnetic>, Answer> {
    Ok(CartesianGroup::new_with(
        &cartesian_operations(operations, false)?,
        tolerance(options)?,
    )?)
}

fn point_group_of(ops: &Value, options: &Value) -> Reply {
    let g = group(ops, options)?;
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

/// Each operation of the caller described, with its time reversal, in the caller's order.
fn describe_operations_of(ops: &Value, options: &Value) -> Reply {
    let t = tolerance(options)?;
    cartesian_operations(ops, false)?
        .iter()
        .map(|op| {
            let d = op.describe_with(t)?;
            let mut v = cartesian_description(&d);
            v["timeReversal"] = json!(d.has_time_reversal);
            Ok(v)
        })
        .collect()
}

fn site_symmetry_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let t: Tolerance<symcrys_next::Directions> = tolerance(options)?;
    let g = super::directions_group(&cartesian_operations(ops, true)?, options)?;
    let s = g.site_symmetry_with(Vector::new(numbers(direction)?), t)?;
    Ok(json!({
        "operations": s.operations,
        "direction": s.site.components(),
        "multiplicity": s.multiplicity,
        "general": s.is_general,
    }))
}

fn orbit_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let t: Tolerance<symcrys_next::Directions> = tolerance(options)?;
    let g = super::directions_group(&cartesian_operations(ops, true)?, options)?;
    let orbit = g.orbit_with(Vector::new(numbers(direction)?), t)?;
    Ok(orbit
        .iter()
        .map(|e| json!({ "direction": e.image.components(), "operations": e.operations }))
        .collect())
}

/// The operations a lattice keeps: the indices the crate gives, and the caller's records at them.
fn residual_operations(ops: &Value, basis: &Value, options: &Value) -> Reply {
    let records = list(ops)?;
    let operations = records
        .iter()
        .map(|o| {
            let w = super::integer_matrix::<3>(field(o, "matrix"))?;
            Ok(PointOp::new(Matrix::new(w), (), time_reversal(o, false)?)?)
        })
        .collect::<Result<Vec<PointOp<3, Magnetic>>, Answer>>()?;
    let lattice = Lattice::new(matrix::<3>(basis)?)?;
    let indices = residual_operations_of_with(&operations, &lattice, tolerance(options)?)?;
    Ok(json!({
        "operations": indices.iter().map(|&i| records[i].clone()).collect::<Vec<_>>(),
        "indices": indices,
    }))
}

// --- tensors -------------------------------------------------------------------------------------

/// A tensor specification with its time parity: the name of a property, or
/// `{ rank, kind, timeParity, intrinsic }`.
fn spec(v: &Value) -> Result<MagneticTensorSpec, Answer> {
    if v.is_string() {
        return Ok(property(v)?.spec());
    }
    if !v.is_object() {
        return Err(not_compared());
    }
    let rank = TensorRank::new(count(field(v, "rank"))?)?;
    let kind = text(field(v, "kind"))?.parse::<TensorKind>()?;
    let parity = match v.get("timeParity") {
        Some(Value::String(p)) if p == "even" || p == "odd" => p.parse()?,
        _ => return Err(not_compared()),
    };
    let intrinsic = text(field(v, "intrinsic"))?.parse::<IntrinsicSymmetry>()?;
    Ok(MagneticTensorSpec::new(
        TensorSpec::new(rank, kind, intrinsic)?,
        parity,
    ))
}

fn tensor_form(k: &Value, s: &Value, options: &Value) -> Reply {
    let setting = group_setting(k, options)?;
    Ok(form(setting.tensor_form(spec(s)?)))
}

fn tensor_form_of(ops: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?;
    let g = group(ops, options)?;
    Ok(form(g.tensor_form(spec)?))
}

/// The tensor properties with their specifications and time parities, without their
/// descriptions.
pub fn tensor_properties() -> Value {
    MagneticTensorProperty::ALL
        .iter()
        .map(|p| {
            let s = p.spec();
            let spec = json!({
                "rank": s.spec().rank().value(),
                "kind": s.spec().kind().to_string(),
                "timeParity": s.time_parity().to_string(),
                "intrinsic": s.spec().intrinsic().to_string(),
            });
            (p.to_string(), json!({ "spec": spec }))
        })
        .collect::<serde_json::Map<String, Value>>()
        .into()
}

/// A property by its name.
fn property(v: &Value) -> Result<MagneticTensorProperty, Answer> {
    v.as_str()
        .and_then(|t| t.parse().ok())
        .ok_or_else(not_compared)
}

fn property_names(properties: &[MagneticTensorProperty]) -> Value {
    properties.iter().map(ToString::to_string).collect()
}

fn allows_property(k: &Value, name: &Value) -> Reply {
    Ok(json!(
        key::<MagneticPointGroup>(k)?.allows_property(property(name)?)
    ))
}

fn allows_property_of(ops: &Value, name: &Value, options: &Value) -> Reply {
    let property = property(name)?;
    Ok(json!(group(ops, options)?.allows_property(property)))
}

/// A rotation does not depend on the time parity: the tensor of the specification without it.
fn rotate_tensor(t: &Value, r: &Value, s: &Value, options: &Value) -> Reply {
    let rotated = tensor(t, spec(s)?.spec())?.rotated(&rotation(r, options)?)?;
    Ok(json!(rotated.components()))
}

/// Each tensor rotated by one matrix, or by the matrix of the same index.
fn rotate_tensors(ts: &Value, r: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?.spec();
    let tensors = list(ts)?;
    let rotations = if matrix::<3>(r).is_ok() {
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

/// The Voigt factors of the options, or where they leave them out those of a named property
/// (`[2]` for `piezomagnetic`), which the crate takes as an argument.
fn factors_of(s: &Value, options: &Value) -> Result<Vec<VoigtFactor>, Answer> {
    let named = s
        .as_str()
        .and_then(|p| p.parse::<MagneticTensorProperty>().ok())
        .and_then(MagneticTensorProperty::voigt_factors);
    match named {
        Some(f) if options.get("factors").is_none() => Ok(f.to_vec()),
        _ => factors(options),
    }
}

fn to_voigt(t: &Value, s: &Value, options: &Value) -> Reply {
    to_voigt_with(t, spec(s)?.spec(), options, &factors_of(s, options)?)
}

fn to_voigt_with(t: &Value, spec: TensorSpec, options: &Value, factors: &[VoigtFactor]) -> Reply {
    let t = Tensor::<3>::new_with(
        spec,
        list(t)?
            .iter()
            .map(super::number)
            .collect::<Result<Vec<f64>, Answer>>()?,
        tolerance(options)?,
    )?;
    Ok(voigt_value(&t.to_voigt(factors)?))
}

fn from_voigt(v: &Value, s: &Value, options: &Value) -> Reply {
    from_voigt_with(v, spec(s)?.spec(), options, &factors_of(s, options)?)
}

fn from_voigt_with(v: &Value, spec: TensorSpec, options: &Value, factors: &[VoigtFactor]) -> Reply {
    let t = Tensor::<3>::from_voigt_with(spec, &voigt(v)?, factors, tolerance(options)?)?;
    Ok(json!(t.components()))
}

// --- changes of coordinates ----------------------------------------------------------------------

/// A change of coordinates and the quantities it changes, the operations with their time
/// reversal, `false` where a record leaves it out.
fn change_of_coordinates(args: Option<&[Value]>) -> Reply {
    super::change_of_coordinates::<3, Magnetic>(args, &|o| time_reversal(o, true), true)
}

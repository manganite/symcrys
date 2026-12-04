//! The entry point `symcrys/magnetic`: the 122 magnetic point groups, their tensors with a time
//! parity and a caller's operations with time reversal, through the surface `magnetic` and the
//! crate root. The lattice, its indices and cells are those of `symcrys`.

use serde_json::{Value, json};
use symcrys_next::magnetic::{
    BlackWhitePointGroup, MagneticPointGroup, MagneticTensorProperty, MagneticTensorSpec,
};
use symcrys_next::{
    AffineOp, CartesianGroup, CartesianOp, CatalogueKey, CoordinateChange, CrystalClass,
    IntrinsicSymmetry, Lattice, Magnetic, Matrix, PointOp, Rational, Setting, Tensor, TensorKind,
    TensorRank, TensorSpec, Tolerance, Vector, VoigtFactor, residual_operations_of,
};

use super::symcrys::{
    DirectionInput, cartesian_description, description, direction_input, factors, float, form,
    orbit_entries, rotation, site, symmetry_position, tensor, unimodular, voigt, voigt_value,
};
use super::{
    Answer, Reply, arg, axes_name, check_fields, count, crystal_system_name, field, integer_matrix,
    js_json, key, lattice_system_name, list, matrix, numbers, operation_matrix, refuse, rows,
    setting, text, tolerance, unique_axis_name, unknown_fields,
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
        "TENSOR_PROPERTIES" => Err(Answer::Deviation(
            "`TENSOR_PROPERTIES` of symcrys gives each property with its specification",
        )),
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
        "changeOfCoordinates" => change_of_coordinates(a(0), a(1), a(2)),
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
        o => o
            .as_object()
            .ok_or_else(|| refuse(format!("not an option object: {o}")))?
            .clone(),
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
            if let Some(a) = s.axes() {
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
                "timeReversal": op.reverses_time(),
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
            other => return Err(refuse(format!("no form {other}"))),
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
            v["timeReversal"] = json!(d.reverses_time);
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
            let c = s.site_symmetry_with(Vector::new(v), tolerance(options)?)?;
            json!({
                "operations": c.operations,
                "direction": c.direction.components(),
                "multiplicity": c.multiplicity,
                "general": c.general,
            })
        }
    })
}

fn orbit(k: &Value, input: &Value, options: &Value) -> Reply {
    let s = group_setting(k, options)?;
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

// --- a caller's Cartesian operations -------------------------------------------------------------

/// A value as symcrys's `shown` writes it: `undefined` for a field that is absent.
fn shown(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".into(), js_json)
}

/// The time reversal a record must give, true or false (symcrys `checkTimeReversal`).
pub fn required_time_reversal(o: &Value, i: usize) -> Result<Magnetic, Answer> {
    match o.get("timeReversal") {
        Some(Value::Bool(t)) => Ok(Magnetic(*t)),
        other => Err(refuse(format!(
            "Operation {i}: timeReversal must be true or false, not {}; an operation of the \
             magnetic API says whether it is combined with time reversal",
            shown(other)
        ))),
    }
}

/// The time reversal a record may give: `false` where it is absent, refused where it is neither
/// true nor false (symcrys `checkOptionalTimeReversal`, `who` the export).
pub fn optional_time_reversal(o: &Value, i: usize, who: &str) -> Result<Magnetic, Answer> {
    match o.get("timeReversal") {
        None => Ok(Magnetic(false)),
        Some(Value::Bool(t)) => Ok(Magnetic(*t)),
        other => Err(refuse(format!(
            "{who}: operation {i}: timeReversal must be true, false or absent, not {}",
            shown(other)
        ))),
    }
}

/// The records of the exports that check their time reversal before their options
/// (`residualOperationsOf`, `changeOfCoordinates`).
pub fn records_first(name: &str, args: Option<&[Value]>) -> Result<(), Answer> {
    match (name, arg(args, 0), arg(args, 1)) {
        ("residualOperationsOf", Value::Array(records), _) => records
            .iter()
            .enumerate()
            .try_for_each(|(i, o)| required_time_reversal(o, i).map(|_| ())),
        ("changeOfCoordinates", _, quantities) => match field(quantities, "operations") {
            Value::Array(ops) => ops.iter().enumerate().try_for_each(|(i, o)| {
                optional_time_reversal(o, i, "changeOfCoordinates").map(|_| ())
            }),
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

/// A caller's Cartesian operations with their time reversal: required, or for `who` (the exports
/// that take it as optional) `false` where it is absent.
fn cartesian_operations(
    v: &Value,
    who: Option<&str>,
) -> Result<Vec<CartesianOp<Magnetic>>, Answer> {
    let records = list(v)?;
    let reversals = |records: &[Value]| -> Result<Vec<Magnetic>, Answer> {
        records
            .iter()
            .enumerate()
            .map(|(i, o)| match who {
                None => required_time_reversal(o, i),
                Some(who) => optional_time_reversal(o, i, who),
            })
            .collect()
    };
    // `orbitOf` checks the time reversal first, the others the records and their matrices.
    let early = if who == Some("orbitOf") {
        Some(reversals(records)?)
    } else {
        None
    };
    let matrices = records
        .iter()
        .enumerate()
        .map(|(i, o)| {
            check_fields(
                o,
                &["matrix", "cartesian", "timeReversal"],
                &format!("Operation {i}"),
            )?;
            matrix::<3>(field(o, "cartesian"))
        })
        .collect::<Result<Vec<_>, Answer>>()?;
    let reversals = match early {
        Some(r) => r,
        None => reversals(records)?,
    };
    matrices
        .into_iter()
        .zip(reversals)
        .map(|(m, t)| Ok(CartesianOp::new(m, t)?))
        .collect()
}

/// The group of a caller's operations, made with the tolerance of the options; their time
/// reversal required, or optional for `who`.
fn group_of(
    operations: &Value,
    options: &Value,
    who: Option<&str>,
) -> Result<CartesianGroup<Magnetic>, Answer> {
    Ok(CartesianGroup::new(
        &cartesian_operations(operations, who)?,
        tolerance(options)?,
    )?)
}

/// The group of a caller's operations, each with its time reversal.
fn group(operations: &Value, options: &Value) -> Result<CartesianGroup<Magnetic>, Answer> {
    group_of(operations, options, None)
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
    cartesian_operations(ops, None)?
        .iter()
        .enumerate()
        .map(|(i, op)| {
            // The crate describes one operation, index 0; the index of the caller's list is set
            // here.
            let d = op.describe(t).map_err(|e| match e {
                symcrys_next::Error::NotOrthogonal { deviation, .. } => {
                    symcrys_next::Error::NotOrthogonal {
                        index: i,
                        deviation,
                    }
                }
                symcrys_next::Error::NotCrystallographic { deviation, .. } => {
                    symcrys_next::Error::NotCrystallographic {
                        index: i,
                        deviation,
                    }
                }
                e => e,
            })?;
            let mut v = cartesian_description(&d);
            v["timeReversal"] = json!(d.reverses_time);
            Ok(v)
        })
        .collect()
}

fn site_symmetry_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let g = group_of(ops, options, Some("siteSymmetryOf"))?;
    let s = g.site_symmetry(&Vector::new(numbers(direction)?), tolerance(options)?)?;
    Ok(json!({
        "operations": s.operations,
        "direction": s.direction.components(),
        "multiplicity": s.multiplicity,
        "general": s.general,
    }))
}

fn orbit_of(ops: &Value, direction: &Value, options: &Value) -> Reply {
    let g = group_of(ops, options, Some("orbitOf"))?;
    let orbit = g.orbit(&Vector::new(numbers(direction)?), tolerance(options)?)?;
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
        .enumerate()
        .map(|(i, o)| {
            let matrix = field(o, "matrix");
            PointOp::new(
                Matrix::new(integer_matrix::<3>(matrix)?),
                (),
                required_time_reversal(o, i)?,
            )
            .map_err(|e| match e {
                symcrys_next::Error::NotUnimodular { determinant } => Answer::Error(format!(
                    "residualOperationsOf: the matrix of operation {i} has the determinant \
                     {determinant}, not ±1: it is no operation of a lattice: {}",
                    js_json(matrix)
                )),
                e => e.into(),
            })
        })
        .collect::<Result<Vec<PointOp<3, Magnetic>>, Answer>>()?;
    let lattice = Lattice::new(matrix::<3>(basis)?)?;
    let indices = residual_operations_of(&operations, &lattice, tolerance(options)?)?;
    Ok(json!({
        "operations": indices.iter().map(|&i| records[i].clone()).collect::<Vec<_>>(),
        "indices": indices,
    }))
}

// --- tensors -------------------------------------------------------------------------------------

/// A tensor specification with its time parity: the name of a property, or
/// `{ rank, kind, timeParity, intrinsic }`.
fn spec(v: &Value) -> Result<MagneticTensorSpec, Answer> {
    if let Value::String(name) = v {
        return Ok(name.parse::<MagneticTensorProperty>()?.spec());
    }
    if let Some(first) = unknown_fields(v, &["rank", "kind", "timeParity", "intrinsic"]).first() {
        return Err(refuse(format!(
            "Unknown field {first} of a tensor specification (rank, kind, timeParity, intrinsic)"
        )));
    }
    // In symcrys's order: rank, kind, time parity, intrinsic symmetry.
    let rank = TensorRank::new(count(field(v, "rank"))?)?;
    let kind = text(field(v, "kind"))?.parse::<TensorKind>()?;
    let parity = match v.get("timeParity") {
        Some(Value::String(p)) if p == "even" || p == "odd" => p.parse()?,
        other => {
            let hint = match other.and_then(Value::as_str) {
                Some("i") => " ('i' is 'even')",
                Some("c") => " ('c' is 'odd')",
                _ => "",
            };
            return Err(refuse(format!(
                "The time parity of a tensor is 'even' or 'odd', not {}{hint}",
                shown(other)
            )));
        }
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

/// The specification first, then the operations, as symcrys reads them.
fn tensor_form_of(ops: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?;
    let g = group(ops, options)?;
    Ok(form(g.tensor_form(spec)?))
}

/// The tensor properties with their specifications and time parities, as symcrys writes
/// `TENSOR_PROPERTIES`, without the description in words, which the crate does not hold.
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

fn property(v: &Value) -> Result<MagneticTensorProperty, Answer> {
    Ok(text(v)?.parse()?)
}

fn property_names(properties: &[MagneticTensorProperty]) -> Value {
    properties.iter().map(ToString::to_string).collect()
}

fn allows_property(k: &Value, name: &Value) -> Reply {
    Ok(json!(
        key::<MagneticPointGroup>(k)?.allows_property(property(name)?)
    ))
}

/// The property first, then the operations, as symcrys reads them.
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

/// The factors of a named property where the options leave them out: symcrys supplies them (`[2]`
/// for `piezomagnetic`), the crate takes them always, so that an answer with them is the recorded
/// deviation.
fn supplied_factors(s: &Value, options: &Value) -> Option<&'static [VoigtFactor]> {
    if options.get("factors").is_some() {
        return None;
    }
    s.as_str()?
        .parse::<MagneticTensorProperty>()
        .ok()?
        .voigt_factors()
}

/// The deviation where the crate answers with the supplied factors, its refusal where it does not.
fn deviation_with(answer: Reply) -> Reply {
    answer.and(Err(Answer::Deviation("A tensor is a value checked once")))
}

/// The specification first, then the factors, as symcrys resolves them.
fn to_voigt(t: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?.spec();
    if let Some(supplied) = supplied_factors(s, options) {
        return deviation_with(to_voigt_with(t, spec, options, supplied));
    }
    to_voigt_with(t, spec, options, &factors(options)?)
}

fn to_voigt_with(t: &Value, spec: TensorSpec, options: &Value, factors: &[VoigtFactor]) -> Reply {
    let t = Tensor::new(
        spec,
        list(t)?
            .iter()
            .map(super::number)
            .collect::<Result<Vec<f64>, Answer>>()?,
        tolerance(options)?,
    )?;
    Ok(voigt_value(&t.to_voigt(factors)?))
}

/// The specification first, then the factors, as symcrys resolves them.
fn from_voigt(v: &Value, s: &Value, options: &Value) -> Reply {
    let spec = spec(s)?.spec();
    if let Some(supplied) = supplied_factors(s, options) {
        return deviation_with(from_voigt_with(v, spec, options, supplied));
    }
    from_voigt_with(v, spec, options, &factors(options)?)
}

fn from_voigt_with(v: &Value, spec: TensorSpec, options: &Value, factors: &[VoigtFactor]) -> Reply {
    let t = Tensor::from_voigt(spec, &voigt(v)?, factors, tolerance(options)?)?;
    Ok(json!(t.components()))
}

// --- changes of coordinates ----------------------------------------------------------------------

/// A quantity changed in floating point.
type Map3 = fn(&CoordinateChange<3>, &Vector<f64, 3>) -> symcrys_next::Result<Vector<f64, 3>>;

/// A change of coordinates and the quantities it changes, the operations with their time reversal.
fn change_of_coordinates(transformation: &Value, quantities: &Value, options: &Value) -> Reply {
    const WHO: &str = "changeOfCoordinates";
    const QUANTITIES: [&str; 5] = ["points", "directions", "planes", "metric", "operations"];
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
                    optional_time_reversal(o, n, WHO)?,
                )
                .map_err(|e| unimodular(e, WHO, n, field(o, "matrix")))?;
                let changed = op.transformed(&change)?;
                let mut v = json!({
                    "matrix": changed.linear_part().rows(),
                    "translation": changed.translation_part().map(Rational::to_f64).components(),
                });
                if o.get("timeReversal").is_some() {
                    v["timeReversal"] = json!(changed.reverses_time());
                }
                Ok(v)
            })
            .collect::<Result<Value, Answer>>()?;
        // Time reversal for every operation or for none, checked after the change.
        let given = |o: &Value| o.get("timeReversal").is_some();
        if let (Some(with), Some(without)) = (
            ops.iter().position(given),
            ops.iter().position(|o| !given(o)),
        ) {
            return Err(refuse(format!(
                "{WHO}: operation {with} has timeReversal and operation {without} has not: give \
                 timeReversal for every operation or for none"
            )));
        }
    }
    Ok(out)
}

//! The compatibility layer of the API pins: a call of the API of symcrys as `api.pins.json` records
//! it (entry point, export, arguments), made through the public API of the crate, and its answer
//! written as the JSON symcrys gives. The layer converts arguments and answers; what the answer
//! holds is computed by the crate.
//!
//! An answer is a value, a refusal, a pin whose difference from symcrys `tests/pins/DEVIATIONS.md`
//! records, or a pin the public API gives no answer for. Values agree with the pinned ones as JSON,
//! numbers within the rounding of the pins to 12 decimals; a refusal agrees with a pinned error of
//! the class `RangeError` with the same message, formatted as symcrys words it from the data of the
//! crate's error.

pub mod magnetic;
pub mod plane;
pub mod symcrys;

use std::fmt::Display;
use std::str::FromStr;

use serde_json::{Value, json};
use symcrys_next::magnetic::MagneticPointGroup;
use symcrys_next::{
    AffineOp, CartesianGroup, CartesianOp, CatalogueKey, CoordinateChange, CrystalClass,
    CrystalFamily, CrystalSystem, Error, LatticeAxes, LatticeSystem, Matrix, NonMagnetic, Rational,
    Setting, TimeReversal, Tolerance, ToleranceKind, UniqueAxis, Vector,
};

use super::pins::Outcome;

/// What the crate answers to a call of symcrys.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// The value, as symcrys writes it.
    Value(Value),
    /// A refusal with the message symcrys gives: formatted from the crate's error and the
    /// arguments, or the layer's own for an argument symcrys refuses before it computes (a text
    /// that is no key).
    Error(String),
    /// A refusal of the crate, before its message is formatted as symcrys words it.
    Refused(Error),
    /// A pin whose difference from symcrys is recorded in `tests/pins/DEVIATIONS.md`: the first
    /// words of the entry that records it.
    Deviation(&'static str),
    /// A pin the public API of the crate gives no answer for: why.
    Unsupported(&'static str),
}

impl From<Error> for Answer {
    fn from(e: Error) -> Self {
        Self::Refused(e)
    }
}

/// The answer of a call: a value, or every other answer.
pub type Reply = Result<Value, Answer>;

/// The answer of the crate to a call of an export of an entry point of symcrys; `None` for an
/// entry point or an export the layer does not map. A constant has no arguments.
pub fn call(entry: &str, name: &str, args: Option<&[Value]>) -> Option<Answer> {
    // An input symcrys reads otherwise than the crate: the answer to the input as symcrys reads
    // it is the recorded deviation where the crate gives one, the crate's refusal where not.
    let reply = match read_as_symcrys(entry, name, args) {
        Some((read, cited)) => {
            entry_call(entry, name, Some(&read))?.and(Err(Answer::Deviation(cited)))
        }
        None => match entry_call(entry, name, args)? {
            // A tensor without its index symmetry, which symcrys rotates: the rotation of the
            // tensor made zero decides whether the rest of the call is answered.
            Err(Answer::Refused(Error::NotIndexSymmetric { .. }))
                if name == "rotateTensor" || name == "rotateTensors" =>
            {
                let mut zeroed = args.unwrap_or_default().to_vec();
                zeroed[0] = zero_numbers(&zeroed[0]);
                entry_call(entry, name, Some(&zeroed))?.and(Err(Answer::Deviation(TENSOR_VALUE)))
            }
            reply => reply,
        },
    };
    Some(match reply {
        Ok(value) => Answer::Value(value),
        Err(Answer::Refused(e)) if entry == "symcrys/plane" => {
            Answer::Error(plane::message(name, args, &e))
        }
        Err(Answer::Refused(e)) => Answer::Error(symcrys::message(name, args, &e)),
        Err(answer) => answer,
    })
}

/// Every number of a value made 0, the rest kept: a tensor with the index symmetry of any
/// specification, of the shape given.
fn zero_numbers(v: &Value) -> Value {
    match v {
        Value::Number(_) => json!(0),
        Value::Array(a) => Value::Array(a.iter().map(zero_numbers).collect()),
        other => other.clone(),
    }
}

/// The arguments as symcrys reads them, where it reads them otherwise than the crate, with the
/// first words of the entry of `tests/pins/DEVIATIONS.md` that records it:
/// - the setting `6̅` of -6 in the point-group entries, which symcrys reads as -6;
/// - in `residualOperationsOf`, W within 10⁻⁹ of integers, which symcrys reads as those integers;
/// - in `changeOfCoordinates`, a number of P, of the shift or of a translation of 2²⁴ or more in
///   magnitude, which symcrys refuses (the arguments stay).
#[allow(clippy::float_cmp)] // an entry with a fraction is no integer
fn read_as_symcrys(
    entry: &str,
    name: &str,
    args: Option<&[Value]>,
) -> Option<(Vec<Value>, &'static str)> {
    let args = args?;
    if matches!(entry, "symcrys" | "symcrys/magnetic")
        && args.first() == Some(&json!("-6"))
        && let Some((i, _)) = symcrys::options_of(name)
        && let Some(Value::String(s)) = args.get(i).and_then(|o| o.get("setting"))
        && ["6\u{305}", "6\u{304}", "6\u{af}"]
            .contains(&s.split_whitespace().collect::<String>().as_str())
    {
        let mut read = args.to_vec();
        read[i]["setting"] = json!("-6");
        return Some((read, SETTING_NAMED));
    }
    if name == "residualOperationsOf" {
        let records = args.first()?.as_array()?;
        let near = |x: f64| (x - x.round()).abs() < 1e-9;
        let mut any = false;
        let read: Vec<Value> = records
            .iter()
            .map(|o| {
                let entries = o.get("matrix").and_then(Value::as_array);
                let numbers: Option<Vec<Vec<f64>>> = entries.and_then(|rows| {
                    rows.iter()
                        .map(|r| r.as_array()?.iter().map(Value::as_f64).collect())
                        .collect()
                });
                match numbers {
                    Some(m)
                        if m.iter().flatten().all(|&x| near(x))
                            && m.iter().flatten().any(|&x| x.fract() != 0.0) =>
                    {
                        any = true;
                        let mut o = o.clone();
                        o["matrix"] = json!(
                            m.iter()
                                .map(|r| r.iter().map(|x| x.round()).collect::<Vec<_>>())
                                .collect::<Vec<_>>()
                        );
                        o
                    }
                    _ => o.clone(),
                }
            })
            .collect();
        if any {
            let mut all = args.to_vec();
            all[0] = Value::Array(read);
            return Some((all, RESIDUAL_DEVIATION));
        }
    }
    if name == "changeOfCoordinates" {
        let large = |v: Option<&Value>| {
            fn any(v: &Value) -> bool {
                match v {
                    Value::Number(n) => n.as_f64().is_some_and(|x| x.abs() >= 16_777_216.0),
                    Value::Array(a) => a.iter().any(any),
                    _ => false,
                }
            }
            v.is_some_and(any)
        };
        let t = args.first();
        let ops = args
            .get(1)
            .and_then(|q| q.get("operations"))
            .and_then(Value::as_array);
        if large(t.and_then(|t| t.get("linearPart")))
            || large(t.and_then(|t| t.get("originShift")))
            || ops.is_some_and(|ops| ops.iter().any(|o| large(o.get("translation"))))
        {
            return Some((args.to_vec(), SIMPLEST_FRACTION));
        }
    }
    None
}

/// The answer of an entry point to a call, before refusals are worded as symcrys words them.
fn entry_call(entry: &str, name: &str, args: Option<&[Value]>) -> Option<Reply> {
    Some(match entry {
        "symcrys" => {
            // The records first where symcrys checks them first, then the options.
            let checked = symcrys::records_first(name, args).and_then(|()| {
                symcrys::options_of(name).map_or(Ok(()), |(i, keys)| {
                    check_options(name, args.and_then(|a| a.get(i)), keys)
                })
            });
            match checked {
                Ok(()) => symcrys::call(name, args)?,
                Err(refusal) => Err(refusal),
            }
        }
        "symcrys/magnetic" => {
            // The records first where symcrys checks them first, then the options.
            let checked = magnetic::records_first(name, args).and_then(|()| {
                symcrys::options_of(name).map_or(Ok(()), |(i, keys)| {
                    check_options(name, args.and_then(|a| a.get(i)), keys)
                })
            });
            match checked {
                Ok(()) => magnetic::call(name, args)?,
                Err(refusal) => Err(refusal),
            }
        }
        "symcrys/plane" => {
            // The options first: no export of the plane checks a record before them.
            let checked = plane::options_of(name).map_or(Ok(()), |(i, keys)| {
                check_options(name, args.and_then(|a| a.get(i)), keys)
            });
            match checked {
                Ok(()) => plane::call(name, args)?,
                Err(refusal) => Err(refusal),
            }
        }
        _ => return None,
    })
}

/// A number as JavaScript writes it (`Number.prototype.toString`): positional from 10⁻⁶ to below
/// 10²¹, else with an exponent (`1e-7`, `1e+21`); the shortest digits that read back, as Rust's;
/// `0` for −0, `Infinity`, `-Infinity` and `NaN`.
pub fn js_number(x: f64) -> String {
    let magnitude = x.abs();
    if x == 0.0 {
        return "0".into();
    }
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if (1e-6..1e21).contains(&magnitude) {
        return format!("{x}");
    }
    let text = format!("{x:e}");
    match text.split_once('e') {
        Some((digits, exponent)) if !exponent.starts_with('-') => format!("{digits}e+{exponent}"),
        _ => text,
    }
}

/// A JSON value as JavaScript's `JSON.stringify` writes it: no spaces, numbers as [`js_number`];
/// the keys of an object in the order of their names, as `serde_json` reads them.
pub fn js_json(v: &Value) -> String {
    match v {
        Value::Number(n) => match (n.as_i64(), n.as_u64(), n.as_f64()) {
            (Some(i), _, _) => i.to_string(),
            (_, Some(u), _) => u.to_string(),
            (_, _, Some(x)) => js_number(x),
            _ => n.to_string(),
        },
        Value::Array(a) => format!("[{}]", a.iter().map(js_json).collect::<Vec<_>>().join(",")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, x)| format!("{}:{}", Value::String(k.clone()), js_json(x)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => other.to_string(),
    }
}

/// Whether an answer agrees with a pinned outcome: a value with an equal value
/// ([`same`]), a refusal with a pinned error. A deviation or an unsupported pin agrees with
/// nothing; it is counted apart.
pub fn agree(got: &Answer, pinned: &Outcome) -> bool {
    match (got, pinned) {
        (Answer::Value(v), Outcome::Value(p)) => same(v, p),
        (Answer::Error(m), Outcome::Error { class, message }) => {
            class == "RangeError" && m == message
        }
        _ => false,
    }
}

/// Whether a value equals a pinned one as JSON: the same structure and keys, strings and booleans
/// equal, numbers within the rounding of the pins to 12 decimals, or of `f64` (8 units of the last
/// place) where that is coarser. A pinned `null` agrees with nothing: `json!` writes a number that
/// is not finite as `null`, so that it would hide one.
pub fn same(got: &Value, pinned: &Value) -> bool {
    match (got, pinned) {
        (_, Value::Null) => false,
        (Value::Number(a), Value::Number(p)) => {
            let (a, p) = (
                a.as_f64().unwrap_or(f64::NAN),
                p.as_f64().unwrap_or(f64::NAN),
            );
            (a - p).abs() <= 1e-12_f64.max(p.abs() * 8.0 * f64::EPSILON)
        }
        (Value::Array(a), Value::Array(p)) => {
            a.len() == p.len() && a.iter().zip(p).all(|(x, y)| same(x, y))
        }
        (Value::Object(a), Value::Object(p)) => {
            a.len() == p.len() && a.iter().all(|(k, x)| p.get(k).is_some_and(|y| same(x, y)))
        }
        _ => got == pinned,
    }
}

// --- reading arguments ---------------------------------------------------------------------------

/// A refusal of the layer, for an argument that is not of the shape symcrys takes.
pub fn refuse(what: impl Display) -> Answer {
    Answer::Error(what.to_string())
}

/// The argument `i` of a call, `null` where it is left out.
pub fn arg(args: Option<&[Value]>, i: usize) -> &Value {
    args.and_then(|a| a.get(i)).unwrap_or(&Value::Null)
}

/// A number.
pub fn number(v: &Value) -> Result<f64, Answer> {
    v.as_f64()
        .ok_or_else(|| refuse(format!("not a number: {v}")))
}

/// An integer.
pub fn integer(v: &Value) -> Result<i64, Answer> {
    v.as_i64()
        .or_else(|| {
            // An integer written as a number with a fraction of zero, within the range of `i64`
            // ([−2⁶³, 2⁶³), where the cast does not saturate).
            let x = v.as_f64()?;
            if !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&x) {
                return None;
            }
            #[allow(clippy::cast_possible_truncation)]
            let i = x as i64;
            #[allow(clippy::cast_precision_loss, clippy::float_cmp)]
            (i as f64 == x).then_some(i)
        })
        .ok_or_else(|| refuse(format!("not an integer: {v}")))
}

/// A non-negative integer.
pub fn count(v: &Value) -> Result<usize, Answer> {
    v.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| refuse(format!("not a count: {v}")))
}

/// A string.
pub fn text(v: &Value) -> Result<&str, Answer> {
    v.as_str()
        .ok_or_else(|| refuse(format!("not a string: {v}")))
}

/// A list.
pub fn list(v: &Value) -> Result<&[Value], Answer> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| refuse(format!("not a list: {v}")))
}

/// A list of `N` numbers.
pub fn numbers<const N: usize>(v: &Value) -> Result<[f64; N], Answer> {
    let a = list(v)?;
    if a.len() != N {
        return Err(refuse(format!("not {N} numbers: {v}")));
    }
    let mut out = [0.0; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = number(x)?;
    }
    Ok(out)
}

/// A list of `N` integers.
pub fn integers<const N: usize>(v: &Value) -> Result<[i64; N], Answer> {
    let a = list(v)?;
    if a.len() != N {
        return Err(refuse(format!("not {N} integers: {v}")));
    }
    let mut out = [0; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = integer(x)?;
    }
    Ok(out)
}

/// A matrix of `N` rows of `N` numbers.
pub fn matrix<const N: usize>(v: &Value) -> Result<[[f64; N]; N], Answer> {
    let rows = list(v)?;
    if rows.len() != N {
        return Err(refuse(format!("not {N} rows: {v}")));
    }
    let mut out = [[0.0; N]; N];
    for (o, row) in out.iter_mut().zip(rows) {
        *o = numbers(row)?;
    }
    Ok(out)
}

/// A matrix of `N` rows of `N` integers.
pub fn integer_matrix<const N: usize>(v: &Value) -> Result<[[i64; N]; N], Answer> {
    let rows = list(v)?;
    if rows.len() != N {
        return Err(refuse(format!("not {N} rows: {v}")));
    }
    let mut out = [[0; N]; N];
    for (o, row) in out.iter_mut().zip(rows) {
        *o = integers(row)?;
    }
    Ok(out)
}

/// The option keys `setting`, `axes`, `uniqueAxis` (symcrys `SETTING_KEYS`).
pub const SETTING_KEYS: &[&str] = &["setting", "axes", "uniqueAxis"];

/// Refuses an option object of `name` that is no object (`null` too) or has a key not among `keys`,
/// with symcrys's message (`checkOptions`); options left out are none. Unknown keys are named in
/// the order of their names, as `serde_json` reads an object, where symcrys names them as given.
pub fn check_options(name: &str, options: Option<&Value>, keys: &[&str]) -> Result<(), Answer> {
    let shown = keys.join(", ");
    match options {
        None => Ok(()),
        Some(Value::Object(o)) => {
            let unknown: Vec<String> = o
                .keys()
                .filter(|k| !keys.contains(&k.as_str()))
                .map(|k| Value::String(k.clone()).to_string())
                .collect();
            if unknown.is_empty() {
                Ok(())
            } else {
                Err(refuse(format!(
                    "{name} takes the options {shown}, not {}",
                    unknown.join(", ")
                )))
            }
        }
        Some(other) => Err(refuse(format!(
            "{name} takes its options as an object {{ {shown} }}, not {}",
            js_json(other)
        ))),
    }
}

/// The fields of a record not among `fields`, each as a JSON string, in the order of their names;
/// none for a value that is no object.
pub fn unknown_fields(record: &Value, fields: &[&str]) -> Vec<String> {
    record.as_object().map_or_else(Vec::new, |o| {
        o.keys()
            .filter(|k| !fields.contains(&k.as_str()))
            .map(|k| Value::String(k.clone()).to_string())
            .collect()
    })
}

/// Refuses a record with a field not among `fields`, with symcrys's message (`checkFields`);
/// `what` names the record.
pub fn check_fields(record: &Value, fields: &[&str], what: &str) -> Result<(), Answer> {
    let unknown = unknown_fields(record, fields);
    if unknown.is_empty() {
        return Ok(());
    }
    Err(refuse(format!(
        "{what} has the unknown field{} {} (it takes {})",
        if unknown.len() > 1 { "s" } else { "" },
        unknown.join(", "),
        fields.join(", ")
    )))
}

/// The first words of the entry of `tests/pins/DEVIATIONS.md` on a caller's Cartesian operations.
pub const CARTESIAN_DEVIATION: &str = "A caller's Cartesian operations are a `CartesianGroup`";

/// The group of a caller's Cartesian operations for `siteSymmetryOf` and `orbitOf`, made with the
/// tolerance of the options, which symcrys takes for operations from the one for directions, and
/// whether the answer is the recorded deviation: where the crate does not take the tolerance for
/// operations (the group is then made at the largest one it takes, the double below its bound
/// 0.1, as symcrys holds one above it to 0.1), and where the list is no whole group, each element
/// once, of at most 200 elements.
pub fn directions_group<T: symcrys_next::TimeReversal>(
    ops: &[CartesianOp<T>],
    options: &Value,
) -> Result<(CartesianGroup<T>, bool), Answer> {
    let Ok(t) = tolerance::<symcrys_next::Operations>(options) else {
        let largest = f64::from_bits(0.1_f64.to_bits() - 1);
        return Ok((CartesianGroup::new(ops, Tolerance::new(largest)?)?, true));
    };
    let g = CartesianGroup::new(ops, t)?;
    // symcrys answers the whole group, each element once, of at most 200 elements, and the empty
    // list otherwise than the crate; generators and a repeated operation it refuses.
    // Equal as symcrys compares them: within the tolerance, at least `EPSILON`.
    let within = t.value().max(symcrys_next::EPSILON);
    let once = ops.iter().enumerate().all(|(i, a)| {
        ops[i + 1..].iter().all(|b| {
            a.reverses_time() != b.reverses_time() || a.matrix().max_deviation(b.matrix()) > within
        })
    });
    let whole =
        !ops.is_empty() && once && g.exact_operations().len() == ops.len() && ops.len() <= 200;
    Ok((g, !whole))
}

/// The answer of a group of a caller's directions: the recorded deviation where the group is
/// one symcrys takes otherwise and the crate answers, the crate's answer or refusal otherwise.
pub fn directions_reply(reply: Reply, deviates: bool) -> Reply {
    if deviates {
        reply.and(Err(Answer::Deviation(CARTESIAN_DEVIATION)))
    } else {
        reply
    }
}

/// The first words of the entries of `tests/pins/DEVIATIONS.md` on lattice directions and faces
/// of any size, on residual operations, on the setting a symbol names and on tensors.
pub const LARGE_INDICES: &str =
    "Site symmetry, orbits and Wyckoff positions of a lattice direction `Uvw` or a face `Hkl`";
/// See [`LARGE_INDICES`].
pub const RESIDUAL_DEVIATION: &str = "`residual_operations_of` gives the indices";
/// See [`LARGE_INDICES`].
pub const SETTING_NAMED: &str = "The setting a symbol names";
/// See [`LARGE_INDICES`].
pub const TENSOR_VALUE: &str = "A tensor is a value checked once";
/// See [`LARGE_INDICES`].
pub const SIMPLEST_FRACTION: &str = "The simplest fraction within a tolerance";

/// The largest component of a lattice direction or face symcrys takes in space, ⌊(2⁵³ − 1)/3⌋.
pub const LARGEST_INDEX: i64 = 3_002_399_751_580_330;

/// The answer to a lattice direction or face beyond symcrys's bound: the recorded deviation where
/// the crate answers, its refusal where it refuses.
pub fn beyond_bound(input: &Value, reply: Reply) -> Reply {
    let large = ["uvw", "hkl"].iter().any(|f| {
        input.get(f).and_then(Value::as_array).is_some_and(|c| {
            // As numbers: a component written 3002399751580331.0 is as large.
            #[allow(clippy::cast_precision_loss)]
            let bound = LARGEST_INDEX as f64;
            c.iter().filter_map(Value::as_f64).any(|x| x.abs() > bound)
        })
    });
    if large {
        reply.and(Err(Answer::Deviation(LARGE_INDICES)))
    } else {
        reply
    }
}

/// The first words of the entry of `tests/pins/DEVIATIONS.md` on operations changed with the
/// coordinate system: W of integers and w rational, where symcrys reads both from floating point.
pub const SYMOP_DEVIATION: &str = "An operation (`SymOp`) has an integer matrix W";

/// The largest integer symcrys reads as one (`Number.MAX_SAFE_INTEGER`, 2⁵³ − 1).
pub const SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// An argument as symcrys's `shown` writes it: `undefined` where it is left out.
pub fn shown_arg(args: Option<&[Value]>, i: usize) -> String {
    args.and_then(|a| a.get(i))
        .map_or_else(|| "undefined".into(), js_json)
}

/// `N` numbers (symcrys `isVector`).
fn is_vector<const N: usize>(v: &Value) -> bool {
    numbers::<N>(v).is_ok()
}

/// The integer matrix W of an operation record `n` of a change of coordinates, read as symcrys
/// reads it: each entry within the tolerance of an integer and that integer safe. Entries within
/// the tolerance of integers but not integers, which symcrys reads as those integers, are the
/// recorded deviation: the crate takes W as integers.
fn changed_matrix<const N: usize>(
    m: &Value,
    n: usize,
    t: f64,
    who: &str,
) -> Result<[[i64; N]; N], Answer> {
    let Ok(entries) = matrix::<N>(m) else {
        return Err(refuse(format!(
            "{who}: the matrix W of operation {n} must be {N} × {N}, not {}",
            js_json(m)
        )));
    };
    let mut near = false;
    for x in entries.iter().flatten() {
        if (x - x.round()).abs() >= t {
            return Err(refuse(format!(
                "{who}: the matrix W of operation {n} has integer entries, not {}",
                js_json(m)
            )));
        }
        if x.round().abs() > SAFE_INTEGER {
            return Err(refuse(format!(
                "{who}: Numerator must be a safe integer, not {}",
                js_number(x.round())
            )));
        }
        near |= (x.round() - x).abs() > 0.0;
    }
    if near {
        return Err(Answer::Deviation(SYMOP_DEVIATION));
    }
    Ok(integer_matrix::<N>(m).expect("safe integers"))
}

/// A quantity changed in floating point.
type Changed<const N: usize> =
    fn(&CoordinateChange<N>, &Vector<f64, N>) -> symcrys_next::Result<Vector<f64, N>>;

/// The change of coordinates of a transformation record `{ linearPart, originShift }`, P checked
/// before the origin shift, as symcrys checks them.
fn transformation_of<const N: usize>(
    transformation: &Value,
    t: Tolerance<symcrys_next::Operations>,
) -> Result<CoordinateChange<N>, Answer> {
    const WHO: &str = "changeOfCoordinates";
    let p = transformation.get("linearPart");
    let Some(Ok(linear)) = p.map(matrix::<N>) else {
        return Err(refuse(format!(
            "{WHO}: the linear part P must be a {N} × {N} matrix, not {}",
            p.map_or_else(|| "undefined".into(), js_json)
        )));
    };
    let linear = Matrix::new(linear);
    let made = |shift: [f64; N]| {
        CoordinateChange::from_f64(&linear, &Vector::new(shift), t).map_err(|e| match e {
            Error::Singular { .. } => {
                refuse(format!("{WHO}: the linear part P is singular (det P = 0)"))
            }
            e => e.into(),
        })
    };
    // P is checked before the origin shift: a shift of the wrong shape is refused after it.
    let shift = match transformation.get("originShift") {
        None => [0.0; N],
        Some(v) => numbers::<N>(v).map_err(|_| match made([0.0; N]) {
            Err(refusal) => refusal,
            Ok(_) => refuse(format!(
                "{WHO}: the origin shift p must be {N} numbers, not {}",
                js_json(v)
            )),
        })?,
    };
    made(shift)
}

/// A change of coordinates (P, p) in `N` dimensions and the quantities it changes, checked in the
/// order and with the messages of symcrys's `changeCoordinates`: the inverse, and each kind of
/// quantity given, the operations exactly. An operation record takes `fields`; its time reversal
/// is `reversal`, written back where the record gives it and `written` holds.
pub fn change_of_coordinates<const N: usize, T: TimeReversal>(
    args: Option<&[Value]>,
    fields: &[&str],
    reversal: &dyn Fn(&Value, usize) -> Result<T, Answer>,
    written: bool,
) -> Reply {
    const WHO: &str = "changeOfCoordinates";
    const QUANTITIES: [&str; 5] = ["points", "directions", "planes", "metric", "operations"];
    let (transformation, quantities) = (arg(args, 0), arg(args, 1));
    // symcrys names the function in every refusal of a change of coordinates.
    let t: Tolerance<symcrys_next::Operations> = tolerance(arg(args, 2)).map_err(|e| match e {
        Answer::Error(m) => Answer::Error(format!("{WHO}: {m}")),
        e => e,
    })?;
    if !transformation.is_object() {
        return Err(refuse(format!(
            "{WHO} takes the transformation {{ linearPart, originShift }}, not {}",
            shown_arg(args, 0)
        )));
    }
    if !quantities.is_object() {
        return Err(refuse(format!(
            "{WHO} takes the quantities {{ {} }}, not {}",
            QUANTITIES.join(", "),
            shown_arg(args, 1)
        )));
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
    let change = transformation_of::<N>(transformation, t)?;
    let back = change.inverse()?;
    let mut out = json!({
        "inverse": {
            "linearPart": rows(back.linear_part().map(Rational::to_f64).rows()),
            "originShift": back.origin_shift().to_f64().components().to_vec(),
        },
    });
    let maps: [(&str, Changed<N>); 3] = [
        ("points", CoordinateChange::point_f64),
        ("directions", CoordinateChange::direction_f64),
        ("planes", CoordinateChange::plane_f64),
    ];
    for (name, map) in maps {
        let Some(given) = quantities.get(name) else {
            continue;
        };
        let vectors = given
            .as_array()
            .filter(|a| a.iter().all(is_vector::<N>))
            .ok_or_else(|| {
                refuse(format!(
                    "{WHO}: {name} must be a list of vectors of {N} numbers, not {}",
                    js_json(given)
                ))
            })?;
        out[name] = vectors
            .iter()
            .map(|x| {
                Ok(json!(
                    map(&change, &Vector::new(numbers(x)?))?
                        .components()
                        .to_vec()
                ))
            })
            .collect::<Result<Value, Answer>>()?;
    }
    if let Some(g) = quantities.get("metric") {
        let Ok(g) = matrix::<N>(g) else {
            return Err(refuse(format!(
                "{WHO}: the metric must be a {N} × {N} matrix, not {}",
                js_json(g)
            )));
        };
        out["metric"] = rows(change.metric(&Matrix::new(g))?.rows());
    }
    if let Some(ops) = quantities.get("operations") {
        let Value::Array(ops) = ops else {
            return Err(refuse(format!(
                "{WHO}: operations must be a list, not {}",
                js_json(ops)
            )));
        };
        // A recorded deviation of one operation stands only where the others are answered.
        let mut changed = Vec::with_capacity(ops.len());
        let mut deviation = None;
        for (n, o) in ops.iter().enumerate() {
            match changed_operation(&change, o, n, fields, reversal, written, t.value()) {
                Ok(v) => changed.push(v),
                Err(Answer::Deviation(cited)) => deviation = deviation.or(Some(cited)),
                Err(refusal) => return Err(refusal),
            }
        }
        if let Some(cited) = deviation {
            return Err(Answer::Deviation(cited));
        }
        out["operations"] = Value::Array(changed);
    }
    Ok(out)
}

/// One operation record `n` of a change of coordinates, changed exactly.
fn changed_operation<const N: usize, T: TimeReversal>(
    change: &CoordinateChange<N>,
    o: &Value,
    n: usize,
    fields: &[&str],
    reversal: &dyn Fn(&Value, usize) -> Result<T, Answer>,
    written: bool,
    t: f64,
) -> Reply {
    const WHO: &str = "changeOfCoordinates";
    if !o.is_object() {
        return Err(refuse(format!(
            "{WHO}: operation {n} is a record {{ matrix, translation }}, not {}",
            js_json(o)
        )));
    }
    check_fields(o, fields, &format!("{WHO}: operation {n}"))?;
    let m = field(o, "matrix");
    let w = Matrix::new(changed_matrix::<N>(m, n, t, WHO)?);
    if !matches!(w.det(), Ok(1 | -1)) {
        return Err(refuse(format!(
            "{WHO}: the matrix W of operation {n} has det W = ±1, not {}",
            js_json(m)
        )));
    }
    let translation = match o.get("translation") {
        None => [0.0; N],
        Some(v) => numbers::<N>(v).map_err(|_| {
            refuse(format!(
                "{WHO}: the translation of operation {n} must be {N} numbers, not {}",
                js_json(v)
            ))
        })?,
    };
    let reversal = reversal(o, n)?;
    // symcrys reads a translation as the fraction it is written to rounding, else as given: the
    // crate reads it so as the origin shift of a change (0.3333333333 as 1/3). A translation
    // whose exact value does not fit is no rational of the crate: symcrys takes it in floating
    // point.
    let read = symcrys_next::CoordinateChange::<N>::from_f64(
        &Matrix::identity(),
        &symcrys_next::Vector::new(translation),
        Tolerance::default(),
    );
    // Where the translation is no rational of the crate, W′ decides first, as in symcrys: an
    // operation that is no integer matrix in the new basis is refused, the rest is the deviation.
    let deviation = || -> Reply {
        let _ = AffineOp::new(w, Vector::zero(), reversal)?.transformed(change)?;
        Err(Answer::Deviation(SYMOP_DEVIATION))
    };
    let exact = match read
        .as_ref()
        .map(symcrys_next::CoordinateChange::origin_shift)
    {
        Ok(symcrys_next::OriginShift::Exact(v)) => *v.components(),
        Ok(symcrys_next::OriginShift::Float(v)) => {
            let mut exact = [Rational::ZERO; N];
            for (e, &x) in exact.iter_mut().zip(v.components()) {
                match Rational::from_f64(x) {
                    Ok(r) => *e = r,
                    Err(_) => return deviation(),
                }
            }
            exact
        }
        Err(_) => return deviation(),
    };
    let op = AffineOp::new(w, Vector::new(exact), reversal)?;
    let changed = op.transformed(change)?;
    let mut v = json!({
        "matrix": changed.linear_part().rows().iter().map(|r| r.to_vec()).collect::<Vec<_>>(),
        "translation": changed.translation_part().map(Rational::to_f64).components().to_vec(),
    });
    if written && o.get("timeReversal").is_some() {
        v["timeReversal"] = json!(changed.reverses_time());
    }
    Ok(v)
}

/// The field `name` of an option object, `null` where the object or the field is absent.
pub fn field<'a>(options: &'a Value, name: &str) -> &'a Value {
    options.get(name).unwrap_or(&Value::Null)
}

/// The tolerance of an option object `{ tolerance }`, `EPSILON` where it is absent, validated by
/// the crate; a value the crate refuses, or one that is no number (`null` too), is refused with
/// symcrys's message (`toleranceOf`), from the bound of the kind.
pub fn tolerance<K: ToleranceKind>(options: &Value) -> Result<Tolerance<K>, Answer> {
    let refused = |t: &Value| {
        refuse(format!(
            "The tolerance must be a number above 0 and below {}, not {}",
            js_number(K::BOUND),
            js_json(t)
        ))
    };
    match options.get("tolerance") {
        None => Ok(Tolerance::default()),
        Some(t) => match t.as_f64() {
            Some(x) => Tolerance::new(x).map_err(|e| match e {
                Error::InvalidTolerance { .. } => refused(t),
                e => e.into(),
            }),
            None => Err(refused(t)),
        },
    }
}

/// A list of operation records, refused with symcrys's message where it is no list.
pub fn operations_list(v: &Value) -> Result<&[Value], Answer> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| refuse("The operations must be an array"))
}

/// An unknown tensor property, refused with symcrys's message with the list of the known ones, which
/// the magnetic entry gives for a name only (`listed_for_names_only`).
pub fn unknown_property(
    v: &Value,
    known: impl Iterator<Item = String>,
    listed_for_names_only: bool,
) -> Answer {
    if v.is_string() || !listed_for_names_only {
        refuse(format!(
            "Unknown tensor property: {} (known: {})",
            js_json(v),
            known.collect::<Vec<_>>().join(", ")
        ))
    } else {
        refuse(format!("Unknown tensor property: {}", js_json(v)))
    }
}

/// Refuses a list of operation records of the crystal classes where one has time reversal, with
/// symcrys's message (`checkUnitary`): `timeReversal` is `false` or absent.
pub fn check_unitary(records: &[Value]) -> Result<(), Answer> {
    for (i, op) in records.iter().enumerate() {
        // An array is an object in JavaScript; its shape is refused later.
        if !(op.is_object() || op.is_array()) {
            return Err(refuse(format!("Operation {i} is not an object")));
        }
        match op.get("timeReversal") {
            None | Some(Value::Bool(false)) => {}
            Some(Value::Bool(true)) => {
                return Err(refuse(format!(
                    "Operation {i} is combined with time reversal: the crystallographic API has \
                     no time reversal; use the magnetic API ('symcrys/magnetic', in Python \
                     symcrys.magnetic)"
                )));
            }
            Some(other) => {
                return Err(refuse(format!(
                    "Operation {i}: timeReversal must be false or absent, not {}",
                    js_json(other)
                )));
            }
        }
    }
    Ok(())
}

/// A caller's Cartesian operations, the field `cartesian` of each record `{ matrix, cartesian }`,
/// none with time reversal.
pub fn cartesian_operations(v: &Value) -> Result<Vec<CartesianOp>, Answer> {
    let records = operations_list(v)?;
    check_unitary(records)?;
    records
        .iter()
        .enumerate()
        .map(|(i, o)| {
            check_fields(
                o,
                &["matrix", "cartesian", "timeReversal"],
                &format!("Operation {i}"),
            )?;
            Ok(CartesianOp::new(
                matrix::<3>(field(o, "cartesian"))?,
                NonMagnetic,
            )?)
        })
        .collect()
}

/// The group of a caller's Cartesian operations, made with the tolerance of the options.
pub fn cartesian_group(operations: &Value, options: &Value) -> Result<CartesianGroup, Answer> {
    Ok(CartesianGroup::new(
        &cartesian_operations(operations)?,
        tolerance(options)?,
    )?)
}

// --- keys and settings ---------------------------------------------------------------------------

/// A family of point groups whose settings symcrys chooses by the option object
/// `{ setting: n | symbol, uniqueAxis, axes }`.
pub trait PointFamily: CatalogueKey + FromStr<Err = Error> + Display
where
    Setting<Self>: FromStr<Err = Error>,
{
    /// The setting with the 1-based index.
    fn setting(self, index: usize) -> symcrys_next::Result<Setting<Self>>;
    /// The default setting.
    fn default_setting(self) -> Setting<Self>;
    /// The setting with the axes.
    fn setting_with_axes(self, axes: LatticeAxes) -> symcrys_next::Result<Setting<Self>>;
    /// The setting with the unique axis.
    fn setting_with_unique_axis(self, axis: UniqueAxis) -> symcrys_next::Result<Setting<Self>>;
    /// The setting a symbol names.
    fn setting_named(self, symbol: &str) -> symcrys_next::Result<Setting<Self>>;
    /// The setting a symbol names with the axes.
    fn setting_named_with_axes(
        self,
        symbol: &str,
        axes: LatticeAxes,
    ) -> symcrys_next::Result<Setting<Self>>;
    /// The setting a symbol names with the unique axis.
    fn setting_named_with_unique_axis(
        self,
        symbol: &str,
        axis: UniqueAxis,
    ) -> symcrys_next::Result<Setting<Self>>;
    /// The axes of a setting of a trigonal group.
    fn axes(setting: Setting<Self>) -> Option<LatticeAxes>;
    /// The unique axis of a setting of a monoclinic group.
    fn unique_axis(setting: Setting<Self>) -> Option<UniqueAxis>;
}

impl PointFamily for CrystalClass {
    fn setting(self, index: usize) -> symcrys_next::Result<Setting<Self>> {
        CrystalClass::setting(self, index)
    }
    fn default_setting(self) -> Setting<Self> {
        CrystalClass::default_setting(self)
    }
    fn setting_with_axes(self, axes: LatticeAxes) -> symcrys_next::Result<Setting<Self>> {
        CrystalClass::setting_with_axes(self, axes)
    }
    fn setting_with_unique_axis(self, axis: UniqueAxis) -> symcrys_next::Result<Setting<Self>> {
        CrystalClass::setting_with_unique_axis(self, axis)
    }
    fn setting_named(self, symbol: &str) -> symcrys_next::Result<Setting<Self>> {
        CrystalClass::setting_named(self, symbol)
    }
    fn setting_named_with_axes(
        self,
        symbol: &str,
        axes: LatticeAxes,
    ) -> symcrys_next::Result<Setting<Self>> {
        CrystalClass::setting_named_with_axes(self, symbol, axes)
    }
    fn setting_named_with_unique_axis(
        self,
        symbol: &str,
        axis: UniqueAxis,
    ) -> symcrys_next::Result<Setting<Self>> {
        CrystalClass::setting_named_with_unique_axis(self, symbol, axis)
    }
    fn axes(setting: Setting<Self>) -> Option<LatticeAxes> {
        setting.axes()
    }
    fn unique_axis(setting: Setting<Self>) -> Option<UniqueAxis> {
        setting.unique_axis()
    }
}

impl PointFamily for MagneticPointGroup {
    fn setting(self, index: usize) -> symcrys_next::Result<Setting<Self>> {
        MagneticPointGroup::setting(self, index)
    }
    fn default_setting(self) -> Setting<Self> {
        MagneticPointGroup::default_setting(self)
    }
    fn setting_with_axes(self, axes: LatticeAxes) -> symcrys_next::Result<Setting<Self>> {
        MagneticPointGroup::setting_with_axes(self, axes)
    }
    fn setting_with_unique_axis(self, axis: UniqueAxis) -> symcrys_next::Result<Setting<Self>> {
        MagneticPointGroup::setting_with_unique_axis(self, axis)
    }
    fn setting_named(self, symbol: &str) -> symcrys_next::Result<Setting<Self>> {
        MagneticPointGroup::setting_named(self, symbol)
    }
    fn setting_named_with_axes(
        self,
        symbol: &str,
        axes: LatticeAxes,
    ) -> symcrys_next::Result<Setting<Self>> {
        MagneticPointGroup::setting_named_with_axes(self, symbol, axes)
    }
    fn setting_named_with_unique_axis(
        self,
        symbol: &str,
        axis: UniqueAxis,
    ) -> symcrys_next::Result<Setting<Self>> {
        MagneticPointGroup::setting_named_with_unique_axis(self, symbol, axis)
    }
    fn axes(setting: Setting<Self>) -> Option<LatticeAxes> {
        setting.axes()
    }
    fn unique_axis(setting: Setting<Self>) -> Option<UniqueAxis> {
        setting.unique_axis()
    }
}

/// The key a text names: read by the crate, and written back as the same text (symcrys takes a key
/// as it writes it, not another symbol of the group).
pub fn key<K: PointFamily>(v: &Value) -> Result<K, Answer>
where
    Setting<K>: FromStr<Err = Error>,
{
    let unknown = || {
        // A magnetic key where a crystal class is asked for (symcrys `classKey`).
        let magnetic = v.as_str().is_some_and(|t| {
            std::any::TypeId::of::<K>() == std::any::TypeId::of::<CrystalClass>()
                && t.parse::<MagneticPointGroup>()
                    .is_ok_and(|g| g.to_string() == t)
        });
        if magnetic {
            refuse(format!(
                "{} is a magnetic point group, not a crystal class: the crystallographic API has \
                 no time reversal; use the magnetic API ('symcrys/magnetic', in Python \
                 symcrys.magnetic)",
                js_json(v)
            ))
        } else {
            refuse(format!("Unknown point group key: {}", js_json(v)))
        }
    };
    let t = v.as_str().ok_or_else(unknown)?;
    let k: K = t.parse().map_err(|_| unknown())?;
    if k.to_string() == t {
        Ok(k)
    } else {
        Err(unknown())
    }
}

/// The axes of the option `axes`.
pub fn axes(v: &Value) -> Result<Option<LatticeAxes>, Answer> {
    match v {
        Value::Null => Ok(None),
        _ => match text(v)? {
            "hexagonal" => Ok(Some(LatticeAxes::Hexagonal)),
            "rhombohedral" => Ok(Some(LatticeAxes::Rhombohedral)),
            other => Err(refuse(format!("no axes {other}"))),
        },
    }
}

/// The name symcrys gives axes.
pub fn axes_name(axes: LatticeAxes) -> &'static str {
    match axes {
        LatticeAxes::Hexagonal => "hexagonal",
        LatticeAxes::Rhombohedral => "rhombohedral",
    }
}

/// The setting of `key` an option object chooses, as symcrys chooses it: by a symbol among the
/// settings it names, by its index, or by the criteria `axes` and `uniqueAxis` alone; the choice is
/// the crate's (`setting_named_with_axes` and its relatives), the layer only reads the options. An
/// index with a criterion must meet it.
pub fn setting<K: PointFamily>(k: K, options: &Value) -> Result<Setting<K>, Answer>
where
    Setting<K>: FromStr<Err = Error>,
{
    let axes = axes(field(options, "axes"))?;
    let unique = match field(options, "uniqueAxis") {
        Value::Null => None,
        v => Some(text(v)?.parse::<UniqueAxis>()?),
    };
    if let (Some(a), Some(u)) = (axes, unique) {
        // No group takes both: the crate refuses the one that does not apply.
        let _ = k.setting_with_axes(a)?;
        let _ = k.setting_with_unique_axis(u)?;
    }
    match field(options, "setting") {
        Value::Null => Ok(match (axes, unique) {
            (Some(a), _) => k.setting_with_axes(a)?,
            (_, Some(u)) => k.setting_with_unique_axis(u)?,
            _ => k.default_setting(),
        }),
        Value::String(symbol) => Ok(match (axes, unique) {
            (Some(a), _) => k.setting_named_with_axes(symbol, a)?,
            (_, Some(u)) => k.setting_named_with_unique_axis(symbol, u)?,
            _ => k.setting_named(symbol)?,
        }),
        n => {
            let s = k.setting(count(n)?)?;
            // A criterion that does not apply to the group, or that no setting of it meets, is
            // refused by the crate.
            let meets = match (axes, unique) {
                (Some(a), _) => {
                    let _ = k.setting_with_axes(a)?;
                    K::axes(s).unwrap_or(LatticeAxes::Hexagonal) == a
                }
                (_, Some(u)) => {
                    let _ = k.setting_with_unique_axis(u)?;
                    K::unique_axis(s) == Some(u)
                }
                _ => true,
            };
            if meets {
                Ok(s)
            } else {
                Err(refuse("the setting does not meet the criteria"))
            }
        }
    }
}

// --- vocabulary ----------------------------------------------------------------------------------

/// The crystal systems, in the order of ITA.
pub const CRYSTAL_SYSTEMS: [CrystalSystem; 7] = [
    CrystalSystem::Triclinic,
    CrystalSystem::Monoclinic,
    CrystalSystem::Orthorhombic,
    CrystalSystem::Tetragonal,
    CrystalSystem::Trigonal,
    CrystalSystem::Hexagonal,
    CrystalSystem::Cubic,
];

/// The name symcrys gives a crystal system.
pub fn crystal_system_name(s: CrystalSystem) -> &'static str {
    match s {
        CrystalSystem::Triclinic => "triclinic",
        CrystalSystem::Monoclinic => "monoclinic",
        CrystalSystem::Orthorhombic => "orthorhombic",
        CrystalSystem::Tetragonal => "tetragonal",
        CrystalSystem::Trigonal => "trigonal",
        CrystalSystem::Hexagonal => "hexagonal",
        CrystalSystem::Cubic => "cubic",
    }
}

/// The crystal system of a name of symcrys.
pub fn crystal_system(v: &Value) -> Result<CrystalSystem, Answer> {
    let t = text(v)?;
    CRYSTAL_SYSTEMS
        .into_iter()
        .find(|&s| crystal_system_name(s) == t)
        .ok_or_else(|| refuse(format!("no crystal system {t}")))
}

/// The name symcrys gives a crystal family.
pub fn crystal_family_name(f: CrystalFamily) -> &'static str {
    match f {
        CrystalFamily::Triclinic => "triclinic",
        CrystalFamily::Monoclinic => "monoclinic",
        CrystalFamily::Orthorhombic => "orthorhombic",
        CrystalFamily::Tetragonal => "tetragonal",
        CrystalFamily::Hexagonal => "hexagonal",
        CrystalFamily::Cubic => "cubic",
    }
}

/// The name symcrys gives a lattice system.
pub fn lattice_system_name(l: LatticeSystem) -> &'static str {
    match l {
        LatticeSystem::Triclinic => "triclinic",
        LatticeSystem::Monoclinic => "monoclinic",
        LatticeSystem::Orthorhombic => "orthorhombic",
        LatticeSystem::Tetragonal => "tetragonal",
        LatticeSystem::Hexagonal => "hexagonal",
        LatticeSystem::Rhombohedral => "rhombohedral",
        LatticeSystem::Cubic => "cubic",
    }
}

/// The lattice system of a name of symcrys.
pub fn lattice_system(v: &Value) -> Result<LatticeSystem, Answer> {
    let t = text(v)?;
    LatticeSystem::ALL
        .into_iter()
        .find(|&l| lattice_system_name(l) == t)
        .ok_or_else(|| refuse(format!("no lattice system {t}")))
}

/// The name symcrys gives a unique axis.
pub fn unique_axis_name(u: UniqueAxis) -> &'static str {
    match u {
        UniqueAxis::A => "a",
        UniqueAxis::B => "b",
        UniqueAxis::C => "c",
    }
}

// --- writing answers -----------------------------------------------------------------------------

/// A matrix of numbers as rows.
pub fn rows<const N: usize>(m: &[[f64; N]; N]) -> Value {
    m.iter().map(|r| json!(r.to_vec())).collect()
}

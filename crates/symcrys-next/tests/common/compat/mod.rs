//! The compatibility layer of the API pins: a call of the API of symcrys as `api.pins.json` records
//! it (entry point, export, arguments), made through the public API of the crate, and its answer
//! written as the JSON symcrys gives. The layer converts arguments and answers; what the answer
//! holds is computed by the crate.
//!
//! An answer is a value, a refusal, a pin whose difference from symcrys `tests/pins/DEVIATIONS.md`
//! records, or a pin the public API gives no answer for. Values agree with the pinned ones as JSON,
//! numbers within the rounding of the pins to 12 decimals; a refusal agrees with a pinned error
//! whatever the two messages say, since the crate words its own.

pub mod symcrys;

use std::fmt::Display;
use std::str::FromStr;

use serde_json::{Value, json};
use symcrys_next::{
    CartesianGroup, CartesianOp, CatalogueKey, CrystalClass, CrystalFamily, CrystalSystem, Error,
    LatticeAxes, LatticeSystem, NonMagnetic, Setting, Tolerance, ToleranceKind, UniqueAxis,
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
    let reply = match entry {
        "symcrys" => symcrys::call(name, args)?,
        _ => return None,
    };
    Some(match reply {
        Ok(value) => Answer::Value(value),
        Err(Answer::Refused(e)) => Answer::Error(symcrys::message(name, args, &e)),
        Err(answer) => answer,
    })
}

/// A number as JavaScript writes it (`Number.prototype.toString`): positional from 10⁻⁶ to below
/// 10²¹, else with an exponent (`1e-7`, `1e+21`); the shortest digits that read back, as Rust's.
pub fn js_number(x: f64) -> String {
    let magnitude = x.abs();
    if x == 0.0 || (1e-6..1e21).contains(&magnitude) {
        return format!("{x}");
    }
    let text = format!("{x:e}");
    match text.split_once('e') {
        Some((digits, exponent)) if !exponent.starts_with('-') => format!("{digits}e+{exponent}"),
        _ => text,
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
/// equal, numbers within the rounding of the pins to 12 decimals (with the rounding of `f64`
/// beyond).
pub fn same(got: &Value, pinned: &Value) -> bool {
    match (got, pinned) {
        (Value::Number(a), Value::Number(p)) => {
            let (a, p) = (
                a.as_f64().unwrap_or(f64::NAN),
                p.as_f64().unwrap_or(f64::NAN),
            );
            (a - p).abs() <= 1e-12 * p.abs().max(1.0)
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
            // An integer written as a number with a fraction of zero.
            let x = v.as_f64()?;
            #[allow(clippy::cast_possible_truncation, clippy::float_cmp)]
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

/// The field `name` of an option object, `null` where the object or the field is absent.
pub fn field<'a>(options: &'a Value, name: &str) -> &'a Value {
    options.get(name).unwrap_or(&Value::Null)
}

/// The tolerance of an option object `{ tolerance }`, `EPSILON` where it is absent, validated by
/// the crate.
pub fn tolerance<K: ToleranceKind>(options: &Value) -> Result<Tolerance<K>, Answer> {
    match field(options, "tolerance") {
        Value::Null => Ok(Tolerance::default()),
        t => Ok(Tolerance::new(number(t)?)?),
    }
}

/// A caller's Cartesian operations, the field `cartesian` of each record `{ matrix, cartesian }`.
pub fn cartesian_operations(v: &Value) -> Result<Vec<CartesianOp>, Answer> {
    list(v)?
        .iter()
        .map(|o| {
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
    /// The axes of a setting of a trigonal group.
    fn axes(setting: Setting<Self>) -> Option<LatticeAxes>;
    /// The unique axis of a setting of a monoclinic group.
    fn unique_axis(setting: Setting<Self>) -> Option<UniqueAxis>;
    /// The short and the full symbol of a setting.
    fn symbols(setting: Setting<Self>) -> [&'static str; 2];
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
    fn axes(setting: Setting<Self>) -> Option<LatticeAxes> {
        setting.axes()
    }
    fn unique_axis(setting: Setting<Self>) -> Option<UniqueAxis> {
        setting.unique_axis()
    }
    fn symbols(setting: Setting<Self>) -> [&'static str; 2] {
        [setting.symbol(), setting.full_symbol()]
    }
}

/// The key a text names: read by the crate, and written back as the same text (symcrys takes a key
/// as it writes it, not another symbol of the group).
pub fn key<K: PointFamily>(v: &Value) -> Result<K, Answer>
where
    Setting<K>: FromStr<Err = Error>,
{
    let t = text(v)?;
    let k: K = t.parse()?;
    if k.to_string() == t {
        Ok(k)
    } else {
        Err(refuse(format!("unknown point group key: {t}")))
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

/// The setting of `key` an option object chooses, as symcrys chooses it: by its index, by a symbol
/// (where several settings share it, the default), by the criteria `axes` and `uniqueAxis` alone, or
/// by a symbol and the criteria, where the symbol must name the setting the criteria choose; the
/// default where the object chooses nothing.
pub fn setting<K: PointFamily>(k: K, options: &Value) -> Result<Setting<K>, Answer>
where
    Setting<K>: FromStr<Err = Error>,
{
    let axes = axes(field(options, "axes"))?;
    let unique = match field(options, "uniqueAxis") {
        Value::Null => None,
        v => Some(text(v)?.parse::<UniqueAxis>()?),
    };
    let meets = |s: Setting<K>| {
        axes.is_none_or(|a| K::axes(s).unwrap_or(LatticeAxes::Hexagonal) == a)
            && unique.is_none_or(|u| K::unique_axis(s) == Some(u))
    };
    let by_criteria = || -> Result<Option<Setting<K>>, Answer> {
        Ok(match (axes, unique) {
            (None, None) => None,
            (Some(a), None) => Some(k.setting_with_axes(a)?),
            (None, Some(u)) => Some(k.setting_with_unique_axis(u)?),
            (Some(_), Some(_)) => return Err(refuse("both axes and a unique axis")),
        })
    };
    let chosen = match field(options, "setting") {
        Value::Null => return Ok(by_criteria()?.unwrap_or_else(|| k.default_setting())),
        Value::String(symbol) => {
            let named: Setting<K> = symbol.parse()?;
            if named.key() != k {
                return Err(refuse(format!(
                    "{symbol} names a setting of {}",
                    named.key()
                )));
            }
            if meets(named) {
                return Ok(named);
            }
            let other = by_criteria()?.expect("a setting that does not meet criteria has some");
            // The symbol must name the setting the criteria choose too.
            let compact = |s: &str| s.split_whitespace().collect::<String>();
            if K::symbols(other)
                .iter()
                .any(|s| compact(s) == compact(symbol))
            {
                other
            } else {
                return Err(refuse(format!(
                    "{symbol} names no setting of {k} that meets the criteria"
                )));
            }
        }
        n => k.setting(count(n)?)?,
    };
    if meets(chosen) {
        Ok(chosen)
    } else {
        Err(refuse("the setting does not meet the criteria"))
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

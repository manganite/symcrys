//! The compatibility layer of the API pins: a call of the API of symcrys as `api.pins.json` records
//! it (entry point, export, arguments), made through the public API of the crate, and its result
//! written as the JSON of the pin. The layer converts arguments and results; what a result holds is
//! computed by the crate.
//!
//! An answer is a value, compared with the pinned one as JSON, numbers within the rounding of the
//! pins to 12 decimals (`same`), or no result to compare: a refusal of the crate, or an input the
//! layer does not read. Errors, input checks and the reading of input are not compared
//! (`GUIDE.md` §1).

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

/// What the crate answers to the input of a pin.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// The result, written as the pin writes it.
    Value(Value),
    /// No result to compare: the crate refuses the input, or the layer reads no input of its
    /// shape (`GUIDE.md` §1: refusals and the reading of input are not compared). The reason is
    /// for the report.
    NotCompared(String),
}

impl From<Error> for Answer {
    fn from(e: Error) -> Self {
        Self::NotCompared(e.to_string())
    }
}

/// An input the layer does not read.
pub fn not_compared() -> Answer {
    Answer::NotCompared("an input the layer does not read".into())
}

/// The answer of a call: a value, or every other answer.
pub type Reply = Result<Value, Answer>;

/// The answer of the crate to the input of a pin of an export of an entry point; `None` for an
/// entry point or an export the layer does not map. A constant has no arguments.
pub fn call(entry: &str, name: &str, args: Option<&[Value]>) -> Option<Answer> {
    let reply = match entry {
        "symcrys" => symcrys::call(name, args)?,
        "symcrys/magnetic" => magnetic::call(name, args)?,
        "symcrys/plane" => plane::call(name, args)?,
        _ => return None,
    };
    Some(reply.map_or_else(|a| a, Answer::Value))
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

/// The argument `i` of a call, `null` where it is left out.
pub fn arg(args: Option<&[Value]>, i: usize) -> &Value {
    args.and_then(|a| a.get(i)).unwrap_or(&Value::Null)
}

/// A number.
pub fn number(v: &Value) -> Result<f64, Answer> {
    v.as_f64().ok_or_else(not_compared)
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
        .ok_or_else(not_compared)
}

/// A non-negative integer.
pub fn count(v: &Value) -> Result<usize, Answer> {
    v.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(not_compared)
}

/// A string.
pub fn text(v: &Value) -> Result<&str, Answer> {
    v.as_str().ok_or_else(not_compared)
}

/// A list.
pub fn list(v: &Value) -> Result<&[Value], Answer> {
    v.as_array().map(Vec::as_slice).ok_or_else(not_compared)
}

/// A list of `N` numbers.
pub fn numbers<const N: usize>(v: &Value) -> Result<[f64; N], Answer> {
    let a = list(v)?;
    if a.len() != N {
        return Err(not_compared());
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
        return Err(not_compared());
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
        return Err(not_compared());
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
        return Err(not_compared());
    }
    let mut out = [[0; N]; N];
    for (o, row) in out.iter_mut().zip(rows) {
        *o = integers(row)?;
    }
    Ok(out)
}

/// The group of a caller's Cartesian operations for `siteSymmetryOf` and `orbitOf`, made with the
/// tolerance of the options.
pub fn directions_group<T: symcrys_next::TimeReversal>(
    ops: &[CartesianOp<T>],
    options: &Value,
) -> Result<CartesianGroup<T>, Answer> {
    Ok(CartesianGroup::new(ops, tolerance(options)?)?)
}

/// A quantity changed in floating point.
type Changed<const N: usize> =
    fn(&CoordinateChange<N>, &Vector<f64, N>) -> symcrys_next::Result<Vector<f64, N>>;

/// The change of coordinates of a transformation record `{ linearPart, originShift }`.
fn transformation_of<const N: usize>(
    transformation: &Value,
    t: Tolerance<symcrys_next::Operations>,
) -> Result<CoordinateChange<N>, Answer> {
    let linear = Matrix::new(matrix::<N>(field(transformation, "linearPart"))?);
    let shift = match transformation.get("originShift") {
        None => [0.0; N],
        Some(v) => numbers::<N>(v)?,
    };
    Ok(CoordinateChange::from_f64(&linear, &Vector::new(shift), t)?)
}

/// A change of coordinates (P, p) in `N` dimensions and the quantities it changes: its inverse,
/// and each kind of quantity given, the operations exactly. The time reversal of an operation
/// record is `reversal`, written back where the record gives it and `written` holds.
pub fn change_of_coordinates<const N: usize, T: TimeReversal>(
    args: Option<&[Value]>,
    reversal: &dyn Fn(&Value) -> Result<T, Answer>,
    written: bool,
) -> Reply {
    let (transformation, quantities) = (arg(args, 0), arg(args, 1));
    let t: Tolerance<symcrys_next::Operations> = tolerance(arg(args, 2))?;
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
        out[name] = list(given)?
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
        out["metric"] = rows(change.metric(&Matrix::new(matrix::<N>(g)?))?.rows());
    }
    if let Some(ops) = quantities.get("operations") {
        out["operations"] = list(ops)?
            .iter()
            .map(|o| changed_operation(&change, o, reversal, written))
            .collect::<Result<Value, Answer>>()?;
    }
    Ok(out)
}

/// One operation record of a change of coordinates, changed exactly: W of integers, and the
/// translation read as the crate reads an origin shift, the fraction it is written to rounding.
fn changed_operation<const N: usize, T: TimeReversal>(
    change: &CoordinateChange<N>,
    o: &Value,
    reversal: &dyn Fn(&Value) -> Result<T, Answer>,
    written: bool,
) -> Reply {
    let w = Matrix::new(integer_matrix::<N>(field(o, "matrix"))?);
    let translation = match o.get("translation") {
        None => [0.0; N],
        Some(v) => numbers::<N>(v)?,
    };
    let read = CoordinateChange::<N>::from_f64(
        &Matrix::identity(),
        &Vector::new(translation),
        Tolerance::default(),
    )?;
    let symcrys_next::OriginShift::Exact(exact) = read.origin_shift() else {
        return Err(not_compared());
    };
    let op = AffineOp::new(w, *exact, reversal(o)?)?;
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
/// the crate.
pub fn tolerance<K: ToleranceKind>(options: &Value) -> Result<Tolerance<K>, Answer> {
    match options.get("tolerance") {
        None => Ok(Tolerance::default()),
        Some(t) => Ok(Tolerance::new(number(t)?)?),
    }
}

/// Whether a list of operation records holds none with time reversal: `timeReversal` is `false`
/// or absent. The crystal classes have none; a list with one is not read by their surface.
pub fn check_unitary(records: &[Value]) -> Result<(), Answer> {
    let unitary = records
        .iter()
        .all(|op| matches!(op.get("timeReversal"), None | Some(Value::Bool(false))));
    if unitary { Ok(()) } else { Err(not_compared()) }
}

/// A caller's Cartesian operations, the field `cartesian` of each record `{ matrix, cartesian }`,
/// none with time reversal.
pub fn cartesian_operations(v: &Value) -> Result<Vec<CartesianOp>, Answer> {
    let records = list(v)?;
    check_unitary(records)?;
    records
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

/// The key a text names: read by the crate, and written back as the same text. A key of a pin is
/// the key as it is written; another symbol of the group is no key.
pub fn key<K: PointFamily>(v: &Value) -> Result<K, Answer>
where
    Setting<K>: FromStr<Err = Error>,
{
    let t = text(v)?;
    let k: K = t.parse()?;
    if k.to_string() == t {
        Ok(k)
    } else {
        Err(not_compared())
    }
}

/// The axes of the option `axes`.
pub fn axes(v: &Value) -> Result<Option<LatticeAxes>, Answer> {
    match v {
        Value::Null => Ok(None),
        _ => match text(v)? {
            "hexagonal" => Ok(Some(LatticeAxes::Hexagonal)),
            "rhombohedral" => Ok(Some(LatticeAxes::Rhombohedral)),
            _ => Err(not_compared()),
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

/// The setting of `key` an option object chooses: by a symbol among the settings it names, by its
/// index, or by the criteria `axes` and `uniqueAxis` alone; the choice is the crate's
/// (`setting_named_with_axes` and its relatives), the layer only reads the options. An index with
/// a criterion must meet it.
pub fn setting<K: PointFamily>(k: K, options: &Value) -> Result<Setting<K>, Answer>
where
    Setting<K>: FromStr<Err = Error>,
{
    let axes = axes(field(options, "axes"))?;
    let unique = match field(options, "uniqueAxis") {
        Value::Null => None,
        v => Some(text(v)?.parse::<UniqueAxis>()?),
    };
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
            // A setting without a choice of axes has hexagonal axes where it has any.
            let meets = match (axes, unique) {
                (Some(a), _) => K::axes(s).unwrap_or(LatticeAxes::Hexagonal) == a,
                (_, Some(u)) => K::unique_axis(s) == Some(u),
                _ => true,
            };
            if meets { Ok(s) } else { Err(not_compared()) }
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
        .ok_or_else(not_compared)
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
        .ok_or_else(not_compared)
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

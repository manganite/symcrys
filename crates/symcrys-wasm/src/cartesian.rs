//! The Cartesian operations and groups of a caller for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Groups of a caller and their identification"): `CartesianOp`, a value
//! of its matrix and time reversal that passes the boundary with each question; and the values
//! the crate checks within a tolerance when they are made, `OrthogonalMatrix` and
//! `CartesianGroup`, which the native module holds (rule Q): made and checked once, asked
//! through their handle, released by the garbage collector of JavaScript. The Cartesian group of
//! a setting is a handle to static data of the crate. Every answer is the crate's.

use std::ops::Deref;

use symcrys::{
    CartesianGroup, CartesianIdentified, CartesianOp, CartesianOperationDescription, Directions,
    Magnetic, Matrix, NonMagnetic, OperationKind, Operations, OrthogonalMatrix, PointGroupKey,
    Sense, SiteSymmetry, Tolerance, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::analyses::{GivenSite, SiteRest, entries, indices_result};
use crate::arrays::{
    Listed, dimension, dimension_of_list, number_rows, numbers, only_of, square, square_of_value,
    vector,
};
use crate::boundary::{Refusal, count_result, tolerance, tolerance_name, tolerance_named};
use crate::flat::{Encode, Flat, Input, encode_fields};
use crate::names::Member;
use crate::operations::Reversal;
use crate::settings::{Family, by_setting, float_rows, setting_of};
use crate::tensors::{TakesSpec, form_result, properties_result, property};

/// A Cartesian operation as a result: the rows of its matrix and the time reversal of an
/// operation of a magnetic group (an option).
impl<const N: usize, T: Reversal> Encode for CartesianOp<N, T> {
    fn encode(&self, out: &mut Flat) {
        self.matrix().encode(out);
        self.time_reversal().given().encode(out);
    }
}

/// The operations of a list, a result of `operation`.
fn list<const N: usize, T: Reversal>(
    ops: &[CartesianOp<N, T>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(ops, operation)
}

/// A Cartesian operation as a caller or an instance passes it, of any dimension and kind.
struct GivenOp {
    matrix: Vec<Vec<f64>>,
    time_reversal: Option<bool>,
}

impl GivenOp {
    /// The operation that the layer wrote (`writeCartesianOperation` of `ts/cartesian.ts`): the
    /// rows of its matrix and its time reversal, an option.
    fn read_from(r: &mut Input) -> Result<Self, Refusal> {
        Ok(Self {
            matrix: r.list(|r| Ok(r.numbers()))?,
            time_reversal: r.option(|r| Ok(r.boolean()))?,
        })
    }

    /// The operation with a matrix, named `matrix`, of 1, 2 or 3 rows: a `RangeError` for another
    /// number.
    fn checked(
        self,
        matrix: impl FnOnce() -> String,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        if !(1..=3).contains(&self.matrix.len()) {
            dimension(self.matrix.len(), &matrix(), operation)?;
        }
        Ok(self)
    }

    /// The operation of the input `data` of `operation`, named `name`.
    fn read(data: &[f64], name: &str, operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, Self::read_from)?
            .checked(|| format!("the matrix of {name}"), operation)
    }

    /// The operations of the list of the input `data` of `operation`, named `name`, each checked.
    fn list(data: &[f64], name: &str, operation: &'static str) -> Result<Vec<Self>, Refusal> {
        Input::read(data, operation, |r| r.list(Self::read_from))?
            .into_iter()
            .enumerate()
            .map(|(i, op)| {
                op.checked(
                    || format!("the matrix of operation {i} of {name}"),
                    operation,
                )
            })
            .collect()
    }

    /// The number of rows of the matrix, the dimension.
    fn dimension(&self) -> usize {
        self.matrix.len()
    }

    /// Whether it carries a time reversal.
    fn is_magnetic(&self) -> bool {
        self.time_reversal.is_some()
    }

    /// The operation of the crate of the type `CartesianOp<N, T>` that its kind gives, named
    /// `name`.
    fn typed<const N: usize, T: Reversal>(
        self,
        name: &str,
        operation: &'static str,
    ) -> Result<CartesianOp<N, T>, Refusal> {
        self.typed_as([name, &format!("the matrix of {name}")], operation)
    }

    /// The operation as [`typed`](Self::typed) gives it, it and its matrix named `names`.
    fn typed_as<const N: usize, T: Reversal>(
        self,
        names: [&str; 2],
        operation: &'static str,
    ) -> Result<CartesianOp<N, T>, Refusal> {
        let matrix = square_of_value::<f64, N>(self.matrix, names[0], names[1], operation)?;
        CartesianOp::new(matrix, T::of(self.time_reversal)).map_err(Refusal::of(operation))
    }
}

/// The dimension and the kind of the operations of a list of `operation`, which are all of one:
/// a `RangeError` for an empty list, which gives no dimension, and for operations of different
/// dimensions; a `TypeError` for a list that mixes operations without and with time reversal
/// (decision 4).
fn kind_of_list(
    ops: &[GivenOp],
    listed: Listed,
    operation: &'static str,
) -> Result<(usize, bool), Refusal> {
    let n = dimension_of_list(ops, GivenOp::dimension, listed, operation)?;
    let magnetic = ops.first().is_some_and(GivenOp::is_magnetic);
    if let Some(i) = ops.iter().position(|op| op.is_magnetic() != magnetic) {
        let (of_magnetic, plain) = (
            "an operation of a magnetic group",
            "one without time reversal",
        );
        let (this, first) = if magnetic {
            (plain, of_magnetic)
        } else {
            (of_magnetic, plain)
        };
        return Err(Refusal::Type(format!(
            "{operation}: {} is {this}, {} {first}: the operations of a group are all of one \
             kind: pass timeReversal for each of them or for none",
            listed.entry(i),
            listed.entry(0)
        )));
    }
    Ok((n, magnetic))
}

/// Calls `$f::<N, T>($args)` for the dimension `$n`, checked to be 1, 2 or 3, and `T`
/// `Magnetic` where `$magnetic`, else `NonMagnetic`.
macro_rules! by_op_kind {
    ($n:expr, $magnetic:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match ($n, $magnetic) {
            (1, false) => $f::<1, NonMagnetic>($($arg),*),
            (1, true) => $f::<1, Magnetic>($($arg),*),
            (2, false) => $f::<2, NonMagnetic>($($arg),*),
            (2, true) => $f::<2, Magnetic>($($arg),*),
            (_, false) => $f::<3, NonMagnetic>($($arg),*),
            (_, true) => $f::<3, Magnetic>($($arg),*),
        }
    };
}

/// The constructor and `fromJSON` of `CartesianOp`: the parts of the operation the crate makes, it
/// and its matrix named `names`.
fn op_made<const N: usize, T: Reversal>(
    given: GivenOp,
    names: [&str; 2],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let op = given.typed_as::<N, T>(names, operation)?;
    Flat::of(&op, operation)
}

/// `new CartesianOp(matrix, { timeReversal })`: the parts of the operation of the matrix, with
/// time reversal where the option is given.
///
/// # Errors
///
/// A `RangeError` for a matrix that is not square of 1, 2 or 3 rows; the crate's refusal of an
/// entry that is not finite. The layer refuses an entry that is no number and a time reversal
/// that is no boolean as it writes the operation.
#[wasm_bindgen]
pub fn cartesian_op_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] op: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CartesianOp";
    const NAMES: [&str; 2] = ["the operation", "the matrix of the operation"];
    let given = GivenOp::read(op, NAMES[0], OPERATION)?;
    let (n, magnetic) = (given.dimension(), given.is_magnetic());
    Ok(by_op_kind!(n, magnetic, op_made(given, NAMES, OPERATION))?)
}

/// `CartesianOp.fromJSON(json)`: the parts of the operation of the JSON form, made as the
/// constructor makes it.
///
/// # Errors
///
/// The refusals of the constructor.
#[wasm_bindgen]
pub fn cartesian_op_from_json(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] json: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CartesianOp.fromJSON";
    const NAMES: [&str; 2] = ["the JSON form", "matrix"];
    let given = Input::read(json, OPERATION, GivenOp::read_from)?
        .checked(|| NAMES[1].to_owned(), OPERATION)?;
    let (n, magnetic) = (given.dimension(), given.is_magnetic());
    Ok(by_op_kind!(n, magnetic, op_made(given, NAMES, OPERATION))?)
}

/// `hasTimeReversal()` of a Cartesian operation.
fn reverses<const N: usize, T: Reversal>(
    given: GivenOp,
    operation: &'static str,
) -> Result<bool, Refusal> {
    Ok(given
        .typed::<N, T>("the operation", operation)?
        .has_time_reversal())
}

/// `hasTimeReversal()` of `CartesianOp`: whether the operation is combined with time reversal.
///
/// # Errors
///
/// The refusals of the boundary for the parts of an instance that is none.
#[wasm_bindgen]
pub fn cartesian_op_has_time_reversal(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] op: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CartesianOp.hasTimeReversal";
    let given = GivenOp::read(op, "the operation", OPERATION)?;
    let (n, magnetic) = (given.dimension(), given.is_magnetic());
    Ok(by_op_kind!(n, magnetic, reverses(given, OPERATION))?)
}

/// `equals(other)` of two Cartesian operations of one dimension and kind.
fn op_equal<const N: usize, T: Reversal>(
    a: GivenOp,
    b: GivenOp,
    operation: &'static str,
) -> Result<bool, Refusal> {
    Ok(a.typed::<N, T>("the operation", operation)?
        == b.typed::<N, T>("the other operation", operation)?)
}

/// `equals(other)` of `CartesianOp`: the crate's equality; operations of different dimensions or
/// kinds are never equal (decision 2).
///
/// # Errors
///
/// The refusals of the boundary for the parts of instances that are none.
#[wasm_bindgen]
pub fn cartesian_op_equals(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] a: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] b: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CartesianOp.equals";
    let a = GivenOp::read(a, "the operation", OPERATION)?;
    let b = GivenOp::read(b, "the other operation", OPERATION)?;
    let (n, magnetic) = (a.dimension(), a.is_magnetic());
    if b.dimension() != n || b.is_magnetic() != magnetic {
        return Ok(false);
    }
    Ok(by_op_kind!(n, magnetic, op_equal(a, b, OPERATION))?)
}

/// [`CartesianOperationDescription`] as the fields of a flat result, in their order.
struct DescriptionParts {
    kind: Member<OperationKind>,
    n: f64,
    axis: Option<Vec<f64>>,
    sense: Option<Member<Sense>>,
    has_time_reversal: bool,
}

encode_fields!(DescriptionParts {
    kind,
    n,
    axis,
    sense,
    has_time_reversal
});

impl DescriptionParts {
    /// The parts of `d`.
    fn of<const N: usize>(d: &CartesianOperationDescription<N>) -> Self {
        Self {
            kind: Member(d.kind),
            n: f64::from(d.n),
            axis: d.axis.map(|a| a.components().to_vec()),
            sense: d.sense.map(Member),
            has_time_reversal: d.has_time_reversal,
        }
    }
}

/// The tolerance of operations that a caller passes to `operation`, the crate's default for
/// none.
fn operations_tolerance(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<(Tolerance<Operations>, Option<f64>), Refusal> {
    match tolerance_named(value, name, operation)? {
        None => Ok((Tolerance::default(), None)),
        Some(t) => Ok((
            Tolerance::try_from(t).map_err(Refusal::of(operation))?,
            Some(t),
        )),
    }
}

/// `describe({ tolerance })` of a Cartesian operation.
fn described<const N: usize, T: Reversal>(
    given: GivenOp,
    options_tolerance: &JsValue,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let op = given.typed::<N, T>("the operation", operation)?;
    let (t, _) = operations_tolerance(options_tolerance, tolerance_name(false), operation)?;
    let d = op.describe_with(t).map_err(Refusal::of(operation))?;
    Flat::of(&DescriptionParts::of(&d), operation)
}

/// `describe({ tolerance })` of `CartesianOp`: the operation described as ITA names it, the axis
/// a Cartesian unit vector.
///
/// # Errors
///
/// The refusals of the boundary for the parts of an instance that is none and the tolerance; the
/// crate's refusals.
#[wasm_bindgen]
pub fn cartesian_op_describe(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] op: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CartesianOp.describe";
    let given = GivenOp::read(op, "the operation", OPERATION)?;
    let (n, magnetic) = (given.dimension(), given.is_magnetic());
    Ok(by_op_kind!(
        n,
        magnetic,
        described(given, options_tolerance, OPERATION)
    )?)
}

/// The orthogonal matrix of a dimension.
pub(crate) enum Orthogonal {
    Line(OrthogonalMatrix<1>),
    Plane(OrthogonalMatrix<2>),
    Space(OrthogonalMatrix<3>),
}

/// An orthogonal matrix, checked once when it is made, held in the native module for the class
/// `OrthogonalMatrix` of the layer (rule Q), with the tolerance a caller gave.
#[wasm_bindgen]
pub struct HeldOrthogonalMatrix {
    pub(crate) matrix: Orthogonal,
    tolerance: Option<f64>,
}

/// The orthogonal matrix of the dimension `N` of the rows, named `name`, checked within the
/// tolerance.
fn orthogonal<const N: usize>(
    matrix: Vec<Vec<f64>>,
    name: &str,
    t: Tolerance<Operations>,
    operation: &'static str,
) -> Result<OrthogonalMatrix<N>, Refusal> {
    let m: Matrix<f64, N> = square(matrix, name, operation)?;
    OrthogonalMatrix::new_with(m, t).map_err(Refusal::of(operation))
}

/// `new OrthogonalMatrix(matrix, { tolerance })` and `OrthogonalMatrix.fromJSON(json)`
/// (`from_json`): the matrix checked within the tolerance, held.
///
/// # Errors
///
/// A `RangeError` for a matrix that is not square of 1, 2 or 3 rows; the crate's refusals of the
/// tolerance and of the matrix.
#[wasm_bindgen]
pub fn orthogonal_matrix_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] matrix: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
    from_json: bool,
) -> Result<HeldOrthogonalMatrix, JsValue> {
    let (operation, name) = if from_json {
        ("OrthogonalMatrix.fromJSON", "matrix")
    } else {
        ("OrthogonalMatrix", "the matrix")
    };
    let rows = number_rows(matrix, operation)?;
    let n = dimension(rows.len(), name, operation)?;
    let (t, given) = operations_tolerance(options_tolerance, tolerance_name(from_json), operation)?;
    let matrix = match n {
        1 => Orthogonal::Line(orthogonal(rows, name, t, operation)?),
        2 => Orthogonal::Plane(orthogonal(rows, name, t, operation)?),
        _ => Orthogonal::Space(orthogonal(rows, name, t, operation)?),
    };
    Ok(HeldOrthogonalMatrix {
        matrix,
        tolerance: given,
    })
}

#[wasm_bindgen]
impl HeldOrthogonalMatrix {
    /// `matrix()`: the rows of the matrix.
    #[wasm_bindgen]
    pub fn matrix(&self) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "OrthogonalMatrix.matrix";
        Ok(match &self.matrix {
            Orthogonal::Line(m) => Flat::of(m.matrix(), OPERATION),
            Orthogonal::Plane(m) => Flat::of(m.matrix(), OPERATION),
            Orthogonal::Space(m) => Flat::of(m.matrix(), OPERATION),
        }?)
    }

    /// `isProper()`: whether the determinant is +1.
    #[must_use]
    pub fn is_proper(&self) -> bool {
        match &self.matrix {
            Orthogonal::Line(m) => m.is_proper(),
            Orthogonal::Plane(m) => m.is_proper(),
            Orthogonal::Space(m) => m.is_proper(),
        }
    }

    /// `equals(other)`: the crate's equality; matrices of different dimensions are never equal.
    #[must_use]
    pub fn equals(&self, other: &HeldOrthogonalMatrix) -> bool {
        match (&self.matrix, &other.matrix) {
            (Orthogonal::Line(a), Orthogonal::Line(b)) => a == b,
            (Orthogonal::Plane(a), Orthogonal::Plane(b)) => a == b,
            (Orthogonal::Space(a), Orthogonal::Space(b)) => a == b,
            _ => false,
        }
    }

    /// The tolerance a caller gave when it made the matrix, which its JSON form writes.
    #[must_use]
    pub fn tolerance(&self) -> Option<f64> {
        self.tolerance
    }
}

/// A value the native module holds: made by a caller, or static data of the crate, of which only
/// the handle is released.
pub(crate) enum Held<T: 'static> {
    /// Made by a caller.
    Owned(Box<T>),
    /// Static data of the crate.
    Static(&'static T),
}

impl<T> Deref for Held<T> {
    type Target = T;

    fn deref(&self) -> &T {
        match self {
            Self::Owned(t) => t,
            Self::Static(t) => t,
        }
    }
}

/// The Cartesian group of a dimension and kind.
enum Groups {
    Line(Held<CartesianGroup<1, NonMagnetic>>),
    Plane(Held<CartesianGroup<2, NonMagnetic>>),
    Space(Held<CartesianGroup<3, NonMagnetic>>),
    MagneticLine(Held<CartesianGroup<1, Magnetic>>),
    MagneticPlane(Held<CartesianGroup<2, Magnetic>>),
    MagneticSpace(Held<CartesianGroup<3, Magnetic>>),
}

/// A Cartesian group of the crate that the enumeration [`Groups`] holds.
trait Wrap: Sized + 'static {
    /// The group, held.
    fn wrap(held: Held<Self>) -> Groups;
}

/// Implements [`Wrap`] for the group of each variant.
macro_rules! wrap {
    ($($variant:ident => $n:literal, $t:ty);+ $(;)?) => {
        $(impl Wrap for CartesianGroup<$n, $t> {
            fn wrap(held: Held<Self>) -> Groups {
                Groups::$variant(held)
            }
        })+
    };
}

wrap!(
    Line => 1, NonMagnetic;
    Plane => 2, NonMagnetic;
    Space => 3, NonMagnetic;
    MagneticLine => 1, Magnetic;
    MagneticPlane => 2, Magnetic;
    MagneticSpace => 3, Magnetic;
);

/// Evaluates `$body` with `$g` the group `$groups` holds, of any variant.
macro_rules! with_group {
    ($groups:expr, |$g:ident| $body:expr) => {
        match $groups {
            Groups::Line($g) => $body,
            Groups::Plane($g) => $body,
            Groups::Space($g) => $body,
            Groups::MagneticLine($g) => $body,
            Groups::MagneticPlane($g) => $body,
            Groups::MagneticSpace($g) => $body,
        }
    };
}

/// A Cartesian group, closed and made exact once when it is made, held in the native module for
/// the class `CartesianGroup` of the layer (rule Q).
#[wasm_bindgen]
pub struct HeldCartesianGroup {
    group: Groups,
}

/// The group the operations generate within the tolerance.
fn group_made<const N: usize, T: Reversal>(
    ops: Vec<GivenOp>,
    t: Tolerance<Operations>,
    operation: &'static str,
) -> Result<Groups, Refusal>
where
    CartesianGroup<N, T>: Wrap,
{
    let ops = ops
        .into_iter()
        .enumerate()
        .map(|(i, op)| op.typed::<N, T>(&format!("operation {i} of the operations"), operation))
        .collect::<Result<Vec<_>, _>>()?;
    let group = CartesianGroup::new_with(&ops, t).map_err(Refusal::of(operation))?;
    Ok(Wrap::wrap(Held::Owned(Box::new(group))))
}

/// `new CartesianGroup(operations, { tolerance })` and `CartesianGroup.fromJSON(json)`
/// (`from_json`): the group the operations generate, closed and made exact within the tolerance,
/// held.
///
/// # Errors
///
/// A `TypeError` for a list that mixes operations without and with time reversal; a `RangeError` for an empty list or operations of different dimensions; the
/// crate's refusals of the tolerance and of the operations.
#[wasm_bindgen]
pub fn cartesian_group_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] operations: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
    from_json: bool,
) -> Result<HeldCartesianGroup, JsValue> {
    let (operation, listed) = if from_json {
        ("CartesianGroup.fromJSON", Listed::Field("operations"))
    } else {
        ("CartesianGroup", Listed::Argument)
    };
    let ops = GivenOp::list(operations, "the operations", operation)?;
    let (n, magnetic) = kind_of_list(&ops, listed, operation)?;
    let (t, _) = operations_tolerance(options_tolerance, tolerance_name(from_json), operation)?;
    let group = by_op_kind!(n, magnetic, group_made(ops, t, operation))?;
    Ok(HeldCartesianGroup { group })
}

/// The tolerance of directions that a caller passes to `operation`, the crate's default for none.
fn directions_tolerance(
    value: &JsValue,
    operation: &'static str,
) -> Result<Tolerance<Directions>, Refusal> {
    tolerance(value, operation)?.map_or(Ok(Tolerance::default()), |t| {
        Tolerance::try_from(t).map_err(Refusal::of(operation))
    })
}

/// The Cartesian direction of `N` entries a caller passes to `operation`.
fn direction<const N: usize>(
    value: &[f64],
    operation: &'static str,
) -> Result<Vector<f64, N>, Refusal> {
    vector(numbers(value, operation)?, "the direction", operation)
}

/// `siteSymmetry(direction, { tolerance })` of a group.
fn site_of<const N: usize, T: Reversal>(
    group: &CartesianGroup<N, T>,
    value: &[f64],
    options_tolerance: &JsValue,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let v = direction::<N>(value, operation)?;
    let t = directions_tolerance(options_tolerance, operation)?;
    let site = group
        .site_symmetry_with(v, t)
        .map_err(Refusal::of(operation))?;
    Flat::of(&site, operation)
}

/// `orbit(direction, { tolerance })` of a group.
fn orbit_of<const N: usize, T: Reversal>(
    group: &CartesianGroup<N, T>,
    value: &[f64],
    options_tolerance: &JsValue,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let v = direction::<N>(value, operation)?;
    let t = directions_tolerance(options_tolerance, operation)?;
    let orbit = group.orbit_with(v, t).map_err(Refusal::of(operation))?;
    entries(&orbit, operation)
}

/// [`CartesianIdentified`] as the fields of a flat result, in their order.
struct IdentifiedParts {
    family: &'static str,
    key: f64,
    setting: Option<f64>,
    orientation: Vec<Vec<f64>>,
    correspondence: Vec<f64>,
}

encode_fields!(IdentifiedParts {
    family,
    key,
    setting,
    orientation,
    correspondence
});

impl IdentifiedParts {
    /// The parts of `identified`, a result of `operation`.
    fn of<K: PointGroupKey + Family + std::fmt::Display, const N: usize>(
        identified: &CartesianIdentified<K, N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            family: K::NAME,
            key: crate::keys::key_result(identified.key(), operation)?,
            setting: identified
                .setting()
                .map(|s| count_result(s.number(), operation))
                .transpose()?,
            orientation: float_rows(identified.orientation()),
            correspondence: indices_result(identified.correspondence(), operation)?,
        })
    }
}

/// The parts of a point group identified, or none, a result of `operation`.
fn identified<K: PointGroupKey + Family + std::fmt::Display, const N: usize>(
    found: Option<CartesianIdentified<K, N>>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(
        &found
            .map(|found| IdentifiedParts::of(&found, operation))
            .transpose()?,
        operation,
    )
}

/// The refusal of a question of tensors of a group of the line or the plane, of dimension `n`:
/// the tensor forms are those of space (decision 17).
fn of_space(n: usize, operation: &'static str) -> Refusal {
    only_of("groups of dimension 3", n, operation)
}

/// The refusal of the point group of a group of the line or the plane with time reversal: the
/// magnetic point groups are those of space (decision 17); also of a site symmetry with time
/// reversal (`SiteSymmetry.pointGroup`).
pub(crate) fn magnetic_refused(n: usize, operation: &'static str) -> Refusal {
    only_of("groups with time reversal of dimension 3", n, operation)
}

#[wasm_bindgen]
impl HeldCartesianGroup {
    /// `operations()`: the operations as the caller gave them.
    ///
    /// # Errors
    ///
    /// None: the entries of the matrices are numbers.
    #[wasm_bindgen]
    pub fn operations(&self) -> Result<Vec<f64>, JsValue> {
        Ok(with_group!(&self.group, |g| list(
            g.operations(),
            "CartesianGroup.operations"
        ))?)
    }

    /// `exactOperations()`: the group made exact.
    ///
    /// # Errors
    ///
    /// None: the entries of the matrices are numbers.
    #[wasm_bindgen]
    pub fn exact_operations(&self) -> Result<Vec<f64>, JsValue> {
        Ok(with_group!(&self.group, |g| list(
            g.exact_operations(),
            "CartesianGroup.exactOperations"
        ))?)
    }

    /// `maxDeviation()`.
    #[must_use]
    pub fn max_deviation(&self) -> f64 {
        with_group!(&self.group, |g| g.max_deviation())
    }

    /// `operatorDeviation()`.
    #[must_use]
    pub fn operator_deviation(&self) -> f64 {
        with_group!(&self.group, |g| g.operator_deviation())
    }

    /// `isCentrosymmetric()`.
    #[must_use]
    pub fn is_centrosymmetric(&self) -> bool {
        with_group!(&self.group, |g| g.is_centrosymmetric())
    }

    /// `isPolar()`.
    #[must_use]
    pub fn is_polar(&self) -> bool {
        with_group!(&self.group, |g| g.is_polar())
    }

    /// `isEnantiomorphic()`.
    #[must_use]
    pub fn is_enantiomorphic(&self) -> bool {
        with_group!(&self.group, |g| g.is_enantiomorphic())
    }

    /// `tolerance()`: the tolerance the group was made within, which its JSON form writes.
    #[must_use]
    pub fn tolerance(&self) -> f64 {
        with_group!(&self.group, |g| g.tolerance().value())
    }

    /// `describeOperations()`: the descriptions of the operations of the group made exact.
    ///
    /// # Errors
    ///
    /// The crate's refusals.
    #[wasm_bindgen]
    pub fn describe_operations(&self) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "CartesianGroup.describeOperations";
        Ok(with_group!(&self.group, |g| {
            let list = g.describe_operations().map_err(Refusal::of(OPERATION))?;
            Flat::of(
                &list.iter().map(DescriptionParts::of).collect::<Vec<_>>(),
                OPERATION,
            )?
        }))
    }

    /// `pointGroup()`: the point group of the catalogue the operations generate, magnetic where
    /// they carry time reversal, or `undefined` for a group that is not crystallographic.
    ///
    /// # Errors
    ///
    /// The refusal of a group of the line or the plane with time reversal (`magnetic_refused`).
    #[wasm_bindgen]
    pub fn point_group(&self) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "CartesianGroup.pointGroup";
        Ok(match &self.group {
            Groups::Line(g) => identified(g.point_group(), OPERATION)?,
            Groups::Plane(g) => identified(g.point_group(), OPERATION)?,
            Groups::Space(g) => identified(g.point_group(), OPERATION)?,
            Groups::MagneticLine(_) => return Err(magnetic_refused(1, OPERATION).into()),
            Groups::MagneticPlane(_) => return Err(magnetic_refused(2, OPERATION).into()),
            Groups::MagneticSpace(g) => identified(g.point_group(), OPERATION)?,
        })
    }

    /// `tensorForm(spec)`: the form of a tensor under a group of space, of a `TensorSpec` without
    /// time reversal and of a `MagneticTensorSpec` with it, whose time parity the layer passes.
    ///
    /// # Errors
    ///
    /// A `TypeError` for a field that is no member or a specification of the other kind; a
    /// `RangeError` for a group of the line or the plane; the crate's refusals.
    #[wasm_bindgen]
    pub fn tensor_form(
        &self,
        #[wasm_bindgen(unchecked_param_type = "string")] rank: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "string")] kind: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "string")] intrinsic_symmetry: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "string | undefined")] time_parity: &JsValue,
    ) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "CartesianGroup.tensorForm";
        let form = match &self.group {
            Groups::Space(g) => g.tensor_form(NonMagnetic::spec_of(
                rank,
                kind,
                intrinsic_symmetry,
                time_parity,
                OPERATION,
            )?),
            Groups::MagneticSpace(g) => g.tensor_form(Magnetic::spec_of(
                rank,
                kind,
                intrinsic_symmetry,
                time_parity,
                OPERATION,
            )?),
            _ => return Err(of_space(self.dimension(), OPERATION).into()),
        }
        .map_err(Refusal::of(OPERATION))?;
        Ok(form_result(form, OPERATION)?)
    }

    /// `allowsProperty(property)`: whether a group of space allows the property, a
    /// `TensorProperty` without time reversal and a `MagneticTensorProperty` with it.
    ///
    /// # Errors
    ///
    /// A `TypeError` for a name of no property of the kind of the group; a `RangeError` for a
    /// group of the line or the plane.
    #[wasm_bindgen]
    pub fn allows_property(
        &self,
        #[wasm_bindgen(unchecked_param_type = "string")] value: &JsValue,
    ) -> Result<bool, JsValue> {
        const OPERATION: &str = "CartesianGroup.allowsProperty";
        Ok(match &self.group {
            Groups::Space(g) => g.allows_property(property(value, OPERATION)?),
            Groups::MagneticSpace(g) => g.allows_property(property(value, OPERATION)?),
            _ => return Err(of_space(self.dimension(), OPERATION).into()),
        })
    }

    /// `allowedProperties()`: the properties a group of space allows, by the names of their
    /// variants.
    ///
    /// # Errors
    ///
    /// A `RangeError` for a group of the line or the plane.
    #[wasm_bindgen]
    pub fn allowed_properties(&self) -> Result<Vec<String>, JsValue> {
        const OPERATION: &str = "CartesianGroup.allowedProperties";
        Ok(match &self.group {
            Groups::Space(g) => properties_result(g.allowed_properties()),
            Groups::MagneticSpace(g) => properties_result(g.allowed_properties()),
            _ => return Err(of_space(self.dimension(), OPERATION).into()),
        })
    }

    /// The dimension of the group.
    fn dimension(&self) -> usize {
        match &self.group {
            Groups::Line(_) | Groups::MagneticLine(_) => 1,
            Groups::Plane(_) | Groups::MagneticPlane(_) => 2,
            Groups::Space(_) | Groups::MagneticSpace(_) => 3,
        }
    }

    /// `siteSymmetry(direction, { tolerance })`: the site symmetry of a Cartesian direction.
    ///
    /// # Errors
    ///
    /// The refusals of the boundary for the direction and the tolerance; a `RangeError` for a
    /// direction of another dimension; the crate's refusals.
    #[wasm_bindgen]
    pub fn site_symmetry(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Float64Array")] direction: &[f64],
        #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
    ) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "CartesianGroup.siteSymmetry";
        Ok(with_group!(&self.group, |g| site_of(
            g,
            direction,
            options_tolerance,
            OPERATION
        ))?)
    }

    /// `orbit(direction, { tolerance })`: the orbit of a Cartesian direction.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    #[wasm_bindgen]
    pub fn orbit(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Float64Array")] direction: &[f64],
        #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
    ) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "CartesianGroup.orbit";
        Ok(with_group!(&self.group, |g| orbit_of(
            g,
            direction,
            options_tolerance,
            OPERATION
        ))?)
    }
}

/// `cartesianOperations()` of `Setting`: the parts of the operations of the setting as Cartesian
/// matrices in the frame of the crate.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_cartesian_operations(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "cartesianOperations", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(list(setting.cartesian_operations(), OPERATION)?)
    })
}

/// `cartesianGenerators()` of `Setting`: the parts of the generators of the setting as Cartesian
/// matrices in the frame of the crate.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_cartesian_generators(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "cartesianGenerators", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(list(setting.cartesian_generators(), OPERATION)?)
    })
}

/// `cartesianGroup()` of `Setting`: the Cartesian group of the setting, a handle to static data
/// of the crate.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_cartesian_group(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<HeldCartesianGroup, JsValue> {
    by_setting!(family, "cartesianGroup", point, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(HeldCartesianGroup {
            group: Wrap::wrap(Held::Static(setting.cartesian_group())),
        })
    })
}

/// `cartesianWyckoffPosition(direction, { tolerance })` of `Setting`: the Wyckoff position of a
/// Cartesian direction.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number, the direction and the tolerance; a
/// `RangeError` for a direction of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_cartesian_wyckoff_position(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] value: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(
        family,
        "cartesianWyckoffPosition",
        point,
        |K, N, OPERATION| {
            let setting = setting_of!(K, key, number, OPERATION);
            let v = direction::<N>(value, OPERATION)?;
            let t = directions_tolerance(options_tolerance, OPERATION)?;
            let position = setting
                .cartesian_wyckoff_position_with(v, t)
                .map_err(Refusal::of(OPERATION))?;
            Ok(Flat::of(position, OPERATION)?)
        }
    )
}

/// The site symmetry of a Cartesian direction that an instance passes to `operation`, the
/// direction and the rest of its fields, in the dimension `N`, its operations of the kind `T`.
fn site_given<const N: usize, T: Reversal>(
    (site, rest): (Vec<f64>, SiteRest<GivenOp>),
    operation: &'static str,
) -> Result<SiteSymmetry<Vector<f64, N>, CartesianOp<N, T>>, Refusal> {
    let site = vector(site, "the direction", operation)?;
    Ok(GivenSite::read(rest, operation, GivenOp::typed::<N, T>)?.of(site))
}

/// `pointGroup()` of the site symmetry of a Cartesian direction: the point group of its
/// operations, magnetic where they carry time reversal, identified as their Cartesian group
/// identifies it, or `undefined` for a group that is not crystallographic.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none; the refusal of a
/// group of the line or the plane with time reversal (`magnetic_refused`); the crate's refusals.
#[wasm_bindgen]
pub fn site_symmetry_cartesian_point_group(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] site_symmetry: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SiteSymmetry.pointGroup";
    let fields = Input::read(site_symmetry, OPERATION, |r| {
        Ok((r.numbers(), SiteRest::read_from(r, GivenOp::read_from)?))
    })?;
    let (n, magnetic) = kind_of_list(&fields.1.group, Listed::Argument, OPERATION)?;
    let found = match (n, magnetic) {
        (1, false) => identified(
            site_given::<1, NonMagnetic>(fields, OPERATION)?
                .point_group()
                .map_err(Refusal::of(OPERATION))?,
            OPERATION,
        )?,
        (2, false) => identified(
            site_given::<2, NonMagnetic>(fields, OPERATION)?
                .point_group()
                .map_err(Refusal::of(OPERATION))?,
            OPERATION,
        )?,
        (_, false) => identified(
            site_given::<3, NonMagnetic>(fields, OPERATION)?
                .point_group()
                .map_err(Refusal::of(OPERATION))?,
            OPERATION,
        )?,
        (3, true) => identified(
            site_given::<3, Magnetic>(fields, OPERATION)?
                .point_group()
                .map_err(Refusal::of(OPERATION))?,
            OPERATION,
        )?,
        (n, true) => return Err(magnetic_refused(n, OPERATION).into()),
    };
    Ok(found)
}

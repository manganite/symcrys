//! [`CoordinateChange`] for the class `CoordinateChange` of the layer in TypeScript
//! (`crates/MAPPING.md`, rule Q): a change holds its P and p as plain values, the parts of their
//! rationals, which pass the boundary with each question and which the crate reads again as a
//! change; every value is made, read and answered by the crate.

use serde::Serialize;
use symcrys::{CoordinateChange, Matrix, Operations, Rational, Tolerance};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    by_dimension, dimension_given, numbers, rationals, rationals_result, rows, square, vector,
};
use crate::boundary::{Refusal, index_of, number, to_js, tolerance};
use crate::conversion::Parts;
use crate::vectors::{Coefficients, Fixed, Image, direct, reciprocal};

#[wasm_bindgen(typescript_custom_section)]
const CHANGE_PARTS: &str = r"
/** The linear part P and the origin shift p of a change of coordinates, as the parts of their
 * rationals. */
export interface ChangeParts { linear: RationalParts[][]; shift: RationalParts[] }
";

/// P and p of a change, the parts of their rationals (`ChangeParts` in TypeScript).
#[derive(Serialize)]
pub(crate) struct ChangeParts {
    linear: Vec<Vec<Parts>>,
    shift: Vec<Parts>,
}

impl ChangeParts {
    /// The parts of `change`, a result of `operation`.
    pub(crate) fn of<const N: usize>(
        change: &CoordinateChange<N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            linear: matrix_parts(change.linear_part(), operation)?,
            shift: rationals_result(*change.origin_shift().components(), operation)?,
        })
    }
}

/// The parts of `change` as JavaScript reads them, a result of `operation`.
fn result<const N: usize>(
    change: &CoordinateChange<N>,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    Ok(to_js(&ChangeParts::of(change, operation)?))
}

/// The parts of the entries of a rational matrix, a result of `operation`, by rows.
fn matrix_parts<const N: usize>(
    m: &Matrix<Rational, N>,
    operation: &'static str,
) -> Result<Vec<Vec<Parts>>, Refusal> {
    m.rows()
        .iter()
        .map(|row| rationals_result(*row, operation))
        .collect()
}

/// P and p of a change as the caller or an instance passes them: the rows of P and the
/// components of p, rationals.
struct Given {
    linear: Vec<Vec<Rational>>,
    shift: Vec<Rational>,
}

impl Given {
    /// P and p of `operation`, named `names` in its refusals.
    fn read(
        linear: &JsValue,
        shift: &JsValue,
        names: [&str; 2],
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            linear: rows(linear, names[0], operation, rationals)?,
            shift: rationals(shift, names[1], operation)?,
        })
    }

    /// P and p of the instance a method of `operation` is called on.
    fn this(linear: &JsValue, shift: &JsValue, operation: &'static str) -> Result<Self, Refusal> {
        Self::read(
            linear,
            shift,
            ["the linear part", "the origin shift"],
            operation,
        )
    }

    /// The number of rows of P, the dimension.
    fn dimension(&self) -> usize {
        self.linear.len()
    }

    /// The change (P, p) as the crate makes it, in the dimension `N`.
    fn change<const N: usize>(
        self,
        operation: &'static str,
    ) -> Result<CoordinateChange<N>, Refusal> {
        let linear = square::<Rational, N>(self.linear, "the linear part", operation)?;
        let shift = vector::<Rational, N>(self.shift, "the origin shift", operation)?;
        CoordinateChange::new(linear, shift).map_err(Refusal::of(operation))
    }
}

/// The change (P, p) of a `CoordinateChange` that a caller passes to `operation`, which holds P
/// and p as the crate gave them, as the crate makes it in the dimension `N`.
pub(crate) fn change_given<const N: usize>(
    linear: &JsValue,
    shift: &JsValue,
    operation: &'static str,
) -> Result<CoordinateChange<N>, Refusal> {
    Given::read(
        linear,
        shift,
        [
            "the linear part of the change",
            "the origin shift of the change",
        ],
        operation,
    )?
    .change::<N>(operation)
}

/// `new CoordinateChange(linear, shift)` and `CoordinateChange.fromJSON(json)`.
fn made<const N: usize>(given: Given, operation: &'static str) -> Result<JsValue, Refusal> {
    result(&given.change::<N>(operation)?, operation)
}

/// `new CoordinateChange(linear, shift)`: the change (P, p), exact.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::new`].
#[wasm_bindgen(unchecked_return_type = "ChangeParts")]
pub fn coordinate_change_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange";
    let given = Given::read(linear, shift, ["linear", "shift"], OPERATION)?;
    Ok(by_dimension!(
        given.dimension(),
        "linear",
        OPERATION,
        made(given, OPERATION)
    )?)
}

/// `CoordinateChange.fromJSON(json)`: the change of the fields of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::new`].
#[wasm_bindgen(unchecked_return_type = "ChangeParts")]
pub fn coordinate_change_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.fromJSON";
    let given = Given::read(linear, shift, ["linear", "shift"], OPERATION)?;
    Ok(by_dimension!(
        given.dimension(),
        "linear",
        OPERATION,
        made(given, OPERATION)
    )?)
}

/// `CoordinateChange.fromLinear(linear)`.
fn from_linear<const N: usize>(
    linear: Vec<Vec<Rational>>,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let linear = square::<Rational, N>(linear, "linear", operation)?;
    result(
        &CoordinateChange::from_linear(linear).map_err(Refusal::of(operation))?,
        operation,
    )
}

/// `CoordinateChange.fromLinear(linear)`: the change of basis (P, 0).
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::from_linear`].
#[wasm_bindgen(unchecked_return_type = "ChangeParts")]
pub fn coordinate_change_from_linear(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.fromLinear";
    let linear = rows(linear, "linear", OPERATION, rationals)?;
    Ok(by_dimension!(
        linear.len(),
        "linear",
        OPERATION,
        from_linear(linear, OPERATION)
    )?)
}

/// `CoordinateChange.read(linear, shift, { tolerance })`.
fn read<const N: usize>(
    linear: Vec<Vec<f64>>,
    shift: Vec<f64>,
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let linear = square::<f64, N>(linear, "linear", operation)?;
    let shift = vector::<f64, N>(shift, "shift", operation)?;
    let change = match tolerance {
        None => CoordinateChange::read(linear, shift),
        Some(t) => Tolerance::<Operations>::try_from(t)
            .and_then(|t| CoordinateChange::read_with(linear, shift, t)),
    }
    .map_err(Refusal::of(operation))?;
    result(&change, operation)
}

/// `CoordinateChange.read(linear, shift, { tolerance })`: the change read from floating point,
/// within the tolerance, or the crate's default where none is given.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::read_with`].
#[wasm_bindgen(unchecked_return_type = "ChangeParts")]
pub fn coordinate_change_read(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.read";
    let linear = rows(linear, "linear", OPERATION, numbers)?;
    let shift = numbers(shift, "shift", OPERATION)?;
    let tolerance = tolerance(options_tolerance, OPERATION)?;
    Ok(by_dimension!(
        linear.len(),
        "linear",
        OPERATION,
        read(linear, shift, tolerance, OPERATION)
    )?)
}

/// `CoordinateChange.identity(dimension)`.
fn identity<const N: usize>(operation: &'static str) -> Result<JsValue, Refusal> {
    result(&CoordinateChange::<N>::identity(), operation)
}

/// `CoordinateChange.identity(dimension)`: the identity (I, 0) of the dimension.
///
/// # Errors
///
/// The refusals of the boundary for the dimension.
#[wasm_bindgen(unchecked_return_type = "ChangeParts")]
pub fn coordinate_change_identity(
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.identity";
    let n = index_of(
        number(dimension, "the dimension", OPERATION)?,
        "the dimension",
        OPERATION,
    )?;
    Ok(match dimension_given(n, OPERATION)? {
        1 => identity::<1>(OPERATION),
        2 => identity::<2>(OPERATION),
        _ => identity::<3>(OPERATION),
    }?)
}

/// `inverseLinearPart()`.
fn inverse_linear_part<const N: usize>(
    this: Given,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let change = this.change::<N>(operation)?;
    Ok(to_js(&matrix_parts(
        change.inverse_linear_part(),
        operation,
    )?))
}

/// `inverseLinearPart()`: Q = P⁻¹.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::new`] for an instance that is none.
#[wasm_bindgen(unchecked_return_type = "RationalParts[][]")]
pub fn coordinate_change_inverse_linear_part(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.inverseLinearPart";
    let this = Given::this(linear, shift, OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        inverse_linear_part(this, OPERATION)
    )?)
}

/// `inverse()`.
fn inverse<const N: usize>(this: Given, operation: &'static str) -> Result<JsValue, Refusal> {
    let change = this.change::<N>(operation)?;
    result(
        &change.inverse().map_err(Refusal::of(operation))?,
        operation,
    )
}

/// `inverse()`: the change back, (Q, −Qp).
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::inverse`].
#[wasm_bindgen(unchecked_return_type = "ChangeParts")]
pub fn coordinate_change_inverse(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.inverse";
    let this = Given::this(linear, shift, OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        inverse(this, OPERATION)
    )?)
}

/// The change `other` in the dimension `N` of the change a method is called on: a `RangeError`
/// for another dimension.
fn other<const N: usize>(
    other: Given,
    name: &str,
    operation: &'static str,
) -> Result<CoordinateChange<N>, Refusal> {
    let n = other.dimension();
    if n != N {
        return Err(Refusal::Range(format!(
            "{operation}: {name} is of dimension {n}, and this change of {N}: pass a change of \
             dimension {N}"
        )));
    }
    other.change::<N>(operation)
}

/// `then(next)`.
fn then<const N: usize>(
    this: Given,
    next: Given,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let first = this.change::<N>(operation)?;
    let next = other::<N>(next, "the next change", operation)?;
    result(
        &first.then(&next).map_err(Refusal::of(operation))?,
        operation,
    )
}

/// `then(next)`: this change followed by `next`.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for changes of different dimensions, and the
/// refusals of [`CoordinateChange::then`].
#[wasm_bindgen(unchecked_return_type = "ChangeParts")]
pub fn coordinate_change_then(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] next_linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] next_shift: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.then";
    let this = Given::this(linear, shift, OPERATION)?;
    let next = Given::this(next_linear, next_shift, OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        then(this, next, OPERATION)
    )?)
}

/// `equals(other)`.
fn equals<const N: usize>(
    this: Given,
    that: Given,
    operation: &'static str,
) -> Result<bool, Refusal> {
    let first = this.change::<N>(operation)?;
    if that.dimension() != N {
        return Ok(false);
    }
    Ok(first == that.change::<N>(operation)?)
}

/// `equals(other)`: whether the two are the same change (`PartialEq` of the crate); changes of
/// different dimensions are values of different types, never equal.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::new`] for an instance that is none.
#[wasm_bindgen]
pub fn coordinate_change_equals(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] other_linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] other_shift: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CoordinateChange.equals";
    let this = Given::this(linear, shift, OPERATION)?;
    let that = Given::this(other_linear, other_shift, OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        equals(this, that, OPERATION)
    )?)
}

/// `point(x)`.
fn point<const N: usize>(
    this: Given,
    x: Coefficients,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let change = this.change::<N>(operation)?;
    let image: Image<N> = match x.fixed::<N>("the point", operation)? {
        Fixed::Exact(x) => change.point(x).map(Image::from),
        Fixed::Float(x) => change.point(x).map(Image::from),
        Fixed::Indices(_) => {
            return Err(Refusal::Type(format!(
                "{operation}: a point is exact or in floating point, not indices"
            )));
        }
    }
    .map_err(Refusal::of(operation))?;
    image.to_js(operation)
}

/// `point(x)`: the coordinates x′ = Q(x − p) of a point, exact or in floating point.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a point of another dimension, and the
/// refusals of [`CoordinateChange::point`].
#[wasm_bindgen(unchecked_return_type = "RationalParts[] | number[]")]
pub fn coordinate_change_point(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.point";
    let this = Given::this(linear, shift, OPERATION)?;
    let x = Coefficients::read(kind, x, "the point", OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        point(this, x, OPERATION)
    )?)
}

/// `direction(uvw)`.
fn direction<const N: usize>(
    this: Given,
    uvw: Coefficients,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let change = this.change::<N>(operation)?;
    let fixed = uvw.fixed::<N>("the direction", operation)?;
    let image: Image<N> =
        direct!(fixed, |v| change.direction(v).map(Image::from)).map_err(Refusal::of(operation))?;
    image.to_js(operation)
}

/// `direction(uvw)`: the coefficients Q·uvw of a vector of direct space in the new basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`CoordinateChange::direction`].
#[wasm_bindgen(unchecked_return_type = "RationalParts[] | number[]")]
pub fn coordinate_change_direction(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] uvw: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.direction";
    let this = Given::this(linear, shift, OPERATION)?;
    let uvw = Coefficients::read(kind, uvw, "the direction", OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        direction(this, uvw, OPERATION)
    )?)
}

/// `face(hkl)`.
fn face<const N: usize>(
    this: Given,
    hkl: Coefficients,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let change = this.change::<N>(operation)?;
    let fixed = hkl.fixed::<N>("the face", operation)?;
    let image: Image<N> =
        reciprocal!(fixed, |h| change.face(h).map(Image::from)).map_err(Refusal::of(operation))?;
    image.to_js(operation)
}

/// `face(hkl)`: the coefficients hkl·P of a vector of reciprocal space in the new basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`CoordinateChange::face`].
#[wasm_bindgen(unchecked_return_type = "RationalParts[] | number[]")]
pub fn coordinate_change_face(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] hkl: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.face";
    let this = Given::this(linear, shift, OPERATION)?;
    let hkl = Coefficients::read(kind, hkl, "the face", OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        face(this, hkl, OPERATION)
    )?)
}

/// `metric(g)`.
fn metric<const N: usize>(
    this: Given,
    g: Vec<Vec<f64>>,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let change = this.change::<N>(operation)?;
    let g = square::<f64, N>(g, "the metric", operation)?;
    let m = change.metric(&g).map_err(Refusal::of(operation))?;
    Ok(to_js(
        &m.rows().iter().map(|r| r.to_vec()).collect::<Vec<_>>(),
    ))
}

/// `metric(g)`: the metric tensor G′ = `PᵀGP` in the new basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a metric of another dimension, and the
/// refusals of [`CoordinateChange::metric`].
#[wasm_bindgen(unchecked_return_type = "number[][]")]
pub fn coordinate_change_metric(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] g: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CoordinateChange.metric";
    let this = Given::this(linear, shift, OPERATION)?;
    let g = rows(g, "the metric", OPERATION, numbers)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        metric(this, g, OPERATION)
    )?)
}

//! [`CoordinateChange`] for the class `CoordinateChange` of the layer in TypeScript
//! (`crates/MAPPING.md`, rule Q): a change holds its P and p as plain values, the parts of their
//! rationals, which pass the boundary with each question and which the crate reads again as a
//! change; every value is made, read and answered by the crate.

use symcrys::{CoordinateChange, Operations, Rational, Tolerance};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    by_dimension, dimension_given, number_rows, other_dimension, rational_rows, square, vector,
};
use crate::boundary::{Refusal, text, tolerance};
use crate::flat::{Encode, Flat, Input};
use crate::vectors::{Coefficients, Fixed, Image, direct, reciprocal};

/// A change as a result: the rows of P and the components of p, rationals.
impl<const N: usize> Encode for CoordinateChange<N> {
    fn encode(&self, out: &mut Flat) {
        self.linear_part().encode(out);
        self.origin_shift().encode(out);
    }
}

/// The change as a flat result of `operation`.
fn result<const N: usize>(
    change: &CoordinateChange<N>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(change, operation)
}

/// P and p of a change as the caller or an instance passes them: the rows of P and the
/// components of p, rationals.
struct Given {
    linear: Vec<Vec<Rational>>,
    shift: Vec<Rational>,
}

impl Given {
    /// The change that the layer wrote (`writeChange` of `ts/change.ts`): the rows of P and
    /// the components of p, rationals.
    fn read_from(r: &mut Input) -> Result<Self, Refusal> {
        Ok(Self {
            linear: r.list(Input::rationals)?,
            shift: r.rationals()?,
        })
    }

    /// The change of the input `data` of `operation`.
    fn read(data: &[f64], operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, Self::read_from)
    }

    /// The number of rows of P, the dimension.
    fn dimension(&self) -> usize {
        self.linear.len()
    }

    /// The change (P, p) as the crate makes it, in the dimension `N`, its parts named as the
    /// arguments of the constructor and the fields of the JSON form, `linear` and `shift`.
    fn change<const N: usize>(
        self,
        operation: &'static str,
    ) -> Result<CoordinateChange<N>, Refusal> {
        let linear = square::<Rational, N>(self.linear, "linear", operation)?;
        let shift = vector::<Rational, N>(self.shift, "shift", operation)?;
        CoordinateChange::new(linear, shift).map_err(Refusal::of(operation))
    }
}

/// The change (P, p) of a `CoordinateChange` that a caller passes to `operation`, which holds P
/// and p as the crate gave them, as the crate makes it in the dimension `N`: a `RangeError` for a
/// change of another dimension.
pub(crate) fn change_given<const N: usize>(
    change: &[f64],
    operation: &'static str,
) -> Result<CoordinateChange<N>, Refusal> {
    other::<N>(Given::read(change, operation)?, "the change", operation)
}

/// `new CoordinateChange(linear, shift)` and `CoordinateChange.fromJSON(json)`.
fn made<const N: usize>(given: Given, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    result(&given.change::<N>(operation)?, operation)
}

/// `new CoordinateChange(linear, shift)`: the change (P, p), exact.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::new`].
#[wasm_bindgen]
pub fn coordinate_change_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange";
    let given = Given::read(change, OPERATION)?;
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
#[wasm_bindgen]
pub fn coordinate_change_from_json(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.fromJSON";
    let given = Given::read(change, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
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
#[wasm_bindgen]
pub fn coordinate_change_from_linear(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] linear: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.fromLinear";
    let linear = rational_rows(linear, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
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
#[wasm_bindgen]
pub fn coordinate_change_read(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.read";
    // P and p in floating point, as the layer wrote them: the rows of P, then p.
    let (linear, shift) = Input::read(change, OPERATION, |r| {
        Ok((r.list(|r| Ok(r.numbers()))?, r.numbers()))
    })?;
    let tolerance = tolerance(options_tolerance, OPERATION)?;
    Ok(by_dimension!(
        linear.len(),
        "linear",
        OPERATION,
        read(linear, shift, tolerance, OPERATION)
    )?)
}

/// `CoordinateChange.identity(dimension)`.
fn identity<const N: usize>(operation: &'static str) -> Result<Vec<f64>, Refusal> {
    result(&CoordinateChange::<N>::identity(), operation)
}

/// `CoordinateChange.identity(dimension)`: the identity (I, 0) of the dimension.
///
/// # Errors
///
/// The refusals of the boundary for the dimension.
#[wasm_bindgen]
pub fn coordinate_change_identity(
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.identity";
    Ok(match dimension_given(dimension, OPERATION)? {
        1 => identity::<1>(OPERATION),
        2 => identity::<2>(OPERATION),
        _ => identity::<3>(OPERATION),
    }?)
}

/// `CoordinateChange.parse(text)`.
fn parsed<const N: usize>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    let change: CoordinateChange<N> = text.parse().map_err(Refusal::of(operation))?;
    result(&change, operation)
}

/// `CoordinateChange.parse(text)`: the change the crate reads, in the first of the dimensions 1,
/// 2 and 3 in which it reads the text, as `Coordinates.parse` reads coordinates (no text is read
/// in two; `crates/MAPPING.md`, decision 4).
///
/// # Errors
///
/// The refusals of the boundary; for a text read in no dimension, the crate's refusal of it in
/// the dimension of the number of its basis vectors, the entries it separates by commas before a
/// `;`, 1 to 3, and of any other number in three dimensions (decision 4).
#[wasm_bindgen]
pub fn coordinate_change_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.parse";
    let input = text(input, "the text", OPERATION)?;
    let read = [parsed::<1>, parsed::<2>, parsed::<3>];
    if let Some(change) = read.iter().find_map(|f| f(&input, OPERATION).ok()) {
        return Ok(change);
    }
    // The dimension of the refusal, by the count of `crates/MAPPING.md`, decision 4; it decides
    // nothing that the crate reads.
    let basis = input.split(';').next().unwrap_or(&input);
    let n = match basis.split(',').count() {
        n @ 1..=3 => n,
        _ => 3,
    };
    Ok(read[n - 1](&input, OPERATION)?)
}

/// `toString()` of `CoordinateChange`.
fn written<const N: usize>(this: Given, operation: &'static str) -> Result<String, Refusal> {
    Ok(this.change::<N>(operation)?.to_string())
}

/// `toString()` of `CoordinateChange`: the crate's text.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::new`] for an instance that is none.
#[wasm_bindgen]
pub fn coordinate_change_to_string(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
) -> Result<String, JsValue> {
    const OPERATION: &str = "CoordinateChange.toString";
    let this = Given::read(change, OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        written(this, OPERATION)
    )?)
}

/// `inverseLinearPart()`.
fn inverse_linear_part<const N: usize>(
    this: Given,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let change = this.change::<N>(operation)?;
    Flat::of(change.inverse_linear_part(), operation)
}

/// `inverseLinearPart()`: Q = P⁻¹.
///
/// # Errors
///
/// The refusals of the boundary and of [`CoordinateChange::new`] for an instance that is none.
#[wasm_bindgen]
pub fn coordinate_change_inverse_linear_part(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.inverseLinearPart";
    let this = Given::read(change, OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        inverse_linear_part(this, OPERATION)
    )?)
}

/// `inverse()`.
fn inverse<const N: usize>(this: Given, operation: &'static str) -> Result<Vec<f64>, Refusal> {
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
#[wasm_bindgen]
pub fn coordinate_change_inverse(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.inverse";
    let this = Given::read(change, OPERATION)?;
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
        return Err(other_dimension(name, n, N, operation));
    }
    other.change::<N>(operation)
}

/// `then(next)`.
fn then<const N: usize>(
    this: Given,
    next: Given,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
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
#[wasm_bindgen]
pub fn coordinate_change_then(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] next: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.then";
    let this = Given::read(change, OPERATION)?;
    let next = Given::read(next, OPERATION)?;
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
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CoordinateChange.equals";
    let this = Given::read(change, OPERATION)?;
    let that = Given::read(other, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
    let change = this.change::<N>(operation)?;
    let image: Image<N> = match x.fixed::<N>("the point", operation)? {
        Fixed::Exact(x) => change.point(x).map(Image::from),
        Fixed::Float(x) => change.point(x).map(Image::from),
        Fixed::Indices(_) => return Err(Coefficients::point_as_indices(operation)),
    }
    .map_err(Refusal::of(operation))?;
    image.flat(operation)
}

/// `point(x)`: the coordinates x′ = Q(x − p) of a point, exact or in floating point.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a point of another dimension, and the
/// refusals of [`CoordinateChange::point`].
#[wasm_bindgen]
pub fn coordinate_change_point(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] x: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.point";
    let this = Given::read(change, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
    let change = this.change::<N>(operation)?;
    let fixed = uvw.fixed::<N>("the direction", operation)?;
    let image: Image<N> =
        direct!(fixed, |v| change.direction(v).map(Image::from)).map_err(Refusal::of(operation))?;
    image.flat(operation)
}

/// `direction(uvw)`: the coefficients Q·uvw of a vector of direct space in the new basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`CoordinateChange::direction`].
#[wasm_bindgen]
pub fn coordinate_change_direction(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] uvw: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.direction";
    let this = Given::read(change, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
    let change = this.change::<N>(operation)?;
    let fixed = hkl.fixed::<N>("the face", operation)?;
    let image: Image<N> =
        reciprocal!(fixed, |h| change.face(h).map(Image::from)).map_err(Refusal::of(operation))?;
    image.flat(operation)
}

/// `face(hkl)`: the coefficients hkl·P of a vector of reciprocal space in the new basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`CoordinateChange::face`].
#[wasm_bindgen]
pub fn coordinate_change_face(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] hkl: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.face";
    let this = Given::read(change, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
    let change = this.change::<N>(operation)?;
    let g = square::<f64, N>(g, "the metric", operation)?;
    Flat::of(
        &change.metric(&g).map_err(Refusal::of(operation))?,
        operation,
    )
}

/// `metric(g)`: the metric tensor G′ = `PᵀGP` in the new basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a metric of another dimension, and the
/// refusals of [`CoordinateChange::metric`].
#[wasm_bindgen]
pub fn coordinate_change_metric(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] change: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] g: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CoordinateChange.metric";
    let this = Given::read(change, OPERATION)?;
    let g = number_rows(g, OPERATION)?;
    Ok(by_dimension!(
        this.dimension(),
        "the linear part",
        OPERATION,
        metric(this, g, OPERATION)
    )?)
}

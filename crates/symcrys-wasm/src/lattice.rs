//! [`Lattice`] and the parameters of a cell for the classes `Lattice`, `CellParameters`,
//! `PlaneCellParameters` and `CellAngles` of the layer in TypeScript (`crates/MAPPING.md`,
//! rule Q): a lattice holds its basis as plain values, which pass the boundary with each question
//! and which the crate reads again as a lattice; the parameters of a cell are their numbers.

use serde::Serialize;
use symcrys::crystal_classes::{CellAngles, CellParameters};
use symcrys::plane_point_groups::PlaneCellParameters;
use symcrys::{Lattice, Magnetic, Metric, NonMagnetic, PointOp, TimeReversal, Tolerance};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{by_dimension, dimension, numbers, rows, square};
use crate::boundary::{Refusal, count_result, number, to_js, tolerance};
use crate::conversion::js_number;
use crate::operations::{Given, Reversal, given_list};
use crate::vectors::{Coefficients, direct, reciprocal};

#[wasm_bindgen(typescript_custom_section)]
const PARAMETERS: &str = r"
/** The parameters of a cell of space, edge lengths and angles in degrees. */
export interface SpaceParameters { a: number; b: number; c: number; alpha: number; beta: number; gamma: number }
/** The parameters of a cell of the plane, edge lengths and the angle in degrees. */
export interface PlaneParameters { a: number; b: number; gamma: number }
/** The angles of a cell in degrees. */
export interface AngleParameters { alpha: number; beta: number; gamma: number }
";

/// The parameters of a cell of space as JavaScript reads them (`SpaceParameters`).
#[derive(Serialize)]
struct Space {
    a: f64,
    b: f64,
    c: f64,
    alpha: f64,
    beta: f64,
    gamma: f64,
}

/// The parameters of a cell of the plane as JavaScript reads them (`PlaneParameters`).
#[derive(Serialize)]
struct Plane {
    a: f64,
    b: f64,
    gamma: f64,
}

/// The angles of a cell as JavaScript reads them (`AngleParameters`).
#[derive(Serialize)]
struct Angles {
    alpha: f64,
    beta: f64,
    gamma: f64,
}

impl From<CellParameters> for Space {
    fn from(p: CellParameters) -> Self {
        Self {
            a: p.a,
            b: p.b,
            c: p.c,
            alpha: p.alpha,
            beta: p.beta,
            gamma: p.gamma,
        }
    }
}

impl From<PlaneCellParameters> for Plane {
    fn from(p: PlaneCellParameters) -> Self {
        Self {
            a: p.a,
            b: p.b,
            gamma: p.gamma,
        }
    }
}

impl From<CellAngles> for Angles {
    fn from(p: CellAngles) -> Self {
        Self {
            alpha: p.alpha,
            beta: p.beta,
            gamma: p.gamma,
        }
    }
}

/// Refuses a field of a value of `operation` that is not finite, with a `RangeError`: a value of
/// the package has a JSON form that reads back as the value, and JSON holds finite numbers only
/// (`GUIDE.md` §5, "Bindings").
fn finite(fields: &[(&str, f64)], operation: &str) -> Result<(), Refusal> {
    match fields.iter().find(|(_, x)| !x.is_finite()) {
        None => Ok(()),
        Some((name, x)) => Err(Refusal::Range(format!(
            "{operation}: {name} is {}, and a value has a JSON form, which holds finite numbers \
             only: pass a finite number",
            js_number(*x)
        ))),
    }
}

/// Refuses a parameter of a cell of space that is not finite ([`finite`]).
fn finite_space(p: &CellParameters, operation: &str) -> Result<(), Refusal> {
    finite(
        &[
            ("a", p.a),
            ("b", p.b),
            ("c", p.c),
            ("alpha", p.alpha),
            ("beta", p.beta),
            ("gamma", p.gamma),
        ],
        operation,
    )
}

/// Refuses an angle of a cell that is not finite ([`finite`]).
fn finite_angles(p: &CellAngles, operation: &str) -> Result<(), Refusal> {
    finite(
        &[("alpha", p.alpha), ("beta", p.beta), ("gamma", p.gamma)],
        operation,
    )
}

/// The parameters of a cell of space that the caller passes to `operation`.
fn space(values: [&JsValue; 6], operation: &'static str) -> Result<CellParameters, Refusal> {
    let [a, b, c, alpha, beta, gamma] = values;
    Ok(CellParameters {
        a: number(a, "a", operation)?,
        b: number(b, "b", operation)?,
        c: number(c, "c", operation)?,
        alpha: number(alpha, "alpha", operation)?,
        beta: number(beta, "beta", operation)?,
        gamma: number(gamma, "gamma", operation)?,
    })
}

/// The parameters of a cell of the plane that the caller passes to `operation`.
fn plane(values: [&JsValue; 3], operation: &'static str) -> Result<PlaneCellParameters, Refusal> {
    let [a, b, gamma] = values;
    Ok(PlaneCellParameters {
        a: number(a, "a", operation)?,
        b: number(b, "b", operation)?,
        gamma: number(gamma, "gamma", operation)?,
    })
}

/// The angles of a cell that the caller passes to `operation`.
fn angles(values: [&JsValue; 3], operation: &'static str) -> Result<CellAngles, Refusal> {
    let [alpha, beta, gamma] = values;
    Ok(CellAngles {
        alpha: number(alpha, "alpha", operation)?,
        beta: number(beta, "beta", operation)?,
        gamma: number(gamma, "gamma", operation)?,
    })
}

/// The basis of a lattice as JavaScript reads it, its rows.
fn basis_result<const N: usize>(lattice: &Lattice<N>) -> JsValue {
    to_js(
        &lattice
            .basis()
            .rows()
            .iter()
            .map(|r| r.to_vec())
            .collect::<Vec<_>>(),
    )
}

/// `new CellParameters({ a, b, c, alpha, beta, gamma })`: the parameters, numbers.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen(unchecked_return_type = "SpaceParameters")]
pub fn cell_parameters_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    let p = space([a, b, c, alpha, beta, gamma], "CellParameters")?;
    finite_space(&p, "CellParameters")?;
    Ok(to_js(&Space::from(p)))
}

/// `CellParameters.fromJSON(json)`: the parameters of the fields of the JSON form.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen(unchecked_return_type = "SpaceParameters")]
pub fn cell_parameters_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    let p = space([a, b, c, alpha, beta, gamma], "CellParameters.fromJSON")?;
    finite_space(&p, "CellParameters.fromJSON")?;
    Ok(to_js(&Space::from(p)))
}

/// `lattice()` of `CellParameters`: the lattice of the cell in the Cartesian frame of the crate.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number; the refusals of [`CellParameters::lattice`].
#[wasm_bindgen(unchecked_return_type = "number[][]")]
pub fn cell_parameters_lattice(
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "CellParameters.lattice";
    let p = space([a, b, c, alpha, beta, gamma], OPERATION)?;
    Ok(basis_result(&p.lattice().map_err(Refusal::of(OPERATION))?))
}

/// `angles()` of `CellParameters`: the angles of the cell.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number.
#[wasm_bindgen(unchecked_return_type = "AngleParameters")]
pub fn cell_parameters_angles(
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    let p = space([a, b, c, alpha, beta, gamma], "CellParameters.angles")?;
    Ok(to_js(&Angles::from(p.angles())))
}

/// `equals(other)` of `CellParameters` (`PartialEq` of the crate).
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number.
#[wasm_bindgen]
pub fn cell_parameters_equals(
    #[wasm_bindgen(unchecked_param_type = "number[]")] this: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number[]")] other: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CellParameters.equals";
    let read = |v: &JsValue, name: &str| -> Result<CellParameters, Refusal> {
        let [a, b, c, alpha, beta, gamma] =
            crate::arrays::array::<f64, 6>(numbers(v, name, OPERATION)?, name, OPERATION)?;
        Ok(CellParameters {
            a,
            b,
            c,
            alpha,
            beta,
            gamma,
        })
    };
    Ok(read(this, "the parameters")? == read(other, "the other parameters")?)
}

/// `new PlaneCellParameters({ a, b, gamma })`: the parameters, numbers.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen(unchecked_return_type = "PlaneParameters")]
pub fn plane_cell_parameters_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    let p = plane([a, b, gamma], "PlaneCellParameters")?;
    finite(
        &[("a", p.a), ("b", p.b), ("gamma", p.gamma)],
        "PlaneCellParameters",
    )?;
    Ok(to_js(&Plane::from(p)))
}

/// `PlaneCellParameters.fromJSON(json)`: the parameters of the fields of the JSON form.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen(unchecked_return_type = "PlaneParameters")]
pub fn plane_cell_parameters_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "PlaneCellParameters.fromJSON";
    let p = plane([a, b, gamma], OPERATION)?;
    finite(&[("a", p.a), ("b", p.b), ("gamma", p.gamma)], OPERATION)?;
    Ok(to_js(&Plane::from(p)))
}

/// `lattice()` of `PlaneCellParameters`: the lattice of the cell of the plane.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number; the refusals of
/// [`PlaneCellParameters::lattice`].
#[wasm_bindgen(unchecked_return_type = "number[][]")]
pub fn plane_cell_parameters_lattice(
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "PlaneCellParameters.lattice";
    let p = plane([a, b, gamma], OPERATION)?;
    Ok(basis_result(&p.lattice().map_err(Refusal::of(OPERATION))?))
}

/// `equals(other)` of `PlaneCellParameters` (`PartialEq` of the crate).
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number.
#[wasm_bindgen]
pub fn plane_cell_parameters_equals(
    #[wasm_bindgen(unchecked_param_type = "number[]")] this: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number[]")] other: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "PlaneCellParameters.equals";
    let read = |v: &JsValue, name: &str| -> Result<PlaneCellParameters, Refusal> {
        let [a, b, gamma] =
            crate::arrays::array::<f64, 3>(numbers(v, name, OPERATION)?, name, OPERATION)?;
        Ok(PlaneCellParameters { a, b, gamma })
    };
    Ok(read(this, "the parameters")? == read(other, "the other parameters")?)
}

/// `new CellAngles({ alpha, beta, gamma })`: the angles, numbers.
///
/// # Errors
///
/// A `TypeError` for an angle that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen(unchecked_return_type = "AngleParameters")]
pub fn cell_angles_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    let p = angles([alpha, beta, gamma], "CellAngles")?;
    finite_angles(&p, "CellAngles")?;
    Ok(to_js(&Angles::from(p)))
}

/// `CellAngles.fromJSON(json)`: the angles of the fields of the JSON form.
///
/// # Errors
///
/// A `TypeError` for an angle that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen(unchecked_return_type = "AngleParameters")]
pub fn cell_angles_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<JsValue, JsValue> {
    let p = angles([alpha, beta, gamma], "CellAngles.fromJSON")?;
    finite_angles(&p, "CellAngles.fromJSON")?;
    Ok(to_js(&Angles::from(p)))
}

/// `isCell()` of `CellAngles`: whether the angles belong to a cell.
///
/// # Errors
///
/// A `TypeError` for an angle that is no number; the refusals of [`CellAngles::is_cell`].
#[wasm_bindgen]
pub fn cell_angles_is_cell(
    #[wasm_bindgen(unchecked_param_type = "number")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] gamma: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CellAngles.isCell";
    Ok(angles([alpha, beta, gamma], OPERATION)?
        .is_cell()
        .map_err(Refusal::of(OPERATION))?)
}

/// `equals(other)` of `CellAngles` (`PartialEq` of the crate).
///
/// # Errors
///
/// A `TypeError` for an angle that is no number.
#[wasm_bindgen]
pub fn cell_angles_equals(
    #[wasm_bindgen(unchecked_param_type = "number[]")] this: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number[]")] other: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CellAngles.equals";
    let read = |v: &JsValue, name: &str| -> Result<CellAngles, Refusal> {
        let [alpha, beta, gamma] =
            crate::arrays::array::<f64, 3>(numbers(v, name, OPERATION)?, name, OPERATION)?;
        Ok(CellAngles { alpha, beta, gamma })
    };
    Ok(read(this, "the angles")? == read(other, "the other angles")?)
}

/// The basis of the lattice a method is called on, or that a caller passes, as rows.
fn basis_rows(
    basis: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Vec<Vec<f64>>, Refusal> {
    rows(basis, name, operation, numbers)
}

/// The lattice of the basis `rows`, in the dimension `N`.
fn lattice<const N: usize>(
    rows: Vec<Vec<f64>>,
    name: &str,
    operation: &'static str,
) -> Result<Lattice<N>, Refusal> {
    Lattice::new(square::<f64, N>(rows, name, operation)?).map_err(Refusal::of(operation))
}

/// The lattice of the basis that an instance of `Lattice` passes as the argument `name` of
/// `operation`, in the dimension `N` of what it is passed to.
pub(crate) fn lattice_of<const N: usize>(
    basis: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Lattice<N>, Refusal> {
    lattice::<N>(basis_rows(basis, name, operation)?, name, operation)
}

/// `new Lattice(basis)` and `Lattice.fromJSON(json)`.
fn made<const N: usize>(rows: Vec<Vec<f64>>, operation: &'static str) -> Result<JsValue, Refusal> {
    Ok(basis_result(&lattice::<N>(rows, "basis", operation)?))
}

/// `new Lattice(basis)`: the lattice of the basis whose columns are the edge vectors.
///
/// # Errors
///
/// The refusals of the boundary and of [`Lattice::new`].
#[wasm_bindgen(unchecked_return_type = "number[][]")]
pub fn lattice_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice";
    let rows = basis_rows(basis, "basis", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "basis",
        OPERATION,
        made(rows, OPERATION)
    )?)
}

/// `Lattice.fromJSON(json)`: the lattice of the basis of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of [`Lattice::new`].
#[wasm_bindgen(unchecked_return_type = "number[][]")]
pub fn lattice_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice.fromJSON";
    let rows = basis_rows(basis, "basis", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "basis",
        OPERATION,
        made(rows, OPERATION)
    )?)
}

/// `metric()`.
fn metric<const N: usize>(
    rows: Vec<Vec<f64>>,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let m = lattice::<N>(rows, "the basis", operation)?
        .metric()
        .map_err(Refusal::of(operation))?;
    Ok(to_js(
        &m.rows().iter().map(|r| r.to_vec()).collect::<Vec<_>>(),
    ))
}

/// `metric()`: the metric tensor G = `AᵀA`.
///
/// # Errors
///
/// The refusals of [`Lattice::metric`].
#[wasm_bindgen(unchecked_return_type = "number[][]")]
pub fn lattice_metric(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice.metric";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        metric(rows, OPERATION)
    )?)
}

/// `reciprocal()`.
fn reciprocal_basis<const N: usize>(
    rows: Vec<Vec<f64>>,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let m = lattice::<N>(rows, "the basis", operation)?
        .reciprocal()
        .map_err(Refusal::of(operation))?;
    Ok(to_js(
        &m.rows().iter().map(|r| r.to_vec()).collect::<Vec<_>>(),
    ))
}

/// `reciprocal()`: the reciprocal basis A⁻ᵀ.
///
/// # Errors
///
/// The refusals of [`Lattice::reciprocal`].
#[wasm_bindgen(unchecked_return_type = "number[][]")]
pub fn lattice_reciprocal(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice.reciprocal";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        reciprocal_basis(rows, OPERATION)
    )?)
}

/// `direction(uvw)`.
fn direction<const N: usize>(
    rows: Vec<Vec<f64>>,
    uvw: Coefficients,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let fixed = uvw.fixed::<N>("the direction", operation)?;
    let v = direct!(fixed, |v| lattice.direction(v)).map_err(Refusal::of(operation))?;
    Ok(to_js(&v.components().to_vec()))
}

/// `direction(uvw)`: the Cartesian unit vector of a direction.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`Lattice::direction`].
#[wasm_bindgen(unchecked_return_type = "number[]")]
pub fn lattice_direction(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] uvw: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice.direction";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    let uvw = Coefficients::read(kind, uvw, "the direction", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        direction(rows, uvw, OPERATION)
    )?)
}

/// `faceNormal(hkl)`.
fn face_normal<const N: usize>(
    rows: Vec<Vec<f64>>,
    hkl: Coefficients,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let fixed = hkl.fixed::<N>("the face", operation)?;
    let v = reciprocal!(fixed, |h| lattice.face_normal(h)).map_err(Refusal::of(operation))?;
    Ok(to_js(&v.components().to_vec()))
}

/// `faceNormal(hkl)`: the Cartesian unit normal of a face.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`Lattice::face_normal`].
#[wasm_bindgen(unchecked_return_type = "number[]")]
pub fn lattice_face_normal(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] hkl: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice.faceNormal";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    let hkl = Coefficients::read(kind, hkl, "the face", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        face_normal(rows, hkl, OPERATION)
    )?)
}

/// `angleBetweenDirections(u, v)`.
fn angle_between_directions<const N: usize>(
    rows: Vec<Vec<f64>>,
    u: Coefficients,
    v: Coefficients,
    operation: &'static str,
) -> Result<f64, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let u = u.fixed::<N>("u", operation)?;
    let v = v.fixed::<N>("v", operation)?;
    direct!(u, |u| direct!(v, |v| lattice
        .angle_between_directions(u, v)))
    .map_err(Refusal::of(operation))
}

/// `angleBetweenDirections(u, v)`: the angle in degrees between two directions.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`Lattice::angle_between_directions`].
#[wasm_bindgen]
pub fn lattice_angle_between_directions(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] u_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] u: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] v_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] v: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "Lattice.angleBetweenDirections";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    let u = Coefficients::read(u_kind, u, "u", OPERATION)?;
    let v = Coefficients::read(v_kind, v, "v", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        angle_between_directions(rows, u, v, OPERATION)
    )?)
}

/// `angleBetweenFaces(h1, h2)`.
fn angle_between_faces<const N: usize>(
    rows: Vec<Vec<f64>>,
    h1: Coefficients,
    h2: Coefficients,
    operation: &'static str,
) -> Result<f64, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let h1 = h1.fixed::<N>("h1", operation)?;
    let h2 = h2.fixed::<N>("h2", operation)?;
    reciprocal!(h1, |a| reciprocal!(h2, |b| lattice
        .angle_between_faces(a, b)))
    .map_err(Refusal::of(operation))
}

/// `angleBetweenFaces(h1, h2)`: the angle in degrees between the normals of two faces.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`Lattice::angle_between_faces`].
#[wasm_bindgen]
pub fn lattice_angle_between_faces(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] h1_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] h1: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] h2_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] h2: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "Lattice.angleBetweenFaces";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    let h1 = Coefficients::read(h1_kind, h1, "h1", OPERATION)?;
    let h2 = Coefficients::read(h2_kind, h2, "h2", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        angle_between_faces(rows, h1, h2, OPERATION)
    )?)
}

/// `parameters()`: the parameters of the cell, of space or of the plane.
///
/// # Errors
///
/// The refusals of the boundary and a `RangeError` for a lattice of the line, which has no
/// parameters of a cell in the crate.
#[wasm_bindgen(unchecked_return_type = "SpaceParameters | PlaneParameters")]
pub fn lattice_parameters(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice.parameters";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    match dimension(rows.len(), "the basis", OPERATION)? {
        3 => Ok(to_js(&Space::from(
            lattice::<3>(rows, "the basis", OPERATION)?.parameters(),
        ))),
        2 => Ok(to_js(&Plane::from(
            lattice::<2>(rows, "the basis", OPERATION)?.parameters(),
        ))),
        _ => Err(Refusal::Range(format!(
            "{OPERATION}: the lattice is of the line, and the crate gives the parameters of a \
             cell of space and of the plane: ask a lattice of 2 or 3 dimensions"
        ))
        .into()),
    }
}

/// `equals(other)`.
fn equals<const N: usize>(
    rows: Vec<Vec<f64>>,
    other: Vec<Vec<f64>>,
    operation: &'static str,
) -> Result<bool, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    if other.len() != N {
        return Ok(false);
    }
    Ok(lattice == self::lattice::<N>(other, "the other basis", operation)?)
}

/// `equals(other)`: whether the two are the same lattice (`PartialEq` of the crate, of the
/// bases); lattices of different dimensions are values of different types, never equal.
///
/// # Errors
///
/// The refusals of the boundary and of [`Lattice::new`] for an instance that is none.
#[wasm_bindgen]
pub fn lattice_equals(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] other: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "Lattice.equals";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    let other = basis_rows(other, "the other basis", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        equals(rows, other, OPERATION)
    )?)
}

/// The indices of the operations of a list of one kind in the Bravais group of the lattice.
fn bravais_indices<const N: usize, T: TimeReversal>(
    lattice: &Lattice<N>,
    operations: &[PointOp<N, T>],
    tolerance: Option<f64>,
) -> symcrys::Result<Vec<usize>> {
    match tolerance {
        None => lattice.operations_in_bravais_group(operations),
        Some(t) => Tolerance::<Metric>::try_from(t)
            .and_then(|t| lattice.operations_in_bravais_group_with(operations, t)),
    }
}

/// The point operations of a list, of the type `PointOp<N, T>`.
fn point_operations<const N: usize, T: Reversal>(
    operations: Vec<Given>,
    operation: &'static str,
) -> Result<Vec<PointOp<N, T>>, Refusal> {
    operations
        .into_iter()
        .enumerate()
        .map(|(i, op)| op.typed::<N, T, ()>(&format!("operation {i}"), operation))
        .collect()
}

/// `operationsInBravaisGroup(operations, { tolerance })`.
fn in_bravais_group<const N: usize>(
    rows: Vec<Vec<f64>>,
    operations: Vec<Given>,
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let magnetic = operations.first().is_some_and(|op| op.kind().0);
    if operations.iter().any(|op| op.kind() != (magnetic, false)) {
        return Err(Refusal::Type(format!(
            "{operation}: the operations are point operations, all without or all with time \
             reversal"
        )));
    }
    let indices = if magnetic {
        let ops = point_operations::<N, Magnetic>(operations, operation)?;
        bravais_indices(&lattice, &ops, tolerance)
    } else {
        let ops = point_operations::<N, NonMagnetic>(operations, operation)?;
        bravais_indices(&lattice, &ops, tolerance)
    }
    .map_err(Refusal::of(operation))?;
    let indices = indices
        .into_iter()
        .map(|i| count_result(i, operation))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(to_js(&indices))
}

/// `operationsInBravaisGroup(operations, { tolerance })`: the 0-based indices of the point
/// operations of a list in the Bravais group of the lattice, within the tolerance, or the
/// crate's default where none is given.
///
/// # Errors
///
/// The refusals of the boundary; a `TypeError` for a list of affine operations or of both kinds
/// of time reversal; a `RangeError` for an operation of another dimension; the refusals of
/// [`Lattice::operations_in_bravais_group_with`].
#[wasm_bindgen(unchecked_return_type = "number[]")]
pub fn lattice_operations_in_bravais_group(
    #[wasm_bindgen(unchecked_param_type = "unknown")] basis: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] operations: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Lattice.operationsInBravaisGroup";
    let rows = basis_rows(basis, "the basis", OPERATION)?;
    let operations = given_list(operations, "the operations", OPERATION)?;
    let tolerance = tolerance(options_tolerance, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        in_bravais_group(rows, operations, tolerance, OPERATION)
    )?)
}

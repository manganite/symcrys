//! [`LatticeBasis`] and the parameters of a cell for the classes `LatticeBasis`, `CellParameters`,
//! `PlaneCellParameters` and `CellAngles` of the layer in TypeScript (`crates/MAPPING.md`,
//! rule Q): a lattice basis holds its basis vectors as plain values, which pass the boundary with
//! each question and which the crate reads again as a lattice basis; the parameters of a cell are
//! their numbers.

use symcrys::lattices::{CellAngles, CellParameters, LatticeBasis, PlaneCellParameters};
use symcrys::{Magnetic, MetricTensors, NonMagnetic, PointOp, TimeReversal, Tolerance};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    by_dimension, dimension, number_rows, numbers, only_of, square_of_value, vector,
};
use crate::boundary::{Refusal, count_result, number, tolerance};
use crate::conversion::js_number;
use crate::flat::{Encode, Flat};
use crate::operations::{Given, Reversal};
use crate::vectors::{Coefficients, direct, reciprocal};

/// The parameters of a cell of space as a result: its fields in their order.
impl Encode for CellParameters {
    fn encode(&self, out: &mut Flat) {
        for x in [self.a, self.b, self.c, self.alpha, self.beta, self.gamma] {
            x.encode(out);
        }
    }
}

/// The parameters of a cell of the plane as a result: its fields in their order.
impl Encode for PlaneCellParameters {
    fn encode(&self, out: &mut Flat) {
        for x in [self.a, self.b, self.gamma] {
            x.encode(out);
        }
    }
}

/// The angles of a cell as a result: its fields in their order.
impl Encode for CellAngles {
    fn encode(&self, out: &mut Flat) {
        for x in [self.alpha, self.beta, self.gamma] {
            x.encode(out);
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

/// The basis of a lattice as a flat result of `operation`, its rows.
fn basis_result<const N: usize>(
    lattice: &LatticeBasis<N>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(lattice.basis(), operation)
}

/// `new CellParameters({ a, b, c, alpha, beta, gamma })`: the parameters, numbers.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen]
pub fn cell_parameters_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    let p = space([a, b, c, alpha, beta, gamma], "CellParameters")?;
    finite_space(&p, "CellParameters")?;
    Ok(Flat::of(&p, "CellParameters")?)
}

/// `CellParameters.fromJSON(json)`: the parameters of the fields of the JSON form.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen]
pub fn cell_parameters_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    let p = space([a, b, c, alpha, beta, gamma], "CellParameters.fromJSON")?;
    finite_space(&p, "CellParameters.fromJSON")?;
    Ok(Flat::of(&p, "CellParameters.fromJSON")?)
}

/// `latticeBasis()` of `CellParameters`: the lattice basis of the cell in the Cartesian frame of
/// the crate.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number; the refusals of
/// [`CellParameters::lattice_basis`].
#[wasm_bindgen]
pub fn cell_parameters_lattice_basis(
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "CellParameters.latticeBasis";
    let p = space([a, b, c, alpha, beta, gamma], OPERATION)?;
    Ok(basis_result(
        &p.lattice_basis().map_err(Refusal::of(OPERATION))?,
        OPERATION,
    )?)
}

/// `angles()` of `CellParameters`: the angles of the cell.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number.
#[wasm_bindgen]
pub fn cell_parameters_angles(
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] c: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    let p = space([a, b, c, alpha, beta, gamma], "CellParameters.angles")?;
    Ok(Flat::of(&p.angles(), "CellParameters.angles")?)
}

/// `equals(other)` of `CellParameters` (`PartialEq` of the crate).
///
/// # Errors
///
/// A `RangeError` for another number of parameters than six.
#[wasm_bindgen]
pub fn cell_parameters_equals(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] this: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CellParameters.equals";
    let read = |v: &[f64], name: &str| -> Result<CellParameters, Refusal> {
        let [a, b, c, alpha, beta, gamma] =
            crate::arrays::array::<f64, 6>(numbers(v, OPERATION)?, name, OPERATION)?;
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
#[wasm_bindgen]
pub fn plane_cell_parameters_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    let p = plane([a, b, gamma], "PlaneCellParameters")?;
    finite(
        &[("a", p.a), ("b", p.b), ("gamma", p.gamma)],
        "PlaneCellParameters",
    )?;
    Ok(Flat::of(&p, "PlaneCellParameters")?)
}

/// `PlaneCellParameters.fromJSON(json)`: the parameters of the fields of the JSON form.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen]
pub fn plane_cell_parameters_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "PlaneCellParameters.fromJSON";
    let p = plane([a, b, gamma], OPERATION)?;
    finite(&[("a", p.a), ("b", p.b), ("gamma", p.gamma)], OPERATION)?;
    Ok(Flat::of(&p, OPERATION)?)
}

/// `latticeBasis()` of `PlaneCellParameters`: the lattice basis of the cell of the plane.
///
/// # Errors
///
/// A `TypeError` for a parameter that is no number; the refusals of
/// [`PlaneCellParameters::lattice_basis`].
#[wasm_bindgen]
pub fn plane_cell_parameters_lattice_basis(
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "PlaneCellParameters.latticeBasis";
    let p = plane([a, b, gamma], OPERATION)?;
    Ok(basis_result(
        &p.lattice_basis().map_err(Refusal::of(OPERATION))?,
        OPERATION,
    )?)
}

/// `equals(other)` of `PlaneCellParameters` (`PartialEq` of the crate).
///
/// # Errors
///
/// A `RangeError` for another number of parameters than three.
#[wasm_bindgen]
pub fn plane_cell_parameters_equals(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] this: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "PlaneCellParameters.equals";
    let read = |v: &[f64], name: &str| -> Result<PlaneCellParameters, Refusal> {
        let [a, b, gamma] =
            crate::arrays::array::<f64, 3>(numbers(v, OPERATION)?, name, OPERATION)?;
        Ok(PlaneCellParameters { a, b, gamma })
    };
    Ok(read(this, "the parameters")? == read(other, "the other parameters")?)
}

/// `new CellAngles({ alpha, beta, gamma })`: the angles, numbers.
///
/// # Errors
///
/// A `TypeError` for an angle that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen]
pub fn cell_angles_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    let p = angles([alpha, beta, gamma], "CellAngles")?;
    finite_angles(&p, "CellAngles")?;
    Ok(Flat::of(&p, "CellAngles")?)
}

/// `CellAngles.fromJSON(json)`: the angles of the fields of the JSON form.
///
/// # Errors
///
/// A `TypeError` for an angle that is no number, a `RangeError` for one that is not finite.
#[wasm_bindgen]
pub fn cell_angles_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] alpha: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] beta: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] gamma: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    let p = angles([alpha, beta, gamma], "CellAngles.fromJSON")?;
    finite_angles(&p, "CellAngles.fromJSON")?;
    Ok(Flat::of(&p, "CellAngles.fromJSON")?)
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
/// A `RangeError` for another number of angles than three.
#[wasm_bindgen]
pub fn cell_angles_equals(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] this: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CellAngles.equals";
    let read = |v: &[f64], name: &str| -> Result<CellAngles, Refusal> {
        let [alpha, beta, gamma] =
            crate::arrays::array::<f64, 3>(numbers(v, OPERATION)?, name, OPERATION)?;
        Ok(CellAngles { alpha, beta, gamma })
    };
    Ok(read(this, "the angles")? == read(other, "the other angles")?)
}

/// The basis of the lattice a method is called on, or that a caller passes, as rows: the input
/// `basis` of `operation`.
fn basis_rows(basis: &[f64], operation: &'static str) -> Result<Vec<Vec<f64>>, Refusal> {
    number_rows(basis, operation)
}

/// The lattice of the basis `rows`, in the dimension `N`.
pub(crate) fn lattice<const N: usize>(
    rows: Vec<Vec<f64>>,
    name: &str,
    operation: &'static str,
) -> Result<LatticeBasis<N>, Refusal> {
    LatticeBasis::new(square_of_value::<f64, N>(rows, name, name, operation)?)
        .map_err(Refusal::of(operation))
}

/// `new LatticeBasis(basis)` and `LatticeBasis.fromJSON(json)`.
fn made<const N: usize>(rows: Vec<Vec<f64>>, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    basis_result(&lattice::<N>(rows, "basis", operation)?, operation)
}

/// `new LatticeBasis(basis)`: the lattice of the basis whose columns are the edge vectors.
///
/// # Errors
///
/// The refusals of the boundary and of [`LatticeBasis::new`].
#[wasm_bindgen]
pub fn lattice_basis_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis";
    let rows = basis_rows(basis, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "basis",
        OPERATION,
        made(rows, OPERATION)
    )?)
}

/// `LatticeBasis.fromJSON(json)`: the lattice of the basis of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of [`LatticeBasis::new`].
#[wasm_bindgen]
pub fn lattice_basis_from_json(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.fromJSON";
    let rows = basis_rows(basis, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
    let m = lattice::<N>(rows, "the basis", operation)?
        .metric()
        .map_err(Refusal::of(operation))?;
    Flat::of(&m, operation)
}

/// `metric()`: the metric tensor G = `AᵀA`.
///
/// # Errors
///
/// The refusals of [`LatticeBasis::metric`].
#[wasm_bindgen]
pub fn lattice_basis_metric(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.metric";
    let rows = basis_rows(basis, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        metric(rows, OPERATION)
    )?)
}

/// `volume()`.
fn volume<const N: usize>(rows: Vec<Vec<f64>>, operation: &'static str) -> Result<f64, Refusal> {
    lattice::<N>(rows, "the basis", operation)?
        .volume()
        .map_err(Refusal::of(operation))
}

/// `volume()`: the volume of the cell.
///
/// # Errors
///
/// The refusals of [`LatticeBasis::volume`].
#[wasm_bindgen]
pub fn lattice_basis_volume(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
) -> Result<f64, JsValue> {
    const OPERATION: &str = "LatticeBasis.volume";
    let rows = basis_rows(basis, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        volume(rows, OPERATION)
    )?)
}

/// `reciprocal()`.
fn reciprocal_basis<const N: usize>(
    rows: Vec<Vec<f64>>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let m = lattice::<N>(rows, "the basis", operation)?
        .reciprocal()
        .map_err(Refusal::of(operation))?;
    Flat::of(&m, operation)
}

/// `reciprocal()`: the reciprocal basis A⁻ᵀ.
///
/// # Errors
///
/// The refusals of [`LatticeBasis::reciprocal`].
#[wasm_bindgen]
pub fn lattice_basis_reciprocal(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.reciprocal";
    let rows = basis_rows(basis, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let fixed = uvw.fixed::<N>("the direction", operation)?;
    let v = direct!(fixed, |v| lattice.direction(v)).map_err(Refusal::of(operation))?;
    Flat::of(&v.components().to_vec(), operation)
}

/// `direction(uvw)`: the Cartesian unit vector of a direction.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`LatticeBasis::direction`].
#[wasm_bindgen]
pub fn lattice_basis_direction(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] uvw: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.direction";
    let rows = basis_rows(basis, OPERATION)?;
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
) -> Result<Vec<f64>, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let fixed = hkl.fixed::<N>("the face", operation)?;
    let v = reciprocal!(fixed, |h| lattice.face_normal(h)).map_err(Refusal::of(operation))?;
    Flat::of(&v.components().to_vec(), operation)
}

/// `faceNormal(hkl)`: the Cartesian unit normal of a face.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`LatticeBasis::face_normal`].
#[wasm_bindgen]
pub fn lattice_basis_face_normal(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] hkl: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.faceNormal";
    let rows = basis_rows(basis, OPERATION)?;
    let hkl = Coefficients::read(kind, hkl, "the face", OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        face_normal(rows, hkl, OPERATION)
    )?)
}

/// `directCoefficients(vector)`.
fn direct_coefficients<const N: usize>(
    rows: Vec<Vec<f64>>,
    v: Vec<f64>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let v = vector::<f64, N>(v, "the vector", operation)?;
    let coefficients = lattice
        .direct_coefficients(v)
        .map_err(Refusal::of(operation))?;
    Flat::of(coefficients.components().as_slice(), operation)
}

/// `directCoefficients(vector)`: the coefficients of a Cartesian vector in the basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`LatticeBasis::direct_coefficients`].
#[wasm_bindgen]
pub fn lattice_basis_direct_coefficients(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] vector: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.directCoefficients";
    let rows = basis_rows(basis, OPERATION)?;
    let v = numbers(vector, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        direct_coefficients(rows, v, OPERATION)
    )?)
}

/// `reciprocalCoefficients(vector)`.
fn reciprocal_coefficients<const N: usize>(
    rows: Vec<Vec<f64>>,
    v: Vec<f64>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let lattice = lattice::<N>(rows, "the basis", operation)?;
    let v = vector::<f64, N>(v, "the vector", operation)?;
    let coefficients = lattice
        .reciprocal_coefficients(v)
        .map_err(Refusal::of(operation))?;
    Flat::of(coefficients.components().as_slice(), operation)
}

/// `reciprocalCoefficients(vector)`: the coefficients of a Cartesian vector in the reciprocal basis.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for a vector of another dimension, and the
/// refusals of [`LatticeBasis::reciprocal_coefficients`].
#[wasm_bindgen]
pub fn lattice_basis_reciprocal_coefficients(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] vector: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.reciprocalCoefficients";
    let rows = basis_rows(basis, OPERATION)?;
    let v = numbers(vector, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        reciprocal_coefficients(rows, v, OPERATION)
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
/// refusals of [`LatticeBasis::angle_between_directions`].
#[wasm_bindgen]
pub fn lattice_basis_angle_between_directions(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] u_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] u: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] v_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] v: &[f64],
) -> Result<f64, JsValue> {
    const OPERATION: &str = "LatticeBasis.angleBetweenDirections";
    let rows = basis_rows(basis, OPERATION)?;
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
/// refusals of [`LatticeBasis::angle_between_faces`].
#[wasm_bindgen]
pub fn lattice_basis_angle_between_faces(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] h1_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] h1: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'indices' | 'exact' | 'float'")] h2_kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] h2: &[f64],
) -> Result<f64, JsValue> {
    const OPERATION: &str = "LatticeBasis.angleBetweenFaces";
    let rows = basis_rows(basis, OPERATION)?;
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
#[wasm_bindgen]
pub fn lattice_basis_parameters(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.parameters";
    let rows = basis_rows(basis, OPERATION)?;
    match dimension(rows.len(), "the basis", OPERATION)? {
        3 => Ok(Flat::of(
            &lattice::<3>(rows, "the basis", OPERATION)?.parameters(),
            OPERATION,
        )?),
        2 => Ok(Flat::of(
            &lattice::<2>(rows, "the basis", OPERATION)?.parameters(),
            OPERATION,
        )?),
        n => Err(only_of("lattices of dimension 2 and 3", n, OPERATION).into()),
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
/// The refusals of the boundary and of [`LatticeBasis::new`] for an instance that is none.
#[wasm_bindgen]
pub fn lattice_basis_equals(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "LatticeBasis.equals";
    let rows = basis_rows(basis, OPERATION)?;
    let other = basis_rows(other, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        equals(rows, other, OPERATION)
    )?)
}

/// The indices of the operations of a list of one kind in the Bravais group of the lattice.
fn bravais_indices<const N: usize, T: TimeReversal>(
    lattice: &LatticeBasis<N>,
    operations: &[PointOp<N, T>],
    tolerance: Option<f64>,
) -> symcrys::Result<Vec<usize>> {
    match tolerance {
        None => lattice.operations_in_bravais_group(operations),
        Some(t) => Tolerance::<MetricTensors>::try_from(t)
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
) -> Result<Vec<f64>, Refusal> {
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
    Flat::of(&indices, operation)
}

/// `operationsInBravaisGroup(operations, { tolerance })`: the 0-based indices of the point
/// operations of a list in the Bravais group of the lattice, within the tolerance, or the
/// crate's default where none is given.
///
/// # Errors
///
/// The refusals of the boundary; a `TypeError` for a list of affine operations or of both kinds
/// of time reversal; a `RangeError` for an operation of another dimension; the refusals of
/// [`LatticeBasis::operations_in_bravais_group_with`].
#[wasm_bindgen]
pub fn lattice_basis_operations_in_bravais_group(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] operations: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeBasis.operationsInBravaisGroup";
    let rows = basis_rows(basis, OPERATION)?;
    let operations = Given::list(operations, OPERATION)?;
    let tolerance = tolerance(options_tolerance, OPERATION)?;
    Ok(by_dimension!(
        rows.len(),
        "the basis",
        OPERATION,
        in_bravais_group(rows, operations, tolerance, OPERATION)
    )?)
}

//! Unit cell, metric tensor, reciprocal basis, and interplanar/interaxial angles.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{
    IntMat3, Mat3, Vec3, apply, check_finite_mat3, check_finite_vec3, clean_zero, cross, dot,
    inverse, is_singular, multiply, norm, transpose,
};
use crate::tolerances::{FLAT_CELL_RADICAND, ToleranceKind, ToleranceOptions};

/// Lattice parameters of a unit cell: edge lengths `a, b, c` and angles `alpha, beta, gamma` in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LatticeParameters {
    /// Edge length `a`.
    pub a: f64,
    /// Edge length `b`.
    pub b: f64,
    /// Edge length `c`.
    pub c: f64,
    /// Angle `α` between `b` and `c`, in degrees.
    pub alpha: f64,
    /// Angle `β` between `a` and `c`, in degrees.
    pub beta: f64,
    /// Angle `γ` between `a` and `b`, in degrees.
    pub gamma: f64,
}

impl From<LatticeParameters> for CellAngles {
    fn from(p: LatticeParameters) -> Self {
        Self {
            alpha: p.alpha,
            beta: p.beta,
            gamma: p.gamma,
        }
    }
}

/// Three cell angles `alpha, beta, gamma` in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CellAngles {
    /// Angle `α` between `b` and `c`, in degrees.
    pub alpha: f64,
    /// Angle `β` between `a` and `c`, in degrees.
    pub beta: f64,
    /// Angle `γ` between `a` and `b`, in degrees.
    pub gamma: f64,
}

impl CellAngles {
    /// Creates a [`CellAngles`] value from `alpha`, `beta`, and `gamma` in degrees.
    #[must_use]
    pub const fn new(alpha: f64, beta: f64, gamma: f64) -> Self {
        Self { alpha, beta, gamma }
    }
}

/// Options for [`is_valid_cell_with`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IsValidCellOptions {
    /// Smallest accepted volume ratio `V / (abc)` in `[0.0, 1.0]`.
    pub min_volume_ratio: Option<f64>,
}

impl IsValidCellOptions {
    /// Creates default options (`min_volume_ratio: None`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            min_volume_ratio: None,
        }
    }

    /// Sets the minimum accepted volume ratio `V / (abc)` in `[0.0, 1.0]`.
    #[must_use]
    pub const fn with_min_volume_ratio(mut self, ratio: f64) -> Self {
        self.min_volume_ratio = Some(ratio);
        self
    }
}

/// Cosine of an angle in degrees, exact at the multiples of 30° that standard cells use (`60°`, `90°`, `120°`, `180°`, …).
fn cos_deg(x: f64) -> f64 {
    let k = clean_zero(x.rem_euclid(360.0));
    for (deg, val) in [
        (0.0_f64, 1.0),
        (60.0, 0.5),
        (90.0, 0.0),
        (120.0, -0.5),
        (180.0, -1.0),
        (240.0, -0.5),
        (270.0, 0.0),
        (300.0, 0.5),
    ] {
        if k.to_bits() == deg.to_bits() {
            return val;
        }
    }
    x.to_radians().cos()
}

fn volume_radicand(angles: CellAngles) -> f64 {
    let ca = cos_deg(angles.alpha);
    let cb = cos_deg(angles.beta);
    let cg = cos_deg(angles.gamma);
    1.0 - ca * ca - cb * cb - cg * cg + 2.0 * ca * cb * cg
}

/// Returns whether three cell angles (in degrees) form a valid non-flat unit cell.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if any angle is not finite.
pub fn is_valid_cell(angles: impl Into<CellAngles>) -> Result<bool> {
    is_valid_cell_with(angles, IsValidCellOptions::default())
}

/// Returns whether three cell angles (in degrees) form a valid unit cell satisfying `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if any angle is non-finite or if `min_volume_ratio` is
/// outside `[0.0, 1.0]` (or non-finite).
pub fn is_valid_cell_with(
    angles: impl Into<CellAngles>,
    options: IsValidCellOptions,
) -> Result<bool> {
    let angles = angles.into();
    for (name, x) in [
        ("alpha", angles.alpha),
        ("beta", angles.beta),
        ("gamma", angles.gamma),
    ] {
        if !x.is_finite() {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("The angle {name} must be a finite number of degrees, not {x}"),
            ));
        }
    }
    let min = options.min_volume_ratio.unwrap_or(0.0);
    if !min.is_finite() || !(0.0..=1.0).contains(&min) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("is_valid_cell: min_volume_ratio must be a number from 0 to 1, not {min}"),
        ));
    }
    if [angles.alpha, angles.beta, angles.gamma]
        .iter()
        .any(|&x| x <= 0.0 || x >= 180.0)
    {
        return Ok(false);
    }
    let r = volume_radicand(angles);
    if r <= FLAT_CELL_RADICAND {
        return Ok(false);
    }
    Ok(r.sqrt() >= min)
}

/// Cartesian basis matrix of a cell (columns `a`, `b`, `c`) in the standard frame (`a || x`, `b` in
/// the `xy` plane with `y > 0`, `c` towards `+z`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if any edge length is not positive and finite, or
/// [`ErrorKind::InvalidGeometry`] if the angles do not define a valid non-flat cell.
pub fn lattice_from_parameters(parameters: LatticeParameters) -> Result<Mat3> {
    for (name, x) in [
        ("a", parameters.a),
        ("b", parameters.b),
        ("c", parameters.c),
    ] {
        if !x.is_finite() || x <= 0.0 {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("lattice_from_parameters: edge {name} must be a positive number, not {x}"),
            ));
        }
    }
    if !is_valid_cell(parameters)? {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!(
                "lattice_from_parameters: angles {}°, {}°, {}° give no cell",
                parameters.alpha, parameters.beta, parameters.gamma
            ),
        ));
    }
    let ca = cos_deg(parameters.alpha);
    let cb = cos_deg(parameters.beta);
    let cg = cos_deg(parameters.gamma);
    let sg = (1.0 - cg * cg).sqrt();
    let volume_ratio = volume_radicand(parameters.into()).sqrt();
    let cy = parameters.c * (ca - cb * cg) / sg;
    let cz = parameters.c * volume_ratio / sg;
    Ok([
        [
            clean_zero(parameters.a),
            clean_zero(parameters.b * cg),
            clean_zero(parameters.c * cb),
        ],
        [0.0, clean_zero(parameters.b * sg), clean_zero(cy)],
        [0.0, 0.0, clean_zero(cz)],
    ])
}

fn check_basis(basis: Mat3, who: &str) -> Result<Mat3> {
    check_finite_mat3(basis, who)?;
    if is_singular(basis) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("{who}: singular basis"),
        ));
    }
    Ok(basis)
}

const fn columns(basis: Mat3) -> [Vec3; 3] {
    [
        [basis[0][0], basis[1][0], basis[2][0]],
        [basis[0][1], basis[1][1], basis[2][1]],
        [basis[0][2], basis[1][2], basis[2][2]],
    ]
}

fn angle_of(u: Vec3, v: Vec3) -> f64 {
    clean_zero(norm(cross(u, v)).atan2(dot(u, v)).to_degrees())
}

fn check_nonzero_vec3(v: Vec3, name: &str) -> Result<Vec3> {
    check_finite_vec3(v, name)?;
    if v == [0.0, 0.0, 0.0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{name} must not be the zero vector"),
        ));
    }
    Ok(v)
}

/// Lattice parameters (`a, b, c, alpha, beta, gamma`) of a basis given as columns of `basis`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular.
pub fn lattice_parameters(basis: Mat3) -> Result<LatticeParameters> {
    check_basis(basis, "lattice_parameters")?;
    let [a, b, c] = columns(basis);
    Ok(LatticeParameters {
        a: norm(a),
        b: norm(b),
        c: norm(c),
        alpha: angle_of(b, c),
        beta: angle_of(a, c),
        gamma: angle_of(a, b),
    })
}

/// Metric tensor `G = A^T A` of a basis `A` (columns `a, b, c`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular.
pub fn metric_tensor(basis: Mat3) -> Result<Mat3> {
    check_basis(basis, "metric_tensor")?;
    Ok(multiply(transpose(basis), basis))
}

/// Reciprocal basis `B = A^{-T}` of a basis `A` (columns `a*, b*, c*` with `a_i · a*_j = δ_ij`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular.
pub fn reciprocal_basis(basis: Mat3) -> Result<Mat3> {
    check_basis(basis, "reciprocal_basis")?;
    Ok(transpose(inverse(basis)?))
}

/// Angle in degrees (`0°` to `180°`) between two lattice directions `[uvw]` in `basis`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is singular, or [`ErrorKind::InvalidInput`]
/// if either direction is non-finite or the zero vector.
pub fn angle_between_directions(basis: Mat3, direction1: Vec3, direction2: Vec3) -> Result<f64> {
    check_basis(basis, "angle_between_directions")?;
    let d1 = check_nonzero_vec3(direction1, "direction1")?;
    let d2 = check_nonzero_vec3(direction2, "direction2")?;
    Ok(angle_of(apply(basis, d1), apply(basis, d2)))
}

/// Angle in degrees (`0°` to `180°`) between the normals of two planes `(hkl)` in `basis`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is singular, or [`ErrorKind::InvalidInput`]
/// if either plane is non-finite or the zero vector.
pub fn angle_between_planes(basis: Mat3, plane1: Vec3, plane2: Vec3) -> Result<f64> {
    check_basis(basis, "angle_between_planes")?;
    let b = reciprocal_basis(basis)?;
    let p1 = check_nonzero_vec3(plane1, "plane1")?;
    let p2 = check_nonzero_vec3(plane2, "plane2")?;
    Ok(angle_of(apply(b, p1), apply(b, p2)))
}

/// Unit Cartesian normal of plane `(hkl)` in `basis` (normalized `h a* + k b* + l c*`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is singular, or [`ErrorKind::InvalidInput`]
/// if `hkl` is non-finite or the zero vector.
pub fn face_normal(basis: Mat3, hkl: Vec3) -> Result<Vec3> {
    check_basis(basis, "face_normal")?;
    let b = reciprocal_basis(basis)?;
    let v = apply(b, check_nonzero_vec3(hkl, "hkl")?);
    let n = norm(v);
    Ok([
        clean_zero(v[0] / n),
        clean_zero(v[1] / n),
        clean_zero(v[2] / n),
    ])
}

/// Trait implemented by operation records carrying an integer lattice matrix `W` for
/// [`residual_operations_of`].
pub trait HasLatticeMatrix {
    /// Returns the integer 3×3 matrix `W` in the lattice basis.
    fn lattice_matrix(&self) -> IntMat3;
}

impl HasLatticeMatrix for IntMat3 {
    fn lattice_matrix(&self) -> IntMat3 {
        *self
    }
}

/// Filters `operations` to those preserving the metric tensor `G = basis^T basis` within the
/// default tolerance [`crate::EPSILON`] (`W^T G W = G`, relative to `max |G_ij|`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular.
pub fn residual_operations_of<T: Clone + HasLatticeMatrix>(
    operations: &[T],
    basis: Mat3,
) -> Result<Vec<T>> {
    residual_operations_of_with(operations, basis, ToleranceOptions::default())
}

/// Filters `operations` to those preserving the metric tensor `G = basis^T basis` within
/// `options.tolerance` (default [`crate::EPSILON`]).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular, or
/// [`ErrorKind::InvalidTolerance`] if the tolerance is invalid for [`ToleranceKind::Metric`].
pub fn residual_operations_of_with<T: Clone + HasLatticeMatrix>(
    operations: &[T],
    basis: Mat3,
    options: ToleranceOptions,
) -> Result<Vec<T>> {
    check_basis(basis, "residual_operations_of")?;
    let g = metric_tensor(basis)?;
    let tolerance = options.resolve(ToleranceKind::Metric)?;
    let scale = g
        .iter()
        .flat_map(|row| row.iter())
        .fold(0.0_f64, |acc, x| acc.max(x.abs()));
    let bound = tolerance * scale;

    Ok(operations
        .iter()
        .filter(|op| {
            let w_int = op.lattice_matrix();
            #[allow(clippy::cast_precision_loss)]
            let w = [
                [w_int[0][0] as f64, w_int[0][1] as f64, w_int[0][2] as f64],
                [w_int[1][0] as f64, w_int[1][1] as f64, w_int[1][2] as f64],
                [w_int[2][0] as f64, w_int[2][1] as f64, w_int[2][2] as f64],
            ];
            let m = multiply(multiply(transpose(w), g), w);
            (0..3).all(|i| (0..3).all(|j| (m[i][j] - g[i][j]).abs() < bound))
        })
        .cloned()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lattice_parameters_round_trip_and_metric() {
        let params = LatticeParameters {
            a: 4.9,
            b: 4.9,
            c: 5.4,
            alpha: 90.0,
            beta: 90.0,
            gamma: 120.0,
        };
        let basis = lattice_from_parameters(params).unwrap();
        let back = lattice_parameters(basis).unwrap();
        assert!((back.a - params.a).abs() < 1e-12);
        assert!((back.b - params.b).abs() < 1e-12);
        assert!((back.c - params.c).abs() < 1e-12);
        assert!((back.gamma - 120.0).abs() < 1e-12);

        let rec = reciprocal_basis(basis).unwrap();
        let duality = multiply(transpose(basis), rec);
        for (i, row) in duality.iter().enumerate() {
            for (j, &val) in row.iter().enumerate() {
                let target = if i == j { 1.0 } else { 0.0 };
                assert!((val - target).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn residual_operations_respects_metric_tolerance() {
        // Minimal 4/mmm vs m-3m subset test: 3-fold permutation vs 4-fold rotation about z.
        let perm_xyz: IntMat3 = [[0, 0, 1], [1, 0, 0], [0, 1, 0]];
        let rot4_z: IntMat3 = [[0, -1, 0], [1, 0, 0], [0, 0, 1]];
        let basis = lattice_from_parameters(LatticeParameters {
            a: 3.0,
            b: 3.0,
            c: 3.0 / (1.0 - 1.1 * 1e-5_f64).sqrt(),
            alpha: 90.0,
            beta: 90.0,
            gamma: 90.0,
        })
        .unwrap();
        let kept = residual_operations_of(&[perm_xyz, rot4_z], basis).unwrap();
        assert_eq!(kept, vec![rot4_z]);
    }
}

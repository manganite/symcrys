//! Unit cell, metric tensor, reciprocal basis, and interplanar/interaxial angles.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{
    IntMat3, Mat3, Vec3, binary_f64, check_finite_mat3, check_finite_vec3, clean_zero,
    column_lengths, cross, dot, inverse, is_singular, norm, normalize, pow2, scale_of,
    scaled_columns, transpose, unit_columns,
};
use crate::metric_check::kept_indices;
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
    if !column_lengths(basis).iter().all(|l| l.is_finite()) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("{who}: an edge of the basis is longer than the largest finite f64"),
        ));
    }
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

fn scaled_vec3(v: Vec3) -> Vec3 {
    let m = scale_of(v[0].abs().max(v[1].abs()).max(v[2].abs()));
    [v[0] / m, v[1] / m, v[2] / m]
}

fn angle_of(u: Vec3, v: Vec3) -> f64 {
    let p = scaled_vec3(u);
    let q = scaled_vec3(v);
    clean_zero(norm(cross(p, q)).atan2(dot(p, q)).to_degrees())
}

fn scaled_sum(u: Mat3, x: Vec3, lengths: Vec3, reciprocal: bool) -> Vec3 {
    let mut terms: Vec<(usize, f64, i32)> = Vec::with_capacity(3);
    for j in 0..3 {
        if x[j] == 0.0 {
            continue;
        }
        let (am, ae) = binary_f64(x[j]);
        let (bm, be) = binary_f64(lengths[j]);
        if reciprocal {
            terms.push((j, am / bm, ae - be));
        } else {
            terms.push((j, am * bm, ae + be));
        }
    }
    let top = terms.iter().map(|t| t.2).max().unwrap_or(0);
    let mut f = [0.0_f64; 3];
    for (j, m, e) in terms {
        f[j] = m * pow2((e - top).max(-1074));
    }
    [
        u[0][0] * f[0] + u[0][1] * f[1] + u[0][2] * f[2],
        u[1][0] * f[0] + u[1][1] * f[1] + u[1][2] * f[2],
        u[2][0] * f[0] + u[2][1] * f[1] + u[2][2] * f[2],
    ]
}

fn cartesian_direction_scaled(basis: Mat3, uvw: Vec3) -> Vec3 {
    scaled_sum(unit_columns(basis), uvw, column_lengths(basis), false)
}

fn plane_normal_scaled(basis: Mat3, hkl: Vec3) -> Vec3 {
    let u_inv_t = transpose(inverse(unit_columns(basis)).expect("basis checked non-singular"));
    scaled_sum(u_inv_t, hkl, column_lengths(basis), true)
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

/// A product below `f64::MIN_POSITIVE` (`2^-1022`) has lost at most `2^-1022`: harmless in a sum
/// of three terms whose magnitude is at least `2^-960`.
const UNDERFLOW_HARMLESS: f64 = 1.026_096_824_195_349_4e-289; // 2^-960

/// `G = A^T A` term by term, or `None` when a product/sum overflows, a subnormal product enters
/// an entry below `2^-960`, or a diagonal entry vanishes.
fn unscaled_metric(basis: Mat3) -> Option<Mat3> {
    let mut g = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut sum = 0.0_f64;
            let mut lost = false;
            for row in basis {
                let x = row[i];
                let y = row[j];
                let term = x * y;
                if !term.is_finite() {
                    return None;
                }
                if x != 0.0 && y != 0.0 && term.abs() < f64::MIN_POSITIVE {
                    lost = true;
                }
                sum += term;
            }
            if !sum.is_finite() || (lost && sum.abs() < UNDERFLOW_HARMLESS) {
                return None;
            }
            g[i][j] = clean_zero(sum);
        }
    }
    if g[0][0] > 0.0 && g[1][1] > 0.0 && g[2][2] > 0.0 {
        Some(g)
    } else {
        None
    }
}

/// Metric tensor `G = A^T A` of a basis `A` (columns `a, b, c`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular, or
/// [`ErrorKind::ArithmeticOverflow`] if entries overflow or diagonal squares underflow `f64`.
pub fn metric_tensor(basis: Mat3) -> Result<Mat3> {
    check_basis(basis, "metric_tensor")?;
    if let Some(plain) = unscaled_metric(basis) {
        return Ok(plain);
    }
    let (u, scales) = scaled_columns(basis);
    let cols = columns(u);
    let mut g = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let (big, small) = if scales[i] >= scales[j] {
                (scales[i], scales[j])
            } else {
                (scales[j], scales[i])
            };
            let val = clean_zero(dot(cols[i], cols[j]) * big * small);
            if !val.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    "metric_tensor: entry exceeds finite f64 range",
                ));
            }
            g[i][j] = val;
        }
    }
    if !(g[0][0] > 0.0 && g[1][1] > 0.0 && g[2][2] > 0.0) {
        return Err(SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            "metric_tensor: square of an edge length underflows below smallest positive f64",
        ));
    }
    Ok(g)
}

/// Reciprocal basis `B = A^{-T}` of a basis `A` (columns `a*, b*, c*` with `a_i · a*_j = δ_ij`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular, or
/// [`ErrorKind::ArithmeticOverflow`] if any entry exceeds finite `f64` range.
pub fn reciprocal_basis(basis: Mat3) -> Result<Mat3> {
    check_basis(basis, "reciprocal_basis")?;
    let rec = transpose(inverse(basis)?);
    for row in rec {
        for x in row {
            if !x.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    "reciprocal_basis: entry exceeds finite f64 range",
                ));
            }
        }
    }
    Ok(rec)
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
    Ok(angle_of(
        cartesian_direction_scaled(basis, d1),
        cartesian_direction_scaled(basis, d2),
    ))
}

/// Angle in degrees (`0°` to `180°`) between the normals of two planes `(hkl)` in `basis`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is singular, or [`ErrorKind::InvalidInput`]
/// if either plane is non-finite or the zero vector.
pub fn angle_between_planes(basis: Mat3, plane1: Vec3, plane2: Vec3) -> Result<f64> {
    check_basis(basis, "angle_between_planes")?;
    let p1 = check_nonzero_vec3(plane1, "plane1")?;
    let p2 = check_nonzero_vec3(plane2, "plane2")?;
    Ok(angle_of(
        plane_normal_scaled(basis, p1),
        plane_normal_scaled(basis, p2),
    ))
}

/// Unit Cartesian normal of plane `(hkl)` in `basis` (normalized `h a* + k b* + l c*`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is singular, or [`ErrorKind::InvalidInput`]
/// if `hkl` is non-finite or the zero vector.
pub fn face_normal(basis: Mat3, hkl: Vec3) -> Result<Vec3> {
    check_basis(basis, "face_normal")?;
    let v = plane_normal_scaled(basis, check_nonzero_vec3(hkl, "hkl")?);
    Ok(normalize(v))
}

/// Operations of a list that keep a cell's metric, together with their indices in the input list.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ResidualOperations<T> {
    /// Kept operations in the order of the input list.
    pub operations: Vec<T>,
    /// Ascending 0-based indices of the kept operations in the input list.
    pub indices: Vec<usize>,
}

/// Trait implemented by operation records carrying an integer lattice matrix `W` for
/// [`residual_operations_of`].
pub trait HasLatticeMatrix {
    /// Returns the integer 3×3 matrix `W` in the lattice basis.
    fn lattice_matrix(&self) -> IntMat3;

    /// Returns whether the operation carries time reversal (`false` for non-magnetic operations).
    fn time_reversal(&self) -> bool {
        false
    }
}

impl HasLatticeMatrix for IntMat3 {
    fn lattice_matrix(&self) -> IntMat3 {
        *self
    }
}

/// Filters `operations` to those preserving the cell metric within the default tolerance
/// [`crate::EPSILON`], checking basis-independently that `R = B W B^{-1}` satisfies `R^T R = I`,
/// every `W` has determinant `±1`, and the kept set is closed under products within `operations`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular, or
/// [`ErrorKind::InvalidInput`] if any operation matrix does not have determinant `±1` or the kept
/// operations are not closed under products within `operations`.
pub fn residual_operations_of<T: Clone + HasLatticeMatrix>(
    operations: &[T],
    basis: Mat3,
) -> Result<ResidualOperations<T>> {
    residual_operations_of_with(operations, basis, ToleranceOptions::default())
}

/// Filters `operations` to those preserving the cell metric within `options.tolerance` (default
/// [`crate::EPSILON`]), checking basis-independently that `R = B W B^{-1}` satisfies
/// `| (R^T R - I)_{ij} | < tolerance`, every `W` has determinant `±1`, and the kept set is closed
/// under products within `operations`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular,
/// [`ErrorKind::InvalidTolerance`] if the tolerance is invalid for [`ToleranceKind::Metric`], or
/// [`ErrorKind::InvalidInput`] if any operation matrix does not have determinant `±1` or the kept
/// operations are not closed under products within `operations`.
pub fn residual_operations_of_with<T: Clone + HasLatticeMatrix>(
    operations: &[T],
    basis: Mat3,
    options: ToleranceOptions,
) -> Result<ResidualOperations<T>> {
    check_basis(basis, "residual_operations_of")?;
    let tolerance = options.resolve(ToleranceKind::Metric)?;
    let raw: Vec<(IntMat3, bool)> = operations
        .iter()
        .map(|op| (op.lattice_matrix(), op.time_reversal()))
        .collect();
    let indices = kept_indices(&raw, &basis, tolerance, "residual_operations_of", true)?;
    let kept = indices.iter().map(|&i| operations[i].clone()).collect();
    Ok(ResidualOperations {
        operations: kept,
        indices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::multiply;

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
        assert_eq!(kept.operations, vec![rot4_z]);
        assert_eq!(kept.indices, vec![1]);
    }

    #[test]
    fn residual_operations_is_basis_independent_and_rejects_non_unimodular_w() {
        // SKEW3: a = (1,0,0), b = (1e6, 1e6, 0) at 45° to a, c = (0,0,1) (#311).
        let mmm = crate::operations(crate::PointGroupKey::PgMmm);
        let skew3: Mat3 = [[1.0, 1e6, 0.0], [0.0, 1e6, 0.0], [0.0, 0.0, 1.0]];
        let u: IntMat3 = [[2, 1, 0], [1, 1, 0], [0, 0, 1]];
        let u_inv: IntMat3 = [[1, -1, 0], [-1, 2, 0], [0, 0, 1]];
        let u_f: Mat3 = [[2.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

        let int_mul = |a: IntMat3, b: IntMat3| -> IntMat3 {
            let mut out = [[0_i64; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    out[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
                }
            }
            out
        };

        // Of mmm's 8 operations, only 1, 2_z, -1, m_z keep skew3 (indices 0, 1, 4, 5).
        let kept = residual_operations_of(&mmm, skew3).unwrap();
        assert_eq!(kept.operations.len(), 4);
        assert_eq!(kept.indices, vec![0, 1, 4, 5]);

        // Conjugated by unimodular U and scaled by 1e-3, 1, 1e3 must keep the exact same 4 indices.
        let conj_ops: Vec<IntMat3> = mmm
            .iter()
            .map(|op| int_mul(int_mul(u_inv, op.matrix), u))
            .collect();
        for scale in [1e-3, 1.0, 1e3] {
            let scaled_b = multiply(skew3, u_f).map(|r| r.map(|x| x * scale));
            let got = residual_operations_of(&conj_ops, scaled_b).unwrap();
            assert_eq!(got.indices, vec![0, 1, 4, 5], "scale {scale}");
        }

        // High-aspect hexagonal cell keeps all 24 operations of 6/mmm.
        let hex_ops = crate::operations(crate::PointGroupKey::Pg6OverMmm);
        let hex_basis = lattice_from_parameters(LatticeParameters {
            a: 1.0,
            b: 1.0,
            c: 1e8,
            alpha: 90.0,
            beta: 90.0,
            gamma: 120.0,
        })
        .unwrap();
        assert_eq!(
            residual_operations_of(&hex_ops, hex_basis)
                .unwrap()
                .operations
                .len(),
            24
        );

        // Shear with b 1000x longer than a: 2e < tolerance keeps, 2e > tolerance drops.
        let mirror_x: IntMat3 = [[-1, 0, 0], [0, 1, 0], [0, 0, 1]];
        for tol in [1e-5, 1e-9] {
            let b_below: Mat3 = [
                [1.0, 0.45 * tol * 1e3, 0.0],
                [0.0, 1e3, 0.0],
                [0.0, 0.0, 1.0],
            ];
            let b_above: Mat3 = [
                [1.0, 0.55 * tol * 1e3, 0.0],
                [0.0, 1e3, 0.0],
                [0.0, 0.0, 1.0],
            ];
            let opts = ToleranceOptions::new().with_tolerance(tol);
            assert_eq!(
                residual_operations_of_with(&[mirror_x], b_below, opts)
                    .unwrap()
                    .operations
                    .len(),
                1
            );
            assert_eq!(
                residual_operations_of_with(&[mirror_x], b_above, opts)
                    .unwrap()
                    .operations
                    .len(),
                0
            );
        }

        // Reject det W != ±1 (#312).
        for bad_w in [
            [[0, 0, 0], [0, 1, 0], [0, 0, 1]],
            [[2, 0, 0], [0, 1, 0], [0, 0, 1]],
        ] {
            let err = residual_operations_of(&[bad_w], skew3).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::InvalidInput);
        }
    }
}

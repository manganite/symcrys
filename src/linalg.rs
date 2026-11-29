//! 3×3 linear algebra on Cartesian vectors and matrices.
//!
//! Matrices are row-major (`m[i][j]` is row `i`, column `j`) and act on column vectors from the
//! left.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::tolerances::{EPSILON, JACOBI_SETTLED, SINGULAR_RATIO, SNAP_EPSILON};

/// A 3D floating-point vector (Cartesian vector or general 3-component coordinates).
pub type Vec3 = [f64; 3];

/// A 3×3 floating-point matrix, stored row-major.
pub type Mat3 = [[f64; 3]; 3];

/// An exact 3D integer vector (e.g. lattice direction `[uvw]` or Miller indices `(hkl)`).
pub type IntVec3 = [i64; 3];

/// An exact 3×3 integer matrix (e.g. an operation matrix `W` in the lattice basis), row-major.
pub type IntMat3 = [[i64; 3]; 3];

/// The 3×3 identity matrix.
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The 3×3 inversion matrix `-I`.
pub const INVERSION: Mat3 = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];

/// The 3×3 integer identity matrix.
pub const INT_IDENTITY: IntMat3 = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

/// Exact half-sqrt(3) used by hexagonal and trigonal frames.
const SQRT3_2: f64 = 0.866_025_403_784_438_6; // sqrt(3)/2 to full f64 precision

/// Exact matrix entry values used when snapping Cartesian operations.
const SNAP_VALUES: [f64; 9] = [
    0.0,
    1.0,
    -1.0,
    0.5,
    -0.5,
    std::f64::consts::FRAC_1_SQRT_2,
    -std::f64::consts::FRAC_1_SQRT_2,
    SQRT3_2,
    -SQRT3_2,
];

/// Normalizes `-0.0` to `+0.0`.
#[inline]
#[must_use]
pub(crate) const fn clean_zero(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x }
}

/// Checks that every component of `v` is finite.
pub(crate) fn check_finite_vec3(v: Vec3, what: &str) -> Result<Vec3> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(v)
    } else {
        Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{what} must contain three finite numbers, not {v:?}"),
        ))
    }
}

/// Checks that every entry of `m` is finite.
pub(crate) fn check_finite_mat3(m: Mat3, what: &str) -> Result<Mat3> {
    if m.iter().all(|row| row.iter().all(|x| x.is_finite())) {
        Ok(m)
    } else {
        Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("{what}: the matrix must contain 3×3 finite numbers"),
        ))
    }
}

/// Dot product of two 3-component vectors.
#[inline]
#[must_use]
pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Cross product `a × b`.
#[inline]
#[must_use]
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Exact `2^k` for any integer exponent `k` from `-1074` to `1023`.
#[must_use]
pub(crate) fn pow2(k: i32) -> f64 {
    if k > 1000 {
        2.0_f64.powi(1000) * 2.0_f64.powi(k - 1000)
    } else if k < -1000 {
        2.0_f64.powi(-1000) * 2.0_f64.powi(k + 1000)
    } else {
        2.0_f64.powi(k)
    }
}

/// Band of magnitudes within which a vector is not scaled: `2^-300` to `2^300` (~`10^-90` to `10^90`).
const UNSCALED_BELOW: f64 = 2.037_035_976_334_486e90; // 2^300
const UNSCALED_ABOVE: f64 = 4.909_093_465_297_727e-91; // 2^-300

/// Exact power-of-two scale of a vector whose largest entry in magnitude is `x`: `1.0` inside
/// `[2^-300, 2^300]` (where products of three numbers neither overflow nor underflow), and
/// otherwise a power of 2 within a factor of 2 of `|x|`. Returns `1.0` for `0.0` or non-finite.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn scale_of(x: f64) -> f64 {
    let m = x.abs();
    if m == 0.0 || !m.is_finite() || (UNSCALED_ABOVE..=UNSCALED_BELOW).contains(&m) {
        return 1.0;
    }
    pow2((m.log2().floor() as i32).clamp(-1074, 1023))
}

/// Euclidean norm `||v||_2`, scaled by a power of 2 near the largest component first (so
/// subnormals don't lose precision and large vectors return `f64::INFINITY` only if
/// `||v|| > f64::MAX`).
#[inline]
#[must_use]
pub fn norm(v: Vec3) -> f64 {
    let max_abs = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if max_abs == 0.0 {
        0.0
    } else if !max_abs.is_finite() {
        max_abs
    } else {
        let m = scale_of(max_abs);
        let w0 = v[0] / m;
        let w1 = v[1] / m;
        let w2 = v[2] / m;
        m * w0.hypot(w1).hypot(w2)
    }
}

/// Unit vector in the direction of `v`, scaled by a power of 2 near the largest component first
/// (`NaN` components for the zero vector).
#[inline]
#[must_use]
pub fn normalize(v: Vec3) -> Vec3 {
    let m = scale_of(v[0].abs().max(v[1].abs()).max(v[2].abs()));
    let w = [v[0] / m, v[1] / m, v[2] / m];
    let n = w[0].hypot(w[1]).hypot(w[2]);
    [
        clean_zero(w[0] / n),
        clean_zero(w[1] / n),
        clean_zero(w[2] / n),
    ]
}

/// Euclidean lengths of the 3 columns of `a`.
#[must_use]
pub(crate) fn column_lengths(a: Mat3) -> Vec3 {
    [
        norm([a[0][0], a[1][0], a[2][0]]),
        norm([a[0][1], a[1][1], a[2][1]]),
        norm([a[0][2], a[1][2], a[2][2]]),
    ]
}

/// Columns of `a` divided by their power-of-two scales (`A = Ã · D`), returning `(Ã, D)`.
#[must_use]
pub(crate) fn scaled_columns(a: Mat3) -> (Mat3, Vec3) {
    let scales: Vec3 =
        std::array::from_fn(|j| scale_of(a[0][j].abs().max(a[1][j].abs()).max(a[2][j].abs())));
    let cols: Mat3 = a.map(|row| std::array::from_fn(|j| row[j] / scales[j]));
    (cols, scales)
}

/// Columns of `a` scaled to unit Euclidean length (`NaN` for a zero column).
#[must_use]
pub(crate) fn unit_columns(a: Mat3) -> Mat3 {
    let u0 = normalize([a[0][0], a[1][0], a[2][0]]);
    let u1 = normalize([a[0][1], a[1][1], a[2][1]]);
    let u2 = normalize([a[0][2], a[1][2], a[2][2]]);
    [
        [u0[0], u1[0], u2[0]],
        [u0[1], u1[1], u2[1]],
        [u0[2], u1[2], u2[2]],
    ]
}

/// Matrix product `a · b`.
#[must_use]
pub fn multiply(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// Matrix applied to a column vector, `m · v`.
#[inline]
#[must_use]
pub fn apply(m: Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Transpose `a^T`.
#[inline]
#[must_use]
pub const fn transpose(a: Mat3) -> Mat3 {
    [
        [a[0][0], a[1][0], a[2][0]],
        [a[0][1], a[1][1], a[2][1]],
        [a[0][2], a[1][2], a[2][2]],
    ]
}

/// Determinant `det(a)`.
#[inline]
#[must_use]
pub fn det(a: Mat3) -> f64 {
    a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
}

/// Trace `tr(a)`.
#[inline]
#[must_use]
pub fn trace(a: Mat3) -> f64 {
    a[0][0] + a[1][1] + a[2][2]
}

/// Proper right-handed rotation by `angle_rad` radians about `axis` (Rodrigues' formula).
#[must_use]
pub fn rotation_about(axis: Vec3, angle_rad: f64) -> Mat3 {
    let [x, y, z] = normalize(axis);
    let (s, c) = angle_rad.sin_cos();
    let k = 1.0 - c;
    [
        [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
    ]
}

/// Proper rotation by `angle_deg` degrees about the `x` axis (snapped).
#[must_use]
pub fn rotation_x(angle_deg: f64) -> Mat3 {
    let (s, c) = angle_deg.to_radians().sin_cos();
    snap([[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]])
}

/// Proper rotation by `angle_deg` degrees about the `y` axis (snapped).
#[must_use]
pub fn rotation_y(angle_deg: f64) -> Mat3 {
    let (s, c) = angle_deg.to_radians().sin_cos();
    snap([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]])
}

/// Proper rotation by `angle_deg` degrees about the `z` axis (snapped).
#[must_use]
pub fn rotation_z(angle_deg: f64) -> Mat3 {
    let (s, c) = angle_deg.to_radians().sin_cos();
    snap([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])
}

/// Replaces each entry within [`SNAP_EPSILON`] of an exact crystallographic matrix entry by that
/// exact value (also turning `-0.0` into `0.0`).
#[must_use]
pub fn snap(a: Mat3) -> Mat3 {
    snap_with(a, SNAP_EPSILON)
}

/// Replaces each entry within `epsilon` of an exact crystallographic matrix entry by that exact
/// value (also turning `-0.0` into `0.0`).
#[must_use]
pub fn snap_with(a: Mat3, epsilon: f64) -> Mat3 {
    let mut out = a;
    for row in &mut out {
        for v in row {
            for s in SNAP_VALUES {
                if (*v - s).abs() < epsilon {
                    *v = s;
                    break;
                }
            }
        }
    }
    out
}

/// True if every entry of `a` and `b` is finite and agrees within [`EPSILON`].
#[must_use]
pub fn matrices_equal(a: Mat3, b: Mat3) -> bool {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .all(|(x, y)| (x - y).abs() <= EPSILON)
}

/// True if `a` is singular within rounding: `|det(a)|` at most `SINGULAR_RATIO` times the product
/// of its column lengths, decided on columns scaled by powers of 2 (`scaled_columns`), or if any
/// column is zero or any entry is non-finite.
#[must_use]
pub fn is_singular(a: Mat3) -> bool {
    if !a.iter().all(|row| row.iter().all(|x| x.is_finite())) {
        return true;
    }
    let (u, _) = scaled_columns(a);
    let bound = norm([u[0][0], u[1][0], u[2][0]])
        * norm([u[0][1], u[1][1], u[2][1]])
        * norm([u[0][2], u[1][2], u[2][2]]);
    // Negated on purpose: a NaN or zero bound (e.g. a zero column) must count as singular.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    {
        !(det(u).abs() > SINGULAR_RATIO * bound)
    }
}

/// Inverse of a regular 3×3 matrix (by the adjugate of the matrix with columns scaled by powers of
/// 2, `A = Ã · D`, so `A⁻¹ = D⁻¹ · Ã⁻¹`), independent of column scale.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `a` is singular, or
/// [`ErrorKind::ArithmeticOverflow`] if an inverse entry exceeds the finite `f64` range.
pub fn inverse(a: Mat3) -> Result<Mat3> {
    if is_singular(a) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            "inverse: singular matrix",
        ));
    }
    let (u, scales) = scaled_columns(a);
    let d = det(u);
    let cofactor = |i: usize, j: usize| -> f64 {
        let r0 = usize::from(i == 0);
        let r1 = if i == 2 { 1 } else { 2 };
        let c0 = usize::from(j == 0);
        let c1 = if j == 2 { 1 } else { 2 };
        let minor = u[r0][c0] * u[r1][c1] - u[r0][c1] * u[r1][c0];
        if (i + j) % 2 == 0 { minor } else { -minor }
    };
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            let value = (cofactor(j, i) / d) / scales[i];
            if !value.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    "inverse: entry exceeds finite f64 range",
                ));
            }
            *cell = clean_zero(value);
        }
    }
    Ok(out)
}

/// Conjugated matrix `s · a · s^T` (for an orthogonal matrix `s`).
#[must_use]
pub fn conjugate(a: Mat3, s: Mat3) -> Mat3 {
    multiply(multiply(s, a), transpose(s))
}

/// Operator norm `||m||_2`: largest singular value, computed via Jacobi rotations of `m^T m`.
#[must_use]
pub fn operator_norm(m: Mat3) -> f64 {
    let mut a = multiply(transpose(m), m);
    for _ in 0..50 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        let diag = a[0][0].abs() + a[1][1].abs() + a[2][2].abs();
        if off == 0.0 || off <= JACOBI_SETTLED * diag {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let sign = if theta == 0.0 { 1.0 } else { theta.signum() };
            let t = sign / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for row in &mut a {
                let akp = row[p];
                let akq = row[q];
                row[p] = c * akp - s * akq;
                row[q] = s * akp + c * akq;
            }
            for k in 0..3 {
                let apk = a[p][k];
                let aqk = a[q][k];
                a[p][k] = c * apk - s * aqk;
                a[q][k] = s * apk + c * aqk;
            }
        }
    }
    a[0][0].max(a[1][1]).max(a[2][2]).max(0.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqrt3_half_matches_runtime_sqrt() {
        assert!((SQRT3_2 - 3.0_f64.sqrt() / 2.0).abs() < 1e-16);
    }

    #[test]
    fn inverse_and_conjugate_behave_accurately() {
        let m = [[2.0, 1.0, 0.0], [0.0, 3.0, -1.0], [1.0, 0.0, 2.0]];
        let inv = inverse(m).expect("regular matrix");
        assert!(matrices_equal(multiply(m, inv), IDENTITY));

        let singular = [[1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        assert!(is_singular(singular));
        assert!(inverse(singular).is_err());
    }

    #[test]
    fn rotations_and_operator_norm_match_definitions() {
        let r = rotation_z(60.0);
        assert!((det(r) - 1.0).abs() < 1e-12);
        assert!((operator_norm(r) - 1.0).abs() < 1e-12);
        let scaled = [[3.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 2.0]];
        assert!((operator_norm(scaled) - 3.0).abs() < 1e-12);
    }
}

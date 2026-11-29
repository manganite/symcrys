//! Changes of coordinate systems `(P, p)` after ITA (6th ed., 2016) Chapter 1.5.

use crate::cell::HasLatticeMatrix;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{
    IntMat3, Mat3, Vec3, apply, check_finite_mat3, check_finite_vec3, clean_zero, multiply,
    transpose,
};
use crate::rational::{Rational, mat3_apply, mat3_det, mat3_inv, mat3_mul, simplest_fraction};
use crate::tolerances::{
    DENOMINATOR_BOUND_SLACK, DENOMINATOR_START_MARGIN, EXACT_DENOMINATOR, EXACT_FRACTION_EPSILON,
    ToleranceKind, ToleranceOptions,
};

/// Change of coordinate system `(P, p)`: `(a', b', c') = (a, b, c) · P`, `O' = O + p`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateTransformation {
    /// Linear part `P` whose columns are the new basis vectors in the old basis (`det P != 0`).
    pub linear_part: Mat3,
    /// Origin shift `p` in the old coordinate system; defaults to `[0.0, 0.0, 0.0]`.
    pub origin_shift: Option<Vec3>,
}

impl CoordinateTransformation {
    /// Creates a transformation with linear part `linear_part` and zero origin shift.
    #[must_use]
    pub const fn new(linear_part: Mat3) -> Self {
        Self {
            linear_part,
            origin_shift: None,
        }
    }

    /// Sets the origin shift `p`.
    #[must_use]
    pub const fn with_origin_shift(mut self, origin_shift: Vec3) -> Self {
        self.origin_shift = Some(origin_shift);
        self
    }
}

/// Inverse change of coordinate system `(Q, q) = (P, p)^{-1} = (P^{-1}, -P^{-1} p)`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InverseTransformation {
    /// `Q = P^{-1}`.
    pub linear_part: Mat3,
    /// `q = -P^{-1} p`.
    pub origin_shift: Vec3,
}

/// An affine operation `(W, w)` in the lattice basis (`x -> W x + w`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AffineOperation {
    /// Integer linear part `W` (`det W = ±1`).
    pub matrix: IntMat3,
    /// Translation part `w`; defaults to `[0.0, 0.0, 0.0]`.
    pub translation: Option<Vec3>,
}

impl AffineOperation {
    /// Creates a linear-only affine operation (`translation: None`).
    #[must_use]
    pub const fn new(matrix: IntMat3) -> Self {
        Self {
            matrix,
            translation: None,
        }
    }

    /// Sets the translation part `w`.
    #[must_use]
    pub const fn with_translation(mut self, translation: Vec3) -> Self {
        self.translation = Some(translation);
        self
    }
}

impl HasLatticeMatrix for AffineOperation {
    fn lattice_matrix(&self) -> IntMat3 {
        self.matrix
    }
}

/// Transformed operation `(W', w')` in the new coordinate system (`w'` not reduced modulo the lattice).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TransformedOperation {
    /// `W' = P^{-1} W P`, exact integer matrix.
    pub matrix: IntMat3,
    /// `w' = P^{-1}(w + (W - I)p)`, not reduced modulo 1.
    pub translation: Vec3,
}

impl HasLatticeMatrix for TransformedOperation {
    fn lattice_matrix(&self) -> IntMat3 {
        self.matrix
    }
}

/// Quantities to transform under [`change_of_coordinates`]; each field is optional.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateQuantities {
    /// Point coordinates `x`: `x' = P^{-1}(x - p)`.
    pub points: Option<Vec<Vec3>>,
    /// Vector/direction coefficients `[uvw]`: `[uvw]' = P^{-1}[uvw]`.
    pub directions: Option<Vec<Vec3>>,
    /// Miller indices `(hkl)` of planes: `(hkl)' = (hkl) P`.
    pub planes: Option<Vec<Vec3>>,
    /// Metric tensor `G`: `G' = P^T G P`.
    pub metric: Option<Mat3>,
    /// Affine operations `(W, w)`.
    pub operations: Option<Vec<AffineOperation>>,
}

impl CoordinateQuantities {
    /// Creates an empty [`CoordinateQuantities`] (only computes the inverse transformation).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            points: None,
            directions: None,
            planes: None,
            metric: None,
            operations: None,
        }
    }

    /// Sets `points`.
    #[must_use]
    pub fn with_points(mut self, points: Vec<Vec3>) -> Self {
        self.points = Some(points);
        self
    }

    /// Sets `directions`.
    #[must_use]
    pub fn with_directions(mut self, directions: Vec<Vec3>) -> Self {
        self.directions = Some(directions);
        self
    }

    /// Sets `planes`.
    #[must_use]
    pub fn with_planes(mut self, planes: Vec<Vec3>) -> Self {
        self.planes = Some(planes);
        self
    }

    /// Sets `metric`.
    #[must_use]
    pub const fn with_metric(mut self, metric: Mat3) -> Self {
        self.metric = Some(metric);
        self
    }

    /// Sets `operations`.
    #[must_use]
    pub fn with_operations(mut self, operations: Vec<AffineOperation>) -> Self {
        self.operations = Some(operations);
        self
    }
}

/// Result of [`change_of_coordinates`]: inverse transformation and each requested quantity.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateChange {
    /// Inverse transformation `(Q, q) = (P^{-1}, -P^{-1} p)`.
    pub inverse: InverseTransformation,
    /// Transformed points, if supplied.
    pub points: Option<Vec<Vec3>>,
    /// Transformed directions, if supplied.
    pub directions: Option<Vec<Vec3>>,
    /// Transformed plane Miller indices, if supplied.
    pub planes: Option<Vec<Vec3>>,
    /// Transformed metric tensor, if supplied.
    pub metric: Option<Mat3>,
    /// Transformed operations, if supplied.
    pub operations: Option<Vec<TransformedOperation>>,
}

pub(crate) fn largest_denominator(tolerance: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    let start = ((1.0 / tolerance.cbrt()) * (1.0 + DENOMINATOR_START_MARGIN)).floor() + 1.0;
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    let mut q = if start >= (i64::MAX as f64) {
        i64::MAX
    } else {
        start as i64
    };
    #[allow(clippy::cast_precision_loss)]
    while q > 1 && (q as f64) * (q as f64) * tolerance * (q as f64) > 1.0 + DENOMINATOR_BOUND_SLACK
    {
        q -= 1;
    }
    q
}

pub(crate) fn exact_fraction(x: f64) -> Option<Rational> {
    let f = simplest_fraction(x, EXACT_FRACTION_EPSILON, "number").ok()?;
    (f.den() <= EXACT_DENOMINATOR).then_some(f)
}

pub(crate) fn parse_rational_entry(
    x: f64,
    tolerance: f64,
    largest: i64,
    who: &str,
) -> Result<Rational> {
    if let Some(f) = exact_fraction(x) {
        return Ok(f);
    }
    let f = simplest_fraction(x, tolerance, "entry of P")?;
    if f.den() > largest {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: the linear part P is not rational within the tolerance {tolerance}: entry {x} requires denominator {} > {largest}",
                f.den()
            ),
        ));
    }
    Ok(f)
}

fn rational_mat_to_f64(m: [[Rational; 3]; 3]) -> Mat3 {
    [
        [m[0][0].to_f64(), m[0][1].to_f64(), m[0][2].to_f64()],
        [m[1][0].to_f64(), m[1][1].to_f64(), m[1][2].to_f64()],
        [m[2][0].to_f64(), m[2][1].to_f64(), m[2][2].to_f64()],
    ]
}

fn int_mat_det(w: IntMat3) -> i128 {
    let a = [
        [
            i128::from(w[0][0]),
            i128::from(w[0][1]),
            i128::from(w[0][2]),
        ],
        [
            i128::from(w[1][0]),
            i128::from(w[1][1]),
            i128::from(w[1][2]),
        ],
        [
            i128::from(w[2][0]),
            i128::from(w[2][1]),
            i128::from(w[2][2]),
        ],
    ];
    a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
}

/// Changes coordinate system by `(P, p)` using the default tolerance [`crate::EPSILON`].
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `P` is singular or non-finite,
/// [`ErrorKind::InvalidInput`] if `P` has non-rational entries within the tolerance or an
/// operation does not map the new lattice onto itself (`P^{-1} W P` non-integral) or has
/// `det W != ±1`, or [`ErrorKind::ArithmeticOverflow`] if exact rational arithmetic overflows.
pub fn change_of_coordinates(
    transformation: &CoordinateTransformation,
    quantities: &CoordinateQuantities,
) -> Result<CoordinateChange> {
    change_of_coordinates_with(transformation, quantities, ToleranceOptions::default())
}

fn parse_rational_linear_part(p0: Mat3, tolerance: f64, who: &str) -> Result<[[Rational; 3]; 3]> {
    let largest = largest_denominator(tolerance);
    let mut p_rat = [[Rational::ZERO; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let x = p0[i][j];
            let f = exact_fraction(x)
                .map_or_else(|| simplest_fraction(x, tolerance, "entry of P"), Ok)?;
            if f.den() > largest && exact_fraction(x).is_none() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "{who}: the linear part P is not rational within the tolerance {tolerance}: entry {x} requires denominator {} > {largest}",
                        f.den()
                    ),
                ));
            }
            p_rat[i][j] = f;
        }
    }
    if mat3_det(p_rat)?.is_zero() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("{who}: the linear part P is singular (det P = 0)"),
        ));
    }
    Ok(p_rat)
}

fn ensure_finite_vec3(v: Vec3, who: &str) -> Result<Vec3> {
    if v.iter().all(|x| x.is_finite()) {
        Ok([clean_zero(v[0]), clean_zero(v[1]), clean_zero(v[2])])
    } else {
        Err(SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: result exceeds finite f64 range"),
        ))
    }
}

fn ensure_finite_mat3(m: Mat3, who: &str) -> Result<Mat3> {
    if m.iter().all(|r| r.iter().all(|x| x.is_finite())) {
        Ok([
            [
                clean_zero(m[0][0]),
                clean_zero(m[0][1]),
                clean_zero(m[0][2]),
            ],
            [
                clean_zero(m[1][0]),
                clean_zero(m[1][1]),
                clean_zero(m[1][2]),
            ],
            [
                clean_zero(m[2][0]),
                clean_zero(m[2][1]),
                clean_zero(m[2][2]),
            ],
        ])
    } else {
        Err(SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: result exceeds finite f64 range"),
        ))
    }
}

fn transform_vec_list(
    list: Option<&Vec<Vec3>>,
    what: &str,
    mat: Mat3,
    shift: Vec3,
    who: &str,
) -> Result<Option<Vec<Vec3>>> {
    let Some(list) = list else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(list.len());
    for &item in list {
        let v = check_finite_vec3(item, what)?;
        let shifted = [v[0] - shift[0], v[1] - shift[1], v[2] - shift[2]];
        let res = apply(mat, shifted);
        out.push(ensure_finite_vec3(res, who)?);
    }
    Ok(Some(out))
}

struct TransformContext {
    p_rat: [[Rational; 3]; 3],
    q_rat: [[Rational; 3]; 3],
    qf_mat: Mat3,
    p_exact: [Option<Rational>; 3],
    p_vec_f: Vec3,
}

fn transform_single_operation(
    idx: usize,
    op: &AffineOperation,
    ctx: &TransformContext,
    who: &str,
) -> Result<TransformedOperation> {
    let d = int_mat_det(op.matrix);
    if d != 1 && d != -1 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: the matrix W of operation {idx} must have det W = ±1"),
        ));
    }
    let w_rat = [
        [
            Rational::from_int(op.matrix[0][0]),
            Rational::from_int(op.matrix[0][1]),
            Rational::from_int(op.matrix[0][2]),
        ],
        [
            Rational::from_int(op.matrix[1][0]),
            Rational::from_int(op.matrix[1][1]),
            Rational::from_int(op.matrix[1][2]),
        ],
        [
            Rational::from_int(op.matrix[2][0]),
            Rational::from_int(op.matrix[2][1]),
            Rational::from_int(op.matrix[2][2]),
        ],
    ];
    let w_prime_rat = mat3_mul(mat3_mul(ctx.q_rat, w_rat)?, ctx.p_rat)?;
    let mut w_prime = [[0_i64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            if !w_prime_rat[i][j].is_integer() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("{who}: operation {idx} has no integral matrix in the new basis"),
                ));
            }
            w_prime[i][j] = w_prime_rat[i][j].num();
        }
    }

    let t0 = match op.translation {
        None => [0.0, 0.0, 0.0],
        Some(t) => check_finite_vec3(t, "translation")?,
    };
    let w_exact = [
        exact_fraction(t0[0]),
        exact_fraction(t0[1]),
        exact_fraction(t0[2]),
    ];

    let mut w_minus_i_rat = w_rat;
    for (i, row) in w_minus_i_rat.iter_mut().enumerate() {
        row[i] = row[i].checked_sub(Rational::ONE)?;
    }

    let trans = if let (Some(p0), Some(p1), Some(p2), Some(w0), Some(w1), Some(w2)) = (
        ctx.p_exact[0],
        ctx.p_exact[1],
        ctx.p_exact[2],
        w_exact[0],
        w_exact[1],
        w_exact[2],
    ) {
        let wp = mat3_apply(w_minus_i_rat, [p0, p1, p2])?;
        let shifted = [
            w0.checked_add(wp[0])?,
            w1.checked_add(wp[1])?,
            w2.checked_add(wp[2])?,
        ];
        let res = mat3_apply(ctx.q_rat, shifted)?;
        [res[0].to_f64(), res[1].to_f64(), res[2].to_f64()]
    } else {
        let w_minus_i_f = rational_mat_to_f64(w_minus_i_rat);
        let wf = [
            w_exact[0].map_or(t0[0], Rational::to_f64),
            w_exact[1].map_or(t0[1], Rational::to_f64),
            w_exact[2].map_or(t0[2], Rational::to_f64),
        ];
        let wp = apply(w_minus_i_f, ctx.p_vec_f);
        let shifted = [wf[0] + wp[0], wf[1] + wp[1], wf[2] + wp[2]];
        let res = apply(ctx.qf_mat, shifted);
        [clean_zero(res[0]), clean_zero(res[1]), clean_zero(res[2])]
    };

    Ok(TransformedOperation {
        matrix: w_prime,
        translation: ensure_finite_vec3(trans, who)?,
    })
}

/// Changes coordinate system by `(P, p)` with `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if the tolerance is invalid for
/// [`ToleranceKind::Operations`], [`ErrorKind::InvalidGeometry`] if `P` is singular or non-finite,
/// [`ErrorKind::InvalidInput`] for non-rational `P`, invalid quantities, `det W != ±1`, or
/// non-integral `W'`, or [`ErrorKind::ArithmeticOverflow`] on exact arithmetic overflow.
pub fn change_of_coordinates_with(
    transformation: &CoordinateTransformation,
    quantities: &CoordinateQuantities,
    options: ToleranceOptions,
) -> Result<CoordinateChange> {
    let who = "change_of_coordinates";
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    let p0 = check_finite_mat3(transformation.linear_part, who)?;
    let p_rat = parse_rational_linear_part(p0, tolerance, who)?;

    let shift0 = match transformation.origin_shift {
        None => [0.0, 0.0, 0.0],
        Some(s) => check_finite_vec3(s, "origin_shift")?,
    };
    let p_exact = [
        exact_fraction(shift0[0]),
        exact_fraction(shift0[1]),
        exact_fraction(shift0[2]),
    ];
    let q_rat = mat3_inv(p_rat)?;
    let pf_mat = ensure_finite_mat3(rational_mat_to_f64(p_rat), who)?;
    let qf_mat = ensure_finite_mat3(rational_mat_to_f64(q_rat), who)?;

    let p_vec_f = [
        p_exact[0].map_or(shift0[0], Rational::to_f64),
        p_exact[1].map_or(shift0[1], Rational::to_f64),
        p_exact[2].map_or(shift0[2], Rational::to_f64),
    ];

    let q_shift = if let (Some(p0), Some(p1), Some(p2)) = (p_exact[0], p_exact[1], p_exact[2]) {
        let qp = mat3_apply(q_rat, [p0, p1, p2])?;
        ensure_finite_vec3(
            [
                qp[0].checked_neg()?.to_f64(),
                qp[1].checked_neg()?.to_f64(),
                qp[2].checked_neg()?.to_f64(),
            ],
            who,
        )?
    } else {
        let qp = apply(qf_mat, p_vec_f);
        ensure_finite_vec3([-qp[0], -qp[1], -qp[2]], who)?
    };

    let points = transform_vec_list(quantities.points.as_ref(), "point", qf_mat, p_vec_f, who)?;
    let directions = transform_vec_list(
        quantities.directions.as_ref(),
        "direction",
        qf_mat,
        [0.0, 0.0, 0.0],
        who,
    )?;
    let planes = transform_vec_list(
        quantities.planes.as_ref(),
        "plane",
        transpose(pf_mat),
        [0.0, 0.0, 0.0],
        who,
    )?;

    let metric = match quantities.metric {
        None => None,
        Some(g) => {
            let g = check_finite_mat3(g, "metric")?;
            Some(ensure_finite_mat3(
                multiply(multiply(transpose(pf_mat), g), pf_mat),
                who,
            )?)
        }
    };

    let ctx = TransformContext {
        p_rat,
        q_rat,
        qf_mat,
        p_exact,
        p_vec_f,
    };

    let operations = match &quantities.operations {
        None => None,
        Some(ops) => {
            let mut out = Vec::with_capacity(ops.len());
            for (idx, op) in ops.iter().enumerate() {
                out.push(transform_single_operation(idx, op, &ctx, who)?);
            }
            Some(out)
        }
    };

    Ok(CoordinateChange {
        inverse: InverseTransformation {
            linear_part: qf_mat,
            origin_shift: q_shift,
        },
        points,
        directions,
        planes,
        metric,
        operations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_irrational_rotation_and_non_integral_operation() {
        let rot30 = [
            [0.866_025_4, -0.5, 0.0],
            [0.5, 0.866_025_4, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let err = change_of_coordinates(
            &CoordinateTransformation::new(rot30),
            &CoordinateQuantities::new(),
        )
        .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidInput);

        // Doubling a alone breaks 4-fold symmetry in the xy plane.
        let trans =
            CoordinateTransformation::new([[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let rot4 = AffineOperation::new([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
        let err = change_of_coordinates(
            &trans,
            &CoordinateQuantities::new().with_operations(vec![rot4]),
        )
        .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidInput);
    }
}

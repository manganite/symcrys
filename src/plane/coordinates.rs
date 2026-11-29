//! Changes of 2D coordinate systems `(P, p)` after ITA (6th ed., 2016) Chapter 1.5.

use crate::coordinates::{exact_fraction, largest_denominator, parse_rational_entry};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::plane::affine::{IntMat2, Mat2, Vec2, det2_int};
use crate::plane::lattice::HasPlaneLatticeMatrix;
use crate::rational::Rational;
use crate::tolerances::{ToleranceKind, ToleranceOptions};

/// Change of 2D coordinate system `(P, p)`: `(a', b') = (a, b) · P`, `O' = O + p`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateTransformation {
    /// Linear part `P` whose columns are the new basis vectors in the old basis (`det P != 0`).
    pub linear_part: Mat2,
    /// Origin shift `p` in the old coordinate system; defaults to `[0.0, 0.0]`.
    pub origin_shift: Option<Vec2>,
}

impl CoordinateTransformation {
    /// Creates a transformation with linear part `linear_part` and zero origin shift.
    #[must_use]
    pub const fn new(linear_part: Mat2) -> Self {
        Self {
            linear_part,
            origin_shift: None,
        }
    }

    /// Sets the origin shift `p`.
    #[must_use]
    pub const fn with_origin_shift(mut self, origin_shift: Vec2) -> Self {
        self.origin_shift = Some(origin_shift);
        self
    }
}

/// Inverse change of 2D coordinate system `(Q, q) = (P^{-1}, -P^{-1} p)`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InverseTransformation {
    /// `Q = P^{-1}`.
    pub linear_part: Mat2,
    /// `q = -P^{-1} p`.
    pub origin_shift: Vec2,
}

/// An affine 2D operation `(W, w)` in the lattice basis (`x -> W x + w`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AffineOperation {
    /// Integer linear part `W` (`det W = ±1`).
    pub matrix: IntMat2,
    /// Translation part `w`; defaults to `[0.0, 0.0]`.
    pub translation: Option<Vec2>,
}

impl AffineOperation {
    /// Creates a linear-only affine operation (`translation: None`).
    #[must_use]
    pub const fn new(matrix: IntMat2) -> Self {
        Self {
            matrix,
            translation: None,
        }
    }

    /// Sets the translation part `w`.
    #[must_use]
    pub const fn with_translation(mut self, translation: Vec2) -> Self {
        self.translation = Some(translation);
        self
    }
}

impl HasPlaneLatticeMatrix for AffineOperation {
    fn lattice_matrix(&self) -> IntMat2 {
        self.matrix
    }
}

/// Transformed 2D operation `(W', w')` in the new coordinate system (`w'` not reduced mod 1).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TransformedOperation {
    /// `W' = P^{-1} W P`, exact integer matrix.
    pub matrix: IntMat2,
    /// `w' = P^{-1}(w + (W - I)p)`, not reduced modulo 1.
    pub translation: Vec2,
}

impl HasPlaneLatticeMatrix for TransformedOperation {
    fn lattice_matrix(&self) -> IntMat2 {
        self.matrix
    }
}

/// 2D quantities to transform under [`change_of_coordinates`]; each field is optional.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateQuantities {
    /// Point coordinates `x`: `x' = P^{-1}(x - p)`.
    pub points: Option<Vec<Vec2>>,
    /// Lattice direction coefficients `[uv]`: `[uv]' = P^{-1}[uv]`.
    pub directions: Option<Vec<Vec2>>,
    /// Miller indices `(hk)` of lines: `(hk)' = (hk) P`.
    pub planes: Option<Vec<Vec2>>,
    /// Metric tensor `G`: `G' = P^T G P`.
    pub metric: Option<Mat2>,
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
    pub fn with_points(mut self, points: Vec<Vec2>) -> Self {
        self.points = Some(points);
        self
    }

    /// Sets `directions`.
    #[must_use]
    pub fn with_directions(mut self, directions: Vec<Vec2>) -> Self {
        self.directions = Some(directions);
        self
    }

    /// Sets `planes`.
    #[must_use]
    pub fn with_planes(mut self, planes: Vec<Vec2>) -> Self {
        self.planes = Some(planes);
        self
    }

    /// Sets `metric`.
    #[must_use]
    pub const fn with_metric(mut self, metric: Mat2) -> Self {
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

/// Result of [`change_of_coordinates`] in the plane.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateChange {
    /// Inverse transformation `(Q, q) = (P^{-1}, -P^{-1} p)`.
    pub inverse: InverseTransformation,
    /// Transformed points, if supplied.
    pub points: Option<Vec<Vec2>>,
    /// Transformed directions, if supplied.
    pub directions: Option<Vec<Vec2>>,
    /// Transformed Miller indices `(hk)`, if supplied.
    pub planes: Option<Vec<Vec2>>,
    /// Transformed metric tensor, if supplied.
    pub metric: Option<Mat2>,
    /// Transformed operations, if supplied.
    pub operations: Option<Vec<TransformedOperation>>,
}

#[inline]
fn clean_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn check_finite_vec2(v: Vec2, what: &str) -> Result<Vec2> {
    if !v[0].is_finite() || !v[1].is_finite() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("change_of_coordinates: {what} must contain finite numbers, not {v:?}"),
        ));
    }
    Ok(v)
}

fn check_finite_mat2(m: Mat2, what: &str) -> Result<Mat2> {
    for row in m {
        for x in row {
            if !x.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("change_of_coordinates: {what} must contain finite numbers, not {m:?}"),
                ));
            }
        }
    }
    Ok(m)
}

fn ensure_finite_vec2(v: Vec2, who: &str) -> Result<Vec2> {
    if !v[0].is_finite() || !v[1].is_finite() {
        return Err(SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: the result cannot be represented as finite f64"),
        ));
    }
    Ok([clean_zero(v[0]), clean_zero(v[1])])
}

fn ensure_finite_mat2(m: Mat2, who: &str) -> Result<Mat2> {
    for row in m {
        for x in row {
            if !x.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    format!("{who}: the result cannot be represented as finite f64"),
                ));
            }
        }
    }
    Ok([
        [clean_zero(m[0][0]), clean_zero(m[0][1])],
        [clean_zero(m[1][0]), clean_zero(m[1][1])],
    ])
}

fn rat_mat2_det(m: [[Rational; 2]; 2]) -> Result<Rational> {
    m[0][0]
        .checked_mul(m[1][1])?
        .checked_sub(m[0][1].checked_mul(m[1][0])?)
}

fn rat_mat2_inv(m: [[Rational; 2]; 2]) -> Result<[[Rational; 2]; 2]> {
    let det = rat_mat2_det(m)?;
    if det.is_zero() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            "change_of_coordinates: the linear part P is singular",
        ));
    }
    Ok([
        [
            m[1][1].checked_div(det)?,
            m[0][1].checked_neg()?.checked_div(det)?,
        ],
        [
            m[1][0].checked_neg()?.checked_div(det)?,
            m[0][0].checked_div(det)?,
        ],
    ])
}

fn rat_mat2_mul(a: [[Rational; 2]; 2], b: [[Rational; 2]; 2]) -> Result<[[Rational; 2]; 2]> {
    let mut out = [[Rational::ZERO; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            out[i][j] = a[i][0]
                .checked_mul(b[0][j])?
                .checked_add(a[i][1].checked_mul(b[1][j])?)?;
        }
    }
    Ok(out)
}

fn rat_mat2_apply(m: [[Rational; 2]; 2], v: [Rational; 2]) -> Result<[Rational; 2]> {
    Ok([
        m[0][0]
            .checked_mul(v[0])?
            .checked_add(m[0][1].checked_mul(v[1])?)?,
        m[1][0]
            .checked_mul(v[0])?
            .checked_add(m[1][1].checked_mul(v[1])?)?,
    ])
}

fn rat_mat2_to_f64(m: [[Rational; 2]; 2]) -> Mat2 {
    [
        [m[0][0].to_f64(), m[0][1].to_f64()],
        [m[1][0].to_f64(), m[1][1].to_f64()],
    ]
}

const fn apply_f2(m: Mat2, v: Vec2) -> Vec2 {
    [
        m[0][0] * v[0] + m[0][1] * v[1],
        m[1][0] * v[0] + m[1][1] * v[1],
    ]
}

const fn mul_f2(a: Mat2, b: Mat2) -> Mat2 {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

const fn transpose_f2(m: Mat2) -> Mat2 {
    [[m[0][0], m[1][0]], [m[0][1], m[1][1]]]
}

/// Changes 2D coordinate system by `(P, p)` using default [`crate::EPSILON`].
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `P` is singular, [`ErrorKind::InvalidInput`] for
/// non-rational `P` or non-integral transformed operations, or [`ErrorKind::ArithmeticOverflow`]
/// if exact arithmetic overflows or a transformed output exceeds `f64` range.
pub fn change_of_coordinates(
    transformation: &CoordinateTransformation,
    quantities: &CoordinateQuantities,
) -> Result<CoordinateChange> {
    change_of_coordinates_with(transformation, quantities, ToleranceOptions::default())
}

struct TransformContext2 {
    p_rat: [[Rational; 2]; 2],
    q_rat: [[Rational; 2]; 2],
    qf_mat: Mat2,
    p_exact: [Option<Rational>; 2],
    p_vec_f: Vec2,
}

fn transform_operation_2d(
    idx: usize,
    op: &AffineOperation,
    ctx: &TransformContext2,
    who: &str,
) -> Result<TransformedOperation> {
    let d = det2_int(op.matrix)?;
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
        ],
        [
            Rational::from_int(op.matrix[1][0]),
            Rational::from_int(op.matrix[1][1]),
        ],
    ];
    let w_prime_rat = rat_mat2_mul(rat_mat2_mul(ctx.q_rat, w_rat)?, ctx.p_rat)?;
    let mut w_prime = [[0_i64; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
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
        None => [0.0, 0.0],
        Some(t) => check_finite_vec2(t, "translation")?,
    };
    let w_exact = [exact_fraction(t0[0]), exact_fraction(t0[1])];
    let mut w_minus_i_rat = w_rat;
    for (i, row) in w_minus_i_rat.iter_mut().enumerate() {
        row[i] = row[i].checked_sub(Rational::ONE)?;
    }
    let trans = if let (Some(p_0), Some(p_1), Some(w_0), Some(w_1)) =
        (ctx.p_exact[0], ctx.p_exact[1], w_exact[0], w_exact[1])
    {
        let wp = rat_mat2_apply(w_minus_i_rat, [p_0, p_1])?;
        let shifted = [w_0.checked_add(wp[0])?, w_1.checked_add(wp[1])?];
        let res = rat_mat2_apply(ctx.q_rat, shifted)?;
        ensure_finite_vec2([res[0].to_f64(), res[1].to_f64()], who)?
    } else {
        let w_minus_i_f = rat_mat2_to_f64(w_minus_i_rat);
        let wf = [
            w_exact[0].map_or(t0[0], Rational::to_f64),
            w_exact[1].map_or(t0[1], Rational::to_f64),
        ];
        let wp = apply_f2(w_minus_i_f, ctx.p_vec_f);
        let res = apply_f2(ctx.qf_mat, [wf[0] + wp[0], wf[1] + wp[1]]);
        ensure_finite_vec2(res, who)?
    };
    Ok(TransformedOperation {
        matrix: w_prime,
        translation: trans,
    })
}

fn compute_inverse_context(
    transformation: &CoordinateTransformation,
    tolerance: f64,
    who: &str,
) -> Result<(TransformContext2, Mat2, Vec2)> {
    let p0 = check_finite_mat2(transformation.linear_part, "linear_part")?;
    let largest = largest_denominator(tolerance);

    let p_rat = [
        [
            parse_rational_entry(p0[0][0], tolerance, largest, who)?,
            parse_rational_entry(p0[0][1], tolerance, largest, who)?,
        ],
        [
            parse_rational_entry(p0[1][0], tolerance, largest, who)?,
            parse_rational_entry(p0[1][1], tolerance, largest, who)?,
        ],
    ];
    if rat_mat2_det(p_rat)?.is_zero() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("{who}: the linear part P is singular (det P = 0)"),
        ));
    }

    let shift0 = match transformation.origin_shift {
        None => [0.0, 0.0],
        Some(s) => check_finite_vec2(s, "origin_shift")?,
    };
    let p_exact = [exact_fraction(shift0[0]), exact_fraction(shift0[1])];
    let q_rat = rat_mat2_inv(p_rat)?;
    let pf_mat = ensure_finite_mat2(rat_mat2_to_f64(p_rat), who)?;
    let qf_mat = ensure_finite_mat2(rat_mat2_to_f64(q_rat), who)?;

    let p_vec_f = [
        p_exact[0].map_or(shift0[0], Rational::to_f64),
        p_exact[1].map_or(shift0[1], Rational::to_f64),
    ];

    let q_shift = if let (Some(s0), Some(s1)) = (p_exact[0], p_exact[1]) {
        let qp = rat_mat2_apply(q_rat, [s0, s1])?;
        ensure_finite_vec2(
            [qp[0].checked_neg()?.to_f64(), qp[1].checked_neg()?.to_f64()],
            who,
        )?
    } else {
        let qp = apply_f2(qf_mat, p_vec_f);
        ensure_finite_vec2([-qp[0], -qp[1]], who)?
    };

    Ok((
        TransformContext2 {
            p_rat,
            q_rat,
            qf_mat,
            p_exact,
            p_vec_f,
        },
        pf_mat,
        q_shift,
    ))
}

/// Changes 2D coordinate system by `(P, p)` using `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] for invalid `options.tolerance`,
/// [`ErrorKind::InvalidGeometry`] for singular `P`, [`ErrorKind::InvalidInput`] for non-rational
/// `P` or non-integral transformed operations, or [`ErrorKind::ArithmeticOverflow`] on overflow.
pub fn change_of_coordinates_with(
    transformation: &CoordinateTransformation,
    quantities: &CoordinateQuantities,
    options: ToleranceOptions,
) -> Result<CoordinateChange> {
    let who = "change_of_coordinates";
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    let (ctx, pf_mat, q_shift) = compute_inverse_context(transformation, tolerance, who)?;

    let transform_vec_list = |list: Option<&Vec<Vec2>>,
                              what: &str,
                              mat: Mat2,
                              shift: Vec2|
     -> Result<Option<Vec<Vec2>>> {
        let Some(items) = list else {
            return Ok(None);
        };
        let mut out = Vec::with_capacity(items.len());
        for &item in items {
            let v = check_finite_vec2(item, what)?;
            let res = apply_f2(mat, [v[0] - shift[0], v[1] - shift[1]]);
            out.push(ensure_finite_vec2(res, who)?);
        }
        Ok(Some(out))
    };

    let points = transform_vec_list(quantities.points.as_ref(), "point", ctx.qf_mat, ctx.p_vec_f)?;
    let directions = transform_vec_list(
        quantities.directions.as_ref(),
        "direction",
        ctx.qf_mat,
        [0.0, 0.0],
    )?;
    let planes = transform_vec_list(
        quantities.planes.as_ref(),
        "plane",
        transpose_f2(pf_mat),
        [0.0, 0.0],
    )?;

    let metric = match quantities.metric {
        None => None,
        Some(g) => {
            let g = check_finite_mat2(g, "metric")?;
            Some(ensure_finite_mat2(
                mul_f2(mul_f2(transpose_f2(pf_mat), g), pf_mat),
                who,
            )?)
        }
    };

    let operations = match &quantities.operations {
        None => None,
        Some(ops) => Some(
            ops.iter()
                .enumerate()
                .map(|(idx, op)| transform_operation_2d(idx, op, &ctx, who))
                .collect::<Result<Vec<_>>>()?,
        ),
    };

    Ok(CoordinateChange {
        inverse: InverseTransformation {
            linear_part: ctx.qf_mat,
            origin_shift: q_shift,
        },
        points,
        directions,
        planes,
        metric,
        operations,
    })
}

//! 2D lattices, Bravais lattice classification, cell restrictions, metric, reciprocal basis, and
//! residual operations preserving a cell's metric.

use std::collections::BTreeSet;
use std::fmt;

use crate::cell::ResidualOperations;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::nullspace_vec3;
use crate::linalg::{IntVec3, scale_of};
use crate::metric_check::kept_indices;
use crate::plane::affine::{IntMat2, Mat2, PlaneOperation, Vec2};
use crate::plane::group_data::{
    PlaneSystem, plane_group_operations, plane_group_system, plane_point_group_operations,
    plane_point_group_setting_count, plane_point_group_system, symmorphic_plane_groups,
};
use crate::plane::keys::{PLANE_POINT_GROUP_KEYS, PlaneGroupKey, PlanePointGroupKey};
use crate::tolerances::{FLAT_CELL_RATIO, SINGULAR_RATIO, ToleranceKind, ToleranceOptions};

/// A 2D Bravais lattice symbol (ITA Table 2.1.1.1, p. 143).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum PlaneBravaisLattice {
    /// Oblique primitive (`mp`).
    Mp,
    /// Rectangular primitive (`op`).
    Op,
    /// Rectangular centred (`oc`).
    Oc,
    /// Square primitive (`tp`).
    Tp,
    /// Hexagonal primitive (`hp`).
    Hp,
}

impl PlaneBravaisLattice {
    /// Two-letter ITA Bravais symbol (`"mp"`, `"op"`, `"oc"`, `"tp"`, `"hp"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mp => "mp",
            Self::Op => "op",
            Self::Oc => "oc",
            Self::Tp => "tp",
            Self::Hp => "hp",
        }
    }
}

impl fmt::Display for PlaneBravaisLattice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A parameter name of a 2D plane cell: edge lengths `a`, `b` and inter-axial angle `gamma`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum PlaneCellParameter {
    /// Edge length `a`.
    A,
    /// Edge length `b`.
    B,
    /// Inter-axial angle `gamma` (in degrees).
    Gamma,
}

/// Fixed angles of a 2D crystal system in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlaneFixedAngles {
    /// Fixed angle `gamma` between `a` and `b` in degrees (`None` for oblique).
    pub gamma: Option<f64>,
}

/// Restrictions on the conventional cell parameters of a 2D crystal system (ITA Table 2.1.1.1).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CellRestrictions {
    /// Free parameters to be determined (e.g. `[A]` for square).
    pub parameters: Vec<PlaneCellParameter>,
    /// Pairs of parameters forced equal (e.g. `[[A, B]]` for square and hexagonal).
    pub equal: Vec<[PlaneCellParameter; 2]>,
    /// Angles fixed by symmetry in degrees.
    pub angles: PlaneFixedAngles,
    /// Angles conventionally taken non-acute (`>= 90°`).
    pub non_acute: Vec<PlaneCellParameter>,
}

/// Parameters of a 2D lattice cell (`a`, `b`, and angle `gamma` in degrees).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LatticeParameters {
    /// Edge length `a`.
    pub a: f64,
    /// Edge length `b`.
    pub b: f64,
    /// Angle `gamma` between `a` and `b` in degrees.
    pub gamma: f64,
}

impl LatticeParameters {
    /// Constructs [`LatticeParameters`].
    #[must_use]
    pub const fn new(a: f64, b: f64, gamma: f64) -> Self {
        Self { a, b, gamma }
    }
}

/// Trait implemented by operation types carrying an integer 2×2 matrix in the plane lattice basis.
pub trait HasPlaneLatticeMatrix {
    /// Returns the integer matrix `W` acting on 2D lattice coordinates.
    fn lattice_matrix(&self) -> IntMat2;
}

impl HasPlaneLatticeMatrix for PlaneOperation {
    fn lattice_matrix(&self) -> IntMat2 {
        self.matrix
    }
}

impl HasPlaneLatticeMatrix for IntMat2 {
    fn lattice_matrix(&self) -> IntMat2 {
        *self
    }
}

/// Returns the Laue class of a plane point group (point group with 2-fold centre added).
#[must_use]
pub(crate) fn plane_laue_class(key: PlanePointGroupKey) -> PlanePointGroupKey {
    let ops: Vec<IntMat2> = plane_point_group_operations(key, 1)
        .expect("default setting valid")
        .into_iter()
        .map(|op| op.matrix)
        .collect();
    let mut wanted = BTreeSet::new();
    for m in ops {
        wanted.insert(m);
        wanted.insert([[-m[0][0], -m[0][1]], [-m[1][0], -m[1][1]]]);
    }
    for k in PLANE_POINT_GROUP_KEYS {
        for s in 1..=plane_point_group_setting_count(k) {
            let have: BTreeSet<IntMat2> = plane_point_group_operations(k, s)
                .expect("setting valid")
                .into_iter()
                .map(|op| op.matrix)
                .collect();
            if have == wanted {
                return k;
            }
        }
    }
    unreachable!("every plane point group has a Laue class");
}

/// Returns the holohedry of a 2D crystal system (`2`, `2mm`, `4mm`, or `6mm`).
#[must_use]
pub(crate) fn plane_holohedry(system: PlaneSystem) -> PlanePointGroupKey {
    let order = |k: PlanePointGroupKey| {
        plane_point_group_operations(k, 1)
            .expect("default setting valid")
            .len()
    };
    PLANE_POINT_GROUP_KEYS
        .into_iter()
        .filter(|&k| plane_point_group_system(k) == system)
        .map(plane_laue_class)
        .max_by_key(|&k| order(k))
        .expect("every 2D crystal system has a holohedry")
}

/// Returns the Bravais lattice symbol of a plane group from its system and short symbol.
#[must_use]
pub(crate) fn plane_bravais_lattice(key: PlaneGroupKey) -> PlaneBravaisLattice {
    let system = plane_group_system(key);
    let centred = key.as_str().starts_with('c');
    match (system, centred) {
        (PlaneSystem::Oblique, _) => PlaneBravaisLattice::Mp,
        (PlaneSystem::Rectangular, false) => PlaneBravaisLattice::Op,
        (PlaneSystem::Rectangular, true) => PlaneBravaisLattice::Oc,
        (PlaneSystem::Square, _) => PlaneBravaisLattice::Tp,
        (PlaneSystem::Hexagonal, _) => PlaneBravaisLattice::Hp,
    }
}

/// Restrictions on the conventional cell parameters of a 2D crystal system (computed from the
/// metric-preserving subspace of its holohedry).
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn cell_restrictions(system: PlaneSystem) -> CellRestrictions {
    let hol = plane_holohedry(system);
    let sym_group = symmorphic_plane_groups(hol)[0];
    let mut rows: Vec<IntVec3> = Vec::new();
    for op in plane_group_operations(sym_group) {
        let w = op.matrix;
        for (i, j) in [(0_usize, 0_usize), (0, 1), (1, 1)] {
            let mut c = [0_i64; 3];
            for k in 0..2 {
                for l in 0..2 {
                    let f = w[k][i] * w[l][j];
                    let idx = match (k, l) {
                        (0, 0) => 0,
                        (1, 1) => 2,
                        _ => 1,
                    };
                    c[idx] += f;
                }
            }
            let rhs_idx = match (i, j) {
                (0, 0) => 0,
                (1, 1) => 2,
                _ => 1,
            };
            c[rhs_idx] -= 1;
            rows.push(c);
        }
    }

    let basis = nullspace_vec3(&rows);
    let equal_ab = basis.iter().all(|g| g[0] == g[2]);
    let fixed_cos = if basis.iter().all(|g| g[1] == 0) {
        Some(0.0_f64)
    } else if equal_ab && basis.len() == 1 {
        Some((basis[0][1] as f64) / (basis[0][0] as f64))
    } else {
        None
    };

    let gamma = fixed_cos.map(|c| c.acos().to_degrees().round());
    let mut parameters = vec![PlaneCellParameter::A];
    if !equal_ab {
        parameters.push(PlaneCellParameter::B);
    }
    if gamma.is_none() {
        parameters.push(PlaneCellParameter::Gamma);
    }

    CellRestrictions {
        parameters,
        equal: if equal_ab {
            vec![[PlaneCellParameter::A, PlaneCellParameter::B]]
        } else {
            Vec::new()
        },
        angles: PlaneFixedAngles { gamma },
        non_acute: if gamma.is_none() {
            vec![PlaneCellParameter::Gamma]
        } else {
            Vec::new()
        },
    }
}

#[must_use]
fn cos_deg(x: f64) -> f64 {
    let bits = x.to_bits();
    for (deg, val) in [
        (0.0_f64, 1.0),
        (60.0, 0.5),
        (90.0, 0.0),
        (120.0, -0.5),
        (180.0, -1.0),
    ] {
        if bits == deg.to_bits() {
            return val;
        }
    }
    x.to_radians().cos()
}

#[inline]
fn clean_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

/// Two 2D vectors divided by power-of-two scales near their largest entries (`v = s · x`).
fn scaled_pair(a: Vec2, b: Vec2) -> [(Vec2, f64); 2] {
    let sa = scale_of(a[0].abs().max(a[1].abs()));
    let sb = scale_of(b[0].abs().max(b[1].abs()));
    [([a[0] / sa, a[1] / sa], sa), ([b[0] / sb, b[1] / sb], sb)]
}

/// Validates and extracts columns `[a, b]` of a 2D Cartesian basis matrix `[[a_x, b_x], [a_y, b_y]]`.
pub(crate) fn plane_basis_columns(basis: Mat2, who: &str) -> Result<[Vec2; 2]> {
    for row in basis {
        for x in row {
            if !x.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidGeometry,
                    format!("{who}: the basis must be a 2×2 matrix of finite numbers"),
                ));
            }
        }
    }
    let a = [basis[0][0], basis[1][0]];
    let b = [basis[0][1], basis[1][1]];
    let [(u, _), (v, _)] = scaled_pair(a, b);
    let bound = u[0].hypot(u[1]) * v[0].hypot(v[1]);
    let lengths = a[0].hypot(a[1]).is_finite() && b[0].hypot(b[1]).is_finite();
    let det = u[0] * v[1] - v[0] * u[1];
    // Negated on purpose: a zero or NaN bound counts as singular.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(lengths && det.abs() > SINGULAR_RATIO * bound) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("{who}: singular basis {basis:?}"),
        ));
    }
    Ok([a, b])
}

/// Builds a right-handed 2×2 Cartesian basis (columns `a`, `b`: `a` along `+x`, `b` at angle
/// `gamma` towards `+y`) from 2D lattice parameters.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `a` or `b` is not finite/positive, `gamma` is
/// outside `(0°, 180°)` or produces a degenerate cell (`sin(gamma) <= 1e-6`).
pub fn lattice_from_parameters(parameters: LatticeParameters) -> Result<Mat2> {
    if !parameters.a.is_finite() || parameters.a <= 0.0 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!(
                "lattice_from_parameters: edge a must be a positive finite number, not {}",
                parameters.a
            ),
        ));
    }
    if !parameters.b.is_finite() || parameters.b <= 0.0 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!(
                "lattice_from_parameters: edge b must be a positive finite number, not {}",
                parameters.b
            ),
        ));
    }
    let g = parameters.gamma;
    if !g.is_finite() || g <= 0.0 || g >= 180.0 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("lattice_from_parameters: gamma must be between 0° and 180°, not {g}"),
        ));
    }
    let c = cos_deg(g);
    let s = (1.0 - c * c).sqrt();
    if s <= FLAT_CELL_RATIO || s.is_nan() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!(
                "lattice_from_parameters: gamma {g}° gives no cell (a and b parallel within rounding)"
            ),
        ));
    }
    let basis = [
        [clean_zero(parameters.a), clean_zero(parameters.b * c)],
        [0.0, clean_zero(parameters.b * s)],
    ];
    plane_basis_columns(basis, "lattice_from_parameters")?;
    Ok(basis)
}

#[inline]
#[must_use]
pub(crate) fn dot2(u: Vec2, v: Vec2) -> f64 {
    clean_zero(u[0] * v[0] + u[1] * v[1])
}

/// Extracts lattice parameters `(a, b, gamma)` from a 2×2 Cartesian basis (columns `a`, `b`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is non-finite or singular.
pub fn lattice_parameters(basis: Mat2) -> Result<LatticeParameters> {
    let [a, b] = plane_basis_columns(basis, "lattice_parameters")?;
    let [(u, _), (v, _)] = scaled_pair(a, b);
    let cross = u[0] * v[1] - u[1] * v[0];
    let gamma = clean_zero(cross.abs().atan2(dot2(u, v)).to_degrees());
    Ok(LatticeParameters {
        a: a[0].hypot(a[1]),
        b: b[0].hypot(b[1]),
        gamma,
    })
}

/// A product below `f64::MIN_POSITIVE` (`2^-1022`) has lost at most `2^-1022`: harmless in an
/// entry of at least `2^-960`.
const UNDERFLOW_HARMLESS: f64 = 1.026_096_824_195_349_4e-289; // 2^-960

fn unscaled_dot2(u: Vec2, v: Vec2) -> Option<f64> {
    let t0 = u[0] * v[0];
    let t1 = u[1] * v[1];
    if !t0.is_finite() || !t1.is_finite() {
        return None;
    }
    let lost = (u[0] != 0.0 && v[0] != 0.0 && t0.abs() < f64::MIN_POSITIVE)
        || (u[1] != 0.0 && v[1] != 0.0 && t1.abs() < f64::MIN_POSITIVE);
    let sum = t0 + t1;
    if !sum.is_finite() || (lost && sum.abs() < UNDERFLOW_HARMLESS) {
        return None;
    }
    Some(clean_zero(sum))
}

/// Computes the 2×2 metric tensor `G = A^T A` (`g_ij = a_i · a_j`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is singular/non-finite, or
/// [`ErrorKind::ArithmeticOverflow`] if entries overflow or underflow `f64` range.
pub fn metric_tensor(basis: Mat2) -> Result<Mat2> {
    let [a, b] = plane_basis_columns(basis, "metric_tensor")?;
    if let (Some(gaa), Some(gab), Some(gbb)) = (
        unscaled_dot2(a, a),
        unscaled_dot2(a, b),
        unscaled_dot2(b, b),
    ) && gaa > 0.0
        && gbb > 0.0
    {
        return Ok([[gaa, gab], [gab, gbb]]);
    }
    let [(u, su), (v, sv)] = scaled_pair(a, b);
    let times = |d: f64, s: f64, t: f64| clean_zero(if s >= t { d * s * t } else { d * t * s });
    let ab = times(dot2(u, v), su, sv);
    let g = [
        [times(dot2(u, u), su, su), ab],
        [ab, times(dot2(v, v), sv, sv)],
    ];
    for row in g {
        for x in row {
            if !x.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    "metric_tensor: result lies beyond the range of finite f64",
                ));
            }
        }
    }
    if !(g[0][0] > 0.0 && g[1][1] > 0.0) {
        return Err(SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            "metric_tensor: square of an edge length underflows below smallest positive f64",
        ));
    }
    Ok(g)
}

/// Computes the 2×2 reciprocal basis `B = A^{-T}` (columns `a*`, `b*`, `a_i · a*_j = delta_ij`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidGeometry`] if `basis` is singular/non-finite, or
/// [`ErrorKind::ArithmeticOverflow`] if any reciprocal-basis entry overflows `f64`.
pub fn reciprocal_basis(basis: Mat2) -> Result<Mat2> {
    let [a, b] = plane_basis_columns(basis, "reciprocal_basis")?;
    let [(u, la), (v, lb)] = scaled_pair(a, b);
    let det = u[0] * v[1] - u[1] * v[0];
    let rec = [
        [clean_zero(v[1] / det / la), clean_zero(-u[1] / det / lb)],
        [clean_zero(-v[0] / det / la), clean_zero(u[0] / det / lb)],
    ];
    for row in rec {
        for x in row {
            if !x.is_finite() {
                return Err(SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    "reciprocal_basis: result lies beyond the range of finite f64",
                ));
            }
        }
    }
    Ok(rec)
}

/// Filters `operations` to those keeping the metric of `basis` within default `EPSILON` (`1e-5`),
/// checking that every `W` has `det W = ±1` and that the kept set is closed under products within
/// `operations`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if any operation matrix has `det W != ±1` or the kept set
/// is not closed under products, or [`ErrorKind::InvalidGeometry`] if `basis` is singular/non-finite.
pub fn residual_operations_of<T: HasPlaneLatticeMatrix + Clone>(
    operations: &[T],
    basis: Mat2,
) -> Result<ResidualOperations<T>> {
    residual_operations_of_with(operations, basis, ToleranceOptions::new())
}

/// Filters `operations` to those keeping the metric of `basis` within `options.tolerance`,
/// checking that every `W` has `det W = ±1` and that the kept set is closed under products within
/// `operations`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] for invalid `options.tolerance`,
/// [`ErrorKind::InvalidGeometry`] for singular/non-finite `basis`, or
/// [`ErrorKind::InvalidInput`] for non-unimodular lattice matrices (`|det W| != 1`) or a kept set
/// that is not closed under products within `operations`.
pub fn residual_operations_of_with<T: HasPlaneLatticeMatrix + Clone>(
    operations: &[T],
    basis: Mat2,
    options: ToleranceOptions,
) -> Result<ResidualOperations<T>> {
    residual_operations_internal(operations, basis, options, "residual_operations_of", true)
}

pub(crate) fn residual_operations_internal<T: HasPlaneLatticeMatrix + Clone>(
    operations: &[T],
    basis: Mat2,
    options: ToleranceOptions,
    who: &str,
    closed: bool,
) -> Result<ResidualOperations<T>> {
    let tolerance = options.resolve(ToleranceKind::Metric)?;
    let _ = plane_basis_columns(basis, who)?;
    let raw: Vec<(IntMat2, bool)> = operations
        .iter()
        .map(|op| (op.lattice_matrix(), false))
        .collect();
    let indices = kept_indices(&raw, &basis, tolerance, who, closed)?;
    let kept = indices.iter().map(|&i| operations[i].clone()).collect();
    Ok(ResidualOperations {
        operations: kept,
        indices,
    })
}

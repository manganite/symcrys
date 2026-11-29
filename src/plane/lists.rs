//! Directions, edges, linear closures, and plane-group / plane-point-group identification from
//! arbitrary operation lists.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::{apply_int, checked_i64};
use crate::plane::affine::{
    ExactOperation2, IDENTITY_MAT2, IntMat2, IntVec2, PlaneOperation, Vec2, check_unimodular2,
    closure2, det2_int, exact_operation_from_plain, mat2_mul_int, rotation_order2, trace2_int,
};
use crate::plane::forms::plane_point_group_position_rows;
use crate::plane::group_data::{
    plane_group_operations, plane_point_group_operations, plane_point_group_setting_count,
};
use crate::plane::keys::{PlaneGroupKey, PlanePointGroupKey};
use crate::plane::wyckoff::{SiteSymmetry, mod1_f64};
use crate::rational::Rational;
use crate::tolerances::{ToleranceKind, ToleranceOptions};

const MAX_INDEX: i64 = i64::MAX / 4;
const MAX_PLANE_POINT_GROUP_ORDER: usize = 12;

/// Whether a 2D integer vector is a lattice direction `[uv]` or an edge `(hk)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum VectorKind {
    Uv,
    Hk,
}

impl VectorKind {
    const fn name(self) -> &'static str {
        match self {
            Self::Uv => "uv",
            Self::Hk => "hk",
        }
    }
}

/// Site input under a plane group or plane point group: point `{ point }`, lattice direction
/// `[uv]`, or edge `(hk)`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum SiteInput {
    /// Point `[x, y]` in the 2D lattice basis (for plane groups or operation lists).
    Point {
        /// Coordinates `[x, y]` in fractions of the cell.
        point: Vec2,
    },
    /// Lattice direction `[u, v]` (two integers, not both zero).
    Uv {
        /// Integer coefficients `[u, v]`.
        uv: IntVec2,
    },
    /// Edge Miller indices `(h, k)` (two integers, not both zero).
    Hk {
        /// Integer Miller indices `(h, k)` without hexagonal `i`.
        hk: IntVec2,
    },
}

/// Site symmetry of a lattice direction `[uv]` or an edge `(hk)` under a plane point group or
/// operation list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DirectionSiteSymmetry {
    /// Ascending indices into `operations` leaving the direction/edge fixed.
    pub operations: Vec<usize>,
    /// Number of equivalent directions/edges in the orbit.
    pub multiplicity: usize,
    /// `true` if only identity matrices leave it fixed (general position).
    pub general: bool,
}

/// Result returned by `site_symmetry` and `site_symmetry_of`: either point site symmetry or
/// direction/edge site symmetry.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum SiteSymmetryResult {
    /// Point site symmetry under a plane group.
    Point(SiteSymmetry),
    /// Direction or edge site symmetry under a plane point group.
    Direction(DirectionSiteSymmetry),
}

impl SiteSymmetryResult {
    /// Returns the point site symmetry if this is [`SiteSymmetryResult::Point`].
    #[must_use]
    pub const fn as_point(&self) -> Option<&SiteSymmetry> {
        match self {
            Self::Point(p) => Some(p),
            Self::Direction(_) => None,
        }
    }

    /// Returns the direction/edge site symmetry if this is [`SiteSymmetryResult::Direction`].
    #[must_use]
    pub const fn as_direction(&self) -> Option<&DirectionSiteSymmetry> {
        match self {
            Self::Direction(d) => Some(d),
            Self::Point(_) => None,
        }
    }

    /// Returns the fixing operation indices.
    #[must_use]
    pub fn operations(&self) -> &[usize] {
        match self {
            Self::Point(p) => &p.operations,
            Self::Direction(d) => &d.operations,
        }
    }

    /// Returns the multiplicity.
    #[must_use]
    pub const fn multiplicity(&self) -> usize {
        match self {
            Self::Point(p) => p.multiplicity,
            Self::Direction(d) => d.multiplicity,
        }
    }

    /// Returns `true` if the site is general.
    #[must_use]
    pub const fn general(&self) -> bool {
        match self {
            Self::Point(p) => p.general,
            Self::Direction(d) => d.general,
        }
    }
}

/// One point in a plane-group point orbit.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PointOrbitEntry {
    /// Point coordinates `[x, y]` in `[0, 1)` (lattice basis).
    pub point: Vec2,
    /// Ascending operation indices mapping the input point to this image.
    pub operations: Vec<usize>,
}

/// One lattice direction `[u, v]` in a direction orbit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DirectionOrbitEntry {
    /// Integer lattice direction `[u, v]`.
    pub uv: IntVec2,
    /// Ascending operation indices mapping the input direction to `uv`.
    pub operations: Vec<usize>,
}

/// One edge `(h, k)` in an edge orbit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EdgeOrbitEntry {
    /// Integer Miller indices `(h, k)`.
    pub hk: IntVec2,
    /// Ascending operation indices mapping the input edge to `hk`.
    pub operations: Vec<usize>,
}

/// One entry of an orbit returned by `orbit` or `orbit_of`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum OrbitEntry {
    /// Orbit entry of a point under a plane group.
    Point(PointOrbitEntry),
    /// Orbit entry of a lattice direction `[uv]` under a plane point group.
    Direction(DirectionOrbitEntry),
    /// Orbit entry of an edge `(hk)` under a plane point group.
    Edge(EdgeOrbitEntry),
}

impl OrbitEntry {
    /// Returns the point entry if this is [`OrbitEntry::Point`].
    #[must_use]
    pub const fn as_point(&self) -> Option<&PointOrbitEntry> {
        match self {
            Self::Point(p) => Some(p),
            _ => None,
        }
    }

    /// Returns the direction entry if this is [`OrbitEntry::Direction`].
    #[must_use]
    pub const fn as_direction(&self) -> Option<&DirectionOrbitEntry> {
        match self {
            Self::Direction(d) => Some(d),
            _ => None,
        }
    }

    /// Returns the edge entry if this is [`OrbitEntry::Edge`].
    #[must_use]
    pub const fn as_edge(&self) -> Option<&EdgeOrbitEntry> {
        match self {
            Self::Edge(e) => Some(e),
            _ => None,
        }
    }

    /// Ascending operation indices reaching this orbit entry.
    #[must_use]
    pub fn operations(&self) -> &[usize] {
        match self {
            Self::Point(p) => &p.operations,
            Self::Direction(d) => &d.operations,
            Self::Edge(e) => &e.operations,
        }
    }
}

/// A plane group found by symbol or identified from operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IdentifiedPlaneGroup {
    /// Key of the plane group.
    pub key: PlaneGroupKey,
    /// `Some(1)` for symbol lookup or when operations match `operations(key)` modulo lattice
    /// translations; `None` if shifted origin or reoriented conventional cell.
    pub setting: Option<usize>,
}

/// A plane point group found by symbol or identified from operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IdentifiedPointGroup {
    /// Key of the plane point group.
    pub key: PlanePointGroupKey,
    /// 1-based setting index if matching one of `symcrys::plane`'s settings; `None` otherwise.
    pub setting: Option<usize>,
}

pub(crate) fn check_vector(v: IntVec2, kind: VectorKind) -> Result<IntVec2> {
    let what = match kind {
        VectorKind::Uv => "A lattice direction [uv]",
        VectorKind::Hk => "An edge (hk)",
    };
    if v == [0, 0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{what} must not be [0, 0]"),
        ));
    }
    if v.iter().any(|&x| !(-MAX_INDEX..=MAX_INDEX).contains(&x)) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{what} has components exceeding {MAX_INDEX} in magnitude: {v:?}"),
        ));
    }
    Ok(v)
}

fn image_of(kind: VectorKind, w: IntMat2, v: IntVec2) -> Result<IntVec2> {
    let who = "image_of";
    match kind {
        VectorKind::Uv => apply_int(w, v, who),
        VectorKind::Hk => {
            let d = i128::from(check_unimodular2(w, who)?);
            let entry = |value: i64, sign: i128| {
                checked_i64(i128::from(value) * d * sign, who, "inverse transpose entry")
            };
            let inv_transpose = [
                [entry(w[1][1], 1)?, entry(w[1][0], -1)?],
                [entry(w[0][1], -1)?, entry(w[0][0], 1)?],
            ];
            apply_int(inv_transpose, v, who)
        }
    }
}

pub(crate) fn check_linear_group(matrices: &[IntMat2]) -> Result<()> {
    for (i, &a) in matrices.iter().enumerate() {
        for (j, &b) in matrices.iter().enumerate() {
            let p = mat2_mul_int(a, b)?;
            if !matrices.contains(&p) {
                let msg = if i == j {
                    format!(
                        "The linear parts are not a group: square of operation {i} ({p:?}) is missing"
                    )
                } else {
                    format!(
                        "The linear parts are not a group: product of operations {i} and {j} ({p:?}) is missing"
                    )
                };
                return Err(SymcrysError::new(ErrorKind::InvalidInput, msg));
            }
        }
    }
    Ok(())
}

pub(crate) fn vector_orbit(
    matrices: &[IntMat2],
    kind: VectorKind,
    v: IntVec2,
) -> Result<Vec<(IntVec2, Vec<usize>)>> {
    check_vector(v, kind)?;
    if matrices.is_empty() {
        return Ok(vec![(v, Vec::new())]);
    }
    let mut out: Vec<(IntVec2, Vec<usize>)> = Vec::new();
    for (i, &w) in matrices.iter().enumerate() {
        let im = image_of(kind, w, v)?;
        if let Some((_, ops)) = out.iter_mut().find(|(vec, _)| *vec == im) {
            ops.push(i);
        } else {
            out.push((im, vec![i]));
        }
    }
    Ok(out)
}

pub(crate) fn vector_site(
    matrices: &[IntMat2],
    kind: VectorKind,
    v: IntVec2,
) -> Result<DirectionSiteSymmetry> {
    let orb = vector_orbit(matrices, kind, v)?;
    let ops = orb
        .iter()
        .find(|(vec, _)| *vec == v)
        .map(|(_, ops)| ops.clone())
        .unwrap_or_default();
    let general = ops.iter().all(|&i| matrices[i] == IDENTITY_MAT2);
    Ok(DirectionSiteSymmetry {
        operations: ops,
        multiplicity: orb.len(),
        general,
    })
}

pub(crate) fn vector_position_row(
    key: PlanePointGroupKey,
    setting: usize,
    kind: VectorKind,
    v: IntVec2,
) -> Result<usize> {
    let matrices: Vec<IntMat2> = plane_point_group_operations(key, setting)?
        .into_iter()
        .map(|op| op.matrix)
        .collect();
    let site_indices = vector_site(&matrices, kind, v)?.operations;
    let site: Vec<IntMat2> = site_indices.into_iter().map(|i| matrices[i]).collect();
    let rows = plane_point_group_position_rows(key, setting);
    let inverse = |w: IntMat2| -> IntMat2 {
        *matrices
            .iter()
            .find(|&&m| mat2_mul_int(m, w).is_ok_and(|p| p == IDENTITY_MAT2))
            .expect("group inverse exists")
    };
    rows.iter()
        .position(|row| {
            let fixed: Vec<IntMat2> = row.site_operations.iter().map(|&i| matrices[i]).collect();
            if fixed.len() != site.len() {
                return false;
            }
            matrices.iter().any(|&g| {
                let g_inv = inverse(g);
                site.iter().all(|&s| {
                    let gs = mat2_mul_int(g, s).expect("group closed");
                    let conj = mat2_mul_int(gs, g_inv).expect("group closed");
                    fixed.contains(&conj)
                })
            })
        })
        .ok_or_else(|| {
            SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("No Wyckoff position of {key} for {} {v:?}", kind.name()),
            )
        })
}

pub(crate) fn linear_closure(matrices: &[IntMat2]) -> Result<Vec<IntMat2>> {
    for &m in matrices {
        check_unimodular2(m, "linear_closure")?;
    }
    let mut group = vec![IDENTITY_MAT2];
    let mut i = 0_usize;
    while i < group.len() {
        let cur = group[i];
        for &g in matrices {
            let p = mat2_mul_int(g, cur)?;
            if !group.contains(&p) {
                if group.len() >= MAX_PLANE_POINT_GROUP_ORDER {
                    return Err(SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "The linear parts generate no finite group (more than {MAX_PLANE_POINT_GROUP_ORDER} matrices): no plane point group"
                        ),
                    ));
                }
                group.push(p);
            }
        }
        i += 1;
    }
    Ok(group)
}

fn same_matrix_set(a: &[IntMat2], b: &[IntMat2]) -> bool {
    a.len() == b.len() && a.iter().all(|m| b.contains(m))
}

pub(crate) fn identify_linear_group(group: &[IntMat2]) -> Result<IdentifiedPointGroup> {
    let has_reflection = group
        .iter()
        .any(|&m| det2_int(m).expect("unimodular") == -1);
    let key = match (group.len(), has_reflection) {
        (1, false) => PlanePointGroupKey::Pg1,
        (2, false) => PlanePointGroupKey::Pg2,
        (3, false) => PlanePointGroupKey::Pg3,
        (4, false) => PlanePointGroupKey::Pg4,
        (6, false) => PlanePointGroupKey::Pg6,
        (2, true) => PlanePointGroupKey::PgM,
        (4, true) => PlanePointGroupKey::Pg2Mm,
        (6, true) => PlanePointGroupKey::Pg3M,
        (8, true) => PlanePointGroupKey::Pg4Mm,
        (12, true) => PlanePointGroupKey::Pg6Mm,
        _ => {
            // Order 2/3/4/6/8/12 exhausted finite crystallographic 2D groups; non-crystallographic orders
            // (e.g. shear already caught in linear_closure by order > 12, or invalid subgroup) are rejected.
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("No plane point group of order {}", group.len()),
            ));
        }
    };
    // Verify crystallographic rotation trace/order in case a finite matrix group had order <= 12
    // outside crystallographic lattices (det = ±1 integer matrices always have trace in [-2..2]).
    for &m in group {
        if det2_int(m)? == 1 && rotation_order2(trace2_int(m)?).is_none() {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("Non-crystallographic 2D integer rotation matrix {m:?}"),
            ));
        }
    }
    for s in 1..=plane_point_group_setting_count(key) {
        let mats: Vec<IntMat2> = plane_point_group_operations(key, s)?
            .into_iter()
            .map(|op| op.matrix)
            .collect();
        if same_matrix_set(group, &mats) {
            return Ok(IdentifiedPointGroup {
                key,
                setting: Some(s),
            });
        }
    }
    Ok(IdentifiedPointGroup { key, setting: None })
}

fn glide_of(op: ExactOperation2) -> [Rational; 2] {
    let half = Rational::new(1, 2).expect("1/2 valid");
    [0, 1].map(|i| {
        let ww = Rational::from_int(op.matrix[i][0])
            .checked_mul(op.translation[0])
            .expect("mul fits")
            .checked_add(
                Rational::from_int(op.matrix[i][1])
                    .checked_mul(op.translation[1])
                    .expect("mul fits"),
            )
            .expect("add fits");
        ww.checked_add(op.translation[i])
            .expect("add fits")
            .checked_mul(half)
            .expect("mul fits")
    })
}

fn is_half_half(t: [Rational; 2]) -> bool {
    let half = Rational::new(1, 2).expect("1/2 valid");
    t.iter()
        .all(|&c| c.checked_sub(half).expect("sub fits").is_integer())
}

const MIRROR_NORMAL_A: IntMat2 = [[-1, 0], [0, 1]];
const MIRROR_NORMAL_B: IntMat2 = [[1, 0], [0, -1]];

fn resolve_plane_group_key(
    group: &[ExactOperation2],
    point: IdentifiedPointGroup,
    centred: bool,
) -> PlaneGroupKey {
    let reflection_along = |w: IntMat2| -> bool {
        group
            .iter()
            .any(|&op| op.matrix == w && glide_of(op).iter().all(|g| g.is_integer()))
    };

    match point.key {
        PlanePointGroupKey::PgM => {
            if centred {
                PlaneGroupKey::Cm
            } else if group.iter().any(|&op| {
                det2_int(op.matrix).expect("unimodular") == -1
                    && glide_of(op).iter().all(|g| g.is_integer())
            }) {
                PlaneGroupKey::Pm
            } else {
                PlaneGroupKey::Pg
            }
        }
        PlanePointGroupKey::Pg2Mm => {
            if centred {
                PlaneGroupKey::C2mm
            } else {
                match (
                    reflection_along(MIRROR_NORMAL_A),
                    reflection_along(MIRROR_NORMAL_B),
                ) {
                    (true, true) => PlaneGroupKey::P2mm,
                    (true, false) | (false, true) => PlaneGroupKey::P2mg,
                    (false, false) => PlaneGroupKey::P2gg,
                }
            }
        }
        PlanePointGroupKey::Pg4Mm => {
            if reflection_along(MIRROR_NORMAL_A) {
                PlaneGroupKey::P4mm
            } else {
                PlaneGroupKey::P4gm
            }
        }
        PlanePointGroupKey::Pg3M => {
            if point.setting == Some(1) {
                PlaneGroupKey::P3m1
            } else {
                PlaneGroupKey::P31m
            }
        }
        PlanePointGroupKey::Pg1 => PlaneGroupKey::P1,
        PlanePointGroupKey::Pg2 => PlaneGroupKey::P2,
        PlanePointGroupKey::Pg4 => PlaneGroupKey::P4,
        PlanePointGroupKey::Pg3 => PlaneGroupKey::P3,
        PlanePointGroupKey::Pg6 => PlaneGroupKey::P6,
        PlanePointGroupKey::Pg6Mm => PlaneGroupKey::P6mm,
    }
}

pub(crate) fn identify_plane_group(operations: &[ExactOperation2]) -> Result<IdentifiedPlaneGroup> {
    let group = closure2(operations, 192)?;
    let linear_mats: Vec<IntMat2> = group.iter().map(|op| op.matrix).collect();
    let linear = linear_closure(&linear_mats)?;
    let point = identify_linear_group(&linear)?;

    let pure: Vec<ExactOperation2> = group
        .iter()
        .copied()
        .filter(|op| {
            op.matrix == IDENTITY_MAT2
                && !(op.translation[0].is_integer() && op.translation[1].is_integer())
        })
        .collect();
    let rectangular = matches!(
        point.key,
        PlanePointGroupKey::PgM | PlanePointGroupKey::Pg2Mm
    );
    let centred = pure.len() == 1 && rectangular && is_half_half(pure[0].translation);
    if !pure.is_empty() && !centred {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "The operations hold a non-centring pure translation besides integer translations: give them in a conventional cell of their lattice",
        ));
    }

    let orientation_ok = point.setting.is_some()
        || (point.key == PlanePointGroupKey::PgM && linear.contains(&MIRROR_NORMAL_B))
        || matches!(point.key, PlanePointGroupKey::Pg1 | PlanePointGroupKey::Pg2);
    if !orientation_ok {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "The linear parts are those of plane point group {}, but not in a conventional cell",
                point.key
            ),
        ));
    }

    let key = resolve_plane_group_key(&group, point, centred);
    let own = plane_group_operations(key);
    let exact = own.len() == group.len()
        && own.iter().all(|&op| {
            group
                .iter()
                .any(|&g| crate::plane::affine::equal_mod_lattice2(g, op).unwrap_or(false))
        });

    Ok(IdentifiedPlaneGroup {
        key,
        setting: if exact { Some(1) } else { None },
    })
}

pub(crate) fn empty_site(point: Vec2) -> Result<SiteSymmetry> {
    crate::plane::wyckoff::check_plane_point(point)?;
    Ok(SiteSymmetry {
        operations: Vec::new(),
        point: [mod1_f64(point[0]), mod1_f64(point[1])],
        multiplicity: 1,
        general: true,
    })
}

pub(crate) fn reading_deviation_plain(
    given: &[crate::plane::affine::PlaneOperation],
    exact: &[ExactOperation2],
) -> f64 {
    let mut deviation = 0.0_f64;
    for (op, ex) in given.iter().zip(exact.iter()) {
        for i in 0..2 {
            #[allow(clippy::cast_precision_loss)]
            let row = ((op.matrix[i][0] - ex.matrix[i][0]).abs()
                + (op.matrix[i][1] - ex.matrix[i][1]).abs()) as f64;
            deviation = deviation.max(row + (op.translation[i] - ex.translation[i].to_f64()).abs());
        }
    }
    deviation
}

pub(crate) fn check_point_tolerance(who: &str, tolerance: f64, deviation: f64) -> Result<()> {
    if tolerance < deviation {
        return Err(SymcrysError::new(
            ErrorKind::InvalidTolerance,
            format!(
                "{who}: tolerance {tolerance} is below the deviation {deviation:.2} of operations from their exact values"
            ),
        ));
    }
    Ok(())
}

pub(super) fn exact_list(
    operations: &[PlaneOperation],
    who: &str,
    tolerance: f64,
) -> Result<Vec<ExactOperation2>> {
    let mut out = Vec::with_capacity(operations.len());
    for op in operations {
        let ex = exact_operation_from_plain(op, tolerance, who)?;
        check_unimodular2(ex.matrix, who)?;
        out.push(ex);
    }
    Ok(out)
}

/// Identifies the plane point group generated by the linear parts of `operations` using default
/// `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if matrices do not generate a finite 2D crystallographic
/// point group.
pub fn point_group_of(operations: &[PlaneOperation]) -> Result<Option<IdentifiedPointGroup>> {
    point_group_of_with(operations, ToleranceOptions::new())
}

/// Identifies the plane point group of `operations` using `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] or [`ErrorKind::InvalidInput`] for invalid arguments.
pub fn point_group_of_with(
    operations: &[PlaneOperation],
    options: ToleranceOptions,
) -> Result<Option<IdentifiedPointGroup>> {
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    let ops = exact_list(operations, "point_group_of", tolerance)?;
    let mats: Vec<IntMat2> = ops.into_iter().map(|op| op.matrix).collect();
    let group = linear_closure(&mats)?;
    Ok(Some(identify_linear_group(&group)?))
}

/// Identifies the plane group generated by `operations` in a conventional cell using default
/// `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `operations` do not form a plane group in a
/// conventional cell.
pub fn plane_group_of(operations: &[PlaneOperation]) -> Result<Option<IdentifiedPlaneGroup>> {
    plane_group_of_with(operations, ToleranceOptions::new())
}

/// Identifies the plane group generated by `operations` using `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] or [`ErrorKind::InvalidInput`] for invalid arguments.
pub fn plane_group_of_with(
    operations: &[PlaneOperation],
    options: ToleranceOptions,
) -> Result<Option<IdentifiedPlaneGroup>> {
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    let ops = exact_list(operations, "plane_group_of", tolerance)?;
    Ok(Some(identify_plane_group(&ops)?))
}

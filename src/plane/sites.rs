//! Site symmetries and orbits of points, lattice directions, and edges in the plane.

use super::affine::{IntMat2, PlaneOperation};
use super::group_data::plane_point_group_operations;
use super::keys::PlaneKey;
use super::lists::{
    DirectionOrbitEntry, EdgeOrbitEntry, OrbitEntry, PointOrbitEntry, SiteInput,
    SiteSymmetryResult, VectorKind, check_linear_group, check_point_tolerance, check_vector,
    empty_site, exact_list, reading_deviation_plain, vector_orbit, vector_site,
};
use super::resolve_setting_for_plane_key;
use super::wyckoff::{
    SiteSymmetry, list_group_data, orbit_in, plane_orbit, plane_site_of_position, site_symmetry_in,
};
#[cfg(doc)]
use super::wyckoff_position_with;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::point_groups::SettingSelector;
use crate::tolerances::{EPSILON, ToleranceKind, ToleranceOptions};

/// Combined setting and tolerance options for [`site_symmetry_with`], [`wyckoff_position_with`],
/// and [`orbit_with`].
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SiteOptions {
    /// Explicit setting by 1-based index or symbol.
    pub setting: Option<SettingSelector>,
    /// Distance tolerance (`points` for plane groups; validated for `directions` on point groups).
    pub tolerance: Option<f64>,
}

impl SiteOptions {
    /// Creates default site options (`setting: None`, `tolerance: None`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            setting: None,
            tolerance: None,
        }
    }

    /// Selects a setting by 1-based index or symbol.
    #[must_use]
    pub fn with_setting(mut self, setting: impl Into<SettingSelector>) -> Self {
        self.setting = Some(setting.into());
        self
    }

    /// Sets the distance tolerance.
    #[must_use]
    pub const fn with_tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = Some(tolerance);
        self
    }
}

/// Computes site symmetry of a point (plane group) or direction/edge (plane point group) using
/// setting 1 and default `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `input` does not match `key` (point vs. `uv`/`hk`) or
/// contains out-of-range values.
pub fn site_symmetry(key: impl Into<PlaneKey>, input: SiteInput) -> Result<SiteSymmetryResult> {
    site_symmetry_with(key, input, &SiteOptions::default())
}

/// Computes site symmetry under `key` with custom setting/tolerance `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`], [`ErrorKind::InvalidTolerance`], or
/// [`ErrorKind::InvalidInput`] if the setting, tolerance, or input is invalid.
pub fn site_symmetry_with(
    key: impl Into<PlaneKey>,
    input: SiteInput,
    options: &SiteOptions,
) -> Result<SiteSymmetryResult> {
    let key = key.into();
    let setting = resolve_setting_for_plane_key(key, options.setting.as_ref())?;
    let tol_opts = ToleranceOptions {
        tolerance: options.tolerance,
    };
    match (key, input) {
        (PlaneKey::PlaneGroup(g), SiteInput::Point { point }) => {
            tol_opts.resolve(ToleranceKind::Points)?;
            let s = plane_site_of_position(g, point, tol_opts)?;
            Ok(SiteSymmetryResult::Point(SiteSymmetry {
                general: s.operations.len() <= 1,
                operations: s.operations,
                point: s.point,
                multiplicity: s.multiplicity,
            }))
        }
        (PlaneKey::PointGroup(p), SiteInput::Uv { uv }) => {
            tol_opts.resolve(ToleranceKind::Directions)?;
            let mats: Vec<IntMat2> = plane_point_group_operations(p, setting)?
                .into_iter()
                .map(|op| op.matrix)
                .collect();
            Ok(SiteSymmetryResult::Direction(vector_site(
                &mats,
                VectorKind::Uv,
                uv,
            )?))
        }
        (PlaneKey::PointGroup(p), SiteInput::Hk { hk }) => {
            tol_opts.resolve(ToleranceKind::Directions)?;
            let mats: Vec<IntMat2> = plane_point_group_operations(p, setting)?
                .into_iter()
                .map(|op| op.matrix)
                .collect();
            Ok(SiteSymmetryResult::Direction(vector_site(
                &mats,
                VectorKind::Hk,
                hk,
            )?))
        }
        (PlaneKey::PlaneGroup(_), _) => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "site_symmetry of a plane group takes SiteInput::Point, not Uv/Hk",
        )),
        (PlaneKey::PointGroup(_), SiteInput::Point { .. }) => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "site_symmetry of a plane point group takes SiteInput::Uv or SiteInput::Hk, not Point",
        )),
    }
}

/// Computes the orbit of a point (plane group) or direction/edge (plane point group) using setting
/// 1 and default `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `input` mismatches `key` or contains invalid values.
pub fn orbit(key: impl Into<PlaneKey>, input: SiteInput) -> Result<Vec<OrbitEntry>> {
    orbit_with(key, input, &SiteOptions::default())
}

/// Computes the orbit under `key` with custom setting/tolerance `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`], [`ErrorKind::InvalidTolerance`], or
/// [`ErrorKind::InvalidInput`] for invalid inputs.
pub fn orbit_with(
    key: impl Into<PlaneKey>,
    input: SiteInput,
    options: &SiteOptions,
) -> Result<Vec<OrbitEntry>> {
    let key = key.into();
    let setting = resolve_setting_for_plane_key(key, options.setting.as_ref())?;
    let tol_opts = ToleranceOptions {
        tolerance: options.tolerance,
    };
    match (key, input) {
        (PlaneKey::PlaneGroup(g), SiteInput::Point { point }) => {
            tol_opts.resolve(ToleranceKind::Points)?;
            Ok(plane_orbit(g, point, tol_opts)?
                .into_iter()
                .map(|(pt, operations)| {
                    OrbitEntry::Point(PointOrbitEntry {
                        point: pt,
                        operations,
                    })
                })
                .collect())
        }
        (PlaneKey::PointGroup(p), SiteInput::Uv { uv }) => {
            tol_opts.resolve(ToleranceKind::Directions)?;
            let mats: Vec<IntMat2> = plane_point_group_operations(p, setting)?
                .into_iter()
                .map(|op| op.matrix)
                .collect();
            Ok(vector_orbit(&mats, VectorKind::Uv, uv)?
                .into_iter()
                .map(|(vec, operations)| {
                    OrbitEntry::Direction(DirectionOrbitEntry {
                        uv: vec,
                        operations,
                    })
                })
                .collect())
        }
        (PlaneKey::PointGroup(p), SiteInput::Hk { hk }) => {
            tol_opts.resolve(ToleranceKind::Directions)?;
            let mats: Vec<IntMat2> = plane_point_group_operations(p, setting)?
                .into_iter()
                .map(|op| op.matrix)
                .collect();
            Ok(vector_orbit(&mats, VectorKind::Hk, hk)?
                .into_iter()
                .map(|(vec, operations)| {
                    OrbitEntry::Edge(EdgeOrbitEntry {
                        hk: vec,
                        operations,
                    })
                })
                .collect())
        }
        (PlaneKey::PlaneGroup(_), _) => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "orbit of a plane group takes SiteInput::Point, not Uv/Hk",
        )),
        (PlaneKey::PointGroup(_), SiteInput::Point { .. }) => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "orbit of a plane point group takes SiteInput::Uv or SiteInput::Hk, not Point",
        )),
    }
}

/// Computes the site symmetry of a point, direction `[uv]`, or edge `(hk)` under an arbitrary
/// operation list using default `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `operations` do not form a group or `input` is invalid.
pub fn site_symmetry_of(
    operations: &[PlaneOperation],
    input: SiteInput,
) -> Result<SiteSymmetryResult> {
    site_symmetry_of_with(operations, input, ToleranceOptions::new())
}

/// Computes site symmetry under `operations` using `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] or [`ErrorKind::InvalidInput`] for invalid arguments.
pub fn site_symmetry_of_with(
    operations: &[PlaneOperation],
    input: SiteInput,
    options: ToleranceOptions,
) -> Result<SiteSymmetryResult> {
    let ops = exact_list(operations, "site_symmetry_of", EPSILON)?;
    match input {
        SiteInput::Point { point } => {
            let tol = options.resolve(ToleranceKind::Points)?;
            if ops.is_empty() {
                return Ok(SiteSymmetryResult::Point(empty_site(point)?));
            }
            check_point_tolerance(
                "site_symmetry_of",
                tol,
                reading_deviation_plain(operations, &ops),
            )?;
            let data = list_group_data(&ops)?;
            let s = site_symmetry_in(&data, point, tol)?;
            Ok(SiteSymmetryResult::Point(SiteSymmetry {
                general: s.operations.len() <= 1,
                operations: s.operations,
                point: s.point,
                multiplicity: s.multiplicity,
            }))
        }
        SiteInput::Uv { uv } => {
            options.resolve(ToleranceKind::Directions)?;
            check_vector(uv, VectorKind::Uv)?;
            let mats: Vec<IntMat2> = ops.into_iter().map(|op| op.matrix).collect();
            check_linear_group(&mats)?;
            Ok(SiteSymmetryResult::Direction(vector_site(
                &mats,
                VectorKind::Uv,
                uv,
            )?))
        }
        SiteInput::Hk { hk } => {
            options.resolve(ToleranceKind::Directions)?;
            check_vector(hk, VectorKind::Hk)?;
            let mats: Vec<IntMat2> = ops.into_iter().map(|op| op.matrix).collect();
            check_linear_group(&mats)?;
            Ok(SiteSymmetryResult::Direction(vector_site(
                &mats,
                VectorKind::Hk,
                hk,
            )?))
        }
    }
}

/// Computes the orbit of a point, direction `[uv]`, or edge `(hk)` under an arbitrary operation
/// list using default `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `operations` do not form a group or `input` is invalid.
pub fn orbit_of(operations: &[PlaneOperation], input: SiteInput) -> Result<Vec<OrbitEntry>> {
    orbit_of_with(operations, input, ToleranceOptions::new())
}

/// Computes the orbit under `operations` using `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] or [`ErrorKind::InvalidInput`] for invalid arguments.
pub fn orbit_of_with(
    operations: &[PlaneOperation],
    input: SiteInput,
    options: ToleranceOptions,
) -> Result<Vec<OrbitEntry>> {
    let ops = exact_list(operations, "orbit_of", EPSILON)?;
    match input {
        SiteInput::Point { point } => {
            let tol = options.resolve(ToleranceKind::Points)?;
            if ops.is_empty() {
                let s = empty_site(point)?;
                return Ok(vec![OrbitEntry::Point(PointOrbitEntry {
                    point: s.point,
                    operations: Vec::new(),
                })]);
            }
            check_point_tolerance("orbit_of", tol, reading_deviation_plain(operations, &ops))?;
            let data = list_group_data(&ops)?;
            let site = site_symmetry_in(&data, point, tol)?;
            Ok(orbit_in(&data, &site)
                .into_iter()
                .map(|(pt, ops_idx)| {
                    OrbitEntry::Point(PointOrbitEntry {
                        point: pt,
                        operations: ops_idx,
                    })
                })
                .collect())
        }
        SiteInput::Uv { uv } => {
            options.resolve(ToleranceKind::Directions)?;
            check_vector(uv, VectorKind::Uv)?;
            let mats: Vec<IntMat2> = ops.into_iter().map(|op| op.matrix).collect();
            check_linear_group(&mats)?;
            Ok(vector_orbit(&mats, VectorKind::Uv, uv)?
                .into_iter()
                .map(|(vec, ops_idx)| {
                    OrbitEntry::Direction(DirectionOrbitEntry {
                        uv: vec,
                        operations: ops_idx,
                    })
                })
                .collect())
        }
        SiteInput::Hk { hk } => {
            options.resolve(ToleranceKind::Directions)?;
            check_vector(hk, VectorKind::Hk)?;
            let mats: Vec<IntMat2> = ops.into_iter().map(|op| op.matrix).collect();
            check_linear_group(&mats)?;
            Ok(vector_orbit(&mats, VectorKind::Hk, hk)?
                .into_iter()
                .map(|(vec, ops_idx)| {
                    OrbitEntry::Edge(EdgeOrbitEntry {
                        hk: vec,
                        operations: ops_idx,
                    })
                })
                .collect())
        }
    }
}

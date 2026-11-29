//! Wyckoff positions of the 32 crystal classes and direction `site_symmetry` / `wyckoff_position`.

use crate::cell_transformation::LatticeAxes;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::indices::{MillerValues, miller_indices};
use crate::linalg::{
    INT_IDENTITY, IntMat3, IntVec3, Mat3, Vec3, apply, inverse, multiply, normalize, transpose,
};
use crate::operations::RawCartesianOperation;
use crate::point_groups::class_data::{class_setting_data, setting_basis};
use crate::point_groups::core::{RawGroupRecord, SettingOptions, operations_raw, setting_index_of};
use crate::point_groups::directions::{
    DirectionInput, DirectionSettingOptions, cartesian_direction,
};
use crate::point_groups::keys::{MagneticPointGroupKey, PointGroupKey};
use crate::point_groups::wyckoff_rows::computed_wyckoff_rows;
use crate::site_symmetry::{SiteSymmetry, site_symmetry_of_exact_group};
use crate::tolerances::{EPSILON, ROUNDING_EPSILON, ToleranceKind};

/// One Wyckoff position of a crystal class for directions / face normals.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WyckoffPosition {
    /// Wyckoff letter in ITA notation (`"a"`, `"b"`, ...).
    pub letter: String,
    /// Number of equivalent directions (faces of the form).
    pub multiplicity: usize,
    /// Oriented site-symmetry symbol in ITA notation (`"..m"`, `"4m.m"`, `"1"`).
    pub site_symmetry: String,
    /// Equivalent coordinate triplets in ITA order (`["x,x,z", "-x,-x,z", ...]`).
    pub coordinates: Vec<String>,
    /// Symbolic representative face in Miller (or Bravais–Miller `h,k,i,l`) notation.
    pub miller_indices: String,
    /// Ascending indices into `operations` (same setting) forming the site symmetry of the
    /// representative face.
    pub site_symmetry_operations: Vec<usize>,
}

const REPRESENTATIVE_VALUES: MillerValues = MillerValues {
    h: Some(3),
    k: Some(2),
    l: Some(1),
};

const RHOMBOHEDRAL_VALUES: MillerValues = MillerValues {
    h: Some(5),
    k: Some(2),
    l: Some(1),
};

pub(crate) const SMALL_H_VALUES: MillerValues = MillerValues {
    h: Some(1),
    k: Some(2),
    l: Some(3),
};

pub(crate) fn representative_values(key: PointGroupKey, setting: usize) -> Result<MillerValues> {
    if class_setting_data(key, setting)?.axes == Some(LatticeAxes::Rhombohedral) {
        Ok(RHOMBOHEDRAL_VALUES)
    } else {
        Ok(REPRESENTATIVE_VALUES)
    }
}

#[allow(clippy::cast_precision_loss)]
fn face_normal_in_basis(basis: Mat3, hkl: IntVec3) -> Result<Vec3> {
    let rec = transpose(inverse(basis)?);
    let v = apply(rec, [hkl[0] as f64, hkl[1] as f64, hkl[2] as f64]);
    Ok(normalize(v))
}

pub(crate) fn representative_face(
    key: PointGroupKey,
    setting: usize,
    miller: &str,
    condition: Option<&str>,
) -> Result<(IntVec3, Vec3)> {
    let vals = if condition == Some("|h|<|l|") {
        SMALL_H_VALUES
    } else {
        representative_values(key, setting)?
    };
    let hkl = miller_indices(miller, vals)?;
    let basis = setting_basis(key, setting)?;
    let cartesian = face_normal_in_basis(basis, hkl)?;
    Ok((hkl, cartesian))
}

pub(crate) fn wyckoff_positions_raw(
    key: PointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<WyckoffPosition>> {
    let mkey = MagneticPointGroupKey::White(key);
    let setting = setting_index_of(mkey, options)?;
    let ops = operations_raw(mkey, &SettingOptions::default().with_index(setting))?;
    let raw_ops: Vec<RawCartesianOperation> = ops
        .iter()
        .map(|o| RawCartesianOperation::spatial(o.cartesian))
        .collect();
    let rows = computed_wyckoff_rows(key, setting)?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let (_, face_cart) = representative_face(key, setting, &row.miller_indices, None)?;
        let stab = site_symmetry_of_exact_group(&raw_ops, face_cart, EPSILON)?;
        out.push(WyckoffPosition {
            letter: row.letter,
            multiplicity: row.multiplicity,
            site_symmetry: row.site_symmetry,
            coordinates: row.coordinates,
            miller_indices: row.miller_indices,
            site_symmetry_operations: stab.operations,
        });
    }
    Ok(out)
}

fn exact_site_symmetry(
    ops: &[RawGroupRecord],
    direction: DirectionInput,
    cartesian: Vec3,
) -> SiteSymmetry {
    let indices: Vec<usize> = match direction {
        DirectionInput::Uvw(uvw) => {
            let u = uvw.map(i128::from);
            let fixes = |w: IntMat3| {
                (0..3).all(|i| {
                    i128::from(w[i][0]) * u[0]
                        + i128::from(w[i][1]) * u[1]
                        + i128::from(w[i][2]) * u[2]
                        == u[i]
                })
            };
            ops.iter()
                .enumerate()
                .filter_map(|(i, op)| fixes(op.matrix).then_some(i))
                .collect()
        }
        DirectionInput::Hkl(hkl) => {
            let h = hkl.map(i128::from);
            // h · W^{-1} = h  <=>  h · W = h (W is invertible).
            let fixes = |w: IntMat3| {
                (0..3).all(|j| {
                    h[0] * i128::from(w[0][j])
                        + h[1] * i128::from(w[1][j])
                        + h[2] * i128::from(w[2][j])
                        == h[j]
                })
            };
            ops.iter()
                .enumerate()
                .filter_map(|(i, op)| fixes(op.matrix).then_some(i))
                .collect()
        }
        DirectionInput::Cartesian(_) => unreachable!("exact_site_symmetry is for integer inputs"),
    };
    let general = indices.iter().all(|&i| ops[i].matrix == INT_IDENTITY);
    SiteSymmetry {
        multiplicity: ops.len() / indices.len(),
        operations: indices,
        direction: normalize(cartesian),
        general,
    }
}

pub(crate) fn site_symmetry_raw(
    key: MagneticPointGroupKey,
    direction: DirectionInput,
    options: &DirectionSettingOptions,
) -> Result<SiteSymmetry> {
    let tol = options.tolerance.map_or(Ok(EPSILON), |t| {
        crate::tolerances::check_tolerance(Some(t), ToleranceKind::Directions)
    })?;
    let set_opts = options.setting_options();
    let v = cartesian_direction(key, direction, &set_opts)?;
    let ops = operations_raw(key, &set_opts)?;
    if !matches!(direction, DirectionInput::Cartesian(_)) {
        return Ok(exact_site_symmetry(ops, direction, v));
    }
    let raw_ops: Vec<RawCartesianOperation> = ops
        .iter()
        .map(|o| RawCartesianOperation::magnetic(o.cartesian, o.time_reversal))
        .collect();
    site_symmetry_of_exact_group(&raw_ops, v, tol)
}

pub(crate) fn wyckoff_position_raw(
    key: PointGroupKey,
    direction: DirectionInput,
    options: &DirectionSettingOptions,
) -> Result<WyckoffPosition> {
    let tol = options.tolerance.map_or(Ok(EPSILON), |t| {
        crate::tolerances::check_tolerance(Some(t), ToleranceKind::Directions)
    })?;
    let mkey = MagneticPointGroupKey::White(key);
    let set_opts = options.setting_options();
    let setting = setting_index_of(mkey, &set_opts)?;
    let ops = operations_raw(mkey, &SettingOptions::default().with_index(setting))?;
    let rows = wyckoff_positions_raw(key, &SettingOptions::default().with_index(setting))?;
    let v = cartesian_direction(
        mkey,
        direction,
        &SettingOptions::default().with_index(setting),
    )?;
    let site = if matches!(direction, DirectionInput::Cartesian(_)) {
        let raw_ops: Vec<RawCartesianOperation> = ops
            .iter()
            .map(|o| RawCartesianOperation::spatial(o.cartesian))
            .collect();
        site_symmetry_of_exact_group(&raw_ops, v, tol)?
    } else {
        exact_site_symmetry(ops, direction, v)
    };

    let find_index = |m: Mat3| -> Option<usize> {
        ops.iter().position(|op| {
            (0..3).all(|i| (0..3).all(|j| (op.cartesian[i][j] - m[i][j]).abs() < ROUNDING_EPSILON))
        })
    };

    for g in ops {
        let g_inv = transpose(g.cartesian);
        let mut conj: Vec<usize> = site
            .operations
            .iter()
            .filter_map(|&h| find_index(multiply(multiply(g.cartesian, ops[h].cartesian), g_inv)))
            .collect();
        conj.sort_unstable();
        if conj.len() != site.operations.len() {
            continue;
        }
        if let Some(row) = rows.iter().find(|r| {
            r.site_symmetry_operations.len() == site.operations.len()
                && r.site_symmetry_operations == conj
        }) {
            return Ok(row.clone());
        }
    }

    Err(SymcrysError::new(
        ErrorKind::InvalidInput,
        format!("Point group {key}, setting {setting}: no Wyckoff position matches {direction:?}"),
    ))
}

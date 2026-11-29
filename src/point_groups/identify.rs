//! Point-group identification and geometric operation description from arbitrary Cartesian lists.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::OnceLock;

use crate::closure::{closed_group, ideal_of_closure, same_within};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IDENTITY, Mat3, Vec3, det, dot, rotation_about, trace};
use crate::operations::{RawCartesianOperation, check_cartesian_operations};
use crate::point_groups::core::{
    OperationInvariant, SettingOptions, operation_invariants, operations_raw, settings_raw,
};
use crate::point_groups::keys::{MAGNETIC_POINT_GROUP_KEYS, MagneticPointGroupKey, PointGroupKey};
use crate::point_groups::rotations::{OperationKind, axial_vector, rotation_axis, rotation_order};
use crate::tolerances::{EPSILON, MAX_POINT_GROUP_ORDER, ToleranceKind, ToleranceOptions};

/// A point group identified from Cartesian operations by `point_group_of`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IdentifiedPointGroup<K = PointGroupKey> {
    /// Key of the matched point group.
    pub key: K,
    /// 1-based setting index if the input operations match one of its settings in the `symcrys`
    /// Cartesian frame; `None` if the group is in another orientation.
    pub setting: Option<usize>,
}

/// An axis in the Cartesian frame only, for operations not tied to a lattice basis.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CartesianAxis {
    /// Unit vector whose first non-zero component (in `x, y, z` order) is positive.
    pub cartesian: Vec3,
}

/// Geometric description of a Cartesian operation without time reversal (`describe_operations_of`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CartesianOperationDescription {
    /// Geometric operation kind (`Identity`, `Inversion`, `Rotation`, `Rotoinversion`, `Reflection`).
    pub kind: OperationKind,
    /// Order `n` of `n` or `-n` (`1` for identity/inversion, `2` for reflection).
    pub n: u8,
    /// Rotation/rotoinversion axis or mirror normal (`None` for identity/inversion).
    pub axis: Option<CartesianAxis>,
    /// Rotation sense `'+'` or `'-'` for `n >= 3`.
    pub sense: Option<char>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RawCartesianOperationDescription {
    pub kind: OperationKind,
    pub n: u8,
    pub axis: Option<CartesianAxis>,
    pub sense: Option<char>,
    pub time_reversal: bool,
}

fn trace_tolerance(tolerance: f64) -> f64 {
    3.0 * tolerance.max(EPSILON)
}

fn keys_by_signature() -> &'static HashMap<Vec<OperationInvariant>, MagneticPointGroupKey> {
    static BY_SIGNATURE: OnceLock<HashMap<Vec<OperationInvariant>, MagneticPointGroupKey>> =
        OnceLock::new();
    BY_SIGNATURE.get_or_init(|| {
        let mut out = HashMap::with_capacity(MAGNETIC_POINT_GROUP_KEYS.len());
        for &key in &MAGNETIC_POINT_GROUP_KEYS {
            let mut signature =
                operation_invariants(key).expect("valid magnetic point group invariants");
            signature.sort_unstable();
            let previous = out.insert(signature, key);
            assert!(
                previous.is_none(),
                "duplicate signature for {key} and {previous:?}"
            );
        }
        out
    })
}

#[allow(clippy::cast_possible_truncation)]
pub(crate) fn key_of_complete_group(
    group: &[RawCartesianOperation],
) -> Option<MagneticPointGroupKey> {
    let mut signature = Vec::with_capacity(group.len());
    for op in group {
        let t = trace(op.cartesian);
        let rounded = t.round();
        if (t - rounded).abs() > trace_tolerance(EPSILON) || !t.is_finite() {
            return None;
        }
        signature.push(OperationInvariant {
            det: det(op.cartesian).round() as i64,
            trace: rounded as i64,
            time_reversal: op.time_reversal,
        });
    }
    signature.sort_unstable();
    keys_by_signature().get(signature.as_slice()).copied()
}

pub(crate) fn point_group_of_raw(
    operations: &[RawCartesianOperation],
    options: ToleranceOptions,
) -> Result<Option<IdentifiedPointGroup<MagneticPointGroupKey>>> {
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    check_cartesian_operations(operations, tolerance)?;
    let closed = closed_group(operations, tolerance)?;
    if closed.len() > MAX_POINT_GROUP_ORDER {
        return Ok(None);
    }
    let group = ideal_of_closure(operations, &closed, tolerance)?.operations;
    let Some(key) = key_of_complete_group(&group) else {
        return Ok(None);
    };

    let setting = settings_raw(key)?.into_iter().find_map(|s| {
        let ops = operations_raw(key, &SettingOptions::default().with_index(s.index)).ok()?;
        let matches = ops.len() == group.len()
            && operations.iter().all(|&g| {
                ops.iter().any(|op| {
                    same_within(
                        g,
                        RawCartesianOperation::magnetic(op.cartesian, op.time_reversal),
                        tolerance,
                    )
                })
            });
        matches.then_some(s.index)
    });

    Ok(Some(IdentifiedPointGroup { key, setting }))
}

fn signed_axis(v: Vec3, tolerance: f64) -> Vec3 {
    let thresh = tolerance.max(EPSILON);
    let first = v.iter().copied().find(|x| x.abs() >= thresh).unwrap_or(0.0);
    if first < 0.0 {
        [
            if v[0] == 0.0 { 0.0 } else { -v[0] },
            if v[1] == 0.0 { 0.0 } else { -v[1] },
            if v[2] == 0.0 { 0.0 } else { -v[2] },
        ]
    } else {
        v
    }
}

fn check_ideal(r: Mat3, ideal: Mat3, i: usize, tolerance: f64) -> Result<()> {
    let mut deviation = 0.0_f64;
    for a in 0..3 {
        for b in 0..3 {
            deviation = deviation.max((r[a][b] - ideal[a][b]).abs());
        }
    }
    let bound = trace_tolerance(tolerance);
    if deviation < bound {
        Ok(())
    } else {
        Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!(
                "Operation {i} is not a crystallographic point operation within the tolerance {tolerance} (at least EPSILON): it differs from the operation it reads as by {deviation:.2} in an entry, more than three times the tolerance"
            ),
        ))
    }
}

#[allow(clippy::cast_possible_truncation)]
fn describe_op(
    op: RawCartesianOperation,
    i: usize,
    tolerance: f64,
) -> Result<RawCartesianOperationDescription> {
    let d = det(op.cartesian);
    let proper = d > 0.0;
    let r = if proper {
        op.cartesian
    } else {
        [
            [
                -op.cartesian[0][0],
                -op.cartesian[0][1],
                -op.cartesian[0][2],
            ],
            [
                -op.cartesian[1][0],
                -op.cartesian[1][1],
                -op.cartesian[1][2],
            ],
            [
                -op.cartesian[2][0],
                -op.cartesian[2][1],
                -op.cartesian[2][2],
            ],
        ]
    };
    let t = trace(r);
    let rounded = t.round();
    if (t - rounded).abs() > trace_tolerance(tolerance) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("Operation {i} is not a crystallographic point operation"),
        ));
    }
    let Some(n) = rotation_order((rounded as i64) - 1) else {
        return Err(SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!("Operation {i} is not a crystallographic point operation"),
        ));
    };

    if n == 1 {
        check_ideal(r, IDENTITY, i, tolerance)?;
        return Ok(RawCartesianOperationDescription {
            kind: if proper {
                OperationKind::Identity
            } else {
                OperationKind::Inversion
            },
            n: 1,
            axis: None,
            sense: None,
            time_reversal: op.time_reversal,
        });
    }

    let axis_vec = signed_axis(rotation_axis(r, n), tolerance);
    let axis = Some(CartesianAxis {
        cartesian: axis_vec,
    });
    let kind = if proper {
        OperationKind::Rotation
    } else if n == 2 {
        OperationKind::Reflection
    } else {
        OperationKind::Rotoinversion
    };
    let sense = if n == 2 || dot(axial_vector(r), axis_vec) > 0.0 {
        '+'
    } else {
        '-'
    };
    let angle = if sense == '+' { 2.0 } else { -2.0 } * (PI / f64::from(n));
    check_ideal(r, rotation_about(axis_vec, angle), i, tolerance)?;

    Ok(RawCartesianOperationDescription {
        kind,
        n,
        axis,
        sense: if n == 2 { None } else { Some(sense) },
        time_reversal: op.time_reversal,
    })
}

pub(crate) fn describe_operations_of_raw(
    operations: &[RawCartesianOperation],
    options: ToleranceOptions,
) -> Result<Vec<RawCartesianOperationDescription>> {
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    check_cartesian_operations(operations, tolerance)?;
    operations
        .iter()
        .enumerate()
        .map(|(i, &op)| describe_op(op, i, tolerance))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_magnetic_group_signatures_are_distinct_and_match_cartesian_operations() {
        assert_eq!(keys_by_signature().len(), MAGNETIC_POINT_GROUP_KEYS.len());
        for key in MAGNETIC_POINT_GROUP_KEYS {
            let mut ops: Vec<_> = operations_raw(key, &SettingOptions::default())
                .unwrap()
                .into_iter()
                .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
                .collect();
            ops.reverse();
            assert_eq!(key_of_complete_group(&ops), Some(key), "{key}");
        }
    }
}

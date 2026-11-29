//! Geometry of Cartesian point operations: rotation order, proper part, axis, and elements along a direction.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{Mat3, Vec3, det, dot, norm, normalize, trace};
use crate::tolerances::AXIS_EPSILON;

/// Kind of a point operation without time reversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum OperationKind {
    /// Identity (`1`).
    Identity,
    /// Inversion (`-1`).
    Inversion,
    /// Proper rotation (`n` >= 2).
    Rotation,
    /// Rotoinversion (`-n`, `n` = 3, 4, 6).
    Rotoinversion,
    /// Mirror reflection (`m = -2`).
    Reflection,
}

impl OperationKind {
    /// Lowercase name (`"identity"`, `"inversion"`, `"rotation"`, `"rotoinversion"`, `"reflection"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::Inversion => "inversion",
            Self::Rotation => "rotation",
            Self::Rotoinversion => "rotoinversion",
            Self::Reflection => "reflection",
        }
    }
}

/// True if two unit vectors are parallel or antiparallel within [`AXIS_EPSILON`].
#[inline]
#[must_use]
pub(crate) fn parallel(a: Vec3, b: Vec3) -> bool {
    (dot(a, b).abs() - 1.0).abs() < AXIS_EPSILON
}

/// Rotation order `n` (`1, 2, 3, 4, 6`) from `2 cos(360°/n)` (trace minus 1 of a proper lattice rotation).
#[must_use]
pub(crate) const fn rotation_order(twice_cosine: i64) -> Option<u8> {
    match twice_cosine {
        2 => Some(1),
        -2 => Some(2),
        -1 => Some(3),
        0 => Some(4),
        1 => Some(6),
        _ => None,
    }
}

/// Proper rotation part of `m` (`m` or `-m`, whichever has `det > 0`) and its order `n`.
pub(crate) fn rotation_part(m: Mat3) -> Result<(bool, Mat3, u8)> {
    let proper = det(m) > 0.0;
    let r = if proper {
        m
    } else {
        [
            [-m[0][0], -m[0][1], -m[0][2]],
            [-m[1][0], -m[1][1], -m[1][2]],
            [-m[2][0], -m[2][1], -m[2][2]],
        ]
    };
    #[allow(clippy::cast_possible_truncation)]
    let twice_cos = (trace(r).round() as i64) - 1;
    let n = rotation_order(twice_cos).ok_or_else(|| {
        SymcrysError::new(
            ErrorKind::InvalidGeometry,
            format!(
                "Not a crystallographic operation (trace of rotation part {})",
                trace(r)
            ),
        )
    })?;
    Ok((proper, r, n))
}

/// Axial vector `(r - r^T) / 2` (`sin(theta)` times unit rotation axis).
#[inline]
#[must_use]
pub(crate) fn axial_vector(r: Mat3) -> Vec3 {
    [
        (r[2][1] - r[1][2]) * 0.5,
        (r[0][2] - r[2][0]) * 0.5,
        (r[1][0] - r[0][1]) * 0.5,
    ]
}

/// Axis of a proper rotation of order `n >= 2` (sign arbitrary for `n = 2`).
#[must_use]
pub(crate) fn rotation_axis(r: Mat3, n: u8) -> Vec3 {
    if n == 2 {
        let mut best = [0.0; 3];
        let mut best_len = 0.0;
        for j in 0..3 {
            let col = [
                r[0][j] + if j == 0 { 1.0 } else { 0.0 },
                r[1][j] + if j == 1 { 1.0 } else { 0.0 },
                r[2][j] + if j == 2 { 1.0 } else { 0.0 },
            ];
            let l = norm(col);
            if l > best_len {
                best_len = l;
                best = col;
            }
        }
        normalize(best)
    } else {
        normalize(axial_vector(r))
    }
}

/// Geometric classification of a single Cartesian point operation (without time reversal).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Element {
    pub kind: OperationKind,
    pub n: u8,
    pub rotation: Mat3,
    pub axis: Option<Vec3>,
}

/// Classifies a Cartesian point operation `m`.
pub(crate) fn element_of(m: Mat3) -> Result<Element> {
    let (proper, r, n) = rotation_part(m)?;
    if n == 1 {
        return Ok(Element {
            kind: if proper {
                OperationKind::Identity
            } else {
                OperationKind::Inversion
            },
            n: 1,
            rotation: r,
            axis: None,
        });
    }
    let kind = if proper {
        OperationKind::Rotation
    } else if n == 2 {
        OperationKind::Reflection
    } else {
        OperationKind::Rotoinversion
    };
    Ok(Element {
        kind,
        n,
        rotation: r,
        axis: Some(rotation_axis(r, n)),
    })
}

/// Symmetry elements present along a single direction.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ElementsAlong {
    pub rotation: u8,
    pub rotoinversion: u8,
    pub mirror: bool,
}

/// Computes the highest rotation order, highest rotoinversion order, and mirror presence along `u`.
#[must_use]
pub(crate) fn elements_along(
    elements: &[(OperationKind, u8, Option<Vec3>)],
    u: Vec3,
) -> ElementsAlong {
    let mut rotation = 1_u8;
    let mut rotoinversion = 0_u8;
    let mut mirror = false;
    for &(kind, n, axis) in elements {
        let Some(ax) = axis else { continue };
        if !parallel(ax, u) {
            continue;
        }
        match kind {
            OperationKind::Rotation => rotation = rotation.max(n),
            OperationKind::Rotoinversion => rotoinversion = rotoinversion.max(n),
            OperationKind::Reflection => mirror = true,
            OperationKind::Identity | OperationKind::Inversion => {}
        }
    }
    ElementsAlong {
        rotation,
        rotoinversion,
        mirror,
    }
}

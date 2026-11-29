//! Orbits of Miller faces `(hkl)`, lattice directions `[uvw]`, and Cartesian unit vectors.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IntMat3, IntVec3, Vec3};
use crate::operations::RawCartesianOperation;
use crate::point_groups::core::{SettingOptions, operations_raw};
use crate::point_groups::keys::MagneticPointGroupKey;
use crate::site_symmetry::orbit_of_raw;
use crate::symmetry_directions::Uvw;
use crate::tolerances::ToleranceOptions;

/// Exact index input for [`crate::orbit`]: either a plane `(hkl)` or a lattice direction `[uvw]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OrbitInput {
    /// Plane `(hkl)` in Miller indices (three integers, not all zero).
    Hkl(IntVec3),
    /// Lattice direction `[uvw]` (three integers, not all zero).
    Uvw(Uvw),
}

/// One plane `(hkl)` in a face orbit together with the operations mapping the input face onto it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FaceOrbitEntry {
    /// Miller indices `(hkl)` in the setting's conventional basis (without Bravais–Miller `i`).
    pub hkl: IntVec3,
    /// Ascending indices into `operations` (same setting) mapping the input face onto `hkl`.
    pub operations: Vec<usize>,
}

/// One lattice direction `[uvw]` in a direction orbit together with the operations mapping the
/// input direction onto it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DirectionOrbitEntry {
    /// Lattice direction `[uvw]` in the setting's conventional basis.
    pub uvw: Uvw,
    /// Ascending indices into `operations` (same setting) mapping the input direction onto `uvw`.
    pub operations: Vec<usize>,
}

/// One entry of an exact lattice-basis orbit returned by [`crate::orbit`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum OrbitEntry {
    /// Face orbit entry `(hkl)`.
    Face(FaceOrbitEntry),
    /// Direction orbit entry `[uvw]`.
    Direction(DirectionOrbitEntry),
}

impl OrbitEntry {
    /// Returns the face entry if this is [`OrbitEntry::Face`].
    #[must_use]
    pub const fn as_face(&self) -> Option<&FaceOrbitEntry> {
        match self {
            Self::Face(f) => Some(f),
            Self::Direction(_) => None,
        }
    }

    /// Returns the direction entry if this is [`OrbitEntry::Direction`].
    #[must_use]
    pub const fn as_direction(&self) -> Option<&DirectionOrbitEntry> {
        match self {
            Self::Direction(d) => Some(d),
            Self::Face(_) => None,
        }
    }

    /// Returns the indices (`hkl` or `uvw`) of this orbit entry.
    #[must_use]
    pub const fn indices(&self) -> IntVec3 {
        match self {
            Self::Face(f) => f.hkl,
            Self::Direction(d) => d.uvw,
        }
    }

    /// Returns the ascending operation indices mapping the input to this orbit entry.
    #[must_use]
    pub fn operations(&self) -> &[usize] {
        match self {
            Self::Face(f) => &f.operations,
            Self::Direction(d) => &d.operations,
        }
    }
}

/// One Cartesian pole of an orbit computed by `orbit_of`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OrbitPole {
    /// Unit Cartesian direction mapped from the input direction (snapped to its site symmetry).
    pub direction: Vec3,
    /// Ascending indices into the input operations mapping the input direction to this pole.
    pub operations: Vec<usize>,
}

fn int_inv_transpose(w: IntMat3) -> IntMat3 {
    let m = w.map(|row| row.map(i128::from));
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    assert!(det == 1 || det == -1, "point-group matrix det must be ±1");
    let cofactor = |i: usize, j: usize| -> i64 {
        let r0 = usize::from(i == 0);
        let r1 = if i == 2 { 1 } else { 2 };
        let c0 = usize::from(j == 0);
        let c1 = if j == 2 { 1 } else { 2 };
        let minor = m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
        let signed = if (i + j) % 2 == 0 { minor } else { -minor };
        i64::try_from(signed * det).expect("inverse entry fits in i64")
    };
    // (W^{-1})^T has (i, j)-entry = (W^{-1})_{j, i} = cofactor(i, j) / det.
    [
        [cofactor(0, 0), cofactor(0, 1), cofactor(0, 2)],
        [cofactor(1, 0), cofactor(1, 1), cofactor(1, 2)],
        [cofactor(2, 0), cofactor(2, 1), cofactor(2, 2)],
    ]
}

fn int_apply(m: IntMat3, v: IntVec3) -> IntVec3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

pub(crate) fn orbit_raw(
    key: MagneticPointGroupKey,
    input: OrbitInput,
    options: &SettingOptions,
) -> Result<Vec<OrbitEntry>> {
    let (is_hkl, v) = match input {
        OrbitInput::Hkl(hkl) => {
            if hkl == [0, 0, 0] {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    "hkl must not be (0, 0, 0)",
                ));
            }
            (true, hkl)
        }
        OrbitInput::Uvw(uvw) => {
            if uvw == [0, 0, 0] {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    "uvw must not be [0, 0, 0]",
                ));
            }
            (false, uvw)
        }
    };

    let ops = operations_raw(key, options)?;
    let mut distinct: Vec<(IntVec3, Vec<usize>)> = Vec::new();
    for (idx, op) in ops.iter().enumerate() {
        let w = if is_hkl {
            int_inv_transpose(op.matrix)
        } else {
            op.matrix
        };
        let img = int_apply(w, v);
        if let Some((_, list)) = distinct.iter_mut().find(|(val, _)| *val == img) {
            list.push(idx);
        } else {
            distinct.push((img, vec![idx]));
        }
    }

    Ok(distinct
        .into_iter()
        .map(|(indices, operations)| {
            if is_hkl {
                OrbitEntry::Face(FaceOrbitEntry {
                    hkl: indices,
                    operations,
                })
            } else {
                OrbitEntry::Direction(DirectionOrbitEntry {
                    uvw: indices,
                    operations,
                })
            }
        })
        .collect())
}

pub(crate) fn orbit_of_poles_raw(
    operations: &[RawCartesianOperation],
    direction: Vec3,
    options: ToleranceOptions,
) -> Result<Vec<OrbitPole>> {
    Ok(orbit_of_raw(operations, direction, options)?
        .into_iter()
        .map(|(direction, operations)| OrbitPole {
            direction,
            operations,
        })
        .collect())
}

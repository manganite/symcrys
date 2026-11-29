//! Direction inputs (`hkl`, `uvw`, `cartesian`) and conventional lattice basis of a setting.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IntVec3, Mat3, Vec3, apply, check_finite_vec3, inverse, transpose};
use crate::point_groups::class_data::setting_basis;
use crate::point_groups::core::{SettingOptions, class_setting_of};
use crate::point_groups::keys::MagneticPointGroupKey;

/// A crystallographic direction input: face `(hkl)`, lattice direction `[uvw]`, or Cartesian vector.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DirectionInput {
    /// Face `(hkl)` in Miller indices (three integers, not all zero).
    Hkl(IntVec3),
    /// Lattice direction `[uvw]` (three integers, not all zero).
    Uvw(IntVec3),
    /// Cartesian vector in the `symcrys` frame (non-zero finite vector).
    Cartesian(Vec3),
}

pub(crate) fn lattice_basis_raw(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Mat3> {
    let (class_key, index) = class_setting_of(key, options)?;
    setting_basis(class_key, index)
}

#[allow(dead_code, clippy::cast_precision_loss)]
pub(crate) fn cartesian_direction(
    key: MagneticPointGroupKey,
    input: DirectionInput,
    options: &SettingOptions,
) -> Result<Vec3> {
    match input {
        DirectionInput::Cartesian(v) => {
            check_finite_vec3(v, "Direction")?;
            if v == [0.0, 0.0, 0.0] {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    "Direction must not be the zero vector",
                ));
            }
            Ok(v)
        }
        DirectionInput::Uvw(uvw) => {
            if uvw == [0, 0, 0] {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    "uvw must not be [0, 0, 0]",
                ));
            }
            let b = lattice_basis_raw(key, options)?;
            Ok(apply(b, [uvw[0] as f64, uvw[1] as f64, uvw[2] as f64]))
        }
        DirectionInput::Hkl(hkl) => {
            if hkl == [0, 0, 0] {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    "hkl must not be (0, 0, 0)",
                ));
            }
            let b = lattice_basis_raw(key, options)?;
            let b_inv_t = transpose(inverse(b)?);
            Ok(apply(
                b_inv_t,
                [hkl[0] as f64, hkl[1] as f64, hkl[2] as f64],
            ))
        }
    }
}

//! Direction inputs (`hkl`, `uvw`, `cartesian`) and conventional lattice basis of a setting.

use crate::cell_transformation::{LatticeAxes, UniqueAxis};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IntVec3, Mat3, Vec3, apply, check_finite_vec3, inverse, transpose};
use crate::point_groups::class_data::setting_basis;
use crate::point_groups::core::{SettingOptions, SettingSelector, class_setting_of};
use crate::point_groups::keys::MagneticPointGroupKey;

/// Options combining a point-group setting selection with a direction tolerance (`site_symmetry`,
/// `wyckoff_position`).
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DirectionSettingOptions {
    /// Explicit setting index or symbol; defaults to the ITC default setting.
    pub setting: Option<SettingSelector>,
    /// Trigonal/hexagonal axes filter.
    pub axes: Option<LatticeAxes>,
    /// Monoclinic unique-axis filter.
    pub unique_axis: Option<UniqueAxis>,
    /// Direction distance tolerance; defaults to [`crate::EPSILON`].
    pub tolerance: Option<f64>,
}

impl DirectionSettingOptions {
    /// Creates default options (ITC default setting and default tolerance).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            setting: None,
            axes: None,
            unique_axis: None,
            tolerance: None,
        }
    }

    /// Selects a setting by 1-based index or symbol.
    #[must_use]
    pub fn with_setting(mut self, setting: impl Into<SettingSelector>) -> Self {
        self.setting = Some(setting.into());
        self
    }

    /// Selects a setting by 1-based index.
    #[must_use]
    pub fn with_index(mut self, index: usize) -> Self {
        self.setting = Some(SettingSelector::Index(index));
        self
    }

    /// Selects a setting by symbol.
    #[must_use]
    pub fn with_symbol(mut self, symbol: impl Into<String>) -> Self {
        self.setting = Some(SettingSelector::Symbol(symbol.into()));
        self
    }

    /// Filters by trigonal/hexagonal `axes`.
    #[must_use]
    pub const fn with_axes(mut self, axes: LatticeAxes) -> Self {
        self.axes = Some(axes);
        self
    }

    /// Filters by monoclinic `unique_axis`.
    #[must_use]
    pub const fn with_unique_axis(mut self, unique_axis: UniqueAxis) -> Self {
        self.unique_axis = Some(unique_axis);
        self
    }

    /// Sets the direction tolerance.
    #[must_use]
    pub const fn with_tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = Some(tolerance);
        self
    }

    pub(crate) fn setting_options(&self) -> SettingOptions {
        SettingOptions {
            setting: self.setting.clone(),
            axes: self.axes,
            unique_axis: self.unique_axis,
        }
    }
}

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

#[allow(clippy::cast_precision_loss)]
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

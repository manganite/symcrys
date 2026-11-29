//! Geometric descriptions of point operations and symmetry elements along symmetry directions.

use crate::error::Result;
use crate::lattice::{CrystalFamily, crystal_family};
use crate::linalg::{IntVec3, Mat3, Vec3, apply, dot, normalize};
use crate::operations::RawCartesianOperation;
use crate::point_groups::SettingOptions;
use crate::point_groups::class_data::{setting_basis, setting_symmetry_directions};
use crate::point_groups::core::{
    SymbolForm, SymbolOptions, class_setting_of, operations_raw, point_group_raw, symbol_raw,
};
use crate::point_groups::keys::MagneticPointGroupKey;
use crate::point_groups::rotations::{axial_vector, element_of, elements_along, parallel};
use crate::symmetry_directions::Uvw;

pub use crate::point_groups::rotations::OperationKind;

/// A symmetry axis or direction given in both lattice (`[uvw]`) and unit Cartesian coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Axis {
    /// Integer coordinates `[uvw]` in the conventional basis.
    pub lattice: Uvw,
    /// Unit vector in the Cartesian frame of `symcrys`.
    pub cartesian: Vec3,
}

/// Crystallographic operation description without time reversal.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OperationDescription {
    /// Geometric operation kind (`Identity`, `Inversion`, `Rotation`, `Rotoinversion`, `Reflection`).
    pub kind: OperationKind,
    /// Order `n` of `n` or `-n` (`1` for identity/inversion, `2` for reflection).
    pub n: u8,
    /// Rotation/rotoinversion axis or mirror normal (`None` for identity/inversion).
    pub axis: Option<Axis>,
    /// Rotation sense `'+'` or `'-'` for `n >= 3`.
    pub sense: Option<char>,
}

/// Symmetry elements present along a single symmetry direction.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DirectionElements {
    /// Integer coordinates `[uvw]` in the conventional basis.
    pub lattice: Uvw,
    /// Unit vector in the Cartesian frame.
    pub cartesian: Vec3,
    /// Highest `n` of a rotation about this direction (`1` if none).
    pub rotation: u8,
    /// Highest `n` of a rotoinversion (`3, 4, 6`) about this direction (`0` if none).
    pub rotoinversion: u8,
    /// True if a mirror plane is perpendicular to this direction.
    pub mirror: bool,
}

/// One position of the full Hermann–Mauguin symbol with its symmetry directions and elements.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SymmetryDirection {
    /// 1-based position in the full Hermann–Mauguin symbol.
    pub position: usize,
    /// Symbol token at this position if present (with primes for magnetic groups).
    pub symbol: Option<String>,
    /// Symmetry directions at this position with the elements along each.
    pub directions: Vec<DirectionElements>,
}

/// Internal operation description carrying `time_reversal`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RawOperationDescription {
    pub kind: OperationKind,
    pub n: u8,
    pub axis: Option<Axis>,
    pub sense: Option<char>,
    pub time_reversal: bool,
}

#[allow(clippy::cast_precision_loss)]
fn axis_of(b: Mat3, uvw: Uvw) -> Axis {
    let v = apply(b, [uvw[0] as f64, uvw[1] as f64, uvw[2] as f64]);
    Axis {
        lattice: uvw,
        cartesian: normalize(v),
    }
}

fn find_axis(axes: &[Axis], u: Vec3, what: &str) -> Axis {
    axes.iter()
        .copied()
        .find(|a| parallel(a.cartesian, u))
        .unwrap_or_else(|| panic!("{what}: axis {u:?} is not a symmetry direction"))
}

fn seitz_direction(uvw: IntVec3) -> IntVec3 {
    if uvw.iter().any(|&x| x > 0) {
        uvw
    } else {
        [-uvw[0], -uvw[1], -uvw[2]]
    }
}

fn describe_op(
    op: RawCartesianOperation,
    axes: &[Axis],
    basis: Mat3,
    what: &str,
) -> Result<RawOperationDescription> {
    let el = element_of(op.cartesian)?;
    let Some(found) = el.axis else {
        return Ok(RawOperationDescription {
            kind: el.kind,
            n: 1,
            axis: None,
            sense: None,
            time_reversal: op.time_reversal,
        });
    };
    let dir = find_axis(axes, found, what);
    let seitz = seitz_direction(dir.lattice);
    let axis = if seitz == dir.lattice {
        dir
    } else {
        axis_of(basis, seitz)
    };
    if el.n == 2 {
        return Ok(RawOperationDescription {
            kind: el.kind,
            n: 2,
            axis: Some(axis),
            sense: None,
            time_reversal: op.time_reversal,
        });
    }
    let sense = if dot(axial_vector(el.rotation), axis.cartesian) > 0.0 {
        '+'
    } else {
        '-'
    };
    Ok(RawOperationDescription {
        kind: el.kind,
        n: el.n,
        axis: Some(axis),
        sense: Some(sense),
        time_reversal: op.time_reversal,
    })
}

pub(crate) fn describe_operations_raw(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<RawOperationDescription>> {
    let ops = operations_raw(key, options)?;
    let (class_key, class_idx) = class_setting_of(key, options)?;
    let basis = setting_basis(class_key, class_idx)?;
    let positions = setting_symmetry_directions(class_key, class_idx)?;
    let all: Vec<Axis> = positions
        .iter()
        .flat_map(|dirs| dirs.iter().map(|&d| axis_of(basis, d)))
        .collect();
    let what = format!("Point group {key}");
    ops.into_iter()
        .map(|op| {
            describe_op(
                RawCartesianOperation::magnetic(op.cartesian, op.time_reversal),
                &all,
                basis,
                &what,
            )
        })
        .collect()
}

pub(crate) fn symmetry_directions_raw(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<SymmetryDirection>> {
    let descriptions = describe_operations_raw(key, options)?;
    let family = crystal_family(point_group_raw(key)?.crystal_system);
    let (class_key, class_idx) = class_setting_of(key, options)?;
    let basis = setting_basis(class_key, class_idx)?;
    let positions = setting_symmetry_directions(class_key, class_idx)?;

    let geometric: Vec<(OperationKind, u8, Option<Vec3>)> = descriptions
        .iter()
        .map(|d| (d.kind, d.n, d.axis.map(|a| a.cartesian)))
        .collect();

    let sym_opts = SymbolOptions {
        setting: options.setting.clone(),
        axes: options.axes,
        unique_axis: options.unique_axis,
        form: Some(SymbolForm::Full),
    };
    let full = if family == CrystalFamily::Triclinic {
        String::new()
    } else {
        symbol_raw(key, &sym_opts)?
    };
    let tokens: Vec<&str> = if family == CrystalFamily::Triclinic {
        Vec::new()
    } else {
        full.split(' ').filter(|&t| t != "1'").collect()
    };

    Ok(positions
        .iter()
        .enumerate()
        .map(|(i, dirs)| {
            let directions = dirs
                .iter()
                .map(|&uvw| {
                    let ax = axis_of(basis, uvw);
                    let el = elements_along(&geometric, ax.cartesian);
                    DirectionElements {
                        lattice: ax.lattice,
                        cartesian: ax.cartesian,
                        rotation: el.rotation,
                        rotoinversion: el.rotoinversion,
                        mirror: el.mirror,
                    }
                })
                .collect();
            SymmetryDirection {
                position: i + 1,
                symbol: tokens.get(i).map(|&s| s.to_string()),
                directions,
            }
        })
        .collect())
}

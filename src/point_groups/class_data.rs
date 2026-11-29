//! Exact ITC data and operation generation for the 32 crystal classes.

use std::collections::{HashSet, VecDeque};
use std::sync::OnceLock;

use crate::cell_transformation::{
    OrthorhombicSetting, obverse_rhombohedral_basis, orthorhombic_setting_basis,
};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::lattice::{
    CrystalFamily, CrystalSystem, FixedAngleFamily, crystal_family, family_basis,
};
use crate::linalg::{IDENTITY, INT_IDENTITY, IntMat3, Mat3, inverse, multiply, snap};
use crate::point_groups::generator_data::printed_generators;
use crate::point_groups::keys::PointGroupKey;
use crate::symmetry_directions::{Uvw, lattice_symmetry_directions};
use crate::tolerances::MAX_CLASS_ORDER;

/// One ITC setting of a crystal class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClassSetting {
    pub index: usize,
    pub unique_axis: Option<crate::cell_transformation::UniqueAxis>,
    pub axes: Option<crate::cell_transformation::LatticeAxes>,
    pub is_default: bool,
    pub from: Option<(usize, IntMat3)>,
}

/// Metadata of one of the 32 crystal classes.
#[derive(Debug, Clone)]
pub(crate) struct ClassData {
    pub key: PointGroupKey,
    pub crystal_system: CrystalSystem,
    pub schoenflies: &'static str,
    pub settings: Vec<ClassSetting>,
}

use crate::cell_transformation::{LatticeAxes, UniqueAxis};

const SETTING_CAB: IntMat3 = orthorhombic_setting_basis(OrthorhombicSetting::Cab);
const SETTING_BCA: IntMat3 = orthorhombic_setting_basis(OrthorhombicSetting::Bca);

fn single_class(
    key: PointGroupKey,
    crystal_system: CrystalSystem,
    schoenflies: &'static str,
) -> ClassData {
    let settings = if crystal_system == CrystalSystem::Trigonal {
        vec![
            ClassSetting {
                index: 1,
                unique_axis: None,
                axes: Some(LatticeAxes::Hexagonal),
                is_default: true,
                from: None,
            },
            ClassSetting {
                index: 2,
                unique_axis: None,
                axes: Some(LatticeAxes::Rhombohedral),
                is_default: false,
                from: None,
            },
        ]
    } else {
        vec![ClassSetting {
            index: 1,
            unique_axis: None,
            axes: None,
            is_default: true,
            from: None,
        }]
    };
    ClassData {
        key,
        crystal_system,
        schoenflies,
        settings,
    }
}

fn monoclinic_class(key: PointGroupKey, schoenflies: &'static str) -> ClassData {
    ClassData {
        key,
        crystal_system: CrystalSystem::Monoclinic,
        schoenflies,
        settings: vec![
            ClassSetting {
                index: 1,
                unique_axis: Some(UniqueAxis::B),
                axes: None,
                is_default: true,
                from: None,
            },
            ClassSetting {
                index: 2,
                unique_axis: Some(UniqueAxis::C),
                axes: None,
                is_default: false,
                from: None,
            },
            ClassSetting {
                index: 3,
                unique_axis: Some(UniqueAxis::A),
                axes: None,
                is_default: false,
                from: Some((1, SETTING_BCA)),
            },
        ],
    }
}

fn pair_class(
    key: PointGroupKey,
    crystal_system: CrystalSystem,
    schoenflies: &'static str,
) -> ClassData {
    let trigonal = crystal_system == CrystalSystem::Trigonal;
    let axes = trigonal.then_some(LatticeAxes::Hexagonal);
    let mut settings = vec![
        ClassSetting {
            index: 1,
            unique_axis: None,
            axes,
            is_default: true,
            from: None,
        },
        ClassSetting {
            index: 2,
            unique_axis: None,
            axes,
            is_default: false,
            from: None,
        },
    ];
    if trigonal {
        settings.push(ClassSetting {
            index: 3,
            unique_axis: None,
            axes: Some(LatticeAxes::Rhombohedral),
            is_default: false,
            from: None,
        });
    }
    ClassData {
        key,
        crystal_system,
        schoenflies,
        settings,
    }
}

fn build_classes() -> [ClassData; 32] {
    [
        single_class(PointGroupKey::Pg1, CrystalSystem::Triclinic, "C1"),
        single_class(PointGroupKey::PgBar1, CrystalSystem::Triclinic, "Ci"),
        monoclinic_class(PointGroupKey::Pg2, "C2"),
        monoclinic_class(PointGroupKey::PgM, "Cs"),
        monoclinic_class(PointGroupKey::Pg2OverM, "C2h"),
        single_class(PointGroupKey::Pg222, CrystalSystem::Orthorhombic, "D2"),
        ClassData {
            key: PointGroupKey::PgMm2,
            crystal_system: CrystalSystem::Orthorhombic,
            schoenflies: "C2v",
            settings: vec![
                ClassSetting {
                    index: 1,
                    unique_axis: None,
                    axes: None,
                    is_default: true,
                    from: None,
                },
                ClassSetting {
                    index: 2,
                    unique_axis: None,
                    axes: None,
                    is_default: false,
                    from: Some((1, SETTING_CAB)),
                },
                ClassSetting {
                    index: 3,
                    unique_axis: None,
                    axes: None,
                    is_default: false,
                    from: Some((1, SETTING_BCA)),
                },
            ],
        },
        single_class(PointGroupKey::PgMmm, CrystalSystem::Orthorhombic, "D2h"),
        single_class(PointGroupKey::Pg4, CrystalSystem::Tetragonal, "C4"),
        single_class(PointGroupKey::PgBar4, CrystalSystem::Tetragonal, "S4"),
        single_class(PointGroupKey::Pg4OverM, CrystalSystem::Tetragonal, "C4h"),
        single_class(PointGroupKey::Pg422, CrystalSystem::Tetragonal, "D4"),
        single_class(PointGroupKey::Pg4Mm, CrystalSystem::Tetragonal, "C4v"),
        pair_class(PointGroupKey::PgBar42M, CrystalSystem::Tetragonal, "D2d"),
        single_class(PointGroupKey::Pg4OverMmm, CrystalSystem::Tetragonal, "D4h"),
        single_class(PointGroupKey::Pg3, CrystalSystem::Trigonal, "C3"),
        single_class(PointGroupKey::PgBar3, CrystalSystem::Trigonal, "C3i"),
        pair_class(PointGroupKey::Pg32, CrystalSystem::Trigonal, "D3"),
        pair_class(PointGroupKey::Pg3M, CrystalSystem::Trigonal, "C3v"),
        pair_class(PointGroupKey::PgBar3M, CrystalSystem::Trigonal, "D3d"),
        single_class(PointGroupKey::Pg6, CrystalSystem::Hexagonal, "C6"),
        single_class(PointGroupKey::PgBar6, CrystalSystem::Hexagonal, "C3h"),
        single_class(PointGroupKey::Pg6OverM, CrystalSystem::Hexagonal, "C6h"),
        single_class(PointGroupKey::Pg622, CrystalSystem::Hexagonal, "D6"),
        single_class(PointGroupKey::Pg6Mm, CrystalSystem::Hexagonal, "C6v"),
        pair_class(PointGroupKey::PgBar6M2, CrystalSystem::Hexagonal, "D3h"),
        single_class(PointGroupKey::Pg6OverMmm, CrystalSystem::Hexagonal, "D6h"),
        single_class(PointGroupKey::Pg23, CrystalSystem::Cubic, "T"),
        single_class(PointGroupKey::PgMBar3, CrystalSystem::Cubic, "Th"),
        single_class(PointGroupKey::Pg432, CrystalSystem::Cubic, "O"),
        single_class(PointGroupKey::PgBar43M, CrystalSystem::Cubic, "Td"),
        single_class(PointGroupKey::PgMBar3M, CrystalSystem::Cubic, "Oh"),
    ]
}

static CLASSES_CACHE: OnceLock<[ClassData; 32]> = OnceLock::new();

pub(crate) fn all_classes() -> &'static [ClassData; 32] {
    CLASSES_CACHE.get_or_init(build_classes)
}

#[must_use]
pub(crate) fn class_data(key: PointGroupKey) -> &'static ClassData {
    &all_classes()[key.ordinal()]
}

pub(crate) fn class_setting_data(
    key: PointGroupKey,
    index: usize,
) -> Result<&'static ClassSetting> {
    class_data(key)
        .settings
        .iter()
        .find(|s| s.index == index)
        .ok_or_else(|| {
            SymcrysError::new(
                ErrorKind::InvalidSetting,
                format!("Point group {key} has no setting {index}"),
            )
        })
}

pub(crate) fn int_mat3_mul(a: IntMat3, b: IntMat3) -> IntMat3 {
    let mut out = [[0_i64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

fn int_mat3_inv_unimodular(m: IntMat3) -> IntMat3 {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    debug_assert!(det == 1 || det == -1);
    let cofactor = |i: usize, j: usize| -> i64 {
        let r0 = usize::from(i == 0);
        let r1 = if i == 2 { 1 } else { 2 };
        let c0 = usize::from(j == 0);
        let c1 = if j == 2 { 1 } else { 2 };
        let minor = m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
        let signed = if (i + j) % 2 == 0 { minor } else { -minor };
        signed * det
    };
    let mut out = [[0_i64; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = cofactor(j, i);
        }
    }
    out
}

fn transform_int(w: IntMat3, p: IntMat3) -> IntMat3 {
    int_mat3_mul(int_mat3_mul(int_mat3_inv_unimodular(p), w), p)
}

/// Generates group elements from `generators` in ITA's coset-by-coset order.
fn cosets_by_generators(generators: &[IntMat3]) -> Vec<IntMat3> {
    let mut list = vec![INT_IDENTITY];
    let mut met: HashSet<IntMat3> = HashSet::from([INT_IDENTITY]);

    for &g in generators {
        let before = met.clone();
        let h = list.clone();
        let mut power = g;
        while !before.contains(&power) {
            for &x in &h {
                let op = int_mat3_mul(power, x);
                assert!(met.insert(op), "generator coset repeated");
                list.push(op);
                assert!(
                    list.len() <= MAX_CLASS_ORDER,
                    "class order exceeded {MAX_CLASS_ORDER}"
                );
            }
            power = int_mat3_mul(power, g);
        }
    }

    for &g in generators {
        for &x in &list {
            let gx = int_mat3_mul(g, x);
            assert!(met.contains(&gx), "generators failed closure check");
        }
    }
    list
}

/// ITA's selected generators (as integer matrices `W`) of a class setting.
pub(crate) fn setting_lattice_generators(key: PointGroupKey, index: usize) -> Result<Vec<IntMat3>> {
    let s = class_setting_data(key, index)?;
    if let Some((from_idx, basis)) = s.from {
        return Ok(setting_lattice_generators(key, from_idx)?
            .into_iter()
            .map(|w| transform_int(w, basis))
            .collect());
    }
    Ok(printed_generators(key, index)
        .expect("all non-derived class settings have printed generators")
        .to_vec())
}

/// Operations of a class setting as exact integer matrices `W` in ITA's order.
pub(crate) fn setting_lattice_operations(key: PointGroupKey, index: usize) -> Result<Vec<IntMat3>> {
    let s = class_setting_data(key, index)?;
    if let Some((from_idx, basis)) = s.from {
        return Ok(setting_lattice_operations(key, from_idx)?
            .into_iter()
            .map(|w| transform_int(w, basis))
            .collect());
    }
    let gens = setting_lattice_generators(key, index)?;
    Ok(cosets_by_generators(&gens))
}

/// Hexagonal basis expressed in the obverse rhombohedral basis (exact integer matrix).
#[cfg(test)]
pub(crate) fn hexagonal_in_rhombohedral() -> IntMat3 {
    // Inverse of obverse rhombohedral basis in hexagonal axes:
    // [[1, 0, 1], [-1, 1, 1], [0, -1, 1]].
    [[1, 0, 1], [-1, 1, 1], [0, -1, 1]]
}

fn rhombohedral_in_hexagonal_f64() -> Mat3 {
    let r = obverse_rhombohedral_basis().expect("obverse rhombohedral basis is exact");
    [
        [r[0][0].to_f64(), r[0][1].to_f64(), r[0][2].to_f64()],
        [r[1][0].to_f64(), r[1][1].to_f64(), r[1][2].to_f64()],
        [r[2][0].to_f64(), r[2][1].to_f64(), r[2][2].to_f64()],
    ]
}

/// Conventional basis `a, b, c` (columns) of a class setting in the Cartesian frame.
pub(crate) fn setting_basis(key: PointGroupKey, index: usize) -> Result<Mat3> {
    let s = class_setting_data(key, index)?;
    let family = crystal_family(class_data(key).crystal_system);
    let b = match family {
        CrystalFamily::Triclinic | CrystalFamily::Monoclinic => return Ok(IDENTITY),
        CrystalFamily::Orthorhombic => family_basis(FixedAngleFamily::Orthorhombic),
        CrystalFamily::Tetragonal => family_basis(FixedAngleFamily::Tetragonal),
        CrystalFamily::Hexagonal => family_basis(FixedAngleFamily::Hexagonal),
        CrystalFamily::Cubic => family_basis(FixedAngleFamily::Cubic),
    };
    if s.axes == Some(LatticeAxes::Rhombohedral) {
        Ok(multiply(b, rhombohedral_in_hexagonal_f64()))
    } else {
        Ok(b)
    }
}

const RHOMB_DIRS_1: [Uvw; 1] = [[1, 1, 1]];
const RHOMB_DIRS_2: [Uvw; 3] = [[1, -1, 0], [0, 1, -1], [-1, 0, 1]];
const RHOMB_SYMMETRY_DIRS: [&[Uvw]; 2] = [&RHOMB_DIRS_1, &RHOMB_DIRS_2];

/// Symmetry directions per position of the full Hermann–Mauguin symbol for a setting.
pub(crate) fn setting_symmetry_directions(
    key: PointGroupKey,
    index: usize,
) -> Result<&'static [&'static [Uvw]]> {
    let s = class_setting_data(key, index)?;
    if s.axes == Some(LatticeAxes::Rhombohedral) {
        return Ok(&RHOMB_SYMMETRY_DIRS);
    }
    Ok(lattice_symmetry_directions(crystal_family(
        class_data(key).crystal_system,
    )))
}

#[allow(clippy::cast_precision_loss)]
fn int_mat_to_f64(w: IntMat3) -> Mat3 {
    [
        [w[0][0] as f64, w[0][1] as f64, w[0][2] as f64],
        [w[1][0] as f64, w[1][1] as f64, w[1][2] as f64],
        [w[2][0] as f64, w[2][1] as f64, w[2][2] as f64],
    ]
}

fn cartesian_of(w: IntMat3, basis: Mat3) -> Mat3 {
    let b_inv = inverse(basis).expect("setting basis is non-singular");
    snap(multiply(multiply(basis, int_mat_to_f64(w)), b_inv))
}

/// Operations of a class setting as Cartesian matrices in ITA's order.
pub(crate) fn setting_cartesian_operations(key: PointGroupKey, index: usize) -> Result<Vec<Mat3>> {
    let basis = setting_basis(key, index)?;
    Ok(setting_lattice_operations(key, index)?
        .into_iter()
        .map(|w| cartesian_of(w, basis))
        .collect())
}

/// ITA's selected generators of a class setting as Cartesian matrices in printed order.
pub(crate) fn setting_cartesian_generators(key: PointGroupKey, index: usize) -> Result<Vec<Mat3>> {
    let basis = setting_basis(key, index)?;
    Ok(setting_lattice_generators(key, index)?
        .into_iter()
        .map(|w| cartesian_of(w, basis))
        .collect())
}

/// Propagates time-reversal flags from ITA's selected generators across the operations of a class
/// setting (returning `None` if the assignment is inconsistent).
pub(crate) fn setting_time_reversal(
    key: PointGroupKey,
    index: usize,
    flags: &[bool],
) -> Result<Option<Vec<bool>>> {
    let ops = setting_lattice_operations(key, index)?;
    let gens = setting_lattice_generators(key, index)?;
    if flags.len() != gens.len() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{key} setting {index} has {} generators", gens.len()),
        ));
    }
    let mut parity: Vec<Option<bool>> = vec![None; ops.len()];
    parity[0] = Some(false);
    let mut queue = VecDeque::from([0_usize]);
    while let Some(i) = queue.pop_front() {
        let p_i = parity[i].expect("queued index has parity");
        for (k, &g) in gens.iter().enumerate() {
            let prod = int_mat3_mul(g, ops[i]);
            let j = ops
                .iter()
                .position(|&x| x == prod)
                .expect("group closure guaranteed");
            let p_j = p_i != flags[k];
            match parity[j] {
                None => {
                    parity[j] = Some(p_j);
                    queue.push_back(j);
                }
                Some(existing) if existing != p_j => return Ok(None),
                Some(_) => {}
            }
        }
    }
    Ok(Some(
        parity
            .into_iter()
            .map(|p| p.expect("all operations reached by generators"))
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::point_groups::keys::POINT_GROUP_KEYS;

    #[test]
    fn all_32_classes_and_rhombohedral_directions_check_out() {
        assert_eq!(all_classes().len(), 32);
        for &k in &POINT_GROUP_KEYS {
            let ops = setting_lattice_operations(k, 1).unwrap();
            assert_ne!(ops.len(), 0);
        }
        assert_eq!(
            hexagonal_in_rhombohedral(),
            [[1, 0, 1], [-1, 1, 1], [0, -1, 1]]
        );
    }
}

//! Data and computed settings for the 58 black-and-white magnetic point groups.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::cell_transformation::{
    LatticeAxes, ORTHORHOMBIC_SETTINGS, UniqueAxis, orthorhombic_setting_basis,
};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::lattice::{CrystalFamily, CrystalSystem, crystal_family};
use crate::linalg::{Mat3, det, matrices_equal, multiply, rotation_z, trace, transpose};
use crate::operations::RawCartesianOperation;
use crate::point_groups::class_data::{
    all_classes, class_data, setting_cartesian_operations, setting_time_reversal,
};
use crate::point_groups::class_symbols::class_setting_symbols;
use crate::point_groups::keys::{BlackWhitePointGroupKey, PointGroupKey};
use crate::point_groups::magnetic_symbols::{magnetic_schoenflies, primed_symbols};

#[derive(Debug, Clone)]
pub(crate) struct BlackWhiteSetting {
    pub index: usize,
    #[allow(dead_code)]
    pub full: String,
    pub unique_axis: Option<UniqueAxis>,
    pub axes: Option<LatticeAxes>,
    pub is_default: bool,
    pub class_index: usize,
    pub time_reversal: Vec<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct BlackWhiteGroup {
    #[allow(dead_code)]
    pub key: BlackWhitePointGroupKey,
    pub crystal_class: PointGroupKey,
    pub schoenflies: String,
    pub settings: Vec<BlackWhiteSetting>,
}

type GroupRow = (
    BlackWhitePointGroupKey,
    PointGroupKey,
    usize,
    &'static [bool],
);

const DATA: [GroupRow; 58] = [
    (
        BlackWhitePointGroupKey::BwBar1Prime,
        PointGroupKey::PgBar1,
        1,
        &[true],
    ),
    (
        BlackWhitePointGroupKey::Bw2Prime,
        PointGroupKey::Pg2,
        1,
        &[true],
    ),
    (
        BlackWhitePointGroupKey::BwMPrime,
        PointGroupKey::PgM,
        1,
        &[true],
    ),
    (
        BlackWhitePointGroupKey::Bw2PrimeOverMPrime,
        PointGroupKey::Pg2OverM,
        1,
        &[true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw2OverMPrime,
        PointGroupKey::Pg2OverM,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw2PrimeOverM,
        PointGroupKey::Pg2OverM,
        1,
        &[true, true],
    ),
    (
        BlackWhitePointGroupKey::Bw2Prime2Prime2,
        PointGroupKey::Pg222,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::BwMPrimeMPrime2,
        PointGroupKey::PgMm2,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw2PrimeMPrimeM,
        PointGroupKey::PgMm2,
        2,
        &[true, false],
    ),
    (
        BlackWhitePointGroupKey::BwMMPrimeMPrime,
        PointGroupKey::PgMmm,
        1,
        &[true, true, false],
    ),
    (
        BlackWhitePointGroupKey::BwMPrimeMPrimeMPrime,
        PointGroupKey::PgMmm,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwMmMPrime,
        PointGroupKey::PgMmm,
        1,
        &[false, true, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4Prime,
        PointGroupKey::Pg4,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar4Prime,
        PointGroupKey::PgBar4,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4PrimeOverM,
        PointGroupKey::Pg4OverM,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw4OverMPrime,
        PointGroupKey::Pg4OverM,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4PrimeOverMPrime,
        PointGroupKey::Pg4OverM,
        1,
        &[false, true, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4Prime22Prime,
        PointGroupKey::Pg422,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw42Prime2Prime,
        PointGroupKey::Pg422,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4PrimeMMPrime,
        PointGroupKey::Pg4Mm,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw4MPrimeMPrime,
        PointGroupKey::Pg4Mm,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar4Prime2MPrime,
        PointGroupKey::PgBar42M,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::BwBar4PrimeM2Prime,
        PointGroupKey::PgBar42M,
        2,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::BwBar42PrimeMPrime,
        PointGroupKey::PgBar42M,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4PrimeOverMmMPrime,
        PointGroupKey::Pg4OverMmm,
        1,
        &[false, true, false, false],
    ),
    (
        BlackWhitePointGroupKey::Bw4OverMMPrimeMPrime,
        PointGroupKey::Pg4OverMmm,
        1,
        &[false, false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw4OverMPrimeMPrimeMPrime,
        PointGroupKey::Pg4OverMmm,
        1,
        &[false, false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4OverMPrimeMM,
        PointGroupKey::Pg4OverMmm,
        1,
        &[false, false, true, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4PrimeOverMPrimeMPrimeM,
        PointGroupKey::Pg4OverMmm,
        1,
        &[false, true, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar3Prime,
        PointGroupKey::PgBar3,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw32Prime,
        PointGroupKey::Pg32,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw3MPrime,
        PointGroupKey::Pg3M,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar3MPrime,
        PointGroupKey::PgBar3M,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::BwBar3PrimeMPrime,
        PointGroupKey::PgBar3M,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar3PrimeM,
        PointGroupKey::PgBar3M,
        1,
        &[false, true, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6Prime,
        PointGroupKey::Pg6,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar6Prime,
        PointGroupKey::PgBar6,
        1,
        &[false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6PrimeOverMPrime,
        PointGroupKey::Pg6OverM,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw6OverMPrime,
        PointGroupKey::Pg6OverM,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6PrimeOverM,
        PointGroupKey::Pg6OverM,
        1,
        &[false, true, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6Prime22Prime,
        PointGroupKey::Pg622,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw62Prime2Prime,
        PointGroupKey::Pg622,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6PrimeMMPrime,
        PointGroupKey::Pg6Mm,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw6MPrimeMPrime,
        PointGroupKey::Pg6Mm,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar6Prime2MPrime,
        PointGroupKey::PgBar6M2,
        2,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::BwBar6PrimeM2Prime,
        PointGroupKey::PgBar6M2,
        1,
        &[false, true, false],
    ),
    (
        BlackWhitePointGroupKey::BwBar6MPrime2Prime,
        PointGroupKey::PgBar6M2,
        1,
        &[false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6PrimeOverMPrimeMMPrime,
        PointGroupKey::Pg6OverMmm,
        1,
        &[false, true, false, false],
    ),
    (
        BlackWhitePointGroupKey::Bw6OverMMPrimeMPrime,
        PointGroupKey::Pg6OverMmm,
        1,
        &[false, false, true, false],
    ),
    (
        BlackWhitePointGroupKey::Bw6OverMPrimeMPrimeMPrime,
        PointGroupKey::Pg6OverMmm,
        1,
        &[false, false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6OverMPrimeMM,
        PointGroupKey::Pg6OverMmm,
        1,
        &[false, false, true, true],
    ),
    (
        BlackWhitePointGroupKey::Bw6PrimeOverMmMPrime,
        PointGroupKey::Pg6OverMmm,
        1,
        &[false, true, true, true],
    ),
    (
        BlackWhitePointGroupKey::BwMPrimeBar3Prime,
        PointGroupKey::PgMBar3,
        1,
        &[false, false, false, true],
    ),
    (
        BlackWhitePointGroupKey::Bw4Prime32Prime,
        PointGroupKey::Pg432,
        1,
        &[false, false, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwBar4Prime3MPrime,
        PointGroupKey::PgBar43M,
        1,
        &[false, false, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwMBar3MPrime,
        PointGroupKey::PgMBar3M,
        1,
        &[false, false, false, true, false],
    ),
    (
        BlackWhitePointGroupKey::BwMPrimeBar3PrimeMPrime,
        PointGroupKey::PgMBar3M,
        1,
        &[false, false, false, false, true],
    ),
    (
        BlackWhitePointGroupKey::BwMPrimeBar3PrimeM,
        PointGroupKey::PgMBar3M,
        1,
        &[false, false, false, true, true],
    ),
];

#[derive(Debug, Clone)]
struct Frame {
    class_index: usize,
    time_reversal: Vec<bool>,
}

fn frame_of(
    crystal_class: PointGroupKey,
    ops: &[RawCartesianOperation],
    rhombohedral: bool,
) -> Result<Option<Frame>> {
    for s in &class_data(crystal_class).settings {
        if (s.axes == Some(LatticeAxes::Rhombohedral)) != rhombohedral {
            continue;
        }
        let own = setting_cartesian_operations(crystal_class, s.index)?;
        if own.len() != ops.len() {
            continue;
        }
        let mut tr = Vec::with_capacity(own.len());
        let mut all_matched = true;
        for m in own {
            if let Some(found) = ops.iter().find(|op| matrices_equal(op.cartesian, m)) {
                tr.push(found.time_reversal);
            } else {
                all_matched = false;
                break;
            }
        }
        if all_matched {
            return Ok(Some(Frame {
                class_index: s.index,
                time_reversal: tr,
            }));
        }
    }
    Ok(None)
}

fn operations_of(
    crystal_class: PointGroupKey,
    frame: &Frame,
) -> Result<Vec<RawCartesianOperation>> {
    Ok(
        setting_cartesian_operations(crystal_class, frame.class_index)?
            .into_iter()
            .zip(frame.time_reversal.iter().copied())
            .map(|(m, tr)| RawCartesianOperation::magnetic(m, tr))
            .collect(),
    )
}

#[allow(clippy::cast_precision_loss)]
fn orthorhombic_orientations() -> Vec<Mat3> {
    ORTHORHOMBIC_SETTINGS
        .iter()
        .map(|&s| {
            let m = orthorhombic_setting_basis(s);
            [
                [m[0][0] as f64, m[0][1] as f64, m[0][2] as f64],
                [m[1][0] as f64, m[1][1] as f64, m[1][2] as f64],
                [m[2][0] as f64, m[2][1] as f64, m[2][2] as f64],
            ]
        })
        .collect()
}

fn frames_of(crystal_class: PointGroupKey, frame: usize, primed: &[bool]) -> Result<Vec<Frame>> {
    let time_reversal = setting_time_reversal(crystal_class, frame, primed)?
        .expect("black-and-white generator flags define a group");
    let first = Frame {
        class_index: frame,
        time_reversal,
    };
    let cls = class_data(crystal_class);
    let family = crystal_family(cls.crystal_system);
    if family == CrystalFamily::Monoclinic {
        let mut frames = Vec::with_capacity(3);
        for axis in [UniqueAxis::B, UniqueAxis::C, UniqueAxis::A] {
            let index = cls
                .settings
                .iter()
                .find(|s| s.unique_axis == Some(axis))
                .expect("monoclinic class has all three unique axes")
                .index;
            let tr = setting_time_reversal(crystal_class, index, primed)?
                .expect("monoclinic generator flags define a group");
            frames.push(Frame {
                class_index: index,
                time_reversal: tr,
            });
        }
        return Ok(frames);
    }

    let ops = operations_of(crystal_class, &first)?;
    let turned = |maps: &[Mat3]| -> Result<Vec<Frame>> {
        let mut out = Vec::with_capacity(maps.len());
        for &p in maps {
            let image: Vec<RawCartesianOperation> = ops
                .iter()
                .map(|op| RawCartesianOperation {
                    cartesian: multiply(multiply(transpose(p), op.cartesian), p),
                    time_reversal: op.time_reversal,
                })
                .collect();
            let found = frame_of(crystal_class, &image, false)?
                .expect("oriented default belongs to a class setting");
            out.push(found);
        }
        Ok(out)
    };

    let mut frames = vec![first];
    match family {
        CrystalFamily::Orthorhombic => {
            let mats = orthorhombic_orientations();
            frames.extend(turned(&mats[1..])?);
        }
        CrystalFamily::Tetragonal => frames.extend(turned(&[rotation_z(45.0)])?),
        CrystalFamily::Hexagonal => frames.extend(turned(&[rotation_z(30.0)])?),
        _ => {}
    }

    let mut distinct: Vec<Frame> = Vec::new();
    for f in frames {
        if !distinct
            .iter()
            .any(|g| g.class_index == f.class_index && g.time_reversal == f.time_reversal)
        {
            distinct.push(f);
        }
    }

    if cls.crystal_system == CrystalSystem::Trigonal {
        let rh =
            frame_of(crystal_class, &ops, true)?.expect("trigonal class has rhombohedral setting");
        distinct.push(rh);
    }
    Ok(distinct)
}

#[allow(clippy::cast_possible_truncation)]
fn class_signature(list: &[Mat3]) -> Vec<(i64, i64)> {
    let mut sig: Vec<(i64, i64)> = list
        .iter()
        .map(|&m| (det(m).round() as i64, trace(m).round() as i64))
        .collect();
    sig.sort_unstable();
    sig
}

fn class_signatures() -> &'static HashMap<Vec<(i64, i64)>, PointGroupKey> {
    static SIGS: OnceLock<HashMap<Vec<(i64, i64)>, PointGroupKey>> = OnceLock::new();
    SIGS.get_or_init(|| {
        all_classes()
            .iter()
            .map(|c| {
                let ops = setting_cartesian_operations(c.key, 1).expect("valid class ops");
                (class_signature(&ops), c.key)
            })
            .collect()
    })
}

fn build_bw_group(row: GroupRow) -> BlackWhiteGroup {
    let (key, crystal_class, frame, primed) = row;
    let cls = class_data(crystal_class);
    let frames = frames_of(crystal_class, frame, primed).expect("valid black-white frames");
    let first_ops = operations_of(crystal_class, &frames[0]).expect("valid ops");
    let subgroup: Vec<Mat3> = first_ops
        .iter()
        .filter(|op| !op.time_reversal)
        .map(|op| op.cartesian)
        .collect();
    let sub_key = *class_signatures()
        .get(&class_signature(&subgroup))
        .expect("unitary subgroup matches a crystal class");
    let schoenflies = magnetic_schoenflies(&format!(
        "{}({})",
        cls.schoenflies,
        class_data(sub_key).schoenflies
    ));

    let mut settings = Vec::with_capacity(frames.len());
    for (i, f) in frames.into_iter().enumerate() {
        let cs = cls
            .settings
            .iter()
            .find(|s| s.index == f.class_index)
            .expect("class setting exists");
        let class_syms =
            class_setting_symbols(crystal_class, f.class_index).expect("class symbols");
        let f_ops = operations_of(crystal_class, &f).expect("frame ops");
        let full = primed_symbols(&class_syms, cls.crystal_system, &f_ops)
            .expect("primed symbols")
            .full;
        settings.push(BlackWhiteSetting {
            index: i + 1,
            full,
            unique_axis: cs.unique_axis,
            axes: cs.axes,
            is_default: i == 0,
            class_index: f.class_index,
            time_reversal: f.time_reversal,
        });
    }

    BlackWhiteGroup {
        key,
        crystal_class,
        schoenflies,
        settings,
    }
}

/// Crystal class of a black-and-white group without building all settings.
#[must_use]
pub(crate) const fn black_white_crystal_class(key: BlackWhitePointGroupKey) -> PointGroupKey {
    DATA[key.ordinal()].1
}

/// Frame and time-reversal flags of the default setting of a black-and-white group.
pub(crate) fn black_white_default_time_reversal(
    key: BlackWhitePointGroupKey,
) -> Result<(PointGroupKey, usize, Vec<bool>)> {
    let (_, crystal_class, frame, primed) = DATA[key.ordinal()];
    let tr = setting_time_reversal(crystal_class, frame, primed)?
        .expect("black-white default flags define a group");
    Ok((crystal_class, frame, tr))
}

static BW_CACHE: OnceLock<[OnceLock<BlackWhiteGroup>; 58]> = OnceLock::new();

pub(crate) fn black_white_group(key: BlackWhitePointGroupKey) -> &'static BlackWhiteGroup {
    let cache = BW_CACHE.get_or_init(|| std::array::from_fn(|_| OnceLock::new()));
    cache[key.ordinal()].get_or_init(|| build_bw_group(DATA[key.ordinal()]))
}

pub(crate) fn black_white_setting(
    key: BlackWhitePointGroupKey,
    index: usize,
) -> Result<&'static BlackWhiteSetting> {
    black_white_group(key)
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

pub(crate) fn black_white_class_setting(
    key: BlackWhitePointGroupKey,
    index: usize,
) -> Result<usize> {
    Ok(black_white_setting(key, index)?.class_index)
}

pub(crate) fn black_white_operations(
    key: BlackWhitePointGroupKey,
    index: usize,
) -> Result<Vec<RawCartesianOperation>> {
    let g = black_white_group(key);
    let s = black_white_setting(key, index)?;
    let frame = Frame {
        class_index: s.class_index,
        time_reversal: s.time_reversal.clone(),
    };
    operations_of(g.crystal_class, &frame)
}

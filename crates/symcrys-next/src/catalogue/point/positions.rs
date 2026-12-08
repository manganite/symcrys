//! What the crystal classes give the computation of their Wyckoff positions: the frame of each
//! setting and the convention data where ITA's choice follows no rule (GUIDE.md §3). Each entry of
//! the data names the setting by its class and index; where that is not the default setting, a
//! comment gives its short symbol.

use super::{CrystalClass, CrystalSystem, LatticeAxes};
use crate::analysis::wyckoff::{Conventions, Family, Frame, SetOrder, Symbol, WyckoffPosition};
use crate::catalogue::{Cache, Setting};
use crate::group::{Group, PointLaw};
use crate::op::NonMagnetic;

/// The order of the Wyckoff letters among positions of equal multiplicity and dimension: the
/// oriented site-symmetry symbols of those positions in letter order.
const LETTER_ORDER: &[(CrystalClass, usize, &[&str])] = &[
    (CrystalClass::_222, 1, &["2..", ".2.", "..2"]),
    (CrystalClass::Mm2, 1, &[".m.", "m.."]),
    (
        CrystalClass::Mmm,
        1,
        &["2mm", "m2m", "mm2", "m..", ".m.", "..m"],
    ),
    (CrystalClass::_422, 1, &["..2", ".2."]),
    (CrystalClass::_4Mm, 1, &["..m", ".m."]),
    (
        CrystalClass::_4OverMmm,
        1,
        &["m.m2", "m2m.", "m..", "..m", ".m."],
    ),
    (CrystalClass::_622, 1, &[".2.", "..2"]),
    (CrystalClass::_6Mm, 1, &["..m", ".m."]),
    // -6m2
    (CrystalClass::Bar6M2, 1, &[".m.", "m.."]),
    // -62m
    (CrystalClass::Bar6M2, 2, &["..m", "m.."]),
    (
        CrystalClass::_6OverMmm,
        1,
        &["m2m", "mm2", "..m", ".m.", "m.."],
    ),
    (CrystalClass::MBar3M, 1, &["m..", "..m"]),
];

/// The first representatives of the positions where ITA prints another element of the orbit than
/// the rule gives.
const FIRST_POINT_EXCEPTIONS: &[(CrystalClass, usize, &[&str])] = &[
    // 32 and -3m with rhombohedral axes
    (CrystalClass::_32, 3, &["x,-x,0"]),
    (CrystalClass::Bar3M, 3, &["x,-x,0"]),
    (CrystalClass::_6OverMmm, 1, &["x,2x,0", "x,2x,z"]),
    (CrystalClass::MBar3, 1, &["0,y,z"]),
    (CrystalClass::_432, 1, &["0,y,y"]),
    (CrystalClass::Bar43M, 1, &["x,x,z"]),
    (CrystalClass::MBar3M, 1, &["0,y,y", "0,y,z", "x,x,z"]),
];

/// The first faces where ITA prints another face of the orbit than the rule gives.
const FIRST_FACE_EXCEPTIONS: &[(CrystalClass, usize, &[&str])] = &[
    // 32 and -3m with rhombohedral axes
    (CrystalClass::_32, 3, &["0,1,-1"]),
    (CrystalClass::Bar3M, 3, &["0,1,-1"]),
];

static POSITIONS: Cache<CrystalClass, Box<[Box<[WyckoffPosition<3>]>]>> = Cache::new();

impl Family<3> for CrystalClass {
    fn frame(setting: Setting<Self>) -> Frame<Self, 3> {
        let system = setting.key().crystal_system();
        Frame {
            symbol: if system == CrystalSystem::Monoclinic {
                Symbol::Unoriented
            } else {
                Symbol::Oriented {
                    rotation_point: false,
                    directions: system
                        .symmetry_directions(setting.axes() == Some(LatticeAxes::Rhombohedral)),
                    set_order: SetOrder::Directions,
                }
            },
            bravais_miller: setting.bravais_miller(),
            ranked_faces: matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal),
            derivation: setting.derivation(),
        }
    }

    fn conventions() -> Conventions<Self> {
        Conventions::new(LETTER_ORDER, FIRST_POINT_EXCEPTIONS, FIRST_FACE_EXCEPTIONS)
    }

    fn group(setting: Setting<Self>) -> &'static Group<PointLaw<3, NonMagnetic>> {
        setting.group()
    }

    fn cache() -> &'static Cache<Self, Box<[Box<[WyckoffPosition<3>]>]>> {
        &POSITIONS
    }
}

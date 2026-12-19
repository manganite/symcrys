//! What the crystal classes give the computation of their crystal forms: the frame of each setting
//! (the holohedry of its class, for a trigonal class the hexagonal holohedry, with rhombohedral
//! axes in the hexagonal basis, and the order of its faces) and the convention data where ITA's
//! choice follows no rule (GUIDE.md §3). Each entry of the data names the setting by its class and
//! number; where that is not the default setting, a comment gives its short symbol.

use super::{CoordinateSystem, CrystalClass, CrystalSystem};
use crate::analysis::CrystalForm;
use crate::analysis::forms::{BasisChange, FaceOrder, FormConventions, FormFamily, FormFrame};
use crate::basis::{LatticeCell, RhombohedralCell};
use crate::catalogue::point_group::{self, Holohedries};
use crate::catalogue::{Cache, CrystalFormType, HhlCondition, Setting};

/// The order of the limiting forms of a position where ITA departs from the rule: the types in
/// printed order. In 32 ITA prints the trigonal dipyramid before the rhombohedron.
const LIMITING_ORDER: &[(CrystalClass, usize, &[CrystalFormType])] = &[
    (
        CrystalClass::_32,
        1,
        &[
            CrystalFormType::TrigonalDipyramid,
            CrystalFormType::Rhombohedron,
        ],
    ),
    // 32 with rhombohedral axes
    (
        CrystalClass::_32,
        3,
        &[
            CrystalFormType::TrigonalDipyramid,
            CrystalFormType::Rhombohedron,
        ],
    ),
];

/// The first faces of the positions where ITA prints another face of the orbit than the rule
/// gives.
const FIRST_FACES: &[(CrystalClass, usize, &[&str])] = &[
    // 32 and -3m with rhombohedral axes
    (CrystalClass::_32, 3, &["0,1,-1"]),
    (CrystalClass::Bar3M, 3, &["0,1,-1"]),
];

/// The first faces of limiting forms where ITA prints another face of the orbit than the rule
/// gives; all with rhombohedral axes.
const FIRST_LIMITING_FACES: &[(CrystalClass, usize, &[&str])] = &[
    // 32, 3m and -3m with rhombohedral axes
    (CrystalClass::_32, 3, &["h,k,2k-h"]),
    (CrystalClass::_3M, 3, &["h,k,2k-h", "0,1,-1"]),
    (CrystalClass::Bar3M, 3, &["h,k,2k-h"]),
];

/// The holohedry of a setting, that of the lattice systems on whose lattices its class acts
/// ([`point_group::holohedry`]): for a trigonal class the hexagonal holohedry `6/mmm`, also with
/// rhombohedral axes; with the unique axis of a monoclinic setting.
fn holohedry(setting: Setting<CrystalClass>) -> Setting<CrystalClass> {
    let class =
        point_group::holohedry::<CrystalClass>(CrystalClass::lattice_systems_of(setting.key()));
    match setting.unique_axis() {
        Some(axis) => class
            .setting_with(crate::SettingQuery::new().unique_axis(axis))
            .expect("2/m has a setting for every unique axis"),
        None => class.default_setting(),
    }
}

static FORMS: Cache<CrystalClass, Box<[Box<[CrystalForm<3>]>]>> = Cache::new();

impl FormFamily<3> for CrystalClass {
    type FormType = CrystalFormType;

    fn form_frame(setting: Setting<Self>) -> FormFrame<Self, 3> {
        let system = setting.key().crystal_system();
        let coordinate_system = setting.coordinate_system();
        // Q, the obverse triple hexagonal cell of rhombohedral axes (ITA 2016 Table 1.5.1.1,
        // p. 78): a face h of rhombohedral axes is h·Q of hexagonal ones.
        let change = (coordinate_system == CoordinateSystem::Rhombohedral).then(|| {
            let q = LatticeCell::HR(RhombohedralCell::Rhombohedral)
                .change_to(LatticeCell::HR(RhombohedralCell::default()))
                .expect("two cells of the lattice hR");
            BasisChange::of(q.linear_part())
        });
        FormFrame {
            holohedry: holohedry(setting),
            change,
            order: match system {
                CrystalSystem::Cubic => FaceOrder::LatestPivots,
                CrystalSystem::Trigonal | CrystalSystem::Hexagonal => FaceOrder::Coefficients,
                _ => FaceOrder::EarliestPivots,
            },
            // Bravais–Miller indices on hexagonal axes.
            bravais_miller: coordinate_system == CoordinateSystem::Hexagonal,
            last_axis_first: system != CrystalSystem::Cubic,
        }
    }

    fn form_conventions() -> FormConventions<Self, CrystalFormType> {
        FormConventions::new(LIMITING_ORDER, FIRST_FACES, FIRST_LIMITING_FACES)
    }

    fn forms_cache() -> &'static Cache<Self, Box<[Box<[CrystalForm<3>]>]>> {
        &FORMS
    }

    /// The cubic forms on (hhl): |h| < |l| where the two smaller indices are equal in magnitude.
    fn condition_of(face: [i64; 3]) -> Option<HhlCondition> {
        let mut abs = face.map(i64::abs);
        abs.sort_unstable();
        Some(if abs[0] == abs[1] {
            HhlCondition::HSmaller
        } else {
            HhlCondition::HLarger
        })
    }
}

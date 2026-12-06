//! What the plane point groups give the computation of their Wyckoff positions: the frame of each
//! setting and the convention data where ITA's choice follows no rule (GUIDE.md §3).

use super::{PlaneCrystalSystem, PlanePointGroup};
use crate::analysis::wyckoff::{Conventions, Family, Frame, Symbol, WyckoffPosition};
use crate::catalogue::{Cache, Setting};
use crate::group::{Group, PointLaw};
use crate::op::NonMagnetic;

/// The order of the Wyckoff letters among positions of equal multiplicity and dimension: the
/// oriented site-symmetry symbols of those positions in letter order.
const LETTER_ORDER: &[(PlanePointGroup, usize, &[&str])] = &[
    (PlanePointGroup::_2Mm, 1, &["..m", ".m."]),
    (PlanePointGroup::_4Mm, 1, &[".m.", "..m"]),
    (PlanePointGroup::_6Mm, 1, &["..m", ".m."]),
];

static POSITIONS: Cache<PlanePointGroup, Box<[Box<[WyckoffPosition<2>]>]>> = Cache::new();

impl Family<2> for PlanePointGroup {
    fn frame(setting: Setting<Self>) -> Frame<Self, 2> {
        let system = setting.key().crystal_system();
        let hexagonal = system == PlaneCrystalSystem::Hexagonal;
        Frame {
            symbol: Symbol::Oriented {
                rotation_point: true,
                directions: system.symmetry_directions(),
            },
            bravais_miller: hexagonal,
            ranked_faces: hexagonal,
            derivation: None,
        }
    }

    fn conventions() -> Conventions<Self> {
        Conventions::new(LETTER_ORDER, &[], &[])
    }

    fn group(setting: Setting<Self>) -> &'static Group<PointLaw<2, NonMagnetic>> {
        setting.group()
    }

    fn cache() -> &'static Cache<Self, Box<[Box<[WyckoffPosition<2>]>]>> {
        &POSITIONS
    }
}

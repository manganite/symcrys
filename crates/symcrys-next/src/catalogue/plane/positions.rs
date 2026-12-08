//! What the plane point groups and the plane groups give the computation of their Wyckoff
//! positions: the frame of each setting and the convention data where ITA's choice follows no rule
//! (GUIDE.md §3).

use super::{PlaneCrystalSystem, PlaneGroup, PlanePointGroup};
use crate::analysis::wyckoff::{Conventions, Family, Frame, SetOrder, Symbol, WyckoffPosition};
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
                set_order: SetOrder::Directions,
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

// Convention data (GUIDE.md §3): where ITA's choice follows no rule.

/// The first representatives of the point positions of the plane groups where ITA prints another
/// point of the orbit than the rule gives. ITA typed its first representatives in by hand (2016
/// § 2.1.4, p. 173). The orbit of c2mm b, {0,1/2; 1/2,0}, is also that of p2gg b, which ITA prints
/// as 1/2,0, so that no rule on the orbit gives both; c2mm c is printed 1/4,1/4.
pub(super) const FIRST_POINTS: &[(PlaneGroup, &[&str])] =
    &[(PlaneGroup::C2mm, &["0,1/2", "1/4,1/4"])];

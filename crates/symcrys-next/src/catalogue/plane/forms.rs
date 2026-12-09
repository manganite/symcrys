//! What the plane point groups give the computation of their edge forms: the frame of each
//! setting (the holohedry of its crystal system and the order of its edges); they need no
//! convention data.

use super::{PlaneCrystalSystem, PlanePointGroup};
use crate::analysis::CrystalForm;
use crate::analysis::forms::{Conventions, FaceOrder, FormFamily, Frame};
use crate::catalogue::{Cache, PlaneCrystalFormType, Setting};

static FORMS: Cache<PlanePointGroup, Box<[Box<[CrystalForm<2>]>]>> = Cache::new();

impl FormFamily<2> for PlanePointGroup {
    type Kind = PlaneCrystalFormType;

    fn form_frame(setting: Setting<Self>) -> Frame<Self, 2> {
        let system = setting.key().crystal_system();
        let hexagonal = system == PlaneCrystalSystem::Hexagonal;
        Frame {
            holohedry: system.holohedry().default_setting(),
            change: None,
            order: if hexagonal {
                FaceOrder::Hexagonal
            } else {
                FaceOrder::Point
            },
            bravais_miller: hexagonal,
            last_axis_first: false,
        }
    }

    fn form_conventions() -> Conventions<Self, PlaneCrystalFormType> {
        Conventions::new(&[], &[], &[])
    }

    fn forms_cache() -> &'static Cache<Self, Box<[Box<[CrystalForm<2>]>]>> {
        &FORMS
    }
}

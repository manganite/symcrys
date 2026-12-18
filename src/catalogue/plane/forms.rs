//! What the plane point groups give the computation of their edge forms: the frame of each
//! setting (the holohedry of its crystal system and the order of its edges); they need no
//! convention data.

use super::{PlaneCrystalSystem, PlanePointGroup};
use crate::analysis::CrystalForm;
use crate::analysis::forms::{FaceOrder, FormConventions, FormFamily, FormFrame};
use crate::catalogue::point_group::{self, Holohedries};
use crate::catalogue::{Cache, PlaneCrystalFormType, Setting};

static FORMS: Cache<PlanePointGroup, Box<[Box<[CrystalForm<2>]>]>> = Cache::new();

impl FormFamily<2> for PlanePointGroup {
    type Kind = PlaneCrystalFormType;

    fn form_frame(setting: Setting<Self>) -> FormFrame<Self, 2> {
        let system = setting.key().crystal_system();
        let hexagonal = system == PlaneCrystalSystem::Hexagonal;
        FormFrame {
            holohedry: point_group::holohedry::<Self>(Self::lattice_systems_of(setting.key()))
                .default_setting(),
            change: None,
            order: if hexagonal {
                FaceOrder::Coefficients
            } else {
                FaceOrder::EarliestPivots
            },
            bravais_miller: hexagonal,
            last_axis_first: false,
        }
    }

    fn form_conventions() -> FormConventions<Self, PlaneCrystalFormType> {
        FormConventions::new(&[], &[], &[])
    }

    fn forms_cache() -> &'static Cache<Self, Box<[Box<[CrystalForm<2>]>]>> {
        &FORMS
    }
}

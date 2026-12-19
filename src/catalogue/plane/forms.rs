//! What the plane point groups give the computation of their edge forms: the frame of each
//! setting (the holohedry of its lattice system and the order of its edges); they need no
//! convention data.

use super::{PlaneCrystalSystem, PlaneLatticeSystem, PlanePointGroup};
use crate::analysis::CrystalForm;
use crate::analysis::forms::{FaceOrder, FormConventions, FormFamily, FormFrame};
use crate::catalogue::point_group::{self, Holohedries};
use crate::catalogue::{Cache, PlaneCrystalFormType, Setting};

static FORMS: Cache<PlanePointGroup, Box<[Box<[CrystalForm<2>]>]>> = Cache::new();

impl FormFamily<2> for PlanePointGroup {
    type FormType = PlaneCrystalFormType;

    fn form_frame(setting: Setting<Self>) -> FormFrame<Self, 2> {
        FormFrame {
            holohedry: point_group::holohedry::<Self>(Self::lattice_systems_of(setting.key()))
                .default_setting(),
            change: None,
            // The order of ITA's tables, by crystal system as in space.
            order: if setting.key().crystal_system() == PlaneCrystalSystem::Hexagonal {
                FaceOrder::Coefficients
            } else {
                FaceOrder::EarliestPivots
            },
            // Bravais–Miller indices on a hexagonal lattice, as on hexagonal axes in space.
            bravais_miller: setting.lattice_system() == PlaneLatticeSystem::Hexagonal,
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

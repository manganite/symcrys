//! The crystal forms give what symcrys gives: every `crystalForms` pin (the 50 settings of the
//! crystal classes) and the `CRYSTAL_FORM_TYPES` pin with the names, numbers of faces and
//! eigensymmetries of the 47 kinds. symcrys gives an eigensymmetry as printed text (`-62m`), the
//! crate as the class it names (`Eigensymmetry::Class(CrystalClass::Bar6M2)`, written `-6m2`;
//! `tests/pins/DEVIATIONS.md`).

mod common;

use common::keys::class;
use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::analysis::CrystalForm;
use symcrys_next::catalogue::{CrystalFormType, Eigensymmetry};

fn record(f: &CrystalForm) -> Value {
    let mut r = json!({
        "letter": f.letter().to_string(),
        "multiplicity": f.multiplicity(),
        "siteSymmetry": f.site_symmetry(),
        "basic": f.is_basic(),
        "formType": f.form_type().to_string(),
        "millerIndices": f.miller_indices().to_string(),
    });
    if let Some(c) = f.condition() {
        r["condition"] = json!(c.to_string());
    }
    r
}

#[test]
fn every_pinned_crystal_form_is_that_of_symcrys() {
    let mut n = 0;
    for pin in api_pins().iter().filter(|p| p.entry == "symcrys") {
        let (Some(args), Outcome::Value(pinned)) = (&pin.args, &pin.outcome) else {
            continue;
        };
        if pin.name != "crystalForms" {
            continue;
        }
        let index = usize::try_from(args[1]["setting"].as_u64().unwrap()).unwrap();
        let s = class(args[0].as_str().unwrap())
            .unwrap()
            .setting(index)
            .unwrap();
        let got: Vec<Value> = s.crystal_forms().iter().map(record).collect();
        assert_eq!(json!(got), *pinned, "{args:?}");
        n += 1;
    }
    assert_eq!(n, 50);
}

#[test]
fn every_kind_of_crystal_form_is_that_of_symcrys() {
    let pin = api_pins()
        .into_iter()
        .find(|p| p.entry == "symcrys" && p.name == "CRYSTAL_FORM_TYPES")
        .unwrap();
    let Outcome::Value(Value::Object(pinned)) = &pin.outcome else {
        panic!("the pin is a map");
    };
    let mut ours: Vec<String> = CrystalFormType::ALL
        .iter()
        .map(ToString::to_string)
        .collect();
    ours.sort();
    assert_eq!(pinned.keys().cloned().collect::<Vec<_>>(), ours);
    for &t in CrystalFormType::ALL {
        let p = &pinned[&t.to_string()];
        assert_eq!(p["faces"], json!(t.faces()), "{t}");
        let printed: Eigensymmetry = p["eigensymmetry"].as_str().unwrap().parse().unwrap();
        assert_eq!(t.eigensymmetry(), printed, "{t}");
        let name = p["name"].as_str().unwrap().to_lowercase();
        let names: Vec<&str> = name
            .split(", or ")
            .flat_map(|x| x.split(" or "))
            .flat_map(|x| x.split(", "))
            .collect();
        assert_eq!(t.names(), names, "{t}");
    }
}

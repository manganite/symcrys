//! The kinds of crystal forms are those of symcrys: the `CRYSTAL_FORM_TYPES` pin with the names,
//! numbers of faces and eigensymmetries of the 47 kinds. symcrys gives an eigensymmetry as printed
//! text (`-62m`), the crate as the class it names (`Eigensymmetry::Class(CrystalClass::Bar6M2)`,
//! written `-6m2`), and the names as one text, the crate as a list (`tests/pins/DEVIATIONS.md`).
//! The pins of `crystalForms` are replayed by `api_pins.rs`.

mod common;

use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::{CrystalFormType, Eigensymmetry};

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

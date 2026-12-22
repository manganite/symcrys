//! The types of crystal forms are those of symcrys: the `CRYSTAL_FORM_TYPES` pin with the names,
//! numbers of faces and eigensymmetries of the 47 kinds. symcrys gives an eigensymmetry as printed
//! text (`-62m`), the crate as the class it names (`Eigensymmetry::Class(CrystalClass::Bar6M2)`,
//! written `-6m2`), the names as one text, the crate as a list, and the key of a type is its first
//! name with its words joined by `-` (`tetragonal-prism`), which the crate reads as the name.
//! The pins of `crystalForms` are replayed by `api_pins.rs`.

mod common;

use std::collections::HashMap;

use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys::crystal_classes::{CrystalFormType, Eigensymmetry};

#[test]
fn every_kind_of_crystal_form_is_that_of_symcrys() {
    let pin = api_pins()
        .into_iter()
        .find(|p| p.entry == "symcrys" && p.name == "CRYSTAL_FORM_TYPES")
        .unwrap();
    let Outcome::Value(Value::Object(pinned)) = &pin.outcome else {
        panic!("the pin is a map");
    };
    assert_eq!(pinned.len(), CrystalFormType::ALL.len());
    let pinned: HashMap<CrystalFormType, &Value> = pinned
        .iter()
        .map(|(key, p)| (key.parse().unwrap(), p))
        .collect();
    for t in CrystalFormType::ALL {
        let p = pinned[&t];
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

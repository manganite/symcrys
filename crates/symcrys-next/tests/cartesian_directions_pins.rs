//! A Cartesian direction on a setting of a magnetic point group gives what symcrys gives: every pin
//! of `siteSymmetry` with `{ cartesian }` of the entry point `symcrys/magnetic`, for the setting
//! chosen by index, at the pinned tolerance. The entry point `symcrys` is replayed by
//! `api_pins.rs`.

mod common;

use common::keys::find_group;
use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::{CartesianSiteSymmetry, Directions, Tolerance, Vector};

fn vector(v: &Value) -> Vector<f64, 3> {
    let a: Vec<f64> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect();
    Vector::new([a[0], a[1], a[2]])
}

fn site(s: &CartesianSiteSymmetry) -> Value {
    json!({
        "operations": s.operations,
        "direction": s.direction.components(),
        "multiplicity": s.multiplicity,
        "general": s.general,
    })
}

/// Whether a value agrees with a pinned one, numbers within the rounding to 12 decimals.
fn agree(got: &Value, pinned: &Value) -> bool {
    match (got, pinned) {
        (Value::Number(a), Value::Number(b)) => {
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= 1e-12
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| agree(x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| agree(v, w)))
        }
        _ => got == pinned,
    }
}

#[test]
fn every_pinned_cartesian_direction_of_a_magnetic_setting_is_that_of_symcrys() {
    let mut count = 0;
    for pin in api_pins() {
        let Some(args) = &pin.args else { continue };
        let Some(cartesian) = args.get(1).and_then(|a| a.get("cartesian")) else {
            continue;
        };
        if pin.entry != "symcrys/magnetic" || pin.name != "siteSymmetry" {
            continue;
        }
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!("{pin:?}: an error")
        };
        let options = &args[2];
        let index = usize::try_from(options["setting"].as_u64().unwrap()).unwrap();
        let tolerance =
            Tolerance::<Directions>::new(options["tolerance"].as_f64().unwrap()).unwrap();
        let key = args[0].as_str().unwrap();
        let v = vector(cartesian);
        let s = find_group(key).unwrap().setting(index).unwrap();
        let got = site(&s.site_symmetry_with(v, tolerance).unwrap());
        assert!(agree(&got, pinned), "{pin:?}: {got}");
        count += 1;
    }
    assert_eq!(count, 618);
}

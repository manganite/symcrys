//! The Wyckoff positions give what symcrys gives: every `wyckoffPositions` pin (the 50 settings of
//! the crystal classes) and every `wyckoffPosition` pin with `{ uvw }` or `{ hkl }`. The pins with
//! `{ cartesian }` need a lattice basis and are not compared here.

mod common;

use common::keys::class;
use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::analysis::WyckoffPosition;
use symcrys_next::lattice::{Hkl, Uvw};

fn record(p: &WyckoffPosition) -> Value {
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "millerIndices": p.miller_indices().to_string(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    })
}

fn triple(v: &Value) -> [i64; 3] {
    let a: Vec<i64> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_i64().unwrap())
        .collect();
    [a[0], a[1], a[2]]
}

#[test]
fn every_pinned_wyckoff_position_is_that_of_symcrys() {
    let (mut all, mut one) = (0, 0);
    for pin in api_pins().iter().filter(|p| p.entry == "symcrys") {
        let Some(args) = &pin.args else { continue };
        let Outcome::Value(pinned) = &pin.outcome else {
            continue;
        };
        match pin.name.as_str() {
            "wyckoffPositions" => {
                let index = usize::try_from(args[1]["setting"].as_u64().unwrap()).unwrap();
                let s = class(args[0].as_str().unwrap())
                    .unwrap()
                    .setting(index)
                    .unwrap();
                let got: Vec<Value> = s.wyckoff_positions().iter().map(record).collect();
                assert_eq!(json!(got), *pinned, "{args:?}");
                all += 1;
            }
            "wyckoffPosition" => {
                let input = args[1].as_object().unwrap();
                let (field, value) = input.iter().next().unwrap();
                let index = usize::try_from(args[2]["setting"].as_u64().unwrap()).unwrap();
                let s = class(args[0].as_str().unwrap())
                    .unwrap()
                    .setting(index)
                    .unwrap();
                let got = match field.as_str() {
                    "uvw" => s.wyckoff_position(Uvw(triple(value))).unwrap(),
                    "hkl" => s.wyckoff_position(Hkl(triple(value))).unwrap(),
                    _ => continue,
                };
                assert_eq!(record(got), *pinned, "{args:?}");
                one += 1;
            }
            _ => {}
        }
    }
    assert_eq!((all, one), (50, 100));
}

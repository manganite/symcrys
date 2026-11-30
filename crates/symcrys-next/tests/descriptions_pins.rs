//! The descriptions of the operations and the symmetry directions give what symcrys gives: every
//! pin of `describeOperations` and `symmetryDirections` of both point-group entry points (the
//! setting chosen by index or unique axis), and `LATTICE_SYMMETRY_DIRECTIONS`. Not compared here:
//! the Cartesian unit vectors of the axes and directions, which need a lattice basis.

mod common;

use common::keys::{class, find_group};
use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::analysis::{
    DirectionElements, OperationDescription, OperationKind, Sense, SymmetryPosition,
    lattice_symmetry_directions,
};
use symcrys_next::catalogue::CrystalSystem;
use symcrys_next::lattice::UniqueAxis;

fn description(d: &OperationDescription, magnetic: bool) -> Value {
    let kind = match d.kind {
        OperationKind::Identity => "identity",
        OperationKind::Inversion => "inversion",
        OperationKind::Rotation => "rotation",
        OperationKind::Rotoinversion => "rotoinversion",
        OperationKind::Reflection => "reflection",
    };
    let mut v = json!({ "kind": kind, "n": d.n });
    if let Some(axis) = d.axis {
        v["axis"] = json!({ "lattice": axis.0 });
    }
    if let Some(sense) = d.sense {
        v["sense"] = json!(if sense == Sense::Plus { "+" } else { "-" });
    }
    if magnetic {
        v["timeReversal"] = json!(d.reverses_time);
    }
    v
}

fn direction(e: &DirectionElements) -> Value {
    json!({
        "lattice": e.direction.0,
        "rotation": e.rotation,
        "rotoinversion": e.rotoinversion,
        "mirror": e.mirror,
    })
}

fn position(p: &SymmetryPosition) -> Value {
    let mut v = json!({
        "position": p.position,
        "directions": p.directions.iter().map(direction).collect::<Vec<_>>(),
    });
    if let Some(symbol) = p.symbol {
        v["symbol"] = json!(symbol);
    }
    v
}

/// A pinned value without its Cartesian vectors.
fn without_cartesian(mut v: Value) -> Value {
    match &mut v {
        Value::Object(map) => {
            map.remove("cartesian");
            for x in map.values_mut() {
                *x = without_cartesian(x.take());
            }
        }
        Value::Array(list) => {
            for x in list.iter_mut() {
                *x = without_cartesian(x.take());
            }
        }
        _ => {}
    }
    v
}

#[test]
fn every_pinned_description_and_symmetry_direction_is_that_of_symcrys() {
    let mut counts = std::collections::BTreeMap::<(String, String), usize>::new();
    for pin in api_pins() {
        let magnetic = match pin.entry.as_str() {
            "symcrys" => false,
            "symcrys/magnetic" => true,
            _ => continue,
        };
        if !matches!(
            pin.name.as_str(),
            "describeOperations" | "symmetryDirections"
        ) {
            continue;
        }
        let args = pin.args.as_ref().unwrap();
        let key = args[0].as_str().unwrap();
        let options = &args[1];
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!("{key}: an error")
        };
        let pinned = without_cartesian(pinned.clone());
        let unique = options
            .get("uniqueAxis")
            .and_then(Value::as_str)
            .map(|a| match a {
                "a" => UniqueAxis::A,
                "b" => UniqueAxis::B,
                "c" => UniqueAxis::C,
                other => panic!("no unique axis {other}"),
            });
        let index = options.get("setting").and_then(Value::as_u64);
        let got: Value = if magnetic {
            let g = find_group(key).unwrap();
            let s = match (index, unique) {
                (Some(i), _) => g.setting(usize::try_from(i).unwrap()).unwrap(),
                (None, Some(u)) => g.setting_with_unique_axis(u).unwrap(),
                _ => panic!("{key}: no setting"),
            };
            if pin.name == "describeOperations" {
                s.describe_operations()
                    .iter()
                    .map(|d| description(d, true))
                    .collect()
            } else {
                s.symmetry_directions().iter().map(position).collect()
            }
        } else {
            let c = class(key).unwrap();
            let s = match (index, unique) {
                (Some(i), _) => c.setting(usize::try_from(i).unwrap()).unwrap(),
                (None, Some(u)) => c.setting_with_unique_axis(u).unwrap(),
                _ => panic!("{key}: no setting"),
            };
            if pin.name == "describeOperations" {
                s.describe_operations()
                    .iter()
                    .map(|d| description(d, false))
                    .collect()
            } else {
                s.symmetry_directions().iter().map(position).collect()
            }
        };
        assert_eq!(got, pinned, "{} {} {key} {options}", pin.entry, pin.name);
        *counts
            .entry((pin.entry.clone(), pin.name.clone()))
            .or_default() += 1;
    }
    let n = |e: &str, name: &str| counts[&(e.to_string(), name.to_string())];
    assert_eq!(
        [
            n("symcrys", "describeOperations"),
            n("symcrys", "symmetryDirections")
        ],
        [50, 59]
    );
    assert_eq!(
        [
            n("symcrys/magnetic", "describeOperations"),
            n("symcrys/magnetic", "symmetryDirections")
        ],
        [206, 239]
    );
}

#[test]
fn the_lattice_symmetry_directions_are_those_of_symcrys() {
    for entry in ["symcrys", "symcrys/magnetic"] {
        let pin = api_pins()
            .into_iter()
            .find(|p| p.entry == entry && p.name == "LATTICE_SYMMETRY_DIRECTIONS")
            .unwrap();
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!()
        };
        for (family, system) in [
            ("triclinic", CrystalSystem::Triclinic),
            ("monoclinic", CrystalSystem::Monoclinic),
            ("orthorhombic", CrystalSystem::Orthorhombic),
            ("tetragonal", CrystalSystem::Tetragonal),
            ("hexagonal", CrystalSystem::Hexagonal),
            ("cubic", CrystalSystem::Cubic),
        ] {
            let got: Value = lattice_symmetry_directions(system)
                .iter()
                .map(|set| set.iter().map(|d| json!(d.0)).collect::<Vec<_>>())
                .collect();
            assert_eq!(got, pinned[family], "{family}");
        }
        assert_eq!(
            lattice_symmetry_directions(CrystalSystem::Trigonal),
            lattice_symmetry_directions(CrystalSystem::Hexagonal)
        );
    }
}

//! The descriptions of the operations and the symmetry directions of the magnetic point groups give
//! what symcrys gives: every pin of `describeOperations` and `symmetryDirections` of
//! `symcrys/magnetic` (the setting chosen by index or unique axis), and its
//! `LATTICE_SYMMETRY_DIRECTIONS`. Not compared here: the Cartesian unit vectors of the axes and
//! directions, which need a lattice basis. The entry point `symcrys` is replayed by `api_pins.rs`.

mod common;

use common::keys::find_group;
use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::{
    CrystalSystem, DirectionElements, OperationDescription, OperationKind, Sense, SymmetryPosition,
    UniqueAxis, lattice_symmetry_directions,
};

fn description(d: &OperationDescription) -> Value {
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
    v["timeReversal"] = json!(d.reverses_time);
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
fn every_pinned_description_and_symmetry_direction_of_a_magnetic_group_is_that_of_symcrys() {
    let mut counts = std::collections::BTreeMap::<(String, String), usize>::new();
    for pin in api_pins() {
        if pin.entry != "symcrys/magnetic" {
            continue;
        }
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
        let g = find_group(key).unwrap();
        let s = match (index, unique) {
            (Some(i), _) => g.setting(usize::try_from(i).unwrap()).unwrap(),
            (None, Some(u)) => g.setting_with_unique_axis(u).unwrap(),
            _ => panic!("{key}: no setting"),
        };
        let got: Value = if pin.name == "describeOperations" {
            s.describe_operations().iter().map(description).collect()
        } else {
            s.symmetry_directions().iter().map(position).collect()
        };
        assert_eq!(got, pinned, "{} {} {key} {options}", pin.entry, pin.name);
        *counts
            .entry((pin.entry.clone(), pin.name.clone()))
            .or_default() += 1;
    }
    let n = |e: &str, name: &str| counts[&(e.to_string(), name.to_string())];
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
    let pin = api_pins()
        .into_iter()
        .find(|p| p.entry == "symcrys/magnetic" && p.name == "LATTICE_SYMMETRY_DIRECTIONS")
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
}

#[test]
fn the_trigonal_and_the_hexagonal_system_have_the_same_lattice_symmetry_directions() {
    assert_eq!(
        lattice_symmetry_directions(CrystalSystem::Trigonal),
        lattice_symmetry_directions(CrystalSystem::Hexagonal)
    );
}

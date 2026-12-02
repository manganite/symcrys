//! The asymmetric units and the restrictions on the cells of the plane give what symcrys gives:
//! every pin of `asymmetricUnit` and `cellRestrictions` of the entry point `symcrys/plane` in
//! `api.pins.json`, and every pin of `asymmetricUnit` in `space_groups_itc_baseline.pins.json`.
//!
//! The crate gives typed and exact values (`tests/pins/DEVIATIONS.md`): the inequalities as
//! `Inequality<2>`, the vertices as rationals, the parameters of a cell as `CellParameter` and
//! `CellAngle`, written as ITA's symbols and read also by the names symcrys gives, and the fixed
//! angles as a list of pairs, where symcrys gives triples, numbers, strings and a record.

mod common;

use common::keys::plane_group;
use common::pins::{ApiPin, Outcome, api_pins, pin_file};
use std::str::FromStr;

use serde_json::{Value, json};
use symcrys_next::analysis::AsymmetricUnit;
use symcrys_next::catalogue::PlaneCrystalSystem;
use symcrys_next::lattice::{CellAngle, CellParameter};
use symcrys_next::math::Rational;

/// A number as the pins write it: an integer as an integer, any other value rounded to 12
/// decimals.
fn number(r: Rational) -> Value {
    if r.is_integer() {
        json!(r.numer())
    } else {
        json!((r.to_f64() * 1e12).round() / 1e12)
    }
}

/// The record symcrys gives for an asymmetric unit.
fn unit_record(unit: &AsymmetricUnit<2>) -> Value {
    json!({
        "inequalities": unit
            .inequalities()
            .iter()
            .map(|e| json!([e.coefficients[0], e.coefficients[1], e.bound]))
            .collect::<Vec<_>>(),
        "vertices": unit
            .vertices()
            .iter()
            .map(|v| json!([number(v[0]), number(v[1])]))
            .collect::<Vec<_>>(),
        "edges": unit.edges(),
    })
}

/// The names in a pin, read as the crate reads them: symcrys writes the angles by their names
/// (`gamma`), which the crate reads besides ITA's symbols that it writes (`γ`).
fn read<T>(names: &Value) -> Vec<T>
where
    T: FromStr + ToString + PartialEq + std::fmt::Debug,
    T::Err: std::fmt::Debug,
{
    names
        .as_array()
        .expect("a list of names")
        .iter()
        .map(|n| {
            let name = n.as_str().expect("a name");
            let t: T = name.parse().unwrap();
            let written = t.to_string();
            assert_eq!(written.parse::<T>().unwrap(), t, "{name}");
            if name == "gamma" {
                assert_eq!(written, "γ");
            }
            t
        })
        .collect()
}

fn system(name: &str) -> PlaneCrystalSystem {
    match name {
        "oblique" => PlaneCrystalSystem::Oblique,
        "rectangular" => PlaneCrystalSystem::Rectangular,
        "square" => PlaneCrystalSystem::Square,
        "hexagonal" => PlaneCrystalSystem::Hexagonal,
        _ => panic!("no crystal system of the plane {name}"),
    }
}

fn value(pin: &ApiPin) -> &Value {
    match &pin.outcome {
        Outcome::Value(v) => v,
        Outcome::Error { message, .. } => panic!("{} {:?}: {message}", pin.name, pin.args),
    }
}

fn argument(pin: &ApiPin) -> &str {
    pin.args.as_ref().expect("arguments")[0]
        .as_str()
        .expect("a key")
}

#[test]
fn every_pinned_asymmetric_unit_gives_what_symcrys_gives() {
    let mut compared = 0;
    for pin in api_pins() {
        if pin.entry != "symcrys/plane" || pin.name != "asymmetricUnit" {
            continue;
        }
        let g = plane_group(argument(&pin)).expect("a plane group");
        let got = unit_record(g.default_setting().asymmetric_unit());
        assert_eq!(&got, value(&pin), "{g:?}");
        compared += 1;
    }
    assert_eq!(compared, 17);
}

#[test]
fn every_asymmetric_unit_in_the_itc_baseline_gives_what_symcrys_gives() {
    let mut compared = 0;
    for pin in &pin_file("space_groups_itc_baseline.pins.json").pins {
        let id = pin["id"].as_str().expect("an id");
        let Some(symbol) = id.strip_suffix(": asymmetricUnit") else {
            continue;
        };
        let g = plane_group(symbol).expect("a plane group");
        assert_eq!(
            unit_record(g.default_setting().asymmetric_unit()),
            pin["value"],
            "{id}"
        );
        compared += 1;
    }
    assert_eq!(compared, 17);
}

#[test]
fn every_pinned_restriction_on_a_cell_of_the_plane_gives_what_symcrys_gives() {
    let mut compared = 0;
    for pin in api_pins() {
        if pin.entry != "symcrys/plane" || pin.name != "cellRestrictions" {
            continue;
        }
        let s = system(argument(&pin));
        let r = s.cell_restrictions();
        let pinned = value(&pin);
        let keys: Vec<&String> = pinned.as_object().expect("a record").keys().collect();
        assert_eq!(keys, ["angles", "equal", "nonAcute", "parameters"], "{s:?}");
        assert_eq!(
            r.parameters,
            read::<CellParameter>(&pinned["parameters"]),
            "{s:?}"
        );
        let equal: Vec<Vec<CellParameter>> = pinned["equal"]
            .as_array()
            .expect("a list of sets")
            .iter()
            .map(read)
            .collect();
        assert_eq!(r.equal, equal, "{s:?}");
        let angles: Vec<(CellAngle, f64)> = pinned["angles"]
            .as_object()
            .expect("a record of angles")
            .iter()
            .map(|(name, degrees)| (name.parse().unwrap(), degrees.as_f64().unwrap()))
            .collect();
        assert_eq!(r.fixed_angles, angles, "{s:?}");
        assert_eq!(r.non_acute, read::<CellAngle>(&pinned["nonAcute"]), "{s:?}");
        compared += 1;
    }
    assert_eq!(compared, 4);
}

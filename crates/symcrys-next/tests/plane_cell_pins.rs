//! The asymmetric units and the restrictions on the cells of the plane give what symcrys gives:
//! every pin of `asymmetricUnit` and `cellRestrictions` of the entry point `symcrys/plane` in
//! `api.pins.json`, and every pin of `asymmetricUnit` in `space_groups_itc_baseline.pins.json`.
//!
//! The crate gives typed and exact values (`tests/pins/DEVIATIONS.md`): the inequalities as
//! `Inequality<2>`, the vertices as rationals, the parameters of a cell as `CellParameter` and
//! `CellAngle`, and
//! the fixed angles as a list of pairs, where symcrys gives triples, numbers, strings and a record.

mod common;

use common::keys::plane_group;
use common::pins::{ApiPin, Outcome, api_pins, pin_file};
use serde_json::{Value, json};
use symcrys_next::analysis::AsymmetricUnit;
use symcrys_next::catalogue::PlaneCrystalSystem;
use symcrys_next::lattice::{CellAngle, CellParameter, CellRestrictions};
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

fn name(p: CellParameter) -> &'static str {
    match p {
        CellParameter::A => "a",
        CellParameter::B => "b",
        CellParameter::Gamma => "gamma",
        other => panic!("no parameter of a cell of the plane is {other:?}"),
    }
}

/// The record symcrys gives for the restrictions on a cell of the plane.
fn restrictions_record(r: &CellRestrictions) -> Value {
    let names = |list: &[CellParameter]| list.iter().map(|&p| name(p)).collect::<Vec<_>>();
    let angle_names = |list: &[CellAngle]| list.iter().map(|&a| name(a.into())).collect::<Vec<_>>();
    let angles: serde_json::Map<String, Value> = r
        .fixed_angles
        .iter()
        .map(|&(p, degrees)| {
            assert_eq!(degrees.fract(), 0.0, "{p:?}");
            // A whole number of degrees, as the pins write it.
            #[allow(clippy::cast_possible_truncation)]
            let whole = degrees as i64;
            (name(p.into()).to_string(), json!(whole))
        })
        .collect();
    json!({
        "parameters": names(&r.parameters),
        "equal": r.equal.iter().map(|set| names(set)).collect::<Vec<_>>(),
        "angles": angles,
        "nonAcute": angle_names(&r.non_acute),
    })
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
        assert_eq!(
            &restrictions_record(&s.cell_restrictions()),
            value(&pin),
            "{s:?}"
        );
        compared += 1;
    }
    assert_eq!(compared, 4);
}

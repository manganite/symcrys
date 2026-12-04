//! The asymmetric units of the plane groups give what symcrys gives: every pin of
//! `asymmetricUnit` in `space_groups_itc_baseline.pins.json`. The pins of the entry point
//! `symcrys/plane` of `api.pins.json` are replayed by `api_pins.rs`.
//!
//! The crate gives typed and exact values (`tests/pins/DEVIATIONS.md`): the inequalities as
//! `Inequality<2>`, the vertices as rationals, where symcrys gives triples and numbers.

mod common;

use common::keys::plane_group;
use common::pins::pin_file;

use serde_json::{Value, json};
use symcrys_next::{AsymmetricUnit, Rational};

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

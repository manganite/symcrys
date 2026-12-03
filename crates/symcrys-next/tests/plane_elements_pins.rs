//! The symmetry elements of the plane groups give what symcrys gives: every pin of
//! `symmetryElements` of the entry point `symcrys/plane` in `api.pins.json`, without a box and
//! with one, and the pins of `symmetryElements` in `space_groups_itc_baseline.pins.json`, which
//! ask for the elements in the box [0, 1]².
//!
//! The crate gives typed and exact values (`tests/pins/DEVIATIONS.md`): a line is located by a
//! coordinate doublet, whose constant is symcrys's `point` and whose column is its `direction`;
//! the glide vector of a mirror line is none, where symcrys gives (0, 0); the normal is a `Uvw<2>`,
//! where symcrys gives the record `{ lattice }`. They are written here as symcrys writes them.

mod common;

use std::collections::BTreeMap;

use common::keys::plane_group;
use common::pins::{Outcome, api_pins, pin_file};
use common::plane::numbers;
use serde_json::{Value, json};
use symcrys_next::CatalogueKey;
use symcrys_next::plane::PlaneGroup;
use symcrys_next::plane::{LineKind, PlaneSymmetryElements};
use symcrys_next::{Rational, Vector};

fn record(elements: &PlaneSymmetryElements) -> Value {
    json!({
        "rotationPoints": elements
            .rotation_points
            .iter()
            .map(|p| json!({ "n": p.n, "point": numbers(&p.point) }))
            .collect::<Vec<_>>(),
        "lines": elements
            .lines
            .iter()
            .map(|l| json!({
                "kind": if l.kind == LineKind::Mirror { "mirror" } else { "glide" },
                "direction": l.direction().0,
                "axis": { "lattice": l.normal.0 },
                "glide": numbers(&l.glide.unwrap_or(Vector::zero())),
                "point": numbers(&l.point()),
            }))
            .collect::<Vec<_>>(),
    })
}

/// A corner of a box of the pins, integers.
fn corner(v: &Value) -> Vector<Rational, 2> {
    Vector::new(
        [0, 1].map(|i| Rational::integer(v[i].as_i64().expect("an integer corner")).unwrap()),
    )
}

#[test]
fn every_pinned_symmetry_element_gives_what_symcrys_gives() {
    let mut compared = BTreeMap::<&str, usize>::new();
    for pin in api_pins() {
        if pin.entry != "symcrys/plane" || pin.name != "symmetryElements" {
            continue;
        }
        let args = pin.args.as_ref().expect("arguments");
        let group = plane_group(args[0].as_str().expect("a key")).expect("a plane group");
        let setting = group.default_setting();
        let (got, kind) = match args.get(1).and_then(|o| o.get("box")) {
            None => (record(setting.symmetry_elements()), "modulo the lattice"),
            Some(b) => (
                record(
                    &setting
                        .symmetry_elements_in(corner(&b[0]), corner(&b[1]))
                        .unwrap(),
                ),
                "in a box",
            ),
        };
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!("{args:?}: a pinned error")
        };
        assert_eq!(&got, pinned, "{args:?}");
        *compared.entry(kind).or_default() += 1;
    }
    assert_eq!(
        compared.get("modulo the lattice"),
        Some(&PlaneGroup::ALL.len())
    );
    assert_eq!(compared.get("in a box"), Some(&PlaneGroup::ALL.len()));
}

#[test]
fn every_symmetry_element_in_the_itc_baseline_gives_what_symcrys_gives() {
    let mut compared = 0;
    for pin in &pin_file("space_groups_itc_baseline.pins.json").pins {
        let id = pin["id"].as_str().expect("an id");
        let Some(key) = id.strip_suffix(": symmetryElements") else {
            continue;
        };
        let group = plane_group(key).unwrap_or_else(|| panic!("no plane group {key}"));
        // The baseline asks for the elements in the box [0, 1]².
        let one = Vector::new([Rational::integer(1).unwrap(); 2]);
        let elements = group
            .default_setting()
            .symmetry_elements_in(Vector::zero(), one)
            .unwrap();
        assert_eq!(record(&elements), pin["value"], "{id}");
        compared += 1;
    }
    assert_eq!(compared, PlaneGroup::ALL.len());
}

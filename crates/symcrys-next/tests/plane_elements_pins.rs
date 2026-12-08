//! The symmetry elements of the plane groups give what symcrys gives: every pin of
//! `symmetryElements` in `space_groups_itc_baseline.pins.json`, which ask for the elements in the
//! box [0, 1]². The pins of the entry point `symcrys/plane` of `api.pins.json` are replayed by
//! `api_pins.rs`.
//!
//! The crate gives typed and exact values: one list of elements, the rotation points those located
//! at a point and the lines those located at a line, by a coordinate doublet whose constant is
//! symcrys's `point` and whose column is its `direction`; the glide vector of a mirror line is none,
//! where symcrys gives (0, 0); the normal is the `Uvw<2>` axis of the reflection, where symcrys
//! gives the record `{ lattice }`. They are written here as symcrys writes them.

mod common;

use common::keys::plane_group;
use common::pins::pin_file;
use common::plane::numbers;
use serde_json::{Value, json};
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::{CatalogueKey, Rational, SymmetryElement, SymmetryElementKind, Vector};

/// The direction of a line, the non-zero column of its location.
fn direction(e: &SymmetryElement<2>) -> [i64; 2] {
    let rows = e.location.linear.rows();
    let column = usize::from(rows[0][0] == 0 && rows[1][0] == 0);
    [rows[0][column], rows[1][column]]
}

fn record(elements: &[SymmetryElement<2>]) -> Value {
    json!({
        "rotationPoints": elements
            .iter()
            .filter(|e| e.dimension() == 0)
            .map(|p| json!({ "n": p.n, "point": numbers(&p.location.constant) }))
            .collect::<Vec<_>>(),
        "lines": elements
            .iter()
            .filter(|e| e.dimension() == 1)
            .map(|l| json!({
                "kind": if l.kind == SymmetryElementKind::Mirror { "mirror" } else { "glide" },
                "direction": direction(l),
                "axis": { "lattice": l.axis.expect("a line has its normal").0 },
                "glide": numbers(&l.intrinsic_translation.unwrap_or(Vector::zero())),
                "point": numbers(&l.location.constant),
            }))
            .collect::<Vec<_>>(),
    })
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

#[test]
fn an_element_just_outside_a_box_is_not_listed() {
    // The box [0, 0.4999999999999]² of p2, its corner read as the fraction it is: of the twofold
    // points 0,0, 1/2,0, 0,1/2 and 1/2,1/2 only the origin lies in it, where symcrys lists all
    // four, comparing within a small epsilon (tests/pins/DEVIATIONS.md).
    let corner = Rational::from_f64(0.5 - 1e-13).unwrap();
    let elements = PlaneGroup::P2
        .default_setting()
        .symmetry_elements_in(Vector::zero(), Vector::new([corner; 2]))
        .unwrap();
    let points: Vec<_> = elements.iter().map(|p| p.location.constant).collect();
    assert_eq!(points, [Vector::zero()]);
}

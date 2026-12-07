//! The points of the plane groups give what symcrys gives: every pin of `siteSymmetry`, `orbit`
//! and `wyckoffPosition` with a point and of `wyckoffPositions` of a plane group in
//! `space_groups_itc_baseline.pins.json`. The pins of the entry point `symcrys/plane` of
//! `api.pins.json` are replayed by `api_pins.rs`.
//!
//! The crate gives typed values where symcrys gives text and numbers: each is written here as
//! symcrys writes it, coordinates in their text form. The site symmetry carries besides the lattice
//! translations of its operations, which symcrys does not give; the test checks that they make each
//! operation fix the point. The pinned numbers are rounded to 12 decimals and compared within that.

mod common;

use std::collections::BTreeMap;

use common::keys::plane_group;
use common::pins::pin_file;
use serde_json::{Value, json};
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::{
    AffineOrbitEntry, AffineSiteSymmetry, AffineWyckoffPosition, Points, Setting, Tolerance, Vector,
};

fn position_record(p: &AffineWyckoffPosition<2>) -> Value {
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    })
}

/// The site symmetry as symcrys writes it, after checking that the operations with their lattice
/// translations fix the point.
fn site_record(
    setting: Setting<PlaneGroup>,
    site: &AffineSiteSymmetry<2, Vector<f64, 2>>,
) -> Value {
    for (&i, t) in site.operations.iter().zip(&site.translations) {
        let image = setting.operations()[i].point_f64(&site.point).unwrap();
        for k in 0..2 {
            #[allow(clippy::cast_precision_loss)]
            let shifted = image[k] + t[k] as f64;
            assert!((shifted - site.point[k]).abs() < 1e-12, "{site:?}");
        }
    }
    json!({
        "operations": site.operations,
        "point": site.point.components(),
        "multiplicity": site.multiplicity,
        "general": site.general,
    })
}

fn orbit_record(orbit: &[AffineOrbitEntry<Vector<f64, 2>>]) -> Value {
    orbit
        .iter()
        .map(|e| json!({ "point": e.image.components(), "operations": e.operations }))
        .collect()
}

/// Whether two values agree, numbers within the rounding of the pins to 12 decimals.
fn close(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-11
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| close(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| close(v, w)))
        }
        _ => a == b,
    }
}

/// The answer of the crate to a question about a point: `siteSymmetry`, `orbit` or
/// `wyckoffPosition` of a plane group, with a tolerance or the default.
fn answer(name: &str, group: PlaneGroup, point: [f64; 2], tolerance: Option<f64>) -> Value {
    let setting = group.default_setting();
    let point = Vector::new(point);
    let tolerance =
        tolerance.map_or_else(Tolerance::default, |t| Tolerance::<Points>::new(t).unwrap());
    match name {
        "siteSymmetry" => site_record(
            setting,
            &setting.site_symmetry_with(point, tolerance).unwrap(),
        ),
        "orbit" => orbit_record(&setting.orbit_with(point, tolerance).unwrap()),
        "wyckoffPosition" => {
            position_record(setting.wyckoff_position_with(point, tolerance).unwrap())
        }
        _ => panic!("no question {name} of a point"),
    }
}

/// A question of the baseline about a point, `siteSymmetry (0.3,0.6) tolerance 0.005`: its name,
/// the point and the tolerance.
fn point_question(question: &str) -> Option<(&str, [f64; 2], Option<f64>)> {
    let (name, rest) = question.split_once(" (")?;
    let (point, rest) = rest.split_once(')')?;
    let (x, y) = point.split_once(',')?;
    let tolerance = rest.strip_prefix(" tolerance ").map(|t| t.parse().unwrap());
    Some((name, [x.parse().unwrap(), y.parse().unwrap()], tolerance))
}

#[test]
fn every_pinned_point_of_the_itc_baseline_gives_what_symcrys_gives() {
    let mut compared = BTreeMap::<String, usize>::new();
    for pin in &pin_file("space_groups_itc_baseline.pins.json").pins {
        let id = pin["id"].as_str().expect("an id");
        let (key, question) = id.split_once(": ").expect("an id names its question");
        let Some(group) = plane_group(key) else {
            continue;
        };
        let got = if question == "wyckoffPositions" {
            group
                .default_setting()
                .wyckoff_positions()
                .iter()
                .map(position_record)
                .collect()
        } else if let Some((name, point, tolerance)) = point_question(question) {
            answer(name, group, point, tolerance)
        } else {
            continue;
        };
        assert!(close(&got, &pin["value"]), "{id}\n{got}\n{}", pin["value"]);
        let name = question.split_once(' ').map_or(question, |(n, _)| n);
        *compared.entry(name.to_string()).or_default() += 1;
    }
    // Per group 8 points at the default tolerance and 8 at two tolerances each (no orbit).
    let expected: BTreeMap<String, usize> = [
        ("orbit", 17 * 8),
        ("siteSymmetry", 17 * 24),
        ("wyckoffPosition", 17 * 24),
        ("wyckoffPositions", 17),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(compared, expected);
}

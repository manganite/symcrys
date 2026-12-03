//! The points of the plane groups give what symcrys gives: every pin of the entry point
//! `symcrys/plane` of `api.pins.json` for `siteSymmetry`, `orbit` and `wyckoffPosition` with a
//! `{ point }` and for `wyckoffPositions` of a plane group, and the pins of the same calls in
//! `space_groups_itc_baseline.pins.json`.
//!
//! The crate gives typed values where symcrys gives text and numbers (`tests/pins/DEVIATIONS.md`):
//! each is written here as symcrys writes it, coordinates in their text form. The site symmetry
//! carries besides the lattice translations of its operations, which symcrys does not give; the
//! test checks that they make each operation fix the point. The pinned numbers are rounded to 12
//! decimals and compared within that. One pinned point lies on the boundary of its tolerance, where
//! the crate, deciding exactly, differs from symcrys (`tests/pins/DEVIATIONS.md`).

mod common;

use std::collections::BTreeMap;

use common::keys::plane_group;
use common::pins::{Outcome, api_pins, pin_file};
use serde_json::{Value, json};
use symcrys_next::OrbitEntry;
use symcrys_next::Setting;
use symcrys_next::Vector;
use symcrys_next::plane::PlaneGroup;
use symcrys_next::plane::{AffineSiteSymmetry, AffineWyckoffPosition};
use symcrys_next::{Points, Tolerance};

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

fn orbit_record(orbit: &[OrbitEntry<Vector<f64, 2>>]) -> Value {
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

fn pair(v: &Value) -> [f64; 2] {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]
}

/// The one pinned point on the boundary of its tolerance (`tests/pins/DEVIATIONS.md`): in `p4gm`,
/// at the tolerance 10⁻⁵, the point 0.50008,0.00006 lies within 10⁻⁵ of the mirror line x,x+1/2
/// for the binary numbers given, by about 10⁻¹⁷, which the crate decides exactly; symcrys,
/// measuring in doubles, puts it outside, in the general position.
const ON_THE_BOUNDARY: [f64; 2] = [0.50008, 0.00006];

/// The answer at the boundary: on the line, in the position c of multiplicity 4, where symcrys
/// gives the general position.
fn on_the_boundary(name: &str, got: &Value, pinned: &Value) {
    assert!(
        !close(got, pinned),
        "{name}: symcrys's answer at the boundary"
    );
    match name {
        "siteSymmetry" => {
            assert_eq!(got["multiplicity"], 4);
            assert_eq!(pinned["multiplicity"], 8);
        }
        "wyckoffPosition" => {
            assert_eq!(got["letter"], "c");
            assert_eq!(pinned["letter"], "d");
        }
        "orbit" => {
            assert_eq!(got.as_array().map(Vec::len), Some(4));
            assert_eq!(pinned.as_array().map(Vec::len), Some(8));
        }
        _ => panic!("no question {name} at the boundary"),
    }
}

#[test]
fn every_pinned_point_of_a_plane_group_gives_what_symcrys_gives() {
    let mut compared = BTreeMap::<String, usize>::new();
    for pin in api_pins().iter().filter(|p| p.entry == "symcrys/plane") {
        let Some(args) = &pin.args else { continue };
        let Some(group) = args.first().and_then(Value::as_str).and_then(plane_group) else {
            continue;
        };
        let got = match pin.name.as_str() {
            "wyckoffPositions" => group
                .default_setting()
                .wyckoff_positions()
                .iter()
                .map(position_record)
                .collect(),
            "siteSymmetry" | "orbit" | "wyckoffPosition" => {
                let point = pair(&args[1]["point"]);
                let tolerance = args.get(2).and_then(|o| o["tolerance"].as_f64());
                answer(&pin.name, group, point, tolerance)
            }
            _ => continue,
        };
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!("{} {args:?}: a pinned error", pin.name)
        };
        if group == PlaneGroup::P4gm
            && args
                .get(1)
                .is_some_and(|a| a["point"] == json!(ON_THE_BOUNDARY))
            && args
                .get(2)
                .is_some_and(|o| o["tolerance"].as_f64() == Some(1e-5))
        {
            on_the_boundary(&pin.name, &got, pinned);
            *compared.entry(pin.name.clone()).or_default() += 1;
            continue;
        }
        assert!(
            close(&got, pinned),
            "{} {args:?}\n{got}\n{pinned}",
            pin.name
        );
        *compared.entry(pin.name.clone()).or_default() += 1;
    }
    let expected: BTreeMap<String, usize> = [
        ("orbit", 85),
        ("siteSymmetry", 85),
        ("wyckoffPosition", 85),
        ("wyckoffPositions", 17),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(compared, expected);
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

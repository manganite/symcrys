//! The Wyckoff distances of the plane groups give what symcrys gives: every pin of
//! `wyckoffDistances` of the entry point `symcrys/plane` in `api.pins.json`, per coordinate and in
//! the metric of a basis.
//!
//! The crate gives typed values (`tests/pins/DEVIATIONS.md`): each distance with its Wyckoff
//! position, written here as symcrys writes it. The pinned numbers are rounded to 12 decimals and
//! compared within that. The one pinned error, a basis too oblique to be reduced in doubles, has an
//! answer in the crate, which reduces it exactly; the test checks that answer, derived by hand, and
//! the deviation is recorded. Where two points of a position
//! are equally near, the crate names the least (four pins), symcrys another.

mod common;

use common::keys::plane_group;
use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::analysis::{WyckoffDistance, WyckoffDistanceOptions};
use symcrys_next::lattice::Lattice;
use symcrys_next::math::{Matrix, Vector};

fn record(d: &WyckoffDistance<Vector<f64, 2>, f64>) -> Value {
    let p = d.position;
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
        "point": d.point.components(),
        "distance": d.distance,
    })
}

/// Whether two values agree, numbers within the rounding of the pins to 12 decimals.
fn close(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            (x - y).abs() < 1e-11 * x.abs().max(1.0)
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

fn pair(v: &Value) -> [f64; 2] {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]
}

/// The pins at the point 0.5,0 where two points of a position are equally near: the key, the
/// position, and the least of the points, which the crate names.
const TIES: [(&str, &str, [f64; 2]); 4] = [
    ("p4mm", "f", [0.25, 0.25]),
    ("p31m", "b", [1.0 / 3.0, 2.0 / 3.0]),
    ("p6", "b", [1.0 / 3.0, 2.0 / 3.0]),
    ("p6mm", "b", [1.0 / 3.0, 2.0 / 3.0]),
];

#[test]
fn every_pinned_wyckoff_distance_gives_what_symcrys_gives() {
    let mut compared = 0;
    let mut deviations = 0;
    let mut ties = 0;
    for pin in api_pins() {
        if pin.entry != "symcrys/plane" || pin.name != "wyckoffDistances" {
            continue;
        }
        let args = pin.args.as_ref().expect("arguments");
        let group = plane_group(args[0].as_str().unwrap()).expect("a plane group");
        let setting = group.default_setting();
        let point = Vector::new(pair(&args[1]["point"]));
        let mut options = WyckoffDistanceOptions::default();
        if let Some(b) = args.get(2).and_then(|o| o.get("basis")) {
            let basis = Matrix::new([pair(&b[0]), pair(&b[1])]);
            options = options.basis(Lattice::new(basis).unwrap());
        }
        let got = setting.wyckoff_distances_with(point, &options);
        match &pin.outcome {
            Outcome::Value(pinned) => {
                let mut got: Value = got.unwrap().iter().map(record).collect();
                // Equally near points: the crate names the least, symcrys one decided by the order
                // of its loops and by rounding. The distance agrees; the point is checked here.
                if let Some(&(_, letter, point)) = TIES
                    .iter()
                    .find(|(key, _, _)| args[0] == *key && args[1]["point"] == json!([0.5, 0]))
                {
                    let entry = got
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|e| e["letter"] == letter)
                        .expect("the tied position");
                    assert!(close(&entry["point"], &json!(point)), "{args:?} {entry}");
                    let pinned_entry = pinned
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|e| e["letter"] == letter)
                        .unwrap();
                    entry["point"] = pinned_entry["point"].clone();
                    ties += 1;
                }
                assert!(close(&got, pinned), "{args:?}\n{got}\n{pinned}");
                compared += 1;
            }
            Outcome::Error { message, .. } => {
                // A basis too oblique for doubles, a = (10⁻¹⁰, 0), b = (10⁶, 10⁶): the crate
                // reduces it exactly. The short edge a cancels the first Cartesian component of
                // B·(q − x), so the distance to a twofold point is 10⁶ times that of the y.
                assert!(message.contains("too oblique"), "{message}");
                let euclidean: Vec<(char, f64)> = got
                    .unwrap()
                    .iter()
                    .map(|d| (d.position.letter(), d.distance))
                    .collect();
                assert_eq!(
                    euclidean,
                    [('e', 0.0), ('d', 3e5), ('c', 2e5), ('b', 3e5), ('a', 2e5)],
                    "{args:?}"
                );
                deviations += 1;
            }
        }
    }
    assert_eq!((compared, deviations, ties), (69, 1, 4));
}

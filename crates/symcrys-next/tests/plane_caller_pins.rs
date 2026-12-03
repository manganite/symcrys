//! The operations of a caller of the plane give what symcrys gives: every pin of the entry point
//! `symcrys/plane` of `api.pins.json` for `siteSymmetryOf`, `orbitOf`, `planeGroupOf`,
//! `pointGroupOf` and `describeOperationsOf`, and the pins of `describeOperationsOf` in
//! `space_groups_itc_baseline.pins.json`.
//!
//! The crate takes exact operations (`tests/pins/DEVIATIONS.md`): the translations of the pins,
//! written as decimals, are read here as the fractions of denominator at most 12 they are. Every
//! pinned list is a whole group, so the indices of the crate are those of the list. The site
//! symmetry of a point carries besides the lattice translations of its operations, which symcrys
//! does not give; the test checks that they make each operation fix the point. The pinned numbers
//! are rounded to 12 decimals and compared within that.

mod common;

use std::collections::BTreeMap;

use common::keys::plane_group;
use common::pins::{Outcome, api_pins, pin_file};
use common::plane::record;
use serde_json::{Value, json};
use symcrys_next::CatalogueKey;
use symcrys_next::plane::AffineGroup;
use symcrys_next::plane::AffineSiteSymmetry;
use symcrys_next::plane::PlaneGroup;
use symcrys_next::{AffineOp, NonMagnetic};
use symcrys_next::{Hkl, Uvw};
use symcrys_next::{Matrix, Rational, Vector};
use symcrys_next::{OrbitEntry, SiteSymmetry};

/// A translation component of a pin, a decimal, as the fraction of denominator at most 12 it is.
fn fraction(x: f64) -> Rational {
    for d in 1..=12_i32 {
        let n = x * f64::from(d);
        if (n - n.round()).abs() < 1e-9 {
            #[allow(clippy::cast_possible_truncation)]
            return Rational::new(n.round() as i64, i64::from(d)).unwrap();
        }
    }
    panic!("{x} is no fraction of denominator at most 12")
}

fn integer(v: &Value) -> i64 {
    v.as_i64().expect("an integer")
}

fn operations(list: &Value) -> Vec<AffineOp<2>> {
    list.as_array()
        .expect("a list of operations")
        .iter()
        .map(|op| {
            let m = &op["matrix"];
            let w = [0, 1].map(|i| [0, 1].map(|j| integer(&m[i][j])));
            let t = [0, 1].map(|i| fraction(op["translation"][i].as_f64().unwrap()));
            AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
        })
        .collect()
}

fn pair(v: &Value) -> [i64; 2] {
    [integer(&v[0]), integer(&v[1])]
}

fn site_record(group: &AffineGroup<2>, site: &AffineSiteSymmetry<2, Vector<f64, 2>>) -> Value {
    for (&i, t) in site.operations.iter().zip(&site.translations) {
        let image = group.reduced_operations()[i]
            .point_f64(&site.point)
            .unwrap();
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

fn direction_site_record(site: &SiteSymmetry) -> Value {
    json!({
        "operations": site.operations,
        "multiplicity": site.multiplicity,
        "general": site.general,
    })
}

fn orbit_record<T>(field: &str, orbit: &[OrbitEntry<T>], value: impl Fn(&T) -> Value) -> Value {
    orbit
        .iter()
        .map(|e| json!({ field: value(&e.image), "operations": e.operations }))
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

/// The answer of the crate to a question about a site under a list of operations.
fn site_answer(name: &str, group: &AffineGroup<2>, input: &Value) -> Value {
    let (field, v) = input
        .as_object()
        .and_then(|o| o.iter().next())
        .expect("a site");
    match (name, field.as_str()) {
        ("siteSymmetryOf", "point") => {
            let p = Vector::new([v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]);
            site_record(group, &group.site_symmetry(p).unwrap())
        }
        ("orbitOf", "point") => {
            let p = Vector::new([v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]);
            orbit_record("point", &group.orbit(p).unwrap(), |x| json!(x.components()))
        }
        ("siteSymmetryOf", "uv") => {
            direction_site_record(&group.site_symmetry(Uvw(pair(v))).unwrap())
        }
        ("siteSymmetryOf", "hk") => {
            direction_site_record(&group.site_symmetry(Hkl(pair(v))).unwrap())
        }
        ("orbitOf", "uv") => {
            orbit_record("uv", &group.orbit(Uvw(pair(v))).unwrap(), |d| json!(d.0))
        }
        ("orbitOf", "hk") => {
            orbit_record("hk", &group.orbit(Hkl(pair(v))).unwrap(), |d| json!(d.0))
        }
        _ => panic!("no question {name} of a {field}"),
    }
}

#[test]
fn every_pinned_list_of_operations_of_the_plane_gives_what_symcrys_gives() {
    let mut compared = BTreeMap::<String, usize>::new();
    for pin in api_pins().iter().filter(|p| p.entry == "symcrys/plane") {
        let names = [
            "siteSymmetryOf",
            "orbitOf",
            "planeGroupOf",
            "pointGroupOf",
            "describeOperationsOf",
        ];
        if !names.contains(&pin.name.as_str()) {
            continue;
        }
        let args = pin.args.as_ref().expect("arguments");
        let ops = operations(&args[0]);
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!("{} {args:?}: a pinned error", pin.name)
        };
        let got = if pin.name == "describeOperationsOf" {
            ops.iter()
                .map(|op| record(&op.describe().unwrap()))
                .collect()
        } else {
            let group = AffineGroup::new(&ops).unwrap();
            match pin.name.as_str() {
                "planeGroupOf" => {
                    let found = group.plane_group().unwrap();
                    let mut v = json!({ "key": found.key().to_string() });
                    if let Some(s) = found.setting() {
                        v["setting"] = json!(s.index());
                    }
                    v
                }
                "pointGroupOf" => {
                    let found = group.point_group();
                    let mut v = json!({ "key": found.key().to_string() });
                    if let Some(s) = found.setting() {
                        v["setting"] = json!(s.index());
                    }
                    v
                }
                name => {
                    assert!(
                        group.is_complete(),
                        "{name} {args:?}: a pinned list is a group"
                    );
                    site_answer(name, &group, &args[1])
                }
            }
        };
        assert!(
            close(&got, pinned),
            "{} {args:?}\n{got}\n{pinned}",
            pin.name
        );
        *compared.entry(pin.name.clone()).or_default() += 1;
    }
    let expected: BTreeMap<String, usize> = [
        ("describeOperationsOf", 17),
        ("orbitOf", 62),
        ("planeGroupOf", 34),
        ("pointGroupOf", 17),
        ("siteSymmetryOf", 62),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(compared, expected);
}

#[test]
fn every_description_of_a_list_in_the_itc_baseline_gives_what_symcrys_gives() {
    let mut compared = 0;
    for pin in &pin_file("space_groups_itc_baseline.pins.json").pins {
        let id = pin["id"].as_str().expect("an id");
        let Some(key) = id.strip_suffix(": describeOperationsOf(operations)") else {
            continue;
        };
        let group: PlaneGroup = plane_group(key).unwrap_or_else(|| panic!("no plane group {key}"));
        let got: Value = group
            .default_setting()
            .operations()
            .iter()
            .map(|op| record(&op.describe().unwrap()))
            .collect();
        assert_eq!(got, pin["value"], "{id}");
        compared += 1;
    }
    assert_eq!(compared, PlaneGroup::ALL.len());
}

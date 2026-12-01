//! A caller's Cartesian operations give what symcrys gives: every `pointGroupOf`,
//! `describeOperationsOf`, `isCentrosymmetricOf` and `isEnantiomorphicOf` pin of `symcrys` and
//! `symcrys/magnetic`. Axes are compared to the 12 decimals the pins keep.

mod common;

use common::keys::{class, group};
use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::analysis::{OperationKind, Sense};
use symcrys_next::cartesian::{CartesianDescription, CartesianGroup, CartesianOp};
use symcrys_next::op::{Magnetic, NonMagnetic, TimeReversal};
use symcrys_next::tolerances::Tolerance;

fn matrix(v: &Value) -> [[f64; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| v[i][j].as_f64().unwrap()))
}

fn operations<T: TimeReversal>(list: &Value, t: impl Fn(&Value) -> T) -> Vec<CartesianOp<T>> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|o| CartesianOp::new(matrix(&o["cartesian"]), t(o)).unwrap())
        .collect()
}

fn check_description(d: &CartesianDescription, pinned: &Value, what: &str) {
    let kind = match d.kind {
        OperationKind::Identity => "identity",
        OperationKind::Inversion => "inversion",
        OperationKind::Rotation => "rotation",
        OperationKind::Rotoinversion => "rotoinversion",
        OperationKind::Reflection => "reflection",
    };
    assert_eq!(pinned["kind"], kind, "{what}");
    assert_eq!(pinned["n"], u64::from(d.n), "{what}");
    let reversed = pinned
        .get("timeReversal")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    assert_eq!(reversed, d.reverses_time, "{what}");
    match (&d.axis, pinned.get("axis")) {
        (None, None) => {}
        (Some(a), Some(p)) => {
            for (x, y) in a
                .components()
                .iter()
                .zip(p["cartesian"].as_array().unwrap())
            {
                assert!((x - y.as_f64().unwrap()).abs() < 1e-11, "{what}: {a:?} {p}");
            }
        }
        _ => panic!("{what}: axis {:?} against {pinned}", d.axis),
    }
    let sense = d.sense.map(|s| if s == Sense::Plus { "+" } else { "-" });
    assert_eq!(pinned.get("sense").and_then(Value::as_str), sense, "{what}");
}

#[test]
fn every_pinned_answer_about_cartesian_operations_is_that_of_symcrys() {
    let mut n = 0;
    for pin in api_pins()
        .iter()
        .filter(|p| p.entry == "symcrys" || p.entry == "symcrys/magnetic")
    {
        let names = [
            "pointGroupOf",
            "describeOperationsOf",
            "isCentrosymmetricOf",
            "isEnantiomorphicOf",
        ];
        if !names.contains(&pin.name.as_str()) {
            continue;
        }
        let (Some(args), Outcome::Value(pinned)) = (&pin.args, &pin.outcome) else {
            panic!("{} has no value", pin.name);
        };
        let what = format!(
            "{} {} {}",
            pin.entry,
            pin.name,
            args[0].as_array().unwrap().len()
        );
        let tolerance = Tolerance::default();
        if pin.entry == "symcrys" {
            let ops = operations(&args[0], |_| NonMagnetic);
            let g = CartesianGroup::new(&ops, tolerance).unwrap();
            match pin.name.as_str() {
                "pointGroupOf" => {
                    let p = g.point_group().unwrap();
                    assert_eq!(
                        Some(p.key()),
                        class(pinned["key"].as_str().unwrap()),
                        "{what}"
                    );
                    assert_eq!(
                        p.setting().map(|s| s.index() as u64),
                        pinned["setting"].as_u64(),
                        "{what}"
                    );
                }
                "describeOperationsOf" => {
                    for (d, p) in g
                        .describe_operations()
                        .unwrap()
                        .iter()
                        .zip(pinned.as_array().unwrap())
                    {
                        check_description(d, p, &what);
                    }
                }
                "isCentrosymmetricOf" => assert_eq!(*pinned, g.is_centrosymmetric(), "{what}"),
                _ => assert_eq!(*pinned, g.is_enantiomorphic(), "{what}"),
            }
        } else {
            let ops = operations(&args[0], |o| Magnetic(o["timeReversal"].as_bool().unwrap()));
            let g = CartesianGroup::new(&ops, tolerance).unwrap();
            match pin.name.as_str() {
                "pointGroupOf" => {
                    let p = g.point_group().unwrap();
                    assert_eq!(p.key(), group(pinned["key"].as_str().unwrap()), "{what}");
                    assert_eq!(
                        p.setting().map(|s| s.index() as u64),
                        pinned["setting"].as_u64(),
                        "{what}"
                    );
                }
                "describeOperationsOf" => {
                    for (d, p) in g
                        .describe_operations()
                        .unwrap()
                        .iter()
                        .zip(pinned.as_array().unwrap())
                    {
                        check_description(d, p, &what);
                    }
                }
                "isCentrosymmetricOf" => assert_eq!(*pinned, g.is_centrosymmetric(), "{what}"),
                _ => assert_eq!(*pinned, g.is_enantiomorphic(), "{what}"),
            }
        }
        n += 1;
    }
    assert_eq!(n, 72);
}

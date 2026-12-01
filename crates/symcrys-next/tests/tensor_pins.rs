//! The tensor forms and allowed properties of the settings give what symcrys gives: every
//! `tensorForm`, `allowsProperty` and `allowedProperties` pin of `symcrys` and `symcrys/magnetic`,
//! numbers to the 12 decimals the pins keep.

mod common;

use common::keys::{class, group};
use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::catalogue::{CrystalClass, MagneticPointGroup, Setting};
use symcrys_next::tensor::{
    MagneticTensorProperty, MagneticTensorSpec, TensorForm, TensorProperty, TensorRank, TensorSpec,
};

fn class_spec(v: &Value) -> TensorSpec {
    #[allow(clippy::single_match_else)]
    match v {
        Value::String(name) => name.parse::<TensorProperty>().unwrap().spec(),
        _ => {
            assert_eq!(v["timeParity"], "even");
            TensorSpec::new(
                TensorRank::new(usize::try_from(v["rank"].as_u64().unwrap()).unwrap()).unwrap(),
                v["kind"].as_str().unwrap().parse().unwrap(),
                v["intrinsic"].as_str().unwrap().parse().unwrap(),
            )
            .unwrap()
        }
    }
}

fn magnetic_spec(v: &Value) -> MagneticTensorSpec {
    match v {
        Value::String(name) => name.parse::<MagneticTensorProperty>().unwrap().spec(),
        _ => MagneticTensorSpec::new(
            TensorSpec::new(
                TensorRank::new(usize::try_from(v["rank"].as_u64().unwrap()).unwrap()).unwrap(),
                v["kind"].as_str().unwrap().parse().unwrap(),
                v["intrinsic"].as_str().unwrap().parse().unwrap(),
            )
            .unwrap(),
            v["timeParity"].as_str().unwrap().parse().unwrap(),
        ),
    }
}

fn index(options: Option<&Value>) -> usize {
    options
        .and_then(|o| o["setting"].as_u64())
        .map_or(1, |i| usize::try_from(i).unwrap())
}

fn check(form: &TensorForm, pinned: &Value, what: &str) {
    assert_eq!(pinned["rank"], form.rank().value() as u64, "{what}");
    let rows = |v: &Value| -> Vec<Vec<f64>> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|r| {
                r.as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_f64().unwrap())
                    .collect()
            })
            .collect()
    };
    for (name, got) in [("basis", form.basis()), ("relations", form.relations())] {
        let expected = rows(&pinned[name]);
        assert_eq!(got.len(), expected.len(), "{what} {name}");
        for (a, b) in got.iter().zip(&expected) {
            for (x, y) in a.iter().zip(b) {
                assert!((x - y).abs() < 1e-11, "{what} {name}: {x} {y}");
            }
        }
    }
    let parameters: Vec<Vec<u64>> = form
        .parameters()
        .iter()
        .map(|p| p.iter().map(|&x| u64::from(x)).collect())
        .collect();
    let pinned_parameters: Vec<Vec<u64>> = pinned["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            p.as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(parameters, pinned_parameters, "{what}");
    assert!(
        (form.largest_coefficient() - pinned["largestCoefficient"].as_f64().unwrap()).abs() < 1e-11
    );
}

fn names<P: ToString>(properties: &[P]) -> Vec<String> {
    properties.iter().map(ToString::to_string).collect()
}

#[test]
fn every_pinned_tensor_form_and_property_is_that_of_symcrys() {
    let mut n = 0;
    for pin in api_pins()
        .iter()
        .filter(|p| p.entry == "symcrys" || p.entry == "symcrys/magnetic")
    {
        if !["tensorForm", "allowsProperty", "allowedProperties"].contains(&pin.name.as_str()) {
            continue;
        }
        let (Some(args), Outcome::Value(pinned)) = (&pin.args, &pin.outcome) else {
            panic!("{} has no value", pin.name);
        };
        let what = format!("{} {} {args:?}", pin.entry, pin.name);
        let key = args[0].as_str().unwrap();
        if pin.entry == "symcrys" {
            let c = class(key).unwrap();
            let s: Setting<CrystalClass> = c.setting(index(args.get(2))).unwrap();
            match pin.name.as_str() {
                "tensorForm" => check(s.tensor_form(class_spec(&args[1])), pinned, &what),
                "allowsProperty" => {
                    let p: TensorProperty = args[1].as_str().unwrap().parse().unwrap();
                    assert_eq!(*pinned, c.allows_property(p), "{what}");
                }
                _ => assert_eq!(
                    *pinned,
                    serde_json::json!(names(&c.allowed_properties())),
                    "{what}"
                ),
            }
        } else {
            let g = group(key);
            let s: Setting<MagneticPointGroup> = g.setting(index(args.get(2))).unwrap();
            match pin.name.as_str() {
                "tensorForm" => check(s.tensor_form(magnetic_spec(&args[1])), pinned, &what),
                "allowsProperty" => {
                    let p: MagneticTensorProperty = args[1].as_str().unwrap().parse().unwrap();
                    assert_eq!(*pinned, g.allows_property(p), "{what}");
                }
                _ => assert_eq!(
                    *pinned,
                    serde_json::json!(names(&g.allowed_properties())),
                    "{what}"
                ),
            }
        }
        n += 1;
    }
    assert_eq!(n, 1850 + 154 + 154);
}

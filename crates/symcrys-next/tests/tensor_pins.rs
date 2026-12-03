//! The tensor forms, allowed properties, rotations and Voigt arrays give what symcrys gives: every
//! `tensorForm`, `allowsProperty`, `allowedProperties`, `tensorFormOf`, `allowsPropertyOf`,
//! `allowedPropertiesOf`, `rotateTensor`, `rotateTensors`, `toVoigt` and `fromVoigt` pin of
//! `symcrys` and `symcrys/magnetic`, numbers to the 12 decimals the pins keep.

mod common;

use common::keys::{class, group};
use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::Tolerance;
use symcrys_next::magnetic::MagneticPointGroup;
use symcrys_next::magnetic::{MagneticTensorProperty, MagneticTensorSpec};
use symcrys_next::{CartesianGroup, CartesianOp, OrthogonalMatrix};
use symcrys_next::{CrystalClass, Setting};
use symcrys_next::{Magnetic, NonMagnetic, TimeReversal};
use symcrys_next::{
    Tensor, TensorForm, TensorProperty, TensorRank, TensorSpec, Voigt, VoigtFactor,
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

fn numbers(v: &Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect()
}

fn matrix(v: &Value) -> OrthogonalMatrix {
    let rows: Vec<Vec<f64>> = v.as_array().unwrap().iter().map(numbers).collect();
    let m: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| rows[i][j]));
    OrthogonalMatrix::new(m, Tolerance::default()).unwrap()
}

fn close(a: &[f64], b: &[f64], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-11, "{what}: {x} {y}");
    }
}

/// The rows of a Voigt array, as symcrys writes it: a list of 6 or a list of rows.
fn voigt_rows(v: &Voigt) -> Vec<Vec<f64>> {
    match v {
        Voigt::Vector(x) => vec![x.to_vec()],
        Voigt::ThreeBySix(m) => m.iter().map(|r| r.to_vec()).collect(),
        Voigt::SixByThree(m) => m.iter().map(|r| r.to_vec()).collect(),
        Voigt::SixBySix(m) => m.iter().map(|r| r.to_vec()).collect(),
    }
}

fn factors(v: &Value) -> Vec<VoigtFactor> {
    numbers(&v["factors"])
        .into_iter()
        .map(|f| {
            if f > 1.5 {
                VoigtFactor::Two
            } else {
                VoigtFactor::One
            }
        })
        .collect()
}

#[test]
fn every_pinned_rotation_and_voigt_array_is_that_of_symcrys() {
    let mut n = 0;
    for pin in api_pins()
        .iter()
        .filter(|p| p.entry == "symcrys" || p.entry == "symcrys/magnetic")
    {
        if !["rotateTensor", "rotateTensors", "toVoigt", "fromVoigt"].contains(&pin.name.as_str()) {
            continue;
        }
        let (Some(args), Outcome::Value(pinned)) = (&pin.args, &pin.outcome) else {
            panic!("{} has no value", pin.name);
        };
        let what = format!("{} {} {args:?}", pin.entry, pin.name);
        // The specification is the third argument of a rotation, the second of a Voigt array.
        let rotation = pin.name.starts_with("rotate");
        let spec = class_spec(&args[if rotation { 2 } else { 1 }]);
        let tensor = |v: &Value| Tensor::new(spec, numbers(v), Tolerance::default()).unwrap();
        match pin.name.as_str() {
            "rotateTensor" => {
                let rotated = tensor(&args[0]).rotated(&matrix(&args[1])).unwrap();
                close(rotated.components(), &numbers(pinned), &what);
            }
            "rotateTensors" => {
                let tensors = args[0].as_array().unwrap();
                let one = args[1][0][0].is_number();
                for (i, t) in tensors.iter().enumerate() {
                    let r = if one {
                        matrix(&args[1])
                    } else {
                        matrix(&args[1][i])
                    };
                    let rotated = tensor(t).rotated(&r).unwrap();
                    close(rotated.components(), &numbers(&pinned[i]), &what);
                }
            }
            "toVoigt" => {
                let rows = voigt_rows(&tensor(&args[0]).to_voigt(&factors(&args[2])).unwrap());
                let expected: Vec<Vec<f64>> =
                    pinned.as_array().unwrap().iter().map(numbers).collect();
                assert_eq!(rows.len(), expected.len(), "{what}");
                for (a, b) in rows.iter().zip(&expected) {
                    close(a, b, &what);
                }
            }
            _ => {
                let rows: Vec<Vec<f64>> = args[0].as_array().unwrap().iter().map(numbers).collect();
                let v =
                    Voigt::ThreeBySix(std::array::from_fn(|i| std::array::from_fn(|a| rows[i][a])));
                let t =
                    Tensor::from_voigt(spec, &v, &factors(&args[2]), Tolerance::default()).unwrap();
                close(t.components(), &numbers(pinned), &what);
            }
        }
        n += 1;
    }
    assert_eq!(n, 2 + 4 + 2 + 2);
}

fn caller_operations<T: TimeReversal>(
    list: &Value,
    t: impl Fn(&Value) -> T,
) -> Vec<CartesianOp<T>> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|o| {
            let m: [[f64; 3]; 3] = std::array::from_fn(|i| {
                std::array::from_fn(|j| o["cartesian"][i][j].as_f64().unwrap())
            });
            CartesianOp::new(m, t(o)).unwrap()
        })
        .collect()
}

#[test]
fn every_pinned_form_and_property_of_a_callers_operations_is_that_of_symcrys() {
    let mut n = 0;
    for pin in api_pins()
        .iter()
        .filter(|p| p.entry == "symcrys" || p.entry == "symcrys/magnetic")
    {
        if !["tensorFormOf", "allowsPropertyOf", "allowedPropertiesOf"].contains(&pin.name.as_str())
        {
            continue;
        }
        let (Some(args), Outcome::Value(pinned)) = (&pin.args, &pin.outcome) else {
            panic!("{} has no value", pin.name);
        };
        let what = format!("{} {} {args:?}", pin.entry, pin.name);
        let tolerance = args
            .iter()
            .find_map(|a| a.get("tolerance").and_then(Value::as_f64))
            .map_or_else(Tolerance::default, |t| Tolerance::new(t).unwrap());
        if pin.entry == "symcrys" {
            let ops = caller_operations(&args[0], |_| NonMagnetic);
            let g = CartesianGroup::new(&ops, tolerance).unwrap();
            match pin.name.as_str() {
                "tensorFormOf" => {
                    check(g.tensor_form(class_spec(&args[1])).unwrap(), pinned, &what);
                }
                "allowsPropertyOf" => {
                    let p: TensorProperty = args[1].as_str().unwrap().parse().unwrap();
                    assert_eq!(*pinned, g.allows_property(p), "{what}");
                }
                _ => assert_eq!(
                    *pinned,
                    serde_json::json!(names(&g.allowed_properties())),
                    "{what}"
                ),
            }
        } else {
            let ops = caller_operations(&args[0], |o| {
                Magnetic(
                    o.get("timeReversal")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                )
            });
            let g = CartesianGroup::new(&ops, tolerance).unwrap();
            match pin.name.as_str() {
                "tensorFormOf" => check(
                    g.tensor_form(magnetic_spec(&args[1])).unwrap(),
                    pinned,
                    &what,
                ),
                "allowsPropertyOf" => {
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
    assert_eq!(n, 3 * 7 + 3 * 11);
}

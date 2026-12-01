//! A caller's Cartesian operations give what symcrys gives: every `pointGroupOf`,
//! `describeOperationsOf`, `isCentrosymmetricOf` and `isEnantiomorphicOf` pin of `symcrys` and
//! `symcrys/magnetic`, and every `operations` pin by its Cartesian matrices. Numbers are compared
//! to the 12 decimals the pins keep.

mod common;

use common::keys::{class, group};
use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::analysis::{OperationKind, Sense};
use symcrys_next::cartesian::{CartesianGroup, CartesianOp, CartesianOperationDescription};
use symcrys_next::catalogue::{CrystalClass, LatticeAxes, MagneticPointGroup, Setting};
use symcrys_next::math::Vector;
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

fn check_description(d: &CartesianOperationDescription, pinned: &Value, what: &str) {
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

fn axes(text: &str) -> LatticeAxes {
    match text {
        "rhombohedral" => LatticeAxes::Rhombohedral,
        _ => LatticeAxes::Hexagonal,
    }
}

/// The setting the options of a pin name: an index, or a symbol, with the unique axis or the
/// axes where the symbol leaves them open.
fn class_setting(key: &str, options: &Value) -> Setting<CrystalClass> {
    let c = class(key).unwrap();
    match &options["setting"] {
        Value::Number(n) => c
            .setting(usize::try_from(n.as_u64().unwrap()).unwrap())
            .unwrap(),
        Value::String(symbol) => {
            // The symbol first; the unique axis or the axes where it names another setting.
            let read: Setting<CrystalClass> = symbol.parse().unwrap();
            if let Some(a) = options["uniqueAxis"].as_str() {
                let a = a.parse().unwrap();
                if read.unique_axis() == Some(a) {
                    read
                } else {
                    c.setting_with_unique_axis(a).unwrap()
                }
            } else if let Some(x) = options["axes"].as_str() {
                if read.axes() == Some(axes(x)) {
                    read
                } else {
                    c.setting_with_axes(axes(x)).unwrap()
                }
            } else {
                read
            }
        }
        _ => c.default_setting(),
    }
}

fn magnetic_setting(key: &str, options: &Value) -> Setting<MagneticPointGroup> {
    let g = group(key);
    match &options["setting"] {
        Value::Number(n) => g
            .setting(usize::try_from(n.as_u64().unwrap()).unwrap())
            .unwrap(),
        Value::String(symbol) => {
            // The symbol first; the unique axis or the axes where it names another setting.
            let read: Setting<MagneticPointGroup> = symbol.parse().unwrap();
            if let Some(a) = options["uniqueAxis"].as_str() {
                let a = a.parse().unwrap();
                if read.unique_axis() == Some(a) {
                    read
                } else {
                    g.setting_with_unique_axis(a).unwrap()
                }
            } else if let Some(x) = options["axes"].as_str() {
                if read.axes() == Some(axes(x)) {
                    read
                } else {
                    g.setting_with_axes(axes(x)).unwrap()
                }
            } else {
                read
            }
        }
        _ => g.default_setting(),
    }
}

#[test]
fn the_cartesian_operations_of_every_pinned_setting_are_those_of_symcrys() {
    let mut n = 0;
    for pin in api_pins().iter().filter(|p| {
        p.name == "operations" && (p.entry == "symcrys" || p.entry == "symcrys/magnetic")
    }) {
        let (Some(args), Outcome::Value(pinned)) = (&pin.args, &pin.outcome) else {
            continue;
        };
        let key = args[0].as_str().unwrap();
        let options = args.get(1).cloned().unwrap_or(Value::Null);
        let got: Vec<([[f64; 3]; 3], bool)> = if pin.entry == "symcrys" {
            class_setting(key, &options)
                .cartesian_operations()
                .iter()
                .map(|o| (*o.matrix().rows(), false))
                .collect()
        } else {
            magnetic_setting(key, &options)
                .cartesian_operations()
                .iter()
                .map(|o| (*o.matrix().rows(), o.reverses_time()))
                .collect()
        };
        let index = &options;
        let pinned = pinned.as_array().unwrap();
        assert_eq!(got.len(), pinned.len(), "{key} {index:?}");
        for ((m, t), p) in got.iter().zip(pinned) {
            let expected = matrix(&p["cartesian"]);
            for (x, y) in m.iter().flatten().zip(expected.iter().flatten()) {
                assert!((x - y).abs() < 1e-11, "{key} {index:?}");
            }
            let reversed = p
                .get("timeReversal")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            assert_eq!(*t, reversed, "{key} {index:?}");
        }
        n += 1;
    }
    assert_eq!(n, 512);
}

fn close_to(a: &[f64; 3], pinned: &Value, what: &str) {
    for (x, y) in a.iter().zip(pinned.as_array().unwrap()) {
        assert!(
            (x - y.as_f64().unwrap()).abs() < 1e-11,
            "{what}: {a:?} {pinned}"
        );
    }
}

fn indices(v: &Value) -> Vec<usize> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|i| usize::try_from(i.as_u64().unwrap()).unwrap())
        .collect()
}

fn check_directions<T: TimeReversal>(
    g: &CartesianGroup<T>,
    name: &str,
    args: &[Value],
    pinned: &Value,
    what: &str,
) {
    let d = Vector::new(std::array::from_fn(|i| args[1][i].as_f64().unwrap()));
    let tolerance = Tolerance::default();
    if name == "siteSymmetryOf" {
        let s = g.site_symmetry(&d, tolerance).unwrap();
        assert_eq!(s.operations, indices(&pinned["operations"]), "{what}");
        close_to(s.direction.components(), &pinned["direction"], what);
        assert_eq!(pinned["multiplicity"], s.multiplicity as u64, "{what}");
        assert_eq!(pinned["general"], s.general, "{what}");
    } else {
        let orbit = g.orbit(&d, tolerance).unwrap();
        let pinned = pinned.as_array().unwrap();
        assert_eq!(orbit.len(), pinned.len(), "{what}");
        for (e, p) in orbit.iter().zip(pinned) {
            assert_eq!(e.operations, indices(&p["operations"]), "{what}");
            close_to(e.direction.components(), &p["direction"], what);
        }
    }
}

#[test]
fn every_pinned_site_symmetry_and_orbit_of_a_cartesian_direction_is_that_of_symcrys() {
    let mut n = 0;
    for pin in api_pins().iter().filter(|p| {
        (p.name == "siteSymmetryOf" || p.name == "orbitOf")
            && (p.entry == "symcrys" || p.entry == "symcrys/magnetic")
    }) {
        let (Some(args), Outcome::Value(pinned)) = (&pin.args, &pin.outcome) else {
            panic!("{} has no value", pin.name);
        };
        let what = format!(
            "{} {} {}",
            pin.entry,
            pin.name,
            args[0].as_array().unwrap().len()
        );
        if pin.entry == "symcrys" {
            let ops = operations(&args[0], |_| NonMagnetic);
            let g = CartesianGroup::new(&ops, Tolerance::default()).unwrap();
            check_directions(&g, &pin.name, args, pinned, &what);
        } else {
            let ops = operations(&args[0], |o| {
                Magnetic(o["timeReversal"].as_bool().unwrap_or(false))
            });
            let g = CartesianGroup::new(&ops, Tolerance::default()).unwrap();
            check_directions(&g, &pin.name, args, pinned, &what);
        }
        n += 1;
    }
    assert_eq!(n, 36);
}

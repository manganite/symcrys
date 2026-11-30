//! The magnetic point groups and the crystal classes give what symcrys gives for them: the pins of
//! `settings`, of `operations`, `generators` and `symbol` (all four forms) by setting index, of
//! `pointGroup` and of the keys, of both entry points of `api.pins.json`, the entry point `symcrys`
//! through the API of the crystal classes. Not compared: the pins that select a setting by its
//! symbol, and the Cartesian forms of the operations, which the catalogue does not give.

mod common;

use common::keys::{class, class_symbol, find_group};
use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::Value;
use symcrys_next::catalogue::{
    BlackWhitePointGroup, CatalogueKey, CrystalClass, CrystalSystem, LatticeAxes,
    MagneticPointGroup,
};
use symcrys_next::lattice::UniqueAxis;
use symcrys_next::op::{PointOp, TimeReversal};

/// The setting of a group as symcrys lists it: index, whether it is the default, unique axis and
/// axes.
fn listed(
    symbol: &str,
    full: &str,
    index: usize,
    default: bool,
    unique: Option<UniqueAxis>,
    axes: Option<LatticeAxes>,
) -> Value {
    let mut v = serde_json::json!({
        "index": index,
        "symbol": symbol,
        "fullSymbol": full,
        "isDefault": default,
    });
    if let Some(u) = unique {
        let name = match u {
            UniqueAxis::A => "a",
            UniqueAxis::B => "b",
            UniqueAxis::C => "c",
        };
        v["uniqueAxis"] = name.into();
    }
    if let Some(a) = axes {
        let name = match a {
            LatticeAxes::Hexagonal => "hexagonal",
            LatticeAxes::Rhombohedral => "rhombohedral",
        };
        v["axes"] = name.into();
    }
    v
}

/// The matrices and time reversal of pinned operations; `timeReversal` absent in the
/// crystallographic entry point.
fn pinned_operations(value: &Value) -> Vec<(Value, bool)> {
    value
        .as_array()
        .expect("operations are an array")
        .iter()
        .map(|op| {
            (
                op["matrix"].clone(),
                op.get("timeReversal").is_some_and(|t| t == true),
            )
        })
        .collect()
}

fn value(pin: &ApiPin) -> &Value {
    match &pin.outcome {
        Outcome::Value(v) => v,
        Outcome::Error { message, .. } => panic!("{} {:?}: {message}", pin.name, pin.args),
    }
}

/// The 1-based setting index of the options of a pin, where it selects the setting by index.
fn index_option(pin: &ApiPin) -> Option<usize> {
    let options = pin.args.as_ref()?.get(1)?;
    let fields = options.as_object()?;
    (fields.len() == 1)
        .then(|| fields.get("setting")?.as_u64())
        .flatten()
        .map(|i| usize::try_from(i).expect("a small index"))
}

/// Operations as symcrys writes them: the matrix W, and in the magnetic entry point the time
/// reversal.
fn operations<T: TimeReversal>(ops: &[PointOp<3, T>], magnetic: bool) -> Value {
    ops.iter()
        .map(|op| {
            let mut v = serde_json::json!({ "matrix": op.linear_part().rows() });
            if magnetic {
                v["timeReversal"] = op.reverses_time().into();
            }
            v
        })
        .collect()
}

/// The fields of `pointGroup` both entry points have. `key` repeats the argument of the call.
#[allow(clippy::fn_params_excessive_bools)]
fn point_group(
    key: &str,
    system: CrystalSystem,
    order: usize,
    centrosymmetric: bool,
    polar: bool,
    enantiomorphic: bool,
    laue: CrystalClass,
) -> Value {
    serde_json::json!({
        "key": key,
        "crystalSystem": format!("{system:?}").to_lowercase(),
        "order": order,
        "centrosymmetric": centrosymmetric,
        "polar": polar,
        "enantiomorphic": enantiomorphic,
        "laueClass": class_symbol(laue),
    })
}

/// The 1-based setting index and the form of the options of a pin of `symbol`.
fn symbol_option(pin: &ApiPin) -> Option<(usize, &str)> {
    let fields = pin.args.as_ref()?.get(1)?.as_object()?;
    let index = usize::try_from(fields.get("setting")?.as_u64()?).expect("a small index");
    (fields.len() == 2).then_some(())?;
    Some((index, fields.get("form")?.as_str()?))
}

/// What the crystal class gives for the call of a pin of the entry point `symcrys`, asked through
/// the API of the classes, or `None` for a call this test does not compare.
fn class_answer(pin: &ApiPin, key: &str) -> Option<Value> {
    // A symbol that is no key selects a setting by its symbol, or is refused.
    let c = class(key)?;
    match pin.name.as_str() {
        "settings" => Some(
            c.settings()
                .iter()
                .map(|s| {
                    listed(
                        s.symbol(),
                        s.full_symbol(),
                        s.index(),
                        s.is_default(),
                        s.unique_axis(),
                        s.axes(),
                    )
                })
                .collect(),
        ),
        "operations" | "generators" => {
            let setting = c
                .setting(index_option(pin)?)
                .expect("a pinned setting exists");
            Some(if pin.name == "operations" {
                operations(setting.operations(), false)
            } else {
                operations(setting.generators(), false)
            })
        }
        "symbol" => {
            let (index, form) = symbol_option(pin)?;
            let setting = c.setting(index).expect("a pinned setting exists");
            Some(
                match form {
                    "short" => setting.symbol(),
                    "full" => setting.full_symbol(),
                    "schoenflies" => c.schoenflies(),
                    "shubnikov" => c.shubnikov(),
                    _ => panic!("no form {form}"),
                }
                .into(),
            )
        }
        "pointGroup" => Some(point_group(
            key,
            c.crystal_system(),
            c.order(),
            c.is_centrosymmetric(),
            c.is_polar(),
            c.is_enantiomorphic(),
            c.laue_class(),
        )),
        _ => None,
    }
}

/// What the magnetic point group gives for the call of a pin of the entry point
/// `symcrys/magnetic`, or `None` for a call this test does not compare.
fn magnetic_answer(pin: &ApiPin, key: &str) -> Option<Value> {
    let g = find_group(key)?;
    match pin.name.as_str() {
        "settings" => Some(
            g.settings()
                .iter()
                .map(|s| {
                    listed(
                        s.symbol(),
                        s.full_symbol(),
                        s.index(),
                        s.is_default(),
                        s.unique_axis(),
                        s.axes(),
                    )
                })
                .collect(),
        ),
        "operations" | "generators" => {
            let setting = g
                .setting(index_option(pin)?)
                .expect("a pinned setting exists");
            Some(if pin.name == "operations" {
                operations(setting.operations(), true)
            } else {
                operations(setting.generators(), true)
            })
        }
        "symbol" => {
            let (index, form) = symbol_option(pin)?;
            let setting = g.setting(index).expect("a pinned setting exists");
            Some(
                match form {
                    "short" => setting.symbol(),
                    "full" => setting.full_symbol(),
                    "schoenflies" => g.schoenflies(),
                    "shubnikov" => g.shubnikov(),
                    _ => panic!("no form {form}"),
                }
                .into(),
            )
        }
        "pointGroup" => {
            let mut v = point_group(
                key,
                g.crystal_system(),
                g.order(),
                g.is_centrosymmetric(),
                g.is_polar(),
                g.is_enantiomorphic(),
                g.laue_class(),
            );
            v["type"] = match g {
                MagneticPointGroup::White(_) => "I",
                MagneticPointGroup::Grey(_) => "II",
                MagneticPointGroup::BlackWhite(_) => "III",
            }
            .into();
            v["crystalClass"] = class_symbol(g.crystal_class()).into();
            Some(v)
        }
        _ => None,
    }
}

/// What the new catalogue gives for the call of a pin, as symcrys writes it, or `None` for a call
/// this test does not compare.
fn answer(pin: &ApiPin) -> Option<Value> {
    let key = pin.args.as_ref()?.first()?.as_str()?;
    match pin.entry.as_str() {
        "symcrys" => class_answer(pin, key),
        "symcrys/magnetic" => magnetic_answer(pin, key),
        _ => None,
    }
}

#[test]
fn every_pinned_setting_operation_generator_symbol_and_point_group_is_that_of_symcrys() {
    let mut compared = std::collections::BTreeMap::<(String, String), usize>::new();
    let mut covered = std::collections::BTreeSet::new();
    for pin in api_pins() {
        let Some(answer) = answer(&pin) else { continue };
        let expected = match pin.name.as_str() {
            "settings" => value(&pin)
                .as_array()
                .expect("settings are an array")
                .iter()
                .cloned()
                .collect(),
            "operations" | "generators" => {
                let ops = pinned_operations(value(&pin));
                let got = pinned_operations(&answer);
                assert_eq!(got, ops, "{} {} {:?}", pin.entry, pin.name, pin.args);
                let key = pin.args.as_ref().unwrap()[0].as_str().unwrap().to_string();
                covered.insert((pin.name.clone(), pin.entry.clone(), key, index_option(&pin)));
                *compared
                    .entry((pin.entry.clone(), pin.name.clone()))
                    .or_default() += 1;
                continue;
            }
            _ => value(&pin).clone(),
        };
        assert_eq!(
            answer, expected,
            "{} {} {:?}",
            pin.entry, pin.name, pin.args
        );
        *compared
            .entry((pin.entry.clone(), pin.name.clone()))
            .or_default() += 1;
    }
    // Every group of both entry points, every setting by index.
    let count = |entry: &str, name: &str| compared[&(entry.to_string(), name.to_string())];
    assert_eq!(count("symcrys", "settings"), 32);
    assert_eq!(count("symcrys", "pointGroup"), 32);
    assert_eq!(count("symcrys", "operations"), 50);
    assert_eq!(count("symcrys", "generators"), 50);
    assert_eq!(count("symcrys/magnetic", "settings"), 122);
    assert_eq!(count("symcrys/magnetic", "pointGroup"), 122);
    assert_eq!(count("symcrys/magnetic", "operations"), 206);
    assert_eq!(count("symcrys/magnetic", "generators"), 206);
    assert_eq!(count("symcrys", "symbol"), 4 * 50);
    assert_eq!(count("symcrys/magnetic", "symbol"), 4 * 206);
    let all_settings: usize = MagneticPointGroup::ALL
        .iter()
        .map(|g| g.settings().len())
        .sum();
    let class_settings: usize = CrystalClass::ALL.iter().map(|c| c.settings().len()).sum();
    for name in ["operations", "generators"] {
        let settings = covered.iter().filter(|c| c.0 == name).count();
        assert_eq!(settings, all_settings + class_settings, "{name}");
    }
}

#[test]
fn the_keys_are_written_as_symcrys_writes_them() {
    let list = |entry: &str, name: &str| -> Vec<String> {
        let pin = api_pins()
            .into_iter()
            .find(|p| p.entry == entry && p.name == name)
            .unwrap_or_else(|| panic!("no pin {entry} {name}"));
        value(&pin)
            .as_array()
            .expect("a list of keys")
            .iter()
            .map(|k| k.as_str().expect("a key").to_string())
            .collect()
    };
    let classes: Vec<String> = CrystalClass::ALL.iter().map(ToString::to_string).collect();
    assert_eq!(classes, list("symcrys", "POINT_GROUP_KEYS"));
    let magnetic: Vec<String> = MagneticPointGroup::ALL
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(magnetic, list("symcrys/magnetic", "POINT_GROUP_KEYS"));
    let black_white: Vec<String> = BlackWhitePointGroup::ALL
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        black_white,
        list("symcrys/magnetic", "BLACK_WHITE_POINT_GROUP_KEYS")
    );
    for (key, &c) in classes.iter().zip(CrystalClass::ALL) {
        assert_eq!(class_symbol(c), key);
    }
    // The naming rule gives the name of each key from its symbol.
    for (key, &g) in magnetic.iter().zip(MagneticPointGroup::ALL) {
        assert_eq!(find_group(key), Some(g), "{key}");
    }
}

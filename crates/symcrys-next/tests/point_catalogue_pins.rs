//! The magnetic point groups and the crystal classes give what symcrys gives for them: the pins of
//! `settings`, `operations` and `generators` by setting index, and of `pointGroup`, of both entry
//! points of `api.pins.json`. The symbols of the settings and the selection of a setting by its
//! symbol are compared where the catalogue writes and reads symbols.

mod common;

use common::keys::{class, find_group};
use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::Value;
use symcrys_next::catalogue::{CatalogueKey, CrystalClass, LatticeAxes, MagneticPointGroup};
use symcrys_next::lattice::UniqueAxis;

/// The setting of a group as symcrys lists it: index, whether it is the default, unique axis and
/// axes.
fn listed(
    index: usize,
    default: bool,
    unique: Option<UniqueAxis>,
    axes: Option<LatticeAxes>,
) -> Value {
    let mut v = serde_json::json!({ "index": index, "isDefault": default });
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

/// A pinned setting without its symbols.
fn without_symbols(setting: &Value) -> Value {
    let mut v = setting.clone();
    let fields = v.as_object_mut().expect("a setting is an object");
    fields.remove("symbol");
    fields.remove("fullSymbol");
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

/// What the new catalogue gives for the call of a pin, as symcrys writes it, or `None` for a call
/// this test does not compare.
fn answer(pin: &ApiPin) -> Option<Value> {
    let magnetic = match pin.entry.as_str() {
        "symcrys" => false,
        "symcrys/magnetic" => true,
        _ => return None,
    };
    let key = pin.args.as_ref()?.first()?.as_str()?;
    // A symbol that is no key selects a setting by its symbol, or is refused.
    let g = if magnetic {
        find_group(key)?
    } else {
        MagneticPointGroup::White(class(key)?)
    };
    let operations = |ops: &[symcrys_next::op::PointOp<3, symcrys_next::op::Magnetic>]| -> Value {
        ops.iter()
            .map(|op| {
                let mut v = serde_json::json!({ "matrix": op.linear_part().rows() });
                if magnetic {
                    v["timeReversal"] = op.reverses_time().into();
                }
                v
            })
            .collect()
    };
    match pin.name.as_str() {
        "settings" => Some(
            g.settings()
                .iter()
                .map(|s| listed(s.index(), s.is_default(), s.unique_axis(), s.axes()))
                .collect(),
        ),
        "operations" | "generators" => {
            let setting = g
                .setting(index_option(pin)?)
                .expect("a pinned setting exists");
            Some(if pin.name == "operations" {
                operations(setting.operations())
            } else {
                operations(setting.generators())
            })
        }
        "pointGroup" => {
            let mut v = serde_json::json!({
                "key": key,
                "crystalSystem": format!("{:?}", g.crystal_system()).to_lowercase(),
                "order": g.order(),
                "centrosymmetric": g.is_centrosymmetric(),
                "polar": g.is_polar(),
                "enantiomorphic": g.is_enantiomorphic(),
                "laueClass": symbol(g.laue_class()),
            });
            if magnetic {
                v["type"] = match g {
                    MagneticPointGroup::White(_) => "I",
                    MagneticPointGroup::Grey(_) => "II",
                    MagneticPointGroup::BlackWhite(_) => "III",
                }
                .into();
                v["crystalClass"] = symbol(g.crystal_class()).into();
            }
            Some(v)
        }
        _ => None,
    }
}

/// The key of a class as symcrys writes it, found by the naming rule.
fn symbol(c: CrystalClass) -> &'static str {
    const SYMBOLS: [&str; 32] = [
        "1", "-1", "2", "m", "2/m", "222", "mm2", "mmm", "4", "-4", "4/m", "422", "4mm", "-42m",
        "4/mmm", "3", "-3", "32", "3m", "-3m", "6", "-6", "6/m", "622", "6mm", "-6m2", "6/mmm",
        "23", "m-3", "432", "-43m", "m-3m",
    ];
    let s = SYMBOLS[c.ordinal()];
    assert_eq!(class(s), Some(c), "the naming rule gives {c:?} for {s}");
    s
}

#[test]
fn every_pinned_setting_operation_generator_and_point_group_is_that_of_symcrys() {
    let mut compared = std::collections::BTreeMap::<(String, String), usize>::new();
    let mut settings_covered = std::collections::BTreeSet::new();
    for pin in api_pins() {
        let Some(answer) = answer(&pin) else { continue };
        let expected = match pin.name.as_str() {
            "settings" => value(&pin)
                .as_array()
                .expect("settings are an array")
                .iter()
                .map(without_symbols)
                .collect(),
            "operations" | "generators" => {
                let ops = pinned_operations(value(&pin));
                let got = pinned_operations(&answer);
                assert_eq!(got, ops, "{} {} {:?}", pin.entry, pin.name, pin.args);
                if pin.name == "operations" {
                    let key = pin.args.as_ref().unwrap()[0].as_str().unwrap().to_string();
                    settings_covered.insert((pin.entry.clone(), key, index_option(&pin)));
                }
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
    let all_settings: usize = MagneticPointGroup::ALL
        .iter()
        .map(|g| g.settings().len())
        .sum();
    let class_settings: usize = CrystalClass::ALL.iter().map(|c| c.settings().len()).sum();
    assert_eq!(settings_covered.len(), all_settings + class_settings);
}

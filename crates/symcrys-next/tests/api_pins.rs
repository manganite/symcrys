//! Every pin of `api.pins.json` that records a value is replayed through the public API of the
//! crate (`common::compat`), and the result of the crate is compared with the pinned one by
//! content: operations, positions, forms, symbols and numbers. A pin that records an error is not
//! replayed, and a pin whose input the crate refuses or the layer does not read is not compared:
//! errors, input checks and the reading of input are no results (`GUIDE.md` §1). Each kind is
//! counted here by export, so that no pin is left out silently. A result that differs is listed in
//! [`PIN_DEVIATIONS`] with the difference it shows and its entry of `tests/pins/DEVIATIONS.md`.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use common::compat::{self, Answer};
use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::magnetic::MagneticTensorProperty;

/// The entry points the layer maps.
const MAPPED: [&str; 3] = ["symcrys", "symcrys/magnetic", "symcrys/plane"];

/// How the result of a pin of [`PIN_DEVIATIONS`] differs from the pinned one.
#[derive(Debug, Clone, Copy)]
enum Expected {
    /// The point lies within rounding of the tolerance from a mirror line: on it for the crate,
    /// in the position c of multiplicity 4, off it in the pin, in the general position d of 8.
    OnTheLine,
    /// Two points of the position `letter` are equally near: the crate names the least, `least`,
    /// the pin the other; every other record, and the distance, agree.
    Tie {
        letter: &'static str,
        least: [f64; 2],
    },
    /// The eigensymmetry of a kind of crystal form that the pin gives in the orientation ITA
    /// prints, `printed`, is the key of the class it names, `key`; every other field agrees.
    ClassKey {
        printed: &'static str,
        key: &'static str,
    },
}

/// The pins whose result differs from the pinned one as `tests/pins/DEVIATIONS.md` records:
/// entry point, export, arguments (`null` for a constant), the first words of the entry, and the
/// difference each must show; every other pin of the export is compared.
const PIN_DEVIATIONS: [(&str, &str, &str, &str, Expected); 8] = [
    (
        "symcrys",
        "CRYSTAL_FORM_TYPES",
        "null",
        CLASS_KEY,
        Expected::ClassKey {
            printed: "-62m",
            key: "-6m2",
        },
    ),
    (
        "symcrys/plane",
        "siteSymmetry",
        r#"["p4gm",{"point":[0.50008,0.00006]},{"tolerance":0.00001}]"#,
        ON_THE_LINE,
        Expected::OnTheLine,
    ),
    (
        "symcrys/plane",
        "orbit",
        r#"["p4gm",{"point":[0.50008,0.00006]},{"tolerance":0.00001}]"#,
        ON_THE_LINE,
        Expected::OnTheLine,
    ),
    (
        "symcrys/plane",
        "wyckoffPosition",
        r#"["p4gm",{"point":[0.50008,0.00006]},{"tolerance":0.00001}]"#,
        ON_THE_LINE,
        Expected::OnTheLine,
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p4mm",{"point":[0.5,0]}]"#,
        TIE,
        Expected::Tie {
            letter: "f",
            least: [0.25, 0.25],
        },
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p31m",{"point":[0.5,0]}]"#,
        TIE,
        Expected::Tie {
            letter: "b",
            least: [1.0 / 3.0, 2.0 / 3.0],
        },
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p6",{"point":[0.5,0]}]"#,
        TIE,
        Expected::Tie {
            letter: "b",
            least: [1.0 / 3.0, 2.0 / 3.0],
        },
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p6mm",{"point":[0.5,0]}]"#,
        TIE,
        Expected::Tie {
            letter: "b",
            least: [1.0 / 3.0, 2.0 / 3.0],
        },
    ),
];

/// The exports whose lists of named properties the crate gives in the order of their tensors, with
/// the number of pins whose list holds the same names in another order (`PROPERTY_ORDER`); every
/// other pin of these exports agrees.
const REORDERED: [(&str, &str, usize); 4] = [
    ("symcrys", "allowedProperties", 14),
    ("symcrys", "allowedPropertiesOf", 2),
    ("symcrys/magnetic", "allowedProperties", 44),
    ("symcrys/magnetic", "allowedPropertiesOf", 3),
];

/// The first words of the entries of `tests/pins/DEVIATIONS.md` that [`PIN_DEVIATIONS`] cites.
const ON_THE_LINE: &str = "A point within rounding of the tolerance from a symmetry element";
/// See [`ON_THE_LINE`].
const CLASS_KEY: &str = "The eigensymmetry of a kind of crystal form";
/// See [`ON_THE_LINE`].
const TIE: &str = "Of points of a Wyckoff position equally near";
/// The entry that [`REORDERED`] cites.
const PROPERTY_ORDER: &str = "The named properties a group allows are listed in the order";

/// Whether `got` is `pinned` in another order, the order of the named properties: the pinned names,
/// each a property, sorted by their place in [`MagneticTensorProperty::ALL`].
fn reordered(got: &Value, pinned: &Value) -> bool {
    let Some(pinned) = pinned.as_array() else {
        return false;
    };
    let place = |name: &Value| {
        MagneticTensorProperty::ALL
            .iter()
            .position(|p| name.as_str() == Some(p.to_string().as_str()))
    };
    let Some(mut places) = pinned.iter().map(place).collect::<Option<Vec<usize>>>() else {
        return false;
    };
    places.sort_unstable();
    let ordered: Vec<Value> = places
        .into_iter()
        .map(|i| json!(MagneticTensorProperty::ALL[i].to_string()))
        .collect();
    got.as_array() == Some(&ordered) && ordered != *pinned
}

/// The pins with a value whose input the crate refuses or the layer does not read, by entry point
/// and export.
const NOT_COMPARED: [(&str, &str, usize); 0] = [];

/// The pins of one export.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Counts {
    /// Pins of an error, not replayed.
    error: usize,
    /// Pins of a value whose result agrees.
    agree: usize,
    /// Pins of a value whose result differs as [`PIN_DEVIATIONS`] lists.
    deviation: usize,
    /// Pins of a value whose input the crate refuses or the layer does not read.
    not_compared: usize,
    /// Pins of a value whose result differs otherwise.
    disagree: usize,
}

/// The entry of `tests/pins/DEVIATIONS.md` and the difference of a pin of [`PIN_DEVIATIONS`].
fn pin_deviation(pin: &ApiPin) -> Option<(&'static str, Expected)> {
    let args = pin.args.clone().map_or(Value::Null, Value::from);
    PIN_DEVIATIONS
        .iter()
        .find(|(entry, name, given, ..)| {
            *entry == pin.entry
                && *name == pin.name
                && serde_json::from_str::<Value>(given).ok().as_ref() == Some(&args)
        })
        .map(|&(.., cited, expected)| (cited, expected))
}

/// A record without one of its fields.
fn without(record: &Value, name: &str) -> Value {
    let mut r = record.clone();
    if let Some(o) = r.as_object_mut() {
        o.remove(name);
    }
    r
}

/// Whether the result of a pin of [`PIN_DEVIATIONS`] differs from the pinned one as `expected`
/// says, and agrees with it otherwise.
fn differs_as_recorded(name: &str, expected: Expected, got: &Value, pinned: &Value) -> bool {
    match expected {
        Expected::OnTheLine => match name {
            "siteSymmetry" => got["multiplicity"] == 4 && pinned["multiplicity"] == 8,
            "orbit" => {
                got.as_array().map(Vec::len) == Some(4)
                    && pinned.as_array().map(Vec::len) == Some(8)
            }
            _ => got["letter"] == "c" && pinned["letter"] == "d",
        },
        Expected::Tie { letter, least } => {
            let (Some(got), Some(pinned)) = (got.as_array(), pinned.as_array()) else {
                return false;
            };
            got.len() == pinned.len()
                && got.iter().zip(pinned).all(|(g, p)| {
                    if g["letter"] != letter {
                        return compat::same(g, p);
                    }
                    // The tied record: the same but for the point, the crate's the least.
                    compat::same(&without(g, "point"), &without(p, "point"))
                        && compat::same(&g["point"], &json!(least))
                        && !compat::same(&p["point"], &json!(least))
                })
        }
        Expected::ClassKey { printed, key } => {
            let (Some(got), Some(pinned)) = (got.as_object(), pinned.as_object()) else {
                return false;
            };
            let mut differing = 0;
            let agree = got.len() == pinned.len()
                && got.iter().all(|(kind, g)| {
                    let Some(p) = pinned.get(kind) else {
                        return false;
                    };
                    if p["eigensymmetry"] != printed {
                        return compat::same(g, p);
                    }
                    differing += 1;
                    g["eigensymmetry"] == key
                        && compat::same(&without(g, "eigensymmetry"), &without(p, "eigensymmetry"))
                });
            agree && differing > 0
        }
    }
}

/// The pinned value of a constant as far as it is a result of the crate: the tensor properties
/// without their descriptions in words, the kinds of crystal forms without their names.
fn result_part(pin: &ApiPin, pinned: &Value) -> Value {
    let mut v = pinned.clone();
    let Some(records) = v.as_object_mut() else {
        return v;
    };
    for record in records.values_mut() {
        let Some(r) = record.as_object_mut() else {
            continue;
        };
        match pin.name.as_str() {
            "TENSOR_PROPERTIES" => {
                r.remove("description");
            }
            "CRYSTAL_FORM_TYPES" => {
                r.remove("name");
            }
            _ => {}
        }
    }
    v
}

/// How the result of a pin compares with it.
enum Verdict {
    Agree,
    Deviation(&'static str),
    NotCompared(String),
    Disagree(String),
}

/// The verdict on the answer of the crate to a pin of a value.
fn verdict(pin: &ApiPin, pinned: &Value, answer: Answer) -> Verdict {
    let got = match answer {
        Answer::Value(got) => got,
        Answer::NotCompared(why) => return Verdict::NotCompared(why),
    };
    let pinned = result_part(pin, pinned);
    if let Some((entry, expected)) = pin_deviation(pin) {
        return if differs_as_recorded(&pin.name, expected, &got, &pinned) {
            Verdict::Deviation(entry)
        } else {
            Verdict::Disagree(format!(
                "{} {}: not the recorded difference {expected:?}: {got}",
                pin.entry, pin.name
            ))
        };
    }
    if compat::same(&got, &pinned) {
        return Verdict::Agree;
    }
    let listed = REORDERED
        .iter()
        .any(|(entry, name, _)| *entry == pin.entry && *name == pin.name);
    if listed && reordered(&got, &pinned) {
        return Verdict::Deviation(PROPERTY_ORDER);
    }
    let args = pin
        .args
        .as_ref()
        .map_or_else(String::new, |a| Value::from(a.clone()).to_string());
    Verdict::Disagree(format!(
        "{} {} {args}\n  got:    {got}\n  pinned: {pinned}",
        pin.entry, pin.name
    ))
}

#[test]
fn every_pin_of_a_value_agrees_or_is_listed() {
    let pins = api_pins();
    let entries: BTreeSet<&str> = pins.iter().map(|p| p.entry.as_str()).collect();
    assert_eq!(
        entries,
        BTreeSet::from(MAPPED),
        "every entry point is mapped"
    );

    let mut counts = BTreeMap::<(&str, &str), Counts>::new();
    let mut failures = Vec::new();
    let mut cited = BTreeSet::<&str>::new();
    let mut reasons = BTreeMap::<(&str, &str), BTreeSet<String>>::new();
    for pin in &pins {
        let c = counts.entry((&pin.entry, &pin.name)).or_default();
        let Outcome::Value(pinned) = &pin.outcome else {
            c.error += 1;
            continue;
        };
        let Some(answer) = compat::call(&pin.entry, &pin.name, pin.args.as_deref()) else {
            c.disagree += 1;
            failures.push(format!("{} {}: not mapped", pin.entry, pin.name));
            continue;
        };
        match verdict(pin, pinned, answer) {
            Verdict::Agree => c.agree += 1,
            Verdict::Deviation(entry) => {
                c.deviation += 1;
                cited.insert(entry);
            }
            Verdict::NotCompared(why) => {
                c.not_compared += 1;
                reasons
                    .entry((&pin.entry, &pin.name))
                    .or_default()
                    .insert(why);
            }
            Verdict::Disagree(failure) => {
                c.disagree += 1;
                failures.push(failure);
            }
        }
    }

    let mut summary = String::new();
    for ((entry, name), c) in &counts {
        writeln!(
            summary,
            "{entry} {name}: {} agree, {} deviation, {} not compared, {} disagree, {} error",
            c.agree, c.deviation, c.not_compared, c.disagree, c.error
        )
        .unwrap();
    }
    println!("{summary}");
    assert!(
        failures.is_empty(),
        "{} of {} pins disagree:\n{}\n\n{summary}",
        failures.len(),
        pins.len(),
        failures.join("\n")
    );

    let listed = |kind: fn(&Counts) -> usize| -> Vec<(&str, &str, usize)> {
        counts
            .iter()
            .filter(|(_, c)| kind(c) > 0)
            .map(|(&(e, n), c)| (e, n, kind(c)))
            .collect()
    };
    assert_eq!(
        listed(|c| c.not_compared),
        NOT_COMPARED,
        "{summary}\n{reasons:#?}"
    );
    let deviations: usize = counts.values().map(|c| c.deviation).sum();
    let reordered: usize = REORDERED.iter().map(|(.., n)| n).sum();
    assert_eq!(
        deviations,
        PIN_DEVIATIONS.len() + reordered,
        "every listed deviation is a pin"
    );
    for (entry, name, n) in REORDERED {
        assert_eq!(counts[&(entry, name)].deviation, n, "{entry} {name}");
    }
    let recorded = common::read("tests/pins/DEVIATIONS.md");
    for entry in cited {
        assert!(
            recorded.contains(entry),
            "DEVIATIONS.md records no {entry:?}"
        );
    }

    // Every pin is counted once, and every export of an entry point is mapped.
    let total: usize = counts
        .values()
        .map(|c| c.error + c.agree + c.deviation + c.not_compared)
        .sum();
    assert_eq!(total, pins.len());
    let exports = |entry: &str| counts.keys().filter(|(e, _)| *e == entry).count();
    assert_eq!(exports("symcrys"), 58);
    assert_eq!(exports("symcrys/magnetic"), 57);
    assert_eq!(exports("symcrys/plane"), 37);
}

#[test]
fn a_value_agrees_with_a_pin_within_its_rounding() {
    // Numbers within the rounding to 12 decimals, integers written either way.
    assert!(compat::same(
        &json!([0.866_025_403_784_438_6, 1.0]),
        &json!([0.866_025_403_784, 1])
    ));
    assert!(!compat::same(
        &json!(0.866_025_403_786),
        &json!(0.866_025_403_784)
    ));
    // The same keys and lengths.
    assert!(!compat::same(
        &json!({ "a": 1 }),
        &json!({ "a": 1, "b": 2 })
    ));
    assert!(!compat::same(&json!([1]), &json!([1, 2])));
    assert!(!compat::same(&json!("1"), &json!(1)));
    // Above 1, within the 12 decimals of the pin or 8 units of the last place, not relative to it.
    assert!(compat::same(
        &json!(109.471_220_634_491),
        &json!(109.471_220_634_491)
    ));
    assert!(!compat::same(
        &json!(109.471_220_634_58),
        &json!(109.471_220_634_491)
    ));
    // A number that is not finite, which `json!` writes as null, agrees with nothing.
    assert!(!compat::same(&json!(f64::NAN), &json!(null)));
    assert!(!compat::same(&json!([f64::INFINITY]), &json!([null])));
    // An integer beyond the range of i64 is not read, not saturated.
    assert!(compat::integer(&json!(9_223_372_036_854_775_808.0_f64)).is_err());
    assert_eq!(
        compat::integer(&json!(-9_223_372_036_854_775_808.0_f64)),
        Ok(i64::MIN)
    );
    assert_eq!(compat::integer(&json!(3.0)), Ok(3));
}

#[test]
fn the_pins_give_the_operations_and_generators_of_every_setting_of_every_point_group() {
    use symcrys_next::magnetic::MagneticPointGroup;
    use symcrys_next::{CatalogueKey, CrystalClass};
    let covered = |entry: &str, name: &str| -> BTreeSet<(String, u64)> {
        api_pins()
            .into_iter()
            .filter(|p| p.entry == entry && p.name == name)
            .filter_map(|p| {
                let args = p.args?;
                Some((args[0].as_str()?.to_string(), args[1]["setting"].as_u64()?))
            })
            .collect()
    };
    let classes: BTreeSet<(String, u64)> = CrystalClass::ALL
        .iter()
        .flat_map(|c| {
            c.settings()
                .iter()
                .map(|s| (c.to_string(), s.index() as u64))
        })
        .collect();
    let magnetic: BTreeSet<(String, u64)> = MagneticPointGroup::ALL
        .iter()
        .flat_map(|g| {
            g.settings()
                .iter()
                .map(|s| (g.to_string(), s.index() as u64))
        })
        .collect();
    assert_eq!((classes.len(), magnetic.len()), (50, 206));
    for name in ["operations", "generators"] {
        assert_eq!(covered("symcrys", name), classes, "{name}");
        assert_eq!(covered("symcrys/magnetic", name), magnetic, "{name}");
    }
}

#[test]
fn the_pins_give_every_plane_group_and_every_setting_of_every_plane_point_group() {
    use symcrys_next::CatalogueKey;
    use symcrys_next::plane::{PlaneGroup, PlanePointGroup};
    // The key and setting of each pin of an export whose second argument has the field `kind`.
    let covered = |name: &str, kind: Option<&str>| -> BTreeSet<(String, u64)> {
        api_pins()
            .into_iter()
            .filter(|p| p.entry == "symcrys/plane" && p.name == name)
            .filter_map(|p| {
                let args = p.args?;
                let given = args.get(1).and_then(Value::as_object);
                if kind.is_some_and(|k| !given.is_some_and(|o| o.contains_key(k))) {
                    return None;
                }
                let options = args.iter().skip(1).find(|a| a.get("setting").is_some());
                let setting = options.map_or(Some(1), |o| o["setting"].as_u64())?;
                Some((args[0].as_str()?.to_string(), setting))
            })
            .collect()
    };
    let groups: BTreeSet<(String, u64)> =
        PlaneGroup::ALL.iter().map(|g| (g.to_string(), 1)).collect();
    let settings: BTreeSet<(String, u64)> = PlanePointGroup::ALL
        .iter()
        .flat_map(|p| {
            p.settings()
                .iter()
                .map(|s| (p.to_string(), s.index() as u64))
        })
        .collect();
    assert_eq!((groups.len(), settings.len()), (17, 11));
    let both: BTreeSet<(String, u64)> = groups.union(&settings).cloned().collect();
    for name in [
        "operations",
        "generators",
        "describeOperations",
        "wyckoffPositions",
        "symbol",
    ] {
        assert_eq!(covered(name, None), both, "{name}");
    }
    assert_eq!(covered("crystalForms", None), settings);
    for name in ["planeGroup", "asymmetricUnit", "symmetryElements"] {
        assert_eq!(covered(name, None), groups, "{name}");
    }
    for name in ["siteSymmetry", "orbit", "wyckoffPosition"] {
        assert_eq!(covered(name, Some("point")), groups, "{name}");
        assert_eq!(covered(name, Some("uv")), settings, "{name}");
        assert_eq!(covered(name, Some("hk")), settings, "{name}");
    }
}

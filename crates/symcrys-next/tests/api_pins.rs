//! Every pin of `api.pins.json` of an entry point the compatibility layer maps (`common::compat`)
//! is replayed through the public API of the crate: its answer agrees with the pinned one, or the
//! pin is a deviation that `tests/pins/DEVIATIONS.md` records, or one the public API gives no
//! answer for. Deviations and unsupported pins are listed here by export with their counts, so
//! that none is skipped silently.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use common::compat::{self, Answer};
use common::pins::{Outcome, api_pins};

/// The entry points the layer maps.
const MAPPED: [&str; 1] = ["symcrys"];

/// The entry points the layer does not map yet.
const NOT_MAPPED: [&str; 2] = ["symcrys/magnetic", "symcrys/plane"];

/// The pins whose difference from symcrys `tests/pins/DEVIATIONS.md` records: entry point,
/// export, number of pins.
const DEVIATIONS: [(&str, &str, usize); 2] = [
    ("symcrys", "CRYSTAL_FORM_TYPES", 1),
    ("symcrys", "TENSOR_PROPERTIES", 1),
];

/// The pins the public API gives no answer for: entry point, export, number of pins.
const UNSUPPORTED: [(&str, &str, usize); 0] = [];

/// The answers to the pins of one export.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Counts {
    agree: usize,
    deviation: usize,
    unsupported: usize,
    disagree: usize,
}

#[test]
fn every_pin_of_a_mapped_entry_point_agrees_or_is_listed() {
    let pins = api_pins();
    let entries: BTreeSet<&str> = pins.iter().map(|p| p.entry.as_str()).collect();
    let listed: BTreeSet<&str> = MAPPED.iter().chain(&NOT_MAPPED).copied().collect();
    assert_eq!(
        entries, listed,
        "every entry point is mapped or listed as not mapped"
    );

    let mut counts = BTreeMap::<(&str, &str), Counts>::new();
    let mut failures = Vec::new();
    let mut cited = BTreeSet::<&str>::new();
    let mut reasons = BTreeMap::<(&str, &str), BTreeSet<&str>>::new();
    for pin in &pins {
        if !MAPPED.contains(&pin.entry.as_str()) {
            continue;
        }
        let c = counts.entry((&pin.entry, &pin.name)).or_default();
        let Some(answer) = compat::call(&pin.entry, &pin.name, pin.args.as_deref()) else {
            c.disagree += 1;
            failures.push(format!("{} {}: not mapped", pin.entry, pin.name));
            continue;
        };
        match answer {
            Answer::Deviation(entry) => {
                c.deviation += 1;
                cited.insert(entry);
            }
            Answer::Unsupported(why) => {
                c.unsupported += 1;
                reasons
                    .entry((&pin.entry, &pin.name))
                    .or_default()
                    .insert(why);
            }
            got if compat::agree(&got, &pin.outcome) => c.agree += 1,
            got => {
                c.disagree += 1;
                let pinned = match &pin.outcome {
                    Outcome::Value(v) => v.to_string(),
                    Outcome::Error { class, message } => format!("{class}: {message}"),
                };
                failures.push(format!(
                    "{} {} {}\n  got:    {got:?}\n  pinned: {pinned}",
                    pin.entry,
                    pin.name,
                    pin.args
                        .as_ref()
                        .map_or_else(String::new, |a| serde_json::Value::from(a.clone())
                            .to_string()),
                ));
            }
        }
    }

    let mut summary = String::new();
    for ((entry, name), c) in &counts {
        writeln!(
            summary,
            "{entry} {name}: {} agree, {} deviation, {} unsupported, {} disagree",
            c.agree, c.deviation, c.unsupported, c.disagree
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
    assert_eq!(listed(|c| c.deviation), DEVIATIONS, "{summary}");
    assert_eq!(listed(|c| c.unsupported), UNSUPPORTED, "{reasons:#?}");
    let recorded = common::read("tests/pins/DEVIATIONS.md");
    for entry in cited {
        assert!(
            recorded.contains(entry),
            "DEVIATIONS.md records no {entry:?}"
        );
    }

    // Every pin of a mapped entry point is replayed, and every export of it is mapped.
    let replayed: usize = counts
        .values()
        .map(|c| c.agree + c.deviation + c.unsupported)
        .sum();
    let mapped = pins
        .iter()
        .filter(|p| MAPPED.contains(&p.entry.as_str()))
        .count();
    assert_eq!(replayed, mapped);
    let exports = |entry: &str| counts.keys().filter(|(e, _)| *e == entry).count();
    assert_eq!(exports("symcrys"), 58);
}

#[test]
fn a_value_agrees_with_a_pin_within_its_rounding_and_a_refusal_with_a_pinned_error() {
    use serde_json::json;
    let error = Outcome::Error {
        class: "RangeError".into(),
        message: "a message of symcrys".into(),
    };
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
    // Numbers in messages as JavaScript writes them.
    for (x, text) in [
        (1e-5, "0.00001"),
        (1e-6, "0.000001"),
        (1e-7, "1e-7"),
        (1.5e-7, "1.5e-7"),
        (0.037_037_037_037_037_18, "0.03703703703703718"),
        (2.0, "2"),
        (-0.5, "-0.5"),
        (1e21, "1e+21"),
        (1e20, "100000000000000000000"),
    ] {
        assert_eq!(compat::js_number(x), text, "{x}");
    }
    // A refusal agrees with a RangeError of the same message, and with nothing else.
    assert!(compat::agree(
        &Answer::Error("a message of symcrys".into()),
        &error
    ));
    assert!(!compat::agree(
        &Answer::Error("another message".into()),
        &error
    ));
    let type_error = Outcome::Error {
        class: "TypeError".into(),
        message: "a message of symcrys".into(),
    };
    assert!(!compat::agree(
        &Answer::Error("a message of symcrys".into()),
        &type_error
    ));
    assert!(!compat::agree(&Answer::Value(json!(1)), &error));
    assert!(!compat::agree(
        &Answer::Error("refused".into()),
        &Outcome::Value(json!(1))
    ));
}

#[test]
fn the_tensor_properties_are_those_of_symcrys_without_their_descriptions() {
    let pin = api_pins()
        .into_iter()
        .find(|p| p.entry == "symcrys" && p.name == "TENSOR_PROPERTIES")
        .expect("a pin of TENSOR_PROPERTIES");
    let Outcome::Value(mut pinned) = pin.outcome else {
        panic!("TENSOR_PROPERTIES is a value")
    };
    // Every property has a description in symcrys, and that is all the crate leaves out.
    for (name, entry) in pinned.as_object_mut().unwrap() {
        let removed = entry.as_object_mut().unwrap().remove("description");
        assert!(removed.is_some_and(|d| d.is_string()), "{name}");
    }
    assert!(compat::same(&compat::symcrys::tensor_properties(), &pinned));
}

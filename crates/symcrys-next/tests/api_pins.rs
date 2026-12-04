//! Every pin of `api.pins.json` of an entry point the compatibility layer maps (`common::compat`)
//! is replayed through the public API of the crate: its answer agrees with the pinned one, or the
//! pin is a deviation that `tests/pins/DEVIATIONS.md` records, or one the public API gives no
//! answer for. Deviations and unsupported pins are listed here by export with their counts, so
//! that none is skipped silently.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use common::compat::plane::deviation::{CALLER, DIRECTIONS, DISTANCES, ELEMENTS, POINTS, SETTING};
use common::compat::{self, Answer, SYMOP_DEVIATION};
use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::{Value, json};

/// The entry points the layer maps.
const MAPPED: [&str; 3] = ["symcrys", "symcrys/magnetic", "symcrys/plane"];

/// The entry points the layer does not map yet.
const NOT_MAPPED: [&str; 0] = [];

/// The pins whose difference from symcrys `tests/pins/DEVIATIONS.md` records: entry point,
/// export, number of pins. Of the plane: the point of `p4gm` on the boundary of its tolerance
/// (`siteSymmetry`, `orbit`, `wyckoffPosition`); for `wyckoffDistances` the four pins at 0.5,0
/// where points of a position are equally near and symcrys names another than the least, and the
/// basis too oblique for doubles.
const DEVIATIONS: [(&str, &str, usize); 8] = [
    ("symcrys", "CRYSTAL_FORM_TYPES", 1),
    ("symcrys", "TENSOR_PROPERTIES", 1),
    ("symcrys/magnetic", "TENSOR_PROPERTIES", 1),
    ("symcrys/plane", "CRYSTAL_FORM_TYPES", 1),
    ("symcrys/plane", "orbit", 1),
    ("symcrys/plane", "siteSymmetry", 1),
    ("symcrys/plane", "wyckoffDistances", 5),
    ("symcrys/plane", "wyckoffPosition", 1),
];

/// How a pin of [`PIN_DEVIATIONS`] differs from the crate's answer, as `tests/pins/DEVIATIONS.md`
/// records it.
#[derive(Debug, Clone, Copy)]
enum Expected {
    /// The point lies within rounding of the tolerance from a mirror line: on it for the crate,
    /// in the position c of multiplicity 4, off it for symcrys, in the general position d of 8.
    OnTheLine,
    /// Two points of the position `letter` are equally near: the crate names the least, `least`,
    /// symcrys the other; every other record, and the distance, agree.
    Tie {
        letter: &'static str,
        least: [f64; 2],
    },
    /// symcrys refuses the basis as too oblique to be reduced in doubles; the crate answers.
    TooOblique,
}

/// The pins whose answer differs from the pinned one as `tests/pins/DEVIATIONS.md` records for
/// these inputs: entry point, export, arguments, the first words of the entry, and the difference
/// each must show; every other pin of the export is compared.
const PIN_DEVIATIONS: [(&str, &str, &str, &str, Expected); 8] = [
    (
        "symcrys/plane",
        "siteSymmetry",
        r#"["p4gm",{"point":[0.50008,0.00006]},{"tolerance":0.00001}]"#,
        POINTS,
        Expected::OnTheLine,
    ),
    (
        "symcrys/plane",
        "orbit",
        r#"["p4gm",{"point":[0.50008,0.00006]},{"tolerance":0.00001}]"#,
        POINTS,
        Expected::OnTheLine,
    ),
    (
        "symcrys/plane",
        "wyckoffPosition",
        r#"["p4gm",{"point":[0.50008,0.00006]},{"tolerance":0.00001}]"#,
        POINTS,
        Expected::OnTheLine,
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p4mm",{"point":[0.5,0]}]"#,
        DISTANCES,
        Expected::Tie {
            letter: "f",
            least: [0.25, 0.25],
        },
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p31m",{"point":[0.5,0]}]"#,
        DISTANCES,
        Expected::Tie {
            letter: "b",
            least: [1.0 / 3.0, 2.0 / 3.0],
        },
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p6",{"point":[0.5,0]}]"#,
        DISTANCES,
        Expected::Tie {
            letter: "b",
            least: [1.0 / 3.0, 2.0 / 3.0],
        },
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p6mm",{"point":[0.5,0]}]"#,
        DISTANCES,
        Expected::Tie {
            letter: "b",
            least: [1.0 / 3.0, 2.0 / 3.0],
        },
    ),
    (
        "symcrys/plane",
        "wyckoffDistances",
        r#"["p2",{"point":[0.1,0.2]},{"basis":[[1e-10,1000000],[0,1000000]]}]"#,
        DISTANCES,
        Expected::TooOblique,
    ),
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

/// The entry of `tests/pins/DEVIATIONS.md` that records the difference of this pin, and the
/// difference, where it is listed in [`PIN_DEVIATIONS`].
fn pin_deviation(pin: &ApiPin) -> Option<(&'static str, Expected)> {
    let args = serde_json::Value::from(pin.args.clone()?);
    PIN_DEVIATIONS
        .iter()
        .find(|(entry, name, given, ..)| {
            *entry == pin.entry
                && *name == pin.name
                && serde_json::from_str::<serde_json::Value>(given)
                    .ok()
                    .as_ref()
                    == Some(&args)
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

/// Whether the crate's answer to a pin of [`PIN_DEVIATIONS`] differs from the pinned one as
/// `expected` says, and agrees with it otherwise; why not, where it does not.
fn differs_as_recorded(
    name: &str,
    expected: Expected,
    got: &Answer,
    pinned: &Outcome,
) -> Result<(), String> {
    let differs = match (expected, got, pinned) {
        (Expected::OnTheLine, Answer::Value(got), Outcome::Value(pinned)) => match name {
            "siteSymmetry" => got["multiplicity"] == 4 && pinned["multiplicity"] == 8,
            "orbit" => {
                got.as_array().map(Vec::len) == Some(4)
                    && pinned.as_array().map(Vec::len) == Some(8)
            }
            _ => got["letter"] == "c" && pinned["letter"] == "d",
        },
        (Expected::Tie { letter, least }, Answer::Value(got), Outcome::Value(pinned)) => {
            let (got, pinned) = (got.as_array(), pinned.as_array());
            got.zip(pinned).is_some_and(|(got, pinned)| {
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
            })
        }
        (Expected::TooOblique, Answer::Value(_), Outcome::Error { message, .. }) => {
            message.contains("too oblique to be reduced in doubles")
        }
        _ => false,
    };
    if differs {
        Ok(())
    } else {
        Err(format!("not the recorded difference {expected:?}: {got:?}"))
    }
}

/// How the answer to a pin compares with it.
enum Verdict {
    Agree,
    Deviation(&'static str),
    Unsupported(&'static str),
    Disagree(String),
}

/// The verdict on the answer to a pin: a pin of [`PIN_DEVIATIONS`] by its recorded difference, a
/// deviation or an unsupported pin as the layer answers it, or the comparison with the pinned
/// outcome.
fn verdict(pin: &ApiPin, answer: Answer) -> Verdict {
    if let Some((entry, expected)) = pin_deviation(pin) {
        return match differs_as_recorded(&pin.name, expected, &answer, &pin.outcome) {
            Ok(()) => Verdict::Deviation(entry),
            Err(why) => Verdict::Disagree(format!("{} {}: {why}", pin.entry, pin.name)),
        };
    }
    match answer {
        Answer::Deviation(entry) => Verdict::Deviation(entry),
        Answer::Unsupported(why) => Verdict::Unsupported(why),
        got if compat::agree(&got, &pin.outcome) => Verdict::Agree,
        got => {
            let pinned = match &pin.outcome {
                Outcome::Value(v) => v.to_string(),
                Outcome::Error { class, message } => format!("{class}: {message}"),
            };
            let args = pin.args.as_ref().map_or_else(String::new, |a| {
                serde_json::Value::from(a.clone()).to_string()
            });
            Verdict::Disagree(format!(
                "{} {} {args}\n  got:    {got:?}\n  pinned: {pinned}",
                pin.entry, pin.name
            ))
        }
    }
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
        match verdict(pin, answer) {
            Verdict::Agree => c.agree += 1,
            Verdict::Deviation(entry) => {
                c.deviation += 1;
                cited.insert(entry);
            }
            Verdict::Unsupported(why) => {
                c.unsupported += 1;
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
    assert_eq!(exports("symcrys/magnetic"), 57);
    assert_eq!(exports("symcrys/plane"), 37);
}

#[test]
fn a_value_agrees_with_a_pin_within_its_rounding_and_a_refusal_with_a_pinned_error() {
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
        (5e-6, "0.000005"),
        (1e17, "100000000000000000"),
        (1.234_567_890_123_456_8e20, "123456789012345680000"),
        (-0.0, "0"),
        (f64::INFINITY, "Infinity"),
        (f64::NEG_INFINITY, "-Infinity"),
        (f64::NAN, "NaN"),
    ] {
        assert_eq!(compat::js_number(x), text, "{x}");
    }
    // Echoed arguments as `JSON.stringify` writes them.
    assert_eq!(
        compat::js_json(&json!([[5e-6, 1, -2.5], { "a": 1e17 }])),
        "[[0.000005,1,-2.5],{\"a\":100000000000000000}]"
    );
    // An integer beyond the range of i64 is refused, not saturated.
    assert!(compat::integer(&json!(9_223_372_036_854_775_808.0_f64)).is_err());
    assert_eq!(
        compat::integer(&json!(-9_223_372_036_854_775_808.0_f64)),
        Ok(i64::MIN)
    );
    assert_eq!(compat::integer(&json!(3.0)), Ok(3));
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
    for (entry, ours) in [
        ("symcrys", compat::symcrys::tensor_properties()),
        ("symcrys/magnetic", compat::magnetic::tensor_properties()),
    ] {
        let pin = api_pins()
            .into_iter()
            .find(|p| p.entry == entry && p.name == "TENSOR_PROPERTIES")
            .expect("a pin of TENSOR_PROPERTIES");
        let Outcome::Value(mut pinned) = pin.outcome else {
            panic!("TENSOR_PROPERTIES is a value")
        };
        // Every property has a description in symcrys, and that is all the crate leaves out.
        for (name, entry) in pinned.as_object_mut().unwrap() {
            let removed = entry.as_object_mut().unwrap().remove("description");
            assert!(removed.is_some_and(|d| d.is_string()), "{name}");
        }
        assert!(compat::same(&ours, &pinned), "{entry}");
    }
}

#[test]
fn the_layer_refuses_options_symcrys_refuses_and_reads_the_others_through_the_crate() {
    let call =
        |name: &str, args: Value| compat::call("symcrys", name, Some(args.as_array().unwrap()));
    // An option a function does not take, as symcrys's `checkOptions` refuses it.
    assert_eq!(
        call("operations", json!(["2", { "settng": 3 }])),
        Some(Answer::Error(
            "operations takes the options setting, axes, uniqueAxis, not \"settng\"".into()
        ))
    );
    // The setting a symbol names with a criterion, read with the crate's spellings.
    assert_eq!(
        call("findPointGroup", json!(["−3m", { "axes": "rhombohedral" }])),
        Some(Answer::Value(json!({ "key": "-3m", "setting": 3 })))
    );
    // The tolerance of a rotation is that of the options.
    let tilted = json!([[1.0, 2e-3, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let spec = json!({ "rank": 1, "kind": "polar", "intrinsic": "none" });
    assert!(matches!(
        call(
            "rotateTensor",
            json!([[1, 0, 0], tilted, spec, { "tolerance": 0.01 }])
        ),
        Some(Answer::Value(_))
    ));
    assert!(matches!(
        call("rotateTensor", json!([[1, 0, 0], tilted, spec])),
        Some(Answer::Error(_))
    ));
    // Options given as null, and fields a record does not take, are refused.
    assert!(matches!(
        call("operations", json!(["2", null])),
        Some(Answer::Error(_))
    ));
    assert!(matches!(
        call("operations", json!(["2"])),
        Some(Answer::Value(_))
    ));
    assert_eq!(
        call(
            "tensorForm",
            json!(["mmm", { "rank": 2, "kind": "polar", "intrinsic": "none", "timeparity": "odd" }])
        ),
        Some(Answer::Error(
            "Unknown field \"timeparity\" of a tensor specification (rank, kind, timeParity, \
             intrinsic)"
                .into()
        ))
    );
    assert!(matches!(
        call(
            "changeOfCoordinates",
            json!([{ "linearPart": [[1, 0, 0], [0, 1, 0], [0, 0, 1]], "originshift": [0, 0, 0] }, {}])
        ),
        Some(Answer::Error(_))
    ));
    assert!(matches!(
        call("cellTransformation", json!(["cP", { "centring": "F" }, {}])),
        Some(Answer::Error(_))
    ));
    // An operation with time reversal is refused on the crystal classes.
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    assert!(matches!(
        call("pointGroupOf", json!([[{ "cartesian": identity, "timeReversal": true }]])),
        Some(Answer::Error(m)) if m.starts_with("Operation 0 is combined with time reversal")
    ));
    assert!(matches!(
        call("isCentrosymmetricOf", json!([[{ "cartesian": identity, "timeReversal": "yes" }]])),
        Some(Answer::Error(m)) if m == "Operation 0: timeReversal must be false or absent, not \"yes\""
    ));
    // The records before the options, as symcrys checks them.
    assert!(matches!(
        call(
            "residualOperationsOf",
            json!([[{ "matrix": identity, "timeReversal": true }], identity, { "tol": 1 }])
        ),
        Some(Answer::Error(m)) if m.starts_with("Operation 0 is combined with time reversal")
    ));
    // Cells symcrys's `cellKey` refuses.
    for (lattice, cell) in [
        ("oI", json!({ "centring": "P", "setting": "cab" })),
        (
            "hR",
            json!({ "centring": "C", "cell": 1, "setting": "reverse" }),
        ),
        ("hR", json!({ "axes": "rhombohedral", "cell": 2 })),
        ("hR", json!({ "axes": "foo" })),
        ("cP", json!({ "centring": null })),
    ] {
        assert!(
            matches!(
                call("cellTransformation", json!([lattice, cell, {}])),
                Some(Answer::Error(_))
            ),
            "{lattice} {cell}"
        );
    }
    // The orbit of a Cartesian direction on a key is a recorded deviation.
    assert_eq!(
        call("orbit", json!(["mmm", { "cartesian": [1, 0, 0] }])),
        Some(Answer::Deviation(
            "A Cartesian direction on a setting of a point group"
        ))
    );
}

#[test]
fn the_magnetic_layer_takes_time_reversal_where_symcrys_does() {
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    let magnetic = |name: &str, args: Value| {
        compat::call("symcrys/magnetic", name, Some(args.as_array().unwrap()))
    };
    assert_eq!(
        magnetic(
            "pointGroupOf",
            json!([[
                { "cartesian": identity, "timeReversal": false },
                { "cartesian": identity, "timeReversal": true }
            ]])
        ),
        Some(Answer::Value(json!({ "key": "11'", "setting": 1 })))
    );
    assert_eq!(
        magnetic("operations", json!(["21'", { "settng": 1 }])),
        Some(Answer::Error(
            "operations takes the options setting, axes, uniqueAxis, not \"settng\"".into()
        ))
    );
    // Time reversal is required where symcrys requires it, optional where it may be left out, and
    // given for every operation of a change of coordinates or for none.
    assert!(matches!(
        magnetic("pointGroupOf", json!([[{ "cartesian": identity }]])),
        Some(Answer::Error(m)) if m.starts_with("Operation 0: timeReversal must be true or false, not undefined")
    ));
    assert!(matches!(
        magnetic("orbitOf", json!([[{ "cartesian": identity }], [1, 0, 0]])),
        Some(Answer::Value(_))
    ));
    assert_eq!(
        magnetic(
            "orbitOf",
            json!([[{ "cartesian": identity, "timeReversal": null }], [1, 0, 0]])
        ),
        Some(Answer::Error(
            "orbitOf: operation 0: timeReversal must be true, false or absent, not null".into()
        ))
    );
    let change = json!({ "linearPart": identity });
    assert_eq!(
        magnetic(
            "changeOfCoordinates",
            json!([change, { "operations": [
                { "matrix": identity, "timeReversal": true },
                { "matrix": identity }
            ] }])
        ),
        Some(Answer::Error(
            "changeOfCoordinates: operation 0 has timeReversal and operation 1 has not: give \
             timeReversal for every operation or for none"
                .into()
        ))
    );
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
fn the_layers_refuse_what_symcrys_refuses_with_its_messages() {
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    let call =
        |name: &str, args: Value| compat::call("symcrys", name, Some(args.as_array().unwrap()));
    let magnetic = |name: &str, args: Value| {
        compat::call("symcrys/magnetic", name, Some(args.as_array().unwrap()))
    };
    // The fields and matrices of the records before their time reversal, as symcrys checks them.
    assert_eq!(
        magnetic(
            "pointGroupOf",
            json!([[{ "cartesian": identity, "foo": 1 }]])
        ),
        Some(Answer::Error(
            "Operation 0 has the unknown field \"foo\" (it takes matrix, cartesian, timeReversal)"
                .into()
        ))
    );
    // A time parity of another convention, with the name it stands for.
    assert_eq!(
        magnetic(
            "tensorForm",
            json!(["1", { "rank": 1, "kind": "polar", "timeParity": "c", "intrinsic": "none" }])
        ),
        Some(Answer::Error(
            "The time parity of a tensor is 'even' or 'odd', not \"c\" ('c' is 'odd')".into()
        ))
    );
    // A magnetic key where a crystal class is asked for.
    assert!(matches!(
        call("pointGroup", json!(["4'"])),
        Some(Answer::Error(m)) if m.starts_with("\"4'\" is a magnetic point group, not a crystal class")
    ));
    // W within the tolerance of integers, which symcrys reads as those integers, is the recorded
    // deviation.
    assert_eq!(
        magnetic(
            "changeOfCoordinates",
            json!([{ "linearPart": identity }, { "operations": [
                { "matrix": [[0.999_999_999_999_9, 0, 0], [0, 1, 0], [0, 0, 1]] }
            ] }])
        ),
        Some(Answer::Deviation(
            "An operation (`SymOp`) has an integer matrix W"
        ))
    );
    // The specification of a Voigt array before its factors.
    assert_eq!(
        magnetic(
            "toVoigt",
            json!([vec![0; 9], { "rank": 2, "kind": "polar", "timeParity": "x", "intrinsic": "symmetric-first-pair" }])
        ),
        Some(Answer::Error(
            "The time parity of a tensor is 'even' or 'odd', not \"x\"".into()
        ))
    );
    // A matrix W of a changed operation that is not unimodular.
    assert_eq!(
        magnetic(
            "changeOfCoordinates",
            json!([{ "linearPart": identity }, { "operations": [
                { "matrix": [[2, 0, 0], [0, 1, 0], [0, 0, 1]] }
            ] }])
        ),
        Some(Answer::Error(
            "changeOfCoordinates: the matrix W of operation 0 has det W = ±1, not \
             [[2,0,0],[0,1,0],[0,0,1]]"
                .into()
        ))
    );
    // A Voigt array of a named property without factors is the recorded deviation, where the
    // crate answers with them; where it refuses, its refusal is the answer.
    assert!(matches!(
        magnetic("toVoigt", json!([[1, 2, 3], "piezomagnetic"])),
        Some(Answer::Error(_))
    ));
    assert_eq!(
        magnetic("toVoigt", json!([vec![0; 27], "piezomagnetic"])),
        Some(Answer::Deviation("A tensor is a value checked once"))
    );
}

#[test]
fn the_kinds_of_edge_forms_are_those_of_symcrys_with_their_names_in_lower_case() {
    use symcrys_next::plane::PlaneCrystalFormType;
    let pin = api_pins()
        .into_iter()
        .find(|p| p.entry == "symcrys/plane" && p.name == "CRYSTAL_FORM_TYPES")
        .expect("a pin of CRYSTAL_FORM_TYPES");
    let Outcome::Value(Value::Object(pinned)) = pin.outcome else {
        panic!("CRYSTAL_FORM_TYPES is a map")
    };
    let ours: BTreeSet<String> = PlaneCrystalFormType::ALL
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(pinned.keys().cloned().collect::<BTreeSet<_>>(), ours);
    // The number of edges is the same; the one name of each kind differs in its case only.
    for &t in PlaneCrystalFormType::ALL {
        let p = &pinned[&t.to_string()];
        assert_eq!(p["edges"], json!(t.edges()), "{t}");
        let name = p["name"].as_str().unwrap().to_lowercase();
        assert_eq!(t.names(), [name.as_str()], "{t}");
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

/// The answer of the layer of `symcrys/plane` to a call.
fn plane(name: &str, args: &Value) -> Option<Answer> {
    compat::call("symcrys/plane", name, Some(args.as_array().unwrap()))
}

/// Asserts that the layer of `symcrys/plane` refuses a call with the message.
fn refused(name: &str, args: &Value, message: &str) {
    assert_eq!(
        plane(name, args),
        Some(Answer::Error(message.into())),
        "{name} {args}"
    );
}

#[test]
fn the_plane_layer_refuses_keys_settings_and_forms_as_symcrys_refuses_them() {
    // Options and keys of the other kind, or of no group.
    refused(
        "operations",
        &json!(["p2", { "settng": 1 }]),
        "operations takes the options setting, not \"settng\"",
    );
    refused(
        "planeGroup",
        &json!(["2mm"]),
        "planeGroup takes the key of a plane group, not of the point group 2mm",
    );
    refused(
        "pointGroup",
        &json!(["p2"]),
        "pointGroup takes the key of a plane point group; p2 is a plane group (planeGroup)",
    );
    refused(
        "operations",
        &json!(["P2mg"]),
        "Unknown plane group or plane point group: \"P2mg\"",
    );
    refused(
        "settings",
        &json!(["x"]),
        "Unknown plane point group: \"x\"",
    );
    refused("findPlaneGroup", &json!([3]), "A symbol is a string, not 3");
    // Settings a key does not have, read by the crate.
    refused(
        "operations",
        &json!(["p2mg", { "setting": 2 }]),
        "The plane group p2mg has no setting 2",
    );
    refused(
        "operations",
        &json!(["3m", { "setting": "foo" }]),
        "The plane point group 3m has no setting \"foo\" (settings: 3m1, 31m)",
    );
    refused(
        "symbol",
        &json!(["pm", { "setting": "foo" }]),
        "The plane group pm has no setting \"foo\" (its symbols: pm, p1m1)",
    );
    refused(
        "operations",
        &json!(["3m", { "setting": 1.5 }]),
        "The plane point group 3m has no setting 1.5",
    );
    refused(
        "symbol",
        &json!(["pm", { "form": "schoenflies" }]),
        "Unknown symbol form: \"schoenflies\" (short or full)",
    );
    assert_eq!(
        plane("symbol", &json!(["pm", { "form": null }])),
        Some(Answer::Value(json!("pm")))
    );
}

#[test]
fn the_plane_layer_refuses_sites_and_records_as_symcrys_refuses_them() {
    // The input of a site, of the kind of the key, by one field.
    refused(
        "siteSymmetry",
        &json!(["p2", { "uv": [1, 0] }]),
        "siteSymmetry of a plane group takes a point { point }, not { uv } (that is for a plane \
         point group)",
    );
    refused(
        "siteSymmetry",
        &json!(["2", { "point": [0, 0] }]),
        "siteSymmetry of a plane point group takes a lattice direction { uv } or an edge { hk }, \
         not a point (that is for a plane group)",
    );
    refused(
        "orbit",
        &json!(["2", { "hk": [1, 0], "uv": [1, 0] }]),
        "orbit takes a point { point } (lattice coordinates x, y), a lattice direction { uv } or \
         an edge { hk }, by one field, not {\"hk\":[1,0],\"uv\":[1,0]}",
    );
    refused(
        "siteSymmetry",
        &json!(["2", { "uv": [0, 0] }]),
        "A lattice direction [uv] is two integers, not both zero, not [0,0]",
    );
    refused(
        "siteSymmetry",
        &json!(["p2", { "point": [0, 0] }, { "tolerance": 0.6 }]),
        "The tolerance must be a number above 0 and below 0.5, not 0.6",
    );
    // A caller's records and their reading.
    refused(
        "siteSymmetryOf",
        &json!([
            [{ "matrix": [[1, 0], [0, 1]], "translation": [0, 0], "timeReversal": false }],
            { "point": [0.2, 0.3] }
        ]),
        "siteSymmetryOf: operation 0 has the unknown field \"timeReversal\" (it takes matrix, \
         translation)",
    );
    refused(
        "describeOperationsOf",
        &json!([[{ "matrix": [[0.5, 0], [0, 1]], "translation": [0, 0] }]]),
        "The matrix of a plane operation has integer entries, not [[0.5,0],[0,1]]",
    );
    refused(
        "planeGroupOf",
        &json!([[{ "matrix": [[0, 1], [1, 0]], "translation": [0, 0] }]]),
        "The linear parts of the operations are those of the plane point group m, but in no \
         conventional cell: give the operations in a conventional cell of their lattice",
    );
    refused(
        "planeGroupOf",
        &json!([[{ "matrix": [[1, 0], [0, 1]], "translation": [0.25, 0.75] }]]),
        "The operations hold the translation x+1/4,y+3/4 besides the integer translations: give \
         them in a conventional cell of their lattice",
    );
    refused(
        "residualOperationsOf",
        &json!([[{ "matrix": [[1, 0], [0, 1]], "timeReversal": true }], [[1, 0], [0, 1]]]),
        "residualOperationsOf: operation 0 has timeReversal true; the plane has no time reversal \
         (leave timeReversal out or set it false)",
    );
    refused(
        "residualOperationsOf",
        &json!([[{ "matrix": [[2, 0], [0, 1]] }], [[1, 0], [0, 1]]]),
        "residualOperationsOf: the matrix of operation 0 has the determinant 2, not ±1: it is no \
         operation of a lattice: [[2,0],[0,1]]",
    );
    refused(
        "residualOperationsOf",
        &json!([[{ "matrix": [[1, 0], [0, 1]] }], [[1, 0], [0, 0]]]),
        "residualOperationsOf: singular basis [[1,0],[0,0]]",
    );
}

#[test]
fn the_plane_layer_refuses_bases_boxes_and_changes_of_coordinates_as_symcrys_refuses_them() {
    // The basis of the Wyckoff distances against the group, before the point.
    let contradicted = "wyckoffDistances: the basis [[2,0],[0,3]] contradicts the cell \
                        restrictions of p4mm (square; cellRestrictions('square')): the operation \
                        [[0,-1],[1,0]] of the group does not keep its metric within the \
                        tolerance 0.00001; pass a basis of the conventional cell";
    for point in [json!([0.1, 0.2]), json!([0.1])] {
        refused(
            "wyckoffDistances",
            &json!(["p4mm", { "point": point }, { "basis": [[2, 0], [0, 3]] }]),
            contradicted,
        );
    }
    // Boxes, crystal systems, bases and changes of coordinates.
    refused(
        "symmetryElements",
        &json!(["p2", { "box": [[1, 0], [0, 1]] }]),
        "A box is two corners [[x0, y0], [x1, y1]] with x0 <= x1 and y0 <= y1, not \
         [[1,0],[0,1]]",
    );
    refused(
        "cellRestrictions",
        &json!(["trigonal"]),
        "Unknown crystal system of the plane: \"trigonal\" (oblique, rectangular, square, \
         hexagonal)",
    );
    refused(
        "metricTensor",
        &json!([[[1, 0], [0, 0]]]),
        "metricTensor: singular basis [[1,0],[0,0]]",
    );
    refused(
        "changeOfCoordinates",
        &json!([{ "linearPart": [[1, 0], [0, 0]] }, {}]),
        "changeOfCoordinates: the linear part P is singular (det P = 0)",
    );
    refused(
        "changeOfCoordinates",
        &json!([
            { "linearPart": [[1, 0], [0, 1]] },
            { "operations": [{ "matrix": [[2, 0], [0, 1]] }] }
        ]),
        "changeOfCoordinates: the matrix W of operation 0 has det W = ±1, not [[2,0],[0,1]]",
    );
    refused(
        "changeOfCoordinates",
        &json!([
            { "linearPart": [[1, 0], [0, 1]] },
            { "operations": [{ "matrix": [[1, 0], [0, 1]], "timeReversal": false }] }
        ]),
        "changeOfCoordinates: operation 0 has the unknown field \"timeReversal\" (it takes \
         matrix, translation)",
    );
}

/// Asserts that the layer of `symcrys/plane` answers a call with the recorded deviation `entry`,
/// an entry of `tests/pins/DEVIATIONS.md`.
fn deviates(name: &str, args: &Value, entry: &'static str) {
    assert!(
        common::read("tests/pins/DEVIATIONS.md").contains(entry),
        "{entry}"
    );
    assert_eq!(
        plane(name, args),
        Some(Answer::Deviation(entry)),
        "{name} {args}"
    );
}

#[test]
fn the_plane_layer_answers_the_recorded_deviation_for_points_directions_and_elements() {
    // Coordinates and components beyond the bounds of symcrys, which the crate takes.
    deviates(
        "siteSymmetry",
        &json!(["p2", { "point": [1e7, 0] }]),
        POINTS,
    );
    deviates(
        "wyckoffDistances",
        &json!(["p2", { "point": [3e6, 0.2] }]),
        DISTANCES,
    );
    deviates(
        "wyckoffPosition",
        &json!(["4mm", { "uv": [4_503_599_627_370_496_i64, 1] }]),
        DIRECTIONS,
    );
    // A box that meets more elements than the bound, which symcrys counts otherwise.
    deviates(
        "symmetryElements",
        &json!(["p2", { "box": [[0, 0], [1e4, 1e4]] }]),
        ELEMENTS,
    );
    // Points of a position equally near are answered: the crate names the least, and the pins
    // where symcrys names another are listed in `PIN_DEVIATIONS`.
    assert!(matches!(
        plane("wyckoffDistances", &json!(["p4mm", { "point": [0.25, 0] }])),
        Some(Answer::Value(_))
    ));
}

#[test]
fn the_plane_layer_answers_the_recorded_deviation_where_symcrys_reads_operations_otherwise() {
    let identity = json!({ "matrix": [[1, 0], [0, 1]], "translation": [0, 0] });
    let twofold = json!({ "matrix": [[-1, 0], [0, -1]], "translation": [0, 0] });
    // W within the tolerance of integers, a translation that is no fraction of denominator at
    // most 12, or whose exact value does not fit.
    for operation in [
        json!({ "matrix": [[0.999_999_9, 0], [0, 1]], "translation": [0, 0] }),
        json!({ "matrix": [[1, 0], [0, 1]], "translation": [0.333_333_333_333, 0] }),
        json!({ "matrix": [[1, 0], [0, 1]], "translation": [1e-30, 0] }),
    ] {
        deviates("describeOperationsOf", &json!([[operation]]), CALLER);
    }
    deviates(
        "changeOfCoordinates",
        &json!([
            { "linearPart": [[0.5, 0], [0, 1]] },
            { "operations": [{ "matrix": [[1, 0], [0, 0.999_999_9]] }] }
        ]),
        SYMOP_DEVIATION,
    );
    // A fraction within the tolerance of another one of denominator at most 12, which symcrys
    // refuses as ambiguous.
    let glide = json!([{ "matrix": [[-1, 0], [0, 1]], "translation": [0.5, 0] }]);
    deviates(
        "planeGroupOf",
        &json!([glide, { "tolerance": 0.05 }]),
        CALLER,
    );
    assert_eq!(
        plane("planeGroupOf", &json!([glide, { "tolerance": 0.005 }])),
        Some(Answer::Value(json!({ "key": "pm" })))
    );
    // The empty list, the group 1 with its identity, and a list that is not the whole group.
    deviates("siteSymmetryOf", &json!([[], { "uv": [1, 0] }]), CALLER);
    deviates("orbitOf", &json!([[], { "point": [0.2, 0.3] }]), CALLER);
    deviates(
        "siteSymmetryOf",
        &json!([[twofold], { "point": [0.2, 0.3] }]),
        CALLER,
    );
    assert!(matches!(
        plane(
            "siteSymmetryOf",
            &json!([[identity, twofold], { "point": [0.2, 0.3] }])
        ),
        Some(Answer::Value(_))
    ));
}

#[test]
fn the_plane_layer_answers_the_recorded_deviation_for_settings_bounds_and_boxes() {
    // A short symbol of 1952 as the setting of its plane group, which symcrys refuses; the key and
    // the full symbol, also with spaces, are answered.
    for (key, symbol) in [
        ("p2mg", "pmg"),
        ("c2mm", "cmm"),
        ("p4mm", "p4m"),
        ("p4gm", "p4g"),
        ("p6mm", "p6m"),
    ] {
        deviates("operations", &json!([key, { "setting": symbol }]), SETTING);
    }
    for symbol in ["p2mg", "p 2 m g"] {
        assert!(matches!(
            plane("operations", &json!(["p2mg", { "setting": symbol }])),
            Some(Answer::Value(_))
        ));
    }
    // The bounds of symcrys on a caller's list, as on a key.
    let p2 = json!([
        { "matrix": [[1, 0], [0, 1]], "translation": [0, 0] },
        { "matrix": [[-1, 0], [0, -1]], "translation": [0, 0] }
    ]);
    deviates(
        "siteSymmetryOf",
        &json!([p2, { "point": [2e6, 0.3] }]),
        CALLER,
    );
    deviates(
        "orbitOf",
        &json!([p2, { "hk": [4_503_599_627_370_496_i64, 1] }]),
        CALLER,
    );
    // Edges that differ by a factor beyond 2²⁰⁰⁰, which symcrys refuses where the group has more
    // than the general position.
    let flat = json!({ "basis": [[1e308, 0], [0, 5e-324]] });
    deviates(
        "wyckoffDistances",
        &json!(["p2", { "point": [0.1, 0.2] }, flat]),
        DISTANCES,
    );
    assert!(matches!(
        plane(
            "wyckoffDistances",
            &json!(["p1", { "point": [0.1, 0.2] }, flat])
        ),
        Some(Answer::Value(_))
    ));
    // Boxes symcrys refuses by its estimates, and a corner the crate cannot read exactly; a box
    // within them is answered.
    for b in [json!([[0, 0], [0, 250_000]]), json!([[1e-320, 0], [1, 1]])] {
        deviates("symmetryElements", &json!(["p2", { "box": b }]), ELEMENTS);
    }
    // A box where symcrys's exact arithmetic leaves the safe integers, which DEVIATIONS.md records,
    // is answered with the elements, so that a pin of it shows as a disagreement.
    let far = plane(
        "symmetryElements",
        &json!(["p2", { "box": [[1e17, 1e17], [1e17, 1e17]] }]),
    );
    let one = json!({ "rotationPoints": [{ "n": 2, "point": [1e17, 1e17] }], "lines": [] });
    assert!(
        matches!(&far, Some(Answer::Value(v)) if compat::same(v, &one)),
        "{far:?}"
    );
    deviates(
        "symmetryElements",
        &json!(["pm", { "box": [[0, 0], [2e6, 0]] }]),
        ELEMENTS,
    );
    let within = plane(
        "symmetryElements",
        &json!(["p2", { "box": [[4e15, 0], [4e15, 0]] }]),
    );
    let one = json!({ "rotationPoints": [{ "n": 2, "point": [4e15, 0] }], "lines": [] });
    assert!(
        matches!(&within, Some(Answer::Value(v)) if compat::same(v, &one)),
        "{within:?}"
    );
    // The linear parts of a point group whose translations make more than the bound of a caller's
    // group, which symcrys's `pointGroupOf` does not close.
    let fourfold = json!([
        { "matrix": [[0, -1], [1, 0]], "translation": [0, 0] },
        { "matrix": [[1, 0], [0, 1]], "translation": [0.125, 0] }
    ]);
    deviates("pointGroupOf", &json!([fourfold]), CALLER);
}

#[test]
fn the_layers_read_tolerances_as_symcrys_reads_them() {
    let call = |entry: &str, name: &str, args: &Value| {
        compat::call(entry, name, Some(args.as_array().unwrap()))
    };
    let error = |m: &str| Some(Answer::Error(m.into()));
    for (entry, args) in [
        (
            "symcrys/plane",
            json!(["p2", { "point": [0.1, 0.2] }, { "tolerance": null }]),
        ),
        (
            "symcrys/magnetic",
            json!(["2", { "uvw": [1, 0, 0] }, { "tolerance": null }]),
        ),
        (
            "symcrys",
            json!(["2", { "uvw": [1, 0, 0] }, { "tolerance": null }]),
        ),
    ] {
        let bound = if entry == "symcrys/plane" { "0.5" } else { "1" };
        assert_eq!(
            call(entry, "siteSymmetry", &args),
            error(&format!(
                "The tolerance must be a number above 0 and below {bound}, not null"
            )),
            "{entry}"
        );
    }
    assert_eq!(
        call(
            "symcrys",
            "siteSymmetryOf",
            &json!([[{ "cartesian": [[1, 0, 0], [0, 1, 0], [0, 0, 1]] }], [1, 0, 0], { "tolerance": "x" }])
        ),
        error("The tolerance must be a number above 0 and below 1, not \"x\"")
    );
}

#[test]
fn the_layers_read_changes_of_coordinates_as_symcrys_reads_them() {
    let call = |entry: &str, name: &str, args: &Value| {
        compat::call(entry, name, Some(args.as_array().unwrap()))
    };
    let error = |m: &str| Some(Answer::Error(m.into()));
    let identity = |n: usize| -> Value {
        (0..n)
            .map(|i| (0..n).map(|j| json!(u8::from(i == j))).collect::<Value>())
            .collect()
    };
    for (entry, n) in [
        ("symcrys", 3),
        ("symcrys/magnetic", 3),
        ("symcrys/plane", 2),
    ] {
        let p = json!({ "linearPart": identity(n) });
        let refused = |quantities: Value, message: String| {
            assert_eq!(
                call(entry, "changeOfCoordinates", &json!([p, quantities])),
                error(&format!("changeOfCoordinates{message}")),
                "{entry} {quantities}"
            );
        };
        refused(
            json!({ "operations": "x" }),
            ": operations must be a list, not \"x\"".into(),
        );
        refused(
            json!({ "points": null }),
            format!(": points must be a list of vectors of {n} numbers, not null"),
        );
        refused(
            json!({ "metric": "x" }),
            format!(": the metric must be a {n} × {n} matrix, not \"x\""),
        );
        refused(
            json!({ "operations": [{ "matrix": identity(n), "translation": null }] }),
            format!(": the translation of operation 0 must be {n} numbers, not null"),
        );
        let mut huge = identity(n);
        huge[0][0] = json!(1e20);
        refused(
            json!({ "operations": [{ "matrix": huge }] }),
            ": Numerator must be a safe integer, not 100000000000000000000".into(),
        );
        refused(
            json!(null),
            " takes the quantities { points, directions, planes, metric, operations }, not null"
                .into(),
        );
        assert_eq!(
            call(
                entry,
                "changeOfCoordinates",
                &json!([{ "linearPart": identity(n), "originShift": null }, {}])
            ),
            error(&format!(
                "changeOfCoordinates: the origin shift p must be {n} numbers, not null"
            ))
        );
        assert_eq!(
            call(entry, "changeOfCoordinates", &json!([p])),
            error(
                "changeOfCoordinates takes the quantities { points, directions, planes, metric, \
                 operations }, not undefined"
            )
        );
        assert_eq!(
            call(
                entry,
                "changeOfCoordinates",
                &json!([p, {}, { "tolerance": 2 }])
            ),
            error(
                "changeOfCoordinates: The tolerance must be a number above 0 and below 0.1, not 2"
            )
        );
    }
}

#[test]
fn the_plane_layer_reads_a_callers_matrices_as_symcrys_reads_them() {
    let op = |m: Value| json!([[{ "matrix": m, "translation": [0, 0] }]]);
    // A fraction of denominator at most 12 alone within the tolerance is read.
    assert!(matches!(
        plane(
            "describeOperationsOf",
            &json!([[{ "matrix": [[1, 0], [0, 1]], "translation": [0, 0] }], { "tolerance": 0.09 }])
        ),
        Some(Answer::Value(_))
    ));
    refused(
        "describeOperationsOf",
        &op(json!([[1e20, 0], [0, 1]])),
        "A matrix entry must be a safe integer, not 100000000000000000000",
    );
    for name in ["planeGroupOf", "pointGroupOf"] {
        refused(
            name,
            &op(json!([[2, 0], [0, 1]])),
            "Determinant 2 is not ±1: [[2,0],[0,1]]",
        );
    }
    let mut args = op(json!([[2, 0], [0, 1]]));
    args.as_array_mut()
        .unwrap()
        .push(json!({ "point": [0.1, 0.2] }));
    refused(
        "siteSymmetryOf",
        &args,
        "Determinant 2 is not ±1: [[2,0],[0,1]]",
    );
}

#[test]
fn the_point_group_layers_answer_the_recorded_deviation_for_a_tolerance_of_directions() {
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    let recorded = common::read("tests/pins/DEVIATIONS.md");
    assert!(recorded.contains(compat::CARTESIAN_DEVIATION));
    // A tolerance from 0.1 to below 1: symcrys takes it for directions, the crate refuses it for
    // the operations of the group.
    for (entry, record) in [
        ("symcrys", json!({ "cartesian": identity })),
        (
            "symcrys/magnetic",
            json!({ "cartesian": identity, "timeReversal": false }),
        ),
    ] {
        for name in ["siteSymmetryOf", "orbitOf"] {
            let args = json!([[record], [1, 0, 0], { "tolerance": 0.5 }]);
            assert_eq!(
                compat::call(entry, name, Some(args.as_array().unwrap())),
                Some(Answer::Deviation(compat::CARTESIAN_DEVIATION)),
                "{entry} {name}"
            );
        }
    }
}

#[test]
fn the_magnetic_layer_checks_the_tolerance_before_the_records_where_symcrys_does() {
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    let magnetic = |name: &str, args: &Value| {
        compat::call("symcrys/magnetic", name, Some(args.as_array().unwrap()))
    };
    // A record without its time reversal and a tolerance symcrys refuses: the tolerance first.
    for t in [json!(null), json!(0.5)] {
        let given = t.clone();
        assert_eq!(
            magnetic(
                "pointGroupOf",
                &json!([[{ "cartesian": identity }], { "tolerance": t }])
            ),
            Some(Answer::Error(format!(
                "The tolerance must be a number above 0 and below 0.1, not {given}"
            )))
        );
    }
    // The property before the tolerance, and the records of `residualOperationsOf` before it.
    assert!(matches!(
        magnetic(
            "tensorFormOf",
            &json!([[{ "cartesian": identity }], "nope", { "tolerance": null }])
        ),
        Some(Answer::Error(m)) if !m.starts_with("The tolerance")
    ));
    assert!(matches!(
        magnetic(
            "residualOperationsOf",
            &json!([[{ "matrix": identity }], identity, { "tolerance": null }])
        ),
        Some(Answer::Error(m)) if m.starts_with("Operation 0: timeReversal must be true or false")
    ));
}

#[test]
fn the_plane_layer_answers_tiny_numbers_and_missing_fields_as_symcrys_reads_them() {
    // W beyond the safe integers before the translation.
    refused(
        "describeOperationsOf",
        &json!([[{ "matrix": [[1e20, 0], [0, 1]], "translation": [0.1, 0] }]]),
        "A matrix entry must be a safe integer, not 100000000000000000000",
    );
    // A translation is read as the fraction it is written to rounding, as symcrys reads it: 10⁻³⁰
    // as 0, 0.3333333333 as 1/3.
    for (entry, n) in [("symcrys/plane", 2), ("symcrys", 3)] {
        let identity: Value = (0..n)
            .map(|i| (0..n).map(|j| json!(u8::from(i == j))).collect::<Value>())
            .collect();
        let mut tiny = vec![json!(0); n];
        tiny[0] = json!(1e-30);
        let args = json!([
            { "linearPart": identity },
            { "operations": [{ "matrix": identity, "translation": tiny }] }
        ]);
        let Some(Answer::Value(changed)) =
            compat::call(entry, "changeOfCoordinates", Some(args.as_array().unwrap()))
        else {
            panic!("{entry}")
        };
        assert_eq!(
            changed["operations"][0]["translation"][0],
            json!(0.0),
            "{entry}"
        );
        let mut third = vec![json!(0); n];
        third[0] = json!(0.333_333_333_3);
        let args = json!([
            { "linearPart": identity },
            { "operations": [{ "matrix": identity, "translation": third }] }
        ]);
        let Some(Answer::Value(changed)) =
            compat::call(entry, "changeOfCoordinates", Some(args.as_array().unwrap()))
        else {
            panic!("{entry}")
        };
        assert_eq!(
            changed["operations"][0]["translation"][0],
            json!(1.0 / 3.0),
            "{entry}"
        );
    }
    refused(
        "changeOfCoordinates",
        &json!([{ "originShift": [0, 0] }, {}]),
        "changeOfCoordinates: the linear part P must be a 2 × 2 matrix, not undefined",
    );
    // Distances that round to zero in a basis of subnormal edges, which symcrys gives as zero.
    deviates(
        "wyckoffDistances",
        &json!(["p2", { "point": [0.1, 0.2] }, { "basis": [[5e-324, 0], [0, 5e-324]] }]),
        DISTANCES,
    );
}

#[test]
fn the_point_group_layers_word_their_refusals_of_properties_and_operations_as_symcrys_does() {
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    let answer = |entry: &str, name: &str, args: Value| {
        compat::call(entry, name, Some(args.as_array().unwrap()))
    };
    let refused = |text: &str| Some(Answer::Error(text.into()));
    assert_eq!(
        answer("symcrys", "allowsProperty", json!(["1", "nope"])),
        refused(
            "Unknown tensor property: \"nope\" (known: pyroelectric, ferroaxial, piezoelectric, \
             gyrotropic)"
        )
    );
    assert_eq!(
        answer("symcrys", "tensorForm", json!(["1", "nope"])),
        refused(
            "Unknown tensor property: \"nope\" (known: pyroelectric, ferroaxial, piezoelectric, \
             gyrotropic)"
        )
    );
    assert_eq!(
        answer("symcrys/magnetic", "allowsProperty", json!(["1", "nope"])),
        refused(
            "Unknown tensor property: \"nope\" (known: pyroelectric, ferroaxial, piezoelectric, \
             gyrotropic, ferromagnetic, ferrotoroidic, magnetoelectric, piezomagnetic)"
        )
    );
    assert_eq!(
        answer("symcrys", "pointGroupOf", json!(["x"])),
        refused("The operations must be an array")
    );
    // The tolerance before the shape of the records.
    assert_eq!(
        answer(
            "symcrys",
            "residualOperationsOf",
            json!([[{ "matrix": null }], identity, { "tolerance": null }])
        ),
        refused("The tolerance must be a number above 0 and below 1, not null")
    );
}

#[test]
fn the_crystal_classes_name_a_time_odd_property_and_read_a_specification_as_symcrys_does() {
    let ops = json!([{ "cartesian": [[1, 0, 0], [0, 1, 0], [0, 0, 1]] }]);
    let answer = |entry: &str, name: &str, args: Value| {
        compat::call(entry, name, Some(args.as_array().unwrap()))
    };
    let refused = |text: &str| Some(Answer::Error(text.into()));
    assert_eq!(
        answer("symcrys", "allowsProperty", json!(["2", "ferromagnetic"])),
        refused(
            "\"ferromagnetic\" is the property of a time-odd tensor: the crystallographic API has \
             no time reversal; use the magnetic API ('symcrys/magnetic', in Python \
             symcrys.magnetic)"
        )
    );
    assert_eq!(
        answer("symcrys", "allowsProperty", json!(["2", 5])),
        refused(
            "Unknown tensor property: 5 (known: pyroelectric, ferroaxial, piezoelectric, gyrotropic)"
        )
    );
    assert_eq!(
        answer("symcrys/magnetic", "allowsProperty", json!(["2", 5])),
        refused("Unknown tensor property: 5")
    );
    assert_eq!(
        answer("symcrys", "tensorForm", json!(["2", [1]])),
        refused(
            "Unknown field \"0\" of a tensor specification (rank, kind, timeParity, intrinsic)"
        )
    );
    assert_eq!(
        answer(
            "symcrys",
            "tensorFormOf",
            json!(["x", "pyroelectric", { "tol": 1 }])
        ),
        refused("The operations must be an array")
    );
    assert_eq!(
        answer("symcrys", "tensorForm", json!(["2", 5])),
        refused("Not a tensor specification: 5")
    );
    assert_eq!(
        answer("symcrys/magnetic", "tensorForm", json!(["2", 5])),
        refused(
            "A tensor is given by its specification { rank, kind, timeParity, intrinsic } or the \
             name of a property, not 5"
        )
    );
    // The specification of `tensorFormOf` before its options.
    assert!(matches!(
        answer("symcrys", "tensorFormOf", json!([ops, "foo", { "tol": 1 }])),
        Some(Answer::Error(m)) if m.starts_with("Unknown tensor property: \"foo\"")
    ));
    // Operations near an orthogonal matrix are a group at the tolerance symcrys holds for them,
    // and the answer at a tolerance of directions the crate does not take is the deviation.
    let near = json!([
        { "cartesian": [[1, 0, 0], [0, 1, 0], [0, 0, 1]] },
        { "cartesian": [[-0.99, 0, 0], [0, -1, 0], [0, 0, 1]] }
    ]);
    assert!(matches!(
        answer(
            "symcrys",
            "siteSymmetryOf",
            json!([near, [0, 0, 1], { "tolerance": 0.5 }])
        ),
        Some(Answer::Deviation(_))
    ));
}

#[test]
fn the_layers_answer_the_recorded_deviation_for_inputs_symcrys_refuses_or_reads_otherwise() {
    let answer = |entry: &str, name: &str, args: Value| {
        compat::call(entry, name, Some(args.as_array().unwrap()))
    };
    let deviates = |entry: &str, name: &str, args: Value, cited: &'static str| {
        assert_eq!(
            answer(entry, name, args.clone()),
            Some(Answer::Deviation(cited)),
            "{entry} {name} {args}"
        );
        assert!(
            common::read("tests/pins/DEVIATIONS.md").contains(cited),
            "{cited}"
        );
    };
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    let large = 3_002_399_751_580_331_i64;
    for entry in ["symcrys", "symcrys/magnetic"] {
        // A lattice direction beyond ⌊(2⁵³ − 1)/3⌋, which symcrys refuses.
        for name in ["siteSymmetry", "orbit"] {
            deviates(
                entry,
                name,
                json!(["m-3m", { "uvw": [large, 1, 0] }]),
                compat::LARGE_INDICES,
            );
        }
        // The setting `6̅` of -6, which symcrys takes and reading refuses.
        deviates(
            entry,
            "operations",
            json!(["-6", { "setting": "6\u{305}" }]),
            compat::SETTING_NAMED,
        );
        // A tensor without the index symmetry of its specification, which symcrys rotates.
        let mut t = vec![json!(0); 9];
        t[1] = json!(1);
        deviates(
            entry,
            "rotateTensor",
            json!([t, identity, "gyrotropic"]),
            compat::TENSOR_VALUE,
        );
        // W within 10⁻⁹ of integers, which symcrys reads as those integers.
        deviates(
            entry,
            "residualOperationsOf",
            json!([
                [{ "matrix": [[1.000_000_000_1, 0, 0], [0, 1, 0], [0, 0, 1]], "timeReversal": false }],
                identity
            ]),
            compat::RESIDUAL_DEVIATION,
        );
    }
    deviates(
        "symcrys/plane",
        "residualOperationsOf",
        json!([
            [{ "matrix": [[1.000_000_000_1, 0], [0, 1]] }],
            [[1, 0], [0, 1]]
        ]),
        compat::RESIDUAL_DEVIATION,
    );
    // Lists of a caller that are no whole group, each element once: symcrys refuses generators
    // and a repeated operation in `siteSymmetryOf` and `orbitOf`, and answers the empty list
    // otherwise than the crate (`[]` for `[0]`).
    let two = json!([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
    for list in [
        json!([]),
        json!([{ "cartesian": two }]),
        json!([{ "cartesian": identity }, { "cartesian": two }, { "cartesian": two }]),
    ] {
        for name in ["siteSymmetryOf", "orbitOf"] {
            deviates(
                "symcrys",
                name,
                json!([list, [0, 0, 1]]),
                "A caller's Cartesian operations are a `CartesianGroup`",
            );
        }
    }
    // The whole group is answered.
    assert!(matches!(
        answer(
            "symcrys",
            "siteSymmetryOf",
            json!([[{ "cartesian": identity }, { "cartesian": two }], [0, 0, 1]])
        ),
        Some(Answer::Value(_))
    ));
}

#[test]
fn a_refusal_both_libraries_give_stays_where_the_input_is_also_one_symcrys_reads_otherwise() {
    let answer = |entry: &str, name: &str, args: Value| {
        compat::call(entry, name, Some(args.as_array().unwrap()))
    };
    let refused = |entry: &str, name: &str, args: Value| {
        let got = answer(entry, name, args.clone());
        assert!(
            matches!(got, Some(Answer::Error(_))),
            "{entry} {name} {args}: {got:?}"
        );
    };
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    let two = json!([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
    for entry in ["symcrys", "symcrys/magnetic"] {
        // The empty list and a generator, with a direction that is none.
        refused(entry, "siteSymmetryOf", json!([[], [0, 0, 0]]));
        refused(
            entry,
            "orbitOf",
            json!([[{ "cartesian": two, "timeReversal": false }], [0, 0, 0]]),
        );
        // A tensor without its symmetry, rotated by a matrix that is not orthogonal.
        let mut t = vec![json!(0); 9];
        t[1] = json!(1);
        refused(
            entry,
            "rotateTensor",
            json!([t, [[2, 0, 0], [0, 1, 0], [0, 0, 1]], "gyrotropic"]),
        );
        // The setting `6̅` with axes -6 does not have.
        refused(
            entry,
            "operations",
            json!(["-6", { "setting": "6\u{305}", "axes": "rhombohedral" }]),
        );
        // W within 10⁻⁹ of a matrix of determinant 2, and a singular basis.
        refused(
            entry,
            "residualOperationsOf",
            json!([
                [{ "matrix": [[2.000_000_000_1, 0, 0], [0, 1, 0], [0, 0, 1]], "timeReversal": false }],
                identity
            ]),
        );
    }
    // A list that repeats an operation within a whole group's number of elements is no whole group.
    let x = json!([[1, 0, 0], [0, -1, 0], [0, 0, -1]]);
    let z = json!([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
    assert_eq!(
        answer(
            "symcrys",
            "siteSymmetryOf",
            json!([
                [{ "cartesian": identity }, { "cartesian": z }, { "cartesian": z }, { "cartesian": x }],
                [0, 0, 1]
            ])
        ),
        Some(Answer::Deviation(
            "A caller's Cartesian operations are a `CartesianGroup`"
        ))
    );
    // An entry exactly 10⁻⁹ from an integer, which symcrys refuses: the crate refuses it too.
    refused(
        "symcrys",
        "residualOperationsOf",
        json!([[{ "matrix": [[1, 1e-9, 0], [0, 1, 0], [0, 0, 1]] }], identity]),
    );
    // A translation that is no rational of the crate does not hide an operation that is no integer
    // matrix in the new basis, nor mixed time reversal.
    refused(
        "symcrys",
        "changeOfCoordinates",
        json!([{ "linearPart": [[2, 0, 0], [0, 1, 0], [0, 0, 1]] }, { "operations": [
            { "matrix": [[0, -1, 0], [1, 0, 0], [0, 0, 1]], "translation": [1.5e-9, 0, 0] }
        ] }]),
    );
    refused(
        "symcrys/magnetic",
        "changeOfCoordinates",
        json!([{ "linearPart": identity }, { "operations": [
            { "matrix": identity, "translation": [1.5e-9, 0, 0], "timeReversal": true },
            { "matrix": identity }
        ] }]),
    );
    // A translation of 2²⁴ in a change of coordinates, which symcrys refuses.
    assert_eq!(
        answer(
            "symcrys",
            "changeOfCoordinates",
            json!([{ "linearPart": identity }, { "operations": [
                { "matrix": identity, "translation": [16_777_216, 0, 0] }
            ] }])
        ),
        Some(Answer::Deviation(compat::SIMPLEST_FRACTION))
    );
}

//! The setting a symbol names, chosen by its axes or its unique axis, is the one symcrys chooses:
//! every `operations` pin of both point-group entry points whose options select the setting by a
//! symbol, compared by the operations of the setting.

mod common;

use common::keys::{class, find_group};
use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::Value;
use symcrys_next::{Error, LatticeAxes, PointOp, TimeReversal, UniqueAxis};

/// The symbol and the criterion of the options of a pin, where a symbol selects the setting.
fn options(pin: &ApiPin) -> Option<(&str, Option<LatticeAxes>, Option<UniqueAxis>)> {
    let fields = pin.args.as_ref()?.get(1)?.as_object()?;
    let symbol = fields.get("setting")?.as_str()?;
    let axes = fields.get("axes").map(|a| match a.as_str() {
        Some("hexagonal") => LatticeAxes::Hexagonal,
        Some("rhombohedral") => LatticeAxes::Rhombohedral,
        _ => panic!("axes {a}"),
    });
    let unique = fields
        .get("uniqueAxis")
        .map(|u| u.as_str().unwrap().parse::<UniqueAxis>().unwrap());
    Some((symbol, axes, unique))
}

fn written<T: TimeReversal>(ops: &[PointOp<3, T>]) -> Vec<(Value, bool)> {
    ops.iter()
        .map(|op| {
            (
                serde_json::json!(op.linear_part().rows()),
                op.reverses_time(),
            )
        })
        .collect()
}

fn pinned(value: &Value) -> Vec<(Value, bool)> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|op| {
            (
                op["matrix"].clone(),
                op.get("timeReversal").is_some_and(|t| t == true),
            )
        })
        .collect()
}

#[test]
fn every_setting_a_pinned_symbol_names_is_that_of_symcrys() {
    let (mut by_criterion, mut by_symbol) = (0, 0);
    for pin in api_pins().iter().filter(|p| p.name == "operations") {
        let Some((symbol, axes, unique)) = options(pin) else {
            continue;
        };
        let key = pin.args.as_ref().unwrap()[0].as_str().unwrap();
        let got: Result<Vec<(Value, bool)>, Error> = match pin.entry.as_str() {
            "symcrys" => {
                let c = class(key).unwrap();
                match (axes, unique) {
                    (Some(a), None) => c.setting_named_with_axes(symbol, a),
                    (None, Some(u)) => c.setting_named_with_unique_axis(symbol, u),
                    (None, None) => c.setting_named(symbol),
                    _ => panic!("both criteria"),
                }
                .map(|s| written(s.operations()))
            }
            "symcrys/magnetic" => {
                let g = find_group(key).unwrap();
                match (axes, unique) {
                    (Some(a), None) => g.setting_named_with_axes(symbol, a),
                    (None, Some(u)) => g.setting_named_with_unique_axis(symbol, u),
                    (None, None) => g.setting_named(symbol),
                    _ => panic!("both criteria"),
                }
                .map(|s| written(s.operations()))
            }
            _ => continue,
        };
        match &pin.outcome {
            Outcome::Value(v) => assert_eq!(got, Ok(pinned(v)), "{} {:?}", pin.entry, pin.args),
            Outcome::Error { message, .. } => {
                assert!(got.is_err(), "{} {:?}: {message}", pin.entry, pin.args);
            }
        }
        if axes.is_some() || unique.is_some() {
            by_criterion += 1;
        } else {
            by_symbol += 1;
        }
    }
    assert_eq!((by_criterion, by_symbol), (98, 158));
}

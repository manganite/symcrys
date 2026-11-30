//! Reading the symbols of the point groups gives what symcrys gives: the pins of `findPointGroup`,
//! `isPointGroupKey` and `operations` with a setting chosen by its symbol, of the entry points
//! `symcrys` (read as crystal classes) and `symcrys/magnetic` (read as magnetic point groups).

mod common;

use std::str::FromStr;

use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::Value;
use symcrys_next::catalogue::{
    CatalogueKey, CrystalClass, LatticeAxes, MagneticPointGroup, Setting,
};
use symcrys_next::lattice::UniqueAxis;
use symcrys_next::op::{PointOp, TimeReversal};

/// A family of keys as an entry point of symcrys reads them.
trait Entry: CatalogueKey + FromStr + ToString
where
    Setting<Self>: FromStr,
{
    type Reversal: TimeReversal;
    fn with_axes(self, axes: LatticeAxes) -> Setting<Self>;
    fn with_unique_axis(self, axis: UniqueAxis) -> Setting<Self>;
    fn axes(setting: Setting<Self>) -> Option<LatticeAxes>;
    fn unique_axis(setting: Setting<Self>) -> Option<UniqueAxis>;
    fn operations(setting: Setting<Self>) -> &'static [PointOp<3, Self::Reversal>];
    fn symbols(setting: Setting<Self>) -> [&'static str; 2];
}

impl Entry for CrystalClass {
    type Reversal = symcrys_next::op::NonMagnetic;
    fn with_axes(self, axes: LatticeAxes) -> Setting<Self> {
        self.setting_with_axes(axes).unwrap()
    }
    fn with_unique_axis(self, axis: UniqueAxis) -> Setting<Self> {
        self.setting_with_unique_axis(axis).unwrap()
    }
    fn axes(s: Setting<Self>) -> Option<LatticeAxes> {
        s.axes()
    }
    fn unique_axis(s: Setting<Self>) -> Option<UniqueAxis> {
        s.unique_axis()
    }
    fn operations(s: Setting<Self>) -> &'static [PointOp<3, Self::Reversal>] {
        s.operations()
    }
    fn symbols(s: Setting<Self>) -> [&'static str; 2] {
        [s.symbol(), s.full_symbol()]
    }
}

impl Entry for MagneticPointGroup {
    type Reversal = symcrys_next::op::Magnetic;
    fn with_axes(self, axes: LatticeAxes) -> Setting<Self> {
        self.setting_with_axes(axes).unwrap()
    }
    fn with_unique_axis(self, axis: UniqueAxis) -> Setting<Self> {
        self.setting_with_unique_axis(axis).unwrap()
    }
    fn axes(s: Setting<Self>) -> Option<LatticeAxes> {
        s.axes()
    }
    fn unique_axis(s: Setting<Self>) -> Option<UniqueAxis> {
        s.unique_axis()
    }
    fn operations(s: Setting<Self>) -> &'static [PointOp<3, Self::Reversal>] {
        s.operations()
    }
    fn symbols(s: Setting<Self>) -> [&'static str; 2] {
        [s.symbol(), s.full_symbol()]
    }
}

fn value(pin: &ApiPin) -> &Value {
    match &pin.outcome {
        Outcome::Value(v) => v,
        Outcome::Error { message, .. } => panic!("{} {:?}: {message}", pin.name, pin.args),
    }
}

/// The setting a symbol and the criteria of a pin choose, as symcrys chooses it: the setting the
/// symbol names; where it does not meet the criteria, the setting of the group that does, which the
/// symbol must name too.
fn chosen<K: Entry>(symbol: &str, options: &serde_json::Map<String, Value>) -> Setting<K>
where
    Setting<K>: FromStr,
    <Setting<K> as FromStr>::Err: std::fmt::Debug,
    <K as FromStr>::Err: std::fmt::Debug,
{
    let axes = options
        .get("axes")
        .and_then(Value::as_str)
        .map(|a| match a {
            "hexagonal" => LatticeAxes::Hexagonal,
            "rhombohedral" => LatticeAxes::Rhombohedral,
            _ => panic!("no axes {a}"),
        });
    let unique = options
        .get("uniqueAxis")
        .and_then(Value::as_str)
        .map(|a| match a {
            "a" => UniqueAxis::A,
            "b" => UniqueAxis::B,
            "c" => UniqueAxis::C,
            _ => panic!("no unique axis {a}"),
        });
    let named: Setting<K> = symbol.parse().unwrap();
    let meets = |s: Setting<K>| {
        axes.is_none_or(|a| K::axes(s).unwrap_or(LatticeAxes::Hexagonal) == a)
            && unique.is_none_or(|u| K::unique_axis(s) == Some(u))
    };
    if meets(named) {
        return named;
    }
    let other = match (axes, unique) {
        (Some(a), _) => named.key().with_axes(a),
        (_, Some(u)) => named.key().with_unique_axis(u),
        (None, None) => unreachable!("a setting without criteria meets them"),
    };
    // The symbol names the other setting too: the key names the default only, so it is one of
    // the symbols of the other setting.
    let compact = symbol.replace(' ', "");
    assert!(
        K::symbols(other)
            .iter()
            .any(|s| s.replace(' ', "") == compact),
        "{symbol} does not name {other:?}"
    );
    other
}

fn compare<K: Entry>(entry: &str) -> [usize; 3]
where
    Setting<K>: FromStr,
    <Setting<K> as FromStr>::Err: std::fmt::Debug,
    <K as FromStr>::Err: std::fmt::Debug,
{
    let mut counts = [0; 3];
    for pin in api_pins().iter().filter(|p| p.entry == entry) {
        let Some(args) = &pin.args else { continue };
        let symbol = args.first().and_then(Value::as_str).unwrap_or_default();
        let empty = serde_json::Map::new();
        let options = args.get(1).and_then(Value::as_object).unwrap_or(&empty);
        match pin.name.as_str() {
            "findPointGroup" => {
                let s = chosen::<K>(symbol, options);
                let expected = value(pin);
                assert_eq!(s.key().to_string(), expected["key"], "{symbol} {options:?}");
                assert_eq!(
                    s.index(),
                    usize::try_from(expected["setting"].as_u64().unwrap()).unwrap(),
                    "{symbol}"
                );
                counts[0] += 1;
            }
            "isPointGroupKey" => {
                let read = symbol.parse::<K>().ok().map(|k| k.to_string());
                assert_eq!(
                    read.as_deref() == Some(symbol),
                    value(pin) == true,
                    "{symbol}"
                );
                counts[1] += 1;
            }
            "operations" => {
                let Some(text) = options.get("setting").and_then(Value::as_str) else {
                    continue;
                };
                let s = chosen::<K>(text, options);
                assert_eq!(s.key().to_string(), symbol, "{text}");
                let got: Vec<(Value, bool)> = K::operations(s)
                    .iter()
                    .map(|op| {
                        (
                            serde_json::json!(op.linear_part().rows()),
                            op.reverses_time(),
                        )
                    })
                    .collect();
                let pinned: Vec<(Value, bool)> = value(pin)
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|op| {
                        (
                            op["matrix"].clone(),
                            op.get("timeReversal") == Some(&Value::Bool(true)),
                        )
                    })
                    .collect();
                assert_eq!(got, pinned, "{symbol} {options:?}");
                counts[2] += 1;
            }
            _ => {}
        }
    }
    counts
}

#[test]
fn every_pinned_reading_of_a_symbol_is_that_of_symcrys() {
    assert_eq!(compare::<CrystalClass>("symcrys"), [45, 32, 50]);
    assert_eq!(
        compare::<MagneticPointGroup>("symcrys/magnetic"),
        [165, 122, 206]
    );
}

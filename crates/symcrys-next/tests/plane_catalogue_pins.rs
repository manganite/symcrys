//! The plane groups and the plane point groups give what symcrys gives for them: every pin of the
//! entry point `symcrys/plane` of `api.pins.json` for `symbol`, `settings`, `operations`,
//! `generators`, `planeGroup`, `pointGroup`, `findPlaneGroup`, `findPointGroup`,
//! `isPlaneGroupKey`, `isPointGroupKey`, `planeGroups`, `pointGroups`, `PLANE_GROUP_KEYS` and
//! `POINT_GROUP_KEYS`, and the pins of the same calls in `space_groups_itc_baseline.pins.json`.
//!
//! The crate gives typed values where symcrys gives text and numbers (`tests/pins/DEVIATIONS.md`):
//! each is written here as symcrys writes it, the crystal system and the Bravais lattice by their
//! names, the point group and its setting as two fields, a translation as its value. The field
//! `originSiteSymmetry` of `planeGroup` is not compared: it is the site symmetry of the origin, a
//! question of the analysis of points.

mod common;

use std::collections::BTreeMap;

use common::keys::{plane_group, plane_point_group};
use common::pins::{ApiPin, Outcome, api_pins, pin_file};
use serde_json::{Value, json};
use symcrys_next::catalogue::{
    CatalogueKey, PlaneCrystalSystem, PlaneGroup, PlanePointGroup, Setting,
};
use symcrys_next::math::Rational;
use symcrys_next::op::{AffineOp, PointOp};

fn value(pin: &ApiPin) -> &Value {
    match &pin.outcome {
        Outcome::Value(v) => v,
        Outcome::Error { message, .. } => panic!("{} {:?}: {message}", pin.name, pin.args),
    }
}

/// A number as the pins write it: an integer as an integer, any other value rounded to 12
/// decimals.
fn number(r: Rational) -> Value {
    if r.is_integer() {
        json!(r.numer())
    } else {
        json!((r.to_f64() * 1e12).round() / 1e12)
    }
}

fn system_name(system: PlaneCrystalSystem) -> &'static str {
    match system {
        PlaneCrystalSystem::Oblique => "oblique",
        PlaneCrystalSystem::Rectangular => "rectangular",
        PlaneCrystalSystem::Square => "square",
        PlaneCrystalSystem::Hexagonal => "hexagonal",
    }
}

/// Operations of a plane group as symcrys writes them.
fn affine(ops: &[AffineOp<2>]) -> Value {
    ops.iter()
        .map(|op| {
            json!({
                "matrix": op.linear_part().rows(),
                "translation": op.translation_part().components().map(number),
            })
        })
        .collect()
}

/// Operations of a plane point group as symcrys writes them, with the translation zero.
fn linear(ops: &[PointOp<2>]) -> Value {
    ops.iter()
        .map(|op| json!({ "matrix": op.linear_part().rows(), "translation": [0, 0] }))
        .collect()
}

/// `planeGroup` of symcrys without the field `originSiteSymmetry`.
fn plane_group_record(g: PlaneGroup) -> Value {
    let point = g.point_group();
    json!({
        "key": g.to_string(),
        "number": g.number(),
        "pointGroup": point.key().to_string(),
        "pointGroupSetting": point.index(),
        "crystalSystem": system_name(g.crystal_system()),
        "bravaisLattice": g.bravais_lattice().to_string(),
        "pattersonSymmetry": g.patterson_symmetry().to_string(),
        "centringTranslations": g
            .centring_translations()
            .iter()
            .map(|t| t.components().map(number).to_vec())
            .collect::<Vec<_>>(),
    })
}

/// A pinned `planeGroup` record without the field `originSiteSymmetry`.
fn without_origin(record: &Value) -> Value {
    let mut record = record.clone();
    record
        .as_object_mut()
        .expect("a plane group is a record")
        .remove("originSiteSymmetry")
        .expect("the record has the site symmetry of the origin");
    record
}

fn point_group_record(p: PlanePointGroup) -> Value {
    json!({
        "key": p.to_string(),
        "crystalSystem": system_name(p.crystal_system()),
        "order": p.order(),
        "laueClass": p.laue_class().to_string(),
    })
}

fn settings_list<K: CatalogueKey>(
    settings: &[Setting<K>],
    symbol: impl Fn(Setting<K>) -> &'static str,
) -> Value {
    settings
        .iter()
        .map(|&s| json!({ "index": s.index(), "symbol": symbol(s), "isDefault": s.is_default() }))
        .collect()
}

/// The option `setting` of a pin, an index; 1 where there is none.
fn setting_index(pin: &ApiPin) -> usize {
    pin.args
        .as_ref()
        .and_then(|a| a.get(1))
        .and_then(|o| o.get("setting"))
        .map_or(1, |s| {
            usize::try_from(s.as_u64().expect("an index")).expect("a small index")
        })
}

/// The option `form` of a pin of `symbol`.
fn form(pin: &ApiPin) -> &str {
    pin.args
        .as_ref()
        .and_then(|a| a.get(1))
        .and_then(|o| o.get("form"))
        .map_or("short", |f| f.as_str().expect("a form"))
}

/// What the plane group gives for a call of `symcrys/plane` with its key.
fn group_answer(pin: &ApiPin, g: PlaneGroup) -> Option<Value> {
    let s = g
        .setting(setting_index(pin))
        .expect("a pinned setting exists");
    Some(match pin.name.as_str() {
        "symbol" => match form(pin) {
            "full" => s.full_symbol().into(),
            _ => s.symbol().into(),
        },
        "settings" => settings_list(g.settings(), Setting::<PlaneGroup>::symbol),
        "operations" => affine(s.operations()),
        "generators" => affine(s.generators()),
        "planeGroup" => plane_group_record(g),
        _ => return None,
    })
}

/// What the plane point group gives for a call of `symcrys/plane` with its key.
fn point_answer(pin: &ApiPin, p: PlanePointGroup) -> Option<Value> {
    let s = p
        .setting(setting_index(pin))
        .expect("a pinned setting exists");
    Some(match pin.name.as_str() {
        "symbol" => match form(pin) {
            "full" => s.full_symbol().into(),
            _ => s.symbol().into(),
        },
        "settings" => settings_list(p.settings(), Setting::<PlanePointGroup>::symbol),
        "operations" => linear(s.operations()),
        "generators" => linear(s.generators()),
        "pointGroup" => point_group_record(p),
        _ => return None,
    })
}

/// The answer to a pin of `symcrys/plane`, written as symcrys writes it, and the value pinned to
/// compare it with; `None` for a call this test does not compare.
fn answer(pin: &ApiPin) -> Option<(Value, Value)> {
    let text = pin
        .args
        .as_ref()
        .and_then(|a| a.first())
        .and_then(Value::as_str);
    let pinned = value(pin).clone();
    let found = |found: Option<(String, usize)>| {
        found.map_or(
            Value::Null,
            |(key, setting)| json!({ "key": key, "setting": setting }),
        )
    };
    let got = match pin.name.as_str() {
        "findPlaneGroup" => found(
            text?
                .parse::<Setting<PlaneGroup>>()
                .ok()
                .map(|s| (s.key().to_string(), s.index())),
        ),
        "findPointGroup" => found(
            text?
                .parse::<Setting<PlanePointGroup>>()
                .ok()
                .map(|s| (s.key().to_string(), s.index())),
        ),
        "isPlaneGroupKey" => PlaneGroup::ALL
            .iter()
            .any(|g| Some(g.to_string().as_str()) == text)
            .into(),
        "isPointGroupKey" => PlanePointGroup::ALL
            .iter()
            .any(|p| Some(p.to_string().as_str()) == text)
            .into(),
        "planeGroups" => PlaneGroup::ALL
            .iter()
            .map(|&g| plane_group_record(g))
            .collect(),
        "pointGroups" => PlanePointGroup::ALL
            .iter()
            .map(|&p| point_group_record(p))
            .collect(),
        "PLANE_GROUP_KEYS" => PlaneGroup::ALL.iter().map(ToString::to_string).collect(),
        "POINT_GROUP_KEYS" => PlanePointGroup::ALL
            .iter()
            .map(ToString::to_string)
            .collect(),
        "planeGroup" => {
            let g = plane_group(text?).expect("a pinned key is a plane group");
            return Some((plane_group_record(g), without_origin(&pinned)));
        }
        _ => {
            let key = text?;
            if let Some(g) = plane_group(key) {
                group_answer(pin, g)?
            } else {
                point_answer(pin, plane_point_group(key)?)?
            }
        }
    };
    let pinned = if pin.name == "planeGroups" {
        pinned
            .as_array()
            .expect("a list of plane groups")
            .iter()
            .map(without_origin)
            .collect()
    } else {
        pinned
    };
    Some((got, pinned))
}

const NAMES: [&str; 14] = [
    "symbol",
    "settings",
    "operations",
    "generators",
    "planeGroup",
    "pointGroup",
    "findPlaneGroup",
    "findPointGroup",
    "isPlaneGroupKey",
    "isPointGroupKey",
    "planeGroups",
    "pointGroups",
    "PLANE_GROUP_KEYS",
    "POINT_GROUP_KEYS",
];

#[test]
fn every_pinned_call_of_the_plane_catalogue_gives_what_symcrys_gives() {
    let mut compared = BTreeMap::<String, usize>::new();
    for pin in api_pins() {
        if pin.entry != "symcrys/plane" || !NAMES.contains(&pin.name.as_str()) {
            continue;
        }
        let (got, pinned) =
            answer(&pin).unwrap_or_else(|| panic!("{} {:?} not compared", pin.name, pin.args));
        assert_eq!(got, pinned, "{} {:?}", pin.name, pin.args);
        *compared.entry(pin.name.clone()).or_default() += 1;
    }
    let expected = [
        ("symbol", 28),
        ("settings", 27),
        ("operations", 28),
        ("generators", 28),
        ("planeGroup", 17),
        ("pointGroup", 10),
        ("findPlaneGroup", 17),
        ("findPointGroup", 11),
        ("isPlaneGroupKey", 17),
        ("isPointGroupKey", 10),
        ("planeGroups", 1),
        ("pointGroups", 1),
        ("PLANE_GROUP_KEYS", 1),
        ("POINT_GROUP_KEYS", 1),
    ];
    for (name, count) in expected {
        assert_eq!(compared.get(name), Some(&count), "{name}");
    }
}

#[test]
fn the_keys_follow_from_their_symbols_by_the_naming_rule() {
    for &g in PlaneGroup::ALL {
        assert_eq!(plane_group(&g.to_string()), Some(g));
    }
    for &p in PlanePointGroup::ALL {
        assert_eq!(plane_point_group(&p.to_string()), Some(p));
    }
}

/// What the catalogue gives for a pin of `space_groups_itc_baseline.pins.json` by its question;
/// `None` for a question this test does not compare. `settings` gives the index of a setting of a
/// point group by its symbol, as the pins of `settings` list them.
fn baseline_answer(id: &str, settings: &BTreeMap<String, usize>) -> Option<Value> {
    let (subject, question) = id.split_once(": ")?;
    if let Some(g) = plane_group(subject) {
        let s = g.default_setting();
        return match question {
            "planeGroup" => Some(plane_group_record(g)),
            "symbol full" => Some(s.full_symbol().into()),
            "operations" => Some(affine(s.operations())),
            "generators" => Some(affine(s.generators())),
            _ => None,
        };
    }
    if let Some((key, symbol)) = subject.split_once(" | ") {
        let p = plane_point_group(key)?;
        let index = settings[symbol];
        let s = p.setting(index).expect("a pinned setting exists");
        return Some(match question {
            "symbol" => s.symbol().into(),
            "operations" => linear(s.operations()),
            "generators" => linear(s.generators()),
            _ => return None,
        });
    }
    let p = plane_point_group(subject)?;
    Some(match question {
        "pointGroup" => point_group_record(p),
        "settings" => settings_list(p.settings(), Setting::<PlanePointGroup>::symbol),
        _ => return None,
    })
}

#[test]
fn every_pinned_call_of_the_plane_catalogue_in_the_itc_baseline_gives_what_symcrys_gives() {
    let pins = pin_file("space_groups_itc_baseline.pins.json").pins;
    // The settings of the point groups by symbol, from the pins of `settings`.
    let mut settings = BTreeMap::new();
    for pin in &pins {
        if pin["id"]
            .as_str()
            .is_some_and(|id| id.ends_with(": settings"))
        {
            for s in pin["value"].as_array().expect("a list of settings") {
                let symbol = s["symbol"].as_str().expect("a symbol").to_string();
                let index = usize::try_from(s["index"].as_u64().expect("an index")).unwrap();
                settings.insert(symbol, index);
            }
        }
    }
    let mut compared = BTreeMap::<String, usize>::new();
    for pin in &pins {
        let id = pin["id"].as_str().expect("an id");
        let Some(got) = baseline_answer(id, &settings) else {
            continue;
        };
        let question = id.split_once(": ").expect("an id names its question").1;
        let pinned = if question == "planeGroup" {
            without_origin(&pin["value"])
        } else {
            pin["value"].clone()
        };
        assert_eq!(got, pinned, "{id}");
        *compared.entry(question.to_string()).or_default() += 1;
    }
    let expected = [
        ("planeGroup", 17),
        ("symbol full", 17),
        ("operations", 17 + 11),
        ("generators", 17 + 11),
        ("pointGroup", 10),
        ("settings", 10),
        ("symbol", 11),
    ];
    for (question, count) in expected {
        assert_eq!(compared.get(question), Some(&count), "{question}");
    }
    assert_eq!(compared.len(), expected.len());
}

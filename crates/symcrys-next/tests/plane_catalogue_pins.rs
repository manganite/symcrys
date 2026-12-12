//! The plane groups and the plane point groups give what symcrys gives for them: every pin of
//! `planeGroup`, `symbol`, `operations`, `generators`, `pointGroup` and `settings` of the plane in
//! `space_groups_itc_baseline.pins.json`. The pins of the entry point `symcrys/plane` of
//! `api.pins.json` are replayed by `api_pins.rs`.
//!
//! The crate gives typed values where symcrys gives text and numbers: each is written here as
//! symcrys writes it, the crystal system and the Bravais lattice by their names, the point group
//! and its setting as two fields, a translation as its value.

mod common;

use std::collections::BTreeMap;

use common::keys::{plane_group, plane_point_group};
use common::pins::pin_file;
use serde_json::{Value, json};
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::plane_point_groups::{PlaneCrystalSystem, PlanePointGroup};
use symcrys_next::{AffineOp, CatalogueKey, PointOp, Rational, Setting, Vector};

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

/// `planeGroup` of symcrys.
fn plane_group_record(g: PlaneGroup) -> Value {
    let point = g.default_setting().point_group();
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
        "originSiteSymmetry": g
            .default_setting()
            .wyckoff_position(Vector::<Rational, 2>::zero())
            .expect("the origin has a Wyckoff position")
            .site_symmetry(),
    })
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
        // `m` has the setting `11m` after the pinned one, which symcrys lacks
        // (`tests/pins/DEVIATIONS.md`, "The plane point group `m` has a second setting").
        let got = if id == "m: settings" {
            let mut list = got.as_array().expect("a list of settings").clone();
            let added = list.pop().expect("the setting 11m");
            assert_eq!(added["symbol"], "11m", "{id}");
            assert_eq!(added["isDefault"], false, "{id}");
            Value::from(list)
        } else {
            got
        };
        assert_eq!(got, pin["value"], "{id}");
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

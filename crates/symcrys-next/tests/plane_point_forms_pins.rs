//! The directions, edges, Wyckoff positions and edge forms of the plane point groups give what
//! symcrys gives: every pin of the entry point `symcrys/plane` of `api.pins.json` for
//! `siteSymmetry`, `orbit` and `wyckoffPosition` with a `{ uv }` or `{ hk }`, for
//! `wyckoffPositions` and `crystalForms` of a plane point group, and the `CRYSTAL_FORM_TYPES` pin
//! with the names and numbers of edges of the ten kinds.
//!
//! The crate gives typed values where symcrys gives text (`tests/pins/DEVIATIONS.md`): each is
//! written here as symcrys writes it.

mod common;

use std::collections::BTreeMap;

use common::keys::plane_point_group;
use common::pins::{Outcome, api_pins};
use serde_json::{Value, json};
use symcrys_next::analysis::{CrystalForm, OrbitEntry, SiteSymmetry, WyckoffPosition};
use symcrys_next::catalogue::PlaneCrystalFormType;
use symcrys_next::lattice::{Hkl, Uvw};

fn position_record(p: &WyckoffPosition<2>) -> Value {
    json!({
        "letter": p.letter().to_string(),
        "multiplicity": p.multiplicity(),
        "siteSymmetry": p.site_symmetry(),
        "coordinates": p.coordinates().iter().map(ToString::to_string).collect::<Vec<_>>(),
        "millerIndices": p.miller_indices().to_string(),
        "siteSymmetryOperations": p.site_symmetry_operations(),
    })
}

fn form_record(f: &CrystalForm<2>) -> Value {
    json!({
        "letter": f.letter().to_string(),
        "multiplicity": f.multiplicity(),
        "siteSymmetry": f.site_symmetry(),
        "basic": f.is_basic(),
        "formType": f.form_type().to_string(),
        "millerIndices": f.miller_indices().to_string(),
    })
}

fn site_record(site: &SiteSymmetry) -> Value {
    json!({
        "operations": site.operations,
        "multiplicity": site.multiplicity,
        "general": site.general,
    })
}

fn orbit_record<D>(
    orbit: &[OrbitEntry<D>],
    field: &str,
    components: impl Fn(&D) -> [i64; 2],
) -> Value {
    orbit
        .iter()
        .map(|e| json!({ field: components(&e.image), "operations": e.operations }))
        .collect()
}

fn pair(v: &Value) -> [i64; 2] {
    [v[0].as_i64().unwrap(), v[1].as_i64().unwrap()]
}

#[test]
fn every_pinned_direction_edge_and_form_of_a_plane_point_group_gives_what_symcrys_gives() {
    let mut compared = BTreeMap::<String, usize>::new();
    for pin in api_pins().iter().filter(|p| p.entry == "symcrys/plane") {
        let Some(args) = &pin.args else { continue };
        let Some(group) = args
            .first()
            .and_then(Value::as_str)
            .and_then(plane_point_group)
        else {
            continue;
        };
        let options = args.last().unwrap();
        let index = options["setting"]
            .as_u64()
            .map_or(1, |i| usize::try_from(i).unwrap());
        let s = group.setting(index).unwrap();
        let uv = args.get(1).and_then(|a| a.get("uv")).map(pair);
        let hk = args.get(1).and_then(|a| a.get("hk")).map(pair);
        let got = match (pin.name.as_str(), uv, hk) {
            ("wyckoffPositions", ..) => s.wyckoff_positions().iter().map(position_record).collect(),
            ("crystalForms", ..) => s.crystal_forms().iter().map(form_record).collect(),
            ("siteSymmetry", Some(d), _) => site_record(&s.site_symmetry(Uvw(d)).unwrap()),
            ("siteSymmetry", _, Some(e)) => site_record(&s.site_symmetry(Hkl(e)).unwrap()),
            ("orbit", Some(d), _) => orbit_record(&s.orbit(Uvw(d)).unwrap(), "uv", |u| u.0),
            ("orbit", _, Some(e)) => orbit_record(&s.orbit(Hkl(e)).unwrap(), "hk", |h| h.0),
            ("wyckoffPosition", Some(d), _) => position_record(s.wyckoff_position(Uvw(d)).unwrap()),
            ("wyckoffPosition", _, Some(e)) => position_record(s.wyckoff_position(Hkl(e)).unwrap()),
            _ => continue,
        };
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!("{} {args:?}: a pinned error", pin.name)
        };
        assert_eq!(&got, pinned, "{} {args:?}", pin.name);
        let kind = match (uv, hk) {
            (Some(_), _) => " uv",
            (_, Some(_)) => " hk",
            _ => "",
        };
        *compared.entry(format!("{}{kind}", pin.name)).or_default() += 1;
    }
    let expected: BTreeMap<String, usize> = [
        ("crystalForms", 11),
        ("orbit hk", 33),
        ("orbit uv", 33),
        ("siteSymmetry hk", 33),
        ("siteSymmetry uv", 33),
        ("wyckoffPosition hk", 33),
        ("wyckoffPosition uv", 33),
        ("wyckoffPositions", 11),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(compared, expected);
}

#[test]
fn the_kinds_of_edge_forms_are_those_symcrys_names() {
    let pin = api_pins()
        .into_iter()
        .find(|p| p.entry == "symcrys/plane" && p.name == "CRYSTAL_FORM_TYPES")
        .unwrap();
    let Outcome::Value(Value::Object(pinned)) = &pin.outcome else {
        panic!("the pin is a map");
    };
    let mut keys: Vec<String> = PlaneCrystalFormType::ALL
        .iter()
        .map(ToString::to_string)
        .collect();
    keys.sort();
    let mut theirs: Vec<String> = pinned.keys().cloned().collect();
    theirs.sort();
    assert_eq!(theirs, keys);
    for &t in PlaneCrystalFormType::ALL {
        let p = &pinned[&t.to_string()];
        assert_eq!(p["edges"], json!(t.edges()), "{t}");
        let name = p["name"].as_str().unwrap().to_lowercase();
        assert_eq!(t.names(), [name.as_str()], "{t}");
    }
}

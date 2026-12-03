//! The descriptions of the operations of the plane give what symcrys gives: every pin of
//! `describeOperations` of the entry point `symcrys/plane` in `api.pins.json` and in
//! `space_groups_itc_baseline.pins.json`, for the 17 plane groups and the 11 settings of the plane
//! point groups.
//!
//! The crate gives typed and exact values (`tests/pins/DEVIATIONS.md`): the location of a symmetry
//! element as a coordinate doublet, whose constant is symcrys's `point` and whose column is its
//! `direction`. A plane point group is described by its linear parts only, as the point groups of
//! space are; symcrys gives besides the `point` 0,0 and the `direction` of a mirror line, which
//! are compared here from the plane group with the same operations and no translations, whose
//! linear parts the point group describes alike.

mod common;

use std::collections::BTreeMap;

use common::keys::{plane_group, plane_point_group};
use common::pins::{ApiPin, Outcome, api_pins, pin_file};
use common::plane::record;
use serde_json::Value;
use symcrys_next::OperationDescription;
use symcrys_next::plane::{PlaneGroup, PlanePointGroup};
use symcrys_next::{CatalogueKey, Setting};

fn plane_group_records(g: PlaneGroup) -> Value {
    g.default_setting()
        .describe_operations()
        .iter()
        .map(record)
        .collect()
}

/// The plane group whose operations are those of the setting, without translations: the
/// symmorphic group with a primitive lattice.
fn without_translations(s: Setting<PlanePointGroup>) -> PlaneGroup {
    let found: Vec<PlaneGroup> = PlaneGroup::ALL
        .iter()
        .copied()
        .filter(|g| {
            g.point_group() == s
                && g.default_setting().operations().iter().all(|op| {
                    op.translation_part()
                        .components()
                        .iter()
                        .all(|t| t.is_zero())
                })
        })
        .collect();
    assert_eq!(found.len(), 1, "{s:?}");
    found[0]
}

/// The records of a setting of a plane point group: its own descriptions, with the location and
/// direction of the plane group of the same operations.
fn point_group_records(s: Setting<PlanePointGroup>) -> Value {
    let g = without_translations(s).default_setting();
    let own: &[OperationDescription<2>] = s.describe_operations();
    assert_eq!(own.len(), g.operations().len());
    own.iter()
        .zip(g.operations().iter().zip(g.describe_operations()))
        .zip(s.operations())
        .map(|((d, (op, located)), point_op)| {
            assert_eq!(op.linear_part(), point_op.linear_part(), "{s:?}");
            assert_eq!(d, &located.linear, "{s:?}");
            record(located)
        })
        .collect()
}

fn value(pin: &ApiPin) -> &Value {
    match &pin.outcome {
        Outcome::Value(v) => v,
        Outcome::Error { message, .. } => panic!("{} {:?}: {message}", pin.name, pin.args),
    }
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

#[test]
fn every_pinned_description_of_the_plane_gives_what_symcrys_gives() {
    let mut compared = BTreeMap::<&str, usize>::new();
    for pin in api_pins() {
        if pin.entry != "symcrys/plane" || pin.name != "describeOperations" {
            continue;
        }
        let key = pin.args.as_ref().expect("arguments")[0]
            .as_str()
            .expect("a key");
        let (got, kind) = if let Some(g) = plane_group(key) {
            (plane_group_records(g), "plane group")
        } else {
            let p = plane_point_group(key).unwrap_or_else(|| panic!("no key {key}"));
            let s = p.setting(setting_index(&pin)).expect("a pinned setting");
            (point_group_records(s), "point group")
        };
        assert_eq!(&got, value(&pin), "{key} {:?}", pin.args);
        *compared.entry(kind).or_default() += 1;
    }
    assert_eq!(compared.get("plane group"), Some(&17));
    assert_eq!(compared.get("point group"), Some(&11));
}

#[test]
fn every_description_of_the_plane_in_the_itc_baseline_gives_what_symcrys_gives() {
    let pins = pin_file("space_groups_itc_baseline.pins.json").pins;
    let mut compared = BTreeMap::<&str, usize>::new();
    for pin in &pins {
        let id = pin["id"].as_str().expect("an id");
        let Some(subject) = id.strip_suffix(": describeOperations") else {
            continue;
        };
        let (got, kind) = if let Some(g) = plane_group(subject) {
            (plane_group_records(g), "plane group")
        } else {
            let (key, symbol) = subject.split_once(" | ").expect("key | setting");
            let s: Setting<PlanePointGroup> = symbol.parse().expect("a setting by its symbol");
            assert_eq!(Some(s.key()), plane_point_group(key), "{id}");
            (point_group_records(s), "point group")
        };
        assert_eq!(got, pin["value"], "{id}");
        *compared.entry(kind).or_default() += 1;
    }
    assert_eq!(compared.get("plane group"), Some(&17));
    assert_eq!(compared.get("point group"), Some(&11));
}

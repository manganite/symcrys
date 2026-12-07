//! The operations of a caller of the plane are described as symcrys describes them: every pin of
//! `describeOperationsOf` in `space_groups_itc_baseline.pins.json`, the operations of each plane
//! group. The pins of the entry point `symcrys/plane` of `api.pins.json` are replayed by
//! `api_pins.rs`.

mod common;

use common::keys::plane_group;
use common::pins::pin_file;
use common::plane::record;
use serde_json::Value;
use symcrys_next::CatalogueKey;
use symcrys_next::plane_groups::PlaneGroup;

#[test]
fn every_description_of_a_list_in_the_itc_baseline_gives_what_symcrys_gives() {
    let mut compared = 0;
    for pin in &pin_file("space_groups_itc_baseline.pins.json").pins {
        let id = pin["id"].as_str().expect("an id");
        let Some(key) = id.strip_suffix(": describeOperationsOf(operations)") else {
            continue;
        };
        let group: PlaneGroup = plane_group(key).unwrap_or_else(|| panic!("no plane group {key}"));
        let got: Value = group
            .default_setting()
            .operations()
            .iter()
            .map(|op| record(&op.describe().unwrap()))
            .collect();
        assert_eq!(got, pin["value"], "{id}");
        compared += 1;
    }
    assert_eq!(compared, PlaneGroup::ALL.len());
}

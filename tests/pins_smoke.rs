//! Smoke test verifying that upstream reference tables and regression pins are present.

use std::fs;
use std::path::Path;

#[test]
fn reference_tables_and_regression_pins_are_present_and_valid_json() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));

    let references_dir = manifest_dir.join("references");
    assert!(references_dir.is_dir(), "missing references/ directory");
    assert!(references_dir.join("itc/vol-a-table-2.1.3.1.md").is_file());
    assert!(references_dir.join("birss/table-6.md").is_file());

    let pins_dir = manifest_dir.join("tests/pins");
    let pin_files = [
        "api.pins.json",
        "point_groups_itc_baseline.pins.json",
        "point_groups_itc_settings.fixtures.json",
        "space_groups_itc_baseline.pins.json",
        "tensors_itc_baseline.pins.json",
    ];

    for file in pin_files {
        let path = pins_dir.join(file);
        let raw =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {file}: {e}"));
        let parsed: serde_json::Value =
            serde_json::from_str(&raw).unwrap_or_else(|e| panic!("invalid JSON in {file}: {e}"));
        assert!(parsed.is_object() || parsed.is_array());
    }
}

//! The shared test data are complete and readable: every transcription under `references/` has a
//! title, a source and well-formed tables, every pin file of `tests/pins/` loads, and the API pins
//! cover the exports of the three entry points of symcrys.

mod common;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use common::markdown::{Document, Table, join_row, split_row, tables};
use common::pins::{Outcome, api_pins, json, pin_file};
use proptest::prelude::*;

#[test]
fn every_transcription_has_a_title_a_source_and_well_formed_tables() {
    let files = common::files("references", ".md");
    assert!(!files.is_empty(), "no transcriptions under references/");
    let mut table_count = 0;
    for file in &files {
        let doc = Document::parse(&common::read(file));
        assert!(doc.title().is_some(), "{file}: no title");
        assert!(doc.source().is_some(), "{file}: no source");
        let file_tables = doc.tables().unwrap_or_else(|e| panic!("{file}: {e}"));
        table_count += file_tables.len();
        for table in &file_tables {
            assert!(
                table.header.iter().all(|h| !h.is_empty()),
                "{file}: a table with an empty header cell: {:?}",
                table.header
            );
        }
    }
    assert!(table_count > 0, "no tables under references/");
}

#[test]
fn the_source_is_the_paragraph_or_list_of_the_head_note() {
    let wrapped =
        Document::parse("# T\n\nSource: ITD (2013), Chapter 1.5,\nTable 1.5.2.4, p. 1.\n\nMore.");
    assert_eq!(
        wrapped.source().as_deref(),
        Some("ITD (2013), Chapter 1.5, Table 1.5.2.4, p. 1.")
    );
    let listed = Document::parse("# T\n\nSources:\n\n- ITA (2016),\n  p. 1.\n- ITD.\n\n## A");
    assert_eq!(
        listed.source().as_deref(),
        Some("- ITA (2016), p. 1. - ITD.")
    );
    let late = Document::parse("# T\n\nNo source here.\n\n## A\nSource: not the head note");
    assert_eq!(late.source(), None);
    assert_eq!(Document::parse("# \n").title(), None);
}

#[test]
fn sections_end_at_the_next_heading_of_their_level_and_match_by_name() {
    let doc = Document::parse("# T\n\nSource: S\n\n## A\nx: 1\n### A.1\ny: 2\n## B\nx: 3\n");
    let a = doc.section("A").expect("section A");
    assert_eq!(a.level, 2);
    assert_eq!(a.field("x"), Some("1"));
    assert_eq!(
        a.field("y"),
        Some("2"),
        "a subsection belongs to its section"
    );
    assert_eq!(doc.section("B").and_then(|b| b.field("x")), Some("3"));
    assert_eq!(doc.section("A.1").and_then(|s| s.field("x")), None);

    let numbered = Document::parse("# T\n\n## Table 10\nx: 10\n## Table 1: forms\nx: 1\n");
    assert_eq!(
        numbered.section("Table 1").and_then(|s| s.field("x")),
        Some("1")
    );
}

#[test]
fn code_fences_hold_neither_headings_nor_tables() {
    let doc = Document::parse("# T\n\n```\n## not a heading\n| not | a row |\n```\n## A\n");
    let headings: Vec<&str> = doc.sections().iter().map(|s| s.heading).collect();
    assert_eq!(headings, ["T", "A"]);
    assert_eq!(doc.tables(), Ok(vec![]));
}

#[test]
fn a_table_without_separator_or_with_a_ragged_row_is_refused() {
    let lines = |t: &str| t.lines().map(str::to_string).collect::<Vec<_>>();
    assert!(tables(&lines("| a | b |\n| 1 | 2 |")).is_err());
    assert!(tables(&lines("| a | b |\n|---|---|\n| 1 |")).is_err());
    assert_eq!(
        tables(&lines("| a | b |\n|:--|--:|\n| 1 \\| 2 | 3 |")).unwrap(),
        vec![Table {
            header: vec!["a".into(), "b".into()],
            rows: vec![vec!["1 | 2".into(), "3".into()]],
        }]
    );
}

#[test]
fn every_pin_file_loads_with_its_note_revision_and_distinct_ids() {
    let files = common::files("tests/pins", ".pins.json");
    let names: Vec<&str> = files
        .iter()
        .map(|f| f.strip_prefix("tests/pins/").expect("under tests/pins"))
        .collect();
    assert!(names.contains(&"api.pins.json"), "{names:?}");
    let baseline: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| *n != "api.pins.json")
        .collect();
    assert!(!baseline.is_empty(), "no baseline pins");
    let revisions: BTreeSet<String> = baseline
        .iter()
        .map(|name| {
            let file = pin_file(name);
            assert!(!file.note.is_empty() && !file.pins.is_empty(), "{name}");
            let ids: Vec<&str> = file
                .pins
                .iter()
                .map(|p| {
                    p["id"]
                        .as_str()
                        .unwrap_or_else(|| panic!("{name}: a pin without id"))
                })
                .collect();
            let distinct: HashSet<&str> = ids.iter().copied().collect();
            assert_eq!(distinct.len(), ids.len(), "{name}: ids repeat");
            assert!(
                file.pins.iter().all(|p| p.get("value").is_some()),
                "{name}: a pin without value"
            );
            file.revision
        })
        .collect();
    assert_eq!(
        revisions.len(),
        1,
        "baseline pins of several revisions: {revisions:?}"
    );

    let api = pin_file("api.pins.json");
    assert!(!api.note.is_empty() && !api.revision.is_empty() && !api.pins.is_empty());
    for fixture in common::files("tests/pins", ".fixtures.json") {
        let name = fixture
            .strip_prefix("tests/pins/")
            .expect("under tests/pins");
        assert!(
            json(name)["note"].as_str().is_some_and(|n| !n.is_empty()),
            "{name}: no note"
        );
    }

    let settings = json("point_groups_itc_settings.fixtures.json");
    assert_eq!(
        settings["settings"].as_object().map(serde_json::Map::len),
        Some(32),
        "settings fixtures for the 32 crystal classes"
    );
}

#[test]
fn api_pins_hold_calls_of_58_57_and_37_exports_of_the_three_entry_points() {
    let pins = api_pins();
    let mut names: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for pin in &pins {
        names.entry(&pin.entry).or_default().insert(&pin.name);
        if pin.args.is_none() {
            assert!(
                pin.name.chars().all(|c| c.is_ascii_uppercase() || c == '_'),
                "{}: a call without arguments that is not a constant",
                pin.name
            );
        }
        if let Outcome::Error { class, message } = &pin.outcome {
            assert_eq!(class, "RangeError", "{}: {message}", pin.name);
        }
    }
    let counts: Vec<(&str, usize)> = names.iter().map(|(e, n)| (*e, n.len())).collect();
    assert_eq!(
        counts,
        [
            ("symcrys", 58),
            ("symcrys/magnetic", 57),
            ("symcrys/plane", 37)
        ]
    );
}

proptest! {
    #[test]
    fn a_row_reads_back_as_written(cells in prop::collection::vec("[a-z0-9 |'/,.\\\\-]{0,8}", 1..6)) {
        let cells: Vec<String> = cells.iter().map(|c| c.trim().to_string()).collect();
        prop_assert_eq!(split_row(&join_row(&cells)), cells);
    }

    #[test]
    fn a_table_reads_back_as_written(
        width in 1_usize..5,
        header in prop::collection::vec("[a-z0-9|\\\\]{1,6}", 4),
        rows in prop::collection::vec(prop::collection::vec("[a-z0-9 |\\\\-]{0,6}", 4), 0..5),
    ) {
        let trim = |r: &Vec<String>| r[..width].iter().map(|c| c.trim().to_string()).collect::<Vec<_>>();
        let header: Vec<String> = trim(&header);
        let rows: Vec<Vec<String>> = rows.iter().map(trim).collect();
        let mut lines = vec![join_row(&header), join_row(&vec!["---".to_string(); width])];
        lines.extend(rows.iter().map(|r| join_row(r)));
        prop_assert_eq!(tables(&lines).unwrap(), vec![Table { header, rows }]);
    }
}

//! The plane-group symbols of International Tables (1952) against print: ITA 2016 § 2.1.3.4,
//! "Changes in Hermann–Mauguin space-group symbols as compared with the 1952 and 1935 editions",
//! item (i), and Table 2.1.3.2 (p. 152), re-parsed from `references/itc/vol-a-table-2.1.3.2.md`.
//! Each printed 1952 short symbol of the table is read as the plane group of the present edition,
//! whose short symbol is the printed one and equals its full symbol, with the printed number. The
//! two further changes the text names are written as the present edition writes them; their 1952
//! spellings, a point-group symbol and a full symbol, name no group.

use std::path::PathBuf;

use symcrys::plane::{
    PLANE_GROUP_KEYS, SymbolForm, SymbolOptions, find_plane_group, find_point_group, plane_group,
    symbol, symbol_with,
};

fn read() -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("references/itc/vol-a-table-2.1.3.2.md"),
    )
    .unwrap()
}

/// The rows of the table under `heading`, header and separator dropped, cells trimmed.
fn rows(text: &str, heading: &str) -> Vec<Vec<String>> {
    let start = text.find(heading).unwrap();
    text[start..]
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_owned())
                .collect()
        })
        .collect()
}

fn full(key: symcrys::plane::PlaneGroupKey) -> String {
    symbol_with(key, &SymbolOptions::new().with_form(SymbolForm::Full))
        .unwrap()
        .replace(' ', "")
}

#[test]
fn each_short_symbol_of_1952_is_read_as_the_plane_group_of_the_present_edition() {
    let table = rows(&read(), "## Table 2.1.3.2");
    let numbers: Vec<&str> = table.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(numbers, ["6", "7", "8", "9", "11", "12", "17"]);
    for row in &table {
        let found = find_plane_group(&row[1]).unwrap();
        assert_eq!(found.setting, Some(1), "{row:?}");
        assert_eq!(symbol(found.key), row[2], "{row:?}");
        assert_eq!(full(found.key), row[2], "{row:?}");
        assert_eq!(plane_group(found.key).number.to_string(), row[0], "{row:?}");
    }
}

#[test]
fn the_further_changes_of_the_text_are_written_as_the_present_edition_writes_them() {
    let further = rows(&read(), "## Further changes");
    assert_eq!(further.len(), 2);
    let (point_group, full_symbol) = (&further[0], &further[1]);
    assert!(point_group[0].contains("point group with two mutually perpendicular mirror lines"));
    let found = find_point_group(&point_group[2]).unwrap();
    assert_eq!(
        (symbol(found.key), found.setting),
        (point_group[2].clone(), Some(1))
    );
    assert!(find_point_group(&point_group[1]).is_none());
    let number: usize = full_symbol[0]
        .split("No. ")
        .nth(1)
        .and_then(|s| s.split(',').next())
        .unwrap()
        .parse()
        .unwrap();
    let key = PLANE_GROUP_KEYS
        .into_iter()
        .find(|&k| plane_group(k).number == number)
        .unwrap();
    assert_eq!(full(key), full_symbol[2]);
    assert!(find_plane_group(&full_symbol[1]).is_none());
}

//! The transcriptions of ITC Vol. D Chapter 1.5 that several tests read alike: Table 1.5.2.3
//! (pp. 111–112), the crystallographic point groups and the black-and-white groups, and the
//! numbers that the text beside a table prints.

use super::markdown::{Document, Table};

/// The transcription of ITC Vol. D Table 1.5.2.3.
pub const TABLE_1_5_2_3: &str = "references/itc/vol-d-table-1.5.2.3.md";

/// The one table of the transcription.
pub fn table_1_5_2_3() -> Table {
    let mut tables = Document::parse(&super::read(TABLE_1_5_2_3))
        .tables()
        .unwrap();
    assert_eq!(tables.len(), 1, "Table 1.5.2.3: one table");
    let table = tables.remove(0);
    assert!(!table.rows.is_empty(), "Table 1.5.2.3: no rows");
    table
}

/// A number that the text beside a table prints, by what it counts: the row `count` of the
/// section "Numbers printed …" of the transcription `file`, whose number is in its printed words.
pub fn printed_number(file: &str, count: &str) -> usize {
    let doc = Document::parse(&super::read(file));
    let section = doc
        .sections()
        .into_iter()
        .find(|s| s.heading.starts_with("Numbers printed"))
        .unwrap_or_else(|| panic!("{file}: no section of printed numbers"));
    let table = section.tables().unwrap().remove(0);
    assert_eq!(table.header, ["Count", "Number", "As printed"], "{file}");
    let row = table
        .rows
        .iter()
        .find(|r| r[0] == count)
        .unwrap_or_else(|| panic!("{file}: no number of {count}"));
    assert!(
        row[2].contains(&row[1]),
        "{count}: the number is in the words"
    );
    row[1].parse().unwrap()
}

/// Whether a printed Schoenflies symbol names a black-and-white group: `G(H)`, the group G with
/// its subgroup H of the operations without time reversal in brackets (`C2(C1)`), where a class is
/// printed as G alone.
pub fn is_black_white(schoenflies: &str) -> bool {
    schoenflies.contains('(')
}

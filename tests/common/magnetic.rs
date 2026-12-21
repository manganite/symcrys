//! The tables of ITC Vol. D Chapter 1.5 that several tests read alike: Table 1.5.2.3
//! (pp. 111–112), the crystallographic point groups and the black-and-white groups, and Table
//! 1.5.8.3 (p. 142), the magnetoelectric types of the magnetic point groups.

use super::markdown::{Document, Table};

/// The transcription of ITC Vol. D Table 1.5.2.3.
pub const TABLE_1_5_2_3: &str = "references/itc/vol-d-table-1.5.2.3.md";

/// The transcription of ITC Vol. D Table 1.5.8.3.
pub const TABLE_1_5_8_3: &str = "references/itc/vol-d-table-1.5.8.3.md";

/// The one table of a transcription, with the header `header`.
fn only_table(file: &str, header: &[&str]) -> Table {
    let mut tables = Document::parse(&super::read(file)).tables().unwrap();
    assert_eq!(tables.len(), 1, "{file}: one table");
    let table = tables.remove(0);
    assert_eq!(table.header, header, "{file}: the header");
    assert!(!table.rows.is_empty(), "{file}: no rows");
    table
}

/// ITC Vol. D Table 1.5.2.3, its one table.
pub fn table_1_5_2_3() -> Table {
    only_table(
        TABLE_1_5_2_3,
        &[
            "System",
            "Schoenflies",
            "Shubnikov",
            "Short",
            "Full",
            "Symmetry operators",
        ],
    )
}

/// ITC Vol. D Table 1.5.8.3, its one table: type, inversions, terms, groups and number.
pub fn table_1_5_8_3() -> Table {
    only_table(
        TABLE_1_5_8_3,
        &["Type", "Inversions", "Terms", "Groups", "Number"],
    )
}

/// Whether a printed Schoenflies symbol names a black-and-white group: `G(H)`, the group G with
/// its subgroup H of the operations without time reversal in brackets (`C2(C1)`), where a class is
/// printed as G alone.
pub fn is_black_white(schoenflies: &str) -> bool {
    schoenflies.contains('(')
}

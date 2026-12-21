//! ITC Vol. D Table 1.5.2.3 (pp. 111–112), the 32 crystallographic point groups and the 58
//! black-and-white groups, as several tests read it.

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

/// Whether a printed Schoenflies symbol names a black-and-white group: `G(H)`, the group G with
/// its subgroup H of the operations without time reversal in brackets (`C2(C1)`), where a class is
/// printed as G alone.
pub fn is_black_white(schoenflies: &str) -> bool {
    schoenflies.contains('(')
}

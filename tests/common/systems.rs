//! ITA 2016 Table 2.1.1.1 (p. 143), the crystal families, crystal systems and Bravais lattices of
//! one, two and three dimensions, as `references/itc/vol-a-table-2.1.1.1.md` transcribes it: one
//! reader for every test.

use super::markdown::{Document, Table};

/// The transcription.
pub const TABLE_2_1_1_1: &str = "references/itc/vol-a-table-2.1.1.1.md";

/// The block of the dimension `n`: for space the first table of the transcription, whose block
/// has no heading of its own; for the plane and the line the sections "Two dimensions" and "One
/// dimension".
pub fn block(n: usize) -> Table {
    let doc = Document::parse(&super::read(TABLE_2_1_1_1));
    let mut tables = match n {
        3 => doc.tables().unwrap(),
        2 => doc.section("Two dimensions").unwrap().tables().unwrap(),
        1 => doc.section("One dimension").unwrap().tables().unwrap(),
        _ => panic!("no block of Table 2.1.1.1 in {n} dimensions"),
    };
    let table = tables.remove(0);
    assert!(
        !table.rows.is_empty(),
        "Table 2.1.1.1, {n} dimensions: no rows"
    );
    table
}

/// A point group of the column "Crystallographic point groups" with the box it is printed in:
/// `(L)` a Laue group, `(H)` a Laue group that is a holohedry, none for the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkedGroup {
    pub symbol: String,
    pub mark: Option<char>,
}

impl MarkedGroup {
    /// Whether the group is printed in a box: a Laue group.
    pub fn is_laue(&self) -> bool {
        self.mark.is_some()
    }

    /// Whether the group is printed in a full box: a holohedry.
    pub fn is_holohedry(&self) -> bool {
        self.mark == Some('H')
    }
}

/// The point groups of a printed cell, `3, -3 (L), 32, 3m, -3m (H)`, each with its mark.
pub fn marked_groups(cell: &str) -> Vec<MarkedGroup> {
    cell.split(", ")
        .map(|g| match g.trim().split_once(' ') {
            Some((symbol, "(L)")) => MarkedGroup {
                symbol: symbol.to_string(),
                mark: Some('L'),
            },
            Some((symbol, "(H)")) => MarkedGroup {
                symbol: symbol.to_string(),
                mark: Some('H'),
            },
            None => MarkedGroup {
                symbol: g.trim().to_string(),
                mark: None,
            },
            _ => panic!("a point group with a mark (L) or (H): {g}"),
        })
        .collect()
}

/// The names of a printed cell of a crystal family, crystal system or lattice system: the first
/// name and the second one in brackets, where print gives one ("Triclinic (anorthic)").
pub fn names(cell: &str) -> (String, Option<String>) {
    let cell = cell.trim();
    match cell.split_once(" (") {
        Some((first, second)) => (
            first.to_string(),
            Some(
                second
                    .strip_suffix(')')
                    .unwrap_or_else(|| panic!("a second name in brackets: {cell}"))
                    .to_string(),
            ),
        ),
        None => (cell.to_string(), None),
    }
}

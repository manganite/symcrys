//! The ten plane point groups of ITA 2016 Table 3.2.3.1 (pp. 742–744), as
//! `references/itc/vol-a-table-3.2.3.1.md` transcribes them: one reader for every test, its
//! columns taken by name.

use super::markdown::{Document, Table};

/// The transcription.
pub const TABLE_3_2_3_1: &str = "references/itc/vol-a-table-3.2.3.1.md";

/// A printed position, each cell as printed.
#[derive(Debug, Clone)]
pub struct PlanePosition {
    /// The headline symbol of the group in its orientation (`3m1`).
    pub group: String,
    pub multiplicity: String,
    pub letter: String,
    /// The oriented site-symmetry symbol.
    pub site: String,
    /// The coordinate doublets, separated by `; `.
    pub coordinates: String,
}

/// A printed edge form, each cell as printed.
#[derive(Debug, Clone)]
pub struct PlaneForm {
    pub group: String,
    pub letter: String,
    /// `basic` or `limiting`.
    pub form: String,
    /// The name of the edge form, empty for the origin.
    pub edge_form: String,
    /// The Miller indices of the edges, separated by `; `, empty for the origin.
    pub edges: String,
}

/// The one table of the section `heading`, with the columns `columns`.
fn table(heading: &str, columns: &[&str]) -> (Table, Vec<usize>) {
    let doc = Document::parse(&super::read(TABLE_3_2_3_1));
    let mut tables = doc
        .section(heading)
        .unwrap_or_else(|| panic!("Table 3.2.3.1: no section {heading}"))
        .tables()
        .unwrap();
    assert_eq!(tables.len(), 1, "Table 3.2.3.1, {heading}: one table");
    let table = tables.remove(0);
    assert!(!table.rows.is_empty(), "Table 3.2.3.1, {heading}: no rows");
    let indices = columns
        .iter()
        .map(|c| {
            table
                .column(c)
                .unwrap_or_else(|| panic!("Table 3.2.3.1: no column {c}"))
        })
        .collect();
    (table, indices)
}

/// The printed positions, in printed order.
pub fn positions() -> Vec<PlanePosition> {
    let (table, c) = table(
        "Positions",
        &[
            "Group",
            "Multiplicity",
            "Letter",
            "Site symmetry",
            "Coordinates",
        ],
    );
    table
        .rows
        .iter()
        .map(|r| PlanePosition {
            group: r[c[0]].clone(),
            multiplicity: r[c[1]].clone(),
            letter: r[c[2]].clone(),
            site: r[c[3]].clone(),
            coordinates: r[c[4]].clone(),
        })
        .collect()
}

/// The printed forms, in printed order.
pub fn forms() -> Vec<PlaneForm> {
    let (table, c) = table(
        "Forms",
        &["Group", "Letter", "Form", "Edge form", "Miller indices"],
    );
    table
        .rows
        .iter()
        .map(|r| PlaneForm {
            group: r[c[0]].clone(),
            letter: r[c[1]].clone(),
            form: r[c[2]].clone(),
            edge_form: r[c[3]].clone(),
            edges: r[c[4]].clone(),
        })
        .collect()
}

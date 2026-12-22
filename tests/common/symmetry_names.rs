//! The names that ITA 2016 prints for the types of symmetry operations, their senses of rotation and
//! the symmetry elements, as the transcriptions give them: the types of isometries and the senses
//! of rotation of § 1.2.1 (pp. 12–13),
//! the symmetry elements of space of Table 1.2.3.1 (p. 20) and those of one, two and three
//! dimensions of Table 2.1.2.1 (p. 145). One reader for every test.

use super::markdown::{Document, Table};

/// ITA 2016 § 1.2.1, pp. 12–13.
pub const ISOMETRIES: &str = "references/itc/vol-a-2016-1.2.1-isometries.md";

/// ITA 2016 Table 1.2.3.1, p. 20.
pub const TABLE_1_2_3_1: &str = "references/itc/vol-a-2016-table-1.2.3.1.md";

/// ITA 2016 Table 2.1.2.1, p. 145.
pub const TABLE_2_1_2_1: &str = "references/itc/vol-a-2016-table-2.1.2.1.md";

fn table(path: &str) -> Table {
    let table = Document::parse(&super::read(path))
        .tables()
        .unwrap()
        .remove(0);
    assert!(!table.rows.is_empty(), "{path}: no rows");
    table
}

/// The senses of rotation of § 1.2.1, the table of the section "Sense of rotation": each with the
/// sense of the rotation it names (`positive`, `counter-clockwise`).
pub fn senses() -> Vec<(String, String)> {
    let doc = Document::parse(&super::read(ISOMETRIES));
    let t = doc
        .section("Sense of rotation")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    let (sense, rotation) = (t.column("Sense").unwrap(), t.column("Rotation").unwrap());
    t.rows
        .iter()
        .map(|row| (row[sense].clone(), row[rotation].clone()))
        .collect()
}

/// The types of isometries of § 1.2.1 in printed order, each the terms its item defines (item 7:
/// `reflection` and `reflection through a plane`).
pub fn isometries() -> Vec<Vec<String>> {
    let t = table(ISOMETRIES);
    let term = t.column("Term").unwrap();
    t.rows
        .iter()
        .map(|row| row[term].split("; ").map(String::from).collect())
        .collect()
}

/// The names of the symmetry elements of space of Table 1.2.3.1, in printed order.
pub fn elements_of_space() -> Vec<String> {
    let t = table(TABLE_1_2_3_1);
    let name = t.column("Name of symmetry element").unwrap();
    t.rows.iter().map(|row| row[name].clone()).collect()
}

/// A row of Table 2.1.2.1 that names a symmetry element: its symbol, the dimension of its names
/// and the names.
#[derive(Debug, Clone)]
pub struct PrintedElement {
    pub symbol: String,
    pub dimension: usize,
    pub names: Vec<String>,
}

/// The rows of Table 2.1.2.1 that name a symmetry element (not the row of the symbol 1, which
/// prints "None"). The names of a row are the names of its cell separated by commas, without the
/// remark of the dimension or of the cells, the symbol that follows a name (`n`, `-n`, `n_p`) and
/// the inversion point of a rotoinversion axis; a name keeps its words but `n-fold`, and the
/// quoted adjective of a kind of glide plane (`'Axial' glide plane` is a glide plane).
pub fn elements() -> Vec<PrintedElement> {
    let t = table(TABLE_2_1_2_1);
    let (symbol, element) = (
        t.column("Symbol").unwrap(),
        t.column("Symmetry element and its orientation").unwrap(),
    );
    t.rows
        .iter()
        .filter(|row| row[element] != "None")
        .map(|row| {
            let cell = row[element].as_str();
            let dimension = if cell.contains("(one dimension)") {
                1
            } else if cell.contains("(two dimensions)") {
                2
            } else {
                3
            };
            let cell = cell.split(" (").next().unwrap();
            let names = cell
                .split(", ")
                .filter(|name| {
                    !name.starts_with("and ")
                        && name.chars().filter(|c| c.is_alphabetic()).count() > 2
                })
                .map(|name| {
                    let name = name.strip_prefix("n-fold ").unwrap_or(name);
                    match name.strip_prefix('\'') {
                        Some(quoted) => quoted.split_once("' ").unwrap().1.to_string(),
                        None => name.to_string(),
                    }
                })
                .collect::<Vec<String>>();
            assert!(!names.is_empty(), "Table 2.1.2.1: no name in {cell}");
            PrintedElement {
                symbol: row[symbol].clone(),
                dimension,
                names,
            }
        })
        .collect()
}

/// The defining operation that Table 2.1.2.1 prints for the symbol `symbol` (`Identity` for 1).
pub fn defining_operation(symbol: &str) -> String {
    let t = table(TABLE_2_1_2_1);
    let (s, op) = (
        t.column("Symbol").unwrap(),
        t.column("Defining symmetry operation with glide or screw vector")
            .unwrap(),
    );
    let rows: Vec<&Vec<String>> = t.rows.iter().filter(|row| row[s] == symbol).collect();
    assert_eq!(
        rows.len(),
        1,
        "Table 2.1.2.1: one row of the symbol {symbol}"
    );
    rows[0][op].clone()
}

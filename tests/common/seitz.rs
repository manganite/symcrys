//! ITA 2016 Tables 1.4.2.1–1.4.2.5 (pp. 52–53), the Seitz symbols of the point operations, as
//! `references/itc/vol-a-2016-tables-1.4.2-seitz.md` transcribes them: one reader for every test,
//! its columns taken by name.

use super::markdown::Document;
use symcrys::Matrix;

/// The transcription.
pub const SEITZ: &str = "references/itc/vol-a-2016-tables-1.4.2-seitz.md";

/// A printed row, each cell as printed.
#[derive(Debug, Clone)]
pub struct SeitzRow {
    pub number: String,
    /// The coordinate triplet (a doublet in the plane).
    pub coordinates: String,
    pub orientation: String,
    /// The Seitz symbol as transcribed (`3^+_{111}`).
    pub symbol: String,
}

impl SeitzRow {
    /// The Seitz symbol in the plain spelling of the crate: `3^+_{-11-1}` as `3+_-11-1`.
    pub fn plain_symbol(&self) -> String {
        self.symbol
            .chars()
            .filter(|c| !matches!(c, '^' | '{' | '}'))
            .collect()
    }
}

/// The rows of the table `table` (`"Table 1.4.2.1"`), in printed order.
pub fn rows(table: &str) -> Vec<SeitzRow> {
    let doc = Document::parse(&super::read(SEITZ));
    let mut tables = doc
        .section(table)
        .unwrap_or_else(|| panic!("no {table}"))
        .tables()
        .unwrap();
    assert_eq!(tables.len(), 1, "{table}: one table");
    let t = tables.remove(0);
    let column = |name: &str| {
        t.column(name)
            .unwrap_or_else(|| panic!("{table}: no column {name}"))
    };
    let coordinates = t
        .column("Coordinate triplet")
        .or_else(|| t.column("Coordinate doublet"))
        .unwrap_or_else(|| panic!("{table}: no column of coordinates"));
    let (number, orientation, symbol) =
        (column("No."), column("Orientation"), column("Seitz symbol"));
    let rows: Vec<SeitzRow> = t
        .rows
        .iter()
        .map(|r| SeitzRow {
            number: r[number].clone(),
            coordinates: r[coordinates].clone(),
            orientation: r[orientation].clone(),
            symbol: r[symbol].clone(),
        })
        .collect();
    assert!(!rows.is_empty(), "{table}: no rows");
    rows
}

/// The linear part of printed coordinates without constant terms, such as `-x+y,-x,z` or
/// `y,-x`, read independently of the crate (`super::triplets`).
pub fn linear<const N: usize>(coordinates: &str) -> Matrix<i64, N> {
    Matrix::new(super::triplets::linear(coordinates))
}

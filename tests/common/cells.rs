//! The transcriptions of ITA 2016 on cells that several tests read: Table 1.5.1.1 (pp. 77–80),
//! the changes of cell; Table 2.1.1.2 (p. 144), the centring types; and the captions of
//! Figs. 1.5.1.3–1.5.1.9 (pp. 80–82), the cells of the centred and the hexagonal lattices.

use super::markdown::{Document, Table};
use symcrys::{Matrix, Rational};

/// ITA 2016 Table 1.5.1.1, pp. 77–80.
pub const TABLE_1_5_1_1: &str = "references/itc/vol-a-2016-table-1.5.1.1.md";

/// ITA 2016 Table 2.1.1.2, p. 144.
pub const TABLE_2_1_1_2: &str = "references/itc/vol-a-2016-table-2.1.1.2.md";

/// ITA 2016 Figs. 1.5.1.3–1.5.1.9, pp. 80–82.
pub const FIGURES: &str = "references/itc/vol-a-2016-figs-1.5.1.3-1.5.1.9.md";

/// A row of Table 1.5.1.1 as printed: its number, its statements, P and Q by rows (rows
/// separated by `;`, entries by spaces) and the crystal systems it applies to.
#[derive(Debug, Clone)]
pub struct CellChange {
    pub number: usize,
    /// The entries of the column "Transformation", in printed order.
    pub statements: Vec<String>,
    pub p: String,
    pub q: String,
    /// The lines of the column "Crystal system".
    pub systems: Vec<String>,
}

/// The rows of Table 1.5.1.1, numbered from 1 in printed order.
pub fn cell_changes() -> Vec<CellChange> {
    let doc = Document::parse(&super::read(TABLE_1_5_1_1));
    let table = doc.tables().unwrap().remove(0);
    let column = |name: &str| {
        table
            .column(name)
            .unwrap_or_else(|| panic!("Table 1.5.1.1: no column {name}"))
    };
    let (no, transformation, p, q, system) = (
        column("No."),
        column("Transformation"),
        column("P"),
        column("Q"),
        column("Crystal system"),
    );
    let rows: Vec<CellChange> = table
        .rows
        .iter()
        .map(|r| CellChange {
            number: r[no].parse().unwrap(),
            statements: r[transformation].split("; ").map(String::from).collect(),
            p: r[p].clone(),
            q: r[q].clone(),
            systems: r[system].split(", ").map(String::from).collect(),
        })
        .collect();
    assert!(!rows.is_empty(), "Table 1.5.1.1: no rows");
    for (k, row) in rows.iter().enumerate() {
        assert_eq!(row.number, k + 1, "Table 1.5.1.1: the rows in their order");
    }
    rows
}

/// The entries of a matrix of Table 1.5.1.1 as printed, rows separated by `;`, entries by spaces
/// (`2/3 -1/3 -1/3; 1/3 1/3 -2/3; 1/3 1/3 1/3`): each the numerator and the denominator it is
/// printed with, read without the crate.
pub fn fractions(text: &str) -> [[(i64, i64); 3]; 3] {
    let rows: Vec<Vec<(i64, i64)>> = text
        .split(';')
        .map(|row| {
            row.split_whitespace()
                .map(|x| {
                    let (n, d) = x.split_once('/').unwrap_or((x, "1"));
                    let (n, d): (i64, i64) = (n.parse().unwrap(), d.parse().unwrap());
                    assert!(d > 0, "a positive denominator: {text}");
                    (n, d)
                })
                .collect()
        })
        .collect();
    assert!(
        rows.len() == 3 && rows.iter().all(|r| r.len() == 3),
        "a matrix of order 3: {text}"
    );
    std::array::from_fn(|i| std::array::from_fn(|j| rows[i][j]))
}

/// A matrix of Table 1.5.1.1 as printed, its entries exact.
pub fn matrix(text: &str) -> Matrix<Rational, 3> {
    Matrix::new(fractions(text).map(|row| row.map(|(n, d)| Rational::new(n, d).unwrap())))
}

/// The row of Table 1.5.1.1 with the number `number`.
pub fn cell_change(number: usize) -> CellChange {
    cell_changes()
        .into_iter()
        .find(|r| r.number == number)
        .unwrap_or_else(|| panic!("Table 1.5.1.1: no row {number}"))
}

/// A centring type of Table 2.1.1.2: its symbol, the centring type of the cell, the description in
/// brackets after it where the row has one (`description with 'hexagonal axes'`), the number of
/// lattice points per cell and the coordinates of the lattice points as printed.
#[derive(Debug, Clone)]
pub struct CentringType {
    pub symbol: String,
    pub centring: String,
    pub description: Option<String>,
    pub points: usize,
    pub coordinates: String,
}

impl CentringType {
    /// The printed lattice points, each a list of coordinates; for the rhombohedrally centred cell,
    /// which prints two sets, those of the setting `setting` (`obverse` or `reverse`).
    pub fn lattice_points(&self, setting: Option<&str>) -> Vec<Vec<String>> {
        let set = match setting {
            None => self.coordinates.as_str(),
            Some(setting) => self
                .coordinates
                .split(" / ")
                .find_map(|s| s.strip_suffix(&format!(" ('{setting} setting')")))
                .unwrap_or_else(|| panic!("{}: no {setting} setting", self.symbol)),
        };
        lattice_points(set)
    }
}

/// Lattice points as printed, `0, 0, 0; 1/2, 1/2, 0`: points separated by `;`, coordinates by `,`.
pub fn lattice_points(text: &str) -> Vec<Vec<String>> {
    text.split(';')
        .map(|point| point.split(',').map(|x| x.trim().to_string()).collect())
        .collect()
}

/// The block `block` of Table 2.1.1.2 (`"Three dimensions"`).
pub fn centring_types(block: &str) -> Vec<CentringType> {
    let doc = Document::parse(&super::read(TABLE_2_1_1_2));
    let mut tables = doc
        .section(block)
        .unwrap_or_else(|| panic!("Table 2.1.1.2: no block {block}"))
        .tables()
        .unwrap();
    assert_eq!(tables.len(), 1, "Table 2.1.1.2, {block}: one table");
    let table: Table = tables.remove(0);
    let column = |name: &str| {
        table
            .column(name)
            .unwrap_or_else(|| panic!("Table 2.1.1.2: no column {name}"))
    };
    let (s, c, n, x) = (
        column("Symbol"),
        column("Centring type of cell"),
        column("Number of lattice points per cell"),
        column("Coordinates of lattice points within cell"),
    );
    table
        .rows
        .iter()
        .map(|r| {
            let (centring, description) = match r[c].split_once(" (") {
                Some((centring, d)) => (centring, Some(d.trim_end_matches(')').to_string())),
                None => (r[c].as_str(), None),
            };
            CentringType {
                symbol: r[s].clone(),
                centring: centring.to_string(),
                description,
                points: r[n].parse().unwrap(),
                coordinates: r[x].clone(),
            }
        })
        .collect()
}

/// The centring type of three dimensions with the symbol `symbol`, of the description with the
/// axes `axes` (`hexagonal` or `rhombohedral`) where the symbol has two rows: the only one.
pub fn centring_type(symbol: &str, axes: Option<&str>) -> CentringType {
    let mut found: Vec<CentringType> = centring_types("Three dimensions")
        .into_iter()
        .filter(|t| t.symbol == symbol)
        .filter(|t| {
            axes.is_none_or(|axes| {
                t.description.as_deref() == Some(&format!("description with '{axes} axes'"))
            })
        })
        .collect();
    assert_eq!(found.len(), 1, "Table 2.1.1.2: the centring type {symbol}");
    found.remove(0)
}

/// A figure of Figs. 1.5.1.3–1.5.1.9: its fields (`Lattice points, obverse setting`) and the rows
/// of the table of the cells its caption names.
pub struct Figure {
    pub fields: Vec<(String, String)>,
    pub cells: Vec<FigureCell>,
}

impl Figure {
    /// The value of the field `name`.
    pub fn field(&self, name: &str) -> &str {
        self.fields
            .iter()
            .find(|(n, _)| n == name)
            .map_or_else(|| panic!("no field {name}"), |(_, v)| v.as_str())
    }
}

/// A cell that the caption of a figure names: the part of the figure, its symbol, its basis and
/// the words that describe it.
#[derive(Debug, Clone)]
pub struct FigureCell {
    pub part: String,
    pub symbol: String,
    pub basis: Vec<String>,
    pub described_as: String,
}

/// The names of the figures of the transcription, `Fig. 1.5.1.3` to `Fig. 1.5.1.9`, in order.
pub fn figure_names() -> Vec<String> {
    let doc = Document::parse(&super::read(FIGURES));
    let names: Vec<String> = doc
        .sections()
        .iter()
        .filter(|s| s.level == 2 && s.heading.starts_with("Fig. "))
        .map(|s| {
            s.heading
                .split_once(',')
                .map_or(s.heading, |(n, _)| n)
                .to_string()
        })
        .collect();
    assert!(!names.is_empty(), "no figures");
    names
}

/// The figure `name` (`"Fig. 1.5.1.6"`).
pub fn figure(name: &str) -> Figure {
    let doc = Document::parse(&super::read(FIGURES));
    let section = doc
        .section(name)
        .unwrap_or_else(|| panic!("no section {name}"));
    let fields = section
        .lines
        .iter()
        .filter(|l| !l.starts_with('|'))
        .filter_map(|l| l.split_once(": "))
        .map(|(n, v)| (n.to_string(), v.trim().to_string()))
        .collect();
    let mut tables = section.tables().unwrap();
    assert_eq!(tables.len(), 1, "{name}: one table of cells");
    let table = tables.remove(0);
    let column = |header: &str| {
        table
            .column(header)
            .unwrap_or_else(|| panic!("{name}: no column {header}"))
    };
    let (part, cell, basis, described) = (
        column("Part"),
        column("Cell"),
        column("Basis"),
        column("Described as"),
    );
    let cells: Vec<FigureCell> = table
        .rows
        .iter()
        .map(|r| FigureCell {
            part: r[part].clone(),
            symbol: r[cell].clone(),
            basis: r[basis].split(", ").map(String::from).collect(),
            described_as: r[described].clone(),
        })
        .collect();
    assert!(!cells.is_empty(), "{name}: no cells");
    Figure { fields, cells }
}

/// The digit of a printed subscript `₁` to `₉` at the end of a symbol (`C₁`, `a₂`), if any.
pub fn subscript(symbol: &str) -> Option<u32> {
    let last = symbol.chars().last()?;
    ('₁'..='₉')
        .position(|c| c == last)
        .map(|k| u32::try_from(k).unwrap() + 1)
}

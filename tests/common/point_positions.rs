//! The Wyckoff positions of the 32 crystallographic point groups, ITA 2016 Table 3.2.3.2
//! (pp. 745–769), as `references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md` transcribes them:
//! one reader for every test, its columns taken by name.

use super::markdown::Document;

/// The transcription.
pub const WYCKOFF_POSITIONS: &str = "references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md";

/// A printed position, each cell as printed.
#[derive(Debug, Clone)]
pub struct PrintedPosition {
    /// The short symbol of the entry.
    pub short: String,
    /// The axes of the entry, empty where the table prints none.
    pub axes: String,
    pub multiplicity: String,
    pub letter: String,
    /// The oriented site-symmetry symbol.
    pub site: String,
    /// The coordinate triplets, separated by spaces, the first a representative point.
    pub coordinates: String,
    /// The Miller indices of the first face, empty for the origin.
    pub face: String,
}

impl PrintedPosition {
    /// The first coordinate triplet.
    pub fn first(&self) -> &str {
        self.coordinates.split(' ').next().unwrap()
    }
}

/// Every printed position, in printed order.
pub fn positions() -> Vec<PrintedPosition> {
    let mut tables = Document::parse(&super::read(WYCKOFF_POSITIONS))
        .tables()
        .unwrap();
    assert_eq!(tables.len(), 1, "one table of positions");
    let table = tables.remove(0);
    let column = |name: &str| {
        table
            .column(name)
            .unwrap_or_else(|| panic!("no column {name}"))
    };
    let (short, axes, multiplicity, letter, site, coordinates, face) = (
        column("Short"),
        column("Axes"),
        column("Multiplicity"),
        column("Letter"),
        column("Site symmetry"),
        column("Coordinates"),
        column("Miller indices"),
    );
    let positions: Vec<PrintedPosition> = table
        .rows
        .iter()
        .map(|r| PrintedPosition {
            short: r[short].clone(),
            axes: r[axes].clone(),
            multiplicity: r[multiplicity].clone(),
            letter: r[letter].clone(),
            site: r[site].clone(),
            coordinates: r[coordinates].clone(),
            face: r[face].clone(),
        })
        .collect();
    assert!(!positions.is_empty(), "no positions");
    positions
}

/// The positions grouped by their entry, short symbol and axes, in printed order.
pub fn entries() -> Vec<((String, String), Vec<PrintedPosition>)> {
    let mut entries: Vec<((String, String), Vec<PrintedPosition>)> = Vec::new();
    for p in positions() {
        let id = (p.short.clone(), p.axes.clone());
        match entries.last_mut() {
            Some((last, list)) if *last == id => list.push(p),
            _ => entries.push((id, vec![p])),
        }
    }
    entries
}

/// The position of the entry `short` with the axes `axes` and the letter `letter`, the only one.
pub fn position(short: &str, axes: &str, letter: &str) -> PrintedPosition {
    let mut found = positions()
        .into_iter()
        .filter(|p| p.short == short && p.axes == axes && p.letter == letter);
    let p = found
        .next()
        .unwrap_or_else(|| panic!("no position {short} {axes} {letter}"));
    assert!(
        found.next().is_none(),
        "two positions {short} {axes} {letter}"
    );
    p
}

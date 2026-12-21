//! The transcription of the 17 plane groups of ITA 2016 Chapter 2.2 (pp. 176–192), read
//! independently of the crate: one page per group under a heading `n — symbol, p. N`.

use super::markdown::{Document, Section, Table};

/// The transcription of the plane groups.
pub const PLANE_GROUPS: &str = "references/itc/vol-a-2016-plane-groups.md";

/// The page of a plane group: its number, its symbol and its section.
pub struct Page<'a> {
    pub number: u8,
    pub symbol: &'a str,
    pub section: Section<'a>,
}

impl Page<'_> {
    /// The table of the Wyckoff positions, the one with the column "Multiplicity", general
    /// position first.
    pub fn positions(&self) -> Table {
        let mut tables = self.section.tables().unwrap();
        tables.retain(|t| t.column("Multiplicity").is_some());
        assert_eq!(tables.len(), 1, "{}: one table of positions", self.symbol);
        tables.remove(0)
    }
}

/// The pages of the plane groups, in the order of their numbers from 1.
pub fn pages(document: &Document) -> Vec<Page<'_>> {
    let pages: Vec<Page<'_>> = document
        .sections()
        .into_iter()
        .filter(|s| s.level == 2)
        .map(|section| {
            let (number, rest) = section.heading.split_once(" — ").expect("n — symbol");
            let symbol = rest.split_once(',').expect("symbol, page").0;
            Page {
                number: number.parse().unwrap(),
                symbol,
                section,
            }
        })
        .collect();
    for (k, page) in pages.iter().enumerate() {
        assert_eq!(usize::from(page.number), k + 1, "{}", page.symbol);
    }
    assert!(!pages.is_empty(), "no plane groups");
    pages
}

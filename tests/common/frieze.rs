//! The transcription of the frieze-group tables of ITC Vol. E, read independently of the crate.

use super::markdown::{Document, Section};
use symcrys::frieze_groups::FriezeGroup;

/// The transcription of ITC Vol. E (2nd ed., 2010) Part 2, pp. 32–38, and the tables of Chapter
/// 1.2 it carries.
pub const FRIEZE_GROUPS: &str = "references/itc/vol-e-2010-frieze-groups.md";

/// The page of a frieze group as printed: its number, its symbol and its section.
pub struct Page<'a> {
    pub number: u8,
    pub symbol: &'a str,
    pub section: Section<'a>,
}

/// The pages of the frieze groups as printed, each under a heading `n — symbol, p. N`, in the
/// order of their numbers from 1.
pub fn printed_pages(document: &Document) -> Vec<Page<'_>> {
    let pages: Vec<Page<'_>> = document
        .sections()
        .into_iter()
        .filter(|s| s.level == 2 && !s.heading.starts_with("Table"))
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
    assert!(!pages.is_empty(), "no frieze groups");
    pages
}

/// The pages of the frieze groups, each with the group its symbol names.
pub fn pages(document: &Document) -> Vec<(FriezeGroup, Section<'_>)> {
    printed_pages(document)
        .into_iter()
        .map(|p| (p.symbol.parse().unwrap(), p.section))
        .collect()
}

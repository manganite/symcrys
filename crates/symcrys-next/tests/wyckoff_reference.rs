//! The Wyckoff positions are ITA's: for every setting ITA 2016 Table 3.2.3.2 (pp. 745–769) prints,
//! the positions for directions in printed order with their letters, multiplicities, oriented
//! site-symmetry symbols, all coordinate triplets in printed order and the first face; the point
//! at the origin (letter o), which is not a direction, left out.

mod common;

use common::markdown::Document;
use symcrys_next::catalogue::{CrystalClass, LatticeAxes, Setting};
use symcrys_next::lattice::UniqueAxis;

/// An entry of the table: the short symbol and the axes.
type Entry = (String, String);

fn setting(short: &str, axes: &str) -> Setting<CrystalClass> {
    match axes {
        "rhombohedral axes" => short
            .parse::<CrystalClass>()
            .unwrap()
            .setting_with_axes(LatticeAxes::Rhombohedral)
            .unwrap(),
        "unique axis c" => short
            .parse::<CrystalClass>()
            .unwrap()
            .setting_with_unique_axis(UniqueAxis::C)
            .unwrap(),
        _ => short.parse().unwrap(),
    }
}

#[test]
fn every_printed_setting_has_the_printed_wyckoff_positions() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md",
    ));
    let rows = doc.tables().unwrap().remove(0).rows;
    let mut entries: Vec<(Entry, Vec<Vec<String>>)> = Vec::new();
    for row in rows.into_iter().filter(|r| r[4] != "o") {
        let id = (row[0].clone(), row[1].clone());
        match entries.last_mut() {
            Some((last, list)) if *last == id => list.push(row),
            _ => entries.push((id, vec![row])),
        }
    }
    assert_eq!(entries.len(), 45);
    for ((short, axes), printed) in entries {
        let s = setting(&short, &axes);
        let positions = s.wyckoff_positions();
        assert_eq!(positions.len(), printed.len(), "{short} {axes}");
        for (p, row) in positions.iter().zip(&printed) {
            let what = format!("{short} {axes} {}", row[4]);
            assert_eq!(p.multiplicity().to_string(), row[3], "{what}");
            assert_eq!(p.letter().to_string(), row[4], "{what}");
            assert_eq!(p.site_symmetry(), row[5], "{what}");
            let coordinates: Vec<String> =
                p.coordinates().iter().map(ToString::to_string).collect();
            assert_eq!(coordinates.join(" "), row[6], "{what}");
            assert_eq!(p.miller_indices().to_string(), row[7], "{what}");
        }
    }
}

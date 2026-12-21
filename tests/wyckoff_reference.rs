//! The Wyckoff positions are ITA's: for every setting ITA 2016 Table 3.2.3.2 (pp. 745–769) prints,
//! the positions of points in printed order with their letters, multiplicities, oriented
//! site-symmetry symbols and all coordinate triplets in printed order, the origin (letter o)
//! included; the first face of each, but the origin, is that of its basic crystal form.

mod common;

use common::markdown::Document;
use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::{Setting, SettingQuery};

/// An entry of the table: the short symbol and the axes.
type Entry = (String, String);

fn setting(short: &str, axes: &str) -> Setting<CrystalClass> {
    match axes {
        "rhombohedral axes" => short
            .parse::<CrystalClass>()
            .unwrap()
            .setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral))
            .unwrap(),
        "unique axis c" => short
            .parse::<CrystalClass>()
            .unwrap()
            .setting_with(SettingQuery::new().unique_axis(UniqueAxis::C))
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
    for row in rows {
        let id = (row[0].clone(), row[1].clone());
        match entries.last_mut() {
            Some((last, list)) if *last == id => list.push(row),
            _ => entries.push((id, vec![row])),
        }
    }
    // The entries of the transcription, a count of the file, not a printed number.
    assert_eq!(entries.len(), 45);
    for ((short, axes), printed) in entries {
        let s = setting(&short, &axes);
        let positions = s.wyckoff_positions();
        assert_eq!(positions.len(), printed.len(), "{short} {axes}");
        for (p, row) in positions.iter().zip(&printed) {
            let what = format!("{short} {axes} {}", row[4]);
            assert_eq!(p.multiplicity().to_string(), row[3], "{what}");
            assert_eq!(p.letter().to_string(), row[4], "{what}");
            // Print writes the site symmetry of the origin of 6/mmm `6mmm` (p. 764), without the
            // slash of the group's symbol.
            let printed = if row[5] == "6mmm" { "6/mmm" } else { &row[5] };
            assert_eq!(p.site_symmetry_symbol(), printed, "{what}");
            let coordinates: Vec<String> =
                p.coordinates().iter().map(ToString::to_string).collect();
            assert_eq!(coordinates.join(" "), row[6], "{what}");
            let face = s
                .crystal_forms()
                .iter()
                .find(|f| f.letter() == p.letter() && f.is_basic())
                .map(|f| f.miller_indices().to_string());
            assert_eq!(face.unwrap_or_default(), row[7], "{what}");
        }
    }
}

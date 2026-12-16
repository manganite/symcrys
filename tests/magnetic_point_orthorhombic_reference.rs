//! The orthorhombic magnetic point groups have the operations of Paufler (1986), Table A 6 (p. 316,
//! rows 12 to 20), which fix the orientation of each symbol: the setting that each printed symbol
//! names has exactly the printed operations, each with or without time reversal as printed, and
//! the nine symbols name nine different settings.

mod common;

use std::collections::BTreeSet;

use common::markdown::Document;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{OperationKind, Setting};

/// An operation as Paufler writes it: `1`, `-1`, `2_x`, `m_y`, with a prime where it is combined
/// with time reversal: its kind, its axis (the normal of a reflection) and the time reversal.
type Element = (String, Option<[i64; 3]>, bool);

fn kind(k: OperationKind) -> String {
    format!("{k:?}")
}

fn element(text: &str) -> Element {
    let reversed = text.contains('\'');
    let plain = text.replace('\'', "");
    let axis = |a: &str| match a {
        "x" => [1, 0, 0],
        "y" => [0, 1, 0],
        "z" => [0, 0, 1],
        _ => panic!("no axis {a} in {text}"),
    };
    match plain.split_once('_') {
        None if plain == "1" => (kind(OperationKind::Identity), None, reversed),
        None if plain == "-1" => (kind(OperationKind::Inversion), None, reversed),
        Some(("2", a)) => (kind(OperationKind::Rotation), Some(axis(a)), reversed),
        Some(("m", a)) => (kind(OperationKind::Reflection), Some(axis(a)), reversed),
        _ => panic!("no operation {text}"),
    }
}

#[test]
fn the_orthorhombic_magnetic_point_groups_have_the_printed_operations() {
    let doc = Document::parse(&common::read("references/paufler/table-a6-orthorhombic.md"));
    let rows = doc.tables().unwrap().remove(0).rows;
    assert_eq!(rows.len(), 9, "rows 12 to 20");
    let mut settings = BTreeSet::new();
    for row in &rows {
        let symbol = row[1].as_str();
        let s: Setting<MagneticPointGroup> =
            symbol.parse().unwrap_or_else(|e| panic!("{symbol}: {e}"));
        let printed: BTreeSet<Element> = row[2].split(", ").map(element).collect();
        let ours: BTreeSet<Element> = s
            .describe_operations()
            .iter()
            .map(|o| (kind(o.kind), o.axis.map(|a| a.0), o.has_time_reversal))
            .collect();
        assert_eq!(ours, printed, "{symbol}: the operations of row {}", row[0]);
        assert_eq!(
            s.operations().len(),
            printed.len(),
            "{symbol}: no operation twice"
        );
        settings.insert(s.to_string());
    }
    assert_eq!(settings.len(), 9, "nine symbols, nine settings");
}

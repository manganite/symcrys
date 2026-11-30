//! The magnetic point groups allow the terms of the thermodynamic potential that ITC Vol. D Table
//! 1.5.8.3 (p. 142) prints for them, read as the named tensor properties as § 1.5.8.2 (p. 142)
//! describes them: E pyroelectric and H ferromagnetic ("spontaneous electric polarization (E) or
//! spontaneous magnetization (H)"), EH magnetoelectric ("the linear magnetoelectric effect"), EHH
//! piezoelectric and HEE piezomagnetic ("Symmetry imposes on `β_ijk` the same restrictions as on the
//! piezoelectric tensor and on `γ_ijk` the same restrictions as on the piezomagnetic tensor").

use std::collections::BTreeSet;

use symcrys::magnetic::{TensorPropertyName, allows_property, find_point_group};

const TERMS: [(&str, TensorPropertyName); 5] = [
    ("E", TensorPropertyName::Pyroelectric),
    ("H", TensorPropertyName::Ferromagnetic),
    ("EH", TensorPropertyName::Magnetoelectric),
    ("EHH", TensorPropertyName::Piezoelectric),
    ("HEE", TensorPropertyName::Piezomagnetic),
];

/// The cells of the table rows of a transcription, header first.
fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| l.starts_with('|') && !l.starts_with("|---"))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect()
}

#[test]
fn every_group_allows_exactly_the_printed_magnetoelectric_terms() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/references/itc/vol-d-table-1.5.8.3.md"
    );
    let rows = rows(&std::fs::read_to_string(path).expect("the transcription is readable"));
    assert_eq!(rows[0], ["Type", "Inversions", "Terms", "Groups", "Number"]);
    let mut seen = BTreeSet::new();
    for row in &rows[1..] {
        let printed: BTreeSet<&str> = row[2].split(' ').filter(|t| !t.is_empty()).collect();
        for symbol in row[3].split(", ") {
            let key = find_point_group(symbol)
                .expect("a symbol of the table is read")
                .unwrap_or_else(|| panic!("{symbol} names no group"))
                .key;
            seen.insert(key.to_string());
            for (term, property) in TERMS {
                assert_eq!(
                    allows_property(key, property),
                    printed.contains(term),
                    "{symbol} (type {}) {term}",
                    row[0]
                );
            }
        }
    }
    assert_eq!(seen.len(), 122);
}

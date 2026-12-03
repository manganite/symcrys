//! The tensor forms and properties are those of print: the numbers of independent fourth-rank
//! components of every class (ITC Vol. D § 1.1.4.10.6, pp. 27–29); the pyroelectric,
//! piezoelectric and optically active classes with their numbers of components, and the
//! enantiomorphic ones (ITA 2016 Table 3.2.2.1, p. 738); the magnetic point groups that allow
//! ferromagnetism (ITC Vol. D Table 1.5.2.4, p. 113), piezomagnetism (Table 1.5.7.1, p. 134) and
//! the linear magnetoelectric effect (Table 1.5.8.1, p. 139), and the 31 ferrotoroidic ones
//! (footnote 3 of Table 1.5.8.1).

mod common;

use common::markdown::Document;
use std::collections::BTreeSet;
use symcrys_next::{CrystalClass, Setting};

use symcrys_next::CatalogueKey;
use symcrys_next::magnetic::MagneticPointGroup;
use symcrys_next::magnetic::MagneticTensorProperty;
use symcrys_next::{IntrinsicSymmetry, TensorKind, TensorProperty, TensorRank, TensorSpec};

/// A group as the table prints it, read as a class.
fn printed(group: &str) -> CrystalClass {
    let symbol = match group {
        "4/mm" => "4/mmm",
        "6/mm" => "6/mmm",
        "2mm" => "mm2",
        // Erratum of the table (see the transcription): "3m" in the cubic row is m-3.
        "3m" => "m-3",
        other => other,
    };
    symbol.parse().unwrap()
}

fn count(s: Setting<CrystalClass>, intrinsic: IntrinsicSymmetry) -> usize {
    let spec = TensorSpec::new(TensorRank::Four, TensorKind::Polar, intrinsic).unwrap();
    s.tensor_form(spec).parameters().len()
}

#[test]
fn every_class_has_the_printed_numbers_of_fourth_rank_components() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-d-table-1.1.4.10.6-rank-4-counts.md",
    ));
    let rows = doc.tables().unwrap().remove(0).rows;
    let mut classes = 0;
    for row in rows
        .iter()
        .filter(|r| r[1] != "all tensors (spherical system)")
    {
        let (p, c): (usize, usize) = (row[2].parse().unwrap(), row[3].parse().unwrap());
        let cubic_row = row[0].starts_with("1.1.4.10.6.7");
        for group in row[1].split(", ") {
            let class = if cubic_row && group == "3m" {
                printed("3m")
            } else {
                group.parse().unwrap_or_else(|_| printed(group))
            };
            // Every setting: the numbers do not depend on the orientation.
            for &s in class.settings() {
                assert_eq!(
                    count(s, IntrinsicSymmetry::SymmetricPairs),
                    p,
                    "{group} {s:?}"
                );
                assert_eq!(
                    count(s, IntrinsicSymmetry::SymmetricPairsExchangeable),
                    c,
                    "{group} {s:?}"
                );
            }
            classes += 1;
        }
    }
    assert_eq!(classes, 32);
}

/// A cell of Table 3.2.2.1: `-` for not allowed, `+ (n) …` for allowed with n components.
fn cell(text: &str) -> Option<usize> {
    if text.trim() == "-" {
        return None;
    }
    let open = text.find('(').unwrap();
    let close = text.find(')').unwrap();
    Some(text[open + 1..close].parse().unwrap())
}

#[test]
fn the_noncentrosymmetric_classes_have_the_printed_properties_and_numbers_of_components() {
    let doc = Document::parse(&common::read("references/itc/vol-a-table-3.2.2.1.md"));
    let rows = doc.tables().unwrap().remove(0).rows;
    let mut checked = 0;
    for row in rows
        .iter()
        .filter(|r| !r[2].contains("235") && !r[2].contains("2inf"))
    {
        let s: Setting<CrystalClass> = row[2].parse().unwrap();
        let class = s.key();
        for (property, column) in [
            (TensorProperty::Pyroelectric, 3),
            (TensorProperty::Piezoelectric, 4),
            (TensorProperty::Gyrotropic, 6),
        ] {
            let printed = cell(&row[column]);
            assert_eq!(
                class.allows_property(property),
                printed.is_some(),
                "{} {property}",
                row[2]
            );
            assert_eq!(
                s.tensor_form(property.spec()).parameters().len(),
                printed.unwrap_or(0),
                "{} {property}",
                row[2]
            );
        }
        assert_eq!(class.is_enantiomorphic(), row[5] == "+", "{}", row[2]);
        checked += 1;
    }
    assert_eq!(checked, 21);
    // The printed totals over the 32 classes: 10 pyroelectric, 20 piezoelectric, 15 optically
    // active, 11 enantiomorphic.
    let count = |p: TensorProperty| {
        CrystalClass::ALL
            .iter()
            .filter(|c| c.allows_property(p))
            .count()
    };
    assert_eq!(count(TensorProperty::Pyroelectric), 10);
    assert_eq!(count(TensorProperty::Piezoelectric), 20);
    assert_eq!(count(TensorProperty::Gyrotropic), 15);
    assert_eq!(
        CrystalClass::ALL
            .iter()
            .filter(|c| c.is_enantiomorphic())
            .count(),
        11
    );
}

/// The groups of a table of Vol. D, by their Hermann–Mauguin symbols in the column given, up to
/// the first section after the table.
fn printed_groups(file: &str, column: usize) -> BTreeSet<usize> {
    let doc = Document::parse(&common::read(file));
    doc.tables()
        .unwrap()
        .remove(0)
        .rows
        .iter()
        .map(|r| {
            // A symbol may carry its full form or other settings after it: `2 (= 121)`,
            // `mm2 [2mm, m2m]`.
            let symbol = r[column].split([' ', '(', '[']).next().unwrap();
            symbol.parse::<MagneticPointGroup>().unwrap().ordinal()
        })
        .collect()
}

#[test]
fn the_magnetic_point_groups_have_the_printed_properties() {
    let allowing = |p: MagneticTensorProperty| -> BTreeSet<usize> {
        MagneticPointGroup::ALL
            .iter()
            .filter(|g| g.allows_property(p))
            .map(|g| g.ordinal())
            .collect()
    };
    let ferromagnetic = printed_groups("references/itc/vol-d-table-1.5.2.4.md", 2);
    assert_eq!(ferromagnetic.len(), 31);
    assert_eq!(
        allowing(MagneticTensorProperty::Ferromagnetic),
        ferromagnetic
    );
    let piezomagnetic = printed_groups("references/itc/vol-d-table-1.5.7.1.md", 2);
    assert_eq!(piezomagnetic.len(), 66);
    assert_eq!(
        allowing(MagneticTensorProperty::Piezomagnetic),
        piezomagnetic
    );
    let magnetoelectric = printed_groups("references/itc/vol-d-table-1.5.8.1.md", 2);
    assert_eq!(magnetoelectric.len(), 58);
    assert_eq!(
        allowing(MagneticTensorProperty::Magnetoelectric),
        magnetoelectric
    );
    // Footnote 3: the 31 groups whose magnetoelectric tensor need not be symmetric are those that
    // allow ferrotoroidic order.
    assert_eq!(allowing(MagneticTensorProperty::Ferrotoroidic).len(), 31);
}

//! The tensor forms and properties are those of print: the numbers of independent fourth-rank
//! components of every class (ITC Vol. D § 1.1.4.10.6, pp. 27–29); the pyroelectric,
//! piezoelectric and optically active classes with their numbers of components, and the
//! enantiomorphic ones (ITA 2016 Table 3.2.2.1, p. 738), and the same properties of the acentric
//! classes as R. E. Newnham, _Properties of Materials_ (2005), marks them (Table 30.2, p. 332);
//! the magnetic point groups that allow ferromagnetism (ITC Vol. D Table 1.5.2.4, p. 113),
//! piezomagnetism (Table 1.5.7.1, p. 134) and the linear magnetoelectric effect (Table 1.5.8.1,
//! p. 139), and the 31 ferrotoroidic ones (footnote 3 of Table 1.5.8.1).

mod common;

use common::markdown::Document;
use std::collections::BTreeSet;
use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{
    CatalogueKey, IntrinsicSymmetry, MagneticTensorProperty, Setting, TensorKind, TensorProperty,
    TensorRank, TensorSpec,
};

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
    // The totals over the 32 classes that the caption prints (p. 738), each read as the
    // property of the column it counts.
    let count = |p: TensorProperty| {
        CrystalClass::ALL
            .iter()
            .filter(|c| c.allows_property(p))
            .count()
    };
    let totals = doc
        .section("Numbers printed in the caption")
        .expect("the numbers of the caption")
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(totals.header, ["Classes", "Number"]);
    assert!(!totals.rows.is_empty(), "no totals");
    for row in &totals.rows {
        let counted = match row[0].as_str() {
            "pyroelectric" => count(TensorProperty::Pyroelectric),
            "piezoelectric" => count(TensorProperty::Piezoelectric),
            "optically active" => count(TensorProperty::Gyrotropic),
            "enantiomorphic" => CrystalClass::ALL
                .iter()
                .filter(|c| c.is_enantiomorphic())
                .count(),
            other => panic!("no property of the classes {other}"),
        };
        assert_eq!(counted.to_string(), row[1], "{}", row[0]);
    }
}

/// R. E. Newnham, _Properties of Materials_ (2005), Table 30.2 (p. 332): the classes printed are
/// the 21 without a centre of symmetry, and each has the printed marks: optical activity (O), the
/// gyrotropic property; enantiomorphism (E); piezoelectricity (P); pyroelectricity (P*). The
/// classes and the marks add up to the numbers of the diagram printed beside the table.
#[test]
fn the_acentric_classes_have_the_properties_newnham_marks() {
    let doc = Document::parse(&common::read("references/newnham/tables-12.2-30.1-30.2.md"));
    let mut tables = doc.section("Table 30.2").unwrap().tables().unwrap();
    assert_eq!(
        tables.len(),
        2,
        "Table 30.2: the classes and the diagram beside them"
    );
    let (table, summary) = (tables.remove(0), tables.remove(0));
    assert_eq!(summary.header, ["Property", "Mark", "Number"]);
    assert_eq!(table.header, ["Class", "O", "E", "P", "P*"]);
    let mut classes = BTreeSet::new();
    let mut marks = [0; 4];
    for r in &table.rows {
        let class: CrystalClass = r[0].parse().unwrap();
        let has = [
            class.allows_property(TensorProperty::Gyrotropic),
            class.is_enantiomorphic(),
            class.allows_property(TensorProperty::Piezoelectric),
            class.allows_property(TensorProperty::Pyroelectric),
        ];
        for (k, mark) in ["O", "E", "P", "P*"].into_iter().enumerate() {
            let cell = r[k + 1].as_str();
            assert!(cell == mark || cell.is_empty(), "{}: {cell}", r[0]);
            assert_eq!(has[k], cell == mark, "{}: {mark}", r[0]);
            marks[k] += usize::from(cell == mark);
        }
        assert!(classes.insert(class), "{}", r[0]);
    }
    let acentric: BTreeSet<CrystalClass> = CrystalClass::ALL
        .iter()
        .copied()
        .filter(|c| !c.is_centrosymmetric())
        .collect();
    assert_eq!(classes, acentric);
    // The numbers of the diagram: the classes, under the box without a mark, and each mark.
    for r in &summary.rows {
        let number: usize = r[2].parse().unwrap();
        let counted = if let Some(k) = ["O", "E", "P", "P*"].iter().position(|m| *m == r[1]) {
            marks[k]
        } else {
            assert!(r[1].is_empty(), "{}: no mark {}", r[0], r[1]);
            classes.len()
        };
        assert_eq!(counted, number, "{}", r[0]);
    }
    for mark in ["", "O", "E", "P", "P*"] {
        let rows = summary.rows.iter().filter(|r| r[1] == mark).count();
        assert_eq!(rows, 1, "the diagram: one box of the mark {mark:?}");
    }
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
    let number = |file: &str| common::magnetic::printed_number(file, "Groups of the table");
    assert_eq!(
        ferromagnetic.len(),
        number("references/itc/vol-d-table-1.5.2.4.md")
    );
    assert_eq!(
        allowing(MagneticTensorProperty::Ferromagnetic),
        ferromagnetic
    );
    let piezomagnetic = printed_groups("references/itc/vol-d-table-1.5.7.1.md", 2);
    assert_eq!(
        piezomagnetic.len(),
        number("references/itc/vol-d-table-1.5.7.1.md")
    );
    assert_eq!(
        allowing(MagneticTensorProperty::Piezomagnetic),
        piezomagnetic
    );
    let magnetoelectric = printed_groups("references/itc/vol-d-table-1.5.8.1.md", 2);
    assert_eq!(
        magnetoelectric.len(),
        number("references/itc/vol-d-table-1.5.8.1.md")
    );
    assert_eq!(
        allowing(MagneticTensorProperty::Magnetoelectric),
        magnetoelectric
    );
    // Footnote 3: the groups whose magnetoelectric tensor need not be symmetric, as many as allow
    // ferrotoroidic order.
    assert_eq!(
        allowing(MagneticTensorProperty::Ferrotoroidic).len(),
        common::magnetic::printed_number(
            "references/itc/vol-d-table-1.5.8.1.md",
            "Groups whose tensor need not be symmetric"
        )
    );
}

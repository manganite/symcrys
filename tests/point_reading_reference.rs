//! Reading the symbols of print: every symbol of ITC Vol. D Table 1.2.6.12 (p. 66) is read as the
//! group of Table 1.5.2.3 (pp. 111–112) whose positions carry the same elements up to the
//! orientation, the 122 symbols the 122 groups; every symbol of Table 1.5.8.3 (p. 142) as one
//! group, the 122 groups once each. The table writes several groups otherwise than the keys (`21'/m`,
//! `1'`, `m'-3`, other orientations such as `2mm`, `m'mm`); its erratum `2'2'` is read corrected.
//! The Shubnikov symbols, whose overbar is a rotoreflection, are refused where they would read as
//! another group in Hermann–Mauguin.

mod common;

use std::collections::BTreeSet;

use common::markdown::Document;
use symcrys::Error;
use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;

/// The rows of a transcription's first table.
fn rows(file: &str) -> Vec<Vec<String>> {
    let doc = Document::parse(&common::read(file));
    doc.tables().unwrap().remove(0).rows
}

/// The positions of a short symbol: `4'/mm'm` → `4'/m`, `m'`, `m`.
fn positions(symbol: &str) -> Vec<String> {
    let chars: Vec<char> = symbol.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        if chars[i] == 'm' {
            i += 1;
        } else {
            if chars[i] == '-' {
                i += 1;
            }
            assert!(chars[i].is_ascii_digit(), "{symbol}");
            i += 1;
            if chars.get(i) == Some(&'\'') {
                i += 1;
            }
            if chars.get(i) == Some(&'/') {
                i += 2;
            }
        }
        if chars.get(i) == Some(&'\'') {
            i += 1;
        }
        out.push(chars[start..i].iter().collect());
    }
    out
}

/// Whether two short symbols name the same group up to the orientation: in the orthorhombic system
/// the positions in any order; in the tetragonal, trigonal and hexagonal systems the principal axis
/// first and the other two in any order; otherwise position by position. In the cubic system the
/// print of Table 1.2.6.12 leaves out the prime of the 3 with overbar after a primed first mirror
/// (head note of the transcription), so that prime is not compared: it is primed exactly when the
/// first mirror is, which is compared.
fn same_up_to_orientation(a: &str, b: &str, system: &str) -> bool {
    let cubic = |s: &str| {
        if system == "Cubic" {
            s.replace("-3'", "-3")
        } else {
            s.to_string()
        }
    };
    let (mut pa, mut pb) = (positions(&cubic(a)), positions(&cubic(b)));
    if pa.len() != pb.len() {
        return false;
    }
    match system {
        "Orthorhombic" => {
            pa.sort();
            pb.sort();
        }
        "Tetragonal" | "Trigonal" | "Hexagonal" => {
            pa[1..].sort();
            pb[1..].sort();
        }
        _ => {}
    }
    pa == pb
}

#[test]
fn every_symbol_of_the_table_of_magnetic_point_groups_is_read_as_its_group() {
    // Table 1.5.2.3: the classes (Schoenflies G) and black-and-white groups (G(H)), each with its
    // short symbol, which is its key.
    let groups: Vec<(String, String, String)> = common::magnetic::table_1_5_2_3()
        .rows
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone(), r[3].clone()))
        .collect();
    let of = |symbol: &str, candidates: &[&(String, String, String)]| -> String {
        let found: Vec<&&(String, String, String)> = candidates
            .iter()
            .filter(|(system, _, short)| same_up_to_orientation(symbol, short, system))
            .collect();
        assert_eq!(found.len(), 1, "{symbol}");
        found[0].2.clone()
    };
    let classes: Vec<&(String, String, String)> =
        groups.iter().filter(|g| !g.1.contains('(')).collect();
    assert_eq!(classes.len(), 32);
    let mut seen = BTreeSet::new();
    let mut count = 0;
    for row in rows("references/itc/vol-d-table-1.2.6.12.md") {
        let class_key = of(&row[0], &classes);
        let schoenflies = &classes
            .iter()
            .find(|g| g.2 == class_key)
            .expect("a class of the table")
            .1;
        let black_white: Vec<&(String, String, String)> = groups
            .iter()
            .filter(|g| g.1.starts_with(&format!("{schoenflies}(")))
            .collect();
        let mut printed = vec![(row[0].clone(), class_key.clone())];
        printed.push((row[1].clone(), format!("{class_key}1'")));
        for symbol in row[2].split(',').map(str::trim).filter(|s| !s.is_empty()) {
            // The erratum of the row of 222, read corrected.
            let symbol = if symbol == "2'2'" { "2'2'2" } else { symbol };
            printed.push((symbol.to_string(), of(symbol, &black_white)));
        }
        for (symbol, key) in printed {
            let read: MagneticPointGroup =
                symbol.parse().unwrap_or_else(|e| panic!("{symbol}: {e}"));
            assert_eq!(read.to_string(), key, "{symbol} (row {})", row[0]);
            seen.insert(key);
            count += 1;
        }
        assert_eq!(
            row[0].parse::<CrystalClass>().map(|c| c.to_string()),
            Ok(class_key)
        );
    }
    // All the magnetic point groups (p. 113), once each.
    let all = common::printed_number(
        "references/itc/vol-d-table-1.5.2.4.md",
        "Magnetic point groups",
    );
    assert_eq!((count, seen.len()), (all, all));
    // The erratum as printed names no group.
    assert!("2'2'".parse::<MagneticPointGroup>().is_err());
}

#[test]
fn every_symbol_of_the_magnetoelectric_table_is_read_as_one_group() {
    let mut seen = BTreeSet::new();
    for row in common::magnetic::table_1_5_8_3().rows {
        for symbol in row[3].split(", ") {
            let read: MagneticPointGroup =
                symbol.parse().unwrap_or_else(|e| panic!("{symbol}: {e}"));
            seen.insert(read);
        }
    }
    // All the magnetic point groups (p. 113).
    assert_eq!(
        seen.len(),
        common::printed_number(
            "references/itc/vol-d-table-1.5.2.4.md",
            "Magnetic point groups"
        )
    );
}

#[test]
fn the_shubnikov_symbols_that_read_otherwise_in_hermann_mauguin_are_refused() {
    let refused =
        |text: &str| matches!(text.parse::<MagneticPointGroup>(), Err(Error::Parse { .. }));
    // -3 and -1 in Shubnikov's notation; the first is -6 in Hermann–Mauguin's, the second is no
    // group there (the texts of the errors: `tests/error_texts_audit.rs`).
    for text in ["6\u{305}", "6\u{304}", "6\u{af}", "2\u{305}"] {
        assert!(refused(text), "{text}");
        assert!(text.parse::<CrystalClass>().is_err(), "{text}");
    }
    // The cubic Shubnikov symbols, which name no group in Hermann–Mauguin.
    for class in [
        CrystalClass::_23,
        CrystalClass::MBar3,
        CrystalClass::_432,
        CrystalClass::Bar43M,
        CrystalClass::MBar3M,
    ] {
        assert!(
            refused(class.shubnikov_symbol()),
            "{}",
            class.shubnikov_symbol()
        );
    }
    // A character only Shubnikov writes.
    for text in ["2\u{332}:m\u{332}", "m\u{b7}2:m", "4:2"] {
        assert!(refused(text), "{text}");
    }
    // -4 is the same group in both notations; -6 written with a hyphen is Hermann–Mauguin.
    assert_eq!("4\u{305}".parse::<CrystalClass>(), Ok(CrystalClass::Bar4));
    assert_eq!("-6".parse::<CrystalClass>(), Ok(CrystalClass::Bar6));
    assert_eq!(
        "m3\u{305}m".parse::<CrystalClass>(),
        Ok(CrystalClass::MBar3M)
    );
}

#[test]
fn a_symbol_of_no_group_is_refused() {
    for text in ["", "5", "4''", "P4mm", "xyz", "32'"] {
        assert!(text.parse::<CrystalClass>().is_err(), "{text:?}");
    }
    assert!("P4mm".parse::<MagneticPointGroup>().is_err());
}

#[test]
fn a_schoenflies_symbol_names_a_group_and_no_setting() {
    // The group is read; the setting is refused, and the standard setting is that of the group.
    assert_eq!("D3".parse::<CrystalClass>(), Ok(CrystalClass::_32));
    assert!(matches!(
        "D3".parse::<symcrys::Setting<CrystalClass>>(),
        Err(Error::Parse { .. })
    ));
    assert_eq!(
        "D3".parse::<CrystalClass>()
            .map(|c| c.standard_setting().number()),
        Ok(1)
    );
}

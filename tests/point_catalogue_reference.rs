//! The crystal classes are as ITA prints them: the operations of every setting ITA prints are its
//! general position in printed order (Table 3.2.3.2, pp. 745–769) and its symbols those of the
//! headline there, their generators ITA's selected ones (5th ed., Part 7), the further settings
//! the operations their symbols name, and crystal system, Laue class, polarity and enantiomorphism
//! those of Table 3.2.2.1 (p. 738).

mod common;

use symcrys::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::{CatalogueKey, Matrix};

/// The class of a short symbol, which must be the key of one.
fn class(symbol: &str) -> CrystalClass {
    common::keys::class(symbol).unwrap_or_else(|| panic!("no class {symbol}"))
}

/// The class and setting of an entry of Table 3.2.3.2, by its short symbol and axes.
fn entry_setting(short: &str, axes: &str) -> (CrystalClass, usize) {
    match (short, axes) {
        (s, "unique axis c") => (class(s), 2),
        ("-4m2", "") => (CrystalClass::Bar42M, 2),
        ("-62m", "") => (CrystalClass::Bar6M2, 2),
        ("321" | "3m1" | "-3m1", "hexagonal axes") => (class(&short.replace('1', "")), 1),
        ("312" | "31m" | "-31m", "hexagonal axes") => (class(&short.replacen('1', "", 1)), 2),
        ("3" | "-3", "hexagonal axes") => (class(short), 1),
        ("3" | "-3", "rhombohedral axes") => (class(short), 2),
        (s, "rhombohedral axes") => (class(s), 3),
        (s, "unique axis b" | "") => (class(s), 1),
        _ => panic!("no setting for {short} {axes}"),
    }
}

/// A coordinate triplet such as `-x+y,-x,z` as the matrix whose rows are its components.
fn triplet(s: &str) -> Matrix<i64, 3> {
    let rows: Vec<[i64; 3]> = s
        .split(',')
        .map(|component| {
            let mut row = [0; 3];
            let mut sign = 1;
            for c in component.chars() {
                match c {
                    '-' => sign = -1,
                    '+' => sign = 1,
                    'x' | 'y' | 'z' => {
                        row[usize::from(c as u8 - b'x')] += sign;
                        sign = 1;
                    }
                    _ => panic!("a triplet of x, y, z: {s}"),
                }
            }
            row
        })
        .collect();
    Matrix::new(rows.try_into().expect("three components"))
}

/// The rows of the first table of a transcription.
fn table_rows(text: &str) -> Vec<Vec<String>> {
    common::markdown::Document::parse(text)
        .tables()
        .unwrap()
        .remove(0)
        .rows
}

/// The numbers of ITA's selected generators of the entry with this short symbol and axes.
fn selected_generators(operations: &str, short: &str, axes: &str) -> Vec<usize> {
    let heading = match axes {
        "" | "hexagonal axes" => format!("## {short} — "),
        _ => format!("## {short}, {axes} — "),
    };
    let start = operations
        .find(&heading)
        .unwrap_or_else(|| panic!("no entry {heading}"));
    let line = operations[start..]
        .lines()
        .find(|l| l.starts_with("Generators selected"))
        .expect("a line of generators");
    let list = line.split_once(": ").expect("generators after the colon").1;
    if list == "none" {
        return Vec::new();
    }
    list.split("; ")
        .map(|n| n.trim_matches(|c| c == '(' || c == ')').parse().unwrap())
        .collect()
}

#[test]
fn every_printed_setting_has_the_symbols_of_its_headline() {
    let doc = common::markdown::Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-headlines.md",
    ));
    let table = &doc.tables().unwrap()[0];
    let column = |name: &str| table.column(name).unwrap();
    let (short, full, schoenflies, axes) = (
        column("Short"),
        column("Full"),
        column("Schoenflies"),
        column("Axes"),
    );
    for row in &table.rows {
        let (class, number) = entry_setting(&row[short], &row[axes]);
        let setting = class.setting(number).unwrap();
        assert_eq!(setting.symbol(), row[short], "{} {}", row[short], row[axes]);
        // The table prints the full symbol where it differs from the short one, the monoclinic
        // ones not at all.
        if !row[full].is_empty() {
            assert_eq!(setting.full_symbol(), row[full], "{}", row[short]);
        } else if class.crystal_system() != CrystalSystem::Monoclinic {
            assert_eq!(
                setting.full_symbol().replace(' ', ""),
                row[short],
                "{}",
                row[short]
            );
        }
        assert_eq!(
            class.schoenflies_symbol(),
            row[schoenflies],
            "{}",
            row[short]
        );
    }
    assert_eq!(table.rows.len(), 45);
}

#[test]
fn every_printed_setting_has_the_general_position_in_printed_order() {
    let positions = common::read("references/itc/vol-a-table-3.2.3.2-general-positions.md");
    let operations = common::read("references/itc/vol-a-2006-symmetry-operations.md");
    let mut seen = Vec::new();
    for row in table_rows(&positions) {
        let (short, axes) = (row[0].as_str(), row[1].as_str());
        let (class, number) = entry_setting(short, axes);
        let setting = class.setting(number).unwrap();
        let printed: Vec<Matrix<i64, 3>> = row[4].split_whitespace().map(triplet).collect();
        let listed: Vec<Matrix<i64, 3>> = setting
            .operations()
            .iter()
            .map(|op| *op.linear_part())
            .collect();
        assert_eq!(listed, printed, "{short} {axes}");
        let generators: Vec<Matrix<i64, 3>> = selected_generators(&operations, short, axes)
            .iter()
            .map(|&n| printed[n - 1])
            .collect();
        let given: Vec<Matrix<i64, 3>> = setting
            .generators()
            .iter()
            .map(|op| *op.linear_part())
            .collect();
        assert_eq!(given, generators, "{short} {axes}");
        assert_eq!(class.order(), printed.len(), "{short} {axes}");
        // The hexagonal classes, whose symbols begin with 6 or -6, are printed in hexagonal axes
        // without a headline that says so.
        let expected_axes = match axes {
            "hexagonal axes" => Some(AxialSystem::Hexagonal),
            "rhombohedral axes" => Some(AxialSystem::Rhombohedral),
            _ if short.trim_start_matches('-').starts_with('6') => Some(AxialSystem::Hexagonal),
            _ => None,
        };
        assert_eq!(setting.axes(), expected_axes, "{short} {axes}");
        let expected_unique_axis = match axes {
            "unique axis b" => Some(UniqueAxis::B),
            "unique axis c" => Some(UniqueAxis::C),
            _ => None,
        };
        assert_eq!(
            setting.unique_axis(),
            expected_unique_axis,
            "{short} {axes}"
        );
        seen.push((class, number));
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 45);
}

/// The settings ITA does not print in Table 3.2.3.2: their operations are those their symbols
/// name, each position read along x, y, z (ITA 2016 § 1.6.4, p. 114; ITC Vol. D Tables 1.2.3.1,
/// p. 49, and 1.5.7.1, p. 135, print `211`, `m11`, `2/m11`, `2mm` and `m2m`), in the order of
/// the setting they come from.
#[test]
fn the_further_settings_have_the_operations_their_symbols_name() {
    let cases: [(CrystalClass, usize, Option<UniqueAxis>, &str); 5] = [
        (CrystalClass::_2, 3, Some(UniqueAxis::A), "x,y,z x,-y,-z"),
        (CrystalClass::M, 3, Some(UniqueAxis::A), "x,y,z -x,y,z"),
        (
            CrystalClass::_2OverM,
            3,
            Some(UniqueAxis::A),
            "x,y,z x,-y,-z -x,-y,-z -x,y,z",
        ),
        (CrystalClass::Mm2, 2, None, "x,y,z x,-y,-z x,y,-z x,-y,z"),
        (CrystalClass::Mm2, 3, None, "x,y,z -x,y,-z -x,y,z x,y,-z"),
    ];
    for (class, number, unique_axis, expected) in cases {
        let setting = class.setting(number).unwrap();
        let listed: Vec<Matrix<i64, 3>> = setting
            .operations()
            .iter()
            .map(|op| *op.linear_part())
            .collect();
        let expected: Vec<Matrix<i64, 3>> = expected.split_whitespace().map(triplet).collect();
        assert_eq!(listed, expected, "{class:?} setting {number}");
        assert_eq!(
            setting.unique_axis(),
            unique_axis,
            "{class:?} setting {number}"
        );
        assert_eq!(setting.axes(), None);
        assert!(!setting.is_standard());
    }
    let counts: Vec<usize> = CrystalClass::ALL
        .iter()
        .map(|c| c.settings().len())
        .collect();
    assert_eq!(counts.iter().sum::<usize>(), 50);
}

/// The Laue classes as Table 3.2.2.1 prints them, with their full symbols.
fn laue_class(full: &str) -> CrystalClass {
    match full {
        "2/m2/m2/m" => CrystalClass::Mmm,
        "4/m2/m2/m" => CrystalClass::_4OverMmm,
        "-32/m" => CrystalClass::Bar3M,
        "6/m2/m2/m" => CrystalClass::_6OverMmm,
        "2/m-3" => CrystalClass::MBar3,
        "4/m-32/m" => CrystalClass::MBar3M,
        short => class(short),
    }
}

fn system(name: &str) -> CrystalSystem {
    match name {
        "Triclinic" => CrystalSystem::Triclinic,
        "Monoclinic" => CrystalSystem::Monoclinic,
        "Orthorhombic" => CrystalSystem::Orthorhombic,
        "Tetragonal" => CrystalSystem::Tetragonal,
        "Trigonal" => CrystalSystem::Trigonal,
        "Hexagonal" => CrystalSystem::Hexagonal,
        "Cubic" => CrystalSystem::Cubic,
        _ => panic!("no crystal system {name}"),
    }
}

#[test]
fn properties_are_those_of_the_table_of_laue_classes() {
    let text = common::read("references/itc/vol-a-table-3.2.2.1.md");
    let (mut current_system, mut current_laue) = (String::new(), String::new());
    let mut printed = Vec::new();
    for row in table_rows(&text) {
        if !row[0].is_empty() {
            current_system.clone_from(&row[0]);
        }
        if !row[1].is_empty() {
            current_laue.clone_from(&row[1]);
        }
        if matches!(current_system.as_str(), "Icosahedral" | "Spherical") {
            continue;
        }
        let group = class(if row[2] == "-62m" { "-6m2" } else { &row[2] });
        let laue = laue_class(&current_laue);
        let s = system(&current_system);
        assert!(!group.is_centrosymmetric(), "{group:?}");
        assert_eq!(group.laue_class(), laue, "{group:?}");
        assert_eq!(group.crystal_system(), s, "{group:?}");
        assert_eq!(group.is_polar(), row[3].starts_with('+'), "{group:?}");
        assert_eq!(group.is_enantiomorphic(), row[5] == "+", "{group:?}");
        // A Laue class is centrosymmetric, its own Laue class, of the system of its classes.
        assert!(laue.is_centrosymmetric(), "{laue:?}");
        assert_eq!(laue.laue_class(), laue, "{laue:?}");
        assert_eq!(laue.crystal_system(), s, "{laue:?}");
        printed.push(group);
    }
    // The table lists the noncentrosymmetric classes; the others are the Laue classes, as many as
    // the title prints (p. 738).
    let number =
        |count: &str| common::printed_number("references/itc/vol-a-table-3.2.2.1.md", count);
    assert_eq!(printed.len(), number("Noncentrosymmetric classes"));
    let others: Vec<CrystalClass> = CrystalClass::ALL
        .iter()
        .copied()
        .filter(|c| !printed.contains(c))
        .collect();
    assert_eq!(others.len(), number("Laue classes"));
    for c in others {
        assert!(c.is_centrosymmetric(), "{c:?}");
        assert_eq!(c.laue_class(), c, "{c:?}");
        assert!(!c.is_polar() && !c.is_enantiomorphic(), "{c:?}");
    }
    // The caption of the table: the pyroelectric (polar) and the enantiomorphic classes.
    let count = |f: fn(CrystalClass) -> bool| CrystalClass::ALL.iter().filter(|&&c| f(c)).count();
    assert_eq!(
        count(CrystalClass::is_polar),
        number("Pyroelectric classes")
    );
    assert_eq!(
        count(CrystalClass::is_enantiomorphic),
        number("Enantiomorphic classes")
    );
}

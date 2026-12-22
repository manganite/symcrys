//! The kinds of operations, the senses of rotation and the kinds of symmetry elements are written
//! and read by the names ITA prints: the kinds of operations as the types of isometries of ITA
//! 2016 § 1.2.1 (pp. 12–13), each term of an item read as its kind, the identity written as Table
//! 2.1.2.1 (p. 145) prints it among the defining operations; the senses as the same section names
//! them; the kinds of symmetry elements by a word of one of their printed names, the same in every
//! dimension, Table 1.2.3.1 (p. 20) naming the elements of space and Table 2.1.2.1 those of one,
//! two and three dimensions, each of these names read as its kind.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::symmetry_names::{defining_operation, elements, elements_of_space, isometries, senses};
use symcrys::{AffineOperationKind, OperationKind, Sense, SymmetryElementKind};

#[test]
fn every_kind_of_operation_is_written_and_read_as_its_type_of_isometry() {
    let identity = defining_operation("1").to_lowercase();
    let mut written = BTreeSet::new();
    for terms in isometries() {
        // Every term of the item is read as one kind.
        let kinds: Vec<AffineOperationKind> = terms
            .iter()
            .map(|term| {
                term.parse()
                    .unwrap_or_else(|e| panic!("{term} is read: {e}"))
            })
            .collect();
        let kind = kinds[0];
        assert!(
            kinds.iter().all(|&k| k == kind),
            "the terms {terms:?} name one kind"
        );
        // Its text is the first term, the identity operation of item (1) as the defining
        // operation "Identity" of the symbol 1.
        let text = kind.to_string();
        if terms[0].starts_with(&identity) {
            assert_eq!(text, identity, "{terms:?}");
        } else {
            assert_eq!(text, terms[0], "{terms:?}");
        }
        assert!(written.insert(text.clone()), "{terms:?} once");
        // A kind of point operation has the text and reads the terms of its kind with
        // translations.
        if let Ok(point) = text.parse::<OperationKind>() {
            assert_eq!(point.to_string(), text);
            for term in &terms {
                assert_eq!(term.parse(), Ok(point), "{term}");
            }
        }
    }
    let all: BTreeSet<String> = AffineOperationKind::ALL
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(written, all);
    for kind in OperationKind::ALL {
        assert!(written.contains(&kind.to_string()), "{kind:?}");
    }
}

#[test]
fn every_sense_of_rotation_is_written_and_read_as_printed() {
    // `Sense::Plus` is the counter-clockwise rotation.
    let printed = senses();
    assert_eq!(printed.len(), Sense::ALL.len());
    for (name, rotation) in &printed {
        let sense: Sense = name.parse().unwrap();
        assert_eq!(sense.to_string(), *name);
        let expected = match rotation.as_str() {
            "counter-clockwise" => Sense::Plus,
            "clockwise" => Sense::Minus,
            _ => panic!("no sense of a rotation {rotation}"),
        };
        assert_eq!(sense, expected, "{name}");
    }
}

/// The kind of the elements of a symbol of Table 2.1.2.1: of `m` the mirror, of the glide planes
/// and lines the glide, of the rotations the rotation, of `-1` the centre, of the rotoinversions
/// the rotoinversion and of the screw rotations the screw.
fn kind_of(symbol: &str) -> SymmetryElementKind {
    match symbol {
        "m" => SymmetryElementKind::Mirror,
        "a, b or c" | "e" | "n" | "d" | "g" => SymmetryElementKind::Glide,
        "2, 3, 4, 6" => SymmetryElementKind::Rotation,
        "-1" => SymmetryElementKind::Centre,
        s if s.starts_with("-2") => SymmetryElementKind::Rotoinversion,
        s if s.starts_with("2_1") => SymmetryElementKind::Screw,
        _ => panic!("no kind of symmetry element of the symbol {symbol}"),
    }
}

/// Whether the words of `part` occur in `name` one after the other, in any case.
fn has_words(name: &str, part: &str) -> bool {
    let name: Vec<String> = name.split_whitespace().map(str::to_lowercase).collect();
    let part: Vec<&str> = part.split_whitespace().collect();
    name.windows(part.len())
        .any(|w| w.iter().zip(&part).all(|(a, b)| a == b))
}

#[test]
fn every_printed_name_of_a_symmetry_element_is_read_as_its_kind() {
    let mut names: BTreeMap<(SymmetryElementKind, usize), Vec<String>> = BTreeMap::new();
    for row in elements() {
        let kind = kind_of(&row.symbol);
        for name in &row.names {
            assert_eq!(name.parse(), Ok(kind), "{name}");
            names
                .entry((kind, row.dimension))
                .or_default()
                .push(name.clone());
        }
    }
    // The elements of space as Table 1.2.3.1 names them, one of each kind.
    let space: Vec<SymmetryElementKind> = elements_of_space()
        .iter()
        .map(|name| {
            let kind: SymmetryElementKind = name.parse().unwrap();
            names.entry((kind, 3)).or_default().push(name.clone());
            kind
        })
        .collect();
    assert_eq!(space, SymmetryElementKind::ALL);
    // The text of a kind is words of one of its names in every dimension in which it occurs.
    for ((kind, dimension), printed) in &names {
        let text = kind.to_string();
        assert!(
            printed.iter().any(|name| has_words(name, &text)),
            "{kind:?} in {dimension} dimensions: {text} in none of {printed:?}"
        );
    }
    // The mirror in one, two and three dimensions, the glide and the rotation in two and three.
    let dimensions = |kind| {
        names
            .keys()
            .filter(|(k, _)| *k == kind)
            .map(|(_, d)| *d)
            .collect::<Vec<usize>>()
    };
    assert_eq!(dimensions(SymmetryElementKind::Mirror), [1, 2, 3]);
    assert_eq!(dimensions(SymmetryElementKind::Glide), [2, 3]);
    assert_eq!(dimensions(SymmetryElementKind::Rotation), [2, 3]);
}

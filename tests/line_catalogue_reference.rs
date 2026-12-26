//! The groups of one dimension are as print gives them: the point groups `1` and `m` ≡ `-1` and the
//! line groups `p1` and `pm` ≡ `p-1` of ITA 2016 § 2.1.3.16 (p. 172), with the operations, point
//! groups and positions of D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3 - 1D: each
//! operation as printed and described as its symbol prints it, each special position with its site
//! symmetry and multiplicity, the general position as the orbit of a point.

mod common;

use common::markdown::{Document, Section};
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::{
    AffineGroup, AffineOp, AffineOperationKind, CatalogueKey, Matrix, NonMagnetic, Rational, Vector,
};

const LINE_GROUPS: &str = "references/litvin/magnetic-space-groups-2007-line-groups.md";

fn document() -> Document {
    Document::parse(&common::read(LINE_GROUPS))
}

/// A number as printed, `1/2` or `0`.
fn number(s: &str) -> Rational {
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    Rational::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn point(x: Rational) -> Vector<Rational, 1> {
    Vector::new([x])
}

/// A printed operation `(m|0)` as (W, w): `1` the identity, `m` the reflection through the origin.
/// The first component of the translation is the one of the line (`(1|0,0,0)` of `p1` is printed
/// with three).
fn printed_operation(cell: &str) -> AffineOp<1> {
    let inner = cell
        .strip_prefix('(')
        .and_then(|s| s.split_once(')'))
        .map(|(inner, _)| inner)
        .expect("(W|w)");
    let (linear, translation) = inner.split_once('|').expect("W|w");
    let w = match linear {
        "1" => [[1]],
        "m" => [[-1]],
        _ => panic!("no operation of one dimension {linear}"),
    };
    let t = number(translation.split(',').next().expect("a translation"));
    AffineOp::new(Matrix::new(w), Vector::new([t]), NonMagnetic).unwrap()
}

/// The section of a line group, by its symbol.
fn section(document: &Document, group: LineGroup) -> Section<'_> {
    document
        .sections()
        .into_iter()
        .find(|s| s.heading.ends_with(&format!("— {group}")))
        .unwrap_or_else(|| panic!("no section of {group}"))
}

/// The groups a field of the section of ITA names, `` `1`, `m` (≡ `-1`). ``: each symbol with the
/// symbols it prints as the same group, in printed order.
fn named_groups(field: &str) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for part in field.trim_end_matches('.').split(", ") {
        let (symbol, same) = match part.split_once(" (≡ ") {
            Some((symbol, same)) => (symbol, Some(same.trim_end_matches(')'))),
            None => (part, None),
        };
        let unquote = |s: &str| s.trim_matches('`').to_string();
        groups.push((unquote(symbol), same.map(unquote).into_iter().collect()));
    }
    groups
}

#[test]
fn the_groups_of_one_dimension_are_those_ita_names() {
    let document = document();
    let ita = document.section("ITA 2016").expect("the section of ITA");
    let points = named_groups(ita.field("Point groups").expect("the point groups"));
    let lines = named_groups(
        ita.field("Line groups (one-dimensional space groups)")
            .expect("the line groups"),
    );
    let names = |all: Vec<String>| all.join(" ");
    assert_eq!(
        names(
            LinePointGroup::ALL
                .iter()
                .map(ToString::to_string)
                .collect()
        ),
        names(points.iter().map(|(s, _)| s.clone()).collect())
    );
    assert_eq!(
        names(LineGroup::ALL.iter().map(ToString::to_string).collect()),
        names(lines.iter().map(|(s, _)| s.clone()).collect())
    );
    // m ≡ -1 and pm ≡ p-1: the printed spellings name the same groups.
    let mut same = 0;
    for (symbol, others) in &points {
        let group: LinePointGroup = symbol.parse().unwrap();
        for other in others {
            assert_eq!(other.parse::<LinePointGroup>(), Ok(group), "{other}");
            same += 1;
        }
    }
    for (symbol, others) in &lines {
        let group: LineGroup = symbol.parse().unwrap();
        for other in others {
            assert_eq!(other.parse::<LineGroup>(), Ok(group), "{other}");
            same += 1;
        }
    }
    assert!(same > 0);
    // The overbar of print, as the crate reads symbols.
    assert_eq!("1̄".parse::<LinePointGroup>(), Ok(LinePointGroup::M));
    for g in LinePointGroup::ALL {
        assert_eq!(g.to_string().parse::<LinePointGroup>(), Ok(*g));
    }
    for bad in ["2", "pm", "-2", "mm"] {
        assert!(bad.parse::<LinePointGroup>().is_err(), "{bad}");
    }
    for bad in ["P1", "m", "p2", "p-2", "pg"] {
        assert!(bad.parse::<LineGroup>().is_err(), "{bad}");
    }
}

#[test]
fn every_line_group_has_the_printed_operations_point_group_and_number() {
    let document = document();
    for &group in LineGroup::ALL {
        let section = section(&document, group);
        // The number of Litvin's tables, `1.1.1`: its first part the number of the family group.
        let number = section
            .heading
            .split_once(" — ")
            .expect("number — symbol")
            .0;
        let family = number.split('.').next().unwrap();
        assert_eq!(group.number().to_string(), family, "{group}: {number}");
        let setting = group.standard_setting();
        assert_eq!(setting.symbol(), group.to_string());
        let point_group: LinePointGroup = section
            .field("Point group")
            .expect("a point group")
            .parse()
            .unwrap();
        assert_eq!(setting.point_group().key(), point_group, "{group}");
        let table = &section.tables().unwrap()[0];
        let printed: Vec<AffineOp<1>> = table
            .column_cells("Operation")
            .unwrap()
            .into_iter()
            .map(printed_operation)
            .collect();
        assert_eq!(setting.operations(), &printed[..], "{group}");
        // The selected generators besides the identity (1) and the translation t(1): the
        // operations whose numbers the field names.
        let numbers = table.column_cells("No.").unwrap();
        let selected: Vec<AffineOp<1>> = section
            .field("Generators selected")
            .expect("the generators selected")
            .split("; ")
            .filter(|g| *g != "(1)" && *g != "t(1)")
            .map(|g| {
                let number = g.trim_start_matches('(').trim_end_matches(')');
                let row = numbers
                    .iter()
                    .position(|n| *n == number)
                    .expect("a printed number");
                printed[row]
            })
            .collect();
        assert_eq!(
            setting.generators(),
            &selected[..],
            "{group}: the generators selected"
        );
    }
}

#[test]
fn every_position_of_a_line_group_has_the_printed_site_symmetry_and_multiplicity() {
    let document = document();
    for &group in LineGroup::ALL {
        let section = section(&document, group);
        let operations = group.standard_setting().operations();
        let caller = AffineGroup::new(operations).unwrap();
        let table = &section.tables().unwrap()[1];
        let multiplicities = table.column_cells("Multiplicity").unwrap();
        let sites = table.column_cells("Site symmetry").unwrap();
        let coordinates = table.column_cells("Coordinates").unwrap();
        for ((multiplicity, site), coordinates) in
            multiplicities.into_iter().zip(sites).zip(coordinates)
        {
            let multiplicity: usize = multiplicity.parse().unwrap();
            // The order of the site symmetry: `1` the identity alone, `m` with the reflection.
            let order = match site {
                "1" => 1,
                "m" => 2,
                _ => panic!("no site symmetry of one dimension {site}"),
            };
            let x = if coordinates.contains('x') {
                // The general position: a point off the reflection points, 0 and 1/2.
                number("1/5")
            } else {
                number(coordinates)
            };
            let symmetry = caller.site_symmetry(point(x)).unwrap();
            assert_eq!(symmetry.operations.len(), order, "{group} {coordinates}");
            assert_eq!(symmetry.multiplicity, multiplicity, "{group} {coordinates}");
            let orbit = caller.orbit(point(x)).unwrap();
            assert_eq!(orbit.len(), multiplicity, "{group} {coordinates}");
            assert_eq!(
                orbit.len() * order,
                operations.len(),
                "{group}: the orbit–stabiliser theorem"
            );
        }
    }
}

/// What a printed symbol `1` or `m 0` says: the kind of the operation and the location of its
/// symmetry element, the reflection point.
fn printed_description(symbol: &str) -> (AffineOperationKind, Option<String>) {
    match symbol.split_once(' ') {
        None if symbol == "1" => (AffineOperationKind::Identity, None),
        Some(("m", location)) => (AffineOperationKind::Reflection, Some(location.to_string())),
        _ => panic!("no symbol of an operation of one dimension {symbol}"),
    }
}

/// The asymmetric unit has the printed text; that of `p1` is printed in the coordinate z of space.
#[test]
fn every_line_group_has_the_text_of_the_printed_asymmetric_unit() {
    let document = document();
    for &group in LineGroup::ALL {
        let printed = section(&document, group)
            .field("Asymmetric unit")
            .expect("the asymmetric unit");
        let printed = printed
            .strip_suffix(" (printed with z)")
            .map_or_else(|| printed.to_string(), |text| text.replace('z', "x"));
        let unit = group.standard_setting().asymmetric_unit();
        assert_eq!(unit.to_string().replace('≤', "<="), printed, "{group}");
    }
}

#[test]
fn every_operation_of_a_line_group_is_described_as_its_symbol_prints_it() {
    let document = document();
    let mut compared = 0;
    for &group in LineGroup::ALL {
        let section = section(&document, group);
        let table = &section.tables().unwrap()[0];
        let printed: Vec<(AffineOperationKind, Option<String>)> = table
            .column_cells("Symbol")
            .unwrap()
            .into_iter()
            .map(printed_description)
            .collect();
        let symbols: Vec<String> = group
            .standard_setting()
            .describe_operations()
            .iter()
            .map(symcrys::AffineOperationDescription::<1>::symbol)
            .collect();
        assert_eq!(symbols, table.column_cells("Symbol").unwrap(), "{group}");
        let described: Vec<(AffineOperationKind, Option<String>)> = group
            .standard_setting()
            .describe_operations()
            .iter()
            .map(|d| {
                assert_eq!(d.intrinsic_translation, None, "{group}");
                assert_eq!(d.inversion_point, None, "{group}");
                (d.kind, d.location.map(|l| l.to_string()))
            })
            .collect();
        assert_eq!(described, printed, "{group}");
        compared += printed.len();
    }
    assert_eq!(compared, 3);
}

#[test]
fn an_operation_of_one_dimension_is_located_where_its_coset_member_is() {
    // (m|w) reflects through w/2 (ITA 2016 § 2.1.3.16, p. 172: the reflection points of pm are 0
    // and 1/2); (1|w) is the translation w.
    let operation = |w: i64, t: Rational| {
        AffineOp::new(Matrix::new([[w]]), Vector::new([t]), NonMagnetic).unwrap()
    };
    for (t, location) in [("1", "1/2"), ("1/2", "1/4"), ("-3", "-3/2"), ("0", "0")] {
        let d = operation(-1, number(t)).describe().unwrap();
        assert_eq!(d.kind, AffineOperationKind::Reflection, "(m|{t})");
        assert_eq!(
            d.location.map(|l| l.to_string()),
            Some(location.to_string()),
            "(m|{t})"
        );
        assert_eq!(d.translation, None, "(m|{t})");
    }
    let d = operation(1, number("2")).describe().unwrap();
    assert_eq!(d.kind, AffineOperationKind::Translation);
    assert_eq!(d.translation, Some(point(number("2"))));
    assert_eq!(d.location, None);
    let d = operation(1, number("0")).describe().unwrap();
    assert_eq!(d.kind, AffineOperationKind::Identity);
    assert_eq!(d.location, None);
}

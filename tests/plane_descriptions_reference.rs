//! The descriptions of the operations of the plane are as ITA prints them: every entry of the
//! blocks "Symmetry operations" of the 17 plane groups (ITA 2016 Chapter 2.2, pp. 176–192; for a
//! centred group both sets), with its symbol as text, its glide or translation vector and the
//! location of its symmetry element; and the Seitz symbols of the linear parts with the orientation
//! of their lines, Tables 1.4.2.4 and 1.4.2.5 (p. 53), for the plane point groups and for every
//! operation of the plane groups.

mod common;

use common::keys::plane_group;
use common::markdown::Document;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::{PlaneCrystalSystem, PlanePointGroup};
use symcrys::{
    AffineOperationDescription, AffineOperationKind, CatalogueKey, Matrix, Rational, Sense, Vector,
};

use common::plane_groups::PLANE_GROUPS;

fn rational(text: &str) -> Rational {
    text.parse()
        .unwrap_or_else(|_| panic!("a fraction: {text}"))
}

/// A printed vector `(1/2,1/2)` without its parentheses.
fn vector(text: &str) -> Vector<Rational, 2> {
    let parts: Vec<Rational> = text.split(',').map(rational).collect();
    Vector::new([parts[0], parts[1]])
}

/// What ITA prints for one symmetry operation, read from its entry.
#[derive(Debug, PartialEq)]
struct Printed {
    kind: AffineOperationKind,
    n: u8,
    sense: Option<Sense>,
    translation: Option<Vector<Rational, 2>>,
    glide: Option<Vector<Rational, 2>>,
    location: Option<String>,
}

/// One entry such as `(3) 4+ 0,0`, `(2) b 1/4,y`, `(7) g(1/2,1/2) x,x` or `(1) t(1/2,1/2)`.
fn printed(entry: &str) -> Printed {
    let (_, body) = entry.split_once(") ").expect("(k) entry");
    let (symbol, location) = match body.split_once(' ') {
        Some((s, l)) => (s, Some(l.to_string())),
        None => (body, None),
    };
    let half = rational("1/2");
    let zero = Rational::ZERO;
    let with = |kind, n, sense, translation, glide| Printed {
        kind,
        n,
        sense,
        translation,
        glide,
        location: location.clone(),
    };
    if let Some(v) = symbol.strip_prefix("t(") {
        return with(
            AffineOperationKind::Translation,
            1,
            None,
            Some(vector(v.trim_end_matches(')'))),
            None,
        );
    }
    if let Some(v) = symbol.strip_prefix("g(") {
        let g = vector(v.trim_end_matches(')'));
        return with(AffineOperationKind::GlideReflection, 2, None, None, Some(g));
    }
    match symbol {
        "1" => with(AffineOperationKind::Identity, 1, None, None, None),
        "m" => with(AffineOperationKind::Reflection, 2, None, None, None),
        "a" => with(
            AffineOperationKind::GlideReflection,
            2,
            None,
            None,
            Some(Vector::new([half, zero])),
        ),
        "b" => with(
            AffineOperationKind::GlideReflection,
            2,
            None,
            None,
            Some(Vector::new([zero, half])),
        ),
        rotation => {
            let (n, sense) = match rotation.as_bytes() {
                [d] => (*d, None),
                [d, b'+'] => (*d, Some(Sense::Plus)),
                [d, b'-'] => (*d, Some(Sense::Minus)),
                _ => panic!("no symbol of an operation of the plane: {rotation}"),
            };
            with(AffineOperationKind::Rotation, n - b'0', sense, None, None)
        }
    }
}

/// What the crate gives for one operation, in the terms of print.
fn described(d: &AffineOperationDescription<2>) -> Printed {
    Printed {
        kind: d.kind,
        n: d.linear.n,
        sense: d.linear.sense,
        translation: d.translation,
        glide: d.intrinsic_translation,
        location: d.location.map(|l| l.to_string()),
    }
}

/// The entries of a printed line "(1) 1; (2) 2 0,0", in their order.
fn entries(line: &str) -> Vec<Printed> {
    line.split("; ").map(printed).collect()
}

/// The symbols of a printed line, `1` and `2 0,0`, in their order.
fn symbols(line: &str) -> impl Iterator<Item = String> {
    line.split("; ")
        .map(|entry| entry.split_once(") ").expect("(k) entry").1.to_string())
}

#[test]
fn every_operation_of_a_plane_group_is_described_as_its_block_symmetry_operations_prints_it() {
    let text = common::read(PLANE_GROUPS);
    let document = Document::parse(&text);
    let mut compared = 0;
    let mut groups = 0;
    for page in common::plane_groups::pages(&document) {
        let (section, symbol) = (&page.section, page.symbol);
        let g = plane_group(symbol).unwrap_or_else(|| panic!("no plane group {symbol}"));
        let mut expected = Vec::new();
        let mut printed_symbols = Vec::new();
        if let Some(line) = section.field("Symmetry operations") {
            expected.extend(entries(line));
            printed_symbols.extend(symbols(line));
        } else {
            for set in ["(0,0)+", "(1/2,1/2)+"] {
                let line = section
                    .field(&format!("Symmetry operations for {set} set"))
                    .unwrap_or_else(|| panic!("{symbol}: the {set} set"));
                expected.extend(entries(line));
                printed_symbols.extend(symbols(line));
            }
        }
        let written: Vec<String> = g
            .standard_setting()
            .describe_operations()
            .iter()
            .map(AffineOperationDescription::<2>::symbol)
            .collect();
        assert_eq!(written, printed_symbols, "{symbol}");
        let got: Vec<Printed> = g
            .standard_setting()
            .describe_operations()
            .iter()
            .map(described)
            .collect();
        assert_eq!(got, expected, "{symbol}");
        compared += expected.len();
        groups += 1;
    }
    // The pages and the operations of the transcription, counts of the file, not printed numbers.
    assert_eq!((groups, compared), (17, 84));
}

/// The rows of a table of Seitz symbols: the linear part, the orientation and the Seitz symbol in
/// the spelling of the crate (`m_{1-1}` as `m_1-1`, `4^+` as `4+`).
fn seitz_rows(table: &str) -> Vec<(Matrix<i64, 2>, String, String)> {
    common::seitz::rows(table)
        .into_iter()
        .map(|row| {
            (
                common::seitz::linear(&row.coordinates),
                row.orientation.clone(),
                row.plain_symbol(),
            )
        })
        .collect()
}

#[test]
fn the_plane_point_groups_4mm_and_6mm_have_the_seitz_symbols_of_tables_1_4_2_4_and_1_4_2_5() {
    let mut compared = 0;
    for (table, point_group, plane) in [
        ("Table 1.4.2.4", PlanePointGroup::_4Mm, PlaneGroup::P4mm),
        ("Table 1.4.2.5", PlanePointGroup::_6Mm, PlaneGroup::P6mm),
    ] {
        let rows = seitz_rows(table);
        let s = point_group.standard_setting();
        let symmorphic = plane.standard_setting();
        let lines = symmorphic.describe_operations();
        assert_eq!(rows.len(), s.operations().len(), "{table}");
        assert_eq!(rows.len(), symmorphic.operations().len(), "{table}");
        for (i, (w, orientation, seitz)) in rows.iter().enumerate() {
            // The sequence is that of the general position of p4mm and p6mm.
            assert_eq!(s.operations()[i].linear_part(), w, "{table}");
            assert_eq!(&s.describe_operations()[i].to_string(), seitz, "{table}");
            // The orientation of a mirror line is its location in the symmorphic plane group,
            // whose operation i has the same W.
            assert_eq!(symmorphic.operations()[i].linear_part(), w, "{table}");
            if !orientation.is_empty() {
                let location = lines[i].location.expect("a mirror line has a location");
                assert_eq!(&location.to_string(), orientation, "{table}");
            }
            compared += 1;
        }
    }
    // The rows of the two tables, a count of the file, not a printed number.
    assert_eq!(compared, 20);
}

#[test]
fn the_linear_part_of_every_operation_of_a_plane_group_has_its_printed_seitz_symbol() {
    let square = seitz_rows("Table 1.4.2.4");
    let hexagonal = seitz_rows("Table 1.4.2.5");
    let mut compared = 0;
    for &g in PlaneGroup::ALL {
        let rows = if g.crystal_system() == PlaneCrystalSystem::Hexagonal {
            &hexagonal
        } else {
            &square
        };
        let s = g.standard_setting();
        for (op, d) in s.operations().iter().zip(s.describe_operations()) {
            let (_, _, seitz) = rows
                .iter()
                .find(|(w, _, _)| w == op.linear_part())
                .unwrap_or_else(|| panic!("{g:?}: no printed linear part {op:?}"));
            assert_eq!(&d.linear.to_string(), seitz, "{g:?}");
            compared += 1;
        }
    }
    // The operations of the plane groups, a count of the crate's catalogue, not a printed number.
    assert_eq!(compared, 84);
}

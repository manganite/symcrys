//! The descriptions of the operations of the plane are as ITA prints them: every entry of the
//! blocks "Symmetry operations" of the 17 plane groups (ITA 2016 Chapter 2.2, pp. 176–192; for a
//! centred group both sets), with its symbol, its glide or translation vector and the location of
//! its symmetry element; and the Seitz symbols of the linear parts with the orientation of their
//! lines, Tables 1.4.2.4 and 1.4.2.5 (p. 53), for the plane point groups and for every operation of
//! the plane groups.

mod common;

use common::keys::plane_group;
use common::markdown::{Document, Section};
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::plane_point_groups::{PlaneCrystalSystem, PlanePointGroup};
use symcrys_next::{
    AffineOperationDescription, AffineOperationKind, CatalogueKey, Matrix, Rational, Sense, Vector,
};

const PLANE_GROUPS: &str = "references/itc/vol-a-2016-plane-groups.md";
const SEITZ: &str = "references/itc/vol-a-2016-tables-1.4.2-seitz.md";

fn rational(text: &str) -> Rational {
    text.parse()
        .unwrap_or_else(|_| panic!("a fraction: {text}"))
}

/// A printed vector `(1/2,1/2)` without its parentheses.
fn vector(text: &str) -> Vector<Rational, 2> {
    let parts: Vec<Rational> = text.split(',').map(rational).collect();
    Vector::new([parts[0], parts[1]])
}

/// A printed coordinate doublet such as `-x+y,-x`: its linear part, the rows of W.
fn linear_part(doublet: &str) -> [[i64; 2]; 2] {
    let mut w = [[0; 2]; 2];
    for (row, coordinate) in w.iter_mut().zip(doublet.split(',')) {
        let mut sign = 1;
        for c in coordinate.chars() {
            match c {
                '+' => sign = 1,
                '-' => sign = -1,
                'x' => row[0] = sign,
                'y' => row[1] = sign,
                other => panic!("no coordinate doublet of a linear part: {other} in {doublet}"),
            }
        }
    }
    w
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

fn sections(document: &Document) -> Vec<Section<'_>> {
    document
        .sections()
        .into_iter()
        .filter(|s| s.level == 2)
        .collect()
}

#[test]
fn every_operation_of_a_plane_group_is_described_as_its_block_symmetry_operations_prints_it() {
    let text = common::read(PLANE_GROUPS);
    let document = Document::parse(&text);
    let mut compared = 0;
    let mut groups = 0;
    for section in sections(&document) {
        let symbol = section
            .heading
            .split_once(" — ")
            .and_then(|(_, rest)| rest.split_once(','))
            .expect("n — symbol, page")
            .0;
        let g = plane_group(symbol).unwrap_or_else(|| panic!("no plane group {symbol}"));
        let mut expected = Vec::new();
        if let Some(line) = section.field("Symmetry operations") {
            expected.extend(entries(line));
        } else {
            for set in ["(0,0)+", "(1/2,1/2)+"] {
                let line = section
                    .field(&format!("Symmetry operations for {set} set"))
                    .unwrap_or_else(|| panic!("{symbol}: the {set} set"));
                expected.extend(entries(line));
            }
        }
        let got: Vec<Printed> = g
            .default_setting()
            .describe_operations()
            .iter()
            .map(described)
            .collect();
        assert_eq!(got, expected, "{symbol}");
        compared += expected.len();
        groups += 1;
    }
    assert_eq!((groups, compared), (17, 84));
}

/// The rows of a table of Seitz symbols: the linear part, the orientation and the Seitz symbol in
/// the spelling of the crate (`m_{1-1}` as `m_1-1`, `4^+` as `4+`).
fn seitz_rows(document: &Document, table: &str) -> Vec<([[i64; 2]; 2], String, String)> {
    let section = document
        .section(table)
        .unwrap_or_else(|| panic!("no {table}"));
    let t = section.tables().unwrap().remove(0);
    let doublet = t.column("Coordinate doublet").unwrap();
    let orientation = t.column("Orientation").unwrap();
    let seitz = t.column("Seitz symbol").unwrap();
    t.rows
        .iter()
        .map(|row| {
            let symbol = row[seitz].replace('^', "").replace(['{', '}'], "");
            (linear_part(&row[doublet]), row[orientation].clone(), symbol)
        })
        .collect()
}

#[test]
fn the_plane_point_groups_4mm_and_6mm_have_the_seitz_symbols_of_tables_1_4_2_4_and_1_4_2_5() {
    let text = common::read(SEITZ);
    let document = Document::parse(&text);
    let mut compared = 0;
    for (table, point_group, plane) in [
        ("Table 1.4.2.4", PlanePointGroup::_4Mm, PlaneGroup::P4mm),
        ("Table 1.4.2.5", PlanePointGroup::_6Mm, PlaneGroup::P6mm),
    ] {
        let rows = seitz_rows(&document, table);
        let s = point_group.default_setting();
        let symmorphic = plane.default_setting();
        let lines = symmorphic.describe_operations();
        assert_eq!(rows.len(), s.operations().len(), "{table}");
        assert_eq!(rows.len(), symmorphic.operations().len(), "{table}");
        for (i, (w, orientation, seitz)) in rows.iter().enumerate() {
            // The sequence is that of the general position of p4mm and p6mm.
            assert_eq!(s.operations()[i].linear_part(), &Matrix::new(*w), "{table}");
            assert_eq!(&s.describe_operations()[i].to_string(), seitz, "{table}");
            // The orientation of a mirror line is its location in the symmorphic plane group,
            // whose operation i has the same W.
            assert_eq!(
                symmorphic.operations()[i].linear_part(),
                &Matrix::new(*w),
                "{table}"
            );
            if !orientation.is_empty() {
                let location = lines[i].location.expect("a mirror line has a location");
                assert_eq!(&location.to_string(), orientation, "{table}");
            }
            compared += 1;
        }
    }
    assert_eq!(compared, 20);
}

#[test]
fn the_linear_part_of_every_operation_of_a_plane_group_has_its_printed_seitz_symbol() {
    let text = common::read(SEITZ);
    let document = Document::parse(&text);
    let square = seitz_rows(&document, "Table 1.4.2.4");
    let hexagonal = seitz_rows(&document, "Table 1.4.2.5");
    let mut compared = 0;
    for &g in PlaneGroup::ALL {
        let rows = if g.crystal_system() == PlaneCrystalSystem::Hexagonal {
            &hexagonal
        } else {
            &square
        };
        let s = g.default_setting();
        for (op, d) in s.operations().iter().zip(s.describe_operations()) {
            let (_, _, seitz) = rows
                .iter()
                .find(|(w, _, _)| &Matrix::new(*w) == op.linear_part())
                .unwrap_or_else(|| panic!("{g:?}: no printed linear part {op:?}"));
            assert_eq!(&d.linear.to_string(), seitz, "{g:?}");
            compared += 1;
        }
    }
    assert_eq!(compared, 84);
}

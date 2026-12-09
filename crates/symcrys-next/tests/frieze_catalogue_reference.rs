//! The frieze groups are as ITC Vol. E (2nd ed., 2010) prints them: number, symbol, point group,
//! crystal system, Patterson symmetry, symmetry operations with their Seitz symbols, selected
//! generators, general position and asymmetric unit of every frieze group as its page of Part 2
//! (pp. 32–38) prints them; the crystal systems, their point groups and Laue groups of Table
//! 1.2.1.3 (p. 6); the Patterson symmetries of Table 1.2.5.1(c) (p. 8); the symbols in the setting
//! (ab) of Table 1.2.6.4 (p. 14); and the numbers and symbols of Table 1.2.17.1 (p. 22).

mod common;

use std::collections::BTreeSet;

use common::markdown::{Document, Section};
use symcrys_next::frieze_groups::FriezeGroup;
use symcrys_next::plane_point_groups::{PlaneCrystalSystem, PlanePointGroup};
use symcrys_next::{
    AffineOp, AffineOperationKind, CatalogueKey, Inequality, Matrix, NonMagnetic, Rational,
    Setting, Vector,
};

const FRIEZE_GROUPS: &str = "references/itc/vol-e-2010-frieze-groups.md";

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// A number as printed, `1/2` or `-1`.
fn number(s: &str) -> Rational {
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    r(n.parse().unwrap(), d.parse().unwrap())
}

/// A coordinate pair such as `-x+1/2,y` as the affine operation that maps x, y onto it.
fn pair(s: &str) -> AffineOp<2> {
    let mut w = [[0; 2]; 2];
    let mut t = [Rational::ZERO; 2];
    for (i, component) in s.split(',').enumerate() {
        let mut terms: Vec<String> = Vec::new();
        for c in component.chars() {
            if (c == '+' || c == '-') && terms.last().is_some_and(|t| !t.is_empty()) {
                terms.push(String::new());
            }
            if terms.is_empty() {
                terms.push(String::new());
            }
            terms.last_mut().unwrap().push(c);
        }
        for term in terms {
            let (sign, body) = match term.strip_prefix('-') {
                Some(b) => (-1, b),
                None => (1, term.trim_start_matches('+')),
            };
            match body {
                "x" => w[i][0] += sign,
                "y" => w[i][1] += sign,
                f => {
                    let v = number(f);
                    t[i] = t[i].checked_add(if sign < 0 { -v } else { v }).unwrap();
                }
            }
        }
    }
    AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

/// An operation with its translation along a reduced into [0, 1): modulo the lattice ℤa.
fn reduced(op: &AffineOp<2>) -> AffineOp<2> {
    let t = op.translation_part();
    AffineOp::new(
        *op.linear_part(),
        Vector::new([t[0].fract(), t[1]]),
        NonMagnetic,
    )
    .unwrap()
}

fn system(name: &str) -> PlaneCrystalSystem {
    match name {
        "Oblique" => PlaneCrystalSystem::Oblique,
        "Rectangular" => PlaneCrystalSystem::Rectangular,
        _ => panic!("no crystal system of a frieze group {name}"),
    }
}

/// The printed asymmetric unit, `0 <= x <= 1/2; 0 <= y`, as inequalities a·x + b·y ≤ c in the
/// printed order, a double inequality as one per bound, with integer coefficients.
fn inequalities(line: &str) -> Vec<([i64; 2], i64)> {
    let mut out = Vec::new();
    for part in line.split("; ") {
        let terms: Vec<&str> = part.split(" <= ").collect();
        for pair in terms.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            // low ≤ high, one side a coordinate and the other a number.
            let (coefficient, value, upper) = match (low, high) {
                ("x" | "y", v) => (low, number(v), true),
                (v, "x" | "y") => (high, number(v), false),
                _ => panic!("no bound {part}"),
            };
            let unit = if coefficient == "x" { [1, 0] } else { [0, 1] };
            // c·x ≤ v as d·c·x ≤ d·v with d the denominator of v; −c·x ≤ −v for a lower bound.
            let d = value.denom();
            let sign = if upper { 1 } else { -1 };
            out.push((unit.map(|u| sign * d * u), sign * value.numer()));
        }
    }
    out
}

/// A printed symmetry operation `(2) m 1/4,y`: its kind and the location as printed.
fn operation(entry: &str) -> (AffineOperationKind, Option<String>) {
    let (_, rest) = entry.split_once(") ").expect("(n) symbol");
    let (symbol, location) = match rest.split_once(' ') {
        Some((s, l)) => (s, Some(l.to_string())),
        None => (rest, None),
    };
    let kind = match symbol {
        "1" => AffineOperationKind::Identity,
        "2" => AffineOperationKind::Rotation,
        "m" => AffineOperationKind::Reflection,
        "g" => AffineOperationKind::GlideReflection,
        _ => panic!("no operation of a frieze group {symbol}"),
    };
    (kind, location)
}

/// The symbol of the linear part of a printed Seitz symbol, `m_x` of `(m_x|1/2,0)`, with n and the
/// subscript: the reflections are named by their normal (Vol. E § 1.2.9, p. 15), `m_x` for the line
/// x = 0 with the normal [10].
fn seitz_linear(symbol: &str) -> (u8, Option<[i64; 2]>) {
    let linear = symbol.trim_start_matches('(').split('|').next().unwrap();
    match linear {
        "1" => (1, None),
        "2" => (2, None),
        "m_x" => (2, Some([1, 0])),
        "m_y" => (2, Some([0, 1])),
        _ => panic!("no Seitz symbol of a frieze group {linear}"),
    }
}

/// A printed Seitz symbol `(m_x|1/2,0)` as the operation (W, w): the matrix of the symbol of the
/// linear part (the reflections named by their normal, `m_x` for the line x = 0), the translation
/// as printed.
fn seitz(symbol: &str) -> AffineOp<2> {
    let inner = symbol
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .expect("(W|w)");
    let (linear, translation) = inner.split_once('|').expect("W|w");
    let w = match linear {
        "1" => [[1, 0], [0, 1]],
        "2" => [[-1, 0], [0, -1]],
        "m_x" => [[-1, 0], [0, 1]],
        "m_y" => [[1, 0], [0, -1]],
        _ => panic!("no Seitz symbol of a frieze group {linear}"),
    };
    let t: Vec<Rational> = translation.split(',').map(number).collect();
    AffineOp::new(Matrix::new(w), Vector::new([t[0], t[1]]), NonMagnetic).unwrap()
}

struct Printed<'a> {
    number: u8,
    symbol: &'a str,
    section: Section<'a>,
}

fn printed_groups(document: &Document) -> Vec<Printed<'_>> {
    document
        .sections()
        .into_iter()
        .filter(|s| s.level == 2 && !s.heading.starts_with("Table"))
        .map(|section| {
            let (number, rest) = section.heading.split_once(" — ").expect("n — symbol");
            let symbol = rest.split_once(',').expect("symbol, page").0;
            Printed {
                number: number.parse().unwrap(),
                symbol,
                section,
            }
        })
        .collect()
}

#[test]
fn the_point_group_of_every_frieze_group_is_the_setting_its_page_prints() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    for (p, &g) in printed_groups(&document).iter().zip(FriezeGroup::ALL) {
        // The headline names the group; its setting has the linear parts of the group as its
        // operations: x, −y for `p11m` and `p11g`, the setting `11m`.
        let point = g.default_setting().point_group();
        assert_eq!(
            point.key().to_string(),
            p.section.field("Point group").expect("Point group")
        );
        let linear: BTreeSet<_> = g
            .default_setting()
            .operations()
            .iter()
            .map(|op| *op.linear_part().rows())
            .collect();
        let own: BTreeSet<_> = point
            .operations()
            .iter()
            .map(|op| *op.linear_part().rows())
            .collect();
        assert_eq!(own, linear, "{g}");
        // The setting with the reflection x, −y is written as `p11m` without its lattice letter,
        // and reads back as that setting.
        if g == FriezeGroup::P11m {
            let symbol = &p.symbol[1..];
            assert_eq!(point.symbol(), symbol);
            assert_eq!(point.full_symbol(), "1 1 m");
            assert_eq!(symbol.parse::<Setting<PlanePointGroup>>(), Ok(point));
            assert_eq!("1 1 m".parse::<Setting<PlanePointGroup>>(), Ok(point));
            // `p11m` is symmorphic with its origin on m, so the positions of its point group are
            // its own (p. 35).
            let printed = p.section.tables().unwrap().remove(0);
            let positions = point.wyckoff_positions();
            assert_eq!(positions.len(), printed.rows.len());
            for (position, row) in positions.iter().zip(&printed.rows) {
                let coordinates: Vec<String> = position
                    .coordinates()
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                assert_eq!(
                    [
                        position.multiplicity().to_string(),
                        position.letter().to_string(),
                        position.site_symmetry().to_string(),
                        coordinates.join("; "),
                    ],
                    row[..],
                    "{g}"
                );
            }
        }
    }
}

#[test]
fn every_frieze_group_is_as_its_page_of_part_2_prints_it() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    let printed = printed_groups(&document);
    assert_eq!(printed.len(), 7);
    let mut operations_compared = 0;
    for (p, &g) in printed.iter().zip(FriezeGroup::ALL) {
        let field = |name: &str| {
            p.section
                .field(name)
                .unwrap_or_else(|| panic!("{}: no {name}", p.symbol))
        };
        // The headline.
        assert_eq!(g.number(), p.number);
        assert_eq!(g.to_string(), p.symbol);
        assert_eq!(p.symbol.parse::<FriezeGroup>(), Ok(g));
        assert_eq!(g.crystal_system(), system(field("System")));
        // The headline of p1 writes its Patterson symmetry, p211 in Table 1.2.5.1(c), short: p2.
        let patterson = g.patterson_symmetry().to_string();
        let printed = field("Patterson symmetry");
        assert!(
            printed == patterson
                || (g, printed, patterson.as_str()) == (FriezeGroup::P1, "p2", "p211"),
            "{}: {printed}",
            p.symbol
        );
        // The general position, first row of the table of positions, in printed order.
        let table = p.section.tables().unwrap().remove(0);
        let coordinates = &table.rows[0][table.column("Coordinates").unwrap()];
        let general: Vec<AffineOp<2>> = coordinates.split("; ").map(pair).collect();
        let expected: Vec<AffineOp<2>> = general.iter().map(reduced).collect();
        let setting = g.default_setting();
        assert_eq!(setting.operations(), expected.as_slice(), "{}", p.symbol);
        operations_compared += expected.len();
        // The symmetry operations, as their block prints them.
        let entries: Vec<(AffineOperationKind, Option<String>)> = field("Symmetry operations")
            .split("; ")
            .map(operation)
            .collect();
        let described: Vec<(AffineOperationKind, Option<String>)> = setting
            .describe_operations()
            .iter()
            .map(|d| (d.kind, d.location.map(|l| l.to_string())))
            .collect();
        assert_eq!(described, entries, "{}", p.symbol);
        // The Seitz symbols (W|w) printed below the operations: W as its symbol, w as printed.
        let symbols: Vec<&str> = field("Seitz symbols").split("; ").collect();
        let seitz: Vec<AffineOp<2>> = symbols.iter().map(|s| seitz(s)).collect();
        assert_eq!(seitz, expected, "{}", p.symbol);
        // The data of the Seitz symbol of the linear part: n, and the normal of a reflection as
        // its subscript.
        let linear: Vec<(u8, Option<[i64; 2]>)> = setting
            .describe_operations()
            .iter()
            .map(|d| (d.linear.n, d.linear.axis.map(|a| a.0)))
            .collect();
        let printed: Vec<(u8, Option<[i64; 2]>)> =
            symbols.iter().map(|s| seitz_linear(s)).collect();
        assert_eq!(linear, printed, "{}", p.symbol);
        // The selected generators, by number.
        let line = field("Generators selected");
        let generators: Vec<AffineOp<2>> = if line == "none" {
            Vec::new()
        } else {
            line.split("; ")
                .map(|n| {
                    let i: usize = n.trim_matches(|c| c == '(' || c == ')').parse().unwrap();
                    expected[i - 1]
                })
                .collect()
        };
        assert_eq!(setting.generators(), generators.as_slice(), "{}", p.symbol);
        // The asymmetric unit.
        let unit: Vec<([i64; 2], i64)> = setting
            .asymmetric_unit()
            .inequalities()
            .iter()
            .map(|q: &Inequality<2>| (q.coefficients, q.bound))
            .collect();
        assert_eq!(unit, inequalities(field("Asymmetric unit")), "{}", p.symbol);
    }
    assert_eq!(operations_compared, 1 + 2 + 2 + 2 + 2 + 4 + 4);
}

#[test]
fn the_crystal_systems_and_symbols_of_the_frieze_groups_are_as_the_tables_of_chapter_1_2_print_them()
 {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    // Table 1.2.1.3: the point groups and the number of frieze groups of each crystal system.
    let classification = document
        .section("Table 1.2.1.3")
        .expect("Table 1.2.1.3")
        .tables()
        .unwrap()
        .remove(0);
    for row in &classification.rows {
        let s = system(&row[0]);
        // The point groups, those in bold, the Laue groups, marked (L).
        let marked: Vec<(&str, bool)> = row[1]
            .split(", ")
            .map(|g| {
                g.strip_suffix(" (L)")
                    .map_or((g, false), |name| (name, true))
            })
            .collect();
        for &(name, laue) in &marked {
            let point: PlanePointGroup = name.parse().unwrap();
            assert_eq!(point.laue_class() == point, laue, "{name}");
        }
        let points: BTreeSet<String> = marked.iter().map(|&(g, _)| g.to_string()).collect();
        let members: Vec<FriezeGroup> = FriezeGroup::ALL
            .iter()
            .copied()
            .filter(|g| g.crystal_system() == s)
            .collect();
        assert_eq!(
            members.len(),
            row[2].parse::<usize>().unwrap(),
            "{}",
            row[0]
        );
        let own: BTreeSet<String> = members
            .iter()
            .map(|g| g.default_setting().point_group().key().to_string())
            .collect();
        assert_eq!(own, points, "{}", row[0]);
    }
    // Table 1.2.5.1(c): the Patterson symmetry of each Laue class, with its number.
    let patterson = document
        .section("Table 1.2.5.1(c)")
        .expect("Table 1.2.5.1(c)")
        .tables()
        .unwrap()
        .remove(0);
    let mut classes = BTreeSet::new();
    for &g in FriezeGroup::ALL {
        let laue = g
            .default_setting()
            .point_group()
            .key()
            .laue_class()
            .to_string();
        let row = patterson
            .rows
            .iter()
            .find(|row| row[0] == laue)
            .unwrap_or_else(|| panic!("{g}: no Laue class {laue}"));
        assert_eq!(row[1], "p");
        let symmetry = g.patterson_symmetry();
        assert_eq!(
            row[2],
            format!("{symmetry} (F{})", symmetry.number()),
            "{g}"
        );
        classes.insert(laue);
    }
    assert_eq!(classes.len(), patterson.rows.len());
    // Table 1.2.6.4: the symbol in the setting (ab), its subscript naming the setting.
    let settings = document
        .section("Table 1.2.6.4")
        .expect("Table 1.2.6.4")
        .tables()
        .unwrap()
        .remove(0);
    for (row, &g) in settings.rows.iter().zip(FriezeGroup::ALL) {
        assert_eq!(row[0], format!("F{}", g.number()));
        assert_eq!(row[1].parse::<FriezeGroup>(), Ok(g), "{}", row[1]);
        assert_eq!(row[1].replacen("pa", "p", 1), g.to_string());
        // The setting (bā) is not held: its symbols name no group.
        assert!(row[2].parse::<FriezeGroup>().is_err(), "{}", row[2]);
    }
    // Table 1.2.17.1: numbers and symbols.
    let symbols = document
        .section("Table 1.2.17.1")
        .expect("Table 1.2.17.1")
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(symbols.rows.len(), 7);
    for (row, &g) in symbols.rows.iter().zip(FriezeGroup::ALL) {
        assert_eq!(g.crystal_system(), system(&row[0]));
        assert_eq!(row[1].parse::<u8>().unwrap(), g.number());
        assert_eq!(row[2], g.to_string());
        // Vol. E prints one symbol of a frieze group; its full symbol is that one with its
        // positions, of one character each, separated by single spaces.
        let spaced: Vec<String> = row[2].chars().map(String::from).collect();
        assert_eq!(g.default_setting().full_symbol(), spaced.join(" "));
    }
}

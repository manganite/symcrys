//! The plane groups and the plane point groups are as ITA prints them: number, symbols, point
//! group, crystal system, Patterson symmetry, centring, symmetry operations and selected generators
//! of every plane group as its page of Chapter 2.2 (pp. 176–192) prints them; the symbols of
//! International Tables (1952) of Table 2.1.3.2 (p. 152); the crystal systems, their point groups,
//! Laue classes, holohedries and Bravais lattices of Table 2.1.1.1 (p. 143, two dimensions); and
//! the settings of the plane point groups with their general positions of Table 3.2.3.1
//! (pp. 742–744).

mod common;

use std::collections::BTreeSet;

use common::keys::{plane_group, plane_point_group};
use common::markdown::{Document, Section, Table};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::{PlaneBravaisLattice, PlaneCrystalSystem, PlanePointGroup};
use symcrys::{AffineOp, CatalogueKey, Matrix, NonMagnetic, Rational, Setting, Vector};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// A coordinate pair such as `-x+1/2,y+1/2` as the affine operation that maps x, y onto it.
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
                    let (n, d) = f.split_once('/').unwrap_or((f, "1"));
                    let v = r(sign * n.parse::<i64>().unwrap(), d.parse().unwrap());
                    t[i] = t[i].checked_add(v).unwrap();
                }
            }
        }
    }
    AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

/// An operation with its translation reduced into [0, 1).
fn reduced(op: &AffineOp<2>) -> AffineOp<2> {
    AffineOp::new(
        *op.linear_part(),
        op.translation_part().fract(),
        NonMagnetic,
    )
    .unwrap()
}

/// The operation `op` followed by the translation t.
fn shifted(op: &AffineOp<2>, t: [Rational; 2]) -> AffineOp<2> {
    let shift = AffineOp::new(Matrix::identity(), Vector::new(t), NonMagnetic).unwrap();
    reduced(&shift.compose(op).unwrap())
}

fn system(name: &str) -> PlaneCrystalSystem {
    match name {
        "Oblique" => PlaneCrystalSystem::Oblique,
        "Rectangular" => PlaneCrystalSystem::Rectangular,
        "Square" => PlaneCrystalSystem::Square,
        "Hexagonal" => PlaneCrystalSystem::Hexagonal,
        _ => panic!("no crystal system of the plane {name}"),
    }
}

/// A printed plane group: its heading `n — symbol, p. P` and its fields.
struct Printed<'a> {
    number: u8,
    symbol: &'a str,
    section: Section<'a>,
}

fn printed_groups(document: &Document) -> Vec<Printed<'_>> {
    document
        .sections()
        .into_iter()
        .filter(|s| s.level == 2)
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

/// The printed symmetry operations, "(1) 1; (2) 2 0,0": their number.
fn operation_count(line: &str) -> usize {
    let count = line.split("; ").count();
    for (i, entry) in line.split("; ").enumerate() {
        assert!(entry.starts_with(&format!("({}) ", i + 1)), "{line}");
    }
    count
}

#[test]
fn every_plane_group_is_as_its_page_of_chapter_2_2_prints_it() {
    let text = common::read("references/itc/vol-a-2016-plane-groups.md");
    let document = Document::parse(&text);
    let printed = printed_groups(&document);
    assert_eq!(printed.len(), 17);
    let mut operations_compared = 0;
    let mut generators_compared = 0;
    for (p, &g) in printed.iter().zip(PlaneGroup::ALL) {
        let field = |name: &str| {
            p.section
                .field(name)
                .unwrap_or_else(|| panic!("{}: no {name}", p.symbol))
        };
        // The headline.
        assert_eq!(plane_group(p.symbol), Some(g), "{}", p.symbol);
        assert_eq!(g.number(), p.number);
        assert_eq!(g.to_string(), p.symbol);
        let setting = g.default_setting();
        assert_eq!(setting.symbol(), p.symbol);
        assert_eq!(setting.full_symbol().replace(' ', ""), field("Full symbol"));
        assert_eq!(
            g.default_setting().point_group().key().to_string(),
            field("Point group")
        );
        assert_eq!(g.crystal_system(), system(field("System")));
        assert_eq!(
            g.patterson_symmetry().to_string(),
            field("Patterson symmetry")
        );
        // The general position, first row of the table of positions: the operations of the
        // (0,0)+ set in printed order, then for a centred group those of the (1/2,1/2)+ set.
        let table: Table = p.section.tables().unwrap().remove(0);
        let coordinates = &table.rows[0][table.column("Coordinates").unwrap()];
        let general: Vec<AffineOp<2>> = coordinates.split("; ").map(pair).collect();
        let centred = p.section.field("Centring") == Some("(0,0)+ (1/2,1/2)+");
        let h = r(1, 2);
        let mut expected: Vec<AffineOp<2>> = general.iter().map(reduced).collect();
        if centred {
            assert_eq!(
                operation_count(field("Symmetry operations for (0,0)+ set")),
                general.len()
            );
            assert_eq!(
                operation_count(field("Symmetry operations for (1/2,1/2)+ set")),
                general.len()
            );
            expected.extend(general.iter().map(|op| shifted(op, [h, h])));
            assert_eq!(
                g.centring_translations(),
                &[Vector::new([h, h])],
                "{}",
                p.symbol
            );
        } else {
            assert_eq!(operation_count(field("Symmetry operations")), general.len());
            assert!(g.centring_translations().is_empty(), "{}", p.symbol);
        }
        assert_eq!(setting.operations(), expected.as_slice(), "{}", p.symbol);
        operations_compared += expected.len();
        // The selected generators, a centring translation as printed, the others by number.
        let line = field("Generators selected");
        let generators: Vec<AffineOp<2>> = if line == "none" {
            Vec::new()
        } else {
            line.split("; ")
                .map(|n| match n {
                    "t(1/2,1/2)" => shifted(&AffineOp::identity(), [h, h]),
                    n => {
                        let i: usize = n.trim_matches(|c| c == '(' || c == ')').parse().unwrap();
                        general[i - 1]
                    }
                })
                .collect()
        };
        assert_eq!(setting.generators(), generators.as_slice(), "{}", p.symbol);
        generators_compared += generators.len();
        // The point group: the linear parts of the general position, as a set.
        let linear: BTreeSet<[[i64; 2]; 2]> =
            general.iter().map(|op| *op.linear_part().rows()).collect();
        let point: BTreeSet<[[i64; 2]; 2]> = g
            .default_setting()
            .point_group()
            .operations()
            .iter()
            .map(|op| *op.linear_part().rows())
            .collect();
        assert_eq!(point, linear, "{}", p.symbol);
        assert_eq!(
            g.default_setting().point_group().operations().len(),
            linear.len()
        );
    }
    // The general positions of the 17 groups, with the centred copies of cm and c2mm, and the
    // selected generators.
    assert_eq!(
        operations_compared,
        1 + 2 + 2 + 2 + 4 + 4 + 4 + 4 + 8 + 4 + 8 + 8 + 3 + 6 + 6 + 6 + 12
    );
    assert_eq!(generators_compared, 32);
}

#[test]
fn the_symbols_of_1952_name_the_plane_groups_of_table_2_1_3_2_and_mm_and_p211_name_none() {
    let text = common::read("references/itc/vol-a-table-2.1.3.2.md");
    let document = Document::parse(&text);
    let table = document
        .section("Table 2.1.3.2")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(table.rows.len(), 7);
    for row in &table.rows {
        let number: u8 = row[0].parse().unwrap();
        let (former, present) = (&row[1], &row[2]);
        let g = PlaneGroup::ALL[usize::from(number) - 1];
        assert_eq!(g.to_string(), *present);
        assert_eq!(former.parse::<PlaneGroup>(), Ok(g), "{former}");
        assert_eq!(
            former.parse::<Setting<PlaneGroup>>(),
            Ok(g.default_setting()),
            "{former}"
        );
    }
    // The further changes the text names: the symbols of 1952 are not read, the present ones are.
    let further = document
        .section("Further changes")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(further.rows.len(), 2);
    for row in &further.rows {
        let (former, present) = (&row[1], &row[2]);
        assert!(former.parse::<PlaneGroup>().is_err(), "{former}");
        assert!(former.parse::<PlanePointGroup>().is_err(), "{former}");
        let named = present
            .parse::<PlaneGroup>()
            .map(|g| g.to_string())
            .or_else(|_| present.parse::<PlanePointGroup>().map(|p| p.to_string()));
        assert_eq!(named.as_deref(), Ok(present.as_str()), "{present}");
    }
}

/// The groups of a cell of point groups, "3, 6 (L), 3m, 6mm (H)": each with whether it is marked
/// as a Laue group.
fn marked_groups(cell: &str) -> Vec<(PlanePointGroup, bool)> {
    cell.split(", ")
        .map(|g| {
            let (name, laue) = match g.split_once(' ') {
                Some((name, "(L)" | "(H)")) => (name, true),
                None => (g, false),
                _ => panic!("a point group with a mark: {g}"),
            };
            (plane_point_group(name).expect("a plane point group"), laue)
        })
        .collect()
}

#[test]
fn the_crystal_systems_of_the_plane_are_as_table_2_1_1_1_prints_them() {
    let text = common::read("references/itc/vol-a-table-2.1.1.1.md");
    let document = Document::parse(&text);
    let table = document
        .section("Two dimensions")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    let column = |name: &str| table.column(name).unwrap();
    assert_eq!(table.rows.len(), 4);
    for row in &table.rows {
        let s = system(&row[column("Crystal system")]);
        // The point groups of the system, and its Laue classes.
        let marked = marked_groups(&row[column("Crystallographic point groups")]);
        let groups: BTreeSet<PlanePointGroup> = marked.iter().map(|&(g, _)| g).collect();
        let own: BTreeSet<PlanePointGroup> = PlanePointGroup::ALL
            .iter()
            .copied()
            .filter(|p| p.crystal_system() == s)
            .collect();
        assert_eq!(own, groups, "{s:?}");
        let laue: BTreeSet<PlanePointGroup> = marked
            .iter()
            .filter(|&&(_, l)| l)
            .map(|&(g, _)| g)
            .collect();
        let classes: BTreeSet<PlanePointGroup> = own.iter().map(|p| p.laue_class()).collect();
        assert_eq!(classes, laue, "{s:?}");
        // The plane groups of the system and their Bravais lattices.
        let plane: Vec<PlaneGroup> = PlaneGroup::ALL
            .iter()
            .copied()
            .filter(|g| g.crystal_system() == s)
            .collect();
        let count: usize = row[column("No. of space groups")].parse().unwrap();
        assert_eq!(plane.len(), count, "{s:?}");
        let lattices: BTreeSet<String> = plane
            .iter()
            .map(|g| g.bravais_lattice().to_string())
            .collect();
        let printed: BTreeSet<String> = row[column("Bravais lattices")]
            .split(", ")
            .map(str::to_string)
            .collect();
        assert_eq!(lattices, printed, "{s:?}");
        for name in &printed {
            let lattice: PlaneBravaisLattice = name.parse().unwrap();
            assert!(name.starts_with(row[column("Symbol")].as_str()));
            assert_eq!(lattice.is_centred(), name.ends_with('c'));
        }
        // A plane group lies in the system of its point group.
        for g in plane {
            assert_eq!(g.default_setting().point_group().key().crystal_system(), s);
        }
    }
}

#[test]
fn the_holohedry_of_each_crystal_system_is_its_group_in_a_full_box_of_table_2_1_1_1() {
    // A full box marks a Laue group that is a holohedry, one in each system of the plane.
    let text = common::read("references/itc/vol-a-table-2.1.1.1.md");
    let document = Document::parse(&text);
    let table = document
        .section("Two dimensions")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    let column = |name: &str| table.column(name).unwrap();
    assert_eq!(table.rows.len(), 4);
    for row in &table.rows {
        let s = system(&row[column("Crystal system")]);
        let boxed: Vec<PlanePointGroup> = row[column("Crystallographic point groups")]
            .split(", ")
            .filter_map(|g| g.strip_suffix(" (H)"))
            .map(|g| plane_point_group(g).expect("a plane point group"))
            .collect();
        assert_eq!(boxed, [s.holohedry()], "{s:?}");
        assert_eq!(s.holohedry().laue_class(), s.holohedry(), "{s:?}");
    }
}

#[test]
fn the_plane_point_groups_have_the_settings_and_general_positions_of_table_3_2_3_1() {
    let text = common::read("references/itc/vol-a-table-3.2.3.1.md");
    let document = Document::parse(&text);
    let table = document
        .section("Positions")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    let column = |name: &str| table.column(name).unwrap();
    // The headline symbols in printed order, each with its general position, the first row.
    let mut headlines: Vec<(&str, &str, usize)> = Vec::new();
    for row in &table.rows {
        let symbol = row[column("Group")].as_str();
        if headlines.last().is_none_or(|h| h.0 != symbol) {
            let multiplicity = row[column("Multiplicity")].parse().unwrap();
            headlines.push((symbol, &row[column("Coordinates")], multiplicity));
        }
    }
    // Every setting but `11m`, the setting of `m` of the frieze groups `p11m` and `p11g` (ITC
    // Vol. E, pp. 35–36), which Table 3.2.3.1 does not print.
    let frieze = PlanePointGroup::M.setting(2).unwrap();
    let settings: Vec<Setting<PlanePointGroup>> = PlanePointGroup::ALL
        .iter()
        .flat_map(|p| p.settings().iter().copied())
        .filter(|&s| s != frieze)
        .collect();
    assert_eq!(headlines.len(), settings.len());
    for ((symbol, coordinates, multiplicity), s) in headlines.into_iter().zip(settings) {
        assert_eq!(s.symbol(), symbol);
        assert_eq!(s.full_symbol().replace(' ', ""), symbol);
        assert_eq!(s.key().order(), multiplicity, "{symbol}");
        let printed: Vec<[[i64; 2]; 2]> = coordinates
            .split("; ")
            .map(|c| *pair(c).linear_part().rows())
            .collect();
        let operations: Vec<[[i64; 2]; 2]> = s
            .operations()
            .iter()
            .map(|op| *op.linear_part().rows())
            .collect();
        assert_eq!(operations, printed, "{symbol}");
        // The key names the group, the symbol of the headline the setting.
        assert_eq!(
            symbol.parse::<Setting<PlanePointGroup>>(),
            Ok(s),
            "{symbol}"
        );
    }
    assert_eq!(PlanePointGroup::_3M.settings().len(), 2);
    assert_eq!(PlanePointGroup::M.settings().len(), 2);
    assert_eq!(
        PlanePointGroup::ALL
            .iter()
            .map(|p| p.settings().len())
            .sum::<usize>(),
        12
    );
}

#[test]
fn the_properties_of_the_plane_point_groups_follow_from_tables_3_2_3_1_and_2_1_1_1() {
    // Centrosymmetric: holding −I, the twofold rotation, the group is its own Laue class, as Table
    // 2.1.1.1 marks it.
    let text = common::read("references/itc/vol-a-table-2.1.1.1.md");
    let document = Document::parse(&text);
    let table = document
        .section("Two dimensions")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    let column = table.column("Crystallographic point groups").unwrap();
    let laue: BTreeSet<PlanePointGroup> = table
        .rows
        .iter()
        .flat_map(|row| marked_groups(&row[column]))
        .filter(|&(_, marked)| marked)
        .map(|(g, _)| g)
        .collect();
    let centrosymmetric: BTreeSet<PlanePointGroup> = PlanePointGroup::ALL
        .iter()
        .copied()
        .filter(|p| p.is_centrosymmetric())
        .collect();
    assert_eq!(centrosymmetric, laue);
    // Polar: a direction fixed by every operation is a line of points of multiplicity 1, a
    // position of multiplicity 1 with a free coordinate. Enantiomorphic: without a reflection,
    // which fixes the points of its line, no site symmetry holds `m`.
    let text = common::read("references/itc/vol-a-table-3.2.3.1.md");
    let document = Document::parse(&text);
    let table = document
        .section("Positions")
        .unwrap()
        .tables()
        .unwrap()
        .remove(0);
    let column = |name: &str| table.column(name).unwrap();
    for &p in PlanePointGroup::ALL {
        let symbol = p.default_setting().symbol();
        let rows: Vec<&Vec<String>> = table
            .rows
            .iter()
            .filter(|row| row[column("Group")] == symbol)
            .collect();
        assert!(!rows.is_empty(), "{symbol}");
        let polar = rows.iter().any(|row| {
            row[column("Multiplicity")] == "1" && row[column("Coordinates")].contains(['x', 'y'])
        });
        let reflection = rows
            .iter()
            .any(|row| row[column("Site symmetry")].contains('m'));
        assert_eq!(p.is_polar(), polar, "{symbol}");
        assert_eq!(p.is_enantiomorphic(), !reflection, "{symbol}");
    }
}

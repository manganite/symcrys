//! The crystal families, lattice systems and holohedries are as ITA prints them: the family of
//! every crystal system and the holohedries marked (H) of Table 2.1.1.1 (p. 143); the lattice
//! systems with their Bravais types and holohedries of Table 1.3.4.1 (p. 39); and the lattice
//! systems of a class, those whose Bravais types Table 1.3.4.1 gives for a Bravais lattice that
//! Table 2.1.1.1 prints for the crystal system of the class. In the plane, which Table 1.3.4.1
//! leaves out: the four lattice systems with the lattice point groups of Table 3.1.1.1 (a) (p.
//! 699), the holohedries marked (H) and the Bravais lattices of the block "Two dimensions" of Table
//! 2.1.1.1, the crystal family of every crystal system of that block, and the lattice system of
//! each plane point group, that of the Bravais lattices of its crystal system. The symbols of the
//! crystal families of space and of the plane of Table 2.1.1.1, and none on the line; and the
//! Bravais lattices that are centred, those whose conventional cell holds more than one lattice
//! point by the centring types of Table 2.1.1.2 (p. 144). The text forms of the crystal systems,
//! crystal families and lattice systems are the names these tables print, Table 1.4.1.1 (p. 45)
//! for the second name of the triclinic crystal system and Table 1.3.3.1 (p. 29) for the lattice
//! systems of the plane: the first in lower case, read with the second.

mod common;

use std::collections::BTreeSet;
use std::fmt::{Debug, Display};
use std::str::FromStr;

use common::keys::{class, plane_point_group};
use common::markdown::{Document, Table};
use symcrys::crystal_classes::{CrystalClass, CrystalFamily, CrystalSystem};
use symcrys::lattices::{
    AxialSystem, BravaisLattice, LatticeCell, LatticeSystem, PlaneBravaisLattice,
    PlaneLatticeSystem, RhombohedralCell, RhombohedralSetting, TripleHexagonalCell,
};
use symcrys::plane_point_groups::{PlaneCrystalFamily, PlaneCrystalSystem, PlanePointGroup};
use symcrys::{CatalogueKey, Rational, SettingQuery};

fn family(name: &str) -> CrystalFamily {
    match name {
        "Triclinic (anorthic)" => CrystalFamily::Triclinic,
        "Monoclinic" => CrystalFamily::Monoclinic,
        "Orthorhombic" => CrystalFamily::Orthorhombic,
        "Tetragonal" => CrystalFamily::Tetragonal,
        "Hexagonal" => CrystalFamily::Hexagonal,
        "Cubic" => CrystalFamily::Cubic,
        _ => panic!("no crystal family {name}"),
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

fn lattice_system(name: &str) -> LatticeSystem {
    match name {
        "Triclinic (anorthic)" => LatticeSystem::Triclinic,
        "Monoclinic" => LatticeSystem::Monoclinic,
        "Orthorhombic" => LatticeSystem::Orthorhombic,
        "Tetragonal" => LatticeSystem::Tetragonal,
        "Hexagonal" => LatticeSystem::Hexagonal,
        "Rhombohedral" => LatticeSystem::Rhombohedral,
        "Cubic" => LatticeSystem::Cubic,
        _ => panic!("no lattice system {name}"),
    }
}

/// The first table of a transcription.
fn table(path: &str) -> Table {
    Document::parse(&common::read(path))
        .tables()
        .unwrap()
        .remove(0)
}

/// The rows of Table 2.1.1.1 in three dimensions with the family and the system of the rows they
/// continue, which leave those cells empty.
fn rows_2_1_1_1() -> Vec<(CrystalFamily, CrystalSystem, String, Vec<String>)> {
    let t = common::systems::block(3);
    let (f, s, p, b) = (
        t.column("Crystal family").unwrap(),
        t.column("Crystal system").unwrap(),
        t.column("Crystallographic point groups").unwrap(),
        t.column("Bravais lattices").unwrap(),
    );
    let mut out = Vec::new();
    let (mut current_family, mut current_system) = (None, None);
    for row in &t.rows {
        if !row[f].is_empty() {
            current_family = Some(family(&row[f]));
        }
        if !row[s].is_empty() {
            current_system = Some(system(row[s].trim()));
        }
        // The Bravais lattices without the parenthesised footnote marks and other settings:
        // "oP, oS (d) (oC, oA, oB), oI, oF" holds oP, oS, oI and oF.
        let mut plain = String::new();
        let mut depth = 0;
        for ch in row[b].chars() {
            match ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ if depth == 0 => plain.push(ch),
                _ => {}
            }
        }
        let lattices: Vec<String> = plain
            .split(',')
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .map(String::from)
            .collect();
        out.push((
            current_family.unwrap(),
            current_system.unwrap(),
            row[p].trim().to_string(),
            lattices,
        ));
    }
    out
}

#[test]
fn every_crystal_system_has_the_family_table_2_1_1_1_prints() {
    let rows = rows_2_1_1_1();
    let systems: BTreeSet<CrystalSystem> = rows.iter().map(|r| r.1).collect();
    assert_eq!(systems.len(), 7);
    for (f, s, _, _) in &rows {
        assert_eq!(s.crystal_family(), *f, "{s:?}");
    }
}

#[test]
fn the_lattice_systems_have_the_holohedries_of_table_1_3_4_1_marked_h_in_table_2_1_1_1() {
    let t = table("references/itc/vol-a-table-1.3.4.1.md");
    let printed: Vec<(LatticeSystem, CrystalClass)> = t
        .rows
        .iter()
        .map(|row| (lattice_system(&row[0]), class(row[2].trim()).unwrap()))
        .collect();
    let ours: Vec<(LatticeSystem, CrystalClass)> = LatticeSystem::ALL
        .iter()
        .map(|&l| (l, l.holohedry()))
        .collect();
    assert_eq!(ours, printed);
    // The classes marked (H) in Table 2.1.1.1 are the holohedries, each once.
    let marked: BTreeSet<CrystalClass> = rows_2_1_1_1()
        .iter()
        .filter(|r| !r.2.is_empty())
        .flat_map(|r| common::systems::marked_groups(&r.2))
        .filter(common::systems::MarkedGroup::is_holohedry)
        .map(|g| class(&g.symbol).unwrap())
        .collect();
    let holohedries: BTreeSet<CrystalClass> = printed.iter().map(|p| p.1).collect();
    assert_eq!(marked, holohedries);
}

#[test]
fn every_class_has_the_lattice_systems_of_the_bravais_lattices_of_its_crystal_system() {
    // Table 1.3.4.1: the lattice system of each Bravais type.
    let t = table("references/itc/vol-a-table-1.3.4.1.md");
    let of_type = |bravais: &str| -> LatticeSystem {
        let row = t
            .rows
            .iter()
            .find(|row| row[1].split(", ").any(|b| b == bravais))
            .unwrap_or_else(|| panic!("no lattice system has the Bravais type {bravais}"));
        lattice_system(&row[0])
    };
    let rows = rows_2_1_1_1();
    let mut seen = 0;
    for &c in CrystalClass::ALL {
        let mut expected: Vec<LatticeSystem> = rows
            .iter()
            .filter(|r| r.1 == c.crystal_system())
            .flat_map(|r| r.3.iter().map(|b| of_type(b)))
            .collect();
        expected.sort();
        expected.dedup();
        let mut ours = c.lattice_systems().to_vec();
        ours.sort();
        assert_eq!(ours, expected, "{c:?}");
        seen += 1;
    }
    assert_eq!(seen, 32);
}

/// The position of a Bravais lattice in the order of Table 1.3.4.1.
fn position(b: BravaisLattice) -> usize {
    BravaisLattice::ALL.iter().position(|&x| x == b).unwrap()
}

#[test]
fn the_lattice_systems_hold_the_bravais_lattices_of_table_1_3_4_1() {
    let t = table("references/itc/vol-a-table-1.3.4.1.md");
    for row in &t.rows {
        let mut printed: Vec<usize> = row[1]
            .split(", ")
            .map(|b| position(b.parse().unwrap()))
            .collect();
        let ours: Vec<usize> = lattice_system(&row[0])
            .bravais_lattices()
            .iter()
            .map(|&b| position(b))
            .collect();
        // In the order of `BravaisLattice::ALL`, the printed one sorted into it.
        printed.sort_unstable();
        assert_eq!(ours, printed, "{}", row[0]);
    }
    // Every Bravais lattice lies in one lattice system.
    let all: usize = LatticeSystem::ALL
        .iter()
        .map(|l| l.bravais_lattices().len())
        .sum();
    assert_eq!(all, BravaisLattice::ALL.len());
}

#[test]
fn the_rhombohedral_lattice_basis_is_the_obverse_cell_of_table_1_5_1_1() {
    // Row 16 (p. 78): rhombohedral cell → triple hexagonal cell R₁, obverse; the columns of Q are
    // the rhombohedral basis vectors in the hexagonal basis, so the rhombohedral basis is B·Q.
    let q = common::cells::matrix(&common::cells::cell_change(16).q)
        .rows()
        .map(|r| r.map(Rational::to_f64));
    let mut compared = 0;
    for &c in CrystalClass::ALL {
        let (Ok(hexagonal), Ok(rhombohedral)) = (
            c.setting_with(SettingQuery::new().axes(AxialSystem::Hexagonal)),
            c.setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral)),
        ) else {
            continue;
        };
        let (h, r) = (
            *hexagonal.lattice_basis().basis(),
            *rhombohedral.lattice_basis().basis(),
        );
        for (i, row) in r.rows().iter().enumerate() {
            for (j, &entry) in row.iter().enumerate() {
                let expected: f64 = (0..3).map(|k| h.rows()[i][k] * q[k][j]).sum();
                assert!((entry - expected).abs() < 1e-15, "{c:?} {i} {j}");
            }
        }
        compared += 1;
    }
    assert_eq!(compared, 5);
}

/// The first table of a section of a transcription.
fn section_table(path: &str, section: &str) -> Table {
    Document::parse(&common::read(path))
        .section(section)
        .unwrap()
        .tables()
        .unwrap()
        .remove(0)
}

fn plane_system(name: &str) -> PlaneCrystalSystem {
    match name {
        "Oblique" => PlaneCrystalSystem::Oblique,
        "Rectangular" => PlaneCrystalSystem::Rectangular,
        "Square" => PlaneCrystalSystem::Square,
        "Hexagonal" => PlaneCrystalSystem::Hexagonal,
        _ => panic!("no crystal system of the plane {name}"),
    }
}

#[test]
fn every_crystal_system_of_the_plane_has_the_family_table_2_1_1_1_prints() {
    let t = common::systems::block(2);
    let (f, s) = (
        t.column("Crystal family").unwrap(),
        t.column("Crystal system").unwrap(),
    );
    let mut families = BTreeSet::new();
    for row in &t.rows {
        // "Oblique (monoclinic)": the name of the plane, with that of space in brackets.
        let family = match row[f].split(" (").next().unwrap() {
            "Oblique" => PlaneCrystalFamily::Oblique,
            "Rectangular" => PlaneCrystalFamily::Rectangular,
            "Square" => PlaneCrystalFamily::Square,
            "Hexagonal" => PlaneCrystalFamily::Hexagonal,
            name => panic!("no crystal family of the plane {name}"),
        };
        assert_eq!(plane_system(&row[s]).crystal_family(), family, "{}", row[s]);
        families.insert(family);
    }
    assert_eq!(families.len(), 4);
}

/// The lattice system of the plane named after a crystal family of Table 3.1.1.1 (a), by the name
/// of the plane in brackets where the family has one: "orthorhombic (rectangular)".
fn plane_lattice_system(family: &str) -> PlaneLatticeSystem {
    let name = family
        .split_once(" (")
        .map_or(family, |(_, plane)| plane.trim_end_matches(')'));
    match name {
        "oblique" => PlaneLatticeSystem::Oblique,
        "rectangular" => PlaneLatticeSystem::Rectangular,
        "square" => PlaneLatticeSystem::Square,
        "hexagonal" => PlaneLatticeSystem::Hexagonal,
        _ => panic!("no lattice system of the plane {family}"),
    }
}

#[test]
fn the_lattice_systems_have_the_lattice_point_groups_of_table_3_1_1_1() {
    // Two dimensions: one lattice system for each printed column, in its order.
    let t = section_table(
        "references/itc/vol-a-2016-table-3.1.1.1.md",
        "Two dimensions",
    );
    let printed: Vec<(PlaneLatticeSystem, PlanePointGroup)> = t
        .rows
        .iter()
        .map(|row| {
            (
                plane_lattice_system(&row[2]),
                plane_point_group(&row[0]).unwrap(),
            )
        })
        .collect();
    let ours: Vec<(PlaneLatticeSystem, PlanePointGroup)> = PlaneLatticeSystem::ALL
        .iter()
        .map(|&l| (l, l.holohedry()))
        .collect();
    assert_eq!(ours, printed);
    // Three dimensions: the seven holohedries of Table 1.3.4.1, the hexagonal crystal family with
    // two.
    let t = section_table(
        "references/itc/vol-a-2016-table-3.1.1.1.md",
        "Three dimensions",
    );
    let printed: BTreeSet<CrystalClass> =
        t.rows.iter().map(|row| class(&row[0]).unwrap()).collect();
    let ours: BTreeSet<CrystalClass> = LatticeSystem::ALL.iter().map(|l| l.holohedry()).collect();
    assert_eq!(ours, printed);
    assert_eq!(printed.len(), 7);
}

#[test]
fn the_lattice_systems_of_the_plane_are_those_of_the_bravais_lattices_of_table_2_1_1_1() {
    let t = common::systems::block(2);
    let (s, p, b) = (
        t.column("Crystal system").unwrap(),
        t.column("Crystallographic point groups").unwrap(),
        t.column("Bravais lattices").unwrap(),
    );
    assert_eq!(t.rows.len(), 4);
    let mut holohedries = BTreeSet::new();
    for row in &t.rows {
        let system = plane_system(&row[s]);
        // The Bravais lattices of the row are those of the one lattice system of its crystal
        // system, in the order of `PlaneBravaisLattice::ALL`.
        let [lattice] = system.lattice_systems() else {
            panic!("{system:?} belongs to one lattice system");
        };
        let printed: Vec<PlaneBravaisLattice> =
            row[b].split(", ").map(|x| x.parse().unwrap()).collect();
        assert_eq!(lattice.bravais_lattices(), printed, "{system:?}");
        // Its holohedry is the group of the row in a full box.
        let boxed: Vec<PlanePointGroup> = row[p]
            .split(", ")
            .filter_map(|g| g.strip_suffix(" (H)"))
            .map(|g| plane_point_group(g).unwrap())
            .collect();
        assert_eq!(boxed, [lattice.holohedry()], "{system:?}");
        holohedries.insert(lattice.holohedry());
        // Every group of the crystal system belongs to that lattice system.
        for name in row[p].split(", ") {
            let name = name.trim_end_matches(" (H)").trim_end_matches(" (L)");
            let g = plane_point_group(name).unwrap();
            assert_eq!(g.crystal_system(), system, "{g:?}");
            assert_eq!(g.lattice_systems(), [*lattice], "{g:?}");
        }
    }
    // Each lattice system once, each Bravais lattice in one of them.
    assert_eq!(holohedries.len(), 4);
    let all: usize = PlaneLatticeSystem::ALL
        .iter()
        .map(|l| l.bravais_lattices().len())
        .sum();
    assert_eq!(all, PlaneBravaisLattice::ALL.len());
}

#[test]
fn every_crystal_family_has_the_symbol_table_2_1_1_1_prints() {
    let t = common::systems::block(3);
    let (f, s) = (
        t.column("Crystal family").unwrap(),
        t.column("Symbol").unwrap(),
    );
    let printed: Vec<(CrystalFamily, &str)> = t
        .rows
        .iter()
        .filter(|row| !row[f].is_empty())
        .map(|row| (family(&row[f]), row[s].as_str()))
        .collect();
    let computed: Vec<(CrystalFamily, &str)> = CrystalFamily::ALL
        .iter()
        .map(|&x| (x, x.symbol()))
        .collect();
    assert_eq!(computed, printed);
}

#[test]
fn every_crystal_family_of_the_plane_has_the_symbol_table_2_1_1_1_prints() {
    let t = common::systems::block(2);
    let (f, s) = (
        t.column("Crystal family").unwrap(),
        t.column("Symbol").unwrap(),
    );
    let printed: Vec<(PlaneCrystalFamily, &str)> = t
        .rows
        .iter()
        .map(|row| {
            let family = match row[f].split(" (").next().unwrap() {
                "Oblique" => PlaneCrystalFamily::Oblique,
                "Rectangular" => PlaneCrystalFamily::Rectangular,
                "Square" => PlaneCrystalFamily::Square,
                "Hexagonal" => PlaneCrystalFamily::Hexagonal,
                name => panic!("no crystal family of the plane {name}"),
            };
            (family, row[s].as_str())
        })
        .collect();
    let computed: Vec<(PlaneCrystalFamily, &str)> = PlaneCrystalFamily::ALL
        .iter()
        .map(|&x| (x, x.symbol()))
        .collect();
    assert_eq!(computed, printed);
}

/// The line has no crystal family and no symbol of one: Table 2.1.1.1 prints a dash in both
/// columns of its one row, and the crate has no crystal family of the line.
#[test]
fn the_line_has_no_crystal_family_symbol_in_table_2_1_1_1() {
    let t = common::systems::block(1);
    let (f, s) = (
        t.column("Crystal family").unwrap(),
        t.column("Symbol").unwrap(),
    );
    assert_eq!(t.rows.len(), 1);
    assert_eq!((t.rows[0][f].as_str(), t.rows[0][s].as_str()), ("–", "–"));
}

/// The number of lattice points per cell of each centring type of a block of Table 2.1.1.2: its
/// symbol, the description in brackets after the centring type where the row has one, and the
/// number.
fn centring_points(section: &str) -> Vec<(String, String, usize)> {
    common::cells::centring_types(section)
        .into_iter()
        .map(|t| (t.symbol, t.description.unwrap_or_default(), t.points))
        .collect()
}

/// The centrings in brackets after a lattice `S` in its cell of Table 2.1.1.1: `mC`, `mA`, `mI`
/// of "mP, mS (d) (mC, mA, mI)".
fn centrings_of_s(lattice: BravaisLattice) -> Vec<String> {
    let t = common::systems::block(3);
    let b = t.column("Bravais lattices").unwrap();
    let cell = t
        .rows
        .iter()
        .map(|row| row[b].as_str())
        .find(|cell| cell.contains(lattice.symbol()))
        .unwrap();
    let after = cell.split(lattice.symbol()).nth(1).unwrap();
    let bracket = after.rsplit_once('(').unwrap().1;
    bracket
        .split(')')
        .next()
        .unwrap()
        .split(", ")
        .map(String::from)
        .collect()
}

/// A lattice is centred where Table 2.1.1.2 gives the centring type of the second letter of its
/// symbol more than one lattice point per cell: for `S` each centring Table 2.1.1.1 gives in
/// brackets, which agree; for `R` the description with hexagonal axes, the triple obverse cell
/// that is the conventional cell of the crate.
#[test]
fn a_bravais_lattice_is_centred_where_table_2_1_1_2_gives_its_cell_more_than_one_point() {
    assert_eq!(
        BravaisLattice::HR.conventional_cell(),
        LatticeCell::HR(RhombohedralCell::Hexagonal(
            TripleHexagonalCell::R1,
            RhombohedralSetting::Obverse
        ))
    );
    let points = centring_points("Three dimensions");
    let of = |letter: &str| -> usize {
        let found: Vec<usize> = points
            .iter()
            .filter(|(s, d, _)| {
                s == letter && (letter != "R" || d == "description with 'hexagonal axes'")
            })
            .map(|p| p.2)
            .collect();
        assert_eq!(found.len(), 1, "{letter}");
        found[0]
    };
    for lattice in BravaisLattice::ALL {
        let letter = &lattice.symbol()[1..];
        let counts: BTreeSet<usize> = if letter == "S" {
            centrings_of_s(lattice)
                .iter()
                .map(|c| of(&c[1..]))
                .collect()
        } else {
            BTreeSet::from([of(letter)])
        };
        assert_eq!(counts.len(), 1, "{lattice}");
        assert_eq!(
            lattice.is_centred(),
            counts.into_iter().all(|n| n > 1),
            "{lattice}"
        );
    }
}

#[test]
fn a_bravais_lattice_of_the_plane_is_centred_where_table_2_1_1_2_gives_its_cell_two_points() {
    let points = centring_points("Two dimensions");
    for lattice in PlaneBravaisLattice::ALL {
        let letter = &lattice.symbol()[1..];
        let found: Vec<usize> = points
            .iter()
            .filter(|(s, _, _)| s == letter)
            .map(|p| p.2)
            .collect();
        assert_eq!(found.len(), 1, "{lattice}");
        assert_eq!(lattice.is_centred(), found[0] > 1, "{lattice}");
    }
}

/// Each printed cell of a column names a member of `T`: its text form is the first name in lower
/// case, which it reads, as it reads the second name where print gives one; every member is named,
/// and a member named in several rows by the same names.
fn named_as_printed<T>(cells: &[&str], all: &[T])
where
    T: Copy + Ord + Debug + Display + FromStr<Err = symcrys::Error>,
{
    let mut named = BTreeSet::new();
    for cell in cells.iter().filter(|c| !c.trim().is_empty()) {
        let (first, second) = common::systems::names(cell);
        let member: T = first
            .parse()
            .unwrap_or_else(|e| panic!("{cell}: the first name is read: {e}"));
        assert_eq!(member.to_string(), first.to_lowercase(), "{cell}");
        if let Some(second) = second {
            assert_eq!(second.parse::<T>(), Ok(member), "{cell}");
        }
        named.insert(member);
    }
    assert_eq!(named.len(), all.len(), "{cells:?}");
}

#[test]
fn the_crystal_systems_and_families_are_written_and_read_by_the_names_of_table_2_1_1_1() {
    let t = common::systems::block(3);
    named_as_printed(
        &t.column_cells("Crystal family").unwrap(),
        &CrystalFamily::ALL,
    );
    named_as_printed(
        &t.column_cells("Crystal system").unwrap(),
        &CrystalSystem::ALL,
    );
    let t = common::systems::block(2);
    named_as_printed(
        &t.column_cells("Crystal family").unwrap(),
        &PlaneCrystalFamily::ALL,
    );
    named_as_printed(
        &t.column_cells("Crystal system").unwrap(),
        &PlaneCrystalSystem::ALL,
    );
}

#[test]
fn the_lattice_systems_are_written_and_read_by_the_names_of_tables_1_3_4_1_and_1_3_3_1() {
    let t = table("references/itc/vol-a-table-1.3.4.1.md");
    named_as_printed(
        &t.column_cells("Lattice system").unwrap(),
        &LatticeSystem::ALL,
    );
    // The lattices of the plane, classified by their Bravais groups, one row per lattice system,
    // each with its holohedry.
    let t = table("references/itc/vol-a-2016-table-1.3.3.1.md");
    named_as_printed(
        &t.column_cells("Lattice").unwrap(),
        &PlaneLatticeSystem::ALL,
    );
    let (lattice, symbol) = (
        t.column("Lattice").unwrap(),
        t.column("Hermann–Mauguin symbol").unwrap(),
    );
    for row in &t.rows {
        let system: PlaneLatticeSystem = row[lattice].parse().unwrap();
        assert_eq!(
            system.holohedry(),
            plane_point_group(&row[symbol]).unwrap(),
            "{system}"
        );
    }
}

#[test]
fn the_crystal_systems_are_read_by_the_names_of_table_1_4_1_1() {
    // The column "Crystal system": the name of a system, with its second name in brackets
    // ("Triclinic (anorthic)") or followed by the setting or lattice of the row ("Monoclinic b
    // setting", "Trigonal, R lattice, …"), which is no part of the name.
    let t = table("references/itc/vol-a-2016-table-1.4.1.1.md");
    let mut named = BTreeSet::new();
    for cell in t.column_cells("Crystal system").unwrap() {
        if cell.trim().is_empty() {
            continue;
        }
        let (first, second) = common::systems::names(cell);
        let name = first.split([' ', ',']).next().unwrap();
        let system: CrystalSystem = name.parse().unwrap();
        assert_eq!(system.to_string(), name.to_lowercase(), "{cell}");
        if let Some(second) = second {
            assert_eq!(second.parse(), Ok(system), "{cell}");
        }
        named.insert(system);
    }
    assert_eq!(named.len(), CrystalSystem::ALL.len());
}

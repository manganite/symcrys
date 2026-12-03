//! The crystal families, lattice systems and holohedries are as ITA prints them: the family of
//! every crystal system and the holohedries marked (H) of Table 2.1.1.1 (p. 143); the lattice
//! systems with their Bravais types and holohedries of Table 1.3.4.1 (p. 39); and the lattice
//! systems of a class, those whose Bravais types Table 1.3.4.1 gives for a Bravais lattice that
//! Table 2.1.1.1 prints for the crystal system of the class.

mod common;

use std::collections::BTreeSet;

use common::keys::class;
use common::markdown::{Document, Table};
use symcrys_next::catalogue::{
    CatalogueKey, CrystalClass, CrystalFamily, CrystalSystem, LatticeSystem,
};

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
    let t = table("references/itc/vol-a-table-2.1.1.1.md");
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
        // The Bravais lattices before the parenthesised other settings: "mP, mS (d) (mC, mA, mI)".
        let lattices: Vec<String> = row[b]
            .split(" (")
            .next()
            .unwrap()
            .split(", ")
            .map(|x| x.split(' ').next().unwrap().to_string())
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
        assert_eq!(s.family(), *f, "{s:?}");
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
        .flat_map(|r| r.2.split(", ").map(str::to_string).collect::<Vec<_>>())
        .filter_map(|g| g.strip_suffix(" (H)").map(|n| class(n).unwrap()))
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

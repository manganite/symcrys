//! The restrictions on the cell parameters of every setting of every point group are as ITA 2016
//! Table 2.1.1.1 (p. 143) prints them for its crystal system, in two and three dimensions: the
//! equal parameters, the fixed angles, the parameters to be determined and the angles
//! conventionally taken non-acute (footnote §). A monoclinic setting has the row of its unique
//! axis, a trigonal one the row of its axes; a magnetic point group has the restrictions of its
//! family group.

mod common;

use common::keys::{class, plane_point_group};
use common::markdown::{Document, Table};
use symcrys_next::crystal_classes::{CrystalClass, LatticeAxes, UniqueAxis};
use symcrys_next::magnetic_point_groups::MagneticPointGroup;
use symcrys_next::plane_point_groups::PlanePointGroup;
use symcrys_next::{CatalogueKey, CellAngle, CellParameter, CellRestrictions};

fn parameter(name: &str) -> CellParameter {
    match name {
        "a" => CellParameter::A,
        "b" => CellParameter::B,
        "c" => CellParameter::C,
        "alpha" => CellParameter::Alpha,
        "beta" => CellParameter::Beta,
        "gamma" => CellParameter::Gamma,
        _ => panic!("no parameter of a cell {name}"),
    }
}

fn angle(name: &str) -> CellAngle {
    match name {
        "alpha" => CellAngle::Alpha,
        "beta" => CellAngle::Beta,
        "gamma" => CellAngle::Gamma,
        _ => panic!("no angle of a cell {name}"),
    }
}

/// The printed restrictions and parameters to be determined as the crate states them.
///
/// The restrictions, "a = b; alpha = beta = 90 deg, gamma = 120 deg": each chain of `=` ending in
/// a value fixes the angles it names, any other is a set of equal parameters. The parameters,
/// "a, b, c, beta (c)": the mark (c) is the footnote § on the angles taken non-acute.
fn printed(restrictions: &str, parameters: &str) -> CellRestrictions {
    let mut equal = Vec::new();
    let mut fixed_angles = Vec::new();
    if restrictions != "None" {
        for chain in restrictions.split("; ").flat_map(|part| part.split(", ")) {
            let names: Vec<&str> = chain.split(" = ").collect();
            match names.last().unwrap().strip_suffix(" deg") {
                Some(value) => {
                    let value: f64 = value.parse().unwrap();
                    for name in &names[..names.len() - 1] {
                        fixed_angles.push((angle(name), value));
                    }
                }
                None => equal.push(names.into_iter().map(parameter).collect()),
            }
        }
    }
    let mut determined = Vec::new();
    let mut non_acute = Vec::new();
    for name in parameters.split(", ") {
        match name.strip_suffix(" (c)") {
            Some(name) => {
                determined.push(parameter(name));
                non_acute.push(angle(name));
            }
            None => determined.push(parameter(name)),
        }
    }
    CellRestrictions {
        parameters: determined,
        equal,
        fixed_angles,
        non_acute,
    }
}

/// The printed restrictions with the axes a, b, c renamed b, c, a: those of the setting whose
/// axes are the printed ones turned cyclically (the unique axis c becomes a).
fn turned(r: &CellRestrictions) -> CellRestrictions {
    use CellParameter::{A, Alpha, B, Beta, C, Gamma};
    let p = |p: CellParameter| match p {
        A => B,
        B => C,
        C => A,
        Alpha => Beta,
        Beta => Gamma,
        Gamma => Alpha,
    };
    let a = |a: CellAngle| match a {
        CellAngle::Alpha => CellAngle::Beta,
        CellAngle::Beta => CellAngle::Gamma,
        CellAngle::Gamma => CellAngle::Alpha,
    };
    let sorted = |mut v: Vec<CellParameter>| {
        v.sort();
        v
    };
    let mut fixed: Vec<(CellAngle, f64)> = r.fixed_angles.iter().map(|&(x, v)| (a(x), v)).collect();
    fixed.sort_by_key(|&(x, _)| x);
    CellRestrictions {
        parameters: sorted(r.parameters.iter().copied().map(p).collect()),
        equal: r
            .equal
            .iter()
            .map(|set| sorted(set.iter().copied().map(p).collect()))
            .collect(),
        fixed_angles: fixed,
        non_acute: r.non_acute.iter().copied().map(a).collect(),
    }
}

/// The table of the block of a dimension: the first table of the file, or that of a section.
fn table(section: Option<&str>) -> Table {
    let text = common::read("references/itc/vol-a-table-2.1.1.1.md");
    let document = Document::parse(&text);
    let mut tables = match section {
        Some(name) => document.section(name).unwrap().tables().unwrap(),
        None => document.tables().unwrap(),
    };
    tables.remove(0)
}

/// The point groups of a printed list, "4, -4, 4/m (L), 422": the box markers dropped.
fn symbols(list: &str) -> Vec<&str> {
    list.split(", ")
        .map(|s| s.trim_end_matches(" (L)").trim_end_matches(" (H)"))
        .collect()
}

#[test]
fn every_setting_of_a_crystal_class_has_the_restrictions_of_its_row_of_table_2_1_1_1() {
    let table = table(None);
    let column = |name: &str| table.column(name).unwrap();
    let mut classes: Vec<CrystalClass> = Vec::new();
    let mut checked = 0;
    for row in &table.rows {
        let groups = &row[column("Crystallographic point groups")];
        if !groups.is_empty() {
            classes = symbols(groups)
                .into_iter()
                .map(|s| {
                    class(s)
                        .or_else(|| s.parse().ok())
                        .unwrap_or_else(|| panic!("{s}"))
                })
                .collect();
        }
        let parameters = &row[column("Parameters to be determined")];
        let lattices = row[column("Bravais lattices")].as_str();
        // The row of hR prints both axes: the rhombohedral ones with their parameters, and the
        // hexagonal ones, which are those of the row of hP and are checked there.
        let (text, hexagonal_axes) = row[column("Restrictions on cell parameters")]
            .split_once(" -- OR -- ")
            .map_or(
                (
                    row[column("Restrictions on cell parameters")].as_str(),
                    None,
                ),
                |(r, h)| (r, Some(h)),
            );
        if let Some(h) = hexagonal_axes {
            let previous = table
                .rows
                .iter()
                .find(|r| r[column("Bravais lattices")] == "hP");
            let hp = &previous.unwrap()[column("Restrictions on cell parameters")];
            assert_eq!(
                h.split(" (").next().unwrap(),
                hp,
                "the hexagonal axes of hR"
            );
        }
        let (restrictions, unique) = match text.split_once(" setting: ") {
            Some(("b-unique", r)) => (r, Some(UniqueAxis::B)),
            Some(("c-unique", r)) => (r, Some(UniqueAxis::C)),
            Some((other, _)) => panic!("no setting {other}"),
            None => (text, None),
        };
        let restrictions = restrictions.split(" (").next().unwrap();
        let axes = match lattices {
            "hR" => Some(LatticeAxes::Rhombohedral),
            "hP" if classes.contains(&CrystalClass::_3) => Some(LatticeAxes::Hexagonal),
            _ => None,
        };
        let expected = printed(restrictions, parameters);
        for &c in &classes {
            for s in c.settings() {
                let got = s.cell_restrictions();
                let row_of_setting = s.unique_axis() == unique && s.axes() == axes;
                if row_of_setting {
                    assert_eq!(got, expected, "{c:?} {s:?}");
                    checked += 1;
                } else if unique == Some(UniqueAxis::C) && s.unique_axis() == Some(UniqueAxis::A) {
                    // Unique axis a, which the table does not print: the row of c turned.
                    assert_eq!(got, turned(&expected), "{c:?} {s:?}");
                    checked += 1;
                }
            }
        }
    }
    let settings: usize = CrystalClass::ALL.iter().map(|c| c.settings().len()).sum();
    assert_eq!(checked, settings);
}

#[test]
fn every_setting_of_a_plane_point_group_has_the_restrictions_of_its_row_of_table_2_1_1_1() {
    let table = table(Some("Two dimensions"));
    let column = |name: &str| table.column(name).unwrap();
    let mut checked = 0;
    for row in &table.rows {
        let expected = printed(
            &row[column("Restrictions on cell parameters")],
            &row[column("Parameters to be determined")],
        );
        for symbol in symbols(&row[column("Crystallographic point groups")]) {
            let g = plane_point_group(symbol).unwrap();
            for s in g.settings() {
                assert_eq!(s.cell_restrictions(), expected, "{g:?} {s:?}");
                checked += 1;
            }
        }
    }
    let settings: usize = PlanePointGroup::ALL
        .iter()
        .map(|g| g.settings().len())
        .sum();
    assert_eq!(checked, settings);
}

#[test]
fn a_magnetic_point_group_has_the_restrictions_of_its_family_group() {
    for &g in MagneticPointGroup::ALL {
        for s in g.settings() {
            assert_eq!(
                s.cell_restrictions(),
                s.class_setting().cell_restrictions(),
                "{g:?} {s:?}"
            );
        }
    }
}

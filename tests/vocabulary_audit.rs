//! The names of the vocabulary (`docs/process/conventions.md`, "Names of the vocabulary"): every
//! name of every type is written, read back and read in every tolerant spelling, no spelling is
//! read as two members of a type, and the error of a text that is no name lists the names the type
//! writes. The types whose texts are symbols are read as their exceptions state.

mod common;

use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::str::FromStr;

use common::markdown::Document;
use symcrys::crystal_classes::{
    CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem, Eigensymmetry, HhlCondition,
};
use symcrys::lattices::{
    AxialSystem, BodyCentredTetragonalCell, BravaisLattice, CellAngle, CellChoice, CellParameter,
    CentredCubicCell, HexagonalCell, LatticeSystem, OrthorhombicSetting, PlaneBravaisLattice,
    PlaneLatticeSystem, PrimitiveTetragonalCell, RhombohedralSetting, TripleHexagonalCell,
    UniqueAxis,
};
use symcrys::line_point_groups::LineCrystalFormType;
use symcrys::plane_point_groups::{PlaneCrystalFamily, PlaneCrystalFormType, PlaneCrystalSystem};
use symcrys::{
    AffineOperationKind, CatalogueKey, Error, IntrinsicSymmetry, MagneticTensorProperty,
    OperationKind, Sense, Setting, SymmetryElementKind, TensorKind, TensorProperty, TimeParity,
};

/// What a type of the vocabulary can do that is written by a name.
trait Name: Copy + PartialEq + Debug + Display + FromStr<Err = Error> {}

impl<T: Copy + PartialEq + Debug + Display + FromStr<Err = Error>> Name for T {}

/// The spellings of a name that are read: in any case, its words separated by any white space or
/// `-`, white space around it.
fn spellings(name: &str) -> Vec<String> {
    let first = name.chars().next().expect("a name has a letter");
    let capitalised = first.to_uppercase().collect::<String>() + &name[first.len_utf8()..];
    let mut out = vec![
        name.to_string(),
        name.to_lowercase(),
        name.to_uppercase(),
        capitalised.clone(),
        format!("  {capitalised}\n"),
        name.replace(' ', "-"),
        name.replace('-', " "),
        name.replace(' ', "-").to_uppercase(),
        name.replace([' ', '-'], "\t\u{a0} "),
        // The first join of two words by `-`, the others as written.
        name.replacen(' ', "-", 1),
        name.replacen('-', " ", 1),
    ];
    out.sort();
    out.dedup();
    out
}

/// Texts near a name that are none: a `-` that joins no two words, words joined otherwise, a part
/// of the name.
fn no_spellings(name: &str) -> Vec<String> {
    let mut out = vec![
        String::new(),
        "?".to_string(),
        format!("-{name}"),
        format!("{name}-"),
        format!("{name} {name}"),
    ];
    if name.contains([' ', '-']) {
        for join in ["", "_", "--", " - "] {
            out.push(name.replace([' ', '-'], join));
        }
    }
    out
}

/// The names an error of parsing lists, after the description of what was expected.
fn listed<T: Name>() -> Vec<String> {
    match "?".parse::<T>() {
        Err(Error::Parse { expected, .. }) => expected
            .split_once(": ")
            .expect("a description, then the names")
            .1
            .split(", ")
            .flat_map(|part| part.split(" or "))
            .map(str::to_string)
            .collect(),
        other => panic!("not a parse error: {other:?}"),
    }
}

/// Every name of a type, the written ones of `all` and the `others` that print gives, is read in
/// every spelling as its member, and as no other member.
fn read_alike<T: Name>(all: &[T], others: &[(&str, T)]) {
    let written = all.iter().map(|&member| (member.to_string(), member));
    let others = others.iter().map(|&(name, m)| (name.to_string(), m));
    let mut members: HashMap<String, T> = HashMap::new();
    for (name, member) in written.chain(others) {
        for text in spellings(&name) {
            assert_eq!(text.parse::<T>(), Ok(member), "{text:?}");
            let before = members.insert(text.clone(), member);
            assert!(before.is_none_or(|m| m == member), "{text:?}");
        }
        for text in no_spellings(&name) {
            assert!(
                matches!(text.parse::<T>(), Err(Error::Parse { input, .. }) if input == text),
                "{text:?}"
            );
        }
    }
}

/// A type whose error lists the names it writes.
fn read_alike_and_listed<T: Name>(all: &[T], others: &[(&str, T)]) {
    read_alike(all, others);
    let names: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert_eq!(listed::<T>(), names);
}

#[test]
fn the_classifications_of_groups_and_lattices_are_read_alike() {
    read_alike_and_listed(
        &CrystalSystem::ALL,
        &[("anorthic", CrystalSystem::Triclinic)],
    );
    read_alike_and_listed(
        &CrystalFamily::ALL,
        &[("anorthic", CrystalFamily::Triclinic)],
    );
    read_alike_and_listed(
        &LatticeSystem::ALL,
        &[("anorthic", LatticeSystem::Triclinic)],
    );
    read_alike_and_listed(&PlaneCrystalSystem::ALL, &[]);
    read_alike_and_listed(
        &PlaneCrystalFamily::ALL,
        &[
            ("monoclinic", PlaneCrystalFamily::Oblique),
            ("orthorhombic", PlaneCrystalFamily::Rectangular),
            ("tetragonal", PlaneCrystalFamily::Square),
        ],
    );
    read_alike_and_listed(&PlaneLatticeSystem::ALL, &[]);
    read_alike_and_listed(&AxialSystem::ALL, &[]);
}

#[test]
fn the_kinds_of_operations_and_of_symmetry_elements_are_read_alike() {
    read_alike_and_listed(
        &OperationKind::ALL,
        &[
            ("identity operation", OperationKind::Identity),
            ("reflection through a plane", OperationKind::Reflection),
        ],
    );
    read_alike_and_listed(
        &AffineOperationKind::ALL,
        &[
            ("identity operation", AffineOperationKind::Identity),
            (
                "reflection through a plane",
                AffineOperationKind::Reflection,
            ),
        ],
    );
    read_alike_and_listed(&Sense::ALL, &[]);
    read_alike_and_listed(
        &SymmetryElementKind::ALL,
        &[
            ("mirror plane", SymmetryElementKind::Mirror),
            ("glide line", SymmetryElementKind::Glide),
            ("rotation axis", SymmetryElementKind::Rotation),
            ("screw axis", SymmetryElementKind::Screw),
            ("centre of symmetry", SymmetryElementKind::Centre),
        ],
    );
}

#[test]
fn the_cells_and_their_choices_are_read_alike() {
    read_alike_and_listed(&UniqueAxis::ALL, &[]);
    read_alike_and_listed(&CellChoice::ALL, &[]);
    read_alike_and_listed(&RhombohedralSetting::ALL, &[]);
    read_alike_and_listed(&TripleHexagonalCell::ALL, &[]);
    read_alike_and_listed(&PrimitiveTetragonalCell::ALL, &[]);
    read_alike_and_listed(&BodyCentredTetragonalCell::ALL, &[]);
    read_alike_and_listed(&HexagonalCell::ALL, &[]);
    read_alike_and_listed(&CentredCubicCell::ALL, &[]);
}

#[test]
fn the_parameters_of_a_cell_are_read_alike_and_listed_with_the_names_of_their_letters() {
    read_alike(
        &CellParameter::ALL,
        &[
            ("alpha", CellParameter::Alpha),
            ("beta", CellParameter::Beta),
            ("gamma", CellParameter::Gamma),
        ],
    );
    read_alike(
        &CellAngle::ALL,
        &[
            ("alpha", CellAngle::Alpha),
            ("beta", CellAngle::Beta),
            ("gamma", CellAngle::Gamma),
        ],
    );
    let angles = ["α (alpha)", "β (beta)", "γ (gamma)"];
    assert_eq!(listed::<CellAngle>(), angles);
    assert_eq!(
        listed::<CellParameter>(),
        [["a", "b", "c"], angles].concat()
    );
}

#[test]
fn the_names_of_tensors_are_read_alike() {
    read_alike_and_listed(&TensorKind::ALL, &[]);
    read_alike_and_listed(&TimeParity::ALL, &[]);
    read_alike_and_listed(&IntrinsicSymmetry::ALL, &[]);
    read_alike_and_listed(&TensorProperty::ALL, &[]);
    read_alike_and_listed(&MagneticTensorProperty::ALL, &[]);
}

/// The names of a cell of a table that lists several (`Sphenoid, dome, or dihedron`), as printed.
fn printed_names(cell: &str) -> Vec<String> {
    cell.replace(", or ", " or ")
        .replace(", ", " or ")
        .split(" or ")
        .map(str::to_string)
        .collect()
}

#[test]
fn the_types_of_crystal_forms_are_written_and_read_as_print_names_them() {
    // Space: the first printed name of each type is the one written, all of them are read.
    let file = common::read("references/itc/vol-a-table-3.2.1.3-crystal-forms.md");
    let rows = Document::parse(&file).tables().unwrap().remove(0).rows;
    assert_eq!(rows.len(), CrystalFormType::ALL.len());
    let printed: Vec<(String, CrystalFormType)> = rows
        .iter()
        .zip(CrystalFormType::ALL)
        .flat_map(|(row, t)| {
            let names = printed_names(&row[1]);
            assert_eq!(t.to_string(), names[0].to_lowercase());
            names.into_iter().map(move |name| (name, t))
        })
        .collect();
    let printed: Vec<(&str, CrystalFormType)> = printed
        .iter()
        .map(|(name, t)| (name.as_str(), *t))
        .collect();
    read_alike(&CrystalFormType::ALL, &printed);
    // The one name of Table 3.2.3.2 (p. 767) that Table 3.2.1.3 lacks, only read.
    let third = "pentagon-icositetrahedron";
    let t = CrystalFormType::PentagonTrioctahedron;
    read_alike(&CrystalFormType::ALL, &[(third, t)]);
    assert!(!t.names().contains(&third));
    // A name of two words, and one with the hyphen of print.
    assert_eq!(
        CrystalFormType::TetragonalPrism.to_string(),
        "tetragonal prism"
    );
    assert_eq!(
        CrystalFormType::RhombDodecahedron.to_string(),
        "rhomb-dodecahedron"
    );

    // The plane, whose names `plane_point_forms_reference.rs` compares with print, and the line,
    // for which print has none.
    read_alike_and_listed(&PlaneCrystalFormType::ALL, &[]);
    read_alike_and_listed(&LineCrystalFormType::ALL, &[]);
}

#[test]
fn a_symbol_is_read_as_its_characters_are_meant() {
    /// Every symbol is read back, with white space around it, and listed by the error.
    fn read_back<T: Name>(all: &[T]) {
        for &member in all {
            assert_eq!(member.to_string().parse::<T>(), Ok(member));
            assert_eq!(format!("\t{member} ").parse::<T>(), Ok(member));
        }
        let symbols: Vec<String> = all.iter().map(ToString::to_string).collect();
        assert_eq!(listed::<T>(), symbols);
    }

    // The case of a lattice letter tells a lattice of space from one of the plane.
    read_back(&BravaisLattice::ALL);
    read_back(&PlaneBravaisLattice::ALL);
    for l in BravaisLattice::ALL {
        assert!(l.to_string().parse::<PlaneBravaisLattice>().is_err());
        assert!(
            l.to_string()
                .to_lowercase()
                .parse::<BravaisLattice>()
                .is_err()
        );
    }
    for l in PlaneBravaisLattice::ALL {
        assert!(l.to_string().parse::<BravaisLattice>().is_err());
        assert!(
            l.to_string()
                .to_uppercase()
                .parse::<PlaneBravaisLattice>()
                .is_err()
        );
    }

    // The `-` of an orthorhombic setting is a sign.
    read_back(&OrthorhombicSetting::ALL);
    for s in OrthorhombicSetting::ALL {
        assert_eq!(s.to_string().to_uppercase().parse(), Ok(s));
        let unsigned = s.to_string().replace('-', " ");
        if unsigned != s.to_string() {
            assert!(unsigned.parse::<OrthorhombicSetting>().is_err());
        }
    }

    // A formula and the symbols of point groups: white space anywhere, characters as written.
    read_back(&HhlCondition::ALL);
    assert_eq!("| h | < | l |".parse(), Ok(HhlCondition::HSmaller));
    assert!("|H|<|L|".parse::<HhlCondition>().is_err());
    for group in [Eigensymmetry::Cone, Eigensymmetry::Cylinder]
        .into_iter()
        .chain(CrystalClass::ALL.iter().copied().map(Eigensymmetry::Class))
    {
        assert_eq!(group.to_string().parse(), Ok(group));
    }
    assert_eq!("∞ / m m".parse(), Ok(Eigensymmetry::Cylinder));
    assert!(" 6m2".parse::<Eigensymmetry>().is_err());
}

#[test]
fn the_qualifier_of_a_setting_is_read_as_a_name() {
    let setting = "3 2, rhombohedral axes".parse::<Setting<CrystalClass>>();
    assert!(setting.is_ok());
    for qualifier in spellings("rhombohedral axes") {
        assert_eq!(format!("3 2,{qualifier}").parse(), setting, "{qualifier:?}");
    }
    let setting = "2, unique axis c".parse::<Setting<CrystalClass>>();
    assert!(setting.is_ok());
    for qualifier in spellings("unique axis c") {
        assert_eq!(format!("2,{qualifier}").parse(), setting, "{qualifier:?}");
    }
    assert!(
        "2, unique axis -c"
            .parse::<Setting<CrystalClass>>()
            .is_err()
    );
}

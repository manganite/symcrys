//! The crystal forms are ITA's: the names, numbers of faces and eigensymmetries of the 47 kinds
//! (ITA 2016 Table 3.2.1.3, pp. 724–726); for every setting ITA 2016 Table 3.2.3.2 (pp. 745–769)
//! prints, the face forms of each position in printed order, basic and limiting, with their kinds,
//! first faces and conditions, and the face symmetry of each, the operations that fix its printed
//! first face, as many as the order of the group over the printed multiplicity of its position;
//! and for every kind the point groups that generate it, with the face
//! symmetries of its positions, as basic or limiting form (Table 3.2.1.3, column 6), two printed
//! errata corrected.

mod common;

use std::collections::BTreeSet;

use common::markdown::Document;
use symcrys::crystal_classes::{CrystalClass, CrystalFormType, Eigensymmetry};
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::{Hkl, Setting, SettingQuery, SymbolicIndices};

/// An entry of Table 3.2.3.2: the short symbol and the axes.
type Entry = (String, String);

fn setting(short: &str, axes: &str) -> Setting<CrystalClass> {
    let class = || short.parse::<CrystalClass>().unwrap();
    match axes {
        "rhombohedral axes" | "rhombohedral" => class()
            .setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral))
            .unwrap(),
        "unique axis c" => class()
            .setting_with(SettingQuery::new().unique_axis(UniqueAxis::C))
            .unwrap(),
        _ => short.parse().unwrap(),
    }
}

/// The names of a printed name: `Sphenoid, dome, or dihedron` gives sphenoid, dome, dihedron.
fn names(printed: &str) -> Vec<String> {
    printed
        .to_lowercase()
        .split(", or ")
        .flat_map(|x| x.split(" or "))
        .flat_map(|x| x.split(", "))
        .map(str::to_string)
        .collect()
}

/// The kind whose names hold the first of a printed name.
fn kind(printed: &str) -> CrystalFormType {
    let first = names(printed).remove(0);
    let found: Vec<CrystalFormType> = CrystalFormType::ALL
        .iter()
        .copied()
        .filter(|t| t.names().contains(&first.as_str()))
        .collect();
    assert_eq!(found.len(), 1, "{printed}");
    found[0]
}

fn tables() -> Vec<Vec<Vec<String>>> {
    Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.1.3-crystal-forms.md",
    ))
    .tables()
    .unwrap()
    .into_iter()
    .map(|t| t.rows)
    .collect()
}

#[test]
fn every_kind_has_its_printed_names_faces_and_eigensymmetry() {
    let rows = tables().remove(0);
    // The rows of the transcription, a count of the file, not a printed number.
    assert_eq!(rows.len(), 47);
    for (row, t) in rows.iter().zip(CrystalFormType::ALL) {
        assert_eq!(t.names(), names(&row[1]), "{}", row[0]);
        assert_eq!(t.faces().to_string(), row[2], "{}", row[0]);
        assert_eq!(t.eigensymmetry(), row[3].parse::<Eigensymmetry>().unwrap());
    }
}

#[test]
fn every_printed_setting_has_the_printed_face_forms() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-face-forms.md",
    ));
    let rows = doc.tables().unwrap().remove(0).rows;
    let mut entries: Vec<(Entry, Vec<Vec<String>>)> = Vec::new();
    for row in rows {
        let id = (row[0].clone(), row[1].clone());
        match entries.last_mut() {
            Some((last, list)) if *last == id => list.push(row),
            _ => entries.push((id, vec![row])),
        }
    }
    // The entries of the transcription, a count of the file, not a printed number.
    assert_eq!(entries.len(), 45);
    for ((short, axes), printed) in entries {
        let forms = setting(&short, &axes).crystal_forms();
        assert_eq!(forms.len(), printed.len(), "{short} {axes}");
        for (f, row) in forms.iter().zip(&printed) {
            let what = format!("{short} {axes} {} {}", row[3], row[5]);
            assert_eq!(f.letter().to_string(), row[3], "{what}");
            assert_eq!(f.is_basic(), row[4] == "basic", "{what}");
            assert_eq!(f.form_type(), kind(&row[5]), "{what}");
            // Every name of the row, of which `names` lists all but one, is read as the type.
            for name in names(&row[5]) {
                assert_eq!(name.parse(), Ok(f.form_type()), "{what}: {name}");
            }
            assert_eq!(f.miller_indices().to_string(), row[6], "{what}");
            let condition = f
                .form_type()
                .hhl_condition()
                .map(|c| c.to_string())
                .unwrap_or_default();
            let printed = row[7].replace("abs(h)", "|h|").replace("abs(l)", "|l|");
            assert_eq!(condition, printed, "{what}");
        }
    }
}

/// The values of the letters h, k, l at which a printed face is read as a face of its kind: no
/// two of them equal in magnitude and none zero, so that the face has no symmetry its letters do
/// not state.
const GENERAL_VALUES: [i64; 3] = [7, 3, 2];

/// The face symmetry of every printed form is that of its printed first face: the operations W of
/// the setting with h·W = h, the face read at [`GENERAL_VALUES`], as many as the order of the
/// group over the multiplicity Table 3.2.3.2 prints for its position.
#[test]
fn every_printed_form_has_the_face_symmetry_of_its_printed_first_face() {
    let forms = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-face-forms.md",
    ))
    .tables()
    .unwrap()
    .remove(0)
    .rows;
    let positions = common::point_positions::positions();
    let mut compared = 0;
    let mut current: Option<(Entry, Setting<CrystalClass>, usize)> = None;
    for row in &forms {
        let id = (row[0].clone(), row[1].clone());
        let (s, index) = match &mut current {
            Some((last, s, index)) if *last == id => {
                *index += 1;
                (*s, *index)
            }
            _ => {
                let s = setting(&row[0], &row[1]);
                current = Some((id, s, 0));
                (s, 0)
            }
        };
        let what = format!("{} {} {} {}", row[0], row[1], row[3], row[5]);
        let printed_multiplicity: usize = positions
            .iter()
            .find(|p| p.short == row[0] && p.axes == row[1] && p.letter == row[3])
            .unwrap_or_else(|| panic!("{what}: a printed position"))
            .multiplicity
            .parse()
            .unwrap();
        let face = row[6]
            .parse::<SymbolicIndices<3>>()
            .unwrap()
            .substitute(Hkl(GENERAL_VALUES))
            .unwrap()
            .0;
        let fixing: Vec<usize> = s
            .operations()
            .iter()
            .enumerate()
            .filter(|(_, op)| {
                let w = op.linear_part().rows();
                (0..3).all(|j| (0..3).map(|i| face[i] * w[i][j]).sum::<i64>() == face[j])
            })
            .map(|(i, _)| i)
            .collect();
        assert_eq!(
            fixing.len() * printed_multiplicity,
            s.operations().len(),
            "{what}"
        );
        let form = &s.crystal_forms()[index];
        assert_eq!(form.miller_indices().to_string(), row[6], "{what}");
        assert_eq!(form.face_symmetry_operations(), fixing, "{what}");
        compared += 1;
    }
    assert_eq!(compared, forms.len());
}

/// A face with the printed indices of a form, its letters at [`GENERAL_VALUES`] or, for the
/// condition |h| < |l|, at these values in the opposite order, makes the printed form, and so does
/// every face equivalent to it.
#[test]
fn every_printed_face_makes_its_printed_form() {
    let rows = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-face-forms.md",
    ))
    .tables()
    .unwrap()
    .remove(0)
    .rows;
    for row in &rows {
        let what = format!("{} {} {} {} {}", row[0], row[1], row[3], row[5], row[6]);
        let s = setting(&row[0], &row[1]);
        let mut values = GENERAL_VALUES;
        match row[7].as_str() {
            "" | "abs(h)>abs(l)" => {}
            "abs(h)<abs(l)" => values.reverse(),
            condition => panic!("{what}: {condition}"),
        }
        let face = row[6]
            .parse::<SymbolicIndices<3>>()
            .unwrap()
            .substitute(Hkl(values))
            .unwrap();
        for entry in s.orbit(face).unwrap() {
            let form = s.crystal_form(entry.image).unwrap();
            assert_eq!(form.letter().to_string(), row[3], "{what} {}", entry.image);
            assert_eq!(form.is_basic(), row[4] == "basic", "{what} {}", entry.image);
            assert_eq!(form.form_type(), kind(&row[5]), "{what} {}", entry.image);
            assert_eq!(form.miller_indices().to_string(), row[6], "{what}");
        }
    }
}

/// A printed face symmetry and a computed site symmetry agree: as printed where print orients
/// it, without the dots where print leaves them out (`3` for `3..`).
fn agree(printed: &str, computed: &str) -> bool {
    printed == computed || (!printed.contains('.') && computed.replace('.', "") == printed)
}

#[test]
fn every_kind_is_generated_by_the_printed_point_groups() {
    type Occurrence = (CrystalFormType, Setting<CrystalClass>, bool);
    let mut printed: Vec<(Occurrence, String)> = Vec::new();
    for row in tables().remove(1) {
        let t = CrystalFormType::ALL[row[0].parse::<usize>().unwrap() - 1];
        let s = setting(&row[1], &row[2]);
        // A class printed without orientation (`3m` for the pedion, not `3m1`) stands for each
        // of its settings.
        let settings = if row[2].is_empty() && s.symbol() != row[1] {
            s.key().settings().to_vec()
        } else {
            vec![s]
        };
        let mut basic = row[4] == "basic";
        let mut symmetries = row[3].clone();
        // Errata of the table (see the transcription): No. 14 `.m` for `..m`, No. 31 `6/m(1)`
        // in normal type for bold.
        if row[0] == "14" && row[1] == "4/mmm" {
            symmetries = symmetries.replace(".m,", "..m,");
        }
        if row[0] == "31" && row[1] == "6/m" {
            basic = true;
        }
        for fs in symmetries.split(", ") {
            for &s in &settings {
                printed.push(((t, s, basic), fs.to_string()));
            }
        }
    }
    let settings: BTreeSet<(CrystalClass, usize)> = printed
        .iter()
        .map(|((_, s, _), _)| (s.key(), s.number()))
        .collect();
    let mut computed: Vec<(Occurrence, String)> = Vec::new();
    for &(class, number) in &settings {
        let s = class.setting(number).unwrap();
        for f in s.crystal_forms() {
            let entry = (
                (f.form_type(), s, f.is_basic()),
                f.face_symmetry_symbol().to_string(),
            );
            if !computed.contains(&entry) {
                computed.push(entry);
            }
        }
    }
    for (occurrence, fs) in &printed {
        assert!(
            computed
                .iter()
                .any(|(o, c)| o == occurrence && agree(fs, c)),
            "printed, not computed: {occurrence:?} ({fs})"
        );
    }
    for (occurrence, c) in &computed {
        assert!(
            printed
                .iter()
                .any(|(o, fs)| o == occurrence && agree(fs, c)),
            "computed, not printed: {occurrence:?} ({c})"
        );
    }
}

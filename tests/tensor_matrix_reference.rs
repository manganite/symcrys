//! The tensor forms printed as matrices of named coefficients are those of print: R. E. Newnham,
//! _Properties of Materials_ (2005), read from `references/newnham/`: for the crystal classes the
//! pyroelectric vector (Table 8.1, p. 53), the dielectric constant (Table 9.1, p. 64), the
//! piezoelectric matrix `d_ij` (Table 12.2, pp. 91–92), the elastic stiffnesses `c_ij` (Table
//! 13.1, pp. 108–109) and the gyration tensor (Table 30.1, p. 330); for the magnetic point groups
//! the pyromagnetic vector (Table 14.3, p. 133), the magnetoelectric tensor (Table 14.4, p. 140)
//! and the piezomagnetic matrix (Table 14.5, pp. 144–145). The properties of the acentric classes
//! (Table 30.2, p. 332) are compared in `tensor_reference.rs`.
//!
//! A printed matrix is read as the space of the tensors it describes, one spanning tensor per named
//! coefficient, each component the printed entry of its cell times the factor that relates the cell
//! to the component: none for `c_ij` ("no factors of two or four", § 13.1, p. 105), ½ for the
//! columns 4–6 of `d_ij` (`d_122 = ½d_16`, § 12.1–12.2) and of the piezomagnetic matrix, which is
//! "similar in form to the 3 × 6 piezoelectric matrix" (p. 143). The form of the crate must span
//! that space and have one parameter per printed coefficient, so that the cells that vanish, the
//! links, their signs and their factors (`-2d22`, `½(c11 − c12)`) are those of print.
//!
//! The axes are those of Newnham § 4.3 (p. 26) with the secondary elements of his Table 4.2
//! (p. 25), the ITC standard settings; a magnetic group carries its orientation in its symbol. The
//! Curie (limiting) groups are not compared.

mod common;

use std::collections::BTreeSet;
use std::fmt::Debug;

use common::forms::{Element, has_element, same_space};
use common::keys;
use common::markdown::{Document, Table};
use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{
    CatalogueKey, IntrinsicSymmetry, MagneticTensorProperty, Setting, TensorKind, TensorProperty,
    TensorRank, TensorSpec,
};

const PIEZOELECTRIC: &str = "references/newnham/tables-12.2-30.1-30.2.md";
const MATRICES: &str = "references/newnham/tables-8.1-9.1-13.1-14.3-14.4-14.5.md";

// --- Printed matrices ----------------------------------------------------------------------------

/// A printed entry as a linear combination of named coefficients: `0`, `d14`, `-d15`, `-2d22`,
/// `1/2(c11-c12)`.
fn entry(text: &str) -> Vec<(String, f64)> {
    let coefficient = |name: &str| {
        let b = name.as_bytes();
        let letters = b.iter().take_while(|c| c.is_ascii_alphabetic()).count();
        assert!(
            letters > 0 && letters < b.len() && b[letters..].iter().all(u8::is_ascii_digit),
            "unreadable entry: {text}"
        );
        name.to_string()
    };
    if text == "0" {
        return Vec::new();
    }
    if let Some(inner) = text
        .strip_prefix("1/2(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let (a, b) = inner
            .split_once('-')
            .unwrap_or_else(|| panic!("unreadable entry: {text}"));
        return vec![(coefficient(a), 0.5), (coefficient(b), -0.5)];
    }
    let (sign, rest) = match text.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, text),
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let factor = if digits == 0 {
        1.0
    } else {
        rest[..digits].parse::<f64>().unwrap()
    };
    vec![(coefficient(&rest[digits..]), sign * factor)]
}

/// A printed matrix: rows separated by `;`, entries by spaces.
fn matrix(text: &str) -> Vec<Vec<String>> {
    text.split(';')
        .map(|row| row.split_whitespace().map(str::to_string).collect())
        .collect()
}

/// How the cells of a printed matrix hold the components of the tensor.
#[derive(Debug, Clone, Copy)]
enum Layout {
    /// A vector, printed as a row or as a column: component i in cell i.
    Vector,
    /// A tensor of rank 2: component ij in row i, column j.
    Square,
    /// A tensor of rank 3 symmetric in its last two indices, 3 × 6: component ijk in row i and
    /// the Voigt column of jk, with the factor 2 of the columns 4–6 (`d_i4 = 2 d_i23`).
    ThreeBySix,
    /// A tensor of rank 4 with both index pairs symmetric, 6 × 6: component ijkl in the Voigt
    /// row of ij and the column of kl, without factors.
    SixBySix,
}

/// The Voigt index of a symmetric pair (0-based): 11, 22, 33, 23, 31, 12 are 0 … 5.
fn voigt(i: usize, j: usize) -> usize {
    if i == j { i } else { 6 - i - j }
}

impl Layout {
    fn rank(self) -> usize {
        match self {
            Self::Vector => 1,
            Self::Square => 2,
            Self::ThreeBySix => 3,
            Self::SixBySix => 4,
        }
    }

    /// The rows and columns of the printed matrix; a vector may be printed either way.
    fn shapes(self) -> &'static [(usize, usize)] {
        match self {
            Self::Vector => &[(3, 1), (1, 3)],
            Self::Square => &[(3, 3)],
            Self::ThreeBySix => &[(3, 6)],
            Self::SixBySix => &[(6, 6)],
        }
    }

    /// The cell (row-major index) of a component, by its indices, and the factor from the entry
    /// of the cell to the component.
    fn cell(self, indices: &[usize]) -> (usize, f64) {
        match (self, indices) {
            (Self::Vector, &[i]) => (i, 1.0),
            (Self::Square, &[i, j]) => (3 * i + j, 1.0),
            (Self::ThreeBySix, &[i, j, k]) => {
                let a = voigt(j, k);
                (6 * i + a, if a < 3 { 1.0 } else { 0.5 })
            }
            (Self::SixBySix, &[i, j, k, l]) => (6 * voigt(i, j) + voigt(k, l), 1.0),
            _ => unreachable!("indices of the rank of the layout"),
        }
    }
}

/// The tensors a printed matrix describes, one per named coefficient, over the 3ⁿ components in
/// the order of the crate (the first index varying slowest).
fn printed_space(cells: &[Vec<String>], layout: Layout, what: &str) -> Vec<Vec<f64>> {
    let shape = (cells.len(), cells[0].len());
    assert!(
        layout.shapes().contains(&shape) && cells.iter().all(|r| r.len() == shape.1),
        "{what}: a matrix of {} rows",
        cells.len()
    );
    let flat: Vec<Vec<(String, f64)>> = cells.iter().flatten().map(|e| entry(e)).collect();
    let names: BTreeSet<&String> = flat.iter().flatten().map(|(name, _)| name).collect();
    let n = layout.rank();
    let dim = 3usize.pow(u32::try_from(n).unwrap());
    names
        .into_iter()
        .map(|name| {
            (0..dim)
                .map(|c| {
                    let indices: Vec<usize> = (0..n)
                        .map(|k| (c / 3usize.pow(u32::try_from(n - 1 - k).unwrap())) % 3)
                        .collect();
                    let (cell, factor) = layout.cell(&indices);
                    flat[cell]
                        .iter()
                        .filter(|(other, _)| other == name)
                        .map(|(_, x)| factor * x)
                        .sum()
                })
                .collect()
        })
        .collect()
}

/// A row of a table: the printed groups, whether it stands for all groups not listed, its matrix
/// and its printed number of coefficients.
struct Row {
    groups: Vec<String>,
    others: bool,
    matrix: Vec<Vec<String>>,
    count: Option<usize>,
}

/// The number of coefficients as Table 9.1 writes it (`Six coefficients`) or as a number.
fn count(text: &str) -> Option<usize> {
    if text.is_empty() {
        return None;
    }
    let word = text.split(' ').next().unwrap();
    let n = match word {
        "One" => 1,
        "Two" => 2,
        "Three" => 3,
        "Four" => 4,
        "Six" => 6,
        _ => word
            .parse()
            .unwrap_or_else(|_| panic!("unreadable count: {text}")),
    };
    Some(n)
}

/// The table of a section, with its header.
fn table(doc: &Document, section: &str, header: &[&str]) -> Table {
    let table = doc
        .section(section)
        .unwrap_or_else(|| panic!("no section {section}"))
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(table.header, header, "{section}: the header");
    table
}

/// The rows of a table: the groups in the column `groups`, the matrix in `matrix_column`, the
/// count in `count_column` where the table has one. The Curie groups (`∞…`) are left out.
fn rows(
    table: &Table,
    groups: usize,
    matrix_column: usize,
    count_column: Option<usize>,
) -> Vec<Row> {
    table
        .rows
        .iter()
        .map(|r| {
            let others = r[groups].starts_with("All other") || r[groups] == "Other magnetic groups";
            Row {
                groups: if others {
                    Vec::new()
                } else {
                    r[groups]
                        .split(", ")
                        .filter(|g| !g.contains('∞'))
                        .map(str::to_string)
                        .collect()
                },
                others,
                matrix: matrix(&r[matrix_column]),
                count: count_column.and_then(|c| count(&r[c])),
            }
        })
        .collect()
}

/// A group symbol as Newnham writes it, with the overbar of the cubic 3 that he leaves out (`m3`,
/// `m'3m'`, head note of the transcription): `m3` is m-3, `m'3m'` is m'-3m', which the crate reads
/// as m'-3'm' (m = -1·2 with the 2 of 23 unprimed, so that m′ makes -1, and -3 = -1·3, primed).
fn newnham_symbol(printed: &str) -> String {
    let mut out = String::new();
    for c in printed.chars() {
        if c == '3' && (out.ends_with('m') || out.ends_with("m'")) {
            out.push('-');
        }
        out.push(c);
    }
    out
}

/// The basis of a form, its rows over the components.
type Basis = Vec<Vec<f64>>;

/// Compares each row of a table with the forms of its groups, and the groups not listed with the
/// zero form where the table says that all others vanish; the groups listed, each once.
fn check_rows<K: Copy + Ord + Debug>(
    rows: &[Row],
    layout: Layout,
    all: &[K],
    form: &dyn Fn(&str) -> (K, Basis),
    zero_form: &dyn Fn(K) -> Basis,
    others_vanish: bool,
    what: &str,
) -> BTreeSet<K> {
    let dim = 3usize.pow(u32::try_from(layout.rank()).unwrap());
    let mut listed = BTreeSet::new();
    let mut others_row = false;
    for row in rows {
        let printed = printed_space(&row.matrix, layout, what);
        if let Some(n) = row.count {
            assert_eq!(
                printed.len(),
                n,
                "{what} {:?}: the printed count",
                row.groups
            );
        }
        if row.others {
            assert!(printed.is_empty(), "{what}: the row of all others");
            others_row = true;
            continue;
        }
        for g in &row.groups {
            let (key, basis) = form(g);
            assert!(listed.insert(key), "{what}: {g} in two rows");
            assert_eq!(
                basis.len(),
                printed.len(),
                "{what} {g}: independent coefficients"
            );
            assert!(
                same_space(&basis, &printed, dim),
                "{what} {g}: the form in the printed orientation"
            );
        }
    }
    if others_row || others_vanish {
        for &key in all.iter().filter(|k| !listed.contains(k)) {
            assert!(
                zero_form(key).is_empty(),
                "{what} {key:?}: a form that does not vanish"
            );
        }
    } else {
        assert_eq!(listed.len(), all.len(), "{what}: every group is listed");
    }
    listed
}

fn basis(rows: &[Box<[f64]>]) -> Basis {
    rows.iter().map(|r| r.to_vec()).collect()
}

// --- The crystal classes -------------------------------------------------------------------------

/// A crystal class as Newnham writes it, in his axes, the ITC standard setting.
fn class_setting(printed: &str) -> Setting<CrystalClass> {
    keys::class(&newnham_symbol(printed))
        .unwrap_or_else(|| panic!("Newnham: not a class: {printed}"))
        .standard_setting()
}

fn check_classes(
    rows: &[Row],
    layout: Layout,
    spec: TensorSpec,
    others_vanish: bool,
    what: &str,
) -> usize {
    let form = |g: &str| {
        let s = class_setting(g);
        (s.key(), basis(s.tensor_form(spec).basis()))
    };
    let zero = |c: CrystalClass| basis(c.standard_setting().tensor_form(spec).basis());
    check_rows(
        rows,
        layout,
        CrystalClass::ALL,
        &form,
        &zero,
        others_vanish,
        what,
    )
    .len()
}

/// A printed axis of Table 4.2 as a Cartesian direction: `Zk` the axis k of the property axes,
/// `[uvw]` the direction of the cubic lattice, whose property axes are along a, b, c.
fn property_axis(text: &str) -> [f64; 3] {
    if let Some(k) = text.strip_prefix('Z') {
        let k: usize = k.parse().unwrap();
        return std::array::from_fn(|i| if i + 1 == k { 1.0 } else { 0.0 });
    }
    let digits = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("an axis Zk or [uvw]: {text}"));
    let v: Vec<f64> = digits
        .chars()
        .map(|c| f64::from(c.to_digit(10).unwrap()))
        .collect();
    v.try_into().unwrap()
}

/// Newnham Table 4.2 (p. 25), `references/newnham/table-4.2.md`: the standard setting of every
/// class holds the printed elements along the printed property axes of § 4.3 (p. 26), the axes
/// of the matrices of the other tables: Newnham's axes are the standard settings of the crate.
#[test]
fn newnhams_axes_are_the_standard_settings() {
    let doc = Document::parse(&common::read("references/newnham/table-4.2.md"));
    let table = doc.tables().unwrap().remove(0);
    assert_eq!(table.header, ["Crystal class", "Symmetry elements"]);
    let mut classes = BTreeSet::new();
    for row in &table.rows {
        let s = class_setting(&row[0]);
        assert!(classes.insert(s.key()), "{}: twice", row[0]);
        for element in row[1].split(", ") {
            let (symbol, axis) = match element.split_once(" ∥ ") {
                Some((symbol, axis)) => (symbol, Some(property_axis(axis))),
                None => match element.split_once(" ⊥ ") {
                    Some(("m", axis)) => ("m", Some(property_axis(axis))),
                    Some(_) => panic!("{}: a plane normal to an axis is a mirror", row[0]),
                    None => (element, None),
                },
            };
            assert!(
                has_element(s, Element::parse(symbol), axis),
                "{}: {element}",
                row[0]
            );
        }
    }
    assert_eq!(classes.len(), CrystalClass::ALL.len());
}

/// Newnham Table 8.1 (p. 53): the pyroelectric vector of the ten pyroelectric classes has the
/// printed form; "all others are zero".
#[test]
fn the_pyroelectric_vector_has_the_printed_forms() {
    let doc = Document::parse(&common::read(MATRICES));
    let table = table(&doc, "Table 8.1", &["Point groups", "Matrix"]);
    let rows = rows(&table, 0, 1, None);
    let spec = TensorProperty::Pyroelectric.spec();
    assert_eq!(
        check_classes(&rows, Layout::Vector, spec, true, "Table 8.1"),
        10
    );
}

/// Newnham Table 9.1 (p. 64): the dielectric constant `K_ij`, symmetric, of every class has the
/// printed form and the printed number of coefficients.
#[test]
fn the_dielectric_constant_has_the_printed_forms() {
    let doc = Document::parse(&common::read(MATRICES));
    let table = table(
        &doc,
        "Table 9.1",
        &["Crystals", "Point groups", "Matrix", "Count"],
    );
    let rows = rows(&table, 1, 2, Some(3));
    let spec = TensorSpec::new(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricFirstPair,
    )
    .unwrap();
    assert_eq!(
        check_classes(&rows, Layout::Square, spec, false, "Table 9.1"),
        32
    );
}

/// Newnham Table 12.2 (pp. 91–92) with its erratum of −4 (see the transcription): every class has
/// the printed piezoelectric matrix `d_ij`, `d_i4 = 2 d_i23`, and the printed number of
/// coefficients.
#[test]
fn the_piezoelectric_matrix_has_the_printed_forms() {
    let doc = Document::parse(&common::read(PIEZOELECTRIC));
    let table = table(&doc, "Table 12.2", &["Point groups", "Matrix", "Count"]);
    let mut rows = rows(&table, 0, 1, Some(2));
    // The errata: the row of the group holds the printed cells, which are read as corrected.
    let errata = doc.section("Errata").unwrap().tables().unwrap().remove(0);
    assert_eq!(errata.header, ["Group", "Row", "As printed", "Read as"]);
    for e in &errata.rows {
        let row = rows
            .iter_mut()
            .find(|r| r.groups == [e[0].clone()])
            .unwrap_or_else(|| panic!("Table 12.2: no row of {} alone", e[0]));
        if e[1] == "count" {
            assert_eq!(row.count, count(&e[2]), "{}", e[0]);
            row.count = count(&e[3]);
        } else {
            let k: usize = e[1].parse::<usize>().unwrap() - 1;
            assert_eq!(row.matrix[k], matrix(&e[2])[0], "{}", e[0]);
            row.matrix[k] = matrix(&e[3]).remove(0);
        }
    }
    assert_eq!(errata.rows.len(), 2);
    let spec = TensorProperty::Piezoelectric.spec();
    assert_eq!(
        check_classes(&rows, Layout::ThreeBySix, spec, false, "Table 12.2"),
        32
    );
}

/// Newnham Table 13.1 (pp. 108–109): every class has the printed matrix of elastic stiffnesses
/// `c_ij`, without factors (`c_66 = c_1212`), ½(c11 − c12) included.
#[test]
fn the_elastic_stiffnesses_have_the_printed_forms() {
    let doc = Document::parse(&common::read(MATRICES));
    let table = table(&doc, "Table 13.1", &["System", "Point groups", "Matrix"]);
    let rows = rows(&table, 1, 2, None);
    let spec = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricPairsExchangeable,
    )
    .unwrap();
    assert_eq!(
        check_classes(&rows, Layout::SixBySix, spec, false, "Table 13.1"),
        32
    );
}

/// Newnham Table 30.1 (p. 330): the gyration tensor `g_ij`, symmetric and axial, has the printed
/// form in the 15 classes listed, and vanishes in "all others".
#[test]
fn the_gyration_tensor_has_the_printed_forms() {
    let doc = Document::parse(&common::read(PIEZOELECTRIC));
    let table = table(&doc, "Table 30.1", &["Point groups", "Matrix"]);
    let rows = rows(&table, 0, 1, None);
    let spec = TensorProperty::Gyrotropic.spec();
    assert_eq!(
        check_classes(&rows, Layout::Square, spec, false, "Table 30.1"),
        15
    );
}

// --- The magnetic point groups -------------------------------------------------------------------

/// The 90 magnetic point groups of Newnham's tables: those without time reversal as an element of
/// their own.
fn magnetic_groups() -> Vec<MagneticPointGroup> {
    let groups: Vec<MagneticPointGroup> = MagneticPointGroup::ALL
        .iter()
        .copied()
        .filter(|g| !matches!(g, MagneticPointGroup::Grey(_)))
        .collect();
    assert_eq!(groups.len(), 90);
    groups
}

/// The errata of a table of the magnetic groups: printed symbol, symbol read; each printed symbol
/// must occur in the table.
fn errata(doc: &Document, table_name: &str) -> Vec<(String, String)> {
    let errata = doc.section("Errata").unwrap().tables().unwrap().remove(0);
    assert_eq!(errata.header, ["Table", "Printed", "Read as"]);
    assert!(
        errata.rows.iter().all(|r| r[0] == "14.4" || r[0] == "14.5"),
        "every erratum is one of a table compared here"
    );
    errata
        .rows
        .iter()
        .filter(|r| r[0] == table_name)
        .map(|r| (r[1].clone(), r[2].clone()))
        .collect()
}

/// Compares a table of the magnetic groups, its errata applied; the number of groups listed.
fn check_magnetic(
    section: &str,
    header: &[&str],
    layout: Layout,
    property: MagneticTensorProperty,
) -> usize {
    let doc = Document::parse(&common::read(MATRICES));
    let table = table(&doc, section, header);
    let mut rows = rows(&table, 0, 1, None);
    let name = section.strip_prefix("Table ").unwrap();
    for (printed, read) in errata(&doc, name) {
        let found: Vec<&mut String> = rows
            .iter_mut()
            .flat_map(|r| r.groups.iter_mut())
            .filter(|g| **g == printed)
            .collect();
        assert_eq!(found.len(), 1, "{section}: the erratum {printed}");
        for g in found {
            *g = read.clone();
        }
    }
    let spec = property.spec();
    let form = |g: &str| {
        let s: Setting<MagneticPointGroup> = newnham_symbol(g)
            .parse()
            .unwrap_or_else(|e| panic!("{section}: {g}: {e}"));
        (s.key(), basis(s.tensor_form(spec).basis()))
    };
    let zero = |g: MagneticPointGroup| basis(g.standard_setting().tensor_form(spec).basis());
    check_rows(
        &rows,
        layout,
        &magnetic_groups(),
        &form,
        &zero,
        false,
        section,
    )
    .len()
}

/// Newnham Table 14.3 (p. 133), "The 31 pyromagnetic point groups": the spontaneous
/// magnetization, an axial time-odd vector, has the printed form in each of them, and vanishes in
/// "all others".
#[test]
fn the_pyromagnetic_vector_has_the_printed_forms() {
    let listed = check_magnetic(
        "Table 14.3",
        &["Magnetic point groups", "Pyromagnetic matrix"],
        Layout::Vector,
        MagneticTensorProperty::Ferromagnetic,
    );
    assert_eq!(
        listed,
        common::printed_number(
            "references/newnham/tables-8.1-9.1-13.1-14.3-14.4-14.5.md",
            "Pyromagnetic groups"
        )
    );
}

/// Newnham Table 14.4 (p. 140) with its errata (see the transcription): the magnetoelectric tensor
/// has the printed form in each group listed, in the orientation its symbol names, and vanishes in
/// the "other magnetic groups"; "Only 58 of the 90 magnetic point groups are magnetoelectric"
/// (p. 139).
#[test]
fn the_magnetoelectric_tensor_has_the_printed_forms() {
    let listed = check_magnetic(
        "Table 14.4",
        &["Magnetic groups", "Matrix"],
        Layout::Square,
        MagneticTensorProperty::Magnetoelectric,
    );
    assert_eq!(
        listed,
        common::printed_number(
            "references/newnham/tables-8.1-9.1-13.1-14.3-14.4-14.5.md",
            "Magnetoelectric groups"
        )
    );
}

/// Newnham Table 14.5 (pp. 144–145) with its errata (see the transcription): the piezomagnetic
/// matrix, with the factors of d (`Q_i4 = 2 Q_i23`), has the printed form in each group listed, in
/// the orientation its symbol names, and vanishes in "all other magnetic groups"; "Of the 90
/// magnetic groups 66 are piezomagnetic" (p. 144).
#[test]
fn the_piezomagnetic_matrix_has_the_printed_forms() {
    let listed = check_magnetic(
        "Table 14.5",
        &["Magnetic groups", "Matrix"],
        Layout::ThreeBySix,
        MagneticTensorProperty::Piezomagnetic,
    );
    assert_eq!(
        listed,
        common::printed_number(
            "references/newnham/tables-8.1-9.1-13.1-14.3-14.4-14.5.md",
            "Piezomagnetic groups"
        )
    );
}

/// The printed entries are read as linear combinations of their coefficients, and a printed
/// vector as a row or a column.
#[test]
fn printed_entries_are_read_with_their_signs_and_factors() {
    assert_eq!(entry("0"), []);
    assert_eq!(entry("d14"), [("d14".to_string(), 1.0)]);
    assert_eq!(entry("-2d22"), [("d22".to_string(), -2.0)]);
    assert_eq!(
        entry("1/2(c11-c12)"),
        [("c11".to_string(), 0.5), ("c12".to_string(), -0.5)]
    );
    let row = printed_space(&matrix("Q1 0 Q3"), Layout::Vector, "row");
    let column = printed_space(&matrix("Q1; 0; Q3"), Layout::Vector, "column");
    assert_eq!(row, column);
    assert_eq!(row, [vec![1.0, 0.0, 0.0], vec![0.0, 0.0, 1.0]]);
    // d_16 = 2 d_112 = 2 d_121.
    let d = printed_space(
        &matrix("0 0 0 0 0 d16; 0 0 0 0 0 0; 0 0 0 0 0 0"),
        Layout::ThreeBySix,
        "d",
    );
    let mut want = vec![0.0; 27];
    want[1] = 0.5;
    want[3] = 0.5;
    assert_eq!(d, [want]);
    assert_eq!(newnham_symbol("m'3m'"), "m'-3m'");
    let key = |s: &str| s.parse::<Setting<MagneticPointGroup>>().unwrap().key();
    assert_eq!(key("m'-3m'"), key("m'-3'm'"));
    assert_eq!(newnham_symbol("-43m"), "-43m");
}

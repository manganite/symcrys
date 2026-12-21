//! The magnetic tensor forms are those of ITC Vol. D (2013), Chapter 1.5, read from
//! `references/itc/`: Table 1.5.7.1 (piezomagnetism, p. 135: the form of `Λ_ijk`, and the printed
//! 3 × 6 matrices `Λ_iα` in Voigt's notation with the factor 2 of eq. (1.5.7.4), p. 134), Table
//! 1.5.8.1 (the linear magnetoelectric effect, p. 139: the form of `α_ij`), the 11 groups without a
//! centre of symmetry that the text of § 1.5.8.1 names (p. 140), footnote 3 of § 1.5.8.1 (the 31
//! groups with a printed `α_ij` that is not symmetric admit a toroidal moment, p. 140), the trigonal
//! orientations the text names (p. 140), and the direction of `M_s` in Table 1.5.2.4 (p. 113), as
//! the form of the property and as the magnetic moment at a Wyckoff position whose site symmetry
//! is the whole group. Which groups allow each property is compared in `tensor_reference.rs`;
//! Newnham's matrices of the magnetic groups in `tensor_matrix_reference.rs`.
//!
//! A printed form belongs to the orientation its Hermann–Mauguin symbol names (§ 1.5.7.1, p. 134),
//! so each printed symbol, the alternatives in square brackets included, is looked up among the
//! symbols of the settings, and the form is compared in that setting: the printed matrix and the
//! form must span the same space.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::forms::{matrix_rank, same_space};
use common::markdown::{Document, Table};
use common::printed_number;
use symcrys::crystal_classes::CrystalSystem;
use symcrys::lattices::AxialSystem;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{
    CatalogueKey, IntrinsicSymmetry, MagneticTensorProperty, MagneticTensorSpec, Setting, Tensor,
    TensorKind, TensorRank, TensorSpec, TimeParity, Voigt,
};

const PIEZOMAGNETIC: &str = "references/itc/vol-d-table-1.5.7.1.md";
const MAGNETOELECTRIC: &str = "references/itc/vol-d-table-1.5.8.1.md";
const FERROMAGNETIC: &str = "references/itc/vol-d-table-1.5.2.4.md";
const MAGNETIC_VECTORS: &str = "references/itc/vol-d-1.5.1.1-magnetic-vectors.md";

type Orientation = Setting<MagneticPointGroup>;

// --- Printed symbols: group and setting ----------------------------------------------------------

/// The groups without time reversal as an element of their own: the 90 groups of ITC Vol. D
/// Chapter 1.5.
fn groups() -> Vec<MagneticPointGroup> {
    MagneticPointGroup::ALL
        .iter()
        .copied()
        .filter(|g| !matches!(g, MagneticPointGroup::Grey(_)))
        .collect()
}

fn compact(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The short symbol with all three positions, read from the full symbol by ITA's rule (the first
/// position as it stands, every other one by its element after the `/`): `-3 2'/m' 1` → `-3m'1`.
fn three_positions(full: &str) -> String {
    full.split(' ')
        .enumerate()
        .map(|(i, t)| match t.split_once('/') {
            Some((_, after)) if i > 0 => after,
            _ => t,
        })
        .collect()
}

/// The settings by their symbols: the short symbol, the full one without spaces, and for a
/// trigonal group the short one with all three positions. A setting with rhombohedral axes has the
/// Cartesian operations, so the tensor forms, of the standard setting; its symbol is the key, which
/// the tables use for the standard setting.
struct Symbols {
    by_symbol: BTreeMap<String, Vec<Orientation>>,
    standard_by_key: BTreeMap<String, Orientation>,
}

impl Symbols {
    fn new() -> Self {
        let mut by_symbol: BTreeMap<String, Vec<Orientation>> = BTreeMap::new();
        let mut standard_by_key = BTreeMap::new();
        for g in groups() {
            let trigonal = g.crystal_system() == CrystalSystem::Trigonal;
            for &s in g
                .settings()
                .iter()
                .filter(|s| s.axes() != Some(AxialSystem::Rhombohedral))
            {
                let mut names = BTreeSet::from([s.symbol().to_string(), compact(s.full_symbol())]);
                if trigonal {
                    names.insert(three_positions(s.full_symbol()));
                }
                for name in names {
                    by_symbol.entry(name).or_default().push(s);
                }
            }
            standard_by_key.insert(g.to_string(), g.standard_setting());
        }
        Self {
            by_symbol,
            standard_by_key,
        }
    }

    /// The orientation a printed symbol names: the setting with this symbol. The monoclinic short
    /// symbols (`2`, `m'`) belong to all settings of their group and stand for the standard
    /// setting, unique axis y, as the tables say. A trigonal symbol without its third entry (`32`,
    /// `-3'm`) is no symbol of a setting: it is the key of the group and stands for its standard
    /// setting, the orientation ITC means by it (Table 1.5.7.1: 32 = 321; the text of § 1.5.8.1).
    fn orientation(&self, printed: &str) -> Option<Orientation> {
        let found = self
            .by_symbol
            .get(&compact(printed))
            .cloned()
            .unwrap_or_default();
        let keys: BTreeSet<MagneticPointGroup> = found.iter().map(|o| o.key()).collect();
        assert!(keys.len() <= 1, "{printed}: a symbol of several groups");
        match found.as_slice() {
            [one] => Some(*one),
            [first, ..] => {
                assert_eq!(
                    first.key().crystal_system(),
                    CrystalSystem::Monoclinic,
                    "{printed}: several settings"
                );
                Some(first.key().standard_setting())
            }
            [] => {
                let by_key = self.standard_by_key.get(printed).copied();
                if let Some(o) = by_key {
                    assert_eq!(
                        o.key().crystal_system(),
                        CrystalSystem::Trigonal,
                        "{printed}: no setting"
                    );
                }
                by_key
            }
        }
    }

    fn must(&self, printed: &str) -> Orientation {
        self.orientation(printed)
            .unwrap_or_else(|| panic!("{printed}: no setting has this symbol"))
    }
}

/// A row of the list of groups of a table.
struct Printed {
    block: String,
    schoenflies: String,
    /// The orientations the row names: `2 (= 121)` → `121`; `mm2 [2mm, m2m]` → three.
    symbols: Vec<String>,
}

fn section_tables(doc: &Document, heading: &str) -> Vec<Table> {
    doc.section(heading)
        .unwrap_or_else(|| panic!("no section {heading}"))
        .tables()
        .unwrap()
}

fn printed_groups(doc: &Document, symbols: &Symbols) -> Vec<Printed> {
    let table = section_tables(doc, "Groups").remove(0);
    assert_eq!(table.header, ["Block", "Schoenflies", "Hermann–Mauguin"]);
    table
        .rows
        .iter()
        .map(|r| {
            let hm = r[2].as_str();
            let (head, others) = match hm.split_once(" [") {
                Some((head, rest)) => {
                    let list = rest
                        .strip_suffix(']')
                        .unwrap_or_else(|| panic!("unreadable Hermann–Mauguin cell: {hm}"));
                    (head, list.split(", ").map(str::to_string).collect())
                }
                None => (hm, Vec::new()),
            };
            let (short, full) = match head.split_once(" (= ") {
                Some((short, rest)) => {
                    let full = rest
                        .strip_suffix(')')
                        .unwrap_or_else(|| panic!("unreadable Hermann–Mauguin cell: {hm}"));
                    (short, Some(full))
                }
                None => (head, None),
            };
            assert!(
                !short.contains(['(', ')', '[', ']']),
                "unreadable Hermann–Mauguin cell: {hm}"
            );
            if let Some(full) = full {
                assert_eq!(
                    symbols.orientation(full).map(Setting::key),
                    symbols.orientation(short).map(Setting::key),
                    "{hm}: two groups"
                );
            }
            let mut names = vec![full.unwrap_or(short).to_string()];
            names.extend(others);
            Printed {
                block: r[0].clone(),
                schoenflies: r[1].clone(),
                symbols: names,
            }
        })
        .collect()
}

/// The printed matrices by block: rows of cells such as `0`, `L14`, `-2L22`.
fn printed_matrices(doc: &Document) -> BTreeMap<String, Vec<Vec<String>>> {
    let table = section_tables(doc, "Matrices").remove(0);
    assert_eq!(table.header, ["Block", "Row 1", "Row 2", "Row 3"]);
    table
        .rows
        .iter()
        .map(|r| {
            let rows = r[1..]
                .iter()
                .map(|row| row.split(' ').map(str::to_string).collect())
                .collect();
            (r[0].clone(), rows)
        })
        .collect()
}

/// Spanning vectors of a printed matrix, one per symbol; `place` puts a cell (row, column, value)
/// into the flat vector.
fn printed_space(
    matrix: &[Vec<String>],
    dim: usize,
    place: fn(usize, usize, f64, &mut [f64]),
) -> Vec<Vec<f64>> {
    let mut vectors: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (row, cells) in matrix.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            if cell == "0" {
                continue;
            }
            let (sign, rest) = match cell.strip_prefix('-') {
                Some(rest) => (-1.0, rest),
                None => (1.0, cell.as_str()),
            };
            let (coefficient, symbol) = match rest.chars().next() {
                Some(c) if c.is_ascii_digit() => (f64::from(c.to_digit(10).unwrap()), &rest[1..]),
                _ => (1.0, rest),
            };
            let b = symbol.as_bytes();
            assert!(
                b.len() == 3
                    && (b[0].is_ascii_lowercase() || b[0] == b'L')
                    && b[1..].iter().all(u8::is_ascii_digit),
                "unreadable cell: {cell}"
            );
            let v = vectors
                .entry(symbol.to_string())
                .or_insert_with(|| vec![0.0; dim]);
            place(row, column, sign * coefficient, v);
        }
    }
    vectors.into_values().collect()
}

/// Voigt column α = 1 … 6 → index pairs jk (eq. (1.5.7.4)); `Λ_iα = 2 Λ_ijk` for α = 4, 5, 6.
const VOIGT: [&[[usize; 2]]; 6] = [
    &[[0, 0]],
    &[[1, 1]],
    &[[2, 2]],
    &[[1, 2], [2, 1]],
    &[[2, 0], [0, 2]],
    &[[0, 1], [1, 0]],
];

fn place_voigt(i: usize, a: usize, value: f64, v: &mut [f64]) {
    for &[j, k] in VOIGT[a] {
        v[9 * i + 3 * j + k] += if a < 3 { value } else { value / 2.0 };
    }
}

fn place_as_printed(i: usize, a: usize, value: f64, v: &mut [f64]) {
    v[6 * i + a] += value;
}

fn place_rank_2(i: usize, j: usize, value: f64, v: &mut [f64]) {
    v[3 * i + j] += value;
}

/// The form of a property in an orientation, its basis as rows.
fn form(o: Orientation, property: MagneticTensorProperty) -> Vec<Vec<f64>> {
    o.tensor_form(property.spec())
        .basis()
        .iter()
        .map(|r| r.to_vec())
        .collect()
}

/// The printed symbols of a table name settings of the group under the printed Schoenflies symbol,
/// and reading the symbol as a setting gives the same orientation; the number of symbols.
fn check_symbols(printed: &[Printed], symbols: &Symbols, file: &str) -> usize {
    let mut checked = 0;
    for g in printed {
        for s in &g.symbols {
            let o = symbols.must(s);
            assert_eq!(o.key().schoenflies_symbol(), g.schoenflies, "{file}: {s}");
            assert_eq!(s.parse::<Orientation>().unwrap(), o, "{file}: {s}");
            checked += 1;
        }
    }
    checked
}

/// Compares the form of each printed orientation with its block; the number of orientations.
fn check_blocks(
    doc: &Document,
    symbols: &Symbols,
    dim: usize,
    place: fn(usize, usize, f64, &mut [f64]),
    form_of: &dyn Fn(Orientation) -> Vec<Vec<f64>>,
) -> usize {
    let matrices = printed_matrices(doc);
    let mut checked = 0;
    for g in printed_groups(doc, symbols) {
        let matrix = &matrices[&g.block];
        assert_eq!(matrix.len(), 3, "block {}", g.block);
        let printed = printed_space(matrix, dim, place);
        for s in &g.symbols {
            assert!(
                same_space(&form_of(symbols.must(s)), &printed, dim),
                "block {}, {}: {s}: the form in the printed orientation",
                g.block,
                g.schoenflies
            );
            checked += 1;
        }
    }
    checked
}

// --- Table 1.5.7.1: piezomagnetism ---------------------------------------------------------------

/// ITC Vol. D Table 1.5.7.1 (p. 135): each printed group is under the Schoenflies symbol of the
/// group, and each printed orientation, the alternatives in square brackets included, is a setting
/// that reading the symbol finds.
#[test]
fn the_piezomagnetic_table_names_settings_of_its_groups() {
    let doc = Document::parse(&common::read(PIEZOMAGNETIC));
    let symbols = Symbols::new();
    let printed = printed_groups(&doc, &symbols);
    assert_eq!(
        printed.len(),
        printed_number(PIEZOMAGNETIC, "Groups of the table")
    );
    // The printed symbols and orientations compared, a count of the transcription, not a printed
    // number.
    assert_eq!(check_symbols(&printed, &symbols, PIEZOMAGNETIC), 73);
}

/// ITC Vol. D Table 1.5.7.1 (p. 135), with eq. (1.5.7.4) (p. 134): the piezomagnetic tensor `Λ_ijk`
/// of each printed orientation spans the printed matrix, read with `Λ_ijk = Λ_iα / 2` for α = 4, 5, 6.
#[test]
fn the_piezomagnetic_tensor_has_the_printed_forms() {
    let doc = Document::parse(&common::read(PIEZOMAGNETIC));
    let symbols = Symbols::new();
    let form_of = |o| form(o, MagneticTensorProperty::Piezomagnetic);
    // The printed symbols and orientations compared, a count of the transcription, not a printed
    // number.
    assert_eq!(check_blocks(&doc, &symbols, 27, place_voigt, &form_of), 73);
    assert_eq!(
        printed_matrices(&doc).len(),
        printed_number(PIEZOMAGNETIC, "Forms of the table")
    );
}

/// ITC Vol. D Table 1.5.7.1 (p. 135) in Voigt's notation: the printed 3 × 6 matrices `Λ_iα` read as
/// they stand, against `to_voigt` of the forms with the factors of the piezomagnetic tensor
/// (`Λ_i4 = 2Λ_i23`, eq. (1.5.7.4), p. 134).
#[test]
fn the_piezomagnetic_tensor_in_voigt_notation_has_the_printed_matrices() {
    let doc = Document::parse(&common::read(PIEZOMAGNETIC));
    let symbols = Symbols::new();
    let property = MagneticTensorProperty::Piezomagnetic;
    let factors = property.voigt_factors().unwrap();
    let form_of = |o| -> Vec<Vec<f64>> {
        form(o, property)
            .into_iter()
            .map(|row| {
                let t = Tensor::<3>::new(property.spec().spec(), row).unwrap();
                match t.to_voigt(factors).unwrap() {
                    Voigt::ThreeBySix(m) => m.concat(),
                    other => panic!("not 3 × 6: {other:?}"),
                }
            })
            .collect()
    };
    assert_eq!(
        check_blocks(&doc, &symbols, 18, place_as_printed, &form_of),
        73
    );
}

// --- Table 1.5.8.1: the linear magnetoelectric effect --------------------------------------------

/// ITC Vol. D Table 1.5.8.1 (p. 139): each printed group is under the Schoenflies symbol of the
/// group, and each printed orientation, the alternatives in square brackets included, is a setting
/// that reading the symbol finds.
#[test]
fn the_magnetoelectric_table_names_settings_of_its_groups() {
    let doc = Document::parse(&common::read(MAGNETOELECTRIC));
    let symbols = Symbols::new();
    let printed = printed_groups(&doc, &symbols);
    assert_eq!(
        printed.len(),
        printed_number(MAGNETOELECTRIC, "Groups of the table")
    );
    // The printed symbols and orientations compared, a count of the transcription, not a printed
    // number.
    assert_eq!(check_symbols(&printed, &symbols, MAGNETOELECTRIC), 65);
}

/// ITC Vol. D Table 1.5.8.1 (p. 139): the magnetoelectric tensor `α_ij` of each printed orientation
/// spans the printed matrix.
#[test]
fn the_magnetoelectric_tensor_has_the_printed_forms() {
    let doc = Document::parse(&common::read(MAGNETOELECTRIC));
    let symbols = Symbols::new();
    let form_of = |o| form(o, MagneticTensorProperty::Magnetoelectric);
    // The printed symbols and orientations compared, a count of the transcription, not a printed
    // number.
    assert_eq!(check_blocks(&doc, &symbols, 9, place_rank_2, &form_of), 65);
    assert_eq!(
        printed_matrices(&doc).len(),
        printed_number(MAGNETOELECTRIC, "Forms of the table")
    );
}

/// Whether the group has the inversion without time reversal among its operations.
fn has_centre(g: MagneticPointGroup) -> bool {
    g.standard_setting()
        .cartesian_operations()
        .iter()
        .any(|op| {
            !op.has_time_reversal()
                && op.matrix().rows().iter().enumerate().all(|(i, row)| {
                    row.iter()
                        .enumerate()
                        .all(|(j, &x)| (x - if i == j { -1.0 } else { 0.0 }).abs() < 1e-12)
                })
        })
}

/// ITC Vol. D § 1.5.8.1 (p. 140): "There are 21 magnetic point groups that possess a centre of
/// symmetry" (not combined with time reversal), which forbid the effect; among the remaining 69,
/// the 11 groups the text names forbid it too, and are the only ones. The numbers are read from
/// the transcription.
#[test]
fn the_named_groups_without_a_centre_of_symmetry_forbid_the_magnetoelectric_effect() {
    let doc = Document::parse(&common::read(MAGNETOELECTRIC));
    let symbols = Symbols::new();
    let table = section_tables(&doc, "Groups without a centre of symmetry").remove(0);
    assert_eq!(table.header, ["Schoenflies", "Hermann–Mauguin"]);
    let named: BTreeSet<MagneticPointGroup> = table
        .rows
        .iter()
        .map(|r| {
            let o = symbols.must(&r[1]);
            assert_eq!(o.key().schoenflies_symbol(), r[0], "{}", r[1]);
            o.key()
        })
        .collect();
    let forbidding = printed_number(MAGNETOELECTRIC, "Remaining groups that forbid the effect");
    assert_eq!(table.rows.len(), forbidding);
    assert_eq!(named.len(), forbidding);
    let allows = |g: MagneticPointGroup| g.allows_property(MagneticTensorProperty::Magnetoelectric);
    let groups = groups();
    let with_centre = printed_number(MAGNETOELECTRIC, "Groups with a centre of symmetry");
    assert_eq!(
        groups.len(),
        with_centre + printed_number(MAGNETOELECTRIC, "Remaining groups")
    );
    let centre: Vec<_> = groups.iter().copied().filter(|&g| has_centre(g)).collect();
    assert_eq!(centre.len(), with_centre);
    assert!(centre.iter().all(|&g| !allows(g)));
    let forbidden: BTreeSet<_> = groups
        .iter()
        .copied()
        .filter(|&g| !has_centre(g) && !allows(g))
        .collect();
    assert_eq!(named, forbidden);
}

/// ITC Vol. D § 1.5.8.1, footnote 3 (p. 140): "Table 1.5.8.1 shows that the tensor `α_ij` […] does
/// not need to be symmetric for 31 of the 58 point groups. […] These 31 groups coincide with those
/// that admit a spontaneous toroidal moment". A printed matrix is symmetric if every cell is
/// printed as its mirror cell (a12 and a12; not a12 and a21, nor a12 and -a12).
#[test]
fn the_groups_with_a_printed_magnetoelectric_tensor_not_symmetric_are_the_ferrotoroidic_ones() {
    let doc = Document::parse(&common::read(MAGNETOELECTRIC));
    let symbols = Symbols::new();
    let matrices = printed_matrices(&doc);
    let symmetric = |m: &[Vec<String>]| (0..3).all(|i| (0..3).all(|j| m[i][j] == m[j][i]));
    let not_symmetric: Vec<MagneticPointGroup> = printed_groups(&doc, &symbols)
        .iter()
        .filter(|g| !symmetric(&matrices[&g.block]))
        .map(|g| symbols.must(&g.symbols[0]).key())
        .collect();
    assert_eq!(
        not_symmetric.len(),
        printed_number(MAGNETOELECTRIC, "Groups whose tensor need not be symmetric")
    );
    let not_symmetric: BTreeSet<_> = not_symmetric.into_iter().collect();
    let ferrotoroidic: BTreeSet<_> = groups()
        .into_iter()
        .filter(|g| g.allows_property(MagneticTensorProperty::Ferrotoroidic))
        .collect();
    assert_eq!(not_symmetric, ferrotoroidic);
}

/// ITC Vol. D § 1.5.8.1 (p. 140): "The tensor has the same form for 32 (= 321) and 312, 3m′1 and
/// 31m′, −3′m′1 and −3′1m′; it also has the same form for 3m1 and 31m, 32′1 and 312′, −3′m1 and
/// −3′1m": the symbol of the table is the first orientation, a setting whose symbol has three
/// entries, and the second is another setting of the same group with the printed form.
#[test]
fn the_trigonal_orientations_the_text_names_have_the_printed_magnetoelectric_form() {
    let doc = Document::parse(&common::read(MAGNETOELECTRIC));
    let symbols = Symbols::new();
    let table = section_tables(&doc, "Trigonal orientations with the same form").remove(0);
    assert_eq!(
        table.header,
        ["Symbol in the table", "Orientation", "Second orientation"]
    );
    let blocks: BTreeMap<String, String> = printed_groups(&doc, &symbols)
        .into_iter()
        .map(|g| (g.symbols[0].clone(), g.block))
        .collect();
    let matrices = printed_matrices(&doc);
    for r in &table.rows {
        let (short, first, second) = (&r[0], &r[1], &r[2]);
        let meant = symbols.must(short);
        // The symbol with three entries is a symbol of a setting, found without the key.
        assert_eq!(symbols.by_symbol.get(first.as_str()), Some(&vec![meant]));
        let other = &symbols.by_symbol[second.as_str()];
        assert_eq!(other.len(), 1, "{second}");
        assert_eq!(other[0].key(), meant.key(), "{second}");
        assert_ne!(other[0], meant, "{second}");
        let printed = printed_space(&matrices[&blocks[short]], 9, place_rank_2);
        for o in [meant, other[0]] {
            assert!(
                same_space(
                    &form(o, MagneticTensorProperty::Magnetoelectric),
                    &printed,
                    9
                ),
                "{short}: {o:?}"
            );
        }
    }
    // As many rows as the quoted text names pairs of orientations, each joined by "and".
    let quoted: String = doc
        .section("Trigonal orientations with the same form")
        .unwrap()
        .lines
        .iter()
        .take_while(|l| !l.starts_with('|'))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    let quote = quoted.split('"').nth(1).expect("the quoted text");
    assert_eq!(table.rows.len(), quote.matches(" and ").count());
}

// --- Table 1.5.2.4: ferromagnetism ---------------------------------------------------------------

/// The axis of the operations an element names (`2'`, `m`, `-4`), found from the matrices alone:
/// the rotation part r = det·W has trace 1 + 2 cos(2π/n), and r + rᵀ − (trace − 1)·1 =
/// 2(1 − cos)·n nᵀ spans the axis. The operations named must all lie on one axis.
fn element_axis(o: Orientation, element: &str) -> Vec<f64> {
    let (bar, rest) = match element.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, element),
    };
    let (body, primed) = match rest.strip_suffix('\'') {
        Some(body) => (body, true),
        None => (rest, false),
    };
    let improper = bar || body == "m";
    let order: f64 = match body {
        "m" => 2.0,
        "2" | "3" | "4" | "6" => body.parse().unwrap(),
        _ => panic!("unreadable element: {element}"),
    };
    let mut axes = Vec::new();
    for op in o.cartesian_operations() {
        let w = op.matrix().rows();
        let det = w[0][0] * (w[1][1] * w[2][2] - w[1][2] * w[2][1])
            - w[0][1] * (w[1][0] * w[2][2] - w[1][2] * w[2][0])
            + w[0][2] * (w[1][0] * w[2][1] - w[1][1] * w[2][0]);
        let d = det.round();
        if (d < 0.0) != improper || op.has_time_reversal() != primed {
            continue;
        }
        let r: Vec<Vec<f64>> = w
            .iter()
            .map(|row| row.iter().map(|x| d * x).collect())
            .collect();
        let trace = r[0][0] + r[1][1] + r[2][2];
        if (trace - (1.0 + 2.0 * (2.0 * std::f64::consts::PI / order).cos())).abs() > 1e-9 {
            continue;
        }
        let p: Vec<Vec<f64>> = (0..3)
            .map(|i| {
                (0..3)
                    .map(|j| r[i][j] + r[j][i] - if i == j { trace - 1.0 } else { 0.0 })
                    .collect()
            })
            .collect();
        let norm = |v: &Vec<f64>| v.iter().map(|x| x * x).sum::<f64>();
        let longest = p
            .into_iter()
            .max_by(|a, b| norm(a).total_cmp(&norm(b)))
            .unwrap();
        axes.push(longest);
    }
    assert!(!axes.is_empty(), "{o:?}: no element {element}");
    assert_eq!(
        matrix_rank(&axes, 3),
        1,
        "{o:?}: element {element} along several axes"
    );
    axes.swap_remove(0)
}

/// The magnetic moment allowed at the Wyckoff position whose site symmetry is the whole group: the
/// origin `o`, the fixed points of a polar group, or the general position of `1` and `11'`; every
/// point group fixes the origin. Its components are along the basis vectors of the setting: the
/// non-zero columns of the matrix of the moment at the first coordinates.
fn moment_at_full_site_symmetry(o: Orientation) -> Vec<[i64; 3]> {
    let order = o.operations().len();
    let position = o
        .wyckoff_positions()
        .iter()
        .find(|p| p.site_symmetry_operations().len() == order)
        .unwrap_or_else(|| panic!("{o}: the origin is fixed by the whole group"));
    let m = position.moments()[0].rows();
    (0..3)
        .map(|j| [m[0][j], m[1][j], m[2][j]])
        .filter(|c| c.iter().any(|&x| x != 0))
        .collect()
}

/// The rotation parts r = det(W)·W of the operations an element names (`2'`, `m`, `-4`), in the
/// basis of the setting, found from the matrices alone: r has the trace 1 + 2 cos(2π/n), an
/// integer, for the order n of the element, 2 for a mirror.
fn element_rotations(o: Orientation, element: &str) -> (Vec<[[i64; 3]; 3]>, usize) {
    let (bar, rest) = match element.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, element),
    };
    let (body, primed) = match rest.strip_suffix('\'') {
        Some(body) => (body, true),
        None => (rest, false),
    };
    let improper = bar || body == "m";
    let (order, trace): (usize, i64) = match body {
        "m" | "2" => (2, -1),
        "3" => (3, 0),
        "4" => (4, 1),
        "6" => (6, 2),
        _ => panic!("unreadable element: {element}"),
    };
    let rotations: Vec<[[i64; 3]; 3]> = o
        .operations()
        .iter()
        .filter_map(|op| {
            let w = op.linear_part();
            let det = w.det().unwrap();
            let r = w.map(|x| det * x);
            ((det < 0) == improper
                && op.has_time_reversal() == primed
                && r.trace().unwrap() == trace)
                .then(|| *r.rows())
        })
        .collect();
    assert!(!rotations.is_empty(), "{o:?}: no element {element}");
    (rotations, order)
}

/// r·v for a matrix of integer rows.
fn apply(r: &[[i64; 3]; 3], v: [i64; 3]) -> [i64; 3] {
    std::array::from_fn(|i| (0..3).map(|j| r[i][j] * v[j]).sum())
}

/// Checks the moment, its components along the basis vectors of the setting, against a printed
/// direction of `M_s`, in that basis: along the axis of a rotation or normal to a mirror, the
/// vectors its rotation part r keeps (r·m = m); in a mirror or normal to a rotation axis, the
/// vectors the powers of r sum to zero on (m + r·m + … + rⁿ⁻¹·m = 0), the plane normal to the
/// axis in every basis.
fn check_moment_direction(o: Orientation, hm: &str, direction: &str, moment: &[[i64; 3]]) {
    if direction == "Any" {
        assert_eq!(moment.len(), 3, "{hm}");
        return;
    }
    let (relation, element) = direction
        .split_once(' ')
        .unwrap_or_else(|| panic!("unreadable direction: {direction}"));
    let parallel = match relation {
        "∥" => true,
        "⊥" => false,
        _ => panic!("unreadable direction: {direction}"),
    };
    let (rotations, order) = element_rotations(o, element);
    let along_axis = parallel != element.starts_with('m');
    assert_eq!(
        moment.len(),
        if along_axis { 1 } else { 2 },
        "{hm}: {direction}"
    );
    for r in &rotations {
        for &m in moment {
            if along_axis {
                assert_eq!(apply(r, m), m, "{hm}: {direction}");
            } else {
                let mut sum = [0; 3];
                let mut power = m;
                for _ in 0..order {
                    sum = std::array::from_fn(|i| sum[i] + power[i]);
                    power = apply(r, power);
                }
                assert_eq!(sum, [0; 3], "{hm}: {direction}");
            }
        }
    }
}

/// ITC Vol. D Table 1.5.2.4 (p. 113): each group is under its Schoenflies symbol, and its
/// ferromagnetic moment `M_s` has the printed direction: any; along the axis of a rotation or normal
/// to a mirror (`∥ 2`, `⊥ m`); or in the plane normal to an axis or in a mirror (`⊥ 2'`, `∥ m'`).
/// So has the magnetic moment at a Wyckoff position whose site symmetry is the whole group, its
/// components along the basis vectors of the setting.
#[test]
fn the_ferromagnetic_moment_has_the_printed_directions() {
    let table = Document::parse(&common::read(FERROMAGNETIC))
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(
        table.header,
        [
            "System",
            "Schoenflies",
            "Hermann–Mauguin",
            "Allowed direction of M_s"
        ]
    );
    let symbols = Symbols::new();
    let mut checked = 0;
    for r in &table.rows {
        let (hm, direction) = (&r[2], &r[3]);
        let o = symbols.must(hm);
        let schoenflies = r[1].split(" = ").next().unwrap();
        assert_eq!(o.key().schoenflies_symbol(), schoenflies, "{hm}");
        let ferromagnetic = form(o, MagneticTensorProperty::Ferromagnetic);
        check_direction(o, hm, direction, &ferromagnetic);
        check_moment_direction(o, hm, direction, &moment_at_full_site_symmetry(o));
        checked += 1;
    }
    assert_eq!(
        checked,
        printed_number(FERROMAGNETIC, "Groups of the table")
    );
}

/// Checks a form of an axial vector against a printed direction of `M_s`.
fn check_direction(o: Orientation, hm: &str, direction: &str, basis: &[Vec<f64>]) {
    if direction == "Any" {
        assert_eq!(basis.len(), 3, "{hm}");
        return;
    }
    let (relation, element) = direction
        .split_once(' ')
        .unwrap_or_else(|| panic!("unreadable direction: {direction}"));
    let axis = element_axis(o, element);
    let parallel = match relation {
        "∥" => true,
        "⊥" => false,
        _ => panic!("unreadable direction: {direction}"),
    };
    // Along the axis of a rotation or perpendicular to a mirror plane: the axis itself. In a
    // mirror plane or perpendicular to a rotation axis: the plane normal to the axis.
    let along_axis = parallel != element.starts_with('m');
    if along_axis {
        assert_eq!(basis.len(), 1, "{hm}: {direction}");
        assert_eq!(
            matrix_rank(&[basis[0].clone(), axis], 3),
            1,
            "{hm}: {direction}"
        );
    } else {
        assert_eq!(basis.len(), 2, "{hm}: {direction}");
        for b in basis {
            let dot: f64 = b.iter().zip(&axis).map(|(x, y)| x * y).sum();
            assert!(dot.abs() < 1e-9, "{hm}: {direction}");
        }
    }
}

/// ITC Vol. D § 1.5.2.1 (p. 113): "Only 31 magnetic point groups allow ferromagnetism", those of
/// Table 1.5.2.4. At a point fixed by the whole group the magnetic moment is allowed in those
/// groups only, in every setting, with the printed direction found from the operations of that
/// setting; a grey group, the group of a crystal without magnetic order, allows none.
#[test]
fn a_moment_at_a_point_fixed_by_the_whole_group_is_allowed_in_the_printed_groups_only() {
    let table = Document::parse(&common::read(FERROMAGNETIC))
        .tables()
        .unwrap()
        .remove(0);
    let symbols = Symbols::new();
    let printed: BTreeMap<MagneticPointGroup, (&str, &str)> = table
        .rows
        .iter()
        .map(|r| (symbols.must(&r[2]).key(), (r[2].as_str(), r[3].as_str())))
        .collect();
    assert_eq!(
        printed.len(),
        printed_number(FERROMAGNETIC, "Groups of the table")
    );
    for &group in MagneticPointGroup::ALL {
        for &o in group.settings() {
            let moment = moment_at_full_site_symmetry(o);
            match printed.get(&group) {
                Some(&(hm, direction)) => check_moment_direction(o, hm, direction, &moment),
                None => assert!(moment.is_empty(), "{o}"),
            }
        }
    }
}

/// A statement of a transcription on a tensor, by what it states: its section "The tensor as …" or
/// "The magnetic vectors as …", the row `statement`.
fn statement(file: &str, statement: &str) -> String {
    let doc = Document::parse(&common::read(file));
    let section = doc
        .sections()
        .into_iter()
        .find(|s| {
            ["The tensor as", "The magnetic vectors as"]
                .iter()
                .any(|h| s.heading.starts_with(h))
        })
        .unwrap_or_else(|| panic!("{file}: no section of the tensor"));
    let table = section.tables().unwrap().remove(0);
    assert_eq!(table.header, ["Statement", "As printed"], "{file}");
    table.rows.iter().find(|r| r[0] == statement).map_or_else(
        || panic!("{file}: no statement {statement}"),
        |r| r[1].clone(),
    )
}

/// The rank and the kind that a printed sentence states of the quantity `symbol`: the clause after
/// the symbol, up to the next comma, stop or bracket, names it axial or polar, and a vector, or a
/// tensor of second or third rank.
fn rank_and_kind(sentence: &str, symbol: &str) -> (TensorRank, TensorKind) {
    let at = sentence
        .find(&format!("{symbol} "))
        .unwrap_or_else(|| panic!("{symbol} in: {sentence}"));
    let clause = sentence[at + symbol.len()..]
        .split([',', '.', '('])
        .next()
        .unwrap();
    let kind = match (clause.contains("axial"), clause.contains("polar")) {
        (true, false) => TensorKind::Axial,
        (false, true) => TensorKind::Polar,
        _ => panic!("no kind in: {clause}"),
    };
    let rank = if clause.contains("vector") {
        TensorRank::One
    } else if clause.contains("tensor of second rank") {
        TensorRank::Two
    } else if clause.contains("tensor of third rank") {
        TensorRank::Three
    } else {
        panic!("no rank in: {clause}")
    };
    (rank, kind)
}

/// The tensors these tables are compared with, derived from the sentences of ITC Vol. D that the
/// transcriptions give: the magnetization M (§ 1.5.1.1, p. 107) for the moments of Table 1.5.2.4,
/// `Λ_ijk` (§ 1.5.7.1, p. 134) for Table 1.5.7.1 and `α_ij` (§ 1.5.8.1, p. 140) for Table 1.5.8.1.
/// Rank and kind are those the sentences print. The time parity is derived, an independent
/// derivation calibrated against print (GUIDE.md §6): M is odd because "R changes the sign of
/// the magnetic vectors H, L, M"; `Λ_ijk` is odd because its values vanish in a group that holds
/// R, where an even tensor would be invariant under R and need not vanish; the components of
/// `α_ij` "all change sign under time inversion". The symmetry is that of the last two indices
/// for `Λ_ijk`, which print states, and none for M and for `α_ij`, which "does not need to be
/// symmetric".
#[test]
fn the_compared_tensors_are_those_of_the_properties() {
    let spec = |(rank, kind): (TensorRank, TensorKind), intrinsic, odd: bool| {
        MagneticTensorSpec::new(
            TensorSpec::new(rank, kind, intrinsic).unwrap(),
            if odd {
                TimeParity::Odd
            } else {
                TimeParity::Even
            },
        )
    };
    let time = statement(PIEZOMAGNETIC, "Time inversion");
    let (changed, consequence) = time
        .split_once(". ")
        .expect("the change of sign and its consequence");
    // The magnetic vectors whose sign R changes: `the magnetic vectors H, L, M`.
    let magnetic: Vec<&str> = changed
        .split_once("magnetic vectors ")
        .expect("the magnetic vectors")
        .1
        .trim_end_matches('.')
        .split(", ")
        .collect();
    let m = spec(
        rank_and_kind(&statement(MAGNETIC_VECTORS, "Rank and kind"), "M"),
        IntrinsicSymmetry::General,
        magnetic.contains(&"M"),
    );
    assert_eq!(MagneticTensorProperty::Ferromagnetic.spec(), m);
    let symmetry = statement(PIEZOMAGNETIC, "Symmetry");
    assert!(
        symmetry.contains("symmetrical in its last two indices"),
        "{symmetry}"
    );
    let lambda = spec(
        rank_and_kind(&statement(PIEZOMAGNETIC, "Rank and kind"), "Λ_ijk"),
        IntrinsicSymmetry::SymmetricLastPair,
        consequence.contains("values of Λ_ijk vanish"),
    );
    assert_eq!(MagneticTensorProperty::Piezomagnetic.spec(), lambda);
    let symmetry = statement(MAGNETOELECTRIC, "Symmetry");
    assert!(
        symmetry.contains("does not need to be symmetric"),
        "{symmetry}"
    );
    let alpha = spec(
        rank_and_kind(&statement(MAGNETOELECTRIC, "Rank and kind"), "α_ij"),
        IntrinsicSymmetry::General,
        statement(MAGNETOELECTRIC, "Time inversion")
            .contains("all change sign under time inversion"),
    );
    assert_eq!(MagneticTensorProperty::Magnetoelectric.spec(), alpha);
}

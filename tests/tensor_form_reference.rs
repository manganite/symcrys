//! The tensor forms of the crystal classes are those of ITC Vol. D (2013), Chapter 1.1, read from
//! `references/itc/`:
//!
//! - § 1.1.4.10.7 (pp. 29–31): the full forms (cells, links, signs) of axial tensors of rank 2,
//!   general and symmetric, in the frame ITC draws them: in the ITC standard setting, and for the
//!   monoclinic classes also with the axis parallel to Ox3 (unique axis c);
//! - § 1.1.4.10.6 (pp. 27–29): the full forms (cells, links, signs and factors of the 6 × 6
//!   matrices) of the 29 diagrams of fourth-rank tensors for crystal classes, with both index pairs
//!   symmetric (p, π, Q) and with the pairs also exchangeable (c, s), in the ITC standard
//!   setting, from the basis directly and through `to_voigt` with the factors of each tensor. The
//!   diagram of the spherical system, for which there is no class, is compared with the two
//!   isotropic tensors written out by hand. The numbers of independent components alone are
//!   compared in `tensor_reference.rs`.
//!
//! The tensor of second-harmonic generation `d_ijk` is that of A. Yariv, _Quantum Electronics_, 2nd
//! ed. (1975), Table 16.1 (pp. 410–411), read from `references/yariv/table-16.1.md`: the full form
//! (cells, links, signs) of every class without a centre of symmetry, in the orientation each
//! panel names.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::forms::{Element, has_diagonal_operation, has_element};
use common::keys;
use common::markdown::{Document, Table};
use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::{
    CatalogueKey, IntrinsicSymmetry, OrthogonalMatrix, Setting, Tensor, TensorForm, TensorKind,
    TensorProperty, TensorRank, TensorSpec, Voigt, VoigtFactor,
};

/// The largest difference of two entries taken as equal, and the smallest entry taken as non-zero.
const CLOSE: f64 = 1e-9;

/// A class as § 1.1.4.10.6 and § 1.1.4.10.7 print it: the abbreviations of the sections, D3h
/// printed as `-62m`, and in the cubic rows of § 1.1.4.10.6.7 (i) the misprint `3m` for m-3 (see
/// the transcription).
fn class_of(printed: &str, cubic: bool) -> CrystalClass {
    let key = match printed {
        "3m" if cubic => "m-3",
        "42" => "422",
        "62" => "622",
        "4m" => "4mm",
        "6m" => "6mm",
        "4/mm" => "4/mmm",
        "6/mm" => "6/mmm",
        "-62m" => "-6m2",
        "2mm" => "mm2",
        other => other,
    };
    keys::class(key).unwrap_or_else(|| panic!("not a class: {printed}"))
}

fn classes_of(printed: &str, cubic: bool) -> Vec<CrystalClass> {
    printed
        .split(',')
        .map(|g| class_of(g.trim(), cubic))
        .collect()
}

fn table(file: &str, header: &[&str]) -> Table {
    let table = Document::parse(&common::read(file))
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(table.header, header, "{file}: the header");
    table
}

// --- Schemes of linked cells ---------------------------------------------------------------------

/// A partition of cells into classes of linked cells, each cell with its factor relative to the
/// first cell of its class by name.
#[derive(Debug)]
struct Scheme {
    /// The classes, each sorted, sorted.
    partition: Vec<Vec<String>>,
    /// The factor of each non-zero cell relative to the first cell of its class.
    factors: BTreeMap<String, f64>,
}

fn sorted_partition(mut classes: Vec<Vec<String>>) -> Vec<Vec<String>> {
    for c in &mut classes {
        c.sort();
    }
    classes.sort();
    classes
}

/// The scheme of a basis on cells, each a name and a column over the basis (its value in each
/// basis tensor), in the order of their names: cells whose columns are proportional form a class;
/// the factor is the ratio to the first cell of the class. A cell that vanishes in every basis
/// tensor is in no class.
fn scheme_of(cells: &[(String, Vec<f64>)]) -> Scheme {
    let mut classes: Vec<(Vec<String>, &[f64])> = Vec::new();
    let mut factors = BTreeMap::new();
    for (name, v) in cells {
        if v.iter().all(|x| x.abs() < CLOSE) {
            continue;
        }
        let ratio_to = |reference: &[f64]| -> Option<f64> {
            let k = reference.iter().position(|x| x.abs() > CLOSE)?;
            let ratio = v[k] / reference[k];
            v.iter()
                .zip(reference)
                .all(|(x, r)| (x - ratio * r).abs() < CLOSE)
                .then_some(ratio)
        };
        if let Some((class, ratio)) = classes
            .iter_mut()
            .find_map(|(c, reference)| ratio_to(reference).map(|ratio| (c, ratio)))
        {
            class.push(name.clone());
            factors.insert(name.clone(), ratio);
        } else {
            classes.push((vec![name.clone()], v));
            factors.insert(name.clone(), 1.0);
        }
    }
    Scheme {
        partition: sorted_partition(classes.into_iter().map(|(c, _)| c).collect()),
        factors,
    }
}

/// The scheme of the component classes of a form: `cell` names the cell of a component, with its
/// factor in the cell, `None` for a component that the scheme does not draw. The cells of a class
/// that is a sum of others are given apart, with the coefficients of the sum by the cells of the
/// first components of its terms.
fn scheme_of_classes(
    form: &TensorForm,
    cell: impl Fn(&[u8]) -> Option<(String, f64)>,
) -> (Scheme, BTreeMap<String, BTreeMap<String, f64>>) {
    let mut links = Vec::new();
    let mut sums = BTreeMap::new();
    for class in form.component_classes() {
        let cells: BTreeMap<String, f64> = class
            .components()
            .iter()
            .zip(class.factors())
            .filter_map(|(c, factor)| cell(c).map(|(name, of_cell)| (name, factor * of_cell)))
            .collect();
        if class.is_independent() {
            links.push(cells.into_iter().collect());
            continue;
        }
        for (name, factor) in cells {
            let terms = class.terms().iter().map(|&(of, coefficient)| {
                let first = &form.component_classes()[of].components()[0];
                let (first, of_cell) = cell(first).expect("a first component is drawn");
                (first, factor * coefficient / of_cell)
            });
            sums.insert(name, terms.collect());
        }
    }
    (printed_scheme(&links), sums)
}

/// The printed scheme of link groups: each group a class, each mark with its factor relative to
/// the heavy dot it is linked to, taken relative to the first mark of the group by name.
fn printed_scheme(links: &[Vec<(String, f64)>]) -> Scheme {
    let mut factors = BTreeMap::new();
    let classes = links
        .iter()
        .map(|g| {
            let first = g.iter().min_by(|a, b| a.0.cmp(&b.0)).unwrap();
            for (name, factor) in g {
                factors.insert(name.clone(), factor / first.1);
            }
            g.iter().map(|(name, _)| name.clone()).collect()
        })
        .collect();
    Scheme {
        partition: sorted_partition(classes),
        factors,
    }
}

fn assert_scheme(got: &Scheme, want: &Scheme, what: &str) {
    assert_eq!(got.partition, want.partition, "{what}: linked cells");
    for (cell, factor) in &want.factors {
        let g = got.factors[cell];
        assert!(
            (g - factor).abs() < CLOSE,
            "{what}: factor of {cell}: {g} against {factor}"
        );
    }
}

/// The link groups of a transcription: groups separated by `;`, each of marks `<cell><mark>`, the
/// cell of `cell_len` characters in `cells`, the mark one of `marks` with its factor; `—` for none.
fn links(
    text: &str,
    cell_len: usize,
    cells: &str,
    marks: &[(char, f64)],
) -> Vec<Vec<(String, f64)>> {
    if text == "—" {
        return Vec::new();
    }
    text.split(';')
        .map(|g| {
            g.split_whitespace()
                .map(|m| {
                    let chars: Vec<char> = m.chars().collect();
                    assert!(
                        chars.len() == cell_len + 1
                            && chars[..cell_len].iter().all(|c| cells.contains(*c)),
                        "unreadable mark {m}"
                    );
                    let factor = marks
                        .iter()
                        .find(|(c, _)| *c == chars[cell_len])
                        .unwrap_or_else(|| panic!("unreadable mark {m}"))
                        .1;
                    (chars[..cell_len].iter().collect(), factor)
                })
                .collect()
        })
        .collect()
}

// --- § 1.1.4.10.7: axial tensors of rank 2 -----------------------------------------------------

struct Panel {
    section: String,
    symmetric: bool,
    groups: Vec<CrystalClass>,
    frame: String,
    links: Vec<Vec<(String, f64)>>,
}

fn panels() -> Vec<Panel> {
    table(
        "references/itc/vol-d-1.1.4.10.7-axial-rank-2.md",
        &["Section", "Groups (as printed)", "Frame", "Links"],
    )
    .rows
    .into_iter()
    .map(|r| Panel {
        symmetric: r[0].starts_with("1.1.4.10.7.2"),
        groups: classes_of(&r[1], false),
        frame: r[2].clone(),
        links: links(&r[3], 2, "123", &[('f', 1.0), ('o', -1.0)]),
        section: r[0].clone(),
    })
    .collect()
}

/// The setting a panel is drawn in: the ITC standard setting, or the monoclinic setting with the
/// axis parallel to Ox3 (unique axis c) or Ox2 (unique axis b).
fn setting_of(class: CrystalClass, frame: &str) -> Setting<CrystalClass> {
    let axis = match frame {
        "" => return class.standard_setting(),
        "parallel to Ox3" => UniqueAxis::C,
        "parallel to Ox2" => UniqueAxis::B,
        _ => panic!("{class:?}: unread frame {frame}"),
    };
    let found: Vec<_> = class
        .settings()
        .iter()
        .filter(|s| s.unique_axis() == Some(axis))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{class:?}: the setting of the frame {frame}"
    );
    *found[0]
}

/// ITC Vol. D § 1.1.4.10.7 (pp. 29–31): the panels of each part cover the 32 classes, except
/// those the section leaves out, which the transcription lists.
#[test]
fn the_axial_rank_2_panels_cover_the_classes_the_section_names() {
    let panels = panels();
    let doc = Document::parse(&common::read(
        "references/itc/vol-d-1.1.4.10.7-axial-rank-2.md",
    ));
    let not_listed = doc
        .section("Classes the section does not list")
        .expect("the classes not listed");
    for (symmetric, part) in [(false, "1.1.4.10.7.1"), (true, "1.1.4.10.7.2")] {
        let mut covered: BTreeSet<CrystalClass> = panels
            .iter()
            .filter(|p| p.symmetric == symmetric)
            .flat_map(|p| p.groups.iter().copied())
            .collect();
        let left_out: Vec<CrystalClass> = not_listed
            .field(part)
            .unwrap_or_else(|| panic!("no classes not listed in {part}"))
            .split(", ")
            .map(|g| class_of(g, false))
            .collect();
        for g in &left_out {
            assert!(!covered.contains(g), "{part}: {g}");
        }
        covered.extend(left_out);
        let all: BTreeSet<CrystalClass> = CrystalClass::ALL.iter().copied().collect();
        assert_eq!(covered, all, "{part}: every class");
    }
}

/// ITC Vol. D § 1.1.4.10.7 (pp. 29–31): every axial tensor of rank 2, general and symmetric, has
/// the printed independent components, links and signs, in the frame of the panel.
#[test]
fn axial_tensors_of_rank_2_have_the_printed_forms() {
    let mut checked = 0;
    for p in panels() {
        let intrinsic = if p.symmetric {
            IntrinsicSymmetry::SymmetricFirstPair
        } else {
            IntrinsicSymmetry::General
        };
        let spec = TensorSpec::new(TensorRank::Two, TensorKind::Axial, intrinsic).unwrap();
        let want = printed_scheme(&p.links);
        for &class in &p.groups {
            let s = setting_of(class, &p.frame);
            let what = format!("{} {class:?} {s:?}", p.section);
            let basis = s.tensor_form(spec).basis();
            assert_eq!(basis.len(), p.links.len(), "{what}: independent components");
            let cells: Vec<(String, Vec<f64>)> = (0..3)
                .flat_map(|i| (0..3).map(move |j| (i, j)))
                .filter(|&(i, j)| !p.symmetric || i <= j)
                .map(|(i, j)| {
                    (
                        format!("{}{}", i + 1, j + 1),
                        basis.iter().map(|row| row[3 * i + j]).collect(),
                    )
                })
                .collect();
            assert_scheme(&scheme_of(&cells), &want, &what);
            let (scheme, sums) = scheme_of_classes(s.tensor_form(spec), |c| {
                let drawn = !p.symmetric || c[0] <= c[1];
                drawn.then(|| (name(c[0].into(), c[1].into()), 1.0))
            });
            assert_scheme(&scheme, &want, &what);
            assert!(sums.is_empty(), "{what}: {sums:?}");
            checked += 1;
        }
    }
    assert!(checked > 0);
}

/// ITC Vol. D § 1.1.4.10.7 (p. 29): the monoclinic panels drawn with the axis parallel to Ox2 are
/// those of the ITC standard setting, unique axis b.
#[test]
fn the_monoclinic_axial_panels_parallel_to_ox2_are_the_standard_setting() {
    for class in [CrystalClass::_2, CrystalClass::M] {
        assert_eq!(
            setting_of(class, "parallel to Ox2"),
            class.standard_setting()
        );
    }
}

// --- § 1.1.4.10.6: forms of fourth-rank tensors ------------------------------------------------

/// The five fourth-rank tensors of the section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tensor4 {
    /// Elasto-optic coefficients.
    P,
    /// Piezo-optic coefficients.
    Pi,
    /// Electrostriction coefficients.
    Q,
    /// Elastic stiffnesses.
    C,
    /// Elastic compliances.
    S,
}

impl Tensor4 {
    fn printed(text: &str) -> Self {
        match text {
            "p" => Self::P,
            "π" => Self::Pi,
            "Q" => Self::Q,
            "c" => Self::C,
            "s" => Self::S,
            _ => panic!("ITC Vol. D § 1.1.4.10.6: no tensor {text}"),
        }
    }

    fn exchangeable(self) -> bool {
        matches!(self, Self::C | Self::S)
    }

    /// ⊗ = k·(t11 − t12), with k as printed for each tensor (key on p. 28).
    fn cross_factor(self) -> f64 {
        match self {
            Self::P | Self::C => 0.5,
            Self::Pi => 1.0,
            Self::Q | Self::S => 2.0,
        }
    }

    /// The factor between the matrix element `t_αβ` (α, β = 1…6) and the tensor component `t_ijkl`
    /// (p. 27): none for p and c; 2 for π where β > 3; for s and Q, eq. (1.1.4.12), 2 for each of
    /// α, β above 3.
    fn matrix_factor(self, alpha: usize, beta: usize) -> f64 {
        let two = |x: usize| if x > 3 { 2.0 } else { 1.0 };
        match self {
            Self::P | Self::C => 1.0,
            Self::Pi => two(beta),
            Self::Q | Self::S => two(alpha) * two(beta),
        }
    }

    /// The factors of the two index pairs in Voigt's notation, as p. 27 defines the matrix.
    fn voigt_factors(self) -> [VoigtFactor; 2] {
        use VoigtFactor::{One, Two};
        match self {
            Self::P | Self::C => [One, One],
            Self::Pi => [One, Two],
            Self::Q | Self::S => [Two, Two],
        }
    }
}

struct Diagram {
    section: String,
    printed_groups: String,
    spherical: bool,
    tensors: Vec<Tensor4>,
    count: usize,
    links: Vec<Vec<(String, f64)>>,
    cross: Vec<String>,
    note: String,
}

/// The factor of a printed mark relative to the heavy dot it is linked to (key on p. 28): heavy
/// dot, ⊖, ⊕ (twice), ⊙ (minus twice).
const MARKS: [(char, f64); 4] = [('f', 1.0), ('o', -1.0), ('d', 2.0), ('m', -2.0)];

fn diagrams() -> Vec<Diagram> {
    table(
        "references/itc/vol-d-1.1.4.10.6-rank-4-forms.md",
        &[
            "Section",
            "Groups (as printed)",
            "Tensors",
            "Count",
            "Links",
            "Cross",
            "Note",
        ],
    )
    .rows
    .into_iter()
    .map(|r| Diagram {
        spherical: r[0] == "1.1.4.10.6.8",
        tensors: r[2]
            .split(',')
            .map(|t| Tensor4::printed(t.trim()))
            .collect(),
        count: r[3].parse().unwrap(),
        links: links(&r[4], 2, "123456", &MARKS),
        cross: r[5].split_whitespace().map(str::to_string).collect(),
        section: r[0].clone(),
        printed_groups: r[1].clone(),
        note: r[6].clone(),
    })
    .collect()
}

/// The index pair of α = 1…6 (Voigt's notation, § 1.1.4.10.2, p. 24): 11, 22, 33, 23, 31, 12.
const PAIR: [[usize; 2]; 6] = [[0, 0], [1, 1], [2, 2], [1, 2], [2, 0], [0, 1]];

/// The matrix elements `αβ` of a tensor over a basis: for each, its value in each basis tensor.
type Rows = BTreeMap<String, Vec<f64>>;

fn name(a: usize, b: usize) -> String {
    format!("{}{}", a + 1, b + 1)
}

/// The index, 0 to 5, of a pair of indices in Voigt's notation.
fn pair(i: u8, j: u8) -> usize {
    let (i, j) = (usize::from(i), usize::from(j));
    let is_it = |p: &[usize; 2]| *p == [i, j] || *p == [j, i];
    PAIR.iter().position(is_it).unwrap()
}

/// The matrix elements from the components, with the factors of p. 27.
fn matrix_rows(basis: &[Vec<f64>], tensor: Tensor4) -> Rows {
    let mut out = Rows::new();
    for (a, &[i, j]) in PAIR.iter().enumerate() {
        for (b, &[k, l]) in PAIR.iter().enumerate() {
            let flat = ((i * 3 + j) * 3 + k) * 3 + l;
            let factor = tensor.matrix_factor(a + 1, b + 1);
            out.insert(name(a, b), basis.iter().map(|r| factor * r[flat]).collect());
        }
    }
    out
}

/// The matrix elements from `to_voigt` with the factors of the tensor.
fn voigt_rows(basis: &[Vec<f64>], tensor: Tensor4, spec: TensorSpec) -> Rows {
    let matrices: Vec<[[f64; 6]; 6]> = basis
        .iter()
        .map(|row| {
            let t = Tensor::<3>::new(spec, row.clone()).unwrap();
            match t.to_voigt(&tensor.voigt_factors()).unwrap() {
                Voigt::SixBySix(m) => m,
                other => panic!("not 6 × 6: {other:?}"),
            }
        })
        .collect();
    let mut out = Rows::new();
    for a in 0..6 {
        for b in 0..6 {
            out.insert(name(a, b), matrices.iter().map(|m| m[a][b]).collect());
        }
    }
    out
}

/// Compares the matrix elements of a basis with a diagram for one of its tensors.
fn check_diagram(d: &Diagram, tensor: Tensor4, rows: &Rows, basis_len: usize, what: &str) {
    assert_eq!(basis_len, d.count, "{what}: independent components");
    // ⊗ = k (t11 − t12), in every basis tensor, and not zero.
    for cell in &d.cross {
        let (x, t11, t12) = (&rows[cell], &rows["11"], &rows["12"]);
        for n in 0..basis_len {
            let want = tensor.cross_factor() * (t11[n] - t12[n]);
            assert!(
                (x[n] - want).abs() < CLOSE,
                "{what}: ⊗ at {cell}: {} against {want}",
                x[n]
            );
        }
        assert!(
            x.iter().any(|v| v.abs() > CLOSE),
            "{what}: ⊗ at {cell} is zero"
        );
    }
    // c and s are drawn as the upper triangle; so is the one diagram for all five tensors (cubic
    // (ii), spherical), where the matrix of p, π and Q is read as symmetric (see the
    // transcription).
    let upper_only = d.tensors.iter().any(|t| t.exchangeable());
    if upper_only && !tensor.exchangeable() {
        for (cell, row) in rows {
            let mirrored: String = cell.chars().rev().collect();
            for (n, (x, y)) in row.iter().zip(&rows[&mirrored]).enumerate() {
                assert!(
                    (x - y).abs() < CLOSE,
                    "{what}: {cell} = {mirrored} in basis tensor {n}"
                );
            }
        }
    }
    // Every other cell: the marked ones are non-zero and linked as printed, the others vanish.
    let cells: Vec<(String, Vec<f64>)> = rows
        .iter()
        .filter(|(cell, _)| {
            let c: Vec<char> = cell.chars().collect();
            !d.cross.contains(cell) && (!upper_only || c[0] <= c[1])
        })
        .map(|(cell, row)| (cell.clone(), row.clone()))
        .collect();
    assert_scheme(&scheme_of(&cells), &printed_scheme(&d.links), what);
}

/// Compares the component classes of a form with a diagram for one of its tensors: the classes that
/// are independent with its links, those that are sums with its marks ⊗, k·(t11 − t12).
fn check_classes_of_diagram(
    d: &Diagram,
    tensor: Tensor4,
    setting: Setting<CrystalClass>,
    spec: TensorSpec,
    what: &str,
) {
    let upper_only = d.tensors.iter().any(|t| t.exchangeable());
    let (scheme, sums) = scheme_of_classes(setting.tensor_form(spec), |c| {
        let (a, b) = (pair(c[0], c[1]), pair(c[2], c[3]));
        let drawn = !upper_only || a <= b;
        drawn.then(|| (name(a, b), tensor.matrix_factor(a + 1, b + 1)))
    });
    assert_scheme(&scheme, &printed_scheme(&d.links), what);
    let k = tensor.cross_factor();
    let cross = BTreeMap::from([("11".to_string(), k), ("12".to_string(), -k)]);
    let want = d
        .cross
        .iter()
        .map(|cell| (cell.clone(), cross.clone()))
        .collect();
    assert_eq!(sums, want, "{what}: ⊗");
}

fn rank_4_spec(intrinsic: IntrinsicSymmetry) -> TensorSpec {
    TensorSpec::new(TensorRank::Four, TensorKind::Polar, intrinsic).unwrap()
}

/// ITC Vol. D § 1.1.4.10.6 (pp. 27–29): 30 diagrams; the link groups of each are as many as its
/// printed count, which is that of the table of counts for its section and groups.
#[test]
fn the_fourth_rank_diagrams_have_the_printed_counts() {
    let diagrams = diagrams();
    assert_eq!(diagrams.len(), 30);
    let counts = table(
        "references/itc/vol-d-table-1.1.4.10.6-rank-4-counts.md",
        &[
            "Section",
            "Groups (as printed)",
            "Count p",
            "Count c",
            "Note",
        ],
    );
    for d in &diagrams {
        let what = format!("{} {:?}", d.section, d.tensors);
        assert_eq!(d.links.len(), d.count, "{what}");
        let row = counts
            .rows
            .iter()
            .find(|r| r[0] == d.section)
            .unwrap_or_else(|| panic!("{what}: no row of counts"));
        assert_eq!(row[1], d.printed_groups, "{what}");
        for t in &d.tensors {
            let column = if t.exchangeable() { 3 } else { 2 };
            assert_eq!(d.count, row[column].parse::<usize>().unwrap(), "{what}");
        }
    }
    // The rows of counts cover the 32 classes once each.
    let mut all: Vec<CrystalClass> = counts
        .rows
        .iter()
        .filter(|r| r[1] != "all tensors (spherical system)")
        .flat_map(|r| classes_of(&r[1], r[0].starts_with("1.1.4.10.6.7")))
        .collect();
    assert_eq!(all.len(), 32);
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 32);
}

/// ITC Vol. D § 1.1.4.10.6 (pp. 27–29): every section draws each of the five tensors once; a cell
/// is marked at most once in a diagram, and every linked group has a heavy dot, to which the other
/// marks refer.
#[test]
fn every_section_draws_each_fourth_rank_tensor_once() {
    let diagrams = diagrams();
    let sections: BTreeSet<&str> = diagrams.iter().map(|d| d.section.as_str()).collect();
    assert_eq!(sections.len(), 12);
    for section in sections {
        let mut tensors: Vec<Tensor4> = diagrams
            .iter()
            .filter(|d| d.section == section)
            .flat_map(|d| d.tensors.iter().copied())
            .collect();
        tensors.sort();
        assert_eq!(
            tensors,
            [Tensor4::P, Tensor4::Pi, Tensor4::Q, Tensor4::C, Tensor4::S],
            "{section}"
        );
    }
    for d in &diagrams {
        let cells: Vec<&String> = d
            .links
            .iter()
            .flatten()
            .map(|(c, _)| c)
            .chain(&d.cross)
            .collect();
        let distinct: BTreeSet<&&String> = cells.iter().collect();
        assert_eq!(distinct.len(), cells.len(), "{} {:?}", d.section, d.tensors);
        for g in &d.links {
            assert!(
                g.iter().any(|&(_, f)| (f - 1.0).abs() < CLOSE),
                "{} {g:?}",
                d.section
            );
        }
    }
}

/// ITC Vol. D § 1.1.4.10.6 (pp. 27–29): every fourth-rank tensor of every class has the printed
/// form (cells, links, signs and factors of the 6 × 6 matrix, ⊗) in the ITC standard setting, read
/// from the basis with the factors of p. 27 and through `to_voigt` with the factors of the tensor.
#[test]
fn fourth_rank_tensors_have_the_printed_forms() {
    let mut checked = 0;
    for d in diagrams().iter().filter(|d| !d.spherical) {
        let groups = classes_of(&d.printed_groups, d.section.starts_with("1.1.4.10.6.7"));
        for &tensor in &d.tensors {
            let spec = rank_4_spec(if tensor.exchangeable() {
                IntrinsicSymmetry::SymmetricPairsExchangeable
            } else {
                IntrinsicSymmetry::SymmetricPairs
            });
            for &class in &groups {
                let what = format!("{} {class:?} {tensor:?}", d.section);
                let basis: Vec<Vec<f64>> = class
                    .standard_setting()
                    .tensor_form(spec)
                    .basis()
                    .iter()
                    .map(|r| r.to_vec())
                    .collect();
                check_diagram(d, tensor, &matrix_rows(&basis, tensor), basis.len(), &what);
                check_diagram(
                    d,
                    tensor,
                    &voigt_rows(&basis, tensor, spec),
                    basis.len(),
                    &format!("{what}, to_voigt"),
                );
                check_classes_of_diagram(d, tensor, class.standard_setting(), spec, &what);
                checked += 1;
            }
        }
    }
    // Five tensors for each of the 32 classes.
    assert_eq!(checked, 160);
}

/// ITC Vol. D § 1.1.4.10.6.8 (p. 29), the spherical system, for which there is no class: the two
/// isotropic tensors with both index pairs symmetric, λ `δ_ij` `δ_kl` and μ (`δ_ik` `δ_jl` + `δ_il` `δ_jk`),
/// written out by hand (an independent derivation), have the printed diagram for each of the five
/// tensors.
#[test]
fn the_isotropic_tensors_have_the_printed_spherical_form() {
    let delta = |i: usize, j: usize| if i == j { 1.0 } else { 0.0 };
    let build = |f: &dyn Fn(usize, usize, usize, usize) -> f64| -> Vec<f64> {
        (0..81)
            .map(|n| f(n / 27, (n / 9) % 3, (n / 3) % 3, n % 3))
            .collect()
    };
    let isotropic = vec![
        build(&|i, j, k, l| delta(i, j) * delta(k, l)),
        build(&|i, j, k, l| delta(i, k) * delta(j, l) + delta(i, l) * delta(j, k)),
    ];
    // They are isotropic: unchanged by a rotation about an axis in no special direction.
    let (x, y, z, angle) = (1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 0.7_f64);
    let (c, s, t) = (angle.cos(), angle.sin(), 1.0 - angle.cos());
    let rotation = OrthogonalMatrix::new([
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ])
    .unwrap();
    let spec = rank_4_spec(IntrinsicSymmetry::SymmetricPairs);
    for tensor in &isotropic {
        let rotated = Tensor::<3>::new(spec, tensor.clone())
            .unwrap()
            .rotated(&rotation)
            .unwrap();
        for (a, b) in rotated.components().iter().zip(tensor) {
            assert!((a - b).abs() < CLOSE, "{a} against {b}");
        }
    }
    let diagrams = diagrams();
    let spherical: Vec<&Diagram> = diagrams.iter().filter(|d| d.spherical).collect();
    assert_eq!(spherical.len(), 1);
    let d = spherical[0];
    assert_eq!(d.tensors.len(), 5);
    for &tensor in &d.tensors {
        let rows = matrix_rows(&isotropic, tensor);
        check_diagram(d, tensor, &rows, 2, &format!("spherical {tensor:?}"));
    }
}

/// The Cartesian axis of a printed `Oxk`.
fn cartesian_axis(name: &str) -> [f64; 3] {
    let k: usize = name
        .strip_prefix("Ox")
        .and_then(|k| k.parse().ok())
        .unwrap_or_else(|| panic!("an axis Oxk: {name}"));
    std::array::from_fn(|i| if i + 1 == k { 1.0 } else { 0.0 })
}

/// A printed orientation (`twofold axis parallel to Ox1`, `mirror perpendicular to Ox1`) as the
/// element and its Cartesian axis, the normal of a mirror, with the remark printed after it in
/// brackets (`twofold axis at 45°`), if any.
fn orientation(text: &str) -> (Element, [f64; 3], Option<&str>) {
    let (text, remark) = match text.split_once(" (") {
        Some((text, remark)) => (text, Some(remark.trim_end_matches(')'))),
        None => (text, None),
    };
    let (element, axis) = if let Some(axis) = text.strip_prefix("twofold axis parallel to ") {
        ("2", axis)
    } else if let Some(axis) = text.strip_prefix("mirror perpendicular to ") {
        ("m", axis)
    } else {
        panic!("unread orientation {text}")
    };
    (Element::parse(element), cartesian_axis(axis), remark)
}

/// ITC Vol. D § 1.1.4.10.4 (pp. 25–26) prints the orientation of the diagrams of 2, 32, 3m and,
/// twice, -42m. Each printed orientation names one setting of its group, the one that holds the
/// element along the printed axis: of 2, 32 and 3m and the first of -42m the ITC standard
/// setting, of the second of -42m, a mirror perpendicular to Ox1 with the twofold axis at 45°,
/// the setting -4m2. Where print gives a group one orientation, the diagrams of § 1.1.4.10.6
/// (pp. 27–29), which give their groups none, draw it with the other groups of their diagrams in
/// that orientation: the standard setting of each group of such a diagram holds the element along
/// the printed axis where it holds the element at all, so that 32, 3m and -3m are the standard
/// settings 321, 3m1 and -3m1.
#[test]
fn every_printed_orientation_of_a_diagram_names_one_setting_of_its_group() {
    let doc = Document::parse(&common::read("references/itc/vol-d-1.1.4.10-voigt.md"));
    let printed = doc
        .section("Orientations of the diagrams of § 1.1.4.10.4")
        .expect("the orientations of § 1.1.4.10.4")
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(printed.header, ["Diagram", "Group", "Orientation"]);
    let orientations_of = |group: &str| printed.rows.iter().filter(|r| r[1] == group).count();
    let diagrams = diagrams();
    let mut named: Vec<(String, Setting<CrystalClass>)> = Vec::new();
    let mut checked = 0;
    for row in &printed.rows {
        let (element, axis, remark) = orientation(&row[2]);
        let class = class_of(&row[1], false);
        let holding: Vec<Setting<CrystalClass>> = class
            .settings()
            .iter()
            .copied()
            // The axes of the standard setting: hexagonal axes for the trigonal groups.
            .filter(|s| s.axes() == class.standard_setting().axes())
            .filter(|&s| has_element(s, element, Some(axis)))
            .collect();
        assert_eq!(holding.len(), 1, "{} {}: one setting", row[0], row[2]);
        let s = holding[0];
        if let Some(remark) = remark {
            // `twofold axis at 45°`: a twofold axis at that angle to Ox1, normal to Ox3.
            let angle: f64 = remark
                .strip_prefix("twofold axis at ")
                .and_then(|a| a.strip_suffix('°'))
                .unwrap_or_else(|| panic!("unread remark {remark}"))
                .parse()
                .unwrap();
            let (c, d) = (angle.to_radians().cos(), angle.to_radians().sin());
            assert!(
                [[c, d, 0.0], [c, -d, 0.0]].iter().any(|&u| has_element(
                    s,
                    Element::parse("2"),
                    Some(u)
                )),
                "{} {}: {remark}",
                row[0],
                row[2]
            );
        }
        assert!(
            !named.iter().any(|(_, other)| *other == s),
            "{}: two orientations name {s}",
            row[0]
        );
        named.push((row[0].clone(), s));
        if orientations_of(&row[1]) != 1 {
            continue;
        }
        assert_eq!(s, class.standard_setting(), "{} {}", row[0], row[2]);
        for d in diagrams
            .iter()
            .filter(|d| d.printed_groups.split(", ").any(|g| g == row[1]))
        {
            for g in d.printed_groups.split(", ") {
                let s = class_of(g, false).standard_setting();
                if has_element(s, element, None) {
                    assert!(
                        has_element(s, element, Some(axis)),
                        "{} {g}: {}",
                        d.section,
                        row[2]
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0);
    // Of a group with several printed orientations, one names the standard setting.
    for row in printed.rows.iter().filter(|r| orientations_of(&r[1]) > 1) {
        let standard = class_of(&row[1], false).standard_setting();
        assert!(named.iter().any(|(_, s)| *s == standard), "{}", row[1]);
    }
}

/// ITC Vol. D § 1.1.4.10.6.2 (p. 27): the monoclinic diagrams, drawn with the orientation their
/// note prints ("twofold axis parallel to Ox2"), are the ITC standard setting of that frame.
#[test]
fn the_monoclinic_diagrams_are_the_standard_setting() {
    let mut checked = 0;
    for d in diagrams() {
        let Some(frame) = d.note.strip_prefix("twofold axis ") else {
            continue;
        };
        for g in d.printed_groups.split(", ") {
            let class = class_of(g, false);
            assert_eq!(
                setting_of(class, frame),
                class.standard_setting(),
                "{} {g}",
                d.section
            );
            checked += 1;
        }
    }
    assert!(checked > 0);
}

// --- Yariv Table 16.1: the nonlinear optical tensor ----------------------------------------------

struct YarivPanel {
    panel: String,
    groups: Vec<CrystalClass>,
    count: usize,
    links: Vec<Vec<(String, f64)>>,
}

fn yariv_panels() -> Vec<YarivPanel> {
    table(
        "references/yariv/table-16.1.md",
        &[
            "Id", "Panel", "Groups", "Count", "Links", "Evidence", "Note",
        ],
    )
    .rows
    .into_iter()
    .map(|r| YarivPanel {
        groups: classes_of(&r[2], false),
        count: r[3].parse().unwrap(),
        links: links(&r[4], 2, "123456", &[('f', 1.0), ('o', -1.0)]),
        panel: r[1].clone(),
    })
    .collect()
}

/// The setting a panel of Yariv is drawn in: the one with the twofold axis along `x_n` (`2∥xn`) or
/// the mirror normal to it (`m-perp-xn`) that the panel names, found from the Cartesian
/// operations; the ITC standard setting where the panel names no orientation. A panel marked
/// "(standard orientation)" is drawn in the standard setting. The settings with rhombohedral axes
/// are left out: their basis is the obverse one of the same hexagonal cell, so that they have the
/// Cartesian operations of the setting with hexagonal axes and cannot be told from it.
fn yariv_setting(class: CrystalClass, panel: &str) -> Setting<CrystalClass> {
    let Some((_, orientation)) = panel.split_once(", ") else {
        return class.standard_setting();
    };
    let (element, standard) = match orientation.split_once(" (") {
        Some((element, rest)) => {
            assert_eq!(rest, "standard orientation)", "{panel}");
            (element, true)
        }
        None => (orientation, false),
    };
    let (sign, axis) = if let Some(axis) = element.strip_prefix("2∥x") {
        (1.0, axis)
    } else if let Some(axis) = element.strip_prefix("m-perp-x") {
        (-1.0, axis)
    } else {
        panic!("{panel}: unread orientation");
    };
    let n: usize = axis.parse::<usize>().unwrap() - 1;
    let diagonal: [f64; 3] = std::array::from_fn(|i| if i == n { sign } else { -sign });
    let found: Vec<Setting<CrystalClass>> = class
        .settings()
        .iter()
        .copied()
        .filter(|s| s.axes() != Some(AxialSystem::Rhombohedral))
        .filter(|&s| has_diagonal_operation(s, diagonal))
        .collect();
    assert_eq!(found.len(), 1, "{panel}: the settings of the orientation");
    if standard {
        assert_eq!(found[0], class.standard_setting(), "{panel}");
    }
    found[0]
}

/// Yariv Table 16.1 (pp. 410–411): the panels cover the 21 classes without a centre of symmetry,
/// those of 2, m, 3m and −6m2 in two orientations, and the printed number of independent moduli
/// of each is its number of link groups.
#[test]
fn the_nonlinear_optical_panels_cover_the_acentric_classes() {
    let panels = yariv_panels();
    assert_eq!(panels.len(), 24);
    let mut covered: BTreeMap<CrystalClass, usize> = BTreeMap::new();
    for p in &panels {
        assert_eq!(p.links.len(), p.count, "{}", p.panel);
        for &class in &p.groups {
            *covered.entry(class).or_default() += 1;
        }
    }
    let acentric: BTreeSet<CrystalClass> = CrystalClass::ALL
        .iter()
        .copied()
        .filter(|c| !c.is_centrosymmetric())
        .collect();
    assert_eq!(covered.keys().copied().collect::<BTreeSet<_>>(), acentric);
    let twice: Vec<CrystalClass> = covered
        .iter()
        .filter(|&(_, &n)| n == 2)
        .map(|(&c, _)| c)
        .collect();
    assert_eq!(
        twice,
        [
            CrystalClass::_2,
            CrystalClass::M,
            CrystalClass::_3M,
            CrystalClass::Bar6M2
        ]
    );
}

/// Yariv Table 16.1 (pp. 410–411): the tensor `d_ijk` of second-harmonic generation, the tensor of
/// the piezoelectric property, has the printed moduli, links and signs in the orientation of each
/// panel, read without a Voigt factor (the cell iμ is the component `d_i(jk)` itself).
#[test]
fn the_nonlinear_optical_tensor_has_the_printed_forms() {
    let spec = TensorProperty::Piezoelectric.spec();
    let mut checked = 0;
    for p in yariv_panels() {
        let want = printed_scheme(&p.links);
        for &class in &p.groups {
            let s = yariv_setting(class, &p.panel);
            let what = format!("{} {class:?} {s:?}", p.panel);
            let basis = s.tensor_form(spec).basis();
            assert_eq!(basis.len(), p.count, "{what}: independent moduli");
            let cells: Vec<(String, Vec<f64>)> = (0..3)
                .flat_map(|i| (0..6).map(move |a| (i, a)))
                .map(|(i, a)| {
                    let [j, k] = PAIR[a];
                    (
                        name(i, a),
                        basis.iter().map(|row| row[9 * i + 3 * j + k]).collect(),
                    )
                })
                .collect();
            assert_scheme(&scheme_of(&cells), &want, &what);
            let (scheme, sums) = scheme_of_classes(s.tensor_form(spec), |c| {
                Some((name(c[0].into(), pair(c[1], c[2])), 1.0))
            });
            assert_scheme(&scheme, &want, &what);
            assert!(sums.is_empty(), "{what}: {sums:?}");
            checked += 1;
        }
    }
    assert_eq!(checked, 25);
}

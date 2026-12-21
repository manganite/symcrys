//! The tensor forms of R. R. Birss, _Symmetry and Magnetism_ (1966), a second print check
//! (`GUIDE.md` §2), read from `references/birss/`: the symbol classes of the 32 point groups of
//! Table 4a (pp. 56–57), the forms of tensors of rank 0 to 4 of each symbol class of Tables
//! 4b–4f (pp. 58–66), and the symbol classes of the i- and c-tensors of the 90 magnetic point
//! groups of Table 7 (pp. 103–108, with the text of pp. 102 and 109–110).
//!
//! Birss's tensors have no intrinsic symmetry; an i-tensor is time-even, a c-tensor time-odd (p.
//! 102, as Table 7's head note quotes it); a polar tensor transforms with W⊗…⊗W and an axial one
//! with det(W)·W⊗…⊗W, as the crate's of the same name: Table 4a gives -1 the axial tensors of odd
//! rank (`A_n`) and none of even rank (`-`), which only the factor det(W) gives. A row of Tables
//! 4b–4f states each component as 0, as itself (free), or as a sum of components; the form is the
//! space of the tensors that satisfy these relations. It is in Birss's frame, the frame of the
//! operations of Tables 3 and 6 (`birss_groups_reference.rs`), whose axes Table 4a states. Each
//! form is carried into the Cartesian frame of the crate's standard setting by the change of frame
//! Q found from the operations alone (`common::birss::frame_onto`), never from a tensor form of the
//! crate, and is there the crate's form: the same space.
//!
//! A symbol of Table 7 in parentheses is the form of its symbol class in other axes (p. 110). The
//! source of each symbol, the group itself for i-tensors and the associated groups A and B for
//! c-tensors, is built from Birss's operations; a change of frame P found from the operations
//! carries the group of its class in Table 3 onto it, and its form is that of Table 4 carried by
//! P.

mod common;

use std::collections::BTreeMap;
use std::str::FromStr;

use common::birss::{
    self, Class3, M3, Magnetic6, Op, Operator, TABLE_4A, TABLE_7, TABLE_7_HEADER, class_of,
    element, frame_onto, ops_of, same_group, table_3, table_6,
};
use common::markdown::Document;
use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{
    IntrinsicSymmetry, MagneticTensorSpec, OrthogonalMatrix, Tensor, TensorKind, TensorRank,
    TensorSpec, TimeParity,
};

const FORMS: [&str; 5] = [
    "references/birss/table-4b.md",
    "references/birss/table-4c.md",
    "references/birss/table-4d.md",
    "references/birss/table-4e.md",
    "references/birss/table-4f.md",
];

/// The smallest pivot of an elimination taken as non-zero.
const PIVOT: f64 = 1e-9;

// --- Linear algebra on forms -------------------------------------------------------------------

/// The reduced row echelon form of a list of vectors of `dim` entries, by elimination with partial
/// pivoting: its rows and the column of the pivot of each.
fn echelon(vectors: &[Vec<f64>], dim: usize) -> (Vec<Vec<f64>>, Vec<usize>) {
    let mut rows: Vec<Vec<f64>> = vectors.to_vec();
    let mut pivots = Vec::new();
    for c in 0..dim {
        let r = pivots.len();
        let Some(p) =
            (r..rows.len()).max_by(|&a, &b| rows[a][c].abs().total_cmp(&rows[b][c].abs()))
        else {
            break;
        };
        if rows[p][c].abs() < PIVOT {
            continue;
        }
        rows.swap(r, p);
        let f = rows[r][c];
        for x in &mut rows[r] {
            *x /= f;
        }
        let pivot = rows[r].clone();
        for (k, row) in rows.iter_mut().enumerate() {
            if k != r {
                let f = row[c];
                for (x, y) in row.iter_mut().zip(&pivot) {
                    *x -= f * y;
                }
            }
        }
        pivots.push(c);
    }
    (rows, pivots)
}

/// The rank of a list of vectors of `dim` entries.
fn rank(vectors: &[Vec<f64>], dim: usize) -> usize {
    echelon(vectors, dim).1.len()
}

/// Whether two bases span the same space.
fn same_space(a: &[Vec<f64>], b: &[Vec<f64>], dim: usize) -> bool {
    let both: Vec<Vec<f64>> = a.iter().chain(b).cloned().collect();
    a.len() == b.len()
        && rank(a, dim) == a.len()
        && rank(b, dim) == b.len()
        && rank(&both, dim) == a.len()
}

/// A basis of the vectors that satisfy every relation (each a row, the relation `row · t = 0`):
/// one basis vector per column without a pivot in the reduced row echelon form.
fn null_space(relations: &[Vec<f64>], dim: usize) -> Vec<Vec<f64>> {
    let (rows, pivots) = echelon(relations, dim);
    (0..dim)
        .filter(|c| !pivots.contains(c))
        .map(|free| {
            let mut v = vec![0.0; dim];
            v[free] = 1.0;
            for (k, &p) in pivots.iter().enumerate() {
                v[p] = -rows[k][free];
            }
            v
        })
        .collect()
}

fn spec(rank: usize, kind: TensorKind) -> TensorSpec {
    TensorSpec::new(
        TensorRank::try_from(rank).unwrap(),
        kind,
        IntrinsicSymmetry::General,
    )
    .unwrap()
}

/// The basis carried into the frame whose axes are the rows of Q: t′ = Q⊗…⊗Q t.
fn carried(basis: &[Vec<f64>], q: &M3, rank: usize, kind: TensorKind) -> Vec<Vec<f64>> {
    let q = OrthogonalMatrix::new(*q).unwrap();
    basis
        .iter()
        .map(|v| {
            Tensor::<3>::new(spec(rank, kind), v.clone())
                .unwrap()
                .rotated(&q)
                .unwrap()
                .components()
                .to_vec()
        })
        .collect()
}

fn dim(rank: usize) -> usize {
    3usize.pow(u32::try_from(rank).unwrap())
}

// --- Tables 4b–4f: the forms of the symbol classes ---------------------------------------------

/// A sum of components with signs `±1`; a component is its indices (`x`, `y`, `z` = 0, 1, 2).
type Sum = Vec<(f64, Vec<usize>)>;

fn indices(text: &str) -> Vec<usize> {
    text.chars()
        .map(|c| match c {
            'x' => 0,
            'y' => 1,
            'z' => 2,
            _ => panic!("unreadable component: {text}"),
        })
        .collect()
}

fn flat(indices: &[usize]) -> usize {
    indices.iter().fold(0, |n, i| 3 * n + i)
}

/// A cell: `0`, or a sum of components each with an optional minus sign (`-xxxy`,
/// `yyxx+xyyx+yxyx`). At rank 0 the component `x` is the scalar.
fn cell(text: &str, rank: usize) -> Sum {
    if text == "0" {
        return Vec::new();
    }
    text.split('+')
        .map(|term| {
            let (sign, body) = match term.strip_prefix('-') {
                Some(rest) => (-1.0, rest),
                None => (1.0, term),
            };
            let i = if rank == 0 {
                assert_eq!(body, "x", "unreadable scalar: {text}");
                Vec::new()
            } else {
                indices(body)
            };
            assert_eq!(i.len(), rank, "a component of rank {rank}: {text}");
            (sign, i)
        })
        .collect()
}

fn permutations(positions: &[usize]) -> Vec<Vec<usize>> {
    if positions.is_empty() {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for (k, &p) in positions.iter().enumerate() {
        let rest: Vec<usize> = positions
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != k)
            .map(|(_, &q)| q)
            .collect();
        for mut tail in permutations(&rest) {
            tail.insert(0, p);
            out.push(tail);
        }
    }
    out
}

/// A column header: its component and the permutations of index positions its annotation names
/// (Birss, text below Table 4a, pp. 56–57: `xz(2)`, `xxy(3)`, `xxxz(4)` all permutations;
/// `yxxx(x·3)` the first three, the last kept; `xxyy(x:3)` the last three, the first kept;
/// `xxyz(c4)` the cyclic ones; `zzxy(xy:6)` those that keep x before y), each given as the order
/// of the old positions, and the number of components it says. At rank 0 the header `x` is the
/// scalar.
fn column(header: &str, rank: usize) -> (Vec<usize>, Vec<Vec<usize>>, usize) {
    if rank == 0 {
        assert_eq!(header, "x", "the scalar");
        return (Vec::new(), vec![Vec::new()], 1);
    }
    let (name, note) = match header.split_once('(') {
        Some((name, rest)) => (name, rest.strip_suffix(')').expect("a closing bracket")),
        None => (header, ""),
    };
    let n = name.len();
    let component = indices(name);
    assert_eq!(n, rank, "{header}: a component of rank {rank}");
    let all: Vec<usize> = (0..n).collect();
    let (perms, count) = match note {
        "" => (vec![all], 1),
        "2" | "3" | "4" => (permutations(&all), note.parse().unwrap()),
        "x·3" | "y·3" => {
            assert_eq!(&name[n - 1..], &note[..1], "{header}: the index kept");
            let perms = permutations(&all[..n - 1])
                .into_iter()
                .map(|mut p| {
                    p.push(n - 1);
                    p
                })
                .collect();
            (perms, 3)
        }
        "x:3" | "y:3" | "z:3" => {
            assert_eq!(&name[..1], &note[..1], "{header}: the index kept");
            let perms = permutations(&all[1..])
                .into_iter()
                .map(|mut p| {
                    p.insert(0, 0);
                    p
                })
                .collect();
            (perms, 3)
        }
        "c4" => (
            (0..n)
                .map(|k| (0..n).map(|i| (i + k) % n).collect())
                .collect(),
            4,
        ),
        "xy:6" | "yx:6" => {
            let (first, second) = if note == "xy:6" {
                ('x', 'y')
            } else {
                ('y', 'x')
            };
            let perms = permutations(&all)
                .into_iter()
                .filter(|p| {
                    let image: String = p.iter().map(|&i| name.as_bytes()[i] as char).collect();
                    image.find(first) < image.find(second)
                })
                .collect();
            (perms, 6)
        }
        _ => panic!("unread annotation: {header}"),
    };
    (component, perms, count)
}

fn permuted(indices: &[usize], perm: &[usize]) -> Vec<usize> {
    perm.iter().map(|&i| indices[i]).collect()
}

/// The relations of a row: for each component of each column, the component less the sum its
/// cell gives, by the same permutation of positions (Birss's rule of the columns). A component
/// given as itself is free and gives none. Every component of the rank is given once.
fn relations(columns: &[(String, String)], rank: usize, what: &str) -> Vec<Vec<f64>> {
    let d = dim(rank);
    let mut given: BTreeMap<Vec<usize>, Sum> = BTreeMap::new();
    for (header, text) in columns {
        let (component, perms, count) = column(header, rank);
        let value = cell(text, rank);
        let mut images: BTreeMap<Vec<usize>, Sum> = BTreeMap::new();
        for p in &perms {
            let image = permuted(&component, p);
            let mut sum: Sum = value.iter().map(|(s, c)| (*s, permuted(c, p))).collect();
            sum.sort_by(|a, b| a.1.cmp(&b.1));
            if let Some(before) = images.get(&image) {
                assert_eq!(
                    before, &sum,
                    "{what} {header}: {text} is no function of {image:?}"
                );
            }
            images.insert(image, sum);
        }
        assert_eq!(images.len(), count, "{what} {header}: the components");
        for (image, sum) in images {
            assert!(
                given.insert(image.clone(), sum).is_none(),
                "{what} {header}: {image:?} given twice"
            );
        }
    }
    assert_eq!(given.len(), d, "{what}: every component of rank {rank}");
    given
        .into_iter()
        .filter(|(c, sum)| !(sum.len() == 1 && sum[0].0 > 0.0 && &sum[0].1 == c))
        .map(|(c, sum)| {
            let mut row = vec![0.0; d];
            row[flat(&c)] += 1.0;
            for (s, t) in sum {
                row[flat(&t)] -= s;
            }
            row
        })
        .collect()
}

/// The form of each symbol class (`A`–`U`) at each rank 0–4, in its axes of Table 4a.
struct Forms(BTreeMap<(char, usize), Vec<Vec<f64>>>);

impl Forms {
    fn read() -> Self {
        let mut forms = BTreeMap::new();
        for (rank, file) in FORMS.iter().enumerate() {
            let tables = Document::parse(&common::read(file)).tables().unwrap();
            let mut rows: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
            for t in &tables {
                for r in &t.rows {
                    let columns = rows.entry(r[0].clone()).or_default();
                    columns.extend(t.header[1..].iter().cloned().zip(r[1..].iter().cloned()));
                }
            }
            assert_eq!(rows.len(), 21, "{file}: the symbol classes A–U");
            for (label, columns) in rows {
                let mut chars = label.chars();
                let letter = chars.next().unwrap();
                assert_eq!(chars.as_str(), rank.to_string(), "{file}: {label}");
                let what = format!("{file} {label}");
                let basis = null_space(&relations(&columns, rank, &what), dim(rank));
                forms.insert((letter, rank), basis);
            }
        }
        Self(forms)
    }

    /// The form of a symbol class at a rank; of none, the zero tensor alone.
    fn get(&self, letter: Option<char>, rank: usize) -> Vec<Vec<f64>> {
        letter.map_or_else(Vec::new, |l| self.0[&(l, rank)].clone())
    }
}

// --- Table 4a: the symbol classes of the 32 classes --------------------------------------------

/// The four kinds of tensors of Table 4a, in its column order: (polar, even).
const KINDS: [(TensorKind, bool); 4] = [
    (TensorKind::Polar, true),
    (TensorKind::Axial, true),
    (TensorKind::Polar, false),
    (TensorKind::Axial, false),
];

fn ranks(even: bool) -> &'static [usize] {
    if even { &[0, 2, 4] } else { &[1, 3] }
}

/// A symbol class as Tables 4a and 7 print it, `A_m` or `A_n` for even or odd rank, `-` for a
/// tensor that vanishes; its letter.
fn letter(text: &str, even: bool) -> Option<char> {
    if text == "-" {
        return None;
    }
    let suffix = if even { "_m" } else { "_n" };
    let body = text
        .strip_suffix(suffix)
        .unwrap_or_else(|| panic!("unreadable symbol class: {text}"));
    let mut chars = body.chars();
    let l = chars.next().filter(|c| c.is_ascii_uppercase() && *c <= 'U');
    assert!(
        l.is_some() && chars.next().is_none(),
        "unreadable symbol class: {text}"
    );
    l
}

struct Row4a {
    system: String,
    symbol: String,
    orientation: String,
    letters: [Option<char>; 4],
}

fn table_4a() -> Vec<Row4a> {
    let t = birss::table(TABLE_4A, &birss::TABLE_4A_HEADER);
    t.rows
        .iter()
        .map(|r| Row4a {
            system: r[0].clone(),
            symbol: r[1].clone(),
            orientation: r[2].clone(),
            letters: [0, 1, 2, 3].map(|k| letter(&r[3 + k], KINDS[k].1)),
        })
        .collect()
}

/// The row of Table 4a of each class of Table 3, in the order of Table 3.
fn rows_4a(classes: &[Class3]) -> Vec<Row4a> {
    let mut rows = table_4a();
    assert_eq!(rows.len(), 32);
    classes
        .iter()
        .map(|c| {
            let k = rows
                .iter()
                .position(|r| r.symbol == c.short)
                .unwrap_or_else(|| panic!("{TABLE_4A}: no row {}", c.short));
            assert_eq!(rows[k].system, c.system, "{TABLE_4A}: {}", c.short);
            rows.remove(k)
        })
        .collect()
}

/// Birss Table 4a (pp. 56–57): the orientation of the reference axes of each class (`4//z, 2//y`:
/// a fourfold axis along z, a twofold one along y; `-2//y` a mirror normal to y) holds for the
/// operations of Table 3, with the errata of Table 3 applied: Tables 3 and 4 have one frame.
#[test]
fn the_axes_of_table_4a_are_those_of_the_operations_of_table_3() {
    let classes = table_3();
    let rows = rows_4a(&classes);
    let mut checked = 0;
    for (c, r) in classes.iter().zip(&rows) {
        if r.orientation == "any" {
            assert!(c.system == "Triclinic", "{}", c.short);
            continue;
        }
        for statement in r.orientation.split(", ") {
            let (op, axis) = statement
                .split_once("//")
                .unwrap_or_else(|| panic!("unreadable orientation: {statement}"));
            let order = op.trim_start_matches('-');
            let both = if order == "2" { "" } else { "±" };
            let operator = Operator::parse(&format!("{both}{op}_{axis}"));
            let found = c
                .group
                .iter()
                .filter(|o| operator.names(&element(o)))
                .count();
            assert_eq!(found, operator.count, "{}: {statement}", c.short);
            checked += 1;
        }
    }
    // The comparisons made, a count of the transcription, not a printed number.
    assert_eq!(checked, 49);
}

/// Birss Table 4a (pp. 56–57): the row of -1 prints a symbol class for the tensors that do not
/// vanish and `-` for those that do. Under the inversion det(W)·W⊗…⊗W is (−1)ⁿ⁺¹ and W⊗…⊗W is
/// (−1)ⁿ: Birss's axial tensors take the factor det(W) and his polar ones do not, as the crate's
/// of the same name do, where -1 leaves the tensors of each kind and parity of rank that do not
/// vanish.
#[test]
fn birss_axial_tensors_take_the_determinant_as_the_crates() {
    let row = table_4a()
        .into_iter()
        .find(|r| r.symbol == "-1")
        .expect("a row -1");
    let inversion = CrystalClass::from_str("-1").unwrap().standard_setting();
    let mut vanishing = [false, false];
    for (k, &(kind, even)) in KINDS.iter().enumerate() {
        for &rank in ranks(even) {
            let vanishes = inversion.tensor_form(spec(rank, kind)).basis().is_empty();
            assert_eq!(
                row.letters[k].is_none(),
                vanishes,
                "-1: {kind:?} of rank {rank}"
            );
            vanishing[usize::from(vanishes)] = true;
        }
    }
    // Both cases occur.
    assert_eq!(vanishing, [true, true]);
}

/// Birss Tables 4a–4f (pp. 56–66): every tensor of rank 0 to 4, polar and axial, of every class,
/// in Birss's frame and carried into the frame of the crate's standard setting, is the crate's
/// form there (the crate's tensors of no intrinsic symmetry).
#[test]
fn the_tensors_of_the_32_classes_have_the_forms_of_tables_4b_to_4f() {
    let classes = table_3();
    let rows = rows_4a(&classes);
    let forms = Forms::read();
    let mut checked = 0;
    for (c, r) in classes.iter().zip(&rows) {
        let class = CrystalClass::from_str(&c.short).unwrap();
        let q = frame_onto(
            &c.group,
            &ops_of(class.standard_setting().cartesian_operations()),
        )
        .unwrap_or_else(|| panic!("{}: no frame onto the standard setting", c.short));
        for (k, &(kind, even)) in KINDS.iter().enumerate() {
            for &rank in ranks(even) {
                let what = format!("{} {kind:?} rank {rank} ({:?})", c.short, r.letters[k]);
                let birss = carried(&forms.get(r.letters[k], rank), &q, rank, kind);
                let own: Vec<Vec<f64>> = class
                    .standard_setting()
                    .tensor_form(spec(rank, kind))
                    .basis()
                    .iter()
                    .map(|b| b.to_vec())
                    .collect();
                assert!(
                    same_space(&birss, &own, dim(rank)),
                    "{what}: {} parameters in Birss, {} in the crate",
                    birss.len(),
                    own.len()
                );
                checked += 1;
            }
        }
    }
    // The comparisons made, a count of the transcription, not a printed number.
    assert_eq!(checked, 320);
}

// --- Table 7: the magnetic point groups --------------------------------------------------------

/// The columns of the tensors of Table 7, in its order: i-tensors, then c-tensors, each polar
/// even, axial even, polar odd, axial odd.
const TENSORS: [(TimeParity, TensorKind, bool); 8] = [
    (TimeParity::Even, TensorKind::Polar, true),
    (TimeParity::Even, TensorKind::Axial, true),
    (TimeParity::Even, TensorKind::Polar, false),
    (TimeParity::Even, TensorKind::Axial, false),
    (TimeParity::Odd, TensorKind::Polar, true),
    (TimeParity::Odd, TensorKind::Axial, true),
    (TimeParity::Odd, TensorKind::Polar, false),
    (TimeParity::Odd, TensorKind::Axial, false),
];

/// The groups whose tensors a column of Table 7 has the form of (text of pp. 102, 109–110): the
/// group with time reversal dropped for i-tensors; for c-tensors A, the operations without time
/// reversal and −1 times the others (eq. (3.24)), for polar ones of odd rank and axial ones of even
/// rank; B, the rotation parts det·W of the operations without time reversal and −det·W of the
/// others, for the remaining two, whose form is that of the other kind of B (axial of even rank
/// for polar c-tensors, polar of odd rank for axial ones).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Family,
    A,
    B,
}

/// The source of each tensor column of Table 7, and the column of Table 4a whose symbol class it
/// takes.
const SOURCES: [(Source, usize); 8] = [
    (Source::Family, 0),
    (Source::Family, 1),
    (Source::Family, 2),
    (Source::Family, 3),
    (Source::B, 1),
    (Source::A, 1),
    (Source::A, 2),
    (Source::B, 2),
];

fn distinct(ops: Vec<Op>) -> Vec<Op> {
    let mut out: Vec<Op> = Vec::new();
    for op in ops {
        if !out.iter().any(|o| o.close(&op)) {
            out.push(op);
        }
    }
    out
}

fn source_group(group: &[Op], source: Source) -> Vec<Op> {
    distinct(
        group
            .iter()
            .map(|op| {
                let sign = match source {
                    Source::Family => 1.0,
                    Source::A => {
                        if op.primed {
                            -1.0
                        } else {
                            1.0
                        }
                    }
                    Source::B => {
                        let d = birss::det(&op.matrix);
                        if op.primed { -d } else { d }
                    }
                };
                Op {
                    matrix: birss::scaled(&op.matrix, sign),
                    primed: false,
                }
            })
            .collect(),
    )
}

/// An entry of Table 7 in or out of Birss's parentheses.
fn bracketed(text: &str) -> (&str, bool) {
    match text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        Some(inner) => (inner, true),
        None => (text, false),
    }
}

/// The 90 rows of Table 7, their cells in the order of its columns, with the errata the
/// transcription records (the table of its section "Errata of the book").
fn table_7() -> Vec<Vec<String>> {
    let mut t = birss::table(TABLE_7, &TABLE_7_HEADER);
    let applied = birss::apply_errata(
        TABLE_7,
        &mut t,
        "Group",
        "Magnetic point group (International)",
    );
    assert_eq!(applied, 5);
    t.rows
}

/// The row of Table 6 of the group a row of Table 7 names.
fn row_6<'a>(groups: &'a [Magnetic6], symbol: &str) -> &'a Magnetic6 {
    let (name, _) = bracketed(symbol);
    groups
        .iter()
        .find(|g| g.symbol == name)
        .unwrap_or_else(|| panic!("{TABLE_7}: {symbol} is no group of Table 6"))
}

/// Whether the form of a symbol class at any rank of its parity changes under P. Any P that carries
/// the group of the class onto the source gives the same answer, as any frame of
/// `common::birss::frame_onto` does.
fn turned_by(forms: &Forms, letter: Option<char>, even: bool, kind: TensorKind, p: &M3) -> bool {
    ranks(even).iter().any(|&rank| {
        let basis = forms.get(letter, rank);
        !same_space(&carried(&basis, p, rank, kind), &basis, dim(rank))
    })
}

/// What Tables 3, 4a, 4b–4f and 6 give for the cells of Table 7.
struct Sources {
    classes: Vec<Class3>,
    rows: Vec<Row4a>,
    groups: Vec<Magnetic6>,
    forms: Forms,
}

impl Sources {
    fn read() -> Self {
        let classes = table_3();
        let rows = rows_4a(&classes);
        Self {
            classes,
            rows,
            groups: table_6(),
            forms: Forms::read(),
        }
    }

    /// Checks one cell of a row of Table 7, its columns counted from 1 as printed (2 the group, 3
    /// and 4 the associated groups A and B, 5–12 the symbol classes), against the operations of
    /// the group in Table 6: the group, time reversal dropped, and A and B are in parentheses
    /// exactly where they are not the group of their class in Table 3, and A and B are the printed
    /// classes; a symbol class is the one Table 4a gives the class of its source, in parentheses
    /// exactly where the change of frame P from the group of that class in Table 3 to the source
    /// changes its form. A classical group has no A and B, and its c-tensors are its i-tensors
    /// (p. 102).
    fn check(&self, g: &Magnetic6, column: usize, text: &str) -> Result<(), String> {
        let classical = g.additional.is_none();
        let (name, in_brackets) = bracketed(text);
        let differ = |what: &str| Err(format!("{}, column {column}: {what}", g.symbol));
        match column {
            2 => {
                if name != g.symbol {
                    return differ("another group");
                }
                let family = source_group(&g.group, Source::Family);
                let (f, _) = class_of(&self.classes, &family);
                if in_brackets == same_group(&family, &self.classes[f].group) {
                    return differ("the parentheses");
                }
            }
            3 | 4 if classical => {
                if text != "-" {
                    return differ("an associated group of a classical group");
                }
            }
            3 | 4 => {
                let source = if column == 3 { Source::A } else { Source::B };
                let s = source_group(&g.group, source);
                let (c, _) = class_of(&self.classes, &s);
                let printed = CrystalClass::from_str(name)
                    .unwrap_or_else(|e| panic!("{}: {name}: {e}", g.symbol));
                let class = CrystalClass::from_str(&self.classes[c].short)
                    .expect("a class of Table 3 is a crystal class");
                if printed != class {
                    return differ(&format!("{source:?} is {}", self.classes[c].short));
                }
                if in_brackets == same_group(&s, &self.classes[c].group) {
                    return differ("the parentheses");
                }
            }
            5..=12 => {
                let k = column - 5;
                let (parity, kind, even) = TENSORS[k];
                let (source, of) = if classical && parity == TimeParity::Odd {
                    (Source::Family, k - 4)
                } else {
                    SOURCES[k]
                };
                let (c, p) = class_of(&self.classes, &source_group(&g.group, source));
                let letter = letter(name, even);
                if letter != self.rows[c].letters[of] {
                    return differ(&format!("not the symbol class of {source:?}"));
                }
                if in_brackets != turned_by(&self.forms, letter, even, kind, &p) {
                    return differ("the parentheses");
                }
            }
            _ => panic!("no column {column} of symbol classes"),
        }
        Ok(())
    }
}

/// Birss Table 7 (pp. 103–108) against Tables 3, 4a and 6: the 90 rows are the groups of Table 6,
/// once each, in their systems, and every cell is what the operations of the group give
/// (`Sources::check`).
#[test]
fn the_symbol_classes_of_table_7_are_those_of_the_associated_groups() {
    let sources = Sources::read();
    let table = table_7();
    assert_eq!(table.len(), 90);
    let mut seen: Vec<&str> = Vec::new();
    for r in &table {
        let g = row_6(&sources.groups, &r[1]);
        assert_eq!(r[0], g.system, "{}", r[1]);
        assert!(!seen.contains(&g.symbol.as_str()), "{}: twice", r[1]);
        seen.push(&g.symbol);
        for (column, text) in r.iter().enumerate().skip(1) {
            if let Err(e) = sources.check(g, column + 1, text) {
                panic!("{e}");
            }
        }
    }
}

/// The errata of Table 7 correct entries that contradict the operations of their group: each
/// printed entry fails the check of its cell (`Sources::check`), and each correct one passes it.
#[test]
fn the_printed_entries_the_errata_of_table_7_correct_contradict_the_associated_groups() {
    let sources = Sources::read();
    let printed = birss::table(TABLE_7, &TABLE_7_HEADER);
    let errata = birss::errata(TABLE_7, "Group");
    assert_eq!(errata.rows.len(), 5);
    for e in &errata.rows {
        let row = printed
            .rows
            .iter()
            .find(|r| r[1] == e[0])
            .unwrap_or_else(|| panic!("no row {}", e[0]));
        let column = printed.column(&e[1]).expect("a column of Table 7") + 1;
        assert_eq!(row[column - 1], e[2], "{} {}", e[0], e[1]);
        let g = row_6(&sources.groups, &e[0]);
        assert!(
            sources.check(g, column, &e[2]).is_err(),
            "{} {}",
            e[0],
            e[1]
        );
        assert_eq!(sources.check(g, column, &e[3]), Ok(()), "{} {}", e[0], e[1]);
    }
}

/// Birss Tables 7 and 4b–4f (pp. 58–66, 103–108): every i- and c-tensor of rank 0 to 4, polar and
/// axial, of the 90 groups, the form of its symbol class carried from the axes of its class onto
/// its source and from Birss's frame into the frame of the crate's standard setting, is the crate's
/// form there: time-even for i-tensors, time-odd for c-tensors.
#[test]
fn the_tensors_of_the_90_magnetic_point_groups_have_the_forms_of_table_7() {
    let classes = table_3();
    let groups = table_6();
    let forms = Forms::read();
    let mut checked = 0;
    for r in &table_7() {
        let g = row_6(&groups, &r[1]);
        let group = MagneticPointGroup::from_str(&g.symbol).unwrap();
        let target = ops_of(group.standard_setting().cartesian_operations());
        let q = frame_onto(&g.group, &target)
            .unwrap_or_else(|| panic!("{}: no frame onto the standard setting", g.symbol));
        for (k, &(parity, kind, even)) in TENSORS.iter().enumerate() {
            let source = if g.additional.is_none() && parity == TimeParity::Odd {
                Source::Family
            } else {
                SOURCES[k].0
            };
            let (_, p) = class_of(&classes, &source_group(&g.group, source));
            let l = letter(bracketed(&r[4 + k]).0, even);
            for &rank in ranks(even) {
                let in_birss = carried(&forms.get(l, rank), &p, rank, kind);
                let birss = carried(&in_birss, &q, rank, kind);
                let own: Vec<Vec<f64>> = group
                    .standard_setting()
                    .tensor_form(MagneticTensorSpec::new(spec(rank, kind), parity))
                    .basis()
                    .iter()
                    .map(|b| b.to_vec())
                    .collect();
                assert!(
                    same_space(&birss, &own, dim(rank)),
                    "{} {parity:?} {kind:?} rank {rank} ({l:?}): {} parameters in Birss, {} in \
                     the crate",
                    r[1],
                    birss.len(),
                    own.len()
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 1800);
}

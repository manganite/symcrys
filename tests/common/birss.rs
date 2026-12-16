//! The groups of R. R. Birss, _Symmetry and Magnetism_ (1966), read from `references/birss/`: the
//! generating matrices σ(0)–σ(9) in Birss's Cartesian frame, the 32 point groups of Table 3 and
//! the 90 magnetic point groups of Table 6, each generated from its printed generating matrices
//! with the corrections the transcriptions record under "Errata", and the orthogonal change of
//! frame that carries one group of matrices onto another, found from the operations alone.

use super::markdown::{Document, Table};
use symcrys::crystal_classes::CrystalSystem;
use symcrys::{CartesianOp, TimeReversal};

/// A 3 × 3 matrix, rows first.
pub type M3 = [[f64; 3]; 3];

/// The largest difference of two entries taken as equal.
pub const CLOSE: f64 = 1e-9;

pub const IDENTITY: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// An operation: its matrix and whether it is combined with time reversal (Birss's underline).
#[derive(Debug, Clone, Copy)]
pub struct Op {
    pub matrix: M3,
    pub primed: bool,
}

impl Op {
    pub fn close(&self, other: &Self) -> bool {
        self.primed == other.primed && close(&self.matrix, &other.matrix)
    }

    /// The operation of the crate's Cartesian operation.
    pub fn of<T: TimeReversal>(op: &CartesianOp<3, T>) -> Self {
        Self {
            matrix: *op.matrix().rows(),
            primed: op.has_time_reversal(),
        }
    }
}

/// The crate's Cartesian operations (of a setting) as operations.
pub fn ops_of<T: TimeReversal>(ops: &[CartesianOp<3, T>]) -> Vec<Op> {
    ops.iter().map(Op::of).collect()
}

/// A crystal system as Birss's tables name it.
pub fn system(name: &str) -> CrystalSystem {
    match name {
        "Triclinic" => CrystalSystem::Triclinic,
        "Monoclinic" => CrystalSystem::Monoclinic,
        "Orthorhombic" => CrystalSystem::Orthorhombic,
        "Tetragonal" => CrystalSystem::Tetragonal,
        "Trigonal" => CrystalSystem::Trigonal,
        "Hexagonal" => CrystalSystem::Hexagonal,
        "Cubic" => CrystalSystem::Cubic,
        _ => panic!("no crystal system: {name}"),
    }
}

pub fn mul(a: &M3, b: &M3) -> M3 {
    let mut c = [[0.0; 3]; 3];
    for (i, row) in c.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    c
}

pub fn transpose(a: &M3) -> M3 {
    let mut t = [[0.0; 3]; 3];
    for (i, row) in a.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            t[j][i] = *x;
        }
    }
    t
}

pub fn det(a: &M3) -> f64 {
    a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
}

pub fn scaled(a: &M3, f: f64) -> M3 {
    a.map(|row| row.map(|x| f * x))
}

pub fn close(a: &M3, b: &M3) -> bool {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .all(|(x, y)| (x - y).abs() < CLOSE)
}

/// An entry of a printed matrix: an integer, `±1/2` or `±√3/2`.
fn entry(text: &str) -> f64 {
    let (sign, body) = match text.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, text),
    };
    let value = match body {
        "0" => 0.0,
        "1" => 1.0,
        "1/2" => 0.5,
        "√3/2" => 3f64.sqrt() / 2.0,
        _ => panic!("unreadable matrix entry: {text}"),
    };
    sign * value
}

pub const SIGMA: &str = "references/birss/sigma-matrices.md";
pub const TABLE_3: &str = "references/birss/table-3.md";
pub const TABLE_4A: &str = "references/birss/table-4a.md";
pub const TABLE_6: &str = "references/birss/table-6.md";
pub const TABLE_7: &str = "references/birss/table-7.md";

pub const TABLE_3_HEADER: [&str; 8] = [
    "System",
    "Intl. abbreviated",
    "Full",
    "Schoenflies",
    "Shubnikov",
    "Symmetry operations",
    "Number",
    "Generating matrices",
];

pub const TABLE_4A_HEADER: [&str; 7] = [
    "System",
    "International symbol of symmetry class",
    "Orientation of reference axes",
    "Polar tensor of even rank m",
    "Axial tensor of even rank m",
    "Polar tensor of odd rank n",
    "Axial tensor of odd rank n",
];

pub const TABLE_6_HEADER: [&str; 8] = [
    "System",
    "Magnetic point group (International)",
    "Magnetic point group (Shubnikov)",
    "Classical subgroup (International)",
    "Classical subgroup (Shubnikov)",
    "Symmetry operators",
    "Generating matrices of subgroup",
    "Additional generating matrix",
];

pub const TABLE_7_HEADER: [&str; 12] = [
    "System",
    "Magnetic point group (International)",
    "Associated classical group A (International)",
    "Associated classical group B (International)",
    "i-tensor: Polar even rank m",
    "i-tensor: Axial even rank m",
    "i-tensor: Polar odd rank n",
    "i-tensor: Axial odd rank n",
    "c-tensor: Polar even rank m",
    "c-tensor: Axial even rank m",
    "c-tensor: Polar odd rank n",
    "c-tensor: Axial odd rank n",
];

/// The first table of a transcription, with its header checked.
pub fn table(file: &str, header: &[&str]) -> Table {
    let table = Document::parse(&super::read(file))
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(table.header, header, "{file}: the header");
    table
}

/// A row of `sigma-matrices.md`.
pub struct Sigma {
    pub symbol: String,
    pub operation: String,
    pub matrix: M3,
}

/// σ(0)–σ(9), in order.
pub fn sigmas() -> Vec<Sigma> {
    let t = table(
        SIGMA,
        &["N", "Symbol", "Row 1", "Row 2", "Row 3", "Operation"],
    );
    t.rows
        .iter()
        .enumerate()
        .map(|(n, r)| {
            assert_eq!(r[0], n.to_string(), "{SIGMA}: the rows in order");
            let row = |text: &str| -> [f64; 3] {
                let v: Vec<f64> = text.split_whitespace().map(entry).collect();
                v.try_into().expect("three entries in a row")
            };
            Sigma {
                symbol: r[1].clone(),
                operation: r[5].clone(),
                matrix: [row(&r[2]), row(&r[3]), row(&r[4])],
            }
        })
        .collect()
}

/// Generating matrices as printed: `σ(1), σ(3)`, `σ'(7)`; `-` for none.
pub fn generators(text: &str, sigmas: &[Sigma]) -> Vec<Op> {
    if text == "-" {
        return Vec::new();
    }
    text.split(", ")
        .map(|g| {
            let (primed, rest) = match g.strip_prefix("σ'(") {
                Some(rest) => (true, rest),
                None => (
                    false,
                    g.strip_prefix("σ(")
                        .unwrap_or_else(|| panic!("unreadable generator: {g}")),
                ),
            };
            let n: usize = rest
                .strip_suffix(')')
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| panic!("unreadable generator: {g}"));
            Op {
                matrix: sigmas[n].matrix,
                primed,
            }
        })
        .collect()
}

/// The group the operations generate, from the identity on.
pub fn generate(generators: &[Op]) -> Vec<Op> {
    let mut group = vec![Op {
        matrix: IDENTITY,
        primed: false,
    }];
    let mut k = 0;
    while k < group.len() {
        for g in generators {
            let product = Op {
                matrix: mul(&group[k].matrix, &g.matrix),
                primed: group[k].primed != g.primed,
            };
            if !group.iter().any(|h| h.close(&product)) {
                group.push(product);
                assert!(
                    group.len() <= 96,
                    "the generators close into no point group"
                );
            }
        }
        k += 1;
    }
    group
}

/// Whether two lists hold the same operations: each operation of one is in the other.
pub fn same_group(a: &[Op], b: &[Op]) -> bool {
    a.len() == b.len()
        && a.iter().all(|x| b.iter().any(|y| x.close(y)))
        && b.iter().all(|y| a.iter().any(|x| x.close(y)))
}

/// The operations Q·W·Qᵀ: the group in the frame whose axes are the rows of Q.
pub fn turned(q: &M3, ops: &[Op]) -> Vec<Op> {
    let qt = transpose(q);
    ops.iter()
        .map(|op| Op {
            matrix: mul(&mul(q, &op.matrix), &qt),
            primed: op.primed,
        })
        .collect()
}

/// The proper orthogonal matrices among which a change of frame is sought: the signed permutations
/// of determinant 1, each followed by a rotation about z by a multiple of 15°, the identity first.
/// They carry every frame of Birss onto every Cartesian frame of the crate's settings: these
/// differ by the exchange of axes and by turns about the principal axis.
pub fn candidate_frames() -> Vec<M3> {
    let mut permutations = Vec::new();
    for p in [
        [0, 1, 2],
        [1, 2, 0],
        [2, 0, 1],
        [0, 2, 1],
        [2, 1, 0],
        [1, 0, 2],
    ] {
        for signs in 0..8 {
            let mut m = [[0.0; 3]; 3];
            for (i, row) in m.iter_mut().enumerate() {
                row[p[i]] = if signs >> i & 1 == 0 { 1.0 } else { -1.0 };
            }
            if det(&m) > 0.0 {
                permutations.push(m);
            }
        }
    }
    let mut out = Vec::new();
    for k in 0..24 {
        let angle = f64::from(k) * 15f64.to_radians();
        let (s, c) = angle.sin_cos();
        let turn = [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]];
        for p in &permutations {
            out.push(mul(&turn, p));
        }
    }
    assert!(close(&out[0], &IDENTITY));
    out
}

/// The first candidate frame Q with Q·W·Qᵀ the operations of `target`, for the operations W of
/// `ops`. Any such Q carries the forms of tensors alike: where Q₁ and Q₂ both carry G onto H with
/// the time reversal of each operation, N = `Q₁ᵀQ₂` carries G onto itself with it, so N carries
/// every space of tensors of G that each operation keeps (polar or axial, time-even or time-odd)
/// onto itself, and Q₂·V = Q₁·(N·V) = Q₁·V for each such space V.
pub fn frame_onto(ops: &[Op], target: &[Op]) -> Option<M3> {
    if ops.len() != target.len() {
        return None;
    }
    candidate_frames()
        .into_iter()
        .find(|q| same_group(&turned(q, ops), target))
}

/// What a conjugation keeps: the number of operations of each determinant, trace and time
/// reversal, so that groups that differ in it need no search for a frame.
pub fn signature(ops: &[Op]) -> Vec<(i64, i64, bool)> {
    #[allow(clippy::cast_possible_truncation)]
    let mut s: Vec<(i64, i64, bool)> = ops
        .iter()
        .map(|op| {
            let m = &op.matrix;
            (
                det(m).round() as i64,
                (m[0][0] + m[1][1] + m[2][2]).round() as i64,
                op.primed,
            )
        })
        .collect();
    s.sort_unstable();
    s
}

/// What Birss's symbol of an operation says of it: the determinant, the order of its rotation
/// part det·W, the axis of that rotation (for a reflection its normal), and time reversal.
#[derive(Debug)]
pub struct Element {
    pub det: i64,
    pub order: u32,
    pub axis: Option<[f64; 3]>,
    pub primed: bool,
}

pub fn element(op: &Op) -> Element {
    let d = det(&op.matrix);
    let r = scaled(&op.matrix, d);
    let trace = r[0][0] + r[1][1] + r[2][2];
    #[allow(clippy::cast_possible_truncation)]
    let order = match trace.round() as i64 {
        3 => 1,
        -1 => 2,
        0 => 3,
        1 => 4,
        2 => 6,
        t => panic!("a crystallographic rotation has no trace {t}"),
    };
    let axis = match order {
        1 => None,
        // R + 1 = 2 n nᵀ for a twofold rotation: its longest column is along n.
        2 => {
            let columns: Vec<[f64; 3]> = (0..3)
                .map(|j| [0, 1, 2].map(|i| r[i][j] + if i == j { 1.0 } else { 0.0 }))
                .collect();
            let norm = |v: &[f64; 3]| v.iter().map(|x| x * x).sum::<f64>();
            Some(
                *columns
                    .iter()
                    .max_by(|a, b| norm(a).total_cmp(&norm(b)))
                    .expect("three columns"),
            )
        }
        // R − Rᵀ is 2 sin θ times the cross-product matrix of n.
        _ => Some([r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]]),
    }
    .map(|v| {
        let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        v.map(|x| x / n)
    });
    #[allow(clippy::cast_possible_truncation)]
    Element {
        det: d.round() as i64,
        order,
        axis,
        primed: op.primed,
    }
}

/// Where the axis of an operation lies, as Birss writes it.
#[derive(Debug, Clone, Copy)]
pub enum Axis {
    /// No axis written: any.
    Any,
    /// `_x`, `_y`, `_z`, `_xy`, `_-xy`.
    Along([f64; 3]),
    /// `⊥`: perpendicular to the principal axis z.
    Perpendicular,
}

/// An operator as Birss writes it (`2_x`, `-2'_xy`, `±-4_z`, `3(2⊥)`, `4(±-3')`): how many
/// operations it names and of which kind.
#[derive(Debug)]
pub struct Operator {
    pub text: String,
    pub count: usize,
    pub det: i64,
    pub order: u32,
    pub axis: Axis,
    pub primed: bool,
}

impl Operator {
    pub fn parse(text: &str) -> Self {
        let (multiple, inner) = match text.split_once('(') {
            Some((n, rest)) => (
                n.parse::<usize>()
                    .unwrap_or_else(|_| panic!("unreadable operator: {text}")),
                rest.strip_suffix(')')
                    .unwrap_or_else(|| panic!("unreadable operator: {text}")),
            ),
            None => (1, text),
        };
        let (both, inner) = match inner.strip_prefix('±') {
            Some(rest) => (true, rest),
            None => (false, inner),
        };
        let (bar, inner) = match inner.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, inner),
        };
        let mut chars = inner.chars();
        let digit = chars
            .next()
            .and_then(|c| c.to_digit(10))
            .unwrap_or_else(|| panic!("unreadable operator: {text}"));
        let rest = chars.as_str();
        let (primed, rest) = match rest.strip_prefix('\'') {
            Some(rest) => (true, rest),
            None => (false, rest),
        };
        let axis = match rest {
            "" => Axis::Any,
            "⊥" => Axis::Perpendicular,
            _ => {
                let h = std::f64::consts::FRAC_1_SQRT_2;
                Axis::Along(match rest {
                    "_x" => [1.0, 0.0, 0.0],
                    "_y" => [0.0, 1.0, 0.0],
                    "_z" => [0.0, 0.0, 1.0],
                    "_xy" => [h, h, 0.0],
                    "_-xy" => [-h, h, 0.0],
                    _ => panic!("unreadable operator: {text}"),
                })
            }
        };
        assert!(
            matches!(digit, 1 | 2 | 3 | 4 | 6),
            "unreadable operator: {text}"
        );
        assert_eq!(
            both,
            digit > 2,
            "{text}: ± exactly before an axis of order 3 or more"
        );
        Self {
            text: text.to_string(),
            count: multiple * if both { 2 } else { 1 },
            det: if bar { -1 } else { 1 },
            order: digit,
            axis,
            primed,
        }
    }

    pub fn names(&self, e: &Element) -> bool {
        let on_axis = match (self.axis, e.axis) {
            (Axis::Any, _) => true,
            (Axis::Along(a), Some(n)) => {
                let dot: f64 = a.iter().zip(n).map(|(x, y)| x * y).sum();
                (dot.abs() - 1.0).abs() < CLOSE
            }
            (Axis::Perpendicular, Some(n)) => n[2].abs() < CLOSE,
            (_, None) => false,
        };
        self.det == e.det && self.order == e.order && self.primed == e.primed && on_axis
    }
}

/// A row of Table 3, with the printed errata applied.
pub struct Class3 {
    pub system: String,
    pub short: String,
    pub full: String,
    pub schoenflies: String,
    pub shubnikov: String,
    pub operations: String,
    pub number: usize,
    /// The group of the generating matrices, in Birss's frame.
    pub group: Vec<Op>,
}

/// A row of Table 6, with the printed errata applied.
pub struct Magnetic6 {
    pub system: String,
    pub symbol: String,
    pub shubnikov: String,
    pub subgroup_symbol: String,
    pub subgroup_shubnikov: String,
    pub operators: String,
    /// The group of the generating matrices of the classical subgroup.
    pub subgroup: Vec<Op>,
    /// The additional generating matrix, combined with time reversal; none for a classical group.
    pub additional: Option<Op>,
    /// The group of all generating matrices, in Birss's frame.
    pub group: Vec<Op>,
}

/// The errata of a transcription, the table of its section "Errata…": the row (under the header
/// `key`), the column, the printed and the correct entry, and the evidence.
pub fn errata(file: &str, key: &str) -> Table {
    let doc = Document::parse(&super::read(file));
    let errata = doc
        .section("Errata")
        .unwrap_or_else(|| panic!("{file}: no section Errata"))
        .tables()
        .unwrap()
        .remove(0);
    assert_eq!(
        errata.header,
        [key, "Column", "Printed", "Correct", "Evidence"],
        "{file}: the errata"
    );
    errata
}

/// Applies the errata of a transcription to its table: each names its row by the entry in the
/// column `row_column`; the printed cell, or the one term of a printed list, is replaced by the
/// correct one.
pub fn apply_errata(file: &str, t: &mut Table, key: &str, row_column: &str) -> usize {
    let errata = errata(file, key);
    let key_column = t
        .column(row_column)
        .expect("the column that names the rows");
    for e in &errata.rows {
        let c = t
            .column(&e[1])
            .unwrap_or_else(|| panic!("{file}: no column {}", e[1]));
        let row = t
            .rows
            .iter_mut()
            .find(|r| r[key_column] == e[0])
            .unwrap_or_else(|| panic!("{file}: no row {}", e[0]));
        if row[c] == e[2] {
            row[c].clone_from(&e[3]);
        } else {
            let mut terms: Vec<String> = row[c].split(", ").map(str::to_string).collect();
            let found: Vec<usize> = (0..terms.len()).filter(|&i| terms[i] == e[2]).collect();
            assert_eq!(
                found.len(),
                1,
                "{file}: {} {}: the printed {}",
                e[0],
                e[1],
                e[2]
            );
            terms[found[0]].clone_from(&e[3]);
            row[c] = terms.join(", ");
        }
    }
    errata.rows.len()
}

/// The 32 classes of Table 3, errata applied.
pub fn table_3() -> Vec<Class3> {
    let sigmas = sigmas();
    let mut t = table(TABLE_3, &TABLE_3_HEADER);
    assert_eq!(
        apply_errata(TABLE_3, &mut t, "Class", "Intl. abbreviated"),
        2
    );
    t.rows
        .iter()
        .map(|r| Class3 {
            system: r[0].clone(),
            short: r[1].clone(),
            full: r[2].clone(),
            schoenflies: r[3].clone(),
            shubnikov: r[4].clone(),
            operations: r[5].clone(),
            number: r[6].parse().expect("a number"),
            group: generate(&generators(&r[7], &sigmas)),
        })
        .collect()
}

/// The 90 groups of Table 6, errata applied.
pub fn table_6() -> Vec<Magnetic6> {
    let sigmas = sigmas();
    let mut t = table(TABLE_6, &TABLE_6_HEADER);
    assert_eq!(
        apply_errata(
            TABLE_6,
            &mut t,
            "Group",
            "Magnetic point group (International)"
        ),
        2
    );
    t.rows
        .iter()
        .map(|r| {
            let sub = generators(&r[6], &sigmas);
            let additional = generators(&r[7], &sigmas);
            assert!(additional.len() <= 1, "{}: one additional matrix", r[1]);
            assert!(
                sub.iter().all(|g| !g.primed) && additional.iter().all(|g| g.primed),
                "{}: the subgroup without time reversal, the additional matrix with it",
                r[1]
            );
            let all: Vec<Op> = sub.iter().chain(&additional).copied().collect();
            Magnetic6 {
                system: r[0].clone(),
                symbol: r[1].clone(),
                shubnikov: r[2].clone(),
                subgroup_symbol: r[3].clone(),
                subgroup_shubnikov: r[4].clone(),
                operators: r[5].clone(),
                subgroup: generate(&sub),
                additional: additional.first().copied(),
                group: generate(&all),
            }
        })
        .collect()
}

/// The class of Table 3 whose group a change of frame P carries onto `ops`, P·W·Pᵀ: its index and
/// P, the identity where the group is that of the class in Birss's frame.
pub fn class_of(classes: &[Class3], ops: &[Op]) -> (usize, M3) {
    let s = signature(ops);
    let found: Vec<(usize, M3)> = classes
        .iter()
        .enumerate()
        .filter(|(_, c)| signature(&c.group) == s)
        .filter_map(|(i, c)| frame_onto(&c.group, ops).map(|p| (i, p)))
        .collect();
    assert_eq!(found.len(), 1, "one class of Table 3 has the operations");
    found[0]
}

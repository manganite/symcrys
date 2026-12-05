//! The Wyckoff positions of the crystal classes for directions (ITA 2016 § 3.2.1.2.2, p. 722: the
//! directions whose site symmetries are conjugate), computed from the operations of a setting.
//!
//! The special positions are the orbits of the lines and planes through the origin that are the
//! fixed space of their stabiliser; multiplicity, oriented site-symmetry symbol, coordinate
//! triplets and first face follow from them. Where ITA's choice follows no rule, the choice is
//! named convention data below (`docs/conventions.md`, "Site symmetry and Wyckoff positions of
//! the point groups"). The point at the origin (letter o) is not a direction and is left out.

use super::elements::symmetry_directions;
use super::orbits::Direction;
use crate::catalogue::{Cache, CrystalClass, CrystalSystem, LatticeAxes, Setting};
use crate::error::Result;
use crate::group::{Group, PointLaw};
use crate::lattice::indices::{MillerValues, SymbolicIndices};
use crate::lattice::{CoordinateTriplet, Coordinates, Hkl};
use crate::math::normal_form::{nullspace, primitive_echelon};
use crate::math::{Matrix, Vector};
use crate::op::{PointOp, TimeReversal};

pub(crate) mod plane;

pub use plane::AffineWyckoffPosition;

/// One Wyckoff position of a point group for directions: of a crystal class as ITA 2016 Table
/// 3.2.3.2 (pp. 745–769) prints it; in the plane (`N` = 2), of a plane point group for the
/// directions and edges, as ITA 2016 Table 3.2.3.1 (pp. 742–744) prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct WyckoffPosition<const N: usize = 3> {
    letter: char,
    multiplicity: usize,
    site_symmetry: Box<str>,
    coordinates: Box<[Coordinates<N>]>,
    miller_indices: SymbolicIndices<N>,
    site_symmetry_operations: Box<[usize]>,
}

impl<const N: usize> WyckoffPosition<N> {
    /// A position from the parts its computation gives.
    pub(super) fn new(
        letter: char,
        multiplicity: usize,
        site_symmetry: Box<str>,
        coordinates: Box<[Coordinates<N>]>,
        miller_indices: SymbolicIndices<N>,
        site_symmetry_operations: Box<[usize]>,
    ) -> Self {
        Self {
            letter,
            multiplicity,
            site_symmetry,
            coordinates,
            miller_indices,
            site_symmetry_operations,
        }
    }

    /// ITA's Wyckoff letter.
    #[must_use]
    pub fn letter(&self) -> char {
        self.letter
    }

    /// The number of equivalent directions, the faces (edges) of the form.
    #[must_use]
    pub fn multiplicity(&self) -> usize {
        self.multiplicity
    }

    /// The oriented site-symmetry symbol (ITA 2016 § 2.1.3.12, p. 163): per set of symmetry
    /// directions one character per orbit of its directions under the site group that carries an
    /// element, in the order of the directions, a dot if none does (`..m`, `4m.m`); `1` for the
    /// general position; a monoclinic one `2` or `m`, not oriented. In the plane the symbol of the
    /// position in the symmorphic plane group of the setting (`.m.` in `m`).
    #[must_use]
    pub fn site_symmetry(&self) -> &str {
        &self.site_symmetry
    }

    /// The coordinate triplets (doublets) in ITA's order, one per equivalent direction, the first
    /// the representative point: the images of the first under the operations in their order,
    /// each once.
    #[must_use]
    pub fn coordinates(&self) -> &[Coordinates<N>] {
        &self.coordinates
    }

    /// ITA's first face (edge), Miller indices with letters (`h,h,l`, `h,k`) or numbers (`0,0,1`,
    /// `1,0`); with hexagonal axes Bravais–Miller indices (`h,h,-2h,l`, `1,1,-2`).
    /// [`SymbolicIndices::substitute`] gives a face with numbers.
    #[must_use]
    pub fn miller_indices(&self) -> &SymbolicIndices<N> {
        &self.miller_indices
    }

    /// The 0-based indices into the operations of the setting of the site symmetry of the first
    /// face (edge), for values of h, k, l that keep it in the position (3, 2, 1 for a face; 5, 2 for
    /// an edge): the identity alone for the general position.
    #[must_use]
    pub fn site_symmetry_operations(&self) -> &[usize] {
        &self.site_symmetry_operations
    }
}

// Convention data (GUIDE.md §3): where ITA's choice follows no rule. Each entry names the setting
// by its class and index; where that is not the default setting, a comment gives its short symbol.

/// The order of the Wyckoff letters among positions of equal multiplicity and dimension, for which
/// print states no rule (ITA 2016 § 2.1.3.11 (ii), p. 162: the letter "is merely a coding scheme";
/// § 3.2.1.2.3, p. 727): the oriented site-symmetry symbols of those positions in letter order.
const LETTER_ORDER: &[(CrystalClass, usize, &[&str])] = &[
    (CrystalClass::_222, 1, &["2..", ".2.", "..2"]),
    (CrystalClass::Mm2, 1, &[".m.", "m.."]),
    (
        CrystalClass::Mmm,
        1,
        &["2mm", "m2m", "mm2", "m..", ".m.", "..m"],
    ),
    (CrystalClass::_422, 1, &["..2", ".2."]),
    (CrystalClass::_4Mm, 1, &["..m", ".m."]),
    (
        CrystalClass::_4OverMmm,
        1,
        &["m.m2", "m2m.", "m..", "..m", ".m."],
    ),
    (CrystalClass::_622, 1, &[".2.", "..2"]),
    (CrystalClass::_6Mm, 1, &["..m", ".m."]),
    // -6m2
    (CrystalClass::Bar6M2, 1, &[".m.", "m.."]),
    // -62m
    (CrystalClass::Bar6M2, 2, &["..m", "m.."]),
    (
        CrystalClass::_6OverMmm,
        1,
        &["m2m", "mm2", "..m", ".m.", "m.."],
    ),
    (CrystalClass::MBar3M, 1, &["m..", "..m"]),
];

/// The first representatives of the positions where ITA prints another element of the orbit than
/// the rule gives.
const FIRST_POINT_EXCEPTIONS: &[(CrystalClass, usize, &[&str])] = &[
    // 32 and -3m with rhombohedral axes
    (CrystalClass::_32, 3, &["x,-x,0"]),
    (CrystalClass::Bar3M, 3, &["x,-x,0"]),
    (CrystalClass::_6OverMmm, 1, &["x,2x,0", "x,2x,z"]),
    (CrystalClass::MBar3, 1, &["0,y,z"]),
    (CrystalClass::_432, 1, &["0,y,y"]),
    (CrystalClass::Bar43M, 1, &["x,x,z"]),
    (CrystalClass::MBar3M, 1, &["0,y,y", "0,y,z", "x,x,z"]),
];

/// The first faces where ITA prints another face of the orbit than the rule gives.
const FIRST_FACE_EXCEPTIONS: &[(CrystalClass, usize, &[&str])] = &[
    // 32 and -3m with rhombohedral axes
    (CrystalClass::_32, 3, &["0,1,-1"]),
    (CrystalClass::Bar3M, 3, &["0,1,-1"]),
];

/// The values of h, k, l substituted into a printed face to find its site symmetry: any values
/// that keep every printed face in its position give the same result, with rhombohedral axes too.
const REPRESENTATIVE_VALUES: [i64; 3] = [3, 2, 1];

/// A table of convention data: per setting (class and index) a list of symbols or patterns.
type Table = Vec<(CrystalClass, usize, Vec<&'static str>)>;

/// The convention data of the Wyckoff positions, as the computation takes them: the tests check
/// that each entry is needed.
#[derive(Debug, Clone)]
struct Conventions {
    letter_order: Table,
    first_points: Table,
    first_faces: Table,
}

impl Conventions {
    fn standard() -> Self {
        let table = |t: &[(CrystalClass, usize, &[&'static str])]| -> Table {
            t.iter().map(|(c, i, l)| (*c, *i, l.to_vec())).collect()
        };
        Self {
            letter_order: table(LETTER_ORDER),
            first_points: table(FIRST_POINT_EXCEPTIONS),
            first_faces: table(FIRST_FACE_EXCEPTIONS),
        }
    }
}

fn listed(table: &Table, s: Setting<CrystalClass>) -> &[&'static str] {
    table
        .iter()
        .find(|(c, i, _)| *c == s.key() && *i == s.index())
        .map_or(&[], |(_, _, l)| l)
}

pub(super) type Basis = Vec<[i64; 3]>;

pub(super) fn rows(op: &PointOp<3>) -> [[i64; 3]; 3] {
    *op.linear_part().rows()
}

/// The entries of the operations and vectors of a class are small: no product overflows.
pub(super) const SMALL: &str = "the operations and subspaces of a class have small entries";

/// W·v.
fn apply(w: &[[i64; 3]; 3], v: [i64; 3]) -> [i64; 3] {
    *Matrix::new(*w)
        .checked_apply(&Vector::new(v))
        .expect(SMALL)
        .components()
}

/// h·W: a face (a row) carried by the transpose; over a group the same set as h·W⁻¹.
pub(super) fn apply_to_face(w: &[[i64; 3]; 3], h: [i64; 3]) -> [i64; 3] {
    *Matrix::new(*w)
        .transpose()
        .checked_apply(&Vector::new(h))
        .expect(SMALL)
        .components()
}

/// Whether the setting writes faces with Bravais–Miller indices: hexagonal axes.
pub(super) fn bravais_miller(setting: Setting<CrystalClass>) -> bool {
    matches!(
        setting.key().crystal_system(),
        CrystalSystem::Trigonal | CrystalSystem::Hexagonal
    ) && setting.axes() != Some(LatticeAxes::Rhombohedral)
}

fn minus_identity(w: &[[i64; 3]; 3]) -> Vec<[i64; 3]> {
    (0..3)
        .map(|i| std::array::from_fn(|j| w[i][j] - i64::from(i == j)))
        .collect()
}

fn transpose_minus_identity(w: &[[i64; 3]; 3]) -> Vec<[i64; 3]> {
    (0..3)
        .map(|i| std::array::from_fn(|j| w[j][i] - i64::from(i == j)))
        .collect()
}

/// The canonical form of a subspace, its reduced echelon form.
pub(super) fn key(basis: &[[i64; 3]]) -> Basis {
    primitive_echelon(basis).0
}

/// The indices of the operations that fix every vector of a basis.
fn stabiliser(ops: &[[[i64; 3]; 3]], basis: &[[i64; 3]]) -> Vec<usize> {
    (0..ops.len())
        .filter(|&i| basis.iter().all(|&v| apply(&ops[i], v) == v))
        .collect()
}

/// The orbit of a subspace, each once, in the order the operations reach it, by canonical form.
pub(super) fn orbit(
    ops: &[[[i64; 3]; 3]],
    basis: &[[i64; 3]],
    image: fn(&[[i64; 3]; 3], [i64; 3]) -> [i64; 3],
) -> Vec<Basis> {
    let mut out: Vec<Basis> = Vec::new();
    for w in ops {
        let k = key(&basis.iter().map(|&v| image(w, v)).collect::<Vec<_>>());
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// The order in which the rule picks the first element of an orbit of subspaces: by the reduced
/// echelon form, the smallest greatest coefficient, then the fewest negative coefficients, then
/// the fewest non-zero ones, then the earliest pivots, then the greatest coefficients in reading
/// order.
pub(super) fn point_rank(basis: &[[i64; 3]]) -> Vec<i64> {
    let (rows, pivots) = primitive_echelon(basis);
    let flat: Vec<i64> = rows.iter().flatten().copied().collect();
    let mut rank = vec![
        flat.iter().map(|x| x.abs()).max().unwrap_or(0),
        i64::try_from(flat.iter().filter(|&&x| x < 0).count()).expect("few entries"),
        i64::try_from(flat.iter().filter(|&&x| x != 0).count()).expect("few entries"),
    ];
    rank.extend(pivots.iter().map(|&p| i64::try_from(p).expect("a column")));
    rank.extend(flat.iter().map(|x| -x));
    rank
}

/// The order of the rule for faces with hexagonal or rhombohedral axes: the smallest greatest
/// coefficient, then the greatest coefficients in reading order.
pub(super) fn face_rank(basis: &[[i64; 3]]) -> Vec<i64> {
    let flat: Vec<i64> = primitive_echelon(basis)
        .0
        .iter()
        .flatten()
        .copied()
        .collect();
    let mut rank = vec![flat.iter().map(|x| x.abs()).max().unwrap_or(0)];
    rank.extend(flat.iter().map(|x| -x));
    rank
}

/// The span of a printed pattern (`x,2x,z`, `0,1,-1`): the columns of its triplet, or the vector.
fn pattern_span(pattern: &str) -> Basis {
    // A vector such as `0,1,-1` reads as constant terms: it is no pattern of parameters.
    if let Ok(t) = pattern.parse::<CoordinateTriplet>()
        && t.constant.components().iter().all(|c| c.is_zero())
    {
        let m = t.linear.rows();
        return (0..3)
            .map(|j| [m[0][j], m[1][j], m[2][j]])
            .filter(|v| v != &[0, 0, 0])
            .collect();
    }
    let v: Vec<i64> = pattern
        .split(',')
        .map(|x| x.parse().expect("convention data are numbers"))
        .collect();
    vec![[v[0], v[1], v[2]]]
}

/// The coordinate matrix of a subspace from its echelon form: column p (a pivot) holds the row with
/// pivot p, so that the coordinates are linear in the parameters named after the pivots.
fn coordinate_matrix(basis: &[[i64; 3]]) -> [[i64; 3]; 3] {
    let (rows, pivots) = primitive_echelon(basis);
    let mut m = [[0; 3]; 3];
    for (row, &p) in rows.iter().zip(&pivots) {
        for i in 0..3 {
            m[i][p] = row[i];
        }
    }
    m
}

/// A face as ITA writes it: numbers for a single face, otherwise the indices as linear forms in
/// the parameters named after the pivots (h, k, l), a sum with its positive terms first (`2k-h`);
/// with hexagonal axes Bravais–Miller indices, `i` where it is −h − k of two parameters.
pub(super) fn format_face(basis: &[[i64; 3]], bravais_miller: bool) -> String {
    let (rows, pivots) = primitive_echelon(basis);
    let names = ['h', 'k', 'l'];
    let components: Vec<Vec<i64>> = (0..3)
        .map(|j| rows.iter().map(|r| r[j]).collect())
        .collect();
    let single = rows.len() == 1;
    let linear = |coefficients: &[i64]| -> String {
        let mut terms: Vec<(i64, char)> = coefficients
            .iter()
            .zip(&pivots)
            .filter(|(c, _)| **c != 0)
            .map(|(&c, &p)| (c, names[p]))
            .collect();
        terms.sort_by_key(|(c, _)| *c < 0);
        let mut s = String::new();
        for (c, name) in terms {
            let magnitude = if c.abs() == 1 {
                name.to_string()
            } else {
                format!("{}{name}", c.abs())
            };
            if c < 0 {
                s.push('-');
            } else if !s.is_empty() {
                s.push('+');
            }
            s.push_str(&magnitude);
        }
        if s.is_empty() { "0".to_string() } else { s }
    };
    let text = |c: &[i64]| if single { c[0].to_string() } else { linear(c) };
    let out: Vec<String> = components.iter().map(|c| text(c)).collect();
    if !bravais_miller {
        return out.join(",");
    }
    let i: Vec<i64> = components[0]
        .iter()
        .zip(&components[1])
        .map(|(a, b)| -(a + b))
        .collect();
    let both = !single
        && pivots.first() == Some(&0)
        && pivots.get(1) == Some(&1)
        && i[0] == -1
        && i[1] == -1
        && i[2..].iter().all(|&c| c == 0);
    let third = if both { "i".to_string() } else { text(&i) };
    [out[0].clone(), out[1].clone(), third, out[2].clone()].join(",")
}

/// The character of a symmetry direction in an oriented symbol: the order of the rotations about
/// it in the site group, `m` for a reflection normal to it, or none.
fn direction_character(site: &[[[i64; 3]; 3]], d: [i64; 3]) -> String {
    let det = |w: &[[i64; 3]; 3]| {
        Matrix::new(*w)
            .det()
            .expect("an operation of a class has determinant ±1")
    };
    let n = site
        .iter()
        .filter(|w| det(w) == 1 && apply(w, d) == d)
        .count();
    if n >= 2 {
        n.to_string()
    } else if site
        .iter()
        .any(|w| det(w) == -1 && apply(w, d) == d.map(|x| -x))
    {
        "m".to_string()
    } else {
        String::new()
    }
}

/// The oriented site-symmetry symbol of a site group in a setting.
fn oriented_symbol(setting: Setting<CrystalClass>, site: &[[[i64; 3]; 3]]) -> String {
    if site.len() == 1 {
        return "1".to_string();
    }
    let system = setting.key().crystal_system();
    if system == CrystalSystem::Monoclinic {
        let identity = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        let w = site
            .iter()
            .find(|w| **w != identity)
            .expect("a site group of order 2");
        return if Matrix::new(*w).trace().expect(SMALL) == -1 {
            "2"
        } else {
            "m"
        }
        .to_string();
    }
    let parallel = |a: [i64; 3], b: [i64; 3]| key(&[a]) == key(&[b]);
    symmetry_directions(system, setting.axes() == Some(LatticeAxes::Rhombohedral))
        .iter()
        .map(|set| {
            let mut seen: Vec<[i64; 3]> = Vec::new();
            let mut chars = String::new();
            for d in set.iter().map(|d| d.0) {
                if seen.iter().any(|&x| parallel(x, d)) {
                    continue;
                }
                seen.extend(site.iter().map(|w| apply(w, d)));
                chars.push_str(&direction_character(site, d));
            }
            if chars.is_empty() {
                ".".to_string()
            } else {
                chars
            }
        })
        .collect()
}

/// A special position: the orbit of a line or plane through the origin.
struct Special {
    dimension: usize,
    multiplicity: usize,
    orbit: Vec<Basis>,
}

/// The special positions: orbits of the subspaces V of dimension 1 or 2 with V = Fix(stab(V)).
fn special_positions(ops: &[[[i64; 3]; 3]]) -> Vec<Special> {
    let mut candidates: Vec<(Basis, Vec<[i64; 3]>)> = Vec::new();
    let add = |equations: Vec<[i64; 3]>, candidates: &mut Vec<(Basis, Vec<[i64; 3]>)>| {
        let basis = nullspace(&equations);
        if basis.is_empty() || basis.len() == 3 {
            return;
        }
        let k = key(&basis);
        if !candidates.iter().any(|(c, _)| *c == k) {
            candidates.push((k, equations));
        }
    };
    for w in ops {
        add(minus_identity(w), &mut candidates);
    }
    // Intersections, until no new subspace appears.
    loop {
        let before = candidates.len();
        let list: Vec<Vec<[i64; 3]>> = candidates.iter().map(|(_, e)| e.clone()).collect();
        for i in 0..list.len() {
            for j in i + 1..list.len() {
                add([list[i].clone(), list[j].clone()].concat(), &mut candidates);
            }
        }
        if candidates.len() == before {
            break;
        }
    }
    let mut positions = Vec::new();
    let mut done: Vec<Basis> = Vec::new();
    for (k, _) in &candidates {
        if done.contains(k) {
            continue;
        }
        let stab = stabiliser(ops, k);
        let equations: Vec<[i64; 3]> = stab.iter().flat_map(|&i| minus_identity(&ops[i])).collect();
        if key(&nullspace(&equations)) != *k {
            continue;
        }
        let o = orbit(ops, k, apply);
        done.extend(o.iter().cloned());
        positions.push(Special {
            dimension: k.len(),
            multiplicity: ops.len() / stab.len(),
            orbit: o,
        });
    }
    positions
}

/// A special position of a setting with what the row of print needs.
struct Row {
    multiplicity: usize,
    dimension: usize,
    site_symmetry: String,
    coordinates: Vec<CoordinateTriplet>,
    face: String,
    first: Basis,
    orbit: Vec<Basis>,
}

/// The special positions of a setting in letter order, letter a first.
fn special_rows(setting: Setting<CrystalClass>, conventions: &Conventions) -> Vec<Row> {
    let ops: Vec<[[i64; 3]; 3]> = setting.operations().iter().map(rows).collect();
    let system = setting.key().crystal_system();
    let hexagonal_family = matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal);
    let bravais_miller = bravais_miller(setting);
    let point_exceptions: Vec<Basis> = listed(&conventions.first_points, setting)
        .iter()
        .map(|p| key(&pattern_span(p)))
        .collect();
    let face_exceptions: Vec<Basis> = listed(&conventions.first_faces, setting)
        .iter()
        .map(|p| key(&pattern_span(p)))
        .collect();
    let mut used = 0;
    let mut rows: Vec<Row> = special_positions(&ops)
        .into_iter()
        .map(|p| {
            let listed = p
                .orbit
                .iter()
                .find(|v| point_exceptions.contains(v))
                .cloned();
            used += usize::from(listed.is_some());
            let first = listed.unwrap_or_else(|| {
                p.orbit
                    .iter()
                    .min_by_key(|v| point_rank(v))
                    .expect("an orbit is not empty")
                    .clone()
            });
            let m = coordinate_matrix(&first);
            let mut coordinates: Vec<CoordinateTriplet> = Vec::new();
            for w in &ops {
                let image = Matrix::new(*w).checked_mul(&Matrix::new(m)).expect(SMALL);
                let t = CoordinateTriplet::from_linear(image);
                if !coordinates.contains(&t) {
                    coordinates.push(t);
                }
            }
            let site: Vec<[[i64; 3]; 3]> =
                stabiliser(&ops, &first).iter().map(|&i| ops[i]).collect();
            let equations: Vec<[i64; 3]> = site.iter().flat_map(transpose_minus_identity).collect();
            let mut face = nullspace(&equations);
            if hexagonal_family {
                let faces = orbit(&ops, &face, apply_to_face);
                let listed_face = faces.iter().find(|f| face_exceptions.contains(f)).cloned();
                used += usize::from(listed_face.is_some());
                face = listed_face.unwrap_or_else(|| {
                    faces
                        .iter()
                        .min_by_key(|f| face_rank(f))
                        .expect("an orbit is not empty")
                        .clone()
                });
            }
            Row {
                multiplicity: p.multiplicity,
                dimension: p.dimension,
                site_symmetry: oriented_symbol(setting, &site),
                coordinates,
                face: format_face(&face, bravais_miller),
                first,
                orbit: p.orbit,
            }
        })
        .collect();
    assert_eq!(
        used,
        point_exceptions.len() + face_exceptions.len(),
        "every first representative listed is in an orbit"
    );
    let tie = letter_tie(setting, conventions);
    rows.sort_by_key(|r| (r.multiplicity, r.dimension, tie(r)));
    for pair in rows.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(
            a.multiplicity != b.multiplicity
                || a.dimension != b.dimension
                || (tie(a) >= 0 && tie(a) != tie(b)),
            "the convention data order the letters of {} and {}",
            a.site_symmetry,
            b.site_symmetry
        );
    }
    rows
}

/// The order of the letters among positions of equal multiplicity and dimension: by
/// `LETTER_ORDER`; in a setting derived from a printed one by a change of basis P, by the letter of
/// the position of the printed setting that P carries onto it (a vector x′ of the setting is P·x′ in
/// the printed one, ITA 2016 eq. (1.5.1.4), p. 76), so that a position keeps its letter. A position
/// without a place in the order gives −1.
fn letter_tie<'a>(
    setting: Setting<CrystalClass>,
    conventions: &'a Conventions,
) -> Box<dyn Fn(&Row) -> i64 + 'a> {
    let place =
        |found: Option<usize>| found.map_or(-1, |i| i64::try_from(i).expect("few positions"));
    match setting.derivation() {
        None => {
            let order = listed(&conventions.letter_order, setting);
            Box::new(move |row| place(order.iter().position(|s| *s == row.site_symmetry)))
        }
        Some((from, basis)) => {
            let printed: Vec<Basis> = special_rows(from, conventions)
                .into_iter()
                .map(|r| r.first)
                .collect();
            let p = *basis.rows();
            Box::new(move |row| {
                let carried: Vec<Basis> = row
                    .orbit
                    .iter()
                    .map(|v| key(&v.iter().map(|&x| apply(&p, x)).collect::<Vec<_>>()))
                    .collect();
                place(printed.iter().position(|f| carried.contains(f)))
            })
        }
    }
}

/// The Wyckoff positions of a setting, general position first, then by descending letter.
fn positions(setting: Setting<CrystalClass>, conventions: &Conventions) -> Box<[WyckoffPosition]> {
    let ops = setting.operations();
    let bravais_miller = bravais_miller(setting);
    let [h, k, l] = REPRESENTATIVE_VALUES;
    let values = MillerValues {
        h: Some(h),
        k: Some(k),
        l: Some(l),
    };
    let special = special_rows(setting, conventions);
    let letters: Vec<char> = ('a'..='z').collect();
    let general = (
        letters[special.len()],
        ops.len(),
        "1".to_string(),
        ops.iter()
            .map(|op| CoordinateTriplet::from_linear(*op.linear_part()))
            .collect::<Vec<_>>(),
        if bravais_miller { "h,k,i,l" } else { "h,k,l" }.to_string(),
    );
    let rows =
        std::iter::once(general).chain(special.into_iter().enumerate().rev().map(|(i, r)| {
            (
                letters[i],
                r.multiplicity,
                r.site_symmetry,
                r.coordinates,
                r.face,
            )
        }));
    rows.map(|(letter, multiplicity, site, coordinates, face)| {
        let miller: SymbolicIndices = face.parse().expect("a face of print reads back");
        let numbers = miller
            .substitute(values)
            .expect("the representative values give a face");
        let stab = setting
            .site_symmetry(Hkl(numbers))
            .expect("a face with small numbers has a site symmetry");
        assert_eq!(
            stab.multiplicity, multiplicity,
            "the face of a position with the representative values stays in it"
        );
        WyckoffPosition {
            letter,
            multiplicity,
            site_symmetry: site.into(),
            coordinates: coordinates.into(),
            miller_indices: miller,
            site_symmetry_operations: stab.operations.into(),
        }
    })
    .collect()
}

static POSITIONS: Cache<CrystalClass, Box<[Box<[WyckoffPosition]>]>> = Cache::new();

impl Setting<CrystalClass> {
    /// The Wyckoff positions for directions, as ITA 2016 Table 3.2.3.2 (pp. 745–769) prints them:
    /// general position first, then by descending letter; letters by multiplicity ascending, then
    /// fewer free parameters, then the convention data where neither decides. The point at the
    /// origin, not a direction, is left out. A setting ITA does not print (`mm2` settings 2 and 3,
    /// monoclinic unique axis a) has the positions of the setting it is derived from carried into
    /// its frame, each with the letter it has there.
    #[must_use]
    pub fn wyckoff_positions(self) -> &'static [WyckoffPosition] {
        let all = POSITIONS.get(self.key(), |class| {
            let conventions = Conventions::standard();
            class
                .settings()
                .iter()
                .map(|&s| positions(s, &conventions))
                .collect()
        });
        &all[self.index() - 1]
    }

    /// The Wyckoff position of a lattice direction or a face: the one whose first face has a site
    /// symmetry conjugate to that of the direction, decided exactly.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Panics
    ///
    /// Where a site symmetry is that of no position, a fault of the crate.
    pub fn wyckoff_position<D: Direction>(self, direction: D) -> Result<&'static WyckoffPosition> {
        let site = self.site_symmetry(direction)?.operations;
        Ok(
            conjugate_position(self.group(), &site, self.wyckoff_positions())
                .expect("every site symmetry of a class is that of one of its positions"),
        )
    }
}

/// The position among `positions` whose site symmetry, the operations that fix its first face or
/// edge, is conjugate in the group to `site`: g·site·g⁻¹ for some g; `None` where none is.
///
/// # Panics
///
/// Where a product of two operations of the group overflows, a fault of the crate: the operations
/// of a catalogue point group have small entries. Where an index in `site` is no operation of the
/// group, a fault of the caller.
pub(crate) fn conjugate_position<'a, const N: usize, T: TimeReversal>(
    group: &Group<PointLaw<N, T>>,
    site: &[usize],
    positions: &'a [WyckoffPosition<N>],
) -> Option<&'a WyckoffPosition<N>> {
    let table = group
        .table()
        .expect("the operations of a catalogue point group have small entries");
    let order = group.order();
    let product = |a: usize, b: usize| usize::from(table[a * order + b]);
    positions.iter().find(|p| {
        (0..order).any(|g| {
            let inverse = usize::from(
                group.inverse(u16::try_from(g).expect("the index of an operation fits in a u16")),
            );
            let mut conjugate: Vec<usize> = site
                .iter()
                .map(|&h| product(product(g, h), inverse))
                .collect();
            conjugate.sort_unstable();
            conjugate[..] == p.site_symmetry_operations[..]
        })
    })
}

#[cfg(test)]
mod tests;

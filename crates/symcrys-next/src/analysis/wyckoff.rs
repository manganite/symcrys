//! The Wyckoff positions of the point groups for directions (ITA 2016 § 3.2.1.2.2, p. 722: the
//! directions whose site symmetries are conjugate), computed from the operations of a setting in
//! any dimension: of the crystal classes as ITA 2016 Table 3.2.3.2 prints them, of the plane point
//! groups as Table 3.2.3.1 prints them.
//!
//! The special positions are the orbits of the subspaces V through the origin, of a dimension
//! between 0 and N, that are the fixed space of their stabiliser, V = Fix(Stab(V)); multiplicity,
//! oriented site-symmetry symbol, coordinates and first face (edge) follow from them. What a family
//! decides, its symmetry directions and the choices of ITA that follow no rule, the family gives
//! as data ([`Family`]; `docs/conventions.md`, "Site symmetry and Wyckoff positions of
//! the point groups"). The point at the origin (letter o) is not a direction and is left out.

use std::convert::Infallible;

use super::classification::classify;
use super::elements::{Element, direction};
use super::orbits::Direction;
use super::orbits::family::{Listed, Located};
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::error::Result;
use crate::group::{Group, PointLaw, action};
use crate::lattice::indices::{MillerValues, SymbolicIndices};
use crate::lattice::{Coordinates, Hkl, Uvw};
use crate::math::normal_form::{nullspace, primitive_echelon};
use crate::math::{Matrix, Vector};
use crate::notation::symbols::{origin, position};
use crate::op::{NonMagnetic, PointOp, TimeReversal};

pub(crate) mod affine;

pub use affine::AffineWyckoffPosition;

/// One Wyckoff position of a point group for directions: of a crystal class as ITA 2016 Table
/// 3.2.3.2 (pp. 745–769) prints it; in the plane (`N` = 2), of a plane point group for the
/// directions and edges, as ITA 2016 Table 3.2.3.1 (pp. 742–744) prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct WyckoffPosition<const N: usize> {
    letter: char,
    multiplicity: usize,
    site_symmetry: Box<str>,
    coordinates: Box<[Coordinates<N>]>,
    miller_indices: SymbolicIndices<N>,
    site_symmetry_operations: Box<[usize]>,
}

impl<const N: usize> WyckoffPosition<N> {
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
    /// general position; a monoclinic one `2` or `m`, not oriented. In the plane the symbol begins
    /// with the rotation point, `.` for a direction (`.m.` in `m`).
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
    /// face (edge), for values of h, k, l that keep it in the position (3, 2, 1; 3, 2 for an edge):
    /// the identity alone for the general position.
    #[must_use]
    pub fn site_symmetry_operations(&self) -> &[usize] {
        &self.site_symmetry_operations
    }

    /// The first face (edge) with the representative values of its indices: a face of the
    /// position whose site symmetry is that of the position.
    pub(crate) fn first_face(&self) -> [i64; N] {
        self.miller_indices
            .substitute(representative_values::<N>())
            .expect("the first face of a position has small indices")
    }
}

/// What a family of point groups without time reversal gives the computation of its Wyckoff
/// positions: implemented by the families of the catalogue, with their data.
pub(crate) trait Family<const N: usize>: PointGroupKey<Operation = PointOp<N>> {
    /// What the computation needs to know of a setting.
    fn frame(setting: Setting<Self>) -> Frame<Self, N>;

    /// The convention data of the family.
    fn conventions() -> Conventions<Self>;

    /// The operations of a setting as a group.
    fn group(setting: Setting<Self>) -> &'static Group<PointLaw<N, NonMagnetic>>;

    /// The cache of the positions of the family.
    fn cache() -> &'static Cache<Self, Box<[Box<[WyckoffPosition<N>]>]>>;
}

/// The Wyckoff positions of a setting of a family of point groups, computed once per group.
pub(crate) fn positions_of<K: Family<N>, const N: usize>(
    setting: Setting<K>,
) -> &'static [WyckoffPosition<N>] {
    let all = K::cache().get(setting.key(), |key| {
        let conventions = K::conventions();
        K::settings_of(key)
            .iter()
            .map(|&s| positions(s, &conventions))
            .collect()
    });
    &all[setting.index() - 1]
}

/// The position of a setting whose site symmetry is conjugate to `site`.
///
/// # Panics
///
/// Where none is, a fault of the crate: every site symmetry of a point group is that of one of
/// its positions.
pub(crate) fn conjugate_of<K: Family<N>, const N: usize>(
    setting: Setting<K>,
    site: &[usize],
) -> &'static WyckoffPosition<N> {
    conjugate_position(K::group(setting), site, positions_of(setting))
        .expect("every site symmetry of a point group is that of one of its positions")
}

impl<K: Family<N>, D: Direction<N>, const N: usize> Located<K, D> for PointOp<N> {
    type Position = WyckoffPosition<N>;

    fn wyckoff_position_of(setting: Setting<K>, direction: D) -> Result<&'static Self::Position> {
        let site = setting.site_symmetry(direction)?.operations;
        Ok(conjugate_of(setting, &site))
    }
}

impl<K: Family<N>, const N: usize> Listed<K> for PointOp<N> {
    type Position = WyckoffPosition<N>;

    fn wyckoff_positions_of(setting: Setting<K>) -> &'static [Self::Position] {
        positions_of(setting)
    }
}

/// How the oriented site-symmetry symbol of a setting is written.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Symbol<const N: usize> {
    /// One position per set of symmetry directions of the lattice, in their order (ITA 2016
    /// Table 2.1.3.1, p. 151), after the rotation point where `rotation_point` (in the plane).
    /// `set_order` orders the characters of a set.
    Oriented {
        rotation_point: bool,
        directions: &'static [&'static [Uvw<N>]],
        set_order: SetOrder,
    },
    /// `2` or `m`, not oriented: a monoclinic group.
    Unoriented,
}

/// The order of the characters of a set of symmetry directions that holds more than one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetOrder {
    /// In the order of the directions of the set: the point groups, as ITA 2016 Table 3.2.3.2
    /// prints them (`m.m2` for the direction [110] of 4/mmm, p. 752).
    Directions,
    /// As a point-group symbol writes them, by [`entry_rank`]: the groups with translations, as
    /// the space-group tables print them (`m.2m` for both orientations of mm2 in 4/mmm, ITA 2016
    /// § 2.1.3.12, p. 163).
    Kind,
}

/// What a family decides of a setting for the computation of its positions.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame<K, const N: usize> {
    /// How the site symmetry is written.
    pub(crate) symbol: Symbol<N>,
    /// Whether faces (edges) are written with Bravais–Miller indices: hexagonal axes.
    pub(crate) bravais_miller: bool,
    /// Whether the first face of a special position is chosen among the faces of its orbit by
    /// [`face_rank`] (the hexagonal family), rather than the one the site of the first point fixes.
    pub(crate) ranked_faces: bool,
    /// The setting this one is derived from by a change of basis, and the basis P of this one in
    /// that one (a vector x′ here is P·x′ there); none for a setting ITA prints.
    pub(crate) derivation: Option<(Setting<K>, Matrix<i64, N>)>,
}

/// A table of convention data: per setting (key and index) a list of symbols or patterns.
pub(crate) type Table<K> = Vec<(K, usize, Vec<&'static str>)>;

/// The convention data of the Wyckoff positions of a family, as the computation takes them (GUIDE.md
/// §3: where ITA's choice follows no rule); the tests check that each entry is needed.
#[derive(Debug, Clone)]
pub(crate) struct Conventions<K> {
    /// The order of the Wyckoff letters among positions of equal multiplicity and dimension, for
    /// which print states no rule (ITA 2016 § 2.1.3.11 (ii), p. 162: the letter "is merely a
    /// coding scheme"; § 3.2.1.2.3, p. 727): the oriented site-symmetry symbols of those
    /// positions in letter order.
    pub(crate) letter_order: Table<K>,
    /// The first representatives of the positions where ITA prints another element of the orbit
    /// than the rule gives.
    pub(crate) first_points: Table<K>,
    /// The first faces where ITA prints another face of the orbit than the rule gives.
    pub(crate) first_faces: Table<K>,
}

impl<K: Copy> Conventions<K> {
    /// The tables from their data.
    pub(crate) fn new(
        letter_order: &[(K, usize, &[&'static str])],
        first_points: &[(K, usize, &[&'static str])],
        first_faces: &[(K, usize, &[&'static str])],
    ) -> Self {
        let table = |t: &[(K, usize, &[&'static str])]| -> Table<K> {
            t.iter().map(|&(k, i, l)| (k, i, l.to_vec())).collect()
        };
        Self {
            letter_order: table(letter_order),
            first_points: table(first_points),
            first_faces: table(first_faces),
        }
    }
}

fn listed<K: PointGroupKey>(table: &Table<K>, s: Setting<K>) -> &[&'static str] {
    table
        .iter()
        .find(|(k, i, _)| *k == s.key() && *i == s.index())
        .map_or(&[], |(_, _, l)| l)
}

/// The values of h, k, l substituted into a printed face (edge) to find its site symmetry, the
/// first N of them: any values that keep every printed face in its position give the same result,
/// with hexagonal and rhombohedral axes too.
const REPRESENTATIVE_VALUES: &[i64] = &[3, 2, 1];

/// The representative values of N indices.
fn representative_values<const N: usize>() -> MillerValues {
    let value = |i: usize| (i < N).then(|| REPRESENTATIVE_VALUES[i]);
    MillerValues {
        h: value(0),
        k: value(1),
        l: value(2),
    }
}

/// Integer vectors of dimension N as rows: a basis of a subspace, or a system of equations.
type Vectors<const N: usize> = Vec<[i64; N]>;

/// The matrix W of a point operation as its rows.
pub(super) fn rows<const N: usize>(op: &PointOp<N>) -> [[i64; N]; N] {
    *op.linear_part().rows()
}

/// The entries of the operations and vectors of a point group are small: no product overflows.
pub(super) const SMALL: &str = "the operations and subspaces of a point group have small entries";

/// W·v.
fn apply<const N: usize>(w: &[[i64; N]; N], v: [i64; N]) -> [i64; N] {
    *Matrix::new(*w)
        .checked_apply(&Vector::new(v))
        .expect(SMALL)
        .components()
}

/// h·W: a face (a row) carried by the transpose; over a group the same set as h·W⁻¹.
pub(super) fn apply_to_face<const N: usize>(w: &[[i64; N]; N], h: [i64; N]) -> [i64; N] {
    *Matrix::new(*w)
        .transpose()
        .checked_apply(&Vector::new(h))
        .expect(SMALL)
        .components()
}

/// The rows of W − I.
fn minus_identity<const N: usize>(w: &[[i64; N]; N]) -> Vectors<N> {
    (0..N)
        .map(|i| std::array::from_fn(|j| w[i][j] - i64::from(i == j)))
        .collect()
}

/// The rows of Wᵀ − I.
fn transpose_minus_identity<const N: usize>(w: &[[i64; N]; N]) -> Vectors<N> {
    (0..N)
        .map(|i| std::array::from_fn(|j| w[j][i] - i64::from(i == j)))
        .collect()
}

/// The canonical form of a subspace, its reduced echelon form.
pub(super) fn key<const N: usize>(basis: &[[i64; N]]) -> Vectors<N> {
    primitive_echelon(basis).0
}

/// The indices of the operations that fix every vector of a basis.
fn stabiliser<const N: usize>(ops: &[[[i64; N]; N]], basis: &[[i64; N]]) -> Vec<usize> {
    let Ok(h) = action::stabiliser(ops, |w| {
        Ok::<_, Infallible>(basis.iter().all(|&v| apply(w, v) == v))
    });
    h
}

/// The orbit of a subspace, each once, in the order the operations reach them, by canonical form.
pub(super) fn orbit<const N: usize>(
    ops: &[[[i64; N]; N]],
    basis: &[[i64; N]],
    image: fn(&[[i64; N]; N], [i64; N]) -> [i64; N],
) -> Vec<Vectors<N>> {
    let Ok(out) = action::images(ops, |w| {
        Ok::<_, Infallible>(key(&basis.iter().map(|&v| image(w, v)).collect::<Vec<_>>()))
    });
    out
}

/// The order in which the rule picks the first element of an orbit of subspaces: by the reduced
/// echelon form, the smallest greatest coefficient, then the fewest negative coefficients, then
/// the fewest non-zero ones, then the earliest pivots, then the greatest coefficients in reading
/// order.
pub(super) fn point_rank<const N: usize>(basis: &[[i64; N]]) -> Vec<i64> {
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
pub(super) fn face_rank<const N: usize>(basis: &[[i64; N]]) -> Vec<i64> {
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

/// The span of a printed pattern (`x,2x,z`, `0,1,-1`): the columns of its coordinates, or the
/// vector.
fn pattern_span<const N: usize>(pattern: &str) -> Vectors<N> {
    // A vector such as `0,1,-1` reads as constant terms: it is no pattern of parameters.
    if let Ok(t) = pattern.parse::<Coordinates<N>>()
        && t.constant.components().iter().all(|c| c.is_zero())
    {
        let m = t.linear.rows();
        return (0..N)
            .map(|j| std::array::from_fn(|i| m[i][j]))
            .filter(|v: &[i64; N]| v.iter().any(|&x| x != 0))
            .collect();
    }
    let v: Vec<i64> = pattern
        .split(',')
        .map(|x| x.parse().expect("convention data are numbers"))
        .collect();
    vec![
        v.try_into()
            .expect("a vector of convention data has N components"),
    ]
}

/// The coordinate matrix of a subspace from its echelon form: column p (a pivot) holds the row with
/// pivot p, so that the coordinates are linear in the parameters named after the pivots.
fn coordinate_matrix<const N: usize>(basis: &[[i64; N]]) -> [[i64; N]; N] {
    let (rows, pivots) = primitive_echelon(basis);
    let mut m = [[0; N]; N];
    for (row, &p) in rows.iter().zip(&pivots) {
        for (i, &x) in row.iter().enumerate() {
            m[i][p] = x;
        }
    }
    m
}

/// A face as ITA writes it: numbers for a single face, otherwise the indices as linear forms in
/// the parameters named after the pivots (h, k, l), a sum with its positive terms first (`2k-h`);
/// with hexagonal axes Bravais–Miller indices, the third i, `i` where it is −h − k of two
/// parameters.
pub(super) fn format_face<const N: usize>(basis: &[[i64; N]], bravais_miller: bool) -> String {
    let (rows, pivots) = primitive_echelon(basis);
    let names = ['h', 'k', 'l'];
    let components: Vec<Vec<i64>> = (0..N)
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
    let mut out: Vec<String> = components.iter().map(|c| text(c)).collect();
    if bravais_miller {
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
        out.insert(2, if both { "i".to_string() } else { text(&i) });
    }
    out.join(",")
}

/// The elements of the matrices of a site group, without time reversal.
fn site_elements<const N: usize>(site: &[[[i64; N]; N]]) -> Vec<Element<N>> {
    site.iter()
        .map(|w| Element {
            class: classify(&Matrix::new(*w)).expect(SMALL),
            reversed: false,
        })
        .collect()
}

/// The order of the group the matrices of a site group generate, at most `bound`, its order.
fn generated_order<const N: usize>(generators: &[[[i64; N]; N]], bound: usize) -> usize {
    let generators: Vec<PointOp<N>> = generators
        .iter()
        .map(|w| PointOp::new(Matrix::new(*w), (), NonMagnetic).expect(SMALL))
        .collect();
    Group::from_generators(PointLaw::default(), &generators, bound)
        .expect("the elements of a site group generate a subgroup of it")
        .order()
}

/// The n of the entries `n/m` that the short symbol of a site group writes `m`: 2, and 4 where
/// the site group is cubic, with threefold rotations about more than one axis (ITA 2016
/// § 2.1.3.4, pp. 151–152; `4/mm.m` but `m-3m`, ITA 2006 Pm3̄m 3c and 1a).
fn short_mirrors<const N: usize>(elements: &[Element<N>]) -> &'static [u32] {
    let threefold = elements
        .iter()
        .filter(|e| e.proper() && e.order() == 3)
        .count();
    if threefold > 2 { &[2, 4] } else { &[2] }
}

/// The symbol of a site group that is not oriented, of a monoclinic group: the entry along its
/// axis (`2`, `m`, `2/m`), `-1` for the inversion alone.
fn unoriented<const N: usize>(elements: &[Element<N>]) -> String {
    elements
        .iter()
        .find_map(Element::axis)
        .map_or_else(|| origin(elements), |d| position(elements, d))
}

/// The order of the characters within a set of symmetry directions: by descending n (2 for `m`),
/// then a rotation `n`, `n/m`, a rotoinversion `-n`, a reflection `m`.
fn entry_rank(entry: &str) -> (std::cmp::Reverse<u32>, u8) {
    let digits: String = entry.chars().filter(char::is_ascii_digit).take(1).collect();
    let n = digits.parse().unwrap_or(2);
    let kind = if entry == "m" {
        3
    } else if entry.starts_with('-') {
        2
    } else {
        u8::from(entry.contains('/'))
    };
    (std::cmp::Reverse(n), kind)
}

/// The oriented site-symmetry symbol of a site group: in the plane its rotation first; per set of
/// symmetry directions the entries of a full symbol along each orbit of its directions under the
/// site group (`m`, `2`, `-4`, `2/m`), `1`s left out, in the [`SetOrder`] of the family, a dot for
/// a set without one; an entry `n/m` written `m` where the short symbol of the site group writes
/// it so ([`short_mirrors`]) and the elements the symbol then names generate the site group
/// (`m.mm`, but `2/m..` and `4/mm.m`); `-1` for the inversion alone.
pub(crate) fn oriented_symbol<const N: usize>(symbol: Symbol<N>, site: &[[[i64; N]; N]]) -> String {
    if site.len() == 1 {
        return "1".to_string();
    }
    let elements = site_elements(site);
    let (rotation_point, directions, set_order) = match symbol {
        Symbol::Unoriented => return unoriented(&elements),
        Symbol::Oriented {
            rotation_point,
            directions,
            set_order,
        } => (rotation_point, directions, set_order),
    };
    // Per set, the entries other than `1` with their directions: one per orbit of the lines of
    // the set under the site group.
    let mut sets: Vec<Vec<([i64; N], String)>> = Vec::new();
    for set in directions {
        let mut seen: Vec<Vectors<N>> = Vec::new();
        let mut entries = Vec::new();
        for d in set.iter().map(|d| d.0) {
            if seen.contains(&key(&[d])) {
                continue;
            }
            seen.extend(orbit(site, &[d], apply));
            let axis = direction(d);
            let entry = position(&elements, axis);
            if entry != "1" {
                entries.push((axis, entry));
            }
        }
        sets.push(entries);
    }
    let short_mirrors = short_mirrors(&elements);
    let shortened: Vec<Vec<([i64; N], String)>> = sets
        .iter()
        .map(|entries| {
            entries
                .iter()
                .map(|(d, e)| {
                    let short = short_mirrors.iter().any(|n| *e == format!("{n}/m"));
                    (*d, if short { "m".to_string() } else { e.clone() })
                })
                .collect()
        })
        .collect();
    if shortened != sets {
        // The elements the short symbol names: along an entry `m` the reflections, along
        // another every element.
        let named: Vec<[[i64; N]; N]> = elements
            .iter()
            .zip(site)
            .filter(|(e, _)| {
                shortened.iter().flatten().any(|(d, entry)| {
                    e.axis() == Some(*d) && (entry != "m" || (!e.proper() && e.order() == 2))
                })
            })
            .map(|(_, w)| *w)
            .collect();
        if generated_order(&named, site.len()) == site.len() {
            sets = shortened;
        }
    }
    let mut symbol = String::new();
    if rotation_point {
        // The rotations about the point: a rotation of the plane fixes no direction but the zero.
        let n = site.iter().filter(|w| det(w) == 1).count();
        symbol.push_str(&if n >= 2 {
            n.to_string()
        } else {
            ".".to_string()
        });
    }
    for entries in &mut sets {
        if entries.is_empty() {
            symbol.push('.');
        }
        if set_order == SetOrder::Kind {
            entries.sort_by_key(|(_, e)| entry_rank(e));
        }
        for (_, e) in entries.iter() {
            symbol.push_str(e);
        }
    }
    if symbol.chars().all(|c| c == '.') {
        return origin(&elements);
    }
    symbol
}

/// det W.
fn det<const N: usize>(w: &[[i64; N]; N]) -> i64 {
    Matrix::new(*w)
        .det()
        .expect("an operation of a point group has determinant ±1")
}

/// A special position: the orbit of a subspace through the origin.
struct Special<const N: usize> {
    dimension: usize,
    multiplicity: usize,
    orbit: Vec<Vectors<N>>,
}

/// The special positions: orbits of the subspaces V of a dimension between 0 and N with
/// V = Fix(Stab(V)).
fn special_positions<const N: usize>(ops: &[[[i64; N]; N]]) -> Vec<Special<N>> {
    let mut candidates: Vec<(Vectors<N>, Vectors<N>)> = Vec::new();
    let add = |equations: Vectors<N>, candidates: &mut Vec<(Vectors<N>, Vectors<N>)>| {
        let basis = nullspace(&equations);
        if basis.is_empty() || basis.len() == N {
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
        let list: Vec<Vectors<N>> = candidates.iter().map(|(_, e)| e.clone()).collect();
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
    let mut done: Vec<Vectors<N>> = Vec::new();
    for (k, _) in &candidates {
        if done.contains(k) {
            continue;
        }
        let stab = stabiliser(ops, k);
        let equations: Vectors<N> = stab.iter().flat_map(|&i| minus_identity(&ops[i])).collect();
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
struct Row<const N: usize> {
    multiplicity: usize,
    dimension: usize,
    site_symmetry: String,
    coordinates: Vec<Coordinates<N>>,
    face: String,
    first: Vectors<N>,
    orbit: Vec<Vectors<N>>,
}

/// The special positions of a setting in letter order, letter a first.
fn special_rows<K, const N: usize>(setting: Setting<K>, conventions: &Conventions<K>) -> Vec<Row<N>>
where
    K: Family<N>,
{
    let ops: Vec<[[i64; N]; N]> = setting.operations().iter().map(rows).collect();
    let frame = K::frame(setting);
    let point_exceptions: Vec<Vectors<N>> = listed(&conventions.first_points, setting)
        .iter()
        .map(|p| key(&pattern_span(p)))
        .collect();
    let face_exceptions: Vec<Vectors<N>> = listed(&conventions.first_faces, setting)
        .iter()
        .map(|p| key(&pattern_span(p)))
        .collect();
    let mut used = 0;
    let mut rows: Vec<Row<N>> = special_positions(&ops)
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
            let Ok(coordinates) = action::images(&ops, |w| {
                let image = Matrix::new(*w).checked_mul(&Matrix::new(m)).expect(SMALL);
                Ok::<_, Infallible>(Coordinates::from_linear(image))
            });
            let site: Vec<[[i64; N]; N]> =
                stabiliser(&ops, &first).iter().map(|&i| ops[i]).collect();
            let equations: Vectors<N> = site.iter().flat_map(transpose_minus_identity).collect();
            let mut face = nullspace(&equations);
            if frame.ranked_faces {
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
                site_symmetry: oriented_symbol(frame.symbol, &site),
                coordinates,
                face: format_face(&face, frame.bravais_miller),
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
    let tie = letter_tie(setting, frame.derivation, conventions);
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

/// The order of the letters among positions of equal multiplicity and dimension: by the letter
/// order of the convention data; in a setting derived from a printed one by a change of basis P,
/// by the letter of the position of the printed setting that P carries onto it (a vector x′ of the
/// setting is P·x′ in the printed one, ITA 2016 eq. (1.5.1.4), p. 76), so that a position keeps
/// its letter. A position without a place in the order gives −1.
fn letter_tie<'a, K, const N: usize>(
    setting: Setting<K>,
    derivation: Option<(Setting<K>, Matrix<i64, N>)>,
    conventions: &'a Conventions<K>,
) -> Box<dyn Fn(&Row<N>) -> i64 + 'a>
where
    K: Family<N>,
{
    let place =
        |found: Option<usize>| found.map_or(-1, |i| i64::try_from(i).expect("few positions"));
    match derivation {
        None => {
            let order = listed(&conventions.letter_order, setting);
            Box::new(move |row| place(order.iter().position(|s| *s == row.site_symmetry)))
        }
        Some((from, basis)) => {
            let printed: Vec<Vectors<N>> = special_rows(from, conventions)
                .into_iter()
                .map(|r| r.first)
                .collect();
            let p = *basis.rows();
            Box::new(move |row| {
                let carried: Vec<Vectors<N>> = row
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
fn positions<K, const N: usize>(
    setting: Setting<K>,
    conventions: &Conventions<K>,
) -> Box<[WyckoffPosition<N>]>
where
    K: Family<N>,
{
    let ops = setting.operations();
    let frame = K::frame(setting);
    let values = representative_values::<N>();
    let special = special_rows(setting, conventions);
    let letters: Vec<char> = ('a'..='z').collect();
    let every: Vectors<N> = (0..N)
        .map(|i| std::array::from_fn(|j| i64::from(i == j)))
        .collect();
    let general = (
        letters[special.len()],
        ops.len(),
        "1".to_string(),
        ops.iter()
            .map(|op| Coordinates::from_linear(*op.linear_part()))
            .collect::<Vec<_>>(),
        format_face(&every, frame.bravais_miller),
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
        let miller: SymbolicIndices<N> = face.parse().expect("a face of print reads back");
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

//! The Cartesian frame of a cell given by its parameters against ITC Vol. B, 3rd ed. (2008),
//! § 1.1.5.2, Eqs. (1.1.5.11)–(1.1.5.14), p. 8, re-parsed from
//! `references/itc/vol-b-2008-1.1.5.2-cartesian-frame.md`. Print constructs the frame from a
//! direct-lattice vector `r_L` along e₁ and a reciprocal-lattice vector r* ⟂ `r_L` along e₂, with
//! e₃ = e₁ × e₂, and gives the Cartesian components `T^i_k` of the basis vectors from the metric
//! alone; the test evaluates the expressions of Eq. (1.1.5.14) as the transcription writes them,
//! in its notation. The frame of the crate (`docs/process/conventions.md`, "Cartesian frame") is
//! that construction with `r_L` = a and r* = c*, its axes named x = e₁, y = −e₃, z = e₂ (a rule of
//! the crate).

#![allow(clippy::needless_range_loop)] // the indices are those of the printed formulas

mod common;

use common::markdown::Document;
use symcrys::lattices::{CellParameters, LatticeBasis, PlaneCellParameters};

const REFERENCE: &str = "references/itc/vol-b-2008-1.1.5.2-cartesian-frame.md";

/// The direct-lattice vector along e₁ and the reciprocal-lattice vector along e₂ that give the
/// frame of the crate: `r_L` = a, r* = c*.
const U: [f64; 3] = [1.0, 0.0, 0.0];
const H: [f64; 3] = [0.0, 0.0, 1.0];

/// The basis of a cell goes through `sin` and `cos` of the platform (GUIDE.md §4): the two
/// computations agree within this, relative to the largest edge, for the cells of [`cells`].
const LIBRARY_RELATIVE: f64 = 1e-13;

fn rows() -> Vec<(String, String, String)> {
    let doc = Document::parse(&common::read(REFERENCE));
    let table = doc
        .tables()
        .unwrap()
        .into_iter()
        .next()
        .expect("the table of the formulas");
    let (eq, quantity, expression) = (
        table.column("Eq.").unwrap(),
        table.column("Quantity").unwrap(),
        table.column("Expression").unwrap(),
    );
    table
        .rows
        .iter()
        .map(|r| (r[eq].clone(), r[quantity].clone(), r[expression].clone()))
        .collect()
}

/// The permutation symbol `e_kip`.
fn permutation(k: usize, i: usize, p: usize) -> f64 {
    match (k, i, p) {
        (0, 1, 2) | (1, 2, 0) | (2, 0, 1) => 1.0,
        (0, 2, 1) | (2, 1, 0) | (1, 0, 2) => -1.0,
        _ => 0.0,
    }
}

/// The inverse of a symmetric 3 × 3 matrix and its determinant, from its cofactors.
fn inverse(g: &[[f64; 3]; 3]) -> ([[f64; 3]; 3], f64) {
    let cofactor = |i: usize, j: usize| {
        let (r0, r1) = ((i + 1) % 3, (i + 2) % 3);
        let (c0, c1) = ((j + 1) % 3, (j + 2) % 3);
        g[r0][c0] * g[r1][c1] - g[r0][c1] * g[r1][c0]
    };
    let det: f64 = (0..3).map(|j| g[0][j] * cofactor(0, j)).sum();
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = cofactor(j, i) / det;
        }
    }
    (out, det)
}

/// The quantities of a cell that the printed formulas name: the metric tensors `g_ij` and `g^ij`,
/// the volume V, and the lengths of `r_L` = `u^i a_i` and r* = `h_k a^k`.
struct Cell {
    g: [[f64; 3]; 3],
    g_up: [[f64; 3]; 3],
    volume: f64,
    r_l: f64,
    r_star: f64,
}

fn quantities(p: &CellParameters) -> Cell {
    let lengths = [p.a, p.b, p.c];
    let cos = [p.alpha, p.beta, p.gamma].map(|x| x.to_radians().cos());
    // g_ij = a_i · a_j; the angle between a_i and a_j is that opposite the third axis.
    let mut g = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            g[i][j] = if i == j {
                lengths[i] * lengths[i]
            } else {
                lengths[i] * lengths[j] * cos[3 - i - j]
            };
        }
    }
    let (g_up, det) = inverse(&g);
    let length = |v: &[f64; 3], m: &[[f64; 3]; 3]| {
        (0..3)
            .flat_map(|i| (0..3).map(move |j| (i, j)))
            .map(|(i, j)| v[i] * m[i][j] * v[j])
            .sum::<f64>()
            .sqrt()
    };
    Cell {
        g,
        g_up,
        volume: det.sqrt(),
        r_l: length(&U, &g),
        r_star: length(&H, &g_up),
    }
}

/// A factor of a printed product: its symbol, whether its indices are superscripts, and its
/// indices (`g_ki`, `u^i`, `e_kip`).
struct Factor {
    symbol: String,
    upper: bool,
    indices: Vec<char>,
}

/// A printed expression of Eq. (1.1.5.14): a scalar in parentheses, its numerator over a product
/// of lengths, and a product of factors with indices, summed over each index that occurs twice
/// (`(V/(|r_L| |r*|)) e_kip u^i g^pl h_l`).
struct Expression {
    numerator: String,
    lengths: Vec<String>,
    factors: Vec<Factor>,
}

fn expression(text: &str) -> Expression {
    let rest = text
        .strip_prefix('(')
        .expect("a scalar in parentheses first");
    let mut depth = 1;
    let end = rest
        .char_indices()
        .find(|&(_, c)| {
            depth += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            depth == 0
        })
        .map(|(i, _)| i)
        .expect("the scalar closes");
    let (scalar, factors) = (&rest[..end], rest[end + 1..].trim());
    let (numerator, denominator) = scalar.split_once('/').expect("a quotient");
    let lengths = denominator
        .trim_matches(|c| c == '(' || c == ')')
        .split_whitespace()
        .map(|l| {
            l.strip_prefix('|')
                .and_then(|l| l.strip_suffix('|'))
                .unwrap_or_else(|| panic!("a length |x|: {l}"))
                .to_string()
        })
        .collect();
    let factors = factors
        .split_whitespace()
        .map(|f| {
            let (symbol, upper, indices) = match (f.split_once('_'), f.split_once('^')) {
                (Some((s, i)), None) => (s, false, i),
                (None, Some((s, i))) => (s, true, i),
                _ => panic!("a factor with indices: {f}"),
            };
            Factor {
                symbol: symbol.to_string(),
                upper,
                indices: indices.chars().collect(),
            }
        })
        .collect();
    Expression {
        numerator: numerator.to_string(),
        lengths,
        factors,
    }
}

impl Expression {
    /// The value for the free index k = `k`: the scalar times the sum over the indices that occur
    /// twice of the product of the factors, each as the notation of the transcription names it.
    fn value(&self, cell: &Cell, k: usize) -> f64 {
        let length = |name: &str| match name {
            "r_L" => cell.r_l,
            "r*" => cell.r_star,
            other => panic!("no length {other}"),
        };
        let numerator = match self.numerator.as_str() {
            "1" => 1.0,
            "V" => cell.volume,
            other => panic!("no numerator {other}"),
        };
        let scalar = numerator / self.lengths.iter().map(|l| length(l)).product::<f64>();
        let mut summed: Vec<char> = Vec::new();
        for f in &self.factors {
            for &i in &f.indices {
                if i != 'k' && !summed.contains(&i) {
                    summed.push(i);
                }
            }
        }
        let n = u32::try_from(summed.len()).unwrap();
        let mut sum = 0.0;
        for assignment in 0..3_usize.pow(n) {
            let index = |c: char| -> usize {
                if c == 'k' {
                    return k;
                }
                let p = u32::try_from(summed.iter().position(|&s| s == c).unwrap()).unwrap();
                (assignment / 3_usize.pow(p)) % 3
            };
            let term: f64 = self
                .factors
                .iter()
                .map(|f| {
                    let ix: Vec<usize> = f.indices.iter().map(|&c| index(c)).collect();
                    match (f.symbol.as_str(), f.upper, ix.as_slice()) {
                        ("g", false, &[i, j]) => cell.g[i][j],
                        ("g", true, &[i, j]) => cell.g_up[i][j],
                        ("u", true, &[i]) => U[i],
                        ("h", false, &[i]) => H[i],
                        ("e", false, &[i, j, l]) => permutation(i, j, l),
                        _ => panic!("no factor {}", f.symbol),
                    }
                })
                .product();
            sum += term;
        }
        scalar * sum
    }
}

/// `T^i_k` of Eq. (1.1.5.14) for the cell `p`, evaluated as printed: `t[k][i]`, the component
/// along `e_i` of `a_k` (Eq. (1.1.5.13)).
fn printed_components(p: &CellParameters) -> [[f64; 3]; 3] {
    let cell = quantities(p);
    let mut t = [[f64::NAN; 3]; 3];
    let mut read = 0;
    for (eq, quantity, text) in rows() {
        if eq != "1.1.5.14" {
            continue;
        }
        let i: usize = quantity
            .strip_prefix("T^")
            .and_then(|q| q.strip_suffix("_k"))
            .unwrap_or_else(|| panic!("a component T^i_k: {quantity}"))
            .parse()
            .unwrap();
        let e = expression(&text);
        for (k, row) in t.iter_mut().enumerate() {
            row[i - 1] = e.value(&cell, k);
        }
        read += 1;
    }
    assert_eq!(read, 3, "Eq. (1.1.5.14) gives the three components");
    t
}

/// Cells of every lattice system, oblique ones among them, not nearly flat.
fn cells() -> Vec<CellParameters> {
    let edges = [[1.0, 1.0, 1.0], [3.2, 4.7, 9.1], [11.0, 2.5, 0.8]];
    let angles = [55.0, 60.0, 75.0, 90.0, 104.5, 120.0, 128.0];
    let mut out = Vec::new();
    for [a, b, c] in edges {
        for alpha in angles {
            for beta in angles {
                for gamma in angles {
                    let p = CellParameters {
                        a,
                        b,
                        c,
                        alpha,
                        beta,
                        gamma,
                    };
                    if common::volume_ratio(alpha, beta, gamma) > 0.2 {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

#[test]
fn the_basis_of_a_cell_is_that_of_the_printed_construction_with_r_l_a_and_r_star_c_star() {
    // r_L · r* = u^i h_i = 0, as print requires (p. 8).
    assert_eq!((0..3).map(|i| U[i] * H[i]).sum::<f64>(), 0.0);
    let cells = cells();
    assert!(cells.len() > 500, "{} cells", cells.len());
    for p in cells {
        let t = printed_components(&p);
        let lattice = p.lattice_basis().unwrap();
        let basis = lattice.basis().rows();
        let scale = p.a.max(p.b).max(p.c);
        for (k, t_k) in t.iter().enumerate() {
            // x = e₁, y = −e₃, z = e₂.
            let expected = [t_k[0], -t_k[2], t_k[1]];
            let got = [basis[0][k], basis[1][k], basis[2][k]];
            for (g, e) in got.iter().zip(expected) {
                assert!(
                    (g - e).abs() <= LIBRARY_RELATIVE * scale,
                    "{p:?}: edge {k} is {got:?}, print gives {expected:?}"
                );
            }
        }
    }
}

#[test]
fn the_volume_of_a_cell_is_the_root_of_the_determinant_of_its_metric() {
    // V² = det G (ITA 2016 § 1.3.2.3, p. 24), with G from the parameters; over abc the root of
    // 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ; and the volume of the reciprocal cell is 1/V
    // (§ 1.3.2.5, p. 27).
    for p in cells() {
        let lattice = p.lattice_basis().unwrap();
        let volume = lattice.volume().unwrap();
        let close = |x: f64, y: f64| (x - y).abs() <= LIBRARY_RELATIVE * y;
        assert!(close(volume, quantities(&p).volume), "{p:?}: {volume}");
        let ratio = common::volume_ratio(p.alpha, p.beta, p.gamma);
        assert!(close(volume / (p.a * p.b * p.c), ratio), "{p:?}: {volume}");
        let reciprocal = LatticeBasis::new(lattice.reciprocal().unwrap()).unwrap();
        assert!(close(reciprocal.volume().unwrap(), 1.0 / volume), "{p:?}");
        // The plane: V = ab sin γ.
        let plane = PlaneCellParameters {
            a: p.a,
            b: p.b,
            gamma: p.gamma,
        };
        let area = plane.lattice_basis().unwrap().volume().unwrap();
        assert!(close(area, p.a * p.b * p.gamma.to_radians().sin()), "{p:?}");
    }
}

#[test]
fn a_cell_of_the_plane_is_the_section_z_0_of_the_frame_of_a_cell() {
    let (a, b) = (3.2, 4.7);
    for gamma in [55.0, 60.0, 90.0, 104.5, 120.0, 128.0] {
        let plane = PlaneCellParameters { a, b, gamma }.lattice_basis().unwrap();
        let space = CellParameters {
            a,
            b,
            c: 1.0,
            alpha: 90.0,
            beta: 90.0,
            gamma,
        }
        .lattice_basis()
        .unwrap();
        let (plane, space) = (plane.basis().rows(), space.basis().rows());
        for i in 0..2 {
            for j in 0..2 {
                assert!(
                    (plane[i][j] - space[i][j]).abs() <= LIBRARY_RELATIVE * b,
                    "γ = {gamma}: {plane:?} against {space:?}"
                );
            }
        }
        assert_eq!([space[2][0], space[2][1]], [0.0, 0.0], "γ = {gamma}");
    }
}

//! The Cartesian frame of a cell given by its parameters against ITC Vol. B, 3rd ed. (2008),
//! § 1.1.5.2, Eqs. (1.1.5.11)–(1.1.5.14), p. 8, re-parsed from
//! `references/itc/vol-b-2008-1.1.5.2-cartesian-frame.md`. Print constructs the frame from a
//! direct-lattice vector `r_L` along e₁ and a reciprocal-lattice vector r* ⟂ `r_L` along e₂, with
//! e₃ = e₁ × e₂, and gives the Cartesian components `T^i_k` of the basis vectors from the metric
//! alone. The frame of the crate (`docs/conventions.md`, "Cartesian frame") is that construction
//! with `r_L` = a and r* = c*, its axes named x = e₁, y = −e₃, z = e₂ (a rule of the crate).

#![allow(clippy::needless_range_loop)] // the indices are those of the printed formulas

mod common;

use common::markdown::Document;
use symcrys_next::CellParameters;
use symcrys_next::plane::PlaneCellParameters;

const REFERENCE: &str = "references/itc/vol-b-2008-1.1.5.2-cartesian-frame.md";

/// The formulas this test computes, as the transcription writes them: equation, quantity,
/// expression.
const COMPUTED: [(&str, &str, &str); 11] = [
    ("1.1.5.11", "r", "x^i a_i"),
    ("1.1.5.12", "r", "X^k e_k"),
    ("1.1.5.12", "e_1", "r_L/|r_L|"),
    ("1.1.5.12", "e_2", "r*/|r*|"),
    ("1.1.5.12", "e_3", "e_1 × e_2"),
    ("1.1.5.12", "r_L", "u^i a_i"),
    ("1.1.5.12", "r*", "h_k a^k"),
    ("1.1.5.13", "T^i_k", "a_k · e_i"),
    ("1.1.5.14", "T^1_k", "(1/|r_L|) g_ki u^i"),
    ("1.1.5.14", "T^2_k", "(1/|r*|) h_k"),
    ("1.1.5.14", "T^3_k", "(V/(|r_L| |r*|)) e_kip u^i g^pl h_l"),
];

/// The direct-lattice vector along e₁ and the reciprocal-lattice vector along e₂ that give the
/// frame of the crate: `r_L` = a, r* = c*.
const U: [f64; 3] = [1.0, 0.0, 0.0];
const H: [f64; 3] = [0.0, 0.0, 1.0];

/// The basis of a cell goes through `sin` and `cos` of the platform (GUIDE.md §10): the two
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

/// `T^i_k` of Eq. (1.1.5.14) for the cell `p`: `t[k][i]`, the component along `e_i` of `a_k`, from the
/// metric of the cell.
fn printed_components(p: &CellParameters) -> [[f64; 3]; 3] {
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
    let volume = det.sqrt();
    let r_l = (0..3)
        .flat_map(|i| (0..3).map(move |j| (i, j)))
        .map(|(i, j)| U[i] * g[i][j] * U[j])
        .sum::<f64>()
        .sqrt();
    let r_star = (0..3)
        .flat_map(|i| (0..3).map(move |j| (i, j)))
        .map(|(i, j)| H[i] * g_up[i][j] * H[j])
        .sum::<f64>()
        .sqrt();
    let mut t = [[0.0; 3]; 3];
    for k in 0..3 {
        t[k][0] = (0..3).map(|i| g[k][i] * U[i]).sum::<f64>() / r_l;
        t[k][1] = H[k] / r_star;
        let mut sum = 0.0;
        for i in 0..3 {
            for p in 0..3 {
                for l in 0..3 {
                    sum += permutation(k, i, p) * U[i] * g_up[p][l] * H[l];
                }
            }
        }
        t[k][2] = volume / (r_l * r_star) * sum;
    }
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
                    if p.angles().is_cell_with_volume_ratio(0.2).unwrap() {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

#[test]
fn the_formulas_computed_are_those_transcribed() {
    let transcribed = rows();
    let computed: Vec<(String, String, String)> = COMPUTED
        .iter()
        .map(|&(e, q, x)| (e.to_string(), q.to_string(), x.to_string()))
        .collect();
    assert_eq!(transcribed, computed);
}

#[test]
fn the_vectors_of_the_frame_are_perpendicular_as_print_requires() {
    // r_L · r* = u^i h_i = 0 (p. 8).
    assert_eq!((0..3).map(|i| U[i] * H[i]).sum::<f64>(), 0.0);
}

#[test]
fn the_basis_of_a_cell_is_that_of_the_printed_construction_with_r_l_a_and_r_star_c_star() {
    let cells = cells();
    assert!(cells.len() > 500, "{} cells", cells.len());
    for p in cells {
        let t = printed_components(&p);
        let lattice = p.lattice().unwrap();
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
fn a_cell_of_the_plane_is_the_section_z_0_of_the_frame_of_a_cell() {
    for gamma in [55.0, 60.0, 90.0, 104.5, 120.0, 128.0] {
        let plane = PlaneCellParameters {
            a: 3.2,
            b: 4.7,
            gamma,
        }
        .lattice()
        .unwrap();
        let space = CellParameters {
            a: 3.2,
            b: 4.7,
            c: 1.0,
            alpha: 90.0,
            beta: 90.0,
            gamma,
        }
        .lattice()
        .unwrap();
        let (plane, space) = (plane.basis().rows(), space.basis().rows());
        for i in 0..2 {
            for j in 0..2 {
                assert!(
                    (plane[i][j] - space[i][j]).abs() <= LIBRARY_RELATIVE * 4.7,
                    "γ = {gamma}: {plane:?} against {space:?}"
                );
            }
        }
        assert_eq!([space[2][0], space[2][1]], [0.0, 0.0], "γ = {gamma}");
    }
}

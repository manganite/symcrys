//! Comparisons of computed tensor forms with printed ones, kept apart from the crate's linear
//! algebra, so that a comparison does not rest on the code under test: the rank of a set of
//! vectors, whether two sets span the same space, and whether a setting holds an operation of a
//! given diagonal Cartesian matrix (a twofold axis or a mirror along a Cartesian axis).

use symcrys::Setting;
use symcrys::crystal_classes::CrystalClass;

/// The rank of a set of vectors of `dim` entries, by Gaussian elimination with partial pivoting.
pub fn matrix_rank(vectors: &[Vec<f64>], dim: usize) -> usize {
    let mut m: Vec<Vec<f64>> = vectors.to_vec();
    let mut rank = 0;
    for c in 0..dim {
        if rank >= m.len() {
            break;
        }
        let mut p = rank;
        for r in rank + 1..m.len() {
            if m[r][c].abs() > m[p][c].abs() {
                p = r;
            }
        }
        if m[p][c].abs() < 1e-7 {
            continue;
        }
        m.swap(rank, p);
        for r in 0..m.len() {
            if r == rank {
                continue;
            }
            let f = m[r][c] / m[rank][c];
            if f != 0.0 {
                for j in 0..dim {
                    m[r][j] -= f * m[rank][j];
                }
            }
        }
        rank += 1;
    }
    rank
}

/// Whether two sets of vectors of `dim` entries span the same space.
pub fn same_space(a: &[Vec<f64>], b: &[Vec<f64>], dim: usize) -> bool {
    let both: Vec<Vec<f64>> = a.iter().chain(b).cloned().collect();
    let rank = matrix_rank(a, dim);
    rank == matrix_rank(b, dim) && matrix_rank(&both, dim) == rank
}

/// An element named by print: a rotation of order n, or with `bar` the rotoinversion n̄, the
/// reflection being 2̄.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Element {
    pub n: u32,
    pub bar: bool,
}

impl Element {
    /// The element of a printed symbol: `2`, `-4`, `m`.
    pub fn parse(symbol: &str) -> Self {
        match symbol {
            "m" => Self { n: 2, bar: true },
            s => match s.strip_prefix('-') {
                Some(n) => Self {
                    n: n.parse().unwrap(),
                    bar: true,
                },
                None => Self {
                    n: s.parse().unwrap(),
                    bar: false,
                },
            },
        }
    }
}

/// Whether a Cartesian operation is the element about the axis `axis` (for a reflection its
/// normal), or about any axis where `axis` is `None`: `det·W` a rotation of order n, fixing the
/// axis, with det = −1 exactly for an element with a bar.
fn is_element(w: &[[f64; 3]; 3], element: Element, axis: Option<[f64; 3]>) -> bool {
    const CLOSE: f64 = 1e-9;
    let det = w[0][0] * (w[1][1] * w[2][2] - w[1][2] * w[2][1])
        - w[0][1] * (w[1][0] * w[2][2] - w[1][2] * w[2][0])
        + w[0][2] * (w[1][0] * w[2][1] - w[1][1] * w[2][0]);
    if (det - if element.bar { -1.0 } else { 1.0 }).abs() > CLOSE {
        return false;
    }
    let r = w.map(|row| row.map(|x| det * x));
    let trace = r[0][0] + r[1][1] + r[2][2];
    let angle = 2.0 * std::f64::consts::PI / f64::from(element.n);
    if (trace - (1.0 + 2.0 * angle.cos())).abs() > CLOSE {
        return false;
    }
    axis.is_none_or(|d| {
        let norm = d.iter().map(|x| x * x).sum::<f64>().sqrt();
        let d = d.map(|x| x / norm);
        (0..3).all(|i| ((0..3).map(|j| r[i][j] * d[j]).sum::<f64>() - d[i]).abs() < CLOSE)
    })
}

/// Whether the setting holds the element about the Cartesian axis `axis`, or about any axis
/// where `axis` is `None`.
pub fn has_element(s: Setting<CrystalClass>, element: Element, axis: Option<[f64; 3]>) -> bool {
    s.cartesian_operations()
        .iter()
        .any(|op| is_element(op.matrix().rows(), element, axis))
}

/// Whether the setting holds the operation whose Cartesian matrix is diagonal with these entries:
/// `[1, -1, -1]` the twofold rotation about x, `[-1, 1, 1]` the reflection in the plane normal to
/// x.
pub fn has_diagonal_operation(s: Setting<CrystalClass>, diagonal: [f64; 3]) -> bool {
    s.cartesian_operations().iter().any(|op| {
        op.matrix().rows().iter().enumerate().all(|(i, row)| {
            row.iter().enumerate().all(|(j, &x)| {
                let want = if i == j { diagonal[i] } else { 0.0 };
                (x - want).abs() < 1e-12
            })
        })
    })
}

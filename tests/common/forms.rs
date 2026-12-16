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

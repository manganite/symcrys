//! Reduced row echelon form over `f64` vectors with configurable pivot threshold.

use crate::tolerances::{ELIMINATION_EPSILON, PIVOT_EPSILON};

/// Computes the reduced row echelon form of the span of `vectors` (each of length `dim`)
/// using `pivot_threshold` (default [`PIVOT_EPSILON`]).
#[must_use]
pub(crate) fn row_echelon_with_pivots(
    vectors: &[Vec<f64>],
    dim: usize,
    pivot_threshold: Option<f64>,
) -> (Vec<Vec<f64>>, Vec<usize>) {
    let thresh = pivot_threshold.unwrap_or(PIVOT_EPSILON);
    let mut m: Vec<Vec<f64>> = vectors.to_vec();
    let mut pivots = Vec::new();
    let mut row = 0_usize;

    for c in 0..dim {
        if row >= m.len() {
            break;
        }
        let mut pivot = row;
        for r in (row + 1)..m.len() {
            if m[r][c].abs() > m[pivot][c].abs() {
                pivot = r;
            }
        }
        if m[pivot][c].abs() < thresh {
            continue;
        }
        m.swap(row, pivot);
        let p = m[row][c];
        for v in &mut m[row] {
            *v /= p;
        }
        for r in 0..m.len() {
            if r == row || m[r][c].abs() < ELIMINATION_EPSILON {
                continue;
            }
            let f = m[r][c];
            #[allow(clippy::needless_range_loop)]
            for j in 0..dim {
                m[r][j] -= f * m[row][j];
            }
        }
        pivots.push(c);
        row += 1;
    }

    m.truncate(row);
    for (k, r) in m.iter_mut().enumerate() {
        for (j, v) in r.iter_mut().enumerate() {
            if j == pivots[k] {
                *v = 1.0;
            } else if pivots.contains(&j) || v.abs() < ELIMINATION_EPSILON {
                *v = 0.0;
            }
        }
    }
    (m, pivots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rref_identifies_pivots_and_cleans_zeros() {
        let vecs = vec![vec![2.0, 4.0, 0.0], vec![1.0, 2.0, 3.0]];
        let (rows, pivots) = row_echelon_with_pivots(&vecs, 3, None);
        assert_eq!(pivots, vec![0, 2]);
        assert_eq!(rows, vec![vec![1.0, 2.0, 0.0], vec![0.0, 0.0, 1.0]]);
    }
}

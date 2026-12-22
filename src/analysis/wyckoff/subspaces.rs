//! Subspaces through the origin as integer bases, for the oriented site-symmetry symbols and the
//! faces of the point groups: their canonical form, their orbits under matrices, and the rules
//! that pick an element of an orbit.

use std::convert::Infallible;

use crate::basis::Coordinates;
use crate::group::action;
use crate::math::normal_form::primitive_echelon;
use crate::math::{Matrix, Vector};
use crate::op::PointOp;

/// Integer vectors of dimension N as rows: a basis of a subspace, or a system of equations.
pub(crate) type Vectors<const N: usize> = Vec<[i64; N]>;

/// The matrix W of a point operation as its rows.
pub(crate) fn rows<const N: usize>(op: &PointOp<N>) -> [[i64; N]; N] {
    *op.linear_part().rows()
}

/// The entries of the operations and vectors of a point group are small: no product overflows.
pub(crate) const SMALL: &str = "the operations and subspaces of a point group have small entries";

/// W·v.
pub(crate) fn apply<const N: usize>(w: &[[i64; N]; N], v: [i64; N]) -> [i64; N] {
    *Matrix::new(*w)
        .checked_apply(&Vector::new(v))
        .expect(SMALL)
        .components()
}

/// h·W: a face (a row) carried by the transpose; over a group the same set as h·W⁻¹.
pub(crate) fn apply_to_face<const N: usize>(w: &[[i64; N]; N], h: [i64; N]) -> [i64; N] {
    *Matrix::new(*w)
        .transpose()
        .checked_apply(&Vector::new(h))
        .expect(SMALL)
        .components()
}

/// The rows of Wᵀ − I.
pub(crate) fn transpose_minus_identity<const N: usize>(w: &[[i64; N]; N]) -> Vectors<N> {
    Matrix::new(*w)
        .transpose()
        .checked_minus_identity()
        .expect(SMALL)
        .rows()
        .to_vec()
}

/// The canonical form of a subspace, its reduced echelon form.
pub(crate) fn key<const N: usize>(basis: &[[i64; N]]) -> Vectors<N> {
    primitive_echelon(basis).0
}

/// The orbit of a subspace, each once, in the order the operations reach them, by canonical form.
pub(crate) fn orbit<const N: usize>(
    ops: &[[[i64; N]; N]],
    basis: &[[i64; N]],
    image: fn(&[[i64; N]; N], [i64; N]) -> [i64; N],
) -> Vec<Vectors<N>> {
    let Ok(out) = action::images(ops, |w| {
        Ok::<_, Infallible>(key(&basis.iter().map(|&v| image(w, v)).collect::<Vec<_>>()))
    });
    out
}

/// Which pivots [`pivot_rank`] puts first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PivotOrder {
    /// The pivots of the first coordinates.
    Earliest,
    /// The pivots of the last coordinates.
    Latest,
}

/// The order in which the rule picks the first element of an orbit of subspaces: by the reduced
/// echelon form, the smallest greatest coefficient, then the fewest negative coefficients, then
/// the fewest non-zero ones, then the pivots in the order `pivot_order`, then the greatest
/// coefficients in reading order.
pub(crate) fn pivot_rank<const N: usize>(basis: &[[i64; N]], pivot_order: PivotOrder) -> Vec<i64> {
    let (rows, pivots) = primitive_echelon(basis);
    let flat: Vec<i64> = rows.iter().flatten().copied().collect();
    let mut rank = vec![
        flat.iter().map(|x| x.abs()).max().unwrap_or(0),
        i64::try_from(flat.iter().filter(|&&x| x < 0).count()).expect("few entries"),
        i64::try_from(flat.iter().filter(|&&x| x != 0).count()).expect("few entries"),
    ];
    let sign = match pivot_order {
        PivotOrder::Earliest => 1,
        PivotOrder::Latest => -1,
    };
    rank.extend(
        pivots
            .iter()
            .map(|&p| sign * i64::try_from(p).expect("a column")),
    );
    rank.extend(flat.iter().map(|x| -x));
    rank
}

/// The order of the rule for faces with hexagonal or rhombohedral axes: the smallest greatest
/// coefficient, then the greatest coefficients in reading order.
pub(crate) fn face_rank<const N: usize>(basis: &[[i64; N]]) -> Vec<i64> {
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
pub(crate) fn pattern_span<const N: usize>(pattern: &str) -> Vectors<N> {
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

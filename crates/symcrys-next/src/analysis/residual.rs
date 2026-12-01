//! The operations of a list that keep the metric of a cell: W with `WᵀGW = G` within a
//! tolerance, decided exactly for the numbers of the basis given.
//!
//! The deviation is measured in the Cartesian frame, the largest entry of `|RᵀR − 1|` for
//! `R = B·W·B⁻¹`, so that neither the unit of the lengths nor the basis of the cell matters
//! (symcrys `docs/conventions.md`, "Residual operations"). With `B = B̂·2^e` for an integer matrix
//! B̂ (each entry of an `f64` is an integer times a power of 2),
//! `RᵀR − 1 = adj(B̂)ᵀ·(WᵀĜW − Ĝ)·adj(B̂) / det(B̂)²`, `Ĝ = B̂ᵀB̂`: the power of 2 cancels, and the
//! comparison with the tolerance is one of integers.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::error::{Error, Result};
use crate::lattice::Lattice;
use crate::math::Matrix;
use crate::math::wide::BigInt;
use crate::op::{PointOp, TimeReversal};
use crate::tolerances::{Metric, Tolerance};

/// A finite `f64` as m·2^e, m an integer of at most 53 bits with the sign of the number.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
fn binary(x: f64) -> (i64, i32) {
    if x == 0.0 {
        return (0, 0);
    }
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = (bits & ((1 << 52) - 1)) as i64;
    let (m, e) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    (if x < 0.0 { -m } else { m }, e)
}

type Exact = [[BigInt; 3]; 3];

fn product(a: &Exact, b: &Exact) -> Exact {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            (0..3).fold(BigInt::from_i64(0), |s, k| s.add(&a[i][k].mul(&b[k][j])))
        })
    })
}

fn transpose(a: &Exact) -> Exact {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i].clone()))
}

/// The metric of a cell in integers, with what the deviation of every W needs.
struct ExactMetric {
    /// Ĝ = B̂ᵀB̂.
    g: Exact,
    /// adj(B̂).
    adjugate: Exact,
    /// det(B̂)².
    det_squared: BigInt,
}

impl ExactMetric {
    fn new(lattice: &Lattice<3>) -> Self {
        let parts = lattice.basis().rows().map(|row| row.map(binary));
        let e = parts
            .iter()
            .flatten()
            .filter(|(m, _)| *m != 0)
            .map(|&(_, e)| e)
            .min()
            .expect("a basis is not zero");
        let b: Exact = parts.map(|row| {
            row.map(|(m, ex)| {
                if m == 0 {
                    return BigInt::from_i64(0);
                }
                let shift = u32::try_from(ex - e).expect("the least exponent of a non-zero entry");
                BigInt::from_i64(m).shl(shift)
            })
        });
        let cofactor = |i: usize, j: usize| {
            let r: Vec<usize> = (0..3).filter(|&k| k != i).collect();
            let c: Vec<usize> = (0..3).filter(|&k| k != j).collect();
            let minor = b[r[0]][c[0]]
                .mul(&b[r[1]][c[1]])
                .sub(&b[r[0]][c[1]].mul(&b[r[1]][c[0]]));
            if (i + j).is_multiple_of(2) {
                minor
            } else {
                minor.neg()
            }
        };
        // adj(B)_ij is the cofactor of entry (j, i).
        let adjugate: Exact = std::array::from_fn(|i| std::array::from_fn(|j| cofactor(j, i)));
        let det = (0..3).fold(BigInt::from_i64(0), |s, k| {
            s.add(&b[0][k].mul(&adjugate[k][0]))
        });
        Self {
            g: product(&transpose(&b), &b),
            adjugate,
            det_squared: det.mul(&det),
        }
    }

    /// Whether every entry of `|RᵀR − 1|` for W is below the tolerance `m·2^e`.
    fn keeps(&self, w: &Matrix<i64, 3>, (m, e): (i64, i32)) -> bool {
        let w: Exact = w.rows().map(|row| row.map(BigInt::from_i64));
        let wgw = product(&product(&transpose(&w), &self.g), &w);
        let delta: Exact =
            std::array::from_fn(|i| std::array::from_fn(|j| wgw[i][j].sub(&self.g[i][j])));
        let deviation = product(&product(&transpose(&self.adjugate), &delta), &self.adjugate);
        // |d| / det² < m·2^e.
        let right = BigInt::from_i64(m).mul(&self.det_squared);
        let shift = e.unsigned_abs();
        deviation.iter().flatten().all(|d| {
            let ordering = if e >= 0 {
                d.cmp_magnitude(&right.shl(shift))
            } else {
                d.shl(shift).cmp_magnitude(&right)
            };
            ordering == Ordering::Less
        })
    }
}

/// The indices of the operations of a list that keep the metric of a cell within a tolerance,
/// ascending: W with `WᵀGW = G`, the largest entry of `|RᵀR − 1|` for `R = B·W·B⁻¹` below the
/// tolerance (symcrys `docs/conventions.md`, "Residual operations"). Decided exactly for the
/// numbers of the basis given, so that the answer depends neither on the unit of the lengths nor
/// on the basis in which the cell is given. The list is taken as it is, with or without time
/// reversal; equal operations are kept or dropped together.
///
/// # Errors
///
/// [`Error::NotClosed`] where the product of two kept operations stands in the list and is
/// dropped: the tolerance is not transitive, and it lies between two distortions of the cell.
pub fn residual_operations_of<T: TimeReversal>(
    operations: &[PointOp<3, T>],
    lattice: &Lattice<3>,
    tolerance: Tolerance<Metric>,
) -> Result<Vec<usize>> {
    let mut first: HashMap<&PointOp<3, T>, usize> = HashMap::new();
    let class_of: Vec<usize> = operations
        .iter()
        .enumerate()
        .map(|(i, op)| *first.entry(op).or_insert(i))
        .collect();
    let metric = ExactMetric::new(lattice);
    let tolerance = binary(tolerance.value());
    let mut kept = vec![false; operations.len()];
    let classes: Vec<usize> = first.values().copied().collect();
    for &c in &classes {
        kept[c] = metric.keeps(operations[c].linear_part(), tolerance);
    }
    let mut kept_classes: Vec<usize> = classes.into_iter().filter(|&c| kept[c]).collect();
    kept_classes.sort_unstable();
    for &a in &kept_classes {
        for &b in &kept_classes {
            // A product whose entries do not fit is no operation of the list.
            let Ok(p) = operations[a].compose(&operations[b]) else {
                continue;
            };
            if let Some(&c) = first.get(&p)
                && !kept[c]
            {
                return Err(Error::NotClosed {
                    left: a,
                    right: b,
                    product: c,
                });
            }
        }
    }
    Ok((0..operations.len())
        .filter(|&i| kept[class_of[i]])
        .collect())
}

#[cfg(test)]
mod tests;

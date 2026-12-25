//! The operations of a list in the Bravais group of a lattice, `Aut(L) = {W ∈ GL(ℤ) | WᵀGW = G}`
//! (ITA 2016 § 1.3.3.1, p. 29): W with `WᵀGW = G` within a tolerance, decided exactly for the
//! numbers of the basis given.
//!
//! The deviation is measured in the Cartesian frame, the largest entry of `|RᵀR − 1|` for
//! `R = B·W·B⁻¹`, so that neither the unit of the lengths nor the basis of the cell matters
//! (`docs/process/conventions.md`, "Metric of a cell"). With `B = B̂·2^e` for an integer matrix
//! B̂ (each entry of an `f64` is an integer times a power of 2),
//! `RᵀR − 1 = adj(B̂)ᵀ·(WᵀĜW − Ĝ)·adj(B̂) / det(B̂)²`, `Ĝ = B̂ᵀB̂`: the power of 2 cancels, and the
//! comparison with the tolerance is one of integers.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::basis::LatticeBasis;
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::math::exact::{self, BigFraction};
use crate::math::fraction::binary;
use crate::math::matrix::cofactor;
use crate::math::wide::BigInt;
use crate::op::{PointOp, TimeReversal};
use crate::tolerances::{MetricTensors, Tolerance};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "Bravais group of a lattice";

type Exact<const N: usize> = [[BigInt; N]; N];

fn transpose<const N: usize>(a: &Exact<N>) -> Exact<N> {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i].clone()))
}

/// The metric of a cell in integers, with what the deviation of every W needs.
pub(crate) struct ExactMetric<const N: usize> {
    /// Ĝ = B̂ᵀB̂.
    g: Exact<N>,
    /// adj(B̂).
    adjugate: Exact<N>,
    /// det(B̂)².
    det_squared: BigInt,
    /// The exponent 2e of G = Ĝ·2^(2e), B = B̂·2^e.
    exponent: i32,
}

impl<const N: usize> ExactMetric<N> {
    pub(crate) fn new(lattice: &LatticeBasis<N>) -> Self {
        let parts = lattice.basis().rows().map(|row| row.map(binary));
        let e = parts
            .iter()
            .flatten()
            .filter(|(m, _)| *m != 0)
            .map(|&(_, e)| e)
            .min()
            .expect("a basis is not zero");
        let b: Exact<N> = parts.map(|row| {
            row.map(|(m, ex)| {
                if m == 0 {
                    return BigInt::from_i64(0);
                }
                let shift = u32::try_from(ex - e).expect("the least exponent of a non-zero entry");
                BigInt::from_i64(m).shl(shift)
            })
        });
        // adj(B)_ij is the cofactor of entry (j, i).
        let adjugate: Exact<N> = std::array::from_fn(|i| {
            std::array::from_fn(|j| cofactor(N, j, i, |r, c| b[r][c].clone()))
        });
        let det = (0..N).fold(BigInt::from_i64(0), |s, k| {
            s.add(&b[0][k].mul(&adjugate[k][0]))
        });
        Self {
            g: exact::product(&transpose(&b), &b),
            adjugate,
            det_squared: det.mul(&det),
            exponent: 2 * e,
        }
    }

    /// The metric of the basis, exact: Ĝ = B̂ᵀB̂ and the exponent 2e of G = Ĝ·2^(2e), so that a
    /// squared length in Ĝ times 2^(2e) is that in G.
    pub(crate) fn gram(&self) -> (exact::Rows<N>, i32) {
        (
            self.g
                .each_ref()
                .map(|row| row.each_ref().map(BigFraction::integer)),
            self.exponent,
        )
    }

    /// The entries of `adj(B̂)ᵀ·(WᵀĜW − Ĝ)·adj(B̂)`, which are `(RᵀR − 1)·det(B̂)²`.
    fn deviations(&self, w: &Matrix<i64, N>) -> Exact<N> {
        let w: Exact<N> = w.rows().map(|row| row.map(BigInt::from_i64));
        let wgw = exact::product(&exact::product(&transpose(&w), &self.g), &w);
        let delta: Exact<N> =
            std::array::from_fn(|i| std::array::from_fn(|j| wgw[i][j].sub(&self.g[i][j])));
        exact::product(
            &exact::product(&transpose(&self.adjugate), &delta),
            &self.adjugate,
        )
    }

    /// Whether every entry of `|RᵀR − 1|` for W is below the tolerance `m·2^e`.
    fn keeps(&self, w: &Matrix<i64, N>, (m, e): (i64, i32)) -> bool {
        // |d| / det² < m·2^e.
        let right = BigInt::from_i64(m).mul(&self.det_squared);
        let shift = e.unsigned_abs();
        self.deviations(w).iter().flatten().all(|d| {
            let ordering = if e >= 0 {
                d.cmp_magnitude(&right.shl(shift))
            } else {
                d.shl(shift).cmp_magnitude(&right)
            };
            ordering == Ordering::Less
        })
    }

    /// The largest entry of `|RᵀR − 1|` for W, rounded to an `f64`.
    pub(crate) fn deviation(&self, w: &Matrix<i64, N>) -> f64 {
        let denominator = BigFraction::integer(&self.det_squared);
        self.deviations(w)
            .iter()
            .flatten()
            .map(|d| {
                BigFraction::integer(&d.abs())
                    .div(&denominator)
                    .expect("a basis is not singular")
                    .to_f64()
            })
            .fold(0.0, f64::max)
    }

    /// Whether W keeps the metric within the tolerance, decided exactly.
    pub(crate) fn keeps_within(
        &self,
        w: &Matrix<i64, N>,
        tolerance: Tolerance<MetricTensors>,
    ) -> bool {
        self.keeps(w, binary(tolerance.value()))
    }
}

impl<const N: usize> LatticeBasis<N> {
    /// Which operations of a list are symmetries of the lattice, within the tolerance
    /// [`EPSILON`](crate::EPSILON), 10⁻⁵: their indices in the list, ascending.
    ///
    /// A measured cell may need a larger tolerance, which
    /// [`operations_in_bravais_group_with`](Self::operations_in_bravais_group_with) takes; what it
    /// means is stated there.
    ///
    /// # Errors
    ///
    /// As [`operations_in_bravais_group_with`](Self::operations_in_bravais_group_with).
    pub fn operations_in_bravais_group<T: TimeReversal>(
        &self,
        operations: &[PointOp<N, T>],
    ) -> Result<Vec<usize>> {
        crate::error::named("LatticeBasis::operations_in_bravais_group", || {
            self.operations_in_bravais_group_with(operations, Tolerance::default())
        })
    }

    /// Which operations of a list are symmetries of the lattice, within a tolerance: their indices
    /// in the list, ascending.
    ///
    /// An operation is a symmetry where it keeps the lengths and angles of the cell, `WᵀGW = G` for
    /// its matrix W and the metric tensor G. The tolerance bounds the magnitude of the entries of
    /// `RᵀR − 1`, with R the operation in Cartesian coordinates (`docs/process/conventions.md`,
    /// "Metric of a cell"). Time reversal plays no role; an operation with a translation is passed
    /// by its linear part.
    ///
    /// A measured cell may need a larger tolerance than 10⁻⁵: at 0.001, two edges at 90° or 120°
    /// that an operation exchanges may differ by 0.04 %, or an angle that it fixes at 90° by
    /// 0.02°, where nothing else deviates. Otherwise a tolerance of six times the largest
    /// deviation, that of an angle in radians, takes the conventional cell, on hexagonal axes for a
    /// rhombohedral lattice and with a monoclinic angle of at most 135°; in the plane four times
    /// are enough.
    ///
    /// The lattice is the one the basis spans: for the basis of a centred cell, whether an
    /// operation also maps the centring onto itself is not asked.
    ///
    /// # Errors
    ///
    /// [`Error::NotClosed`] where two operations of the list are symmetries within the tolerance,
    /// but their product, also in the list, is not: with this tolerance the answer is no group. The
    /// error says how much the product distorts the cell; a tolerance above that, where it is below
    /// 1, keeps it.
    // The Bravais group is Aut(L) = {W ∈ GL(ℤ) | WᵀGW = G} (ITA 2016 § 1.3.3.1, p. 29), decided
    // exactly for the numbers of the basis given. The Bravais group of the edges of a centred cell
    // may be larger than that of the centred lattice; a primitive and a body-centred cubic lattice
    // have the same automorphisms in the conventional basis (ITA 2016 § 1.3.4.3, p. 35).
    pub fn operations_in_bravais_group_with<T: TimeReversal>(
        &self,
        operations: &[PointOp<N, T>],
        tolerance: Tolerance<MetricTensors>,
    ) -> Result<Vec<usize>> {
        crate::error::named("LatticeBasis::operations_in_bravais_group_with", || {
            // The classes of equal linear parts: the answer depends on W alone.
            let mut first: HashMap<&Matrix<i64, N>, usize> = HashMap::new();
            let class_of: Vec<usize> = operations
                .iter()
                .enumerate()
                .map(|(i, op)| *first.entry(op.linear_part()).or_insert(i))
                .collect();
            let metric = ExactMetric::new(self);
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
                    let Ok(p) = operations[a]
                        .linear_part()
                        .checked_mul(operations[b].linear_part())
                    else {
                        continue;
                    };
                    if let Some(&c) = first.get(&p)
                        && !kept[c]
                    {
                        return Err(Error::NotClosed {
                            operation: OPERATION,
                            left: a,
                            right: b,
                            product: c,
                            deviation: metric.deviation(operations[c].linear_part()),
                        });
                    }
                }
            }
            Ok((0..operations.len())
                .filter(|&i| kept[class_of[i]])
                .collect())
        })
    }
}

#[cfg(test)]
mod tests;

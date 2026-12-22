//! The exact metric of a lattice basis, where it is known: of the bases of the settings of the
//! catalogue, which are exact in ℚ(√3) (`docs/conventions.md`, "Cartesian frame") and whose metric
//! `G = BᵀB` and reciprocal metric G⁻¹ are rational. With it, an angle between two vectors of exact
//! coefficients is decided exactly where it is a multiple of 30° or 45°.

use crate::math::Matrix;
use crate::math::exact::BigFraction;
use crate::math::matrix::Ring as _;
use crate::math::trig::angle_of_squared_cosine;
use std::cmp::Ordering;

/// A basis of the catalogue with its metric and its reciprocal metric, exact.
#[derive(Debug)]
pub(crate) struct ExactMetric {
    /// The basis in floating point, each entry correctly rounded, row by row.
    basis: Box<[f64]>,
    /// The metric `G = BᵀB`, row by row.
    direct: Box<[BigFraction]>,
    /// The reciprocal metric G⁻¹, row by row.
    reciprocal: Box<[BigFraction]>,
}

impl ExactMetric {
    /// The basis `basis`, in floating point, with its exact metric and reciprocal metric.
    pub(crate) fn new<const N: usize>(
        basis: &Matrix<f64, N>,
        direct: [[BigFraction; N]; N],
        reciprocal: [[BigFraction; N]; N],
    ) -> Self {
        Self {
            basis: basis.rows().iter().flatten().copied().collect(),
            direct: direct.into_iter().flatten().collect(),
            reciprocal: reciprocal.into_iter().flatten().collect(),
        }
    }

    /// Whether the basis in floating point is `basis`, entry by entry.
    pub(crate) fn is_of<const N: usize>(&self, basis: &Matrix<f64, N>) -> bool {
        #[allow(clippy::float_cmp)] // the same numbers, not numbers within a tolerance
        let same = self.basis.len() == N * N
            && self
                .basis
                .iter()
                .zip(basis.rows().iter().flatten())
                .all(|(x, y)| x == y);
        same
    }

    /// The metric `G = BᵀB`, row by row: of vectors of direct space by their coefficients in the
    /// basis.
    pub(crate) fn direct(&self) -> &[BigFraction] {
        &self.direct
    }

    /// The reciprocal metric G⁻¹, row by row: of vectors of reciprocal space by their
    /// coefficients in the reciprocal basis.
    pub(crate) fn reciprocal(&self) -> &[BigFraction] {
        &self.reciprocal
    }
}

/// The exact metric of `basis`, where it is one of the bases of the settings of the catalogue in
/// the Cartesian frame, entry by entry: a lookup that answers from the catalogue what the metric of
/// the basis in floating point does not hold exactly, used only where the basis is itself of the
/// catalogue (`GUIDE.md` §4, "No duplicates").
pub(crate) fn exact_metric_of<const N: usize>(
    basis: &Matrix<f64, N>,
) -> Option<&'static ExactMetric> {
    crate::catalogue::exact_metrics()
        .iter()
        .find(|metric| metric.is_of(basis))
}

/// The angle in degrees between `u` and `v` in the exact metric `g` (row by row), where it is a
/// multiple of 30° or 45°: cos²θ = (u·Gv)² / ((u·Gu)(v·Gv)), computed exactly, is then k/4 with k
/// from 0 to 4, and θ the angle of [`angle_of_squared_cosine`] on the side of the sign of u·Gv.
/// None where it is no such angle, or where `u` or `v` is zero.
pub(crate) fn special_angle<const N: usize>(
    g: &[BigFraction],
    u: &[BigFraction; N],
    v: &[BigFraction; N],
) -> Option<f64> {
    let form = |x: &[BigFraction; N], y: &[BigFraction; N]| {
        let mut sum = BigFraction::zero();
        for (i, xi) in x.iter().enumerate() {
            if xi.is_zero() {
                continue;
            }
            for (j, yj) in y.iter().enumerate() {
                let gij = &g[i * N + j];
                if !yj.is_zero() && !gij.is_zero() {
                    sum = sum.add(&xi.mul(gij).mul(yj));
                }
            }
        }
        sum
    };
    let (uu, vv) = (form(u, u), form(v, v));
    if uu.is_zero() || vv.is_zero() {
        return None;
    }
    let uv = form(u, v);
    // 4 cos²θ, an integer from 0 to 4 at the multiples of 30° and 45°.
    let four = BigFraction::integer(&crate::math::wide::BigInt::from_i64(4));
    let quarters = four.mul(&uv).mul(&uv).div(&uu.mul(&vv))?.to_i64()?;
    let obtuse = uv.cmp_value(&BigFraction::zero()) == Ordering::Less;
    angle_of_squared_cosine(u8::try_from(quarters).ok()?, obtuse)
}

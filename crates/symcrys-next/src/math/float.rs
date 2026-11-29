//! Floating-point matrices and vectors.
//!
//! Every result is finite or refused, and the same bits on every platform: the computations use
//! only IEEE additions, subtractions, multiplications, divisions and square roots, in a fixed
//! order, and scale by exact powers of two read from the bits of the numbers (no `hypot`, `log2`
//! or other function of a platform's library). Scaling the rows of a matrix or the components of
//! a vector so that the largest is in `[1, 2)` before the arithmetic keeps the digits of the
//! unscaled computation for entries near either end of the range.

use super::matrix::{Matrix, Vector, assert_small, permutations};
use crate::error::{Error, Result};
use crate::tolerances::{Operations, Tolerance};

/// The binary exponent `e` of a finite non-zero `x`: `2^e <= |x| < 2^(e + 1)`.
#[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
fn exponent(x: f64) -> i32 {
    let bits = x.abs().to_bits();
    let biased = (bits >> 52) as i32;
    if biased == 0 {
        // Subnormal: 2⁻¹⁰⁷⁴ times the fraction.
        -1074 + 63 - bits.leading_zeros() as i32
    } else {
        biased - 1023
    }
}

/// `2^k` for `k` from -1022 to 1023, exactly.
fn pow2(k: i32) -> f64 {
    debug_assert!((-1022..=1023).contains(&k));
    f64::from_bits(u64::try_from(k + 1023).expect("biased exponent") << 52)
}

/// The `m` in `[1, 2)` (with the sign of `x`) of a finite non-zero `x = m · 2^e`, exactly.
fn mantissa(x: f64) -> f64 {
    const EXPONENT: u64 = 0x7ff << 52;
    // A subnormal number becomes normal, exactly, when multiplied by 2⁶⁴.
    let x = if x.abs() < f64::MIN_POSITIVE {
        x * pow2(64)
    } else {
        x
    };
    f64::from_bits((x.to_bits() & !EXPONENT) | (1023 << 52))
}

/// `x · 2^k` for a finite `x`, correctly rounded: exact while the result is a normal number,
/// rounded once where it is subnormal, infinite beyond `f64::MAX`.
fn scale2(x: f64, k: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let e = exponent(x);
    let m = mantissa(x);
    let t = e + k;
    if t > 1023 {
        return m * f64::INFINITY;
    }
    if t >= -1022 {
        return m * pow2(t);
    }
    if t < -1022 - 54 {
        // Below half the smallest subnormal number.
        return m * 0.0;
    }
    // m · 2⁻¹⁰²² is normal and exact; the one rounding is the last multiplication.
    m * pow2(-1022) * pow2(t + 1022)
}

/// The exponent of the largest magnitude among `values`, or `None` if all are zero; an error if
/// one is not finite.
fn largest_exponent(
    values: impl IntoIterator<Item = f64>,
    operation: &'static str,
) -> Result<Option<i32>> {
    let mut largest = 0.0_f64;
    for x in values {
        if !x.is_finite() {
            return Err(Error::NotFinite { operation });
        }
        largest = largest.max(x.abs());
    }
    Ok((largest != 0.0).then(|| exponent(largest)))
}

/// `x · 2^k` refused when it leaves the range of `f64`: beyond `f64::MAX`, or a non-zero value
/// that underflows to zero.
fn rescale(x: f64, k: i32, operation: &'static str) -> Result<f64> {
    let y = scale2(x, k);
    if y.is_finite() && (y != 0.0 || x == 0.0) {
        Ok(y + 0.0) // -0.0 becomes 0.0
    } else {
        Err(Error::OutOfRange { operation })
    }
}

impl<const N: usize> Vector<f64, N> {
    /// Whether every component is finite.
    #[must_use]
    pub fn is_finite(&self) -> bool {
        self.components().iter().all(|x| x.is_finite())
    }

    /// The Euclidean norm.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when the
    /// norm exceeds `f64::MAX`.
    pub fn norm(&self) -> Result<f64> {
        let operation = "vector norm";
        let Some(e) = largest_exponent(self.components().iter().copied(), operation)? else {
            return Ok(0.0);
        };
        let sum: f64 = self
            .components()
            .iter()
            .map(|&x| {
                let w = scale2(x, -e);
                w * w
            })
            .sum();
        rescale(sum.sqrt(), e, operation)
    }

    /// The unit vector in the direction of `self`.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for the zero vector; [`Error::NotFinite`] for a component that is not
    /// finite.
    pub fn normalize(&self) -> Result<Self> {
        let operation = "vector normalisation";
        let Some(e) = largest_exponent(self.components().iter().copied(), operation)? else {
            return Err(Error::ZeroVector { operation });
        };
        let w = self.map(|x| scale2(x, -e));
        let n = w.components().iter().map(|&x| x * x).sum::<f64>().sqrt();
        Ok(w.map(|x| x / n + 0.0))
    }

    /// The dot product.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when the
    /// product exceeds `f64::MAX` or a non-zero product underflows to zero.
    pub fn dot(&self, other: &Self) -> Result<f64> {
        let operation = "dot product";
        let (Some(ea), Some(eb)) = (
            largest_exponent(self.components().iter().copied(), operation)?,
            largest_exponent(other.components().iter().copied(), operation)?,
        ) else {
            return Ok(0.0);
        };
        let sum: f64 = self
            .components()
            .iter()
            .zip(other.components())
            .map(|(&x, &y)| scale2(x, -ea) * scale2(y, -eb))
            .sum();
        rescale(sum, ea + eb, operation)
    }

    /// The sum.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX`.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        finite_pair(self, other, "vector addition")?;
        finite_result(self.zip_map(other, |a, b| a + b), "vector addition")
    }

    /// The difference.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX`.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        finite_pair(self, other, "vector subtraction")?;
        finite_result(self.zip_map(other, |a, b| a - b), "vector subtraction")
    }

    /// The largest difference of a component, `NaN` if a component is not finite.
    #[must_use]
    pub fn max_deviation(&self, other: &Self) -> f64 {
        deviation(self.components().iter().zip(other.components()))
    }

    fn zip_map(&self, other: &Self, f: impl Fn(f64, f64) -> f64) -> Self {
        Self::new(std::array::from_fn(|i| f(self[i], other[i])))
    }
}

impl Vector<f64, 3> {
    /// The cross product.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX` or a non-zero component underflows to zero.
    pub fn cross(&self, other: &Self) -> Result<Self> {
        let operation = "cross product";
        let (Some(ea), Some(eb)) = (
            largest_exponent(self.components().iter().copied(), operation)?,
            largest_exponent(other.components().iter().copied(), operation)?,
        ) else {
            return Ok(Self::new([0.0; 3]));
        };
        let a = self.map(|x| scale2(x, -ea));
        let b = other.map(|x| scale2(x, -eb));
        let c = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        let mut out = [0.0; 3];
        for (o, x) in out.iter_mut().zip(c) {
            *o = rescale(x, ea + eb, operation)?;
        }
        Ok(Self::new(out))
    }
}

fn finite_pair<const N: usize>(
    a: &Vector<f64, N>,
    b: &Vector<f64, N>,
    operation: &'static str,
) -> Result<()> {
    if a.is_finite() && b.is_finite() {
        Ok(())
    } else {
        Err(Error::NotFinite { operation })
    }
}

fn finite_result<const N: usize>(
    v: Vector<f64, N>,
    operation: &'static str,
) -> Result<Vector<f64, N>> {
    if v.is_finite() {
        Ok(v.map(|x| x + 0.0))
    } else {
        Err(Error::OutOfRange { operation })
    }
}

fn deviation<'a>(pairs: impl Iterator<Item = (&'a f64, &'a f64)>) -> f64 {
    let mut d = 0.0_f64;
    for (a, b) in pairs {
        let x = (a - b).abs();
        if x.is_nan() || !a.is_finite() || !b.is_finite() {
            return f64::NAN;
        }
        d = d.max(x);
    }
    d
}

/// Rows scaled to a largest magnitude in `[1, 2)`, with the exponents they were scaled by
/// (`None` for a zero row).
type ScaledRows<const N: usize> = ([[f64; N]; N], [Option<i32>; N]);

impl<const N: usize> Matrix<f64, N> {
    /// Whether every entry is finite.
    #[must_use]
    pub fn is_finite(&self) -> bool {
        self.rows().iter().flatten().all(|x| x.is_finite())
    }

    fn check_finite(&self, operation: &'static str) -> Result<()> {
        if self.is_finite() {
            Ok(())
        } else {
            Err(Error::NotFinite { operation })
        }
    }

    /// The rows scaled so that the largest magnitude of each is in `[1, 2)`, with the exponents
    /// they were scaled by (`None` for a zero row).
    fn scaled_rows(&self, operation: &'static str) -> Result<ScaledRows<N>> {
        self.check_finite(operation)?;
        let mut rows = [[0.0; N]; N];
        let mut exponents = [None; N];
        for ((row, out), e) in self.rows().iter().zip(&mut rows).zip(&mut exponents) {
            *e = largest_exponent(row.iter().copied(), operation)?;
            if let Some(k) = *e {
                *out = row.map(|x| scale2(x, -k));
            }
        }
        Ok((rows, exponents))
    }

    /// The product `self · other`, each entry a dot product of a row and a column.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when an entry
    /// exceeds `f64::MAX` or a non-zero entry underflows to zero.
    pub fn checked_mul(&self, other: &Self) -> Result<Self> {
        let mut out = [[0.0; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                *entry = self
                    .row(i)
                    .dot(&other.column(j))
                    .map_err(|e| rename(e, "matrix product"))?;
            }
        }
        Ok(Self::new(out))
    }

    /// The image `self · v`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when a
    /// component exceeds `f64::MAX` or a non-zero component underflows to zero.
    pub fn checked_apply(&self, v: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        let mut out = [0.0; N];
        for (i, component) in out.iter_mut().enumerate() {
            *component = self
                .row(i)
                .dot(v)
                .map_err(|e| rename(e, "matrix application"))?;
        }
        Ok(Vector::new(out))
    }

    /// The determinant, with the rows scaled by exact powers of two.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when the
    /// determinant exceeds `f64::MAX` or a non-zero determinant underflows to zero.
    pub fn det(&self) -> Result<f64> {
        assert_small::<N>();
        let operation = "determinant";
        let (rows, exponents) = self.scaled_rows(operation)?;
        if exponents.iter().any(Option::is_none) {
            return Ok(0.0);
        }
        let d = leibniz_f64(N, |r, c| rows[r][c]);
        rescale(d, exponents.iter().flatten().sum(), operation)
    }

    /// The inverse, by the adjugate of the matrix with its rows scaled by exact powers of two.
    /// Whether the matrix is well enough conditioned for its purpose is for the caller to judge.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::Singular`] for a zero
    /// determinant; [`Error::OutOfRange`] when an entry exceeds `f64::MAX`.
    pub fn inverse(&self) -> Result<Self> {
        assert_small::<N>();
        let operation = "matrix inverse";
        let (rows, exponents) = self.scaled_rows(operation)?;
        if exponents.iter().any(Option::is_none) {
            return Err(Error::Singular { operation });
        }
        let exponents = exponents.map(|e| e.unwrap_or(0));
        let d = leibniz_f64(N, |r, c| rows[r][c]);
        if d == 0.0 {
            return Err(Error::Singular { operation });
        }
        // self = D · S for D = diag(2^e) and the scaled rows S, so self⁻¹ = S⁻¹ · D⁻¹: column j of
        // S⁻¹ = adj(S) / det S scaled by 2^-e_j.
        let skip = |k: usize, removed: usize| if k < removed { k } else { k + 1 };
        let mut out = [[0.0; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                let minor = leibniz_f64(N - 1, |r, c| rows[skip(r, j)][skip(c, i)]);
                let cofactor = if (i + j).is_multiple_of(2) {
                    minor
                } else {
                    -minor
                };
                *entry = if cofactor == 0.0 {
                    0.0
                } else {
                    rescale(cofactor / d, -exponents[j], operation)?
                };
            }
        }
        Ok(Self::new(out))
    }

    /// The trace.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] when the trace
    /// exceeds `f64::MAX`.
    pub fn trace(&self) -> Result<f64> {
        self.check_finite("trace")?;
        let t: f64 = (0..N).map(|i| self[(i, i)]).sum();
        if t.is_finite() {
            Ok(t + 0.0)
        } else {
            Err(Error::OutOfRange { operation: "trace" })
        }
    }

    /// The largest difference of an entry, `NaN` if an entry is not finite.
    #[must_use]
    pub fn max_deviation(&self, other: &Self) -> f64 {
        deviation(
            self.rows()
                .iter()
                .flatten()
                .zip(other.rows().iter().flatten()),
        )
    }

    /// Whether every entry differs from that of `other` by less than the tolerance; false if an
    /// entry is not finite.
    #[must_use]
    pub fn approx_eq(&self, other: &Self, tolerance: Tolerance<Operations>) -> bool {
        self.max_deviation(other) < tolerance.value()
    }

    /// The largest entry of `|MᵀM − 1|`, the deviation of the matrix from an orthogonal one;
    /// `NaN` if an entry is not finite.
    #[must_use]
    pub fn orthogonality_defect(&self) -> f64 {
        if !self.is_finite() {
            return f64::NAN;
        }
        let mut d = 0.0_f64;
        for i in 0..N {
            for j in 0..N {
                let dot: f64 = (0..N).map(|k| self[(k, i)] * self[(k, j)]).sum();
                d = d.max((dot - if i == j { 1.0 } else { 0.0 }).abs());
            }
        }
        if d.is_finite() { d } else { f64::NAN }
    }
}

/// An error with its operation renamed to the calling one.
fn rename(error: Error, operation: &'static str) -> Error {
    match error {
        Error::NotFinite { .. } => Error::NotFinite { operation },
        Error::OutOfRange { .. } => Error::OutOfRange { operation },
        other => other,
    }
}

/// The determinant of the `k × k` matrix `entry(r, c)` (`k <= 3`) by the Leibniz formula, in a
/// fixed order.
fn leibniz_f64(k: usize, entry: impl Fn(usize, usize) -> f64) -> f64 {
    permutations(k).iter().fold(0.0, |sum, &(sigma, odd)| {
        let term = (0..k).fold(1.0, |p, r| p * entry(r, sigma[r]));
        if odd { sum - term } else { sum + term }
    })
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the results are exact
mod tests {
    use super::*;

    #[test]
    fn exponents_and_powers_of_two_are_exact() {
        for (x, e) in [
            (1.0, 0),
            (1.5, 0),
            (2.0, 1),
            (0.75, -1),
            (f64::MAX, 1023),
            (f64::MIN_POSITIVE, -1022),
            (f64::from_bits(1), -1074),
            (f64::from_bits(3), -1073),
        ] {
            assert_eq!(exponent(x), e, "{x:e}");
            assert_eq!(exponent(-x), e);
        }
        assert_eq!(scale2(3.0, -1074), f64::from_bits(3));
        assert_eq!(mantissa(f64::MAX), 2.0 - f64::EPSILON);
        assert_eq!(mantissa(-f64::from_bits(3)), -1.5);
        assert_eq!(scale2(f64::MAX, -1023), 2.0 - f64::EPSILON);
        // One rounding into the subnormal range: 1.5 · 2⁻¹⁰⁷⁴ rounds to even, 2⁻¹⁰⁷³.
        assert_eq!(scale2(1.5, -1074), f64::from_bits(2));
        assert_eq!(scale2(1.25, -1074), f64::from_bits(1));
        assert_eq!(scale2(1.0, -1076), 0.0);
        assert_eq!(scale2(1.0, 1024), f64::INFINITY);
        assert_eq!(scale2(-f64::from_bits(1), 1074), -1.0);
        assert_eq!(scale2(f64::from_bits(1), 2097), pow2(1023));
        assert_eq!(scale2(1.5, 1023), 1.5 * pow2(1023));
    }

    #[test]
    fn norms_and_unit_vectors_are_exact_where_the_values_are() {
        assert_eq!(Vector::new([3.0, 4.0, 0.0]).norm(), Ok(5.0));
        assert_eq!(Vector::new([2.0, 3.0, 6.0]).norm(), Ok(7.0));
        let big = scale2(3.0, 1000);
        assert_eq!(
            Vector::new([big, scale2(4.0, 1000)]).norm(),
            Ok(scale2(5.0, 1000))
        );
        assert_eq!(
            Vector::new([f64::from_bits(3), f64::from_bits(4)]).norm(),
            Ok(f64::from_bits(5))
        );
        assert!(matches!(
            Vector::new([f64::MAX, f64::MAX]).norm(),
            Err(Error::OutOfRange { .. })
        ));
        assert_eq!(
            Vector::new([0.0, -3.0, 4.0]).normalize(),
            Ok(Vector::new([0.0, -0.6, 0.8]))
        );
        assert!(matches!(
            Vector::new([0.0, -0.0]).normalize(),
            Err(Error::ZeroVector { .. })
        ));
        assert!(matches!(
            Vector::new([f64::NAN, 1.0]).normalize(),
            Err(Error::NotFinite { .. })
        ));
        let n = Vector::new([-0.0, 1e-300]).normalize().unwrap();
        assert_eq!(n[0].to_bits(), 0.0_f64.to_bits(), "no negative zero");
    }

    #[test]
    fn determinants_and_inverses_scale_by_powers_of_two() {
        let m = Matrix::new([[2.0, -1.0, 3.0], [1.0, 4.0, 0.0], [5.0, 0.0, 1.0]]);
        assert_eq!(m.det(), Ok(-51.0));
        let big = m.map(|x| scale2(x, 1000));
        assert!(matches!(big.det(), Err(Error::OutOfRange { .. })));
        let tiny = m.map(|x| scale2(x, -340));
        assert_eq!(tiny.det(), Ok(scale2(-51.0, -1020)));
        let inv = m.inverse().unwrap();
        assert!(
            m.checked_mul(&inv)
                .unwrap()
                .approx_eq(&Matrix::identity(), Tolerance::default())
        );
        let inv_big = m.map(|x| scale2(x, 1000)).inverse().unwrap();
        assert_eq!(inv_big, inv.map(|x| scale2(x, -1000)));
        assert!(matches!(
            Matrix::new([[1.0, 2.0], [2.0, 4.0]]).inverse(),
            Err(Error::Singular { .. })
        ));
        assert!(matches!(
            Matrix::new([[1.0, f64::INFINITY], [0.0, 1.0]]).det(),
            Err(Error::NotFinite { .. })
        ));
        let rotation = Matrix::new([[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(rotation.orthogonality_defect(), 0.0);
        assert_eq!(rotation.inverse(), Ok(rotation.transpose()));
    }
}

//! The classification of point operations, in every dimension N = 1, 2, 3: what an integer matrix
//! W of finite order is (ITA 2016 Table 2.1.2.1, p. 145, and § 1.4.2.1, p. 50): its kind, the n
//! of n or n̄, the axis of a rotation or rotoinversion or the normal of a reflection, and the
//! sense of a rotation of order 3 or more. Every decision is exact, for every 64-bit input.
//!
//! A rotation W (det W = 1) of order n turns by θ = 360°/n about its fixed space, of dimension
//! N − 2 unless W = I, so that tr W = (N − 2) + 2 cos θ: the order follows from τ = 2 cos θ
//! ([`order_of_angle`]), and W has it exactly where Wⁿ = I. An operation with det W = −1 is a
//! reflection where W² = I and its fixed space is a hyperplane (tr W = N − 2), and otherwise, in
//! odd dimension, the inversion after the rotation −W: the inversion where −W = I, a rotoinversion
//! n̄ for the order n of −W.

use super::descriptions::{OperationKind, Sense};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::math::exact;
use crate::math::integer::gcd_i64;
use crate::math::matrix::{Ring, leibniz};
use crate::math::wide::BigInt;

const OPERATION: &str = "point operation";

/// The error for a matrix that is no operation of a crystallographic point group.
pub(crate) fn not_crystallographic() -> Error {
    Error::InvalidInput {
        operation: OPERATION,
        reason: "the matrix is no operation of a crystallographic point group, which is a \
                 rotation of order 1, 2, 3, 4 or 6 or the product of one with a reflection: pass \
                 such a matrix",
    }
}

/// The order n of a rotation by the angle θ with 2 cos θ = `tau`: the least n ≥ 1 with
/// 2 cos(nθ) = 2, from the recurrence 2 cos((k + 1)θ) = τ·2 cos(kθ) − 2 cos((k − 1)θ); `None`
/// where τ is not one of −2, −1, 0, 1, 2, the values of the crystallographic rotations (n = 2, 3,
/// 4, 6, 1).
pub(crate) fn order_of_angle(tau: i128) -> Option<u8> {
    if !(-2..=2).contains(&tau) {
        return None;
    }
    let (mut previous, mut current) = (2, tau);
    for n in 1..=6 {
        if current == 2 {
            return Some(n);
        }
        (previous, current) = (current, tau * current - previous);
    }
    None
}

/// The order of a rotation `r` of floating point (det r = 1) whose trace lies within `bound` of an
/// integer: the order of [`order_of_angle`] for the rounded trace, tr r = (N − 2) + 2 cos θ. `Err`
/// holds the distance of the trace from the nearest integer, where it exceeds the bound or the
/// rounded trace belongs to no crystallographic rotation.
pub(crate) fn rotation_order_of_trace<const N: usize>(
    r: &Matrix<f64, N>,
    bound: f64,
) -> std::result::Result<u8, f64> {
    let trace: f64 = (0..N).map(|i| r.rows()[i][i]).sum();
    let rounded = trace.round();
    let off = (trace - rounded).abs();
    // A trace that is not a number, or beyond ±N, is that of no rotation.
    #[allow(clippy::cast_precision_loss)]
    let dimension = N as f64;
    if off.is_nan() || off > bound || rounded.abs() > dimension {
        return Err(off);
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    let tau = rounded as i128 - (N as i128 - 2);
    order_of_angle(tau).ok_or(off)
}

/// What a point operation is (ITA 2016 Table 2.1.2.1, p. 145).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PointClass<const N: usize> {
    /// The kind.
    pub(crate) kind: OperationKind,
    /// The n of n or n̄: the order of the rotation part, 2 for a reflection, 1 for the identity and
    /// the inversion.
    pub(crate) n: u8,
    /// The axis of a rotation or rotoinversion of three dimensions, the normal of a reflection: the
    /// shortest lattice vector along it, its first non-zero component positive; none for the
    /// identity, the inversion and a rotation of the plane, whose axis is normal to it. The normal
    /// of a reflection is the vector W reverses, along the image of W − I: without a metric it is
    /// not the perpendicular of the mirror.
    pub(crate) axis: Option<[i64; N]>,
    /// The matrix.
    w: Matrix<i64, N>,
}

impl<const N: usize> PointClass<N> {
    /// Whether the operation is a rotation (det W = 1).
    pub(crate) fn is_proper(&self) -> bool {
        matches!(self.kind, OperationKind::Identity | OperationKind::Rotation)
    }

    /// The rotation part, W for a rotation and −W after the inversion: the rotation of n and n̄;
    /// none for a reflection of even dimension, which is the product of no rotation with −I.
    pub(crate) fn rotation_part(&self) -> Option<[[BigInt; N]; N]> {
        let w = big(&self.w);
        if self.is_proper() {
            Some(w)
        } else if self.has_rotation_part() {
            Some(w.map(|row| row.map(|x| x.negated())))
        } else {
            None
        }
    }

    /// Whether the operation has a [rotation part](Self::rotation_part): every operation but a
    /// reflection of even dimension.
    pub(crate) fn has_rotation_part(&self) -> bool {
        self.is_proper() || N % 2 == 1
    }

    /// Whether the rotation part reverses `c`: a twofold rotation, or a reflection of odd
    /// dimension, whose axis is normal to `c` in the sense of the lattice.
    pub(crate) fn reverses(&self, c: &[i64; N]) -> bool {
        self.rotation_part().is_some_and(|r| {
            let image = exact::image(&r, &c.map(BigInt::from_i64));
            image
                .iter()
                .zip(c)
                .all(|(x, &y)| *x == BigInt::from_i64(y).negated())
        })
    }

    /// The sense of a rotation or rotoinversion of order 3 or more about `axis`, which is
    /// [`axis`](Self::axis) or its negation (ITA 2016 § 1.4.2.1, p. 50): `+` for a turn
    /// counter-clockwise seen from the tip of the axis, that is where det(a, v, Rv) > 0 for the
    /// rotation part R and the first basis vector v off the axis, in a right-handed basis; in the
    /// plane, whose rotations have no axis, det(v, Rv) for v = a, the sense that turns a towards
    /// b. None for n < 3.
    pub(crate) fn sense(&self, axis: Option<&[i64; N]>) -> Option<Sense> {
        if self.n < 3 {
            return None;
        }
        let r = self.rotation_part()?;
        let fixed: Vec<[BigInt; N]> = axis.map(|a| a.map(BigInt::from_i64)).into_iter().collect();
        (0..N).find_map(|j| {
            let v: [BigInt; N] = std::array::from_fn(|i| BigInt::from_i64(i64::from(i == j)));
            let rv = exact::image(&r, &v);
            let columns: Vec<&[BigInt; N]> = fixed.iter().chain([&v, &rv]).collect();
            if columns.len() != N {
                return None;
            }
            let det = leibniz(N, |row, column| columns[column][row].clone());
            (!det.is_zero()).then(|| {
                if det.is_negative() {
                    Sense::Minus
                } else {
                    Sense::Plus
                }
            })
        })
    }
}

/// The classification of the point operation W, computed in `i64` and, where a value on the way
/// does not fit, again in integers of any length.
///
/// # Errors
///
/// [`Error::InvalidInput`] where W is no operation of a crystallographic point group;
/// [`Error::Overflow`] only where a component of the axis or normal does not fit in an `i64`.
pub(crate) fn classify<const N: usize>(w: &Matrix<i64, N>) -> Result<PointClass<N>> {
    match classify_in::<Matrix<i64, N>, N>(w) {
        Ok(class) => class,
        Err(DoesNotFit) => classify_in::<[[BigInt; N]; N], N>(w)
            .unwrap_or_else(|_| unreachable!("integers of any length always fit")),
    }
}

/// [`classify`] with the matrices of the integers `M`.
fn classify_in<M: Integers<N>, const N: usize>(w: &Matrix<i64, N>) -> Fits<Result<PointClass<N>>> {
    // A determinant that does not fit is not ±1.
    let proper = match w.det() {
        Ok(1) => true,
        Ok(-1) => false,
        _ => return Ok(Err(not_crystallographic())),
    };
    let trace: i128 = (0..N).map(|i| i128::from(w.rows()[i][i])).sum();
    let hyperplane = i128::try_from(N).expect("a small dimension") - 2;
    let class = |kind, n, axis| PointClass {
        kind,
        n,
        axis,
        w: *w,
    };
    let m = M::of(w);
    if proper {
        let Some(n) = order_of_angle(trace - hyperplane) else {
            return Ok(Err(not_crystallographic()));
        };
        if n == 1 {
            return Ok(if m == M::identity() {
                Ok(class(OperationKind::Identity, 1, None))
            } else {
                Err(not_crystallographic())
            });
        }
        return Ok(fixed_axis(&m, n)?.map(|axis| class(OperationKind::Rotation, n, axis)));
    }
    if trace == hyperplane && m.product(&m)? == M::identity() {
        // W² = I with the eigenvalue −1 once: a reflection, whose normal spans the image of W − I.
        let normal = m.minus_identity()?.first_column()?;
        return Ok(normal.map(|axis| class(OperationKind::Reflection, 2, axis)));
    }
    if N.is_multiple_of(2) {
        return Ok(Err(not_crystallographic()));
    }
    let rotation = m.negated()?;
    let Some(n) = order_of_angle(-trace - hyperplane) else {
        return Ok(Err(not_crystallographic()));
    };
    if n == 1 {
        return Ok(if rotation == M::identity() {
            Ok(class(OperationKind::Inversion, 1, None))
        } else {
            Err(not_crystallographic())
        });
    }
    Ok(fixed_axis(&rotation, n)?.map(|axis| class(OperationKind::Rotoinversion, n, axis)))
}

fn big<const N: usize>(w: &Matrix<i64, N>) -> [[BigInt; N]; N] {
    w.rows().map(|row| row.map(BigInt::from_i64))
}

/// A value on the way that does not fit in `i64`.
struct DoesNotFit;

/// A value of a classification in `i64`, or [`DoesNotFit`].
type Fits<T> = std::result::Result<T, DoesNotFit>;

/// The square matrices an operation is classified with: of `i64`, whose operations fail where a
/// value does not fit, and of integers of any length, whose operations always succeed.
trait Integers<const N: usize>: Sized + PartialEq {
    /// The matrix W.
    fn of(w: &Matrix<i64, N>) -> Self;
    fn identity() -> Self;
    fn product(&self, other: &Self) -> Fits<Self>;
    fn sum(&self, other: &Self) -> Fits<Self>;
    fn negated(&self) -> Fits<Self>;
    /// `self` − I.
    fn minus_identity(&self) -> Fits<Self>;
    fn is_zero(&self) -> bool;
    /// The shortest lattice vector along the first non-zero column, its first non-zero component
    /// positive; none for the zero matrix.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit.
    fn first_column(&self) -> Fits<Result<Option<[i64; N]>>>;
}

impl<const N: usize> Integers<N> for Matrix<i64, N> {
    fn of(w: &Matrix<i64, N>) -> Self {
        *w
    }
    fn identity() -> Self {
        Matrix::identity()
    }
    fn product(&self, other: &Self) -> Fits<Self> {
        self.checked_mul(other).map_err(|_| DoesNotFit)
    }
    fn sum(&self, other: &Self) -> Fits<Self> {
        self.checked_add(other).map_err(|_| DoesNotFit)
    }
    fn negated(&self) -> Fits<Self> {
        self.checked_neg().map_err(|_| DoesNotFit)
    }
    fn minus_identity(&self) -> Fits<Self> {
        self.checked_add(
            &Matrix::<i64, N>::identity()
                .checked_neg()
                .map_err(|_| DoesNotFit)?,
        )
        .map_err(|_| DoesNotFit)
    }
    fn is_zero(&self) -> bool {
        self.rows().iter().flatten().all(|&x| x == 0)
    }
    fn first_column(&self) -> Fits<Result<Option<[i64; N]>>> {
        let rows = self.rows();
        let Some(j) = (0..N).find(|&j| (0..N).any(|i| rows[i][j] != 0)) else {
            return Ok(Ok(None));
        };
        let column: [i64; N] = std::array::from_fn(|i| rows[i][j]);
        let g = column
            .iter()
            .try_fold(0, |g, &x| gcd_i64(g, x))
            .ok_or(DoesNotFit)?;
        let negative = column.iter().find(|&&x| x != 0).is_some_and(|&x| x < 0);
        let mut out = [0; N];
        for (o, &x) in out.iter_mut().zip(&column) {
            // g divides x and is positive, so that the quotient is exact.
            let q = if negative {
                (x / g).checked_neg()
            } else {
                Some(x / g)
            };
            *o = q.filter(|&v| v != i64::MIN).ok_or(DoesNotFit)?;
        }
        Ok(Ok(Some(out)))
    }
}

impl<const N: usize> Integers<N> for [[BigInt; N]; N] {
    fn of(w: &Matrix<i64, N>) -> Self {
        big(w)
    }
    fn identity() -> Self {
        std::array::from_fn(|i| std::array::from_fn(|j| BigInt::from_i64(i64::from(i == j))))
    }
    fn product(&self, other: &Self) -> Fits<Self> {
        Ok(exact::product(self, other))
    }
    fn sum(&self, other: &Self) -> Fits<Self> {
        Ok(std::array::from_fn(|i| {
            std::array::from_fn(|j| self[i][j].plus(&other[i][j]))
        }))
    }
    fn negated(&self) -> Fits<Self> {
        Ok(self.clone().map(|row| row.map(|x| x.negated())))
    }
    fn minus_identity(&self) -> Fits<Self> {
        Ok(std::array::from_fn(|i| {
            std::array::from_fn(|j| self[i][j].minus(&BigInt::from_i64(i64::from(i == j))))
        }))
    }
    fn is_zero(&self) -> bool {
        self.iter().flatten().all(BigInt::is_zero)
    }
    fn first_column(&self) -> Fits<Result<Option<[i64; N]>>> {
        let Some(j) = (0..N).find(|&j| (0..N).any(|i| !self[i][j].is_zero())) else {
            return Ok(Ok(None));
        };
        let column: [BigInt; N] = std::array::from_fn(|i| self[i][j].clone());
        let g = column.iter().fold(BigInt::zero(), |g, x| g.gcd(x));
        let sign_negative = column
            .iter()
            .find(|x| !x.is_zero())
            .is_some_and(BigInt::is_negative);
        let mut out = [0; N];
        for (o, x) in out.iter_mut().zip(&column) {
            let (q, _) = x.div_rem_euclid(&g);
            let q = if sign_negative { q.negated() } else { q };
            let Some(q) = q.to_i64() else {
                return Ok(Err(Error::Overflow {
                    operation: OPERATION,
                }));
            };
            *o = q;
        }
        Ok(Ok(Some(out)))
    }
}

/// The axis of the rotation `r` of order `n` > 1: the image of I + R + … + Rⁿ⁻¹, which projects
/// onto the fixed space of R; none where it is zero (a rotation of the plane).
///
/// # Errors
///
/// [`Error::InvalidInput`] where Rⁿ ≠ I, so that `r` is no rotation of order `n`;
/// [`Error::Overflow`] where a component of the axis does not fit.
fn fixed_axis<M: Integers<N>, const N: usize>(r: &M, n: u8) -> Fits<Result<Option<[i64; N]>>> {
    let mut sum = M::identity();
    let mut p = M::identity();
    for _ in 1..n {
        p = p.product(r)?;
        sum = sum.sum(&p)?;
    }
    if p.product(r)? != M::identity() {
        return Ok(Err(not_crystallographic()));
    }
    if sum.is_zero() {
        return Ok(Ok(None));
    }
    sum.first_column()
}

#[cfg(test)]
mod tests;

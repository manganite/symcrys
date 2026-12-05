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
use crate::math::matrix::{Ring, leibniz};
use crate::math::wide::BigInt;

const OPERATION: &str = "point operation";

/// The error for a matrix that is no operation of a crystallographic point group.
pub(crate) fn not_crystallographic() -> Error {
    Error::InvalidInput {
        operation: OPERATION,
        reason: "the matrix is no operation of a crystallographic point group: a rotation of \
                 order 1, 2, 3, 4 or 6, or one after the inversion or a reflection",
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
        } else if N % 2 == 1 {
            Some(w.map(|row| row.map(|x| x.negated())))
        } else {
            None
        }
    }

    /// Whether the rotation part reverses `c`: a twofold rotation, or a reflection of odd
    /// dimension, whose axis is normal to `c` in the sense of the lattice.
    pub(crate) fn reverses(&self, c: &[i64; N]) -> bool {
        self.rotation_part().is_some_and(|r| {
            let image = apply(&r, &c.map(BigInt::from_i64));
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
            let rv = apply(&r, &v);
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

/// The classification of the point operation W.
///
/// # Errors
///
/// [`Error::InvalidInput`] where W is no operation of a crystallographic point group;
/// [`Error::Overflow`] only where a component of the axis or normal does not fit in an `i64`.
pub(crate) fn classify<const N: usize>(w: &Matrix<i64, N>) -> Result<PointClass<N>> {
    // A determinant that does not fit is not ±1.
    let proper = match w.det() {
        Ok(1) => true,
        Ok(-1) => false,
        _ => return Err(not_crystallographic()),
    };
    let trace: i128 = (0..N).map(|i| i128::from(w.rows()[i][i])).sum();
    let hyperplane = i128::try_from(N).expect("a small dimension") - 2;
    let class = |kind, n, axis| PointClass {
        kind,
        n,
        axis,
        w: *w,
    };
    let big_w = big(w);
    if proper {
        let n = order_of_angle(trace - hyperplane).ok_or_else(not_crystallographic)?;
        if !is_identity(&power(&big_w, n)) {
            return Err(not_crystallographic());
        }
        if n == 1 {
            return Ok(class(OperationKind::Identity, 1, None));
        }
        return Ok(class(OperationKind::Rotation, n, fixed_axis(&big_w, n)?));
    }
    if trace == hyperplane && is_identity(&power(&big_w, 2)) {
        // W² = I with the eigenvalue −1 once: a reflection, whose normal spans the image of W − I.
        let image: [[BigInt; N]; N] = std::array::from_fn(|i| {
            std::array::from_fn(|j| big_w[i][j].minus(&BigInt::from_i64(i64::from(i == j))))
        });
        return Ok(class(OperationKind::Reflection, 2, first_column(&image)?));
    }
    if N.is_multiple_of(2) {
        return Err(not_crystallographic());
    }
    let rotation = big_w.map(|row| row.map(|x| x.negated()));
    let n = order_of_angle(-trace - hyperplane).ok_or_else(not_crystallographic)?;
    if !is_identity(&power(&rotation, n)) {
        return Err(not_crystallographic());
    }
    if n == 1 {
        return Ok(class(OperationKind::Inversion, 1, None));
    }
    Ok(class(
        OperationKind::Rotoinversion,
        n,
        fixed_axis(&rotation, n)?,
    ))
}

fn big<const N: usize>(w: &Matrix<i64, N>) -> [[BigInt; N]; N] {
    w.rows().map(|row| row.map(BigInt::from_i64))
}

fn product<const N: usize>(a: &[[BigInt; N]; N], b: &[[BigInt; N]; N]) -> [[BigInt; N]; N] {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            (0..N).fold(BigInt::zero(), |s, k| s.plus(&a[i][k].times(&b[k][j])))
        })
    })
}

fn apply<const N: usize>(a: &[[BigInt; N]; N], v: &[BigInt; N]) -> [BigInt; N] {
    std::array::from_fn(|i| (0..N).fold(BigInt::zero(), |s, k| s.plus(&a[i][k].times(&v[k]))))
}

/// `wⁿ` for `n` ≥ 1.
fn power<const N: usize>(w: &[[BigInt; N]; N], n: u8) -> [[BigInt; N]; N] {
    (1..n).fold(w.clone(), |p, _| product(&p, w))
}

fn is_identity<const N: usize>(w: &[[BigInt; N]; N]) -> bool {
    (0..N).all(|i| (0..N).all(|j| w[i][j] == BigInt::from_i64(i64::from(i == j))))
}

/// The axis of the rotation `r` of order `n` > 1: the image of I + R + … + Rⁿ⁻¹, which projects
/// onto the fixed space of R; none where it is zero (a rotation of the plane).
fn fixed_axis<const N: usize>(r: &[[BigInt; N]; N], n: u8) -> Result<Option<[i64; N]>> {
    let mut sum: [[BigInt; N]; N] =
        std::array::from_fn(|i| std::array::from_fn(|j| BigInt::from_i64(i64::from(i == j))));
    let mut p = sum.clone();
    for _ in 1..n {
        p = product(&p, r);
        sum = std::array::from_fn(|i| std::array::from_fn(|j| sum[i][j].plus(&p[i][j])));
    }
    if sum.iter().flatten().all(BigInt::is_zero) {
        return Ok(None);
    }
    first_column(&sum)
}

/// The shortest lattice vector along the first non-zero column of `m`, its first non-zero
/// component positive.
fn first_column<const N: usize>(m: &[[BigInt; N]; N]) -> Result<Option<[i64; N]>> {
    let Some(j) = (0..N).find(|&j| (0..N).any(|i| !m[i][j].is_zero())) else {
        return Ok(None);
    };
    let column: [BigInt; N] = std::array::from_fn(|i| m[i][j].clone());
    let g = column.iter().fold(BigInt::zero(), |g, x| g.gcd(x));
    let sign_negative = column
        .iter()
        .find(|x| !x.is_zero())
        .is_some_and(BigInt::is_negative);
    let mut out = [0; N];
    for (o, x) in out.iter_mut().zip(&column) {
        let (q, _) = x.div_rem_euclid(&g);
        let q = if sign_negative { q.negated() } else { q };
        *o = q.to_i64().ok_or(Error::Overflow {
            operation: OPERATION,
        })?;
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests;

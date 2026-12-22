//! An operation given as an orthogonal Cartesian matrix, with time reversal, and its description.

use crate::analysis::classification::{order_of_angle, rotation_order_of_trace};
use crate::analysis::{OperationKind, Sense};
use crate::error::{Error, Result};
use crate::math::{Matrix, Vector};
use crate::op::{NonMagnetic, TimeReversal, reverses};
use crate::tolerances::{EXACT_GROUP_MATCH, Operations, Tolerance};

/// The operation of an error of the checks of Cartesian operations, which the public method that
/// checks them names after itself.
const OPERATION: &str = "check of Cartesian operations";

/// A point operation as an orthogonal matrix in Cartesian coordinates, such as an operation found
/// in a distorted crystal, with rounding errors.
///
/// The matrix acts on column vectors in a right-handed orthonormal frame. `T` tells whether the
/// operation is one of a magnetic group ([`Magnetic`](crate::Magnetic)), combined with time
/// reversal or not. Any finite matrix is accepted; whether it is orthogonal and a crystallographic
/// operation is checked where it is used, within the tolerance given there.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct CartesianOp<const N: usize, T: TimeReversal = NonMagnetic> {
    matrix: Matrix<f64, N>,
    time_reversal: T,
}

impl<const N: usize, T: TimeReversal> CartesianOp<N, T> {
    /// The operation of a matrix and its time-reversal part.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite.
    pub fn new(matrix: impl Into<Matrix<f64, N>>, time_reversal: T) -> Result<Self> {
        crate::error::named("CartesianOp::new", || {
            let matrix = matrix.into();
            if !matrix.is_finite() {
                return Err(Error::NotFinite {
                    operation: OPERATION,
                });
            }
            Ok(Self {
                matrix,
                time_reversal,
            })
        })
    }

    /// The matrix.
    #[must_use]
    pub const fn matrix(&self) -> &Matrix<f64, N> {
        &self.matrix
    }

    /// The time-reversal part.
    pub const fn time_reversal(&self) -> T {
        self.time_reversal
    }

    /// Whether the operation is combined with time reversal; `false` for an operation of a group
    /// without time reversal.
    #[must_use]
    pub fn has_time_reversal(&self) -> bool {
        reverses(self.time_reversal)
    }

    /// What the operation is, its kind, its number n, its axis and its sense, within the tolerance
    /// [`EPSILON`](crate::EPSILON), 10⁻⁵.
    ///
    /// A matrix written to six decimals is described with it; one written to fewer needs a larger
    /// tolerance, which [`describe_with`](Self::describe_with) takes.
    ///
    /// # Errors
    ///
    /// As [`describe_with`](Self::describe_with).
    pub fn describe(&self) -> Result<CartesianOperationDescription<N>> {
        crate::error::named("CartesianOp::describe", || {
            self.describe_with(Tolerance::default())
        })
    }

    /// What the operation is, its kind, its number n, its axis and its sense, within a tolerance.
    ///
    /// The matrix R counts as orthogonal where every entry of `RᵀR − 1` is below the tolerance. It
    /// is taken for a crystallographic operation where its trace and its entries differ from those
    /// of that operation by less than the tolerance times the dimension. A matrix written to three
    /// decimals needs a tolerance of 10⁻². The axis, or the normal of a reflection, is a unit
    /// vector; of its two signs it has the one with which the first component that reaches the
    /// tolerance, in the order x, y, z, is positive. A tolerance below about 10⁻¹⁶ is too small
    /// even for an exact operation, whose entries are rounded.
    ///
    /// # Errors
    ///
    /// [`Error::NotOrthogonal`] for a matrix that is not orthogonal within the tolerance;
    /// [`Error::NotCrystallographic`] for one that is no crystallographic operation within it, such
    /// as a fivefold rotation. Both errors name the operation by the index 0.
    pub fn describe_with(
        &self,
        tolerance: Tolerance<Operations>,
    ) -> Result<CartesianOperationDescription<N>> {
        crate::error::named("CartesianOp::describe_with", || {
            describe(self, 0, tolerance.value(), tolerance)
        })
    }
}

/// What an operation in Cartesian coordinates is: its kind, its number n, its axis as a unit vector
/// and its sense.
///
/// Given by [`CartesianOp::describe`] and
/// [`CartesianGroup::describe_operations`](crate::CartesianGroup::describe_operations). `N` is the
/// dimension.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct CartesianOperationDescription<const N: usize> {
    /// The kind of the operation.
    pub kind: OperationKind,
    /// The n of a rotation n or a rotoinversion n̄; 2 for a reflection, which is the rotoinversion
    /// 2̄, and 1 for the identity and the inversion.
    pub n: u8,
    /// The axis of a rotation or a rotoinversion, or the normal of a reflection, as a unit vector;
    /// `None` for the identity, the inversion and a rotation of the plane.
    ///
    /// Of its two signs it has the one with which the first component that reaches the tolerance,
    /// in the order x, y, z, is positive.
    pub axis: Option<Vector<f64, N>>,
    /// The sense of a rotation or a rotoinversion with n = 3, 4 or 6, which refers to the sign of
    /// [`axis`](Self::axis), in the plane the positive one turning x towards y; `None` for the
    /// others.
    pub sense: Option<Sense>,
    /// Whether the operation is combined with time reversal; `false` for an operation of a group
    /// without time reversal.
    pub has_time_reversal: bool,
}

/// Whether the determinant of a matrix of the size of an orthogonal one is positive.
pub(crate) fn is_proper<const N: usize>(m: &Matrix<f64, N>) -> bool {
    m.rounded_det() > 0.0
}

/// The mean of the powers rᵏ, k = 0, …, `order` − 1, of an element of a group in which r has the
/// order `order`: the projector onto the fixed space of r.
pub(crate) fn projector<const N: usize>(r: &Matrix<f64, N>, order: usize) -> Matrix<f64, N> {
    let mut sum = Matrix::zero();
    let mut power = Matrix::identity();
    for _ in 0..order {
        sum = sum.rounded_add(&power);
        power = power.rounded_mul(r);
    }
    #[allow(clippy::cast_precision_loss)]
    let weight = 1.0 / order as f64;
    sum.rounded_scale(weight)
}

/// The determinant of the matrix whose columns are `columns`; zero where they are not N.
fn det_of_columns<const N: usize>(columns: &[Vector<f64, N>]) -> f64 {
    if columns.len() != N {
        return 0.0;
    }
    let m: Matrix<f64, N> = Matrix::new(std::array::from_fn(|r| {
        std::array::from_fn(|c| columns[c][r])
    }));
    m.rounded_det()
}

/// The vector n with nᵢ = det(v₁, …, v_{N−1}, eᵢ) for the N − 1 vectors vₖ given: normal to them,
/// of the length of the volume they span, with det(v₁, …, v_{N−1}, n) ≥ 0; in three dimensions
/// the cross product v₁ × v₂. Zero where they are not N − 1.
pub(crate) fn normal_of<const N: usize>(vectors: &[Vector<f64, N>]) -> Vector<f64, N> {
    Vector::new(std::array::from_fn(|i| {
        let columns: Vec<Vector<f64, N>> =
            vectors.iter().copied().chain([basis_vector(i)]).collect();
        det_of_columns(&columns)
    }))
}

/// The basis vector `e_j`.
fn basis_vector<const N: usize>(j: usize) -> Vector<f64, N> {
    Vector::new(std::array::from_fn(|i| if i == j { 1.0 } else { 0.0 }))
}

/// The unit vector along the longest column of `m`, the first of them; none for a zero matrix.
fn longest_column<const N: usize>(m: &Matrix<f64, N>) -> Option<Vector<f64, N>> {
    let mut best = Vector::zero();
    let mut length = 0.0;
    for j in 0..N {
        let column = m.column(j);
        let squared = column.rounded_dot(&column);
        if squared > length {
            (best, length) = (column, squared);
        }
    }
    best.normalised().ok()
}

/// The axis of a rotation `r` of order n ≥ 2, its fixed space: the image of the projector of its
/// powers, along the longest column of the projector, as a unit vector; none where the projector
/// has rank 0 (its trace, the dimension of the fixed space, below 1/2), as for a rotation of the
/// plane.
pub(crate) fn rotation_axis<const N: usize>(r: &Matrix<f64, N>, n: u8) -> Option<Vector<f64, N>> {
    let p = projector(r, usize::from(n));
    if p.rounded_trace() < 0.5 {
        return None;
    }
    longest_column(&p)
}

/// Whether a rotation `r` of order n ≥ 3 turns by +360°/n about `axis` (ITA 2016 § 1.4.2.1,
/// p. 50), that is where det(axis, v, rv) > 0 in a right-handed frame, and in the plane, without
/// an axis, det(v, rv) > 0; v is the basis vector for which that determinant is largest in
/// magnitude, the first of them.
pub(crate) fn turns_plus<const N: usize>(
    r: &Matrix<f64, N>,
    axis: Option<&Vector<f64, N>>,
) -> bool {
    let mut best = 0.0_f64;
    for j in 0..N {
        let v = basis_vector(j);
        let columns: Vec<Vector<f64, N>> =
            axis.into_iter().copied().chain([v, r.column(j)]).collect();
        let d = det_of_columns(&columns);
        if d.abs() > best.abs() {
            best = d;
        }
    }
    best > 0.0
}

/// The rotation by 360°/n (n = 2, 3, 4, 6) about a unit axis, or in the plane without one, with
/// the sense given: c·δᵢⱼ + aᵢaⱼ·(1 − c) + s·Jᵢⱼ with the exact cosine c and sine s of the angle
/// and J the turn by +90° about the axis, whose column j is [`normal_of`] a and eⱼ
/// (Jᵢⱼ = det(a, eⱼ, eᵢ), and det(eⱼ, eᵢ) in the plane): Rodrigues' formula in three dimensions.
/// With s = 0 (n = 2) it is 2aaᵀ − 1 in any dimension.
pub(crate) fn rotation_about<const N: usize>(
    axis: Option<&Vector<f64, N>>,
    n: u8,
    plus: bool,
) -> Matrix<f64, N> {
    // 2 cos θ for θ = 360°/n, the τ whose order is n; c and s exact, sin θ = √(1 − cos²θ)
    // correctly rounded.
    let tau = (-2..=2)
        .find(|&t| order_of_angle(t) == Some(n))
        .expect("a crystallographic order");
    #[allow(clippy::cast_precision_loss)]
    let c = tau as f64 / 2.0;
    let s = (1.0 - c * c).sqrt();
    let s = if plus { s } else { -s };
    let k = 1.0 - c;
    let a = axis.copied().unwrap_or_else(Vector::zero);
    // The columns of J: the images of the basis vectors under the turn; none needed for s = 0.
    let turns: Option<[Vector<f64, N>; N]> = (s != 0.0).then(|| {
        std::array::from_fn(|j| {
            let vectors: Vec<Vector<f64, N>> =
                axis.into_iter().copied().chain([basis_vector(j)]).collect();
            normal_of(&vectors)
        })
    });
    Matrix::new(std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let diagonal = if i == j { c } else { 0.0 };
            let turn = turns.as_ref().map_or(0.0, |t| s * t[j][i]);
            diagonal + a[i] * a[j] * k + turn
        })
    }))
}

/// The order of a matrix of a group exact to [`EXACT_GROUP_RESIDUAL`](crate::tolerances::EXACT_GROUP_RESIDUAL),
/// or of ±1 times one: the least power within [`EXACT_GROUP_MATCH`] of the identity, a divisor of
/// the order of the group; none up to `bound`.
pub(crate) fn order_of<const N: usize>(r: &Matrix<f64, N>, bound: usize) -> Option<usize> {
    let identity = Matrix::identity();
    let mut power = *r;
    for n in 1..=bound {
        if power.max_deviation(&identity) < EXACT_GROUP_MATCH {
            return Some(n);
        }
        power = power.rounded_mul(r);
    }
    None
}

/// Refuses an orthogonal matrix whose rotation part, the matrix where it is proper and its
/// negation in odd dimension, has an order other than 1, 2, 3, 4, 5 or 6 within `bound` in its
/// trace: a crystallographic order by [`rotation_order_of_trace`], or the order 5, whose
/// 2 cos φ = tr r − (N − 2) is (√5 − 1)/2 or −(√5 + 1)/2. An improper matrix of even dimension is
/// a reflection, of order 2; on the line the rotation part is 1. `index` is the position of a
/// caller's operation, none for an element the operations generate.
pub(crate) fn check_crystallographic_order<const N: usize>(
    m: &Matrix<f64, N>,
    index: Option<usize>,
    bound: f64,
) -> Result<()> {
    let proper = is_proper(m);
    if !proper && N.is_multiple_of(2) {
        return Ok(());
    }
    let r = if proper { *m } else { -*m };
    let Err(crystallographic) = rotation_order_of_trace(&r, bound) else {
        return Ok(());
    };
    #[allow(clippy::cast_precision_loss)]
    let twice_cos = (0..N).map(|i| r.rows()[i][i]).sum::<f64>() - (N as f64 - 2.0);
    let root5 = 5.0_f64.sqrt();
    let fivefold = [(root5 - 1.0) / 2.0, -(root5 + 1.0) / 2.0]
        .into_iter()
        .map(|c| (twice_cos - c).abs())
        .fold(f64::INFINITY, f64::min);
    if fivefold <= bound {
        Ok(())
    } else {
        Err(Error::NotCrystallographicOrder {
            operation: OPERATION,
            index,
            deviation: crystallographic.min(fivefold),
        })
    }
}

/// Refuses a matrix that is not orthogonal within the tolerance.
pub(crate) fn check_orthogonal<const N: usize>(
    m: &Matrix<f64, N>,
    index: usize,
    tolerance: f64,
) -> Result<()> {
    let deviation = m.orthogonality_deviation();
    if deviation < tolerance {
        Ok(())
    } else {
        Err(Error::NotOrthogonal {
            operation: OPERATION,
            index,
            deviation,
        })
    }
}

/// The axis made unique: its first component of magnitude at least `t` positive.
fn signed_axis<const N: usize>(axis: Vector<f64, N>, t: f64) -> Vector<f64, N> {
    if axis
        .components()
        .iter()
        .find(|x| x.abs() >= t)
        .is_some_and(|&x| x < 0.0)
    {
        axis.map(|x| -x + 0.0)
    } else {
        axis
    }
}

/// The description of operation `index` of a list: a reflection where the matrix is improper and
/// its trace that of a hyperplane (N − 2); otherwise its rotation part, the matrix itself where it
/// is proper and its negation in odd dimension, is a rotation of the order its trace gives, about
/// its fixed space, as `classify` decides it for an integer matrix. The matrix is compared within
/// `t`; the first component of the axis of magnitude at least `sign` is made positive.
pub(crate) fn describe<const N: usize, T: TimeReversal>(
    op: &CartesianOp<N, T>,
    index: usize,
    t: f64,
    sign: Tolerance<Operations>,
) -> Result<CartesianOperationDescription<N>> {
    check_orthogonal(&op.matrix, index, t)?;
    // The trace sums N entries, each within the tolerance; the entries are compared with an exact
    // operation rebuilt from the axis read off the matrix, whose error adds to theirs, within the same bound.
    #[allow(clippy::cast_precision_loss)]
    let bound = N as f64 * t;
    let has_time_reversal = op.has_time_reversal();
    let not_crystallographic = |deviation| Error::NotCrystallographic {
        operation: OPERATION,
        index,
        deviation,
    };
    let near = |r: &Matrix<f64, N>, exact: &Matrix<f64, N>| {
        let deviation = r.max_deviation(exact);
        if deviation < bound {
            Ok(())
        } else {
            Err(not_crystallographic(deviation))
        }
    };
    let description = |kind, n, axis, sense| CartesianOperationDescription {
        kind,
        n,
        axis,
        sense,
        has_time_reversal,
    };
    let proper = is_proper(&op.matrix);
    #[allow(clippy::cast_precision_loss)]
    let hyperplane = N as f64 - 2.0;
    let off = (op.matrix.rounded_trace() - hyperplane).abs();
    if !proper && off <= bound {
        // A reflection, whose normal spans the image of 1 − R, and −R = 2aaᵀ − 1.
        let normal = longest_column(&Matrix::identity().rounded_sub(&op.matrix))
            .map(|a| signed_axis(a, sign.value()));
        let r = -op.matrix;
        near(&r, &rotation_about(normal.as_ref(), 2, true))?;
        return Ok(description(OperationKind::Reflection, 2, normal, None));
    }
    let r = if proper {
        op.matrix
    } else if N % 2 == 1 {
        -op.matrix
    } else {
        // An improper operation of even dimension that is no reflection.
        return Err(not_crystallographic(off));
    };
    let n = rotation_order_of_trace(&r, bound).map_err(not_crystallographic)?;
    if n == 1 {
        near(&r, &Matrix::identity())?;
        let kind = if proper {
            OperationKind::Identity
        } else {
            OperationKind::Inversion
        };
        return Ok(description(kind, 1, None, None));
    }
    let axis = rotation_axis(&r, n).map(|a| signed_axis(a, sign.value()));
    let plus = n == 2 || turns_plus(&r, axis.as_ref());
    near(&r, &rotation_about(axis.as_ref(), n, plus))?;
    let kind = if proper {
        OperationKind::Rotation
    } else {
        OperationKind::Rotoinversion
    };
    Ok(description(
        kind,
        n,
        axis,
        (n >= 3).then_some(if plus { Sense::Plus } else { Sense::Minus }),
    ))
}

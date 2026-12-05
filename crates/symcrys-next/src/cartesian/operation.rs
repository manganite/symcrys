//! An operation given as an orthogonal Cartesian matrix, with time reversal, and its description.

use crate::analysis::{OperationKind, Sense};
use crate::error::{Error, Result};
use crate::math::{Matrix, Vector};
use crate::op::{NonMagnetic, TimeReversal, reverses};
use crate::tolerances::{EPSILON, Operations, TRACE_FACTOR, Tolerance};

/// A point operation as an orthogonal matrix in a right-handed orthonormal frame, acting on column
/// vectors, with its time reversal: as a caller gives the operations of a crystal, for instance of
/// a distorted one, with rounding errors.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct CartesianOp<T: TimeReversal = NonMagnetic> {
    matrix: Matrix<f64, 3>,
    time_reversal: T,
}

impl<T: TimeReversal> CartesianOp<T> {
    /// The operation of a matrix, with time reversal. Whether the matrix is orthogonal is checked
    /// where it is used, within the tolerance given there.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite.
    pub fn new(matrix: impl Into<Matrix<f64, 3>>, time_reversal: T) -> Result<Self> {
        let matrix = matrix.into();
        if !matrix.is_finite() {
            return Err(Error::NotFinite {
                operation: "Cartesian operation",
            });
        }
        Ok(Self {
            matrix,
            time_reversal,
        })
    }

    /// The matrix.
    #[must_use]
    pub const fn matrix(&self) -> &Matrix<f64, 3> {
        &self.matrix
    }

    /// The time-reversal part.
    pub const fn time_reversal(&self) -> T {
        self.time_reversal
    }

    /// Whether the operation is combined with time reversal.
    #[must_use]
    pub fn reverses_time(&self) -> bool {
        reverses(self.time_reversal)
    }

    /// The operation described as ITA names it: kind, n, the axis (rotation or rotoinversion axis,
    /// mirror normal) as a Cartesian unit vector whose first component of magnitude at least the
    /// tolerance (at least `EPSILON`), in the order x, y, z, is positive, and for n ≥ 3 the sense
    /// about that axis (symcrys `docs/conventions.md`, "Point group of a list of operations"). The
    /// axis is not named by a lattice direction: the operation need not belong to a lattice. An
    /// error names the operation as operation 0.
    ///
    /// # Errors
    ///
    /// [`Error::NotOrthogonal`] for a matrix that is not orthogonal within the tolerance (at
    /// least `EPSILON`); [`Error::NotCrystallographic`] for one that is no rotation by 360°/n,
    /// n = 1, 2, 3, 4, 6, about its axis, nor the product of one with the inversion, within three
    /// times the tolerance per entry.
    pub fn describe(
        &self,
        tolerance: Tolerance<Operations>,
    ) -> Result<CartesianOperationDescription> {
        describe(self, 0, tolerance)
    }
}

/// A Cartesian operation described as ITA names it, the axis as a unit vector.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct CartesianOperationDescription {
    /// The kind.
    pub kind: OperationKind,
    /// The n of n or n̄: 1 for the identity and the inversion, 2 for a reflection.
    pub n: u8,
    /// The axis of a rotation or rotoinversion, the normal of a reflection, its first component
    /// of magnitude at least the tolerance positive; none for the identity and the inversion.
    pub axis: Option<Vector<f64, 3>>,
    /// The sense for n ≥ 3, about [`axis`](Self::axis).
    pub sense: Option<Sense>,
    /// Whether the operation is combined with time reversal.
    pub reverses_time: bool,
}

pub(crate) type Rows = [[f64; 3]; 3];

pub(crate) const IDENTITY: Rows = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub(crate) fn mul(a: &Rows, b: &Rows) -> Rows {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j])
    })
}

pub(crate) fn transpose(a: &Rows) -> Rows {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i]))
}

pub(crate) fn det(m: &Rows) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

pub(crate) fn trace(m: &Rows) -> f64 {
    m[0][0] + m[1][1] + m[2][2]
}

/// The largest difference of an entry; `NaN` where an entry is not a number.
pub(crate) fn distance(a: &Rows, b: &Rows) -> f64 {
    let mut d = 0.0_f64;
    for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
        let e = (x - y).abs();
        if e.is_nan() {
            return e;
        }
        d = d.max(e);
    }
    d
}

/// The rotation part det(m)·m.
pub(crate) fn rotation_part(m: &Rows) -> (bool, Rows) {
    let proper = det(m) > 0.0;
    (proper, if proper { *m } else { m.map(|r| r.map(|x| -x)) })
}

/// The order of a rotation from its trace 1 + 2 cos(360°/n): 3, −1, 0, 1, 2 for n = 1, 2, 3, 4, 6.
pub(crate) fn order_of_trace(trace: i64) -> Option<u8> {
    match trace {
        3 => Some(1),
        -1 => Some(2),
        0 => Some(3),
        1 => Some(4),
        2 => Some(6),
        _ => None,
    }
}

/// The axis of a rotation of order n ≥ 2: for n = 2 the longest column of r + 1, of rank 1; else
/// the axial vector (r − rᵀ)/2, sin θ times the axis, so that the rotation turns by +θ about it.
pub(crate) fn rotation_axis(r: &Rows, n: u8) -> [f64; 3] {
    let v = if n == 2 {
        // The first of the longest columns.
        let columns: [[f64; 3]; 3] = std::array::from_fn(|j| {
            std::array::from_fn(|i| r[i][j] + if i == j { 1.0 } else { 0.0 })
        });
        let mut best = [0.0; 3];
        for column in columns {
            if norm_squared(&column) > norm_squared(&best) {
                best = column;
            }
        }
        best
    } else {
        axial(r)
    };
    unit(v)
}

pub(crate) fn axial(r: &Rows) -> [f64; 3] {
    [
        (r[2][1] - r[1][2]) / 2.0,
        (r[0][2] - r[2][0]) / 2.0,
        (r[1][0] - r[0][1]) / 2.0,
    ]
}

fn norm_squared(v: &[f64; 3]) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

/// The unit vector along a vector of length of the order 1.
pub(crate) fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = Vector::new(v)
        .norm()
        .expect("an axis of an orthogonal matrix has a length of the order 1");
    v.map(|x| x / n)
}

pub(crate) fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The rotation by 360°/n (n = 2, 3, 4, 6) about a unit axis, with the sense given: Rodrigues'
/// formula with the exact cosine and sine of the angle.
pub(crate) fn rotation_about(axis: &[f64; 3], n: u8, plus: bool) -> Rows {
    let half_sqrt_3 = 3.0_f64.sqrt() / 2.0;
    let (c, s) = match n {
        2 => (-1.0, 0.0),
        3 => (-0.5, half_sqrt_3),
        4 => (0.0, 1.0),
        _ => (0.5, half_sqrt_3),
    };
    let s = if plus { s } else { -s };
    let [x, y, z] = *axis;
    let k = 1.0 - c;
    [
        [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
    ]
}

/// The tolerance at least that of `EPSILON`.
pub(crate) fn at_least_epsilon(tolerance: Tolerance<Operations>) -> f64 {
    tolerance.value().max(EPSILON)
}

/// Refuses a matrix that is not orthogonal within the tolerance (at least `EPSILON`).
pub(crate) fn check_orthogonal(m: &Matrix<f64, 3>, index: usize, tolerance: f64) -> Result<()> {
    let deviation = m.orthogonality_defect();
    if deviation < tolerance {
        Ok(())
    } else {
        Err(Error::NotOrthogonal { index, deviation })
    }
}

/// The description of operation `index` of a list.
pub(crate) fn describe<T: TimeReversal>(
    op: &CartesianOp<T>,
    index: usize,
    tolerance: Tolerance<Operations>,
) -> Result<CartesianOperationDescription> {
    let t = at_least_epsilon(tolerance);
    check_orthogonal(&op.matrix, index, t)?;
    let bound = TRACE_FACTOR * t;
    let (proper, r) = rotation_part(op.matrix.rows());
    let tr = trace(&r);
    let rounded = tr.round();
    let off = (tr - rounded).abs();
    #[allow(clippy::cast_possible_truncation)]
    let n = (off <= bound)
        .then(|| order_of_trace(rounded as i64))
        .flatten()
        .ok_or(Error::NotCrystallographic {
            index,
            deviation: off,
        })?;
    let reverses_time = op.reverses_time();
    let near = |ideal: &Rows| {
        let deviation = distance(&r, ideal);
        if deviation < bound {
            Ok(())
        } else {
            Err(Error::NotCrystallographic { index, deviation })
        }
    };
    if n == 1 {
        near(&IDENTITY)?;
        return Ok(CartesianOperationDescription {
            kind: if proper {
                OperationKind::Identity
            } else {
                OperationKind::Inversion
            },
            n: 1,
            axis: None,
            sense: None,
            reverses_time,
        });
    }
    let mut axis = rotation_axis(&r, n);
    // The first component of magnitude at least the tolerance positive.
    if axis.iter().find(|x| x.abs() >= t).is_some_and(|&x| x < 0.0) {
        axis = axis.map(|x| -x + 0.0);
    }
    let plus = n == 2 || dot(&axial(&r), &axis) > 0.0;
    near(&rotation_about(&axis, n, plus))?;
    let kind = match (proper, n) {
        (true, _) => OperationKind::Rotation,
        (false, 2) => OperationKind::Reflection,
        (false, _) => OperationKind::Rotoinversion,
    };
    Ok(CartesianOperationDescription {
        kind,
        n,
        axis: Some(Vector::new(axis)),
        sense: (n >= 3).then_some(if plus { Sense::Plus } else { Sense::Minus }),
        reverses_time,
    })
}

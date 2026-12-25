//! The Cartesian operations and groups (`crates/MAPPING.md`, "Groups of a caller and their
//! identification"): `CartesianOp`, an operation of a caller as an orthogonal matrix, with or
//! without time reversal; `CartesianOperationDescription`, its description; `CartesianGroup`, the
//! operations of a caller closed within a tolerance and made exact once when it is made, or the
//! Cartesian group of a setting, static data of the crate of which the class holds a reference;
//! and `CartesianIdentified`, the point group of the catalogue that such a group is identified as.
//! Each holds the crate's value of its dimension and time reversal, and every answer is the
//! crate's.

use std::any::Any;
use std::ops::Deref;

use pyo3::basic::CompareOp;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    CartesianGroup as Group, CartesianIdentified as CrateIdentified, CartesianOp as Op,
    CartesianOperationDescription as Description, Magnetic, MagneticTensorProperty, NonMagnetic,
    PointGroupKey, SiteSymmetry as CrateSite, TensorProperty, Tolerance, Vector,
};

use crate::boundary::{
    GivenAs, Keyword, MatrixInput, Of, Place, Refusal, Result, Takes, VectorInput, dimension,
    dimension_of_list, instances, list, matrix_result, not_asked_of, object, reduced,
    time_reversal_of, tolerance_of, vector_result,
};
use crate::descriptions::optional_repr;
use crate::dimensions::{Pick, dimensional, with_dimension};
use crate::keys::Key;
use crate::operations::Reversal;
use crate::settings::{AnySetting, Setting};
use crate::sites::{OrbitEntry, SiteSymmetry, equal_or_not};
use crate::tensors::{TakesSpec, TensorForm};
use crate::vocabulary::Member;
use crate::vocabulary::members;

/// A Cartesian operation of the crate of every dimension and time reversal.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum AnyCartesianOp {
    One(Op<1>),
    Two(Op<2>),
    Three(Op<3>),
    MagneticOne(Op<1, Magnetic>),
    MagneticTwo(Op<2, Magnetic>),
    MagneticThree(Op<3, Magnetic>),
}

/// [`From`] and [`Pick`] of the Cartesian operations of the crate of each dimension and time
/// reversal.
macro_rules! of_kind {
    ($($v:ident: $ty:ty),* $(,)?) => {$(
        impl From<$ty> for AnyCartesianOp {
            fn from(op: $ty) -> Self {
                Self::$v(op)
            }
        }

        impl Pick<AnyCartesianOp> for $ty {
            fn pick(any: &AnyCartesianOp) -> Option<&Self> {
                match any {
                    AnyCartesianOp::$v(op) => Some(op),
                    _ => None,
                }
            }
        }
    )*};
}
of_kind!(
    One: Op<1>,
    Two: Op<2>,
    Three: Op<3>,
    MagneticOne: Op<1, Magnetic>,
    MagneticTwo: Op<2, Magnetic>,
    MagneticThree: Op<3, Magnetic>,
);

/// Calls `$f::<N, T>(op, $args)` with the operation of `$any` of its dimension `N` and time
/// reversal `T`.
macro_rules! with_op {
    ($any:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match $any {
            AnyCartesianOp::One(op) => $f::<1, NonMagnetic>(op, $($arg),*),
            AnyCartesianOp::Two(op) => $f::<2, NonMagnetic>(op, $($arg),*),
            AnyCartesianOp::Three(op) => $f::<3, NonMagnetic>(op, $($arg),*),
            AnyCartesianOp::MagneticOne(op) => $f::<1, Magnetic>(op, $($arg),*),
            AnyCartesianOp::MagneticTwo(op) => $f::<2, Magnetic>(op, $($arg),*),
            AnyCartesianOp::MagneticThree(op) => $f::<3, Magnetic>(op, $($arg),*),
        }
    };
}

/// Calls `$f::<N, T>($args)` for the dimension `$n`, 1, 2 or 3, checked before, and the time
/// reversal `Magnetic` where `$magnetic`, else `NonMagnetic`.
macro_rules! by_kind {
    ($n:expr, $magnetic:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match ($n, $magnetic) {
            (1, false) => $f::<1, NonMagnetic>($($arg),*),
            (2, false) => $f::<2, NonMagnetic>($($arg),*),
            (_, false) => $f::<3, NonMagnetic>($($arg),*),
            (1, true) => $f::<1, Magnetic>($($arg),*),
            (2, true) => $f::<2, Magnetic>($($arg),*),
            (_, true) => $f::<3, Magnetic>($($arg),*),
        }
    };
}

impl AnyCartesianOp {
    /// The dimension of the operation and whether it carries a time-reversal part.
    fn kind(&self) -> (usize, bool) {
        fn of<const N: usize, T: Reversal>(_: &Op<N, T>) -> (usize, bool) {
            (N, T::IS_MAGNETIC)
        }
        with_op!(self, of())
    }
}

/// The kind of a Cartesian operation, as a refusal names it.
fn kind_text(magnetic: bool) -> &'static str {
    if magnetic {
        "a Cartesian operation of a magnetic group"
    } else {
        "a Cartesian operation without time reversal"
    }
}

/// What a refusal of the length of an argument names as of the dimension of the operation.
const THE_OPERATION: &str = "the operation";

/// What a refusal of the length of an argument names as of the dimension of the group.
const THE_GROUP: &str = "the group";

/// The operation of the matrix that a caller gives, of the dimension `N` and the time reversal `T`.
fn made<const N: usize, T: Reversal>(
    matrix: MatrixInput<'_>,
    time_reversal: Option<bool>,
    operation: &'static str,
) -> Result<AnyCartesianOp>
where
    Op<N, T>: Into<AnyCartesianOp>,
{
    let m = matrix.matrix::<f64, N>(THE_OPERATION)?;
    Ok(Op::new(m, T::of_flag(time_reversal)).of(operation)?.into())
}

/// A point operation as an orthogonal matrix in Cartesian coordinates, such as an operation found
/// in a distorted crystal, with rounding errors.
///
/// The matrix acts on column vectors in a right-handed orthonormal frame, that of the caller. Any
/// finite matrix is accepted; whether it is orthogonal and a crystallographic operation is checked
/// where it is used, within the tolerance given there.
///
/// Parameters
/// ----------
/// matrix : array_like of float or int
///     A square matrix of 1, 2 or 3 rows. Its columns are the images of the axes.
/// time_reversal : bool, optional
///     For an operation of a magnetic group: whether it is combined with time reversal. Where it is
///     not given, the operation is one of a group without time reversal.
///
/// Raises
/// ------
/// NotFiniteError
///     For an entry that is not finite.
/// OverflowError
///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
/// ValueError
///     For a matrix that is not square of 1, 2 or 3 rows.
/// TypeError
///     For an entry that is no number, or a time reversal that is no `bool`.
///
/// See Also
/// --------
/// CartesianGroup : The group that a list of such operations makes.
/// SymOp : An operation in the basis of a lattice, exact.
/// Setting.cartesian_operations : The operations of a setting as such matrices.
///
/// Notes
/// -----
/// For annotations the class is generic over the type of the time reversal: ``CartesianOp[None]``
/// without it, ``CartesianOp[bool]`` with it.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#cartesian-axes-and-the-reciprocal-lattice>.
///
/// Examples
/// --------
/// A rotation by 120° about z, written to six decimals, and what it is:
///
/// >>> from symcrys import CartesianOp
/// >>> threefold = CartesianOp([[-0.5, -0.866025, 0],
/// ...                          [0.866025, -0.5, 0],
/// ...                          [0, 0, 1]])
/// >>> description = threefold.describe()
/// >>> str(description.kind), description.n, description.axis
/// ('rotation', 3, array([0., 0., 1.]))
///
/// The reflection in the plane normal to z, combined with time reversal as an operation of a
/// magnetic group:
///
/// >>> mirror = CartesianOp([[1, 0, 0], [0, 1, 0], [0, 0, -1]],
/// ...                      time_reversal=True)
/// >>> str(mirror.describe().kind), mirror.time_reversal()
/// ('reflection', True)
///
/// An operation in the plane has two rows, here the rotation by 90°:
///
/// >>> CartesianOp([[0, -1], [1, 0]]).describe().n
/// 4
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, generic)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct CartesianOp(pub(crate) AnyCartesianOp);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CartesianOp {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (matrix, *, time_reversal = None))]
    fn new(matrix: &Bound<'_, PyAny>, time_reversal: Option<&Bound<'_, PyAny>>) -> Result<Self> {
        const OPERATION: &str = "CartesianOp";
        let place = Place::argument(OPERATION, "matrix");
        let matrix = MatrixInput::read(matrix, place, Takes::Real)?;
        let n = dimension(matrix.len(), place, GivenAs::Rows)?;
        let time_reversal = time_reversal_of(time_reversal, OPERATION)?;
        by_kind!(
            n,
            time_reversal.is_some(),
            made(matrix, time_reversal, OPERATION)
        )
        .map(Self)
    }

    /// The matrix, an array of `float`.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The matrix as it was given, not made orthogonal.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.exact_operations : The operations of a group made exact.
    ///
    /// Examples
    /// --------
    /// The rotation by 90° about z carries x onto y, the first column of its matrix:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> fourfold = CartesianOp([[0, -1, 0], [1, 0, 0], [0, 0, 1]])
    /// >>> fourfold.matrix()
    /// array([[ 0., -1.,  0.],
    ///        [ 1.,  0.,  0.],
    ///        [ 0.,  0.,  1.]])
    /// >>> fourfold.matrix()[:, 0]
    /// array([0., 1., 0.])
    fn matrix<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize, T: Reversal>(
            op: &Op<N, T>,
            py: Python<'py>,
        ) -> Result<Bound<'py, PyAny>> {
            matrix_result(py, op.matrix())
        }
        with_op!(&self.0, of(py))
    }

    /// Whether an operation of a magnetic group is combined with time reversal; `None` for an
    /// operation of a group without time reversal.
    ///
    /// Returns
    /// -------
    /// bool or None
    ///     The value given to the constructor.
    ///
    /// See Also
    /// --------
    /// CartesianOp.has_time_reversal : The same as a `bool`, `False` where there is none.
    ///
    /// Examples
    /// --------
    /// The inversion combined with time reversal, −1′, an operation of antiferromagnetic Cr₂O₃:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> inversion = [[-1, 0, 0], [0, -1, 0], [0, 0, -1]]
    /// >>> CartesianOp(inversion, time_reversal=True).time_reversal()
    /// True
    ///
    /// The inversion as an operation of a crystal class:
    ///
    /// >>> CartesianOp(inversion).time_reversal() is None
    /// True
    fn time_reversal(&self) -> Option<bool> {
        fn of<const N: usize, T: Reversal>(op: &Op<N, T>) -> Option<bool> {
            op.time_reversal().flag()
        }
        with_op!(&self.0, of())
    }

    /// Whether the operation is combined with time reversal; `False` for an operation of a group
    /// without time reversal.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for an operation combined with time reversal.
    ///
    /// See Also
    /// --------
    /// CartesianOp.time_reversal : The same, but `None` for a group without time reversal.
    ///
    /// Examples
    /// --------
    /// A twofold rotation about z, without and with time reversal:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> twofold = [[-1, 0, 0], [0, -1, 0], [0, 0, 1]]
    /// >>> CartesianOp(twofold).has_time_reversal()
    /// False
    /// >>> CartesianOp(twofold, time_reversal=True).has_time_reversal()
    /// True
    fn has_time_reversal(&self) -> bool {
        fn of<const N: usize, T: Reversal>(op: &Op<N, T>) -> bool {
            op.has_time_reversal()
        }
        with_op!(&self.0, of())
    }

    /// What the operation is, its kind, its number n, its axis and its sense, within a tolerance, a
    /// `CartesianOperationDescription`.
    ///
    /// Parameters
    /// ----------
    /// tolerance : float, optional
    ///     How far the matrix may lie from an orthogonal one and from a crystallographic operation,
    ///     above 0 and below √2/6 ≈ 0.236 (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`); 10⁻⁵
    ///     (`EPSILON`) where it is not given. That takes a matrix written to six decimals; one
    ///     written to three needs 10⁻², ten units of its last decimal.
    ///
    /// Returns
    /// -------
    /// CartesianOperationDescription
    ///     The kind, the number n, the axis as a unit vector and the sense.
    ///
    /// Raises
    /// ------
    /// NotOrthogonalError
    ///     For a matrix that is not orthogonal within the tolerance.
    /// NotCrystallographicError
    ///     For one that is no crystallographic operation within it, such as a fivefold rotation.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below √2/6.
    /// TypeError
    ///     For a tolerance that is no number.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.describe_operations : The descriptions of all operations of a group.
    /// SymOp.describe : The description of an operation in the basis of a lattice.
    ///
    /// Notes
    /// -----
    /// The matrix R counts as orthogonal where every entry of ``RᵀR`` − 1 is below the tolerance.
    /// It is taken for a crystallographic operation where its trace and its entries differ from
    /// those of that operation by less than the tolerance times the dimension.
    ///
    /// The axis, or the normal of a reflection, is a unit vector; of its two signs it has the one
    /// with which the first component that reaches the tolerance, in the order x, y, z, is
    /// positive.
    ///
    /// Examples
    /// --------
    /// The cyclic permutation of the axes, a threefold rotation about the body diagonal of a cube:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> threefold = CartesianOp([[0, 0, 1], [1, 0, 0], [0, 1, 0]])
    /// >>> description = threefold.describe()
    /// >>> str(description.kind), description.n, str(description.sense)
    /// ('rotation', 3, 'positive')
    /// >>> description.axis
    /// array([0.57735027, 0.57735027, 0.57735027])
    ///
    /// A rotation by 120° written to three decimals is not orthogonal within 10⁻⁵, where no
    /// tolerance is given. Within 10⁻² it is described:
    ///
    /// >>> rounded = CartesianOp([[-0.5, -0.866], [0.866, -0.5]])
    /// >>> rounded.describe(tolerance=1e-2).n
    /// 3
    #[pyo3(signature = (*, tolerance = Keyword::default()))]
    fn describe<'py>(&self, py: Python<'py>, tolerance: Keyword<'_>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CartesianOp.describe";
        fn of<'py, const N: usize, T: Reversal>(
            op: &Op<N, T>,
            py: Python<'py>,
            tolerance: Option<f64>,
        ) -> Result<Bound<'py, PyAny>>
        where
            Description<N>: Into<AnyDescription>,
        {
            let d = match tolerance {
                None => op.describe(),
                Some(t) => Tolerance::try_from(t).and_then(|t| op.describe_with(t)),
            };
            CartesianOperationDescription::result(py, d.of(OPERATION)?)
        }
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        with_op!(&self.0, of(py, tolerance))
    }

    /// The matrix and the time reversal, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let matrix = self.matrix(py)?.call_method0("tolist")?;
        Ok(match self.time_reversal() {
            None => format!("CartesianOp({})", matrix.repr()?),
            Some(t) => format!(
                "CartesianOp({}, time_reversal={})",
                matrix.repr()?,
                if t { "True" } else { "False" }
            ),
        })
    }

    /// The class, the matrix and the time reversal, which its constructor takes, by which `pickle`
    /// and `copy` make the operation again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        let matrix = this.matrix(py)?.call_method0("tolist")?;
        let keywords: Vec<(&str, Bound<'_, PyAny>)> = match this.time_reversal() {
            Some(t) => vec![("time_reversal", object(py, t)?)],
            None => vec![],
        };
        reduced(&slf.get_type(), vec![matrix], &keywords)
    }
}

impl CartesianOp {
    /// The object of an operation of a result.
    pub(crate) fn result(
        py: Python<'_>,
        op: impl Into<AnyCartesianOp>,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(op.into()))?.into_any())
    }

    /// The operations of a result as a `list`.
    pub(crate) fn list<'py, O: Copy + Into<AnyCartesianOp>>(
        py: Python<'py>,
        ops: &[O],
    ) -> Result<Bound<'py, PyAny>> {
        list(py, ops.iter().copied(), |op| Self::result(py, op))
    }
}

dimensional!(
    /// The crate's `CartesianOperationDescription` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq)]
    AnyDescription(Description)
);

/// What an operation in Cartesian coordinates is: its kind, its number n, its axis as a unit vector
/// and its sense.
///
/// Given by `CartesianOp.describe` and `CartesianGroup.describe_operations`.
///
/// See Also
/// --------
/// OperationDescription : The description in the basis of a lattice, with the axis as indices.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#operations>.
///
/// Examples
/// --------
/// A matrix from another program, the reflection that exchanges x and y. The axis is the normal of
/// the mirror plane:
///
/// >>> from symcrys import CartesianOp
/// >>> mirror = CartesianOp([[0, 1, 0], [1, 0, 0], [0, 0, 1]]).describe()
/// >>> str(mirror.kind), mirror.axis
/// ('reflection', array([ 0.70710678, -0.70710678,  0.        ]))
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct CartesianOperationDescription(AnyDescription);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CartesianOperationDescription {
    /// The kind of the operation, a member of `OperationKind`.
    ///
    /// Returns
    /// -------
    /// OperationKind
    ///     A rotation, a rotoinversion, a reflection, the inversion or the identity. The inversion
    ///     of the plane is a rotation, by 180°, that of the line a reflection.
    ///
    /// Examples
    /// --------
    /// The matrix −1 is the inversion in space, and in the plane the rotation by 180°:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> space = CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, -1]])
    /// >>> plane = CartesianOp([[-1, 0], [0, -1]])
    /// >>> str(space.describe().kind), str(plane.describe().kind)
    /// ('inversion', 'rotation')
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyDescription, |d| d.kind.object(py))
    }

    /// The n of a rotation n or a rotoinversion n̄; 2 for a reflection, which is the rotoinversion
    /// 2̄, and 1 for the identity and the inversion.
    ///
    /// Returns
    /// -------
    /// int
    ///     1, 2, 3, 4 or 6.
    ///
    /// Examples
    /// --------
    /// The rotation by 90° about z, and its product with the inversion, the rotoinversion 4̄:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> fourfold = CartesianOp([[0, -1, 0], [1, 0, 0], [0, 0, 1]])
    /// >>> inverted = CartesianOp([[0, 1, 0], [-1, 0, 0], [0, 0, -1]])
    /// >>> for op in (fourfold, inverted):
    /// ...     print(op.describe().n, op.describe().kind)
    /// 4 rotation
    /// 4 rotoinversion
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyDescription, |d| d.n)
    }

    /// The axis of a rotation or a rotoinversion, or the normal of a reflection, as a unit vector,
    /// an array; `None` for the identity, the inversion and a rotation of the plane.
    ///
    /// Returns
    /// -------
    /// ndarray of float or None
    ///     The unit vector. Of its two signs it has the one with which the first component that
    ///     reaches the tolerance, in the order x, y, z, is positive.
    ///
    /// See Also
    /// --------
    /// CartesianOperationDescription.sense : The sense of the rotation about this axis.
    ///
    /// Examples
    /// --------
    /// The rotation by 180° that exchanges x and y has its axis between them:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> twofold = CartesianOp([[0, 1, 0], [1, 0, 0], [0, 0, -1]])
    /// >>> twofold.describe().axis
    /// array([0.70710678, 0.70710678, 0.        ])
    ///
    /// A rotation of the plane has none:
    ///
    /// >>> CartesianOp([[0, -1], [1, 0]]).describe().axis is None
    /// True
    #[getter]
    fn axis<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyDescription, |d| d
            .axis
            .map(|a| vector_result(py, &a))
            .transpose())
    }

    /// The sense of a rotation or a rotoinversion with n = 3, 4 or 6, a member of `Sense`, which
    /// refers to the sign of `axis`, in the plane the positive one turning x towards y; `None` for
    /// the others.
    ///
    /// Returns
    /// -------
    /// Sense or None
    ///     The sense; of a rotoinversion it is that of its rotation.
    ///
    /// Examples
    /// --------
    /// Two rotations by 90° in the plane, x towards y and y towards x:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> CartesianOp([[0, -1], [1, 0]]).describe().sense
    /// <Sense.Plus: 'positive'>
    /// >>> CartesianOp([[0, 1], [-1, 0]]).describe().sense
    /// <Sense.Minus: 'negative'>
    ///
    /// A rotation by 180° has no sense:
    ///
    /// >>> CartesianOp([[-1, 0], [0, -1]]).describe().sense is None
    /// True
    #[getter]
    fn sense<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyDescription, |d| d
            .sense
            .map(|s| s.object(py))
            .transpose())
    }

    /// Whether the operation is combined with time reversal; `False` for an operation of a group
    /// without time reversal.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for an operation combined with time reversal.
    ///
    /// Examples
    /// --------
    /// The twofold rotation about z combined with time reversal, 2′:
    ///
    /// >>> from symcrys import CartesianOp
    /// >>> twofold = [[-1, 0, 0], [0, -1, 0], [0, 0, 1]]
    /// >>> op = CartesianOp(twofold, time_reversal=True)
    /// >>> op.describe().has_time_reversal
    /// True
    #[getter]
    fn has_time_reversal(&self) -> bool {
        with_dimension!(&self.0, AnyDescription, |d| d.has_time_reversal)
    }

    /// The value itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The value itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The fields, as the crate holds them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "CartesianOperationDescription(kind={}, n={}, axis={}, sense={}, \
             has_time_reversal={})",
            self.kind(py)?.repr()?,
            self.n(),
            optional_repr(self.axis(py)?)?,
            optional_repr(self.sense(py)?)?,
            if self.has_time_reversal() {
                "True"
            } else {
                "False"
            }
        ))
    }
}

impl CartesianOperationDescription {
    /// The object of a description of a result.
    fn result(py: Python<'_>, description: impl Into<AnyDescription>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(description.into()))?.into_any())
    }
}

/// A Cartesian group the class holds: one a caller made, or that of a setting, static data of the
/// crate.
pub(crate) enum Held<G: 'static> {
    Made(G),
    Static(&'static G),
}

impl<G> Deref for Held<G> {
    type Target = G;

    fn deref(&self) -> &G {
        match self {
            Self::Made(g) => g,
            Self::Static(g) => g,
        }
    }
}

/// A Cartesian group of every dimension and time reversal.
pub(crate) enum AnyGroup {
    One(Held<Group<1>>),
    Two(Held<Group<2>>),
    Three(Held<Group<3>>),
    MagneticOne(Held<Group<1, Magnetic>>),
    MagneticTwo(Held<Group<2, Magnetic>>),
    MagneticThree(Held<Group<3, Magnetic>>),
}

/// [`From`] of the groups of each dimension and time reversal, made or static.
macro_rules! of_group {
    ($($v:ident: $n:literal, $t:ty),* $(,)?) => {$(
        impl From<Group<$n, $t>> for AnyGroup {
            fn from(group: Group<$n, $t>) -> Self {
                Self::$v(Held::Made(group))
            }
        }

        impl From<&'static Group<$n, $t>> for AnyGroup {
            fn from(group: &'static Group<$n, $t>) -> Self {
                Self::$v(Held::Static(group))
            }
        }
    )*};
}
of_group!(
    One: 1, NonMagnetic,
    Two: 2, NonMagnetic,
    Three: 3, NonMagnetic,
    MagneticOne: 1, Magnetic,
    MagneticTwo: 2, Magnetic,
    MagneticThree: 3, Magnetic,
);

/// Calls `$f::<N, T>(group, $args)` with the group of `$any` of its dimension `N` and time
/// reversal `T`.
macro_rules! with_group {
    ($any:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match $any {
            AnyGroup::One(g) => $f::<1, NonMagnetic>(g, $($arg),*),
            AnyGroup::Two(g) => $f::<2, NonMagnetic>(g, $($arg),*),
            AnyGroup::Three(g) => $f::<3, NonMagnetic>(g, $($arg),*),
            AnyGroup::MagneticOne(g) => $f::<1, Magnetic>(g, $($arg),*),
            AnyGroup::MagneticTwo(g) => $f::<2, Magnetic>(g, $($arg),*),
            AnyGroup::MagneticThree(g) => $f::<3, Magnetic>(g, $($arg),*),
        }
    };
}

/// The identification of the Cartesian groups of the dimension `N` with the time reversal of this
/// type, and of the site-symmetry groups of their directions, as a point group of the catalogue:
/// of a group without time reversal a point group of its dimension, of a group with time reversal
/// a magnetic point group, of space only.
pub(crate) trait Identifies<const N: usize>:
    Reversal + Send + Sync + Sized + 'static
{
    /// The point group of `group`, an object of `CartesianIdentified`, or `None` for a group that
    /// is no crystallographic point group.
    fn point_group<'py>(
        group: &Group<N, Self>,
        py: Python<'py>,
        operation: &'static str,
    ) -> Result<Option<Bound<'py, PyAny>>>;

    /// The point group of the site-symmetry group of a Cartesian direction, as `point_group`.
    fn site_point_group<'py>(
        site: &CrateSite<Vector<f64, N>, Op<N, Self>>,
        py: Python<'py>,
        operation: &'static str,
    ) -> Result<Option<Bound<'py, PyAny>>>;
}

/// [`Identifies`] of the time reversal `$t` in the dimension `$n`, of which the crate has point
/// groups.
macro_rules! identifies {
    ($($t:ty: $n:literal),*) => {$(
        impl Identifies<$n> for $t {
            fn point_group<'py>(
                group: &Group<$n, $t>,
                py: Python<'py>,
                _: &'static str,
            ) -> Result<Option<Bound<'py, PyAny>>> {
                group.point_group().map(|i| CartesianIdentified::result(py, i)).transpose()
            }

            fn site_point_group<'py>(
                site: &CrateSite<Vector<f64, $n>, Op<$n, $t>>,
                py: Python<'py>,
                operation: &'static str,
            ) -> Result<Option<Bound<'py, PyAny>>> {
                site.point_group()
                    .of(operation)?
                    .map(|i| CartesianIdentified::result(py, i))
                    .transpose()
            }
        }
    )*};
}
identifies!(NonMagnetic: 1, NonMagnetic: 2, NonMagnetic: 3, Magnetic: 3);

/// The groups of which the crate identifies those of space only, as magnetic point groups.
const WITH_TIME_REVERSAL: &str = "groups with time reversal";

/// [`Identifies`] of the groups with time reversal in the dimension `$n`, of which the crate has
/// no magnetic point groups: a `ValueError` (decision 17).
macro_rules! not_identified {
    ($($n:literal),*) => {$(
        impl Identifies<$n> for Magnetic {
            fn point_group<'py>(
                _: &Group<$n, Magnetic>,
                _: Python<'py>,
                operation: &'static str,
            ) -> Result<Option<Bound<'py, PyAny>>> {
                Err(not_asked_of(operation, WITH_TIME_REVERSAL, &[3], $n))
            }

            fn site_point_group<'py>(
                _: &CrateSite<Vector<f64, $n>, Op<$n, Magnetic>>,
                _: Python<'py>,
                operation: &'static str,
            ) -> Result<Option<Bound<'py, PyAny>>> {
                Err(not_asked_of(operation, WITH_TIME_REVERSAL, &[3], $n))
            }
        }
    )*};
}
not_identified!(1, 2);

/// The tensors of the Cartesian groups of the dimension `N` with the time reversal of this type:
/// of space, the property tensors of a group without time reversal and of a magnetic one; in
/// another dimension a `ValueError`, as property tensors are of space (decision 17).
pub(crate) trait GroupTensors<const N: usize>: Reversal + Sized {
    /// `tensor_form(spec)` of `group`.
    fn tensor_form<'py>(
        group: &Group<N, Self>,
        py: Python<'py>,
        spec: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>>;

    /// `allows_property(property)` of `group`.
    fn allows_property(group: &Group<N, Self>, property: &Bound<'_, PyAny>) -> Result<bool>;

    /// `allowed_properties()` of `group`.
    fn allowed_properties<'py>(
        group: &Group<N, Self>,
        py: Python<'py>,
    ) -> Result<Bound<'py, PyAny>>;
}

/// The operations of the tensors of a `CartesianGroup`, as the caller called them.
const TENSOR_FORM: &str = "CartesianGroup.tensor_form";
const ALLOWS_PROPERTY: &str = "CartesianGroup.allows_property";
const ALLOWED_PROPERTIES: &str = "CartesianGroup.allowed_properties";

/// [`GroupTensors`] of the groups of space without and with time reversal, each with the
/// enumeration `$property` of its properties.
macro_rules! group_tensors {
    ($($t:ty: $property:ty),*) => {$(
        impl GroupTensors<3> for $t {
            fn tensor_form<'py>(
                group: &Group<3, $t>,
                py: Python<'py>,
                spec: &Bound<'_, PyAny>,
            ) -> Result<Bound<'py, PyAny>> {
                let spec = <$t as TakesSpec>::spec_of(spec, Place::argument(TENSOR_FORM, "spec"))?;
                TensorForm::of_group(py, group.tensor_form(spec).of(TENSOR_FORM)?)
            }

            fn allows_property(
                group: &Group<3, $t>,
                property: &Bound<'_, PyAny>,
            ) -> Result<bool> {
                let place = Place::argument(ALLOWS_PROPERTY, "property");
                Ok(group.allows_property(<$property>::from_py(property, place)?))
            }

            fn allowed_properties<'py>(
                group: &Group<3, $t>,
                py: Python<'py>,
            ) -> Result<Bound<'py, PyAny>> {
                members(py, group.allowed_properties())
            }
        }
    )*};
}
group_tensors!(NonMagnetic: TensorProperty, Magnetic: MagneticTensorProperty);

/// [`GroupTensors`] of the groups of the line and of the plane, which have no property tensors:
/// a `ValueError` (decision 17).
macro_rules! no_group_tensors {
    ($($t:ty: $n:literal),*) => {$(
        impl GroupTensors<$n> for $t {
            fn tensor_form<'py>(
                _: &Group<$n, $t>,
                _: Python<'py>,
                _: &Bound<'_, PyAny>,
            ) -> Result<Bound<'py, PyAny>> {
                Err(not_asked_of(TENSOR_FORM, "groups", &[3], $n))
            }

            fn allows_property(_: &Group<$n, $t>, _: &Bound<'_, PyAny>) -> Result<bool> {
                Err(not_asked_of(ALLOWS_PROPERTY, "groups", &[3], $n))
            }

            fn allowed_properties<'py>(
                _: &Group<$n, $t>,
                _: Python<'py>,
            ) -> Result<Bound<'py, PyAny>> {
                Err(not_asked_of(ALLOWED_PROPERTIES, "groups", &[3], $n))
            }
        }
    )*};
}
no_group_tensors!(
    NonMagnetic: 1,
    NonMagnetic: 2,
    Magnetic: 1,
    Magnetic: 2
);

/// A point group made from Cartesian matrices of its operations, such as those found in a distorted
/// crystal, with rounding errors.
///
/// When it is made, the group is closed within a tolerance, and its operations are replaced by
/// those of the nearest exact group (`exact_operations`), by which every question is answered. It
/// is a crystallographic point group in any orientation, or a group with fivefold axes and no
/// mirror plane normal to them, such as an icosahedral group.
///
/// Parameters
/// ----------
/// operations : sequence of CartesianOp
///     Operations of one dimension, one or more, all without or all with time reversal: all
///     operations of the group, or some that generate it.
/// tolerance : float, optional
///     The difference of an entry below which two matrices are the same operation, above 0 and
///     below √2/6 ≈ 0.236 (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`); 10⁻⁵ (`EPSILON`) where
///     it is not given. That takes matrices written to six decimals in every orientation; those
///     written to three need 10⁻². For the operations of a distorted crystal it lies above the
///     largest entry of ``|MᵀM − 1|`` over the matrices M given. Six times the largest deviation of
///     the conventional cell is enough, on hexagonal axes for a rhombohedral lattice and for a
///     monoclinic angle of at most 135°: the relative difference of two edges that are equal in the
///     ideal crystal, or the deviation of an angle from its ideal value, in radians, which gives
///     0.053 for half a degree. Where a single edge or angle deviates, less than half of that is.
///
/// Raises
/// ------
/// NotOrthogonalError
///     For a matrix that is not orthogonal within the tolerance.
/// NotCrystallographicOrderError
///     For an operation, given or generated, whose rotation part has an order other than 1 to 6: a
///     rotation by 360°/7, the rotoinversion 8̄, or a fivefold rotation combined with the
///     reflection in the plane normal to it.
/// OrderExceededError
///     For a group of more than 240 elements, as matrices with errors too large for the tolerance
///     or a rotation by a very small angle generate it.
/// NoGroupWithinError
///     Where no exact group lies near the operations.
/// InvalidToleranceError
///     For a tolerance that is not above 0 and below √2/6.
/// ValueError
///     For an empty list, which gives no dimension, or for operations of different dimensions.
/// TypeError
///     For a value that is no sequence of `CartesianOp`, for operations both without and with time
///     reversal, or for a tolerance that is no number.
///
/// See Also
/// --------
/// AffineGroup : A group with translations, in the basis of its lattice.
/// Setting.cartesian_group : The group of a setting, whose operations are exact.
///
/// Notes
/// -----
/// The errors of the entries add up in the products by which the group is checked, so that a
/// tolerance of one unit of the last decimal is often too small. Ten units leave room for them.
///
/// Where the list holds every operation of the group once, the elements (`exact_operations`) keep
/// its order, and so do the indices of a site symmetry or an orbit. Otherwise the identity comes
/// first, then the operations of the list, each that is new followed by the products that it adds.
///
/// The rotation part of an improper operation is its product with the inversion; a reflection of
/// the plane counts as order 2.
///
/// Two groups are not compared: ``==`` is true for the same object only. For annotations the class
/// is generic over the type of the time reversal: ``CartesianGroup[None]`` without it,
/// ``CartesianGroup[bool]`` with it.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tolerances>.
///
/// Examples
/// --------
/// A threefold rotation about z and a twofold rotation about x, written to six decimals. They
/// generate six operations, those of the crystal class ``32`` with its axes as in the setting
/// ``321``:
///
/// >>> from symcrys import CartesianGroup, CartesianOp
/// >>> threefold = CartesianOp([[-0.5, -0.866025, 0],
/// ...                          [0.866025, -0.5, 0],
/// ...                          [0, 0, 1]])
/// >>> twofold = CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]])
/// >>> group = CartesianGroup([threefold, twofold])
/// >>> len(group.exact_operations())
/// 6
/// >>> found = group.point_group()
/// >>> str(found.key()), found.setting().symbol()
/// ('32', '321')
///
/// A distorted crystal: two edges at a right angle, 4.00 and 4.02 Å long, which a rotation by 90°
/// exchanges. In Cartesian coordinates the matrix is not quite orthogonal, and is refused within
/// 10⁻⁵. A tolerance somewhat above twice the relative difference of the edges, 0.01, takes it for
/// the fourfold rotation, and the group tells how far its entries are from it:
///
/// >>> a, b = 4.00, 4.02
/// >>> found = CartesianOp([[0, -a / b, 0], [b / a, 0, 0], [0, 0, 1]])
/// >>> group = CartesianGroup([found], tolerance=0.02)
/// >>> str(group.point_group().key()), round(group.max_deviation(), 4)
/// ('4', 0.005)
///
/// The magnetic point group of antiferromagnetic Cr₂O₃, from the same two rotations without time
/// reversal and the inversion combined with it. It allows the linear magnetoelectric effect:
///
/// >>> rotations = [threefold.matrix(), twofold.matrix()]
/// >>> operations = [CartesianOp(m, time_reversal=False) for m in rotations]
/// >>> inversion = [[-1, 0, 0], [0, -1, 0], [0, 0, -1]]
/// >>> operations.append(CartesianOp(inversion, time_reversal=True))
/// >>> magnetic = CartesianGroup(operations)
/// >>> str(magnetic.point_group().key())
/// "-3'm'"
/// >>> [str(p) for p in magnetic.allowed_properties()]
/// ['magnetoelectric']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct CartesianGroup {
    group: AnyGroup,
}

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CartesianGroup {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (operations, *, tolerance = Keyword::default()))]
    fn new(operations: &Bound<'_, PyAny>, tolerance: Keyword<'_>) -> Result<Self> {
        const OPERATION: &str = "CartesianGroup";
        fn of<const N: usize, T: Reversal>(
            ops: &[AnyCartesianOp],
            tolerance: Option<f64>,
        ) -> Result<AnyGroup>
        where
            Op<N, T>: Pick<AnyCartesianOp>,
            Group<N, T>: Into<AnyGroup>,
        {
            let ops: Vec<Op<N, T>> = ops
                .iter()
                .map(|op| {
                    *<Op<N, T>>::pick(op).expect("the kind of every operation is checked before")
                })
                .collect();
            let group = match tolerance {
                None => Group::new(&ops),
                Some(t) => Tolerance::try_from(t).and_then(|t| Group::new_with(&ops, t)),
            };
            Ok(group.of(OPERATION)?.into())
        }
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let place = Place::argument(OPERATION, "operations");
        let ops = instances::<CartesianOp, _>(operations, place, "CartesianOp", |op| op.0)?;
        let n = dimension_of_list(ops.iter().map(|op| op.kind().0), place)?;
        let magnetic = ops[0].kind().1;
        if let Some(i) = ops.iter().position(|op| op.kind().1 != magnetic) {
            return Err(Refusal::Type(format!(
                "{OPERATION}: {} is {}, where {} is {}: pass operations all without or all with \
                 time reversal",
                place.entry(i),
                kind_text(!magnetic),
                place.entry(0),
                kind_text(magnetic)
            )));
        }
        Ok(Self {
            group: by_kind!(n, magnetic, of(&ops, tolerance))?,
        })
    }

    /// The operations from which the group was made, as they were given; for the group of a setting
    /// its Cartesian operations.
    ///
    /// Returns
    /// -------
    /// list of CartesianOp
    ///     The list of the constructor, in its order, with the entries as they were given.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.exact_operations : All operations of the group, made exact.
    ///
    /// Examples
    /// --------
    /// A list of one generator stays as it is, while the group has four operations:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> group = CartesianGroup([CartesianOp([[0, -1], [1, 0]])])
    /// >>> len(group.operations()), len(group.exact_operations())
    /// (1, 4)
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize, T: Reversal>(
            g: &Group<N, T>,
            py: Python<'py>,
        ) -> Result<Bound<'py, PyAny>>
        where
            Op<N, T>: Into<AnyCartesianOp>,
        {
            CartesianOp::list(py, g.operations())
        }
        with_group!(&self.group, of(py))
    }

    /// The operations of the exact group, to which the indices of a site symmetry or an orbit
    /// refer.
    ///
    /// They stand in the order of the list from which the group was made where that is the whole
    /// group. Otherwise the identity comes first, then the operations of the list, each that is new
    /// followed by the products that it adds.
    ///
    /// Returns
    /// -------
    /// list of CartesianOp
    ///     The operations, orthogonal and closed under products to rounding.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.max_deviation : How far the operations given lie from them.
    ///
    /// Examples
    /// --------
    /// A threefold rotation written to three decimals. In the exact group 0.866 has become √3/2:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> threefold = CartesianOp([[-0.5, -0.866], [0.866, -0.5]])
    /// >>> group = CartesianGroup([threefold], tolerance=1e-2)
    /// >>> for op in group.exact_operations():
    /// ...     print(op.matrix())
    /// [[1. 0.]
    ///  [0. 1.]]
    /// [[-0.5       -0.8660254]
    ///  [ 0.8660254 -0.5      ]]
    /// [[-0.5        0.8660254]
    ///  [-0.8660254 -0.5      ]]
    fn exact_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize, T: Reversal>(
            g: &Group<N, T>,
            py: Python<'py>,
        ) -> Result<Bound<'py, PyAny>>
        where
            Op<N, T>: Into<AnyCartesianOp>,
        {
            CartesianOp::list(py, g.exact_operations())
        }
        with_group!(&self.group, of(py))
    }

    /// The largest difference between an entry of an operation as it was given and as it is in the
    /// exact group.
    ///
    /// Where the list does not hold the whole group, the products of its operations count as well.
    ///
    /// Returns
    /// -------
    /// float
    ///     The difference: for the operations of a distorted crystal a measure of the distortion,
    ///     for rounded matrices of the size of the rounding.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.operator_deviation : The largest deviation of a direction.
    ///
    /// Examples
    /// --------
    /// The operation that exchanges two edges of 4.00 and 4.02 Å of a slightly distorted tetragonal
    /// crystal, whose lengths differ by half a percent:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> a, b = 4.00, 4.02
    /// >>> found = CartesianOp([[0, -a / b, 0], [b / a, 0, 0], [0, 0, 1]])
    /// >>> group = CartesianGroup([found], tolerance=0.02)
    /// >>> round(group.max_deviation(), 4)
    /// 0.005
    fn max_deviation(&self) -> f64 {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> f64 {
            g.max_deviation()
        }
        with_group!(&self.group, of())
    }

    /// The largest distance between the images of a unit vector under an operation as it was given
    /// and as it is in the exact group.
    ///
    /// It is the least tolerance for directions that the group accepts (`site_symmetry`).
    ///
    /// Returns
    /// -------
    /// float
    ///     The distance, 0 for exact matrices up to rounding.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.max_deviation : The largest difference of an entry.
    ///
    /// Examples
    /// --------
    /// A threefold rotation written to three decimals, 0.866 for √3/2. The deviation is above 10⁻⁵,
    /// so that the group needs a tolerance for a direction:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> threefold = CartesianOp([[-0.5, -0.866, 0],
    /// ...                          [0.866, -0.5, 0],
    /// ...                          [0, 0, 1]])
    /// >>> group = CartesianGroup([threefold], tolerance=1e-2)
    /// >>> print(f"{group.operator_deviation():.1e}")
    /// 2.5e-05
    /// >>> axis = group.site_symmetry([0, 0, 1], tolerance=1e-3)
    /// >>> len(axis.operations)
    /// 3
    fn operator_deviation(&self) -> f64 {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> f64 {
            g.operator_deviation()
        }
        with_group!(&self.group, of())
    }

    /// The tolerance within which the group was made: the one given to the constructor, and 10⁻⁵
    /// (`symcrys.EPSILON`) where none was given and for the group of a setting.
    ///
    /// Made again from its `operations` within it, the group is the same.
    ///
    /// Returns
    /// -------
    /// float
    ///     The tolerance for the entries of the operations, not that for directions.
    ///
    /// Examples
    /// --------
    /// A group of matrices written to three decimals, and that of a crystal class:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> threefold = CartesianOp([[-0.5, -0.866], [0.866, -0.5]])
    /// >>> CartesianGroup([threefold], tolerance=1e-2).tolerance()
    /// 0.01
    /// >>> group = CrystalClass("32").standard_setting().cartesian_group()
    /// >>> group.tolerance()
    /// 1e-05
    fn tolerance(&self) -> f64 {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> f64 {
            g.tolerance().value()
        }
        with_group!(&self.group, of())
    }

    /// What each operation from which the group was made is, in its order: the kind, the number n,
    /// the axis and the sense of its exact operation, a `CartesianOperationDescription`.
    ///
    /// Returns
    /// -------
    /// list of CartesianOperationDescription
    ///     One description for each of `operations`, not for the operations that they generate. The
    ///     first component of an axis that reaches the tolerance of the group is positive.
    ///
    /// Raises
    /// ------
    /// NotCrystallographicError
    ///     For a fivefold rotation, or one combined with the inversion, among the operations given.
    ///
    /// See Also
    /// --------
    /// CartesianOp.describe : The description of one operation, by itself.
    ///
    /// Examples
    /// --------
    /// Matrices from another program, written to six decimals: a rotation by 120° about z and a
    /// reflection:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> group = CartesianGroup([
    /// ...     CartesianOp([[-0.5, -0.866025, 0],
    /// ...                  [0.866025, -0.5, 0],
    /// ...                  [0, 0, 1]]),
    /// ...     CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, 1]]),
    /// ... ])
    /// >>> for d in group.describe_operations():
    /// ...     print(d.kind, d.n, d.axis.round(3))
    /// rotation 3 [0. 0. 1.]
    /// reflection 2 [1. 0. 0.]
    fn describe_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CartesianGroup.describe_operations";
        fn of<'py, const N: usize, T: Reversal>(
            g: &Group<N, T>,
            py: Python<'py>,
        ) -> Result<Bound<'py, PyAny>>
        where
            Description<N>: Into<AnyDescription>,
        {
            let descriptions = g.describe_operations().of(OPERATION)?;
            list(py, descriptions, |d| {
                CartesianOperationDescription::result(py, d)
            })
        }
        with_group!(&self.group, of(py))
    }

    /// Whether the group contains the inversion without time reversal; the inversion of the plane
    /// is the rotation 2, that of a line the reflection.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a centrosymmetric group.
    ///
    /// Examples
    /// --------
    /// The inversion of a crystal class, and the inversion combined with time reversal, −1′, which
    /// does not count:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> inversion = [[-1, 0, 0], [0, -1, 0], [0, 0, -1]]
    /// >>> CartesianGroup([CartesianOp(inversion)]).is_centrosymmetric()
    /// True
    /// >>> combined = CartesianOp(inversion, time_reversal=True)
    /// >>> CartesianGroup([combined]).is_centrosymmetric()
    /// False
    fn is_centrosymmetric(&self) -> bool {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> bool {
            g.is_centrosymmetric()
        }
        with_group!(&self.group, of())
    }

    /// Whether the group is polar: whether there is a direction that every operation leaves
    /// unchanged, along which a crystal can have a spontaneous electric polarization.
    ///
    /// Time reversal plays no role, as it changes no direction.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a polar group.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.tensor_form : Where a polarization can lie, as the form of a polar vector.
    ///
    /// Examples
    /// --------
    /// A fourfold rotation about z and the reflection normal to x, the symmetry of tetragonal
    /// BaTiO₃, leave the direction z unchanged:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> fourfold = CartesianOp([[0, -1, 0], [1, 0, 0], [0, 0, 1]])
    /// >>> mirror = CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, 1]])
    /// >>> CartesianGroup([fourfold, mirror]).is_polar()
    /// True
    ///
    /// With a twofold rotation about x in place of the reflection, no direction is left:
    ///
    /// >>> twofold = CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]])
    /// >>> CartesianGroup([fourfold, twofold]).is_polar()
    /// False
    fn is_polar(&self) -> bool {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> bool {
            g.is_polar()
        }
        with_group!(&self.group, of())
    }

    /// Whether the group contains rotations only, so that its crystals can occur in a right- and a
    /// left-handed form. Time reversal plays no role.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a group of rotations.
    ///
    /// Examples
    /// --------
    /// A threefold rotation about z and a twofold rotation about x, the point group of quartz,
    /// which has right- and left-handed crystals:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> threefold = CartesianOp([[-0.5, -0.866025, 0],
    /// ...                          [0.866025, -0.5, 0],
    /// ...                          [0, 0, 1]])
    /// >>> twofold = CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]])
    /// >>> CartesianGroup([threefold, twofold]).is_enantiomorphic()
    /// True
    ///
    /// A mirror plane excludes them:
    ///
    /// >>> mirror = CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, 1]])
    /// >>> CartesianGroup([threefold, mirror]).is_enantiomorphic()
    /// False
    fn is_enantiomorphic(&self) -> bool {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> bool {
            g.is_enantiomorphic()
        }
        with_group!(&self.group, of())
    }

    /// The point group, with its setting and its orientation, a `CartesianIdentified`; `None` for a
    /// group with fivefold rotations.
    ///
    /// A group of operations without time reversal is a crystal class, a plane point group or a
    /// point group of the line. One with it is a magnetic point group, of space only, a white one
    /// where no operation is combined with time reversal.
    ///
    /// Returns
    /// -------
    /// CartesianIdentified or None
    ///     The point group and how it lies in the frame of the operations.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a group with time reversal of the plane or of a line: the package has no magnetic
    ///     point groups of them.
    ///
    /// See Also
    /// --------
    /// AffineGroup.point_group : The point group of operations in the basis of a lattice.
    ///
    /// Examples
    /// --------
    /// A rotation by 90° about z and the reflection normal to x generate the crystal class of
    /// tetragonal BaTiO₃:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> fourfold = [[0, -1, 0], [1, 0, 0], [0, 0, 1]]
    /// >>> mirror = [[-1, 0, 0], [0, 1, 0], [0, 0, 1]]
    /// >>> group = CartesianGroup([CartesianOp(fourfold), CartesianOp(mirror)])
    /// >>> group.point_group().key()
    /// <CrystalClass.FourMm: '4mm'>
    ///
    /// The same matrices as operations of a magnetic group, the reflection combined with time
    /// reversal. This group allows a magnetization along z:
    ///
    /// >>> group = CartesianGroup([
    /// ...     CartesianOp(fourfold, time_reversal=False),
    /// ...     CartesianOp(mirror, time_reversal=True),
    /// ... ])
    /// >>> group.point_group().key()
    /// <MagneticPointGroup.FourMPMP: "4m'm'">
    ///
    /// A fivefold rotation makes a group, but no crystallographic point group:
    ///
    /// >>> from math import cos, pi, sin
    /// >>> c, s = cos(2 * pi / 5), sin(2 * pi / 5)
    /// >>> fivefold = CartesianGroup([CartesianOp([[c, -s], [s, c]])])
    /// >>> len(fivefold.exact_operations()), fivefold.point_group() is None
    /// (5, True)
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        const OPERATION: &str = "CartesianGroup.point_group";
        fn of<'py, const N: usize, T: Identifies<N>>(
            g: &Group<N, T>,
            py: Python<'py>,
        ) -> Result<Option<Bound<'py, PyAny>>> {
            T::point_group(g, py, OPERATION)
        }
        with_group!(&self.group, of(py))
    }

    /// The site symmetry of a direction in Cartesian coordinates, such as the normal of a surface:
    /// the operations of the group that leave it unchanged, within a tolerance.
    ///
    /// Parameters
    /// ----------
    /// direction : array_like of float or int
    ///     Any vector that is not zero, of the dimension of the group; its length plays no role.
    /// tolerance : float, optional
    ///     The distance of the unit vector of the direction from a rotation axis or a mirror plane
    ///     below which it lies on it, the sine of the angle between them, 0.001 for an angle of
    ///     about 0.06°. It is above 0 and below 1
    ///     (`symcrys.tolerances.DIRECTIONS_TOLERANCE_BOUND`), and not below `operator_deviation`;
    ///     10⁻⁵ (`EPSILON`) where it is not given. For a measured direction it lies above the sine
    ///     of the angle by which it can be wrong: 0.009 for half a degree.
    ///
    /// Returns
    /// -------
    /// SiteSymmetry
    ///     The unit vector on the axis or plane, the operations that leave it unchanged by their
    ///     indices in `exact_operations`, the group they form, and the multiplicity.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// NotFiniteError
    ///     For a component that is not finite.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1.
    /// ToleranceBelowDeviationError
    ///     For a tolerance below `operator_deviation`, by which the operations given move a
    ///     direction otherwise than the exact ones, also where the tolerance is not given and 10⁻⁵
    ///     is below it.
    /// OverflowError
    ///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a direction of another dimension or shape.
    /// TypeError
    ///     For a direction that is no array-like of numbers, or a tolerance that is no number.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.orbit : The equivalent directions.
    /// Setting.site_symmetry : The site symmetry of a lattice direction, exact.
    ///
    /// Notes
    /// -----
    /// The direction is set onto the axis or plane near it, of several onto the one that the most
    /// operations leave unchanged, and of equal ones onto the nearest; the site is the unit vector
    /// there. Do not pass the resulting `SiteSymmetry.site` again with this tolerance: it may lie
    /// near a further element and be moved once more.
    ///
    /// Time reversal changes no direction.
    ///
    /// Examples
    /// --------
    /// The normal of a surface, measured to about half a degree on a crystal of the class ``4mm``
    /// with its fourfold axis along z. Within 10⁻⁵, where no tolerance is given, the direction is a
    /// general one. Within 0.01 it is the fourfold axis, and the surface has the full symmetry of
    /// the class:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> group = CartesianGroup([
    /// ...     CartesianOp([[0, -1, 0], [1, 0, 0], [0, 0, 1]]),
    /// ...     CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, 1]]),
    /// ... ])
    /// >>> normal = [0.005, 0.002, 1]
    /// >>> group.site_symmetry(normal).multiplicity
    /// 8
    /// >>> site = group.site_symmetry(normal, tolerance=0.01)
    /// >>> str(site.point_group().key()), site.multiplicity, site.site
    /// ('4mm', 1, array([0., 0., 1.]))
    ///
    /// A direction between x and y lies on a mirror plane, and is one of four equivalent
    /// directions:
    ///
    /// >>> site = group.site_symmetry([1, 1, 0])
    /// >>> str(site.point_group().key()), site.multiplicity
    /// ('m', 4)
    #[pyo3(signature = (direction, *, tolerance = Keyword::default()))]
    fn site_symmetry<'py>(
        &self,
        py: Python<'py>,
        direction: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CartesianGroup.site_symmetry";
        fn of<'py, const N: usize, T: Identifies<N>>(
            g: &Group<N, T>,
            py: Python<'py>,
            direction: VectorInput<'_>,
            tolerance: Option<f64>,
        ) -> Result<Bound<'py, PyAny>>
        where
            Op<N, T>: Into<AnyCartesianOp>,
            CrateSite<Vector<f64, N>, Op<N, T>>: crate::sites::SiteData,
        {
            let v = direction.vector::<f64, N>(THE_GROUP)?;
            let site = match tolerance {
                None => g.site_symmetry(v),
                Some(t) => Tolerance::try_from(t).and_then(|t| g.site_symmetry_with(v, t)),
            };
            SiteSymmetry::result(py, site.of(OPERATION)?)
        }
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let direction = VectorInput::read(
            direction,
            Place::argument(OPERATION, "direction"),
            Takes::Real,
        )?;
        with_group!(&self.group, of(py, direction, tolerance))
    }

    /// The orbit of a direction in Cartesian coordinates: all directions that the group makes of
    /// it, as unit vectors, each with the operations that carry the direction onto it.
    ///
    /// Parameters
    /// ----------
    /// direction : array_like of float or int
    ///     Any vector that is not zero, of the dimension of the group, as `site_symmetry` takes it.
    /// tolerance : float, optional
    ///     The distance from a rotation axis or a mirror plane below which the direction is first
    ///     set onto it, above 0 and below 1, and not below `operator_deviation`, as in
    ///     `site_symmetry`; 10⁻⁵ (`EPSILON`) where it is not given.
    ///
    /// Returns
    /// -------
    /// list of OrbitEntry
    ///     The unit vectors, in the order in which `exact_operations` first reach them, so that the
    ///     direction given is the first where the identity is the first operation. The indices of
    ///     the operations are those of `exact_operations`.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// NotFiniteError
    ///     For a component that is not finite.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1.
    /// ToleranceBelowDeviationError
    ///     For a tolerance below `operator_deviation`, also where it is not given and 10⁻⁵ is below
    ///     it.
    /// OverflowError
    ///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a direction of another dimension or shape.
    /// TypeError
    ///     For a direction that is no array-like of numbers, or a tolerance that is no number.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.site_symmetry : The operations that leave the direction unchanged.
    ///
    /// Examples
    /// --------
    /// The directions equivalent to x in the crystal class ``32``, whose twofold axes lie at 120°
    /// to each other. The twofold axes are polar, so that −x is not among them:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> threefold = CartesianOp([[-0.5, -0.866025, 0],
    /// ...                          [0.866025, -0.5, 0],
    /// ...                          [0, 0, 1]])
    /// >>> twofold = CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]])
    /// >>> group = CartesianGroup([threefold, twofold])
    /// >>> for entry in group.orbit([1, 0, 0]):
    /// ...     print(*entry.image.round(3))
    /// 1.0 0.0 0.0
    /// -0.5 0.866 0.0
    /// -0.5 -0.866 0.0
    #[pyo3(signature = (direction, *, tolerance = Keyword::default()))]
    fn orbit<'py>(
        &self,
        py: Python<'py>,
        direction: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CartesianGroup.orbit";
        fn of<'py, const N: usize, T: Reversal>(
            g: &Group<N, T>,
            py: Python<'py>,
            direction: VectorInput<'_>,
            tolerance: Option<f64>,
        ) -> Result<Bound<'py, PyAny>> {
            let v = direction.vector::<f64, N>(THE_GROUP)?;
            let orbit = match tolerance {
                None => g.orbit(v),
                Some(t) => Tolerance::try_from(t).and_then(|t| g.orbit_with(v, t)),
            };
            OrbitEntry::list(py, orbit.of(OPERATION)?)
        }
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let direction = VectorInput::read(
            direction,
            Place::argument(OPERATION, "direction"),
            Takes::Real,
        )?;
        with_group!(&self.group, of(py, direction, tolerance))
    }

    /// The form of a property tensor under the group, in the frame of its operations, a
    /// `TensorForm`: which components vanish, and which depend on others.
    ///
    /// Parameters
    /// ----------
    /// spec : TensorSpec or MagneticTensorSpec
    ///     The kind of the tensor: a `TensorSpec` for a group without time reversal; for one with
    ///     it a `MagneticTensorSpec`, whose time-odd tensor changes sign under an operation
    ///     combined with time reversal. A named property gives its own, `TensorProperty.spec` and
    ///     `MagneticTensorProperty.spec`.
    ///
    /// Returns
    /// -------
    /// TensorForm
    ///     The independent components and how the others follow from them.
    ///
    /// Raises
    /// ------
    /// FormUnresolvedError
    ///     Where the operations deviate too much from the exact group to tell which components are
    ///     independent.
    /// ValueError
    ///     For a group of the plane or of a line.
    /// TypeError
    ///     For a specification of the other kind, or a value that is no specification.
    ///
    /// See Also
    /// --------
    /// Setting.tensor_form : The form under a point group in the frame of its setting.
    /// Tensor.rotated : A tensor of the form of a setting in another frame.
    ///
    /// Notes
    /// -----
    /// The entries of the form carry the rounding of the matrices from which the group was made.
    /// Matrices given to more digits, or computed, give a form to more digits.
    ///
    /// For a crystal slightly tilted in the frame, turn the form of its setting with
    /// `Tensor.rotated` instead: the one given here has large factors (`TensorForm.basis`).
    ///
    /// Examples
    /// --------
    /// Tetragonal BaTiO₃, class ``4mm``, mounted with its fourfold axis along x of the laboratory.
    /// In this frame the spontaneous polarization lies along x:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp, TensorProperty
    /// >>> group = CartesianGroup([
    /// ...     CartesianOp([[1, 0, 0], [0, 0, -1], [0, 1, 0]]),
    /// ...     CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, 1]]),
    /// ... ])
    /// >>> str(group.point_group().key())
    /// '4mm'
    /// >>> group.tensor_form(TensorProperty.Pyroelectric.spec()).basis()
    /// array([[1., 0., 0.]])
    ///
    /// A magnetic group: a twofold rotation about z combined with time reversal, 2′, reverses a
    /// magnetization along z and allows one in the plane of x and y:
    ///
    /// >>> from symcrys import MagneticTensorProperty
    /// >>> twofold = CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]],
    /// ...                       time_reversal=True)
    /// >>> magnetization = MagneticTensorProperty.Ferromagnetic.spec()
    /// >>> CartesianGroup([twofold]).tensor_form(magnetization).basis()
    /// array([[1., 0., 0.],
    ///        [0., 1., 0.]])
    fn tensor_form<'py>(
        &self,
        py: Python<'py>,
        spec: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize, T: GroupTensors<N>>(
            g: &Group<N, T>,
            py: Python<'py>,
            spec: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>> {
            T::tensor_form(g, py, spec)
        }
        with_group!(&self.group, of(py, spec))
    }

    /// Whether the group allows a tensor property: a tensor of its kind that is not zero.
    ///
    /// Parameters
    /// ----------
    /// property : TensorProperty or MagneticTensorProperty
    ///     A `TensorProperty` for a group without time reversal, a `MagneticTensorProperty` for one
    ///     with it.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` where the symmetry allows the property.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a group of the plane or of a line.
    /// TypeError
    ///     For a property of the other kind.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.allowed_properties : All properties that the group allows.
    /// CartesianGroup.tensor_form : The components of the tensor.
    ///
    /// Examples
    /// --------
    /// A crystal with a fourfold axis can have a spontaneous polarization along it, one with the
    /// inversion besides cannot:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp, TensorProperty
    /// >>> fourfold = CartesianOp([[0, -1, 0], [1, 0, 0], [0, 0, 1]])
    /// >>> inversion = CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, -1]])
    /// >>> polarization = TensorProperty.Pyroelectric
    /// >>> CartesianGroup([fourfold]).allows_property(polarization)
    /// True
    /// >>> group = CartesianGroup([fourfold, inversion])
    /// >>> group.allows_property(polarization)
    /// False
    fn allows_property(&self, property: &Bound<'_, PyAny>) -> Result<bool> {
        fn of<const N: usize, T: GroupTensors<N>>(
            g: &Group<N, T>,
            property: &Bound<'_, PyAny>,
        ) -> Result<bool> {
            T::allows_property(g, property)
        }
        with_group!(&self.group, of(property))
    }

    /// The tensor properties that the group allows, in the order of the members of `TensorProperty`
    /// or, for a group with time reversal, of `MagneticTensorProperty`.
    ///
    /// Returns
    /// -------
    /// list of TensorProperty or list of MagneticTensorProperty
    ///     The properties; the list may be empty.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a group of the plane or of a line.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.allows_property : Whether the group allows one of them.
    ///
    /// Examples
    /// --------
    /// A crystal with a threefold axis along z and twofold axes normal to it, such as quartz, is
    /// optically active and piezoelectric:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> threefold = [[-0.5, -0.866025, 0], [0.866025, -0.5, 0], [0, 0, 1]]
    /// >>> twofold = [[1, 0, 0], [0, -1, 0], [0, 0, -1]]
    /// >>> quartz = CartesianGroup([
    /// ...     CartesianOp(threefold), CartesianOp(twofold)
    /// ... ])
    /// >>> [str(p) for p in quartz.allowed_properties()]
    /// ['gyrotropic', 'piezoelectric']
    ///
    /// The same rotations as operations of a magnetic group, without time reversal: a crystal with
    /// magnetic order can have two properties more:
    ///
    /// >>> magnetic = CartesianGroup([
    /// ...     CartesianOp(threefold, time_reversal=False),
    /// ...     CartesianOp(twofold, time_reversal=False),
    /// ... ])
    /// >>> [str(p) for p in magnetic.allowed_properties()]
    /// ['gyrotropic', 'piezoelectric', 'magnetoelectric', 'piezomagnetic']
    fn allowed_properties<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize, T: GroupTensors<N>>(
            g: &Group<N, T>,
            py: Python<'py>,
        ) -> Result<Bound<'py, PyAny>> {
            T::allowed_properties(g, py)
        }
        with_group!(&self.group, of(py))
    }

    /// The group itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The group itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The operations and the tolerance of the group, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let operations = self.operations(py)?.repr()?;
        let tolerance = object(py, self.tolerance())?.repr()?;
        Ok(format!(
            "CartesianGroup({operations}, tolerance={tolerance})"
        ))
    }

    /// The class, the operations and the tolerance of the group, which its constructor takes, by
    /// which `pickle` makes the group again; the group of a setting is made again of the
    /// operations of the setting within the tolerance the crate holds for it.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        let keywords = vec![("tolerance", object(py, this.tolerance())?)];
        reduced(&slf.get_type(), vec![this.operations(py)?], &keywords)
    }
}

impl CartesianGroup {
    /// The object of the Cartesian group of a setting, a reference to static data of the crate.
    pub(crate) fn of_setting(
        py: Python<'_>,
        group: impl Into<AnyGroup>,
    ) -> Result<Bound<'_, PyAny>> {
        let group = Self {
            group: group.into(),
        };
        Ok(Bound::new(py, group)?.into_any())
    }
}

/// An identification of a Cartesian group of the crate of whichever family and dimension.
pub(crate) trait IdentifiedData: Send + Sync + 'static {
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>>;
    fn orientation<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn correspondence(&self) -> Vec<usize>;
    fn as_any(&self) -> &dyn Any;
    /// Whether `other` is an identification of the same type of the crate, equal to this one.
    fn equals(&self, other: &dyn IdentifiedData) -> bool;
}

impl<K, const N: usize> IdentifiedData for CrateIdentified<K, N>
where
    K: Key + PointGroupKey + Send + Sync,
    symcrys::Setting<K>: Into<AnySetting>,
{
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.key().object(py)
    }
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.setting().map(|s| Setting::result(py, s)).transpose()
    }
    fn orientation<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        matrix_result(py, self.orientation())
    }
    fn correspondence(&self) -> Vec<usize> {
        self.correspondence().to_vec()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn IdentifiedData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

/// The point group of a list of Cartesian operations, with the orientation that turns its standard
/// setting onto them.
///
/// Given by `CartesianGroup.point_group` and, for the site symmetry of a Cartesian direction, by
/// `SiteSymmetry.point_group`.
///
/// See Also
/// --------
/// Identified : The point group of operations in the basis of a lattice.
///
/// Notes
/// -----
/// For annotations the class is generic over the type of the key:
/// ``CartesianIdentified[CrystalClass]``.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-given-by-their-operations>.
///
/// Examples
/// --------
/// A fourfold rotation about x and the reflection normal to y, operations of a crystal of the class
/// ``4mm`` that is mounted with its fourfold axis along x. No setting of the class has this frame.
/// The last column of the orientation gives the line of the fourfold axis, here x. Its sign is not
/// the sense of a polarization, since the axis can be turned over without changing the group:
///
/// >>> from symcrys import CartesianGroup, CartesianOp
/// >>> found = CartesianGroup([
/// ...     CartesianOp([[1, 0, 0], [0, 0, -1], [0, 1, 0]]),
/// ...     CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, 1]]),
/// ... ]).point_group()
/// >>> str(found.key()), found.setting() is None
/// ('4mm', True)
/// >>> found.orientation()[:, 2]
/// array([-1.,  0.,  0.])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct CartesianIdentified(Box<dyn IdentifiedData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CartesianIdentified {
    /// The point group, such as a member of `CrystalClass`.
    ///
    /// Returns
    /// -------
    /// CrystalClass, MagneticPointGroup, PlanePointGroup or LinePointGroup
    ///     The key. It names the group, not its orientation.
    ///
    /// Examples
    /// --------
    /// Two reflections in planes normal to each other, in space the class ``mm2``, in the plane the
    /// plane point group ``2mm``:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> group = CartesianGroup([
    /// ...     CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, 1]]),
    /// ...     CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, 1]]),
    /// ... ])
    /// >>> group.point_group().key()
    /// <CrystalClass.Mm2: 'mm2'>
    /// >>> group = CartesianGroup([
    /// ...     CartesianOp([[-1, 0], [0, 1]]), CartesianOp([[1, 0], [0, -1]])
    /// ... ])
    /// >>> group.point_group().key()
    /// <PlanePointGroup.TwoMm: '2mm'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.key(py)
    }

    /// The setting whose Cartesian operations (`Setting.cartesian_operations`) the group has,
    /// within the tolerance; `None` for a group in another orientation.
    ///
    /// Returns
    /// -------
    /// Setting or None
    ///     The first setting of the group with these operations. A setting on rhombohedral axes has
    ///     the same Cartesian operations as one on hexagonal axes, which stands before it.
    ///
    /// See Also
    /// --------
    /// CartesianIdentified.orientation : How the group lies, also where it has no setting.
    ///
    /// Notes
    /// -----
    /// A group that no rotation changes has a setting in every orientation: ``1`` and ``-1``, also
    /// with time reversal, the rotations of the plane, and the groups of the line.
    ///
    /// Examples
    /// --------
    /// A twofold rotation about y is that of the setting of the class ``2`` with unique axis b, one
    /// about z that of the setting with unique axis c:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> about_y = CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, -1]])
    /// >>> about_z = CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]])
    /// >>> for op in (about_y, about_z):
    /// ...     print(CartesianGroup([op]).point_group().setting())
    /// 1 2 1
    /// 1 1 2
    ///
    /// About a direction between x and y, no setting has it:
    ///
    /// >>> between = CartesianOp([[0, 1, 0], [1, 0, 0], [0, 0, -1]])
    /// >>> CartesianGroup([between]).point_group().setting() is None
    /// True
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.0.setting(py)
    }

    /// The orientation of the group: a rotation R, an array, that turns the operations C of the
    /// standard setting (`Setting.cartesian_operations`) onto its operations, ``R·C·Rᵀ``.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The matrix R, of determinant 1. Its columns are the axes of the frame of the standard
    ///     setting, in the frame of the operations: the first is x, along a, and in space the last
    ///     is z, along c.
    ///
    /// See Also
    /// --------
    /// CartesianIdentified.correspondence : Which operation is turned onto which.
    ///
    /// Notes
    /// -----
    /// R is not unique: for the class ``4``, any rotation about the axis can be added. It always
    /// refers to the standard setting: for a group in another setting it turns the standard one
    /// onto it, and for a group in the standard setting itself it need not be the identity, but is
    /// one of the rotations that carry the group onto itself.
    ///
    /// The column of a symmetry axis gives its line; for the class ``4`` the two others are
    /// arbitrary. The sign of a column is no polar direction of the crystal: a rotation by 180°
    /// that turns the axis of a polar class over does not change the group. The sense of a
    /// polarization is not known from the operations.
    ///
    /// Examples
    /// --------
    /// A threefold rotation about x. The threefold axis of the class ``3`` lies along z in its
    /// standard setting. The last column of R gives its line here, the axis x; the sign has no
    /// meaning for the crystal:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> group = CartesianGroup([
    /// ...     CartesianOp([[1, 0, 0],
    /// ...                  [0, -0.5, -0.866025],
    /// ...                  [0, 0.866025, -0.5]]),
    /// ... ])
    /// >>> found = group.point_group()
    /// >>> str(found.key()), found.orientation()[:, 2]
    /// ('3', array([-1.,  0.,  0.]))
    fn orientation<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.orientation(py)
    }

    /// For each operation from which the group was made, in its order, the index of the operation
    /// of the standard setting that the `orientation` turns onto it, counted from 0.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices in the operations of the standard setting (`Setting.operations`), one for
    ///     each of `CartesianGroup.operations`.
    ///
    /// Examples
    /// --------
    /// A fourfold rotation about x and the reflection normal to y, as operations of the standard
    /// setting of ``4mm``. The orientation found turns the axis c of this setting onto −x, which it
    /// could turn onto x as well, so that the rotation by 90° about x is one by −90° about c:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> found = CartesianGroup([
    /// ...     CartesianOp([[1, 0, 0], [0, 0, -1], [0, 1, 0]]),
    /// ...     CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, 1]]),
    /// ... ]).point_group()
    /// >>> descriptions = found.key().standard_setting().describe_operations()
    /// >>> [str(descriptions[k]) for k in found.correspondence()]
    /// ['4-_001', 'm_1-10']
    fn correspondence(&self) -> Vec<usize> {
        self.0.correspondence()
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        let equal = other
            .cast::<Self>()
            .ok()
            .map(|o| self.0.equals(&*o.get().0));
        equal_or_not(other.py(), equal, op)
    }

    /// The value itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The value itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The fields, as the crate holds them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "CartesianIdentified(key={}, setting={}, orientation={}, correspondence={:?})",
            self.key(py)?.repr()?,
            optional_repr(self.setting(py)?)?,
            self.orientation(py)?.repr()?,
            self.correspondence()
        ))
    }
}

impl CartesianIdentified {
    /// The object of an identification of a result.
    fn result(py: Python<'_>, identified: impl IdentifiedData) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(Box::new(identified)))?.into_any())
    }
}

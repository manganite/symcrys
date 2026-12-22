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
    dimension_of_list, flag, instances, list, matrix_result, object, reduced, tolerance_of,
    vector_result,
};
use crate::descriptions::optional_repr;
use crate::dimensions::{Pick, dimensional, with_dimension};
use crate::indices::not_of_space;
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

/// The option `time_reversal` of `CartesianOp`, `None` or a `bool`.
fn time_reversal_of(
    value: Option<&Bound<'_, PyAny>>,
    operation: &'static str,
) -> Result<Option<bool>> {
    value
        .filter(|t| !t.is_none())
        .map(|t| flag(t, Place::argument(operation, "time_reversal")))
        .transpose()
}

/// A point operation of a caller as an orthogonal matrix in a right-handed orthonormal frame,
/// acting on column vectors, with its time reversal: as a caller gives the operations of a
/// crystal, a distorted one too, with rounding errors. Whether the matrix is orthogonal is checked
/// where it is used, within the tolerance given there. One class for every kind: generic over the
/// time reversal `T`, `None` or `bool`. The crate's ``CartesianOp``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.CartesianOp.html>.
///
/// >>> op = CartesianOp([[0.0, -1.0], [1.0, 0.0]])
/// >>> op.describe().n, op.time_reversal()
/// (4, None)
/// >>> CartesianOp([[-1.0]], time_reversal=True).has_time_reversal()
/// True
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, generic)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct CartesianOp(pub(crate) AnyCartesianOp);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CartesianOp {
    /// The operation of the matrix `matrix`, a square array-like of `float` (`int` entries
    /// allowed) of the dimension 1, 2 or 3; with a `time_reversal`, ``True`` or ``False``, an
    /// operation of a magnetic group, which reverses time where it is ``True``.
    ///
    /// Raises `NotFiniteError` for an entry that is not finite, `ValueError` for a shape of
    /// another dimension, and `TypeError` for an entry of another type or a time reversal that is
    /// no `bool`.
    ///
    /// >>> CartesianOp([[1, 0], [0, -1]]).matrix()
    /// array([[ 1.,  0.],
    ///        [ 0., -1.]])
    /// >>> CartesianOp([[1.0]], time_reversal=False).time_reversal()
    /// False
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

    /// The matrix.
    ///
    /// >>> CartesianOp([[0.0, 1.0], [1.0, 0.0]]).matrix()
    /// array([[0., 1.],
    ///        [1., 0.]])
    fn matrix<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize, T: Reversal>(
            op: &Op<N, T>,
            py: Python<'py>,
        ) -> Result<Bound<'py, PyAny>> {
            matrix_result(py, op.matrix())
        }
        with_op!(&self.0, of(py))
    }

    /// The time reversal of an operation of a magnetic group, ``True`` where it reverses time;
    /// `None` for an operation without time-reversal part.
    ///
    /// >>> CartesianOp([[-1.0]], time_reversal=True).time_reversal()
    /// True
    /// >>> CartesianOp([[-1.0]]).time_reversal() is None
    /// True
    fn time_reversal(&self) -> Option<bool> {
        fn of<const N: usize, T: Reversal>(op: &Op<N, T>) -> Option<bool> {
            op.time_reversal().flag()
        }
        with_op!(&self.0, of())
    }

    /// Whether the operation reverses time; ``False`` for an operation without time-reversal
    /// part.
    ///
    /// >>> CartesianOp([[-1.0]]).has_time_reversal()
    /// False
    fn has_time_reversal(&self) -> bool {
        fn of<const N: usize, T: Reversal>(op: &Op<N, T>) -> bool {
            op.has_time_reversal()
        }
        with_op!(&self.0, of())
    }

    /// The operation described as ITA names it (ITA 2016 § 1.2.2.4, pp. 15–17): its kind, n, the
    /// axis of a rotation or a rotoinversion or the normal of a reflection as a Cartesian unit
    /// vector whose first component of magnitude at least the tolerance, in the order x, y, z, is
    /// positive, and for n ≥ 3 the sense about it (in the plane, where a rotation has no axis, the
    /// sense that turns x towards y); within `tolerance`, a tolerance of operations, `EPSILON`
    /// where it is not given.
    ///
    /// Raises `NotOrthogonalError` for a matrix that is not orthogonal within the tolerance,
    /// `NotCrystallographicError` for one that is no crystallographic operation within it, and
    /// `InvalidToleranceError` for a tolerance that cannot hold.
    ///
    /// >>> three = CartesianOp([[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]).describe()
    /// >>> three.kind, three.n, three.sense
    /// (<OperationKind.Rotation: 'rotation'>, 3, <Sense.Plus: 'positive'>)
    /// >>> CartesianOp([[0.0, -1.00001], [1.0, 0.0]]).describe(tolerance=1e-4).n
    /// 4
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

/// The description of a Cartesian operation as ITA names it: its kind, the order n of a rotation
/// or a rotoinversion (2 for a reflection, 1 for the identity and the inversion), the axis or the
/// normal as a Cartesian unit vector, the sense of a rotation of order above 2, and whether it
/// reverses time. A result that only the crate makes. The crate's
/// ``CartesianOperationDescription``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.CartesianOperationDescription.html>.
///
/// >>> mirror = CartesianOp([[1.0, 0.0], [0.0, -1.0]], time_reversal=True).describe()
/// >>> mirror.kind, mirror.n, mirror.axis, mirror.has_time_reversal
/// (<OperationKind.Reflection: 'reflection'>, 2, array([0., 1.]), True)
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
    /// >>> CartesianOp([[-1.0, 0.0], [0.0, -1.0]]).describe().kind
    /// <OperationKind.Rotation: 'rotation'>
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyDescription, |d| d.kind.object(py))
    }

    /// The order n of a rotation or a rotoinversion, 2 for a reflection, 1 for the identity and
    /// the inversion.
    ///
    /// >>> CartesianOp([[0.0, -1.0], [1.0, 0.0]]).describe().n
    /// 4
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyDescription, |d| d.n)
    }

    /// The axis of a rotation or a rotoinversion or the normal of a reflection, a Cartesian unit
    /// vector whose first component of magnitude at least the tolerance is positive; `None` for
    /// the identity, the inversion and a rotation of the plane.
    ///
    /// >>> CartesianOp([[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]).describe().axis
    /// array([1., 0., 0.])
    #[getter]
    fn axis<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyDescription, |d| d
            .axis
            .map(|a| vector_result(py, &a))
            .transpose())
    }

    /// The sense of a rotation or a rotoinversion of order above 2 about the axis, or in the
    /// plane, a member of `Sense`; `None` otherwise.
    ///
    /// >>> CartesianOp([[0.0, 1.0], [-1.0, 0.0]]).describe().sense
    /// <Sense.Minus: 'negative'>
    #[getter]
    fn sense<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyDescription, |d| d
            .sense
            .map(|s| s.object(py))
            .transpose())
    }

    /// Whether the operation reverses time.
    ///
    /// >>> CartesianOp([[1.0]], time_reversal=True).describe().has_time_reversal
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
                Err(magnetic_refused($n, operation))
            }

            fn site_point_group<'py>(
                _: &CrateSite<Vector<f64, $n>, Op<$n, Magnetic>>,
                _: Python<'py>,
                operation: &'static str,
            ) -> Result<Option<Bound<'py, PyAny>>> {
                Err(magnetic_refused($n, operation))
            }
        }
    )*};
}
not_identified!(1, 2);

/// The refusal of the point group of operations with time reversal of the dimension `n`, other
/// than 3, asked of `operation`: a `ValueError`, as the crate has magnetic point groups of space
/// only (decision 17).
fn magnetic_refused(n: usize, operation: &'static str) -> Refusal {
    Refusal::Value(format!(
        "{operation}: a question of the groups with time reversal of space, of dimension 3, the \
         magnetic point groups, where this one is of dimension {n}"
    ))
}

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
                Err(not_of_space(TENSOR_FORM, "groups", $n))
            }

            fn allows_property(_: &Group<$n, $t>, _: &Bound<'_, PyAny>) -> Result<bool> {
                Err(not_of_space(ALLOWS_PROPERTY, "groups", $n))
            }

            fn allowed_properties<'py>(
                _: &Group<$n, $t>,
                _: Python<'py>,
            ) -> Result<Bound<'py, PyAny>> {
                Err(not_of_space(ALLOWED_PROPERTIES, "groups", $n))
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

/// The Cartesian operations of a caller as a group (`crates/MAPPING.md`, rule Q): each checked to
/// be orthogonal within `tolerance`, the list closed within it into a crystallographic point group
/// or an icosahedral group and made exact once when the group is made, so that every question is
/// asked of the group made exact; or the Cartesian group of a setting (`Setting.cartesian_group`). Generic over the time
/// reversal `T` of its operations, `None` or `bool`: a group of operations with a time-reversal
/// part is magnetic. No equality, as the crate gives none. The crate's ``CartesianGroup``, with
/// its print sources: <https://docs.rs/symcrys/latest/symcrys/struct.CartesianGroup.html>.
///
/// >>> group = CartesianGroup([CartesianOp([[0.0, -1.0], [1.0, 0.0]])])
/// >>> len(group.exact_operations()), group.point_group().key()
/// (4, <PlanePointGroup.Four: '4'>)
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
    /// The group that the operations `operations`, a sequence of `CartesianOp` of one dimension,
    /// all without or all with time reversal, generate, two matrices equal where no entry differs
    /// by `tolerance` or more, a tolerance of operations, `EPSILON` where it is not given, made
    /// exact: the identity first, then the operations of the list that are new, then products in
    /// the order they are found; a list of the whole group, each operation once, keeps its order.
    ///
    /// Raises `NotOrthogonalError` for a matrix that is not orthogonal within the tolerance,
    /// `NotCrystallographicOrderError` for an operation of the list, or an element it generates,
    /// whose rotation part has an order other than 1, 2, 3, 4, 5 and 6 (the group is a
    /// crystallographic point group or an icosahedral group), `OrderExceededError` for a group
    /// beyond 240 elements, `NoGroupWithinError` where the closure does not settle into an exact
    /// group near the operations, `InvalidToleranceError` for a tolerance that cannot hold,
    /// `ValueError` for an empty list or operations of different dimensions, and `TypeError` for a
    /// value that is no sequence of `CartesianOp` or operations both without and with time
    /// reversal.
    ///
    /// >>> mirror = CartesianOp([[1.0, 0.0], [0.0, -1.0]])
    /// >>> four = CartesianOp([[0.0, -1.0], [1.0, 0.0]])
    /// >>> CartesianGroup([four, mirror]).point_group().key()
    /// <PlanePointGroup.FourMm: '4mm'>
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

    /// The operations as the caller gave them; those of a setting for its group.
    ///
    /// >>> four = CartesianOp([[0.0, -1.0], [1.0, 0.0]])
    /// >>> CartesianGroup([four]).operations() == [four]
    /// True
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

    /// The operations of the group made exact: those of the caller's list where it is the whole
    /// group, in its order, each replaced by its exact operation; else the identity, the
    /// operations of the list and their products, made exact. The indices of site symmetries and
    /// orbits refer to this list.
    ///
    /// >>> [op.matrix().tolist() for op in CartesianGroup([CartesianOp([[-1.0]])]).exact_operations()]
    /// [[[1.0]], [[-1.0]]]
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

    /// The largest deviation of an entry of an operation of the caller from its operation made
    /// exact.
    ///
    /// >>> CartesianGroup([CartesianOp([[0.0, -1.0], [1.0, 1e-9]])]).max_deviation() < 1e-8
    /// True
    fn max_deviation(&self) -> f64 {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> f64 {
            g.max_deviation()
        }
        with_group!(&self.group, of())
    }

    /// The largest deviation, in the operator norm, of an operation of the caller from its
    /// operation made exact: the largest distance by which an operation moves a unit vector
    /// otherwise than the group made exact.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).operator_deviation()
    /// 0.0
    fn operator_deviation(&self) -> f64 {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> f64 {
            g.operator_deviation()
        }
        with_group!(&self.group, of())
    }

    /// The tolerance the group was made within, a tolerance of operations: the one given to the
    /// constructor, `EPSILON` where none was given, and `EPSILON` for the Cartesian group of a
    /// setting, whose operations are exact. Making the group again of `operations()` within it
    /// gives the same group, as `pickle` does.
    ///
    /// >>> three = CartesianOp([[-0.5, -0.866, 0.0], [0.866, -0.5, 0.0], [0.0, 0.0, 1.0]])
    /// >>> CartesianGroup([three], tolerance=1e-3).tolerance()
    /// 0.001
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).tolerance() == EPSILON
    /// True
    fn tolerance(&self) -> f64 {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> f64 {
            g.tolerance().value()
        }
        with_group!(&self.group, of())
    }

    /// The descriptions of the caller's operations, in their order, each that of its operation
    /// made exact, the axis named within the tolerance of the group.
    ///
    /// Raises `NotCrystallographicError` for a group that is no crystallographic point group (a
    /// fivefold rotation).
    ///
    /// >>> group = CartesianGroup([CartesianOp([[0.0, -1.0], [1.0, 0.0]])])
    /// >>> [(d.kind.name, d.n) for d in group.describe_operations()]
    /// [('Rotation', 4)]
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

    /// Whether the group holds the inversion, without time reversal.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0, 0.0], [0.0, -1.0]])]).is_centrosymmetric()
    /// True
    fn is_centrosymmetric(&self) -> bool {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> bool {
            g.is_centrosymmetric()
        }
        with_group!(&self.group, of())
    }

    /// Whether the group is polar: a direction exists that every operation leaves fixed.
    ///
    /// >>> CartesianGroup([CartesianOp([[1.0, 0.0], [0.0, -1.0]])]).is_polar()
    /// True
    fn is_polar(&self) -> bool {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> bool {
            g.is_polar()
        }
        with_group!(&self.group, of())
    }

    /// Whether the group is enantiomorphic: all its operations are proper rotations.
    ///
    /// >>> CartesianGroup([CartesianOp([[0.0, -1.0], [1.0, 0.0]])]).is_enantiomorphic()
    /// True
    fn is_enantiomorphic(&self) -> bool {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> bool {
            g.is_enantiomorphic()
        }
        with_group!(&self.group, of())
    }

    /// The point group of the catalogue that the group made exact is, a `CartesianIdentified`
    /// with the orientation that turns its standard setting onto the operations; `None` for a
    /// group that is no crystallographic point group (a fivefold rotation). Of a group without
    /// time reversal, a point group of its dimension: a crystal class, a plane point group or a
    /// point group of the line; of a group with time reversal, of space, a magnetic point group.
    ///
    /// Raises `ValueError` for a group with time reversal of another dimension than 3, where the
    /// crate has no magnetic point groups.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().cartesian_group().point_group().key()
    /// <CrystalClass.FourMm: '4mm'>
    /// >>> two = CartesianOp([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]], time_reversal=True)
    /// >>> CartesianGroup([two]).point_group().key()
    /// <MagneticPointGroup.TwoP: "2'">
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

    /// The site symmetry of the Cartesian direction `direction`, an array-like of `float` (`int`
    /// entries allowed) of the dimension of the group, any non-zero vector: of the symmetry
    /// elements of the group made exact (the whole space, a mirror plane, a rotation axis) whose
    /// distance to the unit vector of the direction is below `tolerance`, a tolerance of
    /// directions, `EPSILON` where it is not given, the one fixed by the most operations, of equal
    /// ones the nearest; the direction set onto it. Time reversal does not move a direction.
    ///
    /// Raises `ZeroVectorError` for the zero vector, `NotFiniteError` for a component that is not
    /// finite, `ToleranceBelowDeviationError` for a tolerance below the deviation of the caller's
    /// operations from the group made exact, `InvalidToleranceError` for a tolerance that cannot
    /// hold, `ValueError` for a direction of another dimension, and `TypeError` for one that is no
    /// array-like of numbers.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> group = CrystalClass.Mmm.standard_setting().cartesian_group()
    /// >>> site = group.site_symmetry([1e-6, 0.0, 1.0])
    /// >>> site.operations, site.multiplicity, site.site
    /// ([0, 1, 6, 7], 2, array([0., 0., 1.]))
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

    /// The orbit of the Cartesian direction `direction`, as `site_symmetry` takes it: one entry
    /// per left coset of its site symmetry, in the order of the operations made exact, the
    /// direction set onto its element first, each a unit vector with the operations that map the
    /// direction onto it.
    ///
    /// Raises as `site_symmetry`.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> orbit = CrystalClass.FourMm.standard_setting().cartesian_group().orbit([1.0, 0.0, 0.0])
    /// >>> [entry.image.tolist() for entry in orbit]
    /// [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]]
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

    /// The form of a property tensor under the group made exact, in the caller's frame, a
    /// `TensorForm`, computed once and kept with the group: of a group without time reversal of
    /// the specification `spec`, a `TensorSpec`; of a group with time reversal of a
    /// `MagneticTensorSpec`, whose time-odd tensor changes sign under an operation with time
    /// reversal. A component is a parameter where its remainder after the parameters before it
    /// lies above a threshold derived from the deviation of the caller's operations from the
    /// group made exact. Of a group of space only.
    ///
    /// Raises `FormUnresolvedError` where the parameters are not as many as the invariant tensors
    /// have dimensions, `ValueError` for a group of another dimension than 3, and `TypeError` for
    /// a specification of the other kind or a value that is no specification.
    ///
    /// >>> two = CartesianOp([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]], time_reversal=True)
    /// >>> CartesianGroup([two]).tensor_form(MagneticTensorProperty.Ferromagnetic.spec()).parameters()
    /// [[0], [1]]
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

    /// Whether the group made exact allows the tensor property `property`, a non-zero tensor of
    /// its specification: of a group without time reversal a member of `TensorProperty`, of a
    /// group with time reversal one of `MagneticTensorProperty`. Of a group of space only.
    ///
    /// Raises `ValueError` for a group of another dimension than 3, and `TypeError` for a property
    /// of the other kind.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().cartesian_group().allows_property(TensorProperty.Pyroelectric)
    /// True
    fn allows_property(&self, property: &Bound<'_, PyAny>) -> Result<bool> {
        fn of<const N: usize, T: GroupTensors<N>>(
            g: &Group<N, T>,
            property: &Bound<'_, PyAny>,
        ) -> Result<bool> {
            T::allows_property(g, property)
        }
        with_group!(&self.group, of(property))
    }

    /// The tensor properties the group made exact allows, computed once and kept with the group:
    /// of a group without time reversal members of `TensorProperty`, of a group with time
    /// reversal of `MagneticTensorProperty`, in the order of their members. Of a group of space
    /// only.
    ///
    /// Raises `ValueError` for a group of another dimension than 3.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [str(p) for p in CrystalClass.Four22.standard_setting().cartesian_group().allowed_properties()]
    /// ['gyrotropic', 'piezoelectric']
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

/// A point group of the catalogue identified from Cartesian operations: its key, the setting whose
/// operations the group equals in the Cartesian frame of the crate, within the tolerance, where it
/// is one, the orientation R, a rotation that turns the standard setting onto the operations, and
/// the correspondence. Generic over the key `K` of its family. A result that only the crate makes.
/// The crate's ``CartesianIdentified``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.CartesianIdentified.html>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> found = CrystalClass.Mmm.standard_setting().cartesian_group().point_group()
/// >>> found.key(), str(found.setting())
/// (<CrystalClass.Mmm: 'mmm'>, '2/m 2/m 2/m')
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct CartesianIdentified(Box<dyn IdentifiedData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CartesianIdentified {
    /// The key of the point group.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).point_group().key()
    /// <LinePointGroup.M: 'm'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.key(py)
    }

    /// The setting whose operations the group equals in the Cartesian frame of the crate, within
    /// the tolerance; `None` for the group in another orientation. A group that every rotation
    /// leaves unchanged (``1`` and ``-1``, the rotations of the plane, the groups of the line)
    /// always has one.
    ///
    /// >>> import math
    /// >>> c, s = math.cos(math.pi / 3), math.sin(math.pi / 3)
    /// >>> CartesianGroup([CartesianOp([[c, s], [s, -c]])]).point_group().setting() is None
    /// True
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.0.setting(py)
    }

    /// An orthogonal matrix R of determinant 1 that turns the standard setting onto the caller's
    /// frame: each operation of the group made exact is R·C·Rᵀ for a Cartesian operation C of
    /// the standard setting. R is unique only up to an element of the normaliser of the group.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).point_group().orientation()
    /// array([[1.]])
    fn orientation<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.orientation(py)
    }

    /// For each operation of the caller, in its order, the 0-based index of the Cartesian
    /// operation of the standard setting that the orientation turns onto it.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).point_group().correspondence()
    /// [1]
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

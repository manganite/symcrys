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
/// The matrix acts on column vectors in a right-handed orthonormal frame. Any finite matrix is
/// accepted; whether it is orthogonal and a crystallographic operation is checked where it is used,
/// within the tolerance given there.
///
/// Made from its `matrix`, a square array-like of `float` or `int` of 1, 2 or 3 rows; with a
/// `time_reversal`, `True` or `False`, it is an operation of a magnetic group, combined with time
/// reversal or not.
///
/// Raises `NotFiniteError` for an entry that is not finite, `ValueError` for a matrix that is not
/// square of 1, 2 or 3 rows, `OverflowError` for an `int` that no `float` holds exactly, such as
/// ``2**53 + 1``, and `TypeError` for an entry that is no number or a time reversal that is no
/// `bool`.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
///
/// >>> op = CartesianOp([[0.0, -1.0], [1.0, 0.0]])
/// >>> op.describe().n, op.time_reversal()
/// (4, None)
/// >>> CartesianOp([[-1.0]], time_reversal=True).has_time_reversal()
/// True
/// >>> CartesianOp([[1, 0], [0, -1]]).matrix()
/// array([[ 1.,  0.],
///        [ 0., -1.]])
/// >>> CartesianOp([[1.0]], time_reversal=False).time_reversal()
/// False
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

    /// Whether an operation of a magnetic group is combined with time reversal; `None` for an
    /// operation of a group without time reversal.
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

    /// Whether the operation is combined with time reversal; `False` for an operation of a group
    /// without time reversal.
    ///
    /// >>> CartesianOp([[-1.0]]).has_time_reversal()
    /// False
    fn has_time_reversal(&self) -> bool {
        fn of<const N: usize, T: Reversal>(op: &Op<N, T>) -> bool {
            op.has_time_reversal()
        }
        with_op!(&self.0, of())
    }

    /// What the operation is, its kind, its number n, its axis and its sense, within a tolerance, a
    /// `CartesianOperationDescription`.
    ///
    /// The matrix R counts as orthogonal where every entry of ``RᵀR`` − 1 is below the `tolerance`,
    /// 10⁻⁵ (`symcrys.EPSILON`) where it is not given. It is taken for a crystallographic operation
    /// where its trace and its entries differ from those of that operation by less than the
    /// tolerance times the dimension. A matrix written to six decimals is described with the
    /// default; one written to three needs a tolerance of 10⁻². The axis, or the normal of a
    /// reflection, is a unit vector; of its two signs it has the one with which the first component
    /// that reaches the tolerance, in the order x, y, z, is positive.
    ///
    /// Raises `NotOrthogonalError` for a matrix that is not orthogonal within the tolerance,
    /// `NotCrystallographicError` for one that is no crystallographic operation within it, such as
    /// a fivefold rotation, and `InvalidToleranceError` for a tolerance that is not above 0 and
    /// below √2/6 ≈ 0.236 (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`).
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

/// What an operation in Cartesian coordinates is: its kind, its number n, its axis as a unit vector
/// and its sense.
///
/// Given by `CartesianOp.describe` and `CartesianGroup.describe_operations`.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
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

    /// The n of a rotation n or a rotoinversion n̄; 2 for a reflection, which is the rotoinversion
    /// 2̄, and 1 for the identity and the inversion.
    ///
    /// >>> CartesianOp([[0.0, -1.0], [1.0, 0.0]]).describe().n
    /// 4
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyDescription, |d| d.n)
    }

    /// The axis of a rotation or a rotoinversion, or the normal of a reflection, as a unit vector,
    /// an array; `None` for the identity, the inversion and a rotation of the plane.
    ///
    /// Of its two signs it has the one with which the first component that reaches the tolerance,
    /// in the order x, y, z, is positive.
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

    /// The sense of a rotation or a rotoinversion with n = 3, 4 or 6, a member of `Sense`, which
    /// refers to the sign of `axis`, in the plane the positive one turning x towards y; `None` for
    /// the others.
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

    /// Whether the operation is combined with time reversal; `False` for an operation of a group
    /// without time reversal.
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
/// mirror plane normal to them, such as an icosahedral group. The group of a setting is given by
/// `Setting.cartesian_group`.
///
/// Made from its generators, or from all of its operations: `operations` is a sequence of
/// `CartesianOp` of one dimension, all without or all with time reversal. Two matrices are the same
/// operation where no entry differs by the `tolerance` or more, 10⁻⁵ (`symcrys.EPSILON`) where it
/// is not given, with which matrices written to six decimals pass in every orientation; those
/// written to three need one of 10⁻². Where the list holds every operation of the group once, the
/// elements (`exact_operations`) keep its order, and so do the indices of a site symmetry or an
/// orbit. Otherwise the elements are the identity, the operations of the list that are new, and
/// then their products. Two groups are not compared: ``==`` is true for the same object only.
///
/// Raises `NotOrthogonalError` for a matrix that is not orthogonal within the tolerance,
/// `NotCrystallographicOrderError` for an operation, given or generated, whose rotation part has an
/// order other than 1 to 6: a rotation by 360°/7, the rotoinversion 8̄, or a fivefold rotation
/// combined with the reflection in the plane normal to it, `OrderExceededError` for a group of more
/// than 240 elements, as matrices with errors too large for the tolerance or a rotation by a very
/// small angle generate it, `NoGroupWithinError` where no exact group lies near the operations,
/// `InvalidToleranceError` for a tolerance that is not above 0 and below √2/6 ≈ 0.236
/// (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`), `ValueError` for an empty list, which gives
/// no dimension, or operations of different dimensions, and `TypeError` for a value that is no
/// sequence of `CartesianOp` or operations both without and with time reversal. The rotation part
/// of an improper operation is its product with the inversion (a reflection of the plane counts as
/// order 2).
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
///
/// >>> group = CartesianGroup([CartesianOp([[0.0, -1.0], [1.0, 0.0]])])
/// >>> len(group.exact_operations()), group.point_group().key()
/// (4, <PlanePointGroup.Four: '4'>)
/// >>> mirror = CartesianOp([[1.0, 0.0], [0.0, -1.0]])
/// >>> four = CartesianOp([[0.0, -1.0], [1.0, 0.0]])
/// >>> CartesianGroup([four, mirror]).point_group().key()
/// <PlanePointGroup.FourMm: '4mm'>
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

    /// The operations of the exact group, to which the indices of a site symmetry or an orbit
    /// refer.
    ///
    /// They stand in the order of the list from which the group was made where that is the whole
    /// group, and otherwise as the class states.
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

    /// The largest difference between an entry of an operation as it was given and as it is in the
    /// exact group.
    ///
    /// Where the list does not hold the whole group, the products of its operations count as well.
    ///
    /// >>> CartesianGroup([CartesianOp([[0.0, -1.0], [1.0, 1e-9]])]).max_deviation() < 1e-8
    /// True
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
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).operator_deviation()
    /// 0.0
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

    /// What each operation from which the group was made is, in its order: the kind, the number n,
    /// the axis and the sense of its exact operation, a `CartesianOperationDescription`.
    ///
    /// The first component of an axis that reaches the tolerance of the group is positive.
    ///
    /// Raises `NotCrystallographicError` for a fivefold rotation, or one combined with the
    /// inversion, among the operations given.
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

    /// Whether the group contains the inversion without time reversal; the inversion of the plane
    /// is the rotation 2, that of a line the reflection.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0, 0.0], [0.0, -1.0]])]).is_centrosymmetric()
    /// True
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
    /// >>> CartesianGroup([CartesianOp([[1.0, 0.0], [0.0, -1.0]])]).is_polar()
    /// True
    fn is_polar(&self) -> bool {
        fn of<const N: usize, T: Reversal>(g: &Group<N, T>) -> bool {
            g.is_polar()
        }
        with_group!(&self.group, of())
    }

    /// Whether the group contains rotations only, so that its crystals can occur in a right- and a
    /// left-handed form. Time reversal plays no role.
    ///
    /// >>> CartesianGroup([CartesianOp([[0.0, -1.0], [1.0, 0.0]])]).is_enantiomorphic()
    /// True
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
    /// Raises `ValueError` for a group with time reversal of the plane or of a line: the package
    /// has no magnetic point groups of them.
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

    /// The site symmetry of a direction in Cartesian coordinates, such as the normal of a surface:
    /// the operations of the group that leave it unchanged, within a tolerance.
    ///
    /// The `direction` is any vector that is not zero, an array-like of `float` or `int`; its
    /// length plays no role. It lies on a rotation axis or a mirror plane where the distance of its
    /// unit vector from it is below the `tolerance`, 10⁻⁵ (`symcrys.EPSILON`) where it is not
    /// given, 0.001 for an angle of about 0.06°. It is set onto the axis or plane, of several onto
    /// the one that the most operations leave unchanged, and of equal ones onto the nearest; the
    /// site is the unit vector there. The indices are those of `exact_operations`. Time reversal
    /// changes no direction.
    ///
    /// Do not pass the resulting `site` again with this tolerance: it may lie near a further
    /// element and be moved once more.
    ///
    /// Raises `ZeroVectorError` for the zero vector, `NotFiniteError` for a component that is not
    /// finite, `ToleranceBelowDeviationError` for a tolerance below `operator_deviation`, by which
    /// the operations given move a direction otherwise than the exact ones, `InvalidToleranceError`
    /// for a tolerance that is not above 0 and below 1
    /// (`symcrys.tolerances.DIRECTIONS_TOLERANCE_BOUND`), `ValueError` for a direction of another
    /// dimension, `OverflowError` for an `int` that no `float` holds exactly, such as
    /// ``2**53 + 1``, and `TypeError` for a direction that is no array-like of numbers.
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

    /// The orbit of a direction in Cartesian coordinates: all directions that the group makes of
    /// it, as unit vectors, each with the operations that carry the direction onto it.
    ///
    /// The `direction` and the `tolerance` are those of `site_symmetry`. The direction is first set
    /// onto its symmetry element. The orbit is in the order in which `exact_operations` first reach
    /// its directions, so that the direction given is the first where the identity is the first
    /// operation.
    ///
    /// Raises the errors of `site_symmetry`.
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

    /// The form of a property tensor under the group, in the frame of its operations, a
    /// `TensorForm`: which components vanish, and which depend on others.
    ///
    /// A group without time reversal takes a `TensorSpec`; one with it a `MagneticTensorSpec`,
    /// whose time-odd tensor changes sign under an operation combined with time reversal.
    ///
    /// Raises `FormUnresolvedError` where the operations deviate too much from the exact group to
    /// tell which components are independent, `ValueError` for a group of the plane or of a line,
    /// and `TypeError` for a specification of the other kind or a value that is no specification.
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

    /// Whether the group allows a tensor property: a tensor of its kind that is not zero.
    ///
    /// The `property` is a `TensorProperty` for a group without time reversal, a
    /// `MagneticTensorProperty` for one with it.
    ///
    /// Raises `ValueError` for a group of the plane or of a line, and `TypeError` for a property of
    /// the other kind.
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

    /// The tensor properties that the group allows, in the order of the members of `TensorProperty`
    /// or, for a group with time reversal, of `MagneticTensorProperty`.
    ///
    /// Raises `ValueError` for a group of the plane or of a line.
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

/// The point group of a list of Cartesian operations, with the orientation that turns its standard
/// setting onto them.
///
/// Given by `CartesianGroup.point_group` and, for the site symmetry of a Cartesian direction, by
/// `SiteSymmetry.point_group`.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#matrices-in-a-cartesian-frame>.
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
    /// The point group, such as a member of `CrystalClass`.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).point_group().key()
    /// <LinePointGroup.M: 'm'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.key(py)
    }

    /// The setting whose Cartesian operations (`Setting.cartesian_operations`) the group has,
    /// within the tolerance; `None` for a group in another orientation.
    ///
    /// A group that no rotation changes always has one: ``1`` and ``-1``, the rotations of the
    /// plane, and the groups of the line.
    ///
    /// >>> import math
    /// >>> c, s = math.cos(math.pi / 3), math.sin(math.pi / 3)
    /// >>> CartesianGroup([CartesianOp([[c, s], [s, -c]])]).point_group().setting() is None
    /// True
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.0.setting(py)
    }

    /// The orientation of the group: a rotation R, an array, that turns the operations C of the
    /// standard setting (`Setting.cartesian_operations`) onto its operations, ``R·C·Rᵀ``.
    ///
    /// R is not unique: for the class ``4``, any rotation about the axis can be added.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0]])]).point_group().orientation()
    /// array([[1.]])
    fn orientation<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.orientation(py)
    }

    /// For each operation from which the group was made, in its order, the index of the operation
    /// of the standard setting that the `orientation` turns onto it, counted from 0.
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

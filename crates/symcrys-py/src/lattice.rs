//! The bases and cells of lattices (`crates/MAPPING.md`, the module `lattices`): `LatticeBasis`,
//! a basis of a lattice of the dimension 1, 2 or 3 that holds the crate's value, of which the
//! questions of its metric, directions, faces and Bravais group are asked; the parameters of a
//! cell, `CellParameters`, `PlaneCellParameters` and `CellAngles`, made of their fields; and
//! `CellRestrictions`, the restrictions that a setting puts on them, a result that only the crate
//! makes.

use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use pyo3::types::PyType;
use symcrys::lattices::{
    CellAngles as CrateCellAngles, CellParameters as CrateCellParameters,
    CellRestrictions as CrateCellRestrictions, LatticeBasis as CrateBasis,
    PlaneCellParameters as CratePlaneCellParameters,
};
use symcrys::{Magnetic, NonMagnetic, PointOp, TimeReversal, Tolerance};

use crate::boundary::{
    GivenAs, Keyword, MatrixInput, Of, Place, Refusal, Result, Takes, by_dimension, dimension,
    float, instance, instances, list, matrix_result, object, tolerance_of, vector_result,
};
use crate::dimensions::{Pick, dimensional, with_dimension};
use crate::indices::{AnyHkl, AnyUvw};
use crate::operations::{AnyOp, SymOp, kind_text};
use crate::vectors::{direct, reciprocal, with_coefficients};
use crate::vocabulary::Member;
use symcrys::{Hkl as CrateHkl, Uvw as CrateUvw};

dimensional!(
    /// The crate's `LatticeBasis` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq)]
    AnyBasis(CrateBasis)
);

/// What a refusal of the length of an argument names as of the dimension of the basis.
const THE_BASIS: &str = "the basis";

/// A number of a result as Python writes it (`repr`), for the `repr` of a value.
fn written(py: Python<'_>, x: f64) -> PyResult<String> {
    Ok(object(py, x)?.repr()?.to_string())
}

/// The basis of the dimension `N` of the matrix `basis`.
fn made<const N: usize>(basis: MatrixInput<'_>, operation: &'static str) -> Result<AnyBasis>
where
    CrateBasis<N>: Into<AnyBasis>,
{
    let matrix = basis.matrix::<f64, N>(THE_BASIS)?;
    Ok(CrateBasis::new(matrix).of(operation)?.into())
}

/// A basis of a lattice: its edge vectors a, b, c (in the plane a, b; on the line a) as the
/// columns of a Cartesian matrix, of the dimension 1, 2 or 3, not degenerate; one of the
/// infinitely many bases of a lattice (ITA 2016 § 1.3.2.1, p. 22), in which its questions are
/// asked: the metric G = `AᵀA`, the reciprocal basis, the Cartesian vectors of directions and of
/// the normals of faces, their angles, and the operations of a list in the Bravais group of the
/// lattice. Made of the matrix, an array-like of `float`, or of the parameters of a cell
/// (`CellParameters.lattice_basis`). The crate's ``LatticeBasis``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/lattices/struct.LatticeBasis.html>.
///
/// >>> basis = LatticeBasis([[2.0, 0.0], [0.0, 3.0]])
/// >>> basis.metric()
/// array([[4., 0.],
///        [0., 9.]])
/// >>> from symcrys import Uvw
/// >>> basis.angle_between_directions(Uvw(1, 0), Uvw(1, 1)) > 45
/// True
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys.lattices", frozen, eq)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct LatticeBasis(pub(crate) AnyBasis);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl LatticeBasis {
    /// The basis whose columns are the edge vectors of the matrix `basis`, a square array-like
    /// of `float` of the dimension 1, 2 or 3.
    ///
    /// Raises `NotFiniteError` for an entry that is not finite, `OutOfRangeError` for an edge
    /// longer than the largest `float`, `SingularError` for a degenerate basis, whose ratio of
    /// the determinant to the product of the edge lengths is at most `FLAT_CELL_RATIO`,
    /// `ValueError` for a matrix that is not square or of another dimension, and `TypeError` for
    /// an entry that is no number.
    ///
    /// >>> LatticeBasis([[1.0, 0.0], [0.0, 2.0]]).basis()
    /// array([[1., 0.],
    ///        [0., 2.]])
    #[new]
    fn new(basis: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "LatticeBasis";
        let place = Place::argument(OPERATION, "basis");
        let basis = MatrixInput::read(basis, place, Takes::Real)?;
        let n = dimension(basis.len(), place, GivenAs::Rows)?;
        by_dimension!(n, made(basis, OPERATION)).map(Self)
    }

    /// The basis, the edge vectors as the columns of a Cartesian matrix.
    ///
    /// >>> LatticeBasis([[2.0]]).basis()
    /// array([[2.]])
    fn basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyBasis, |b| matrix_result(py, b.basis()))
    }

    /// The metric tensor G = `AᵀA`, its entry (i, j) the scalar product of the edges i and j.
    ///
    /// Raises `OutOfRangeError` for an entry beyond the range of floating point, or the square of
    /// an edge length below it.
    ///
    /// >>> LatticeBasis([[2.0, 1.0], [0.0, 3.0]]).metric()
    /// array([[ 4.,  2.],
    ///        [ 2., 10.]])
    fn metric<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyBasis, |b| matrix_result(
            py,
            &b.metric().of("LatticeBasis.metric")?
        ))
    }

    /// The reciprocal basis, its edge vectors a*ᵢ as the columns, with aᵢ · a*ⱼ = 1 for i = j
    /// and 0 otherwise (no factor 2π).
    ///
    /// Raises `OutOfRangeError` for an entry beyond the range of floating point.
    ///
    /// >>> LatticeBasis([[2.0, 0.0], [0.0, 4.0]]).reciprocal()
    /// array([[0.5 , 0.  ],
    ///        [0.  , 0.25]])
    fn reciprocal<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyBasis, |b| matrix_result(
            py,
            &b.reciprocal().of("LatticeBasis.reciprocal")?
        ))
    }

    /// The Cartesian unit vector of the direction `uvw`, A·[uvw] normalised: a lattice direction,
    /// a `Uvw`, or a vector by its coefficients in the basis, an array-like, exact or in floating
    /// point, of the dimension of the basis.
    ///
    /// Raises `ZeroVectorError` for the zero vector, `NotFiniteError` for a coefficient that is
    /// not finite, `ValueError` for a vector of another dimension, `TypeError` for a value of
    /// another type, and `OverflowError` for an entry beyond the integers or fractions that the
    /// crate holds.
    ///
    /// >>> from symcrys import Uvw
    /// >>> LatticeBasis([[2.0, 0.0], [0.0, 3.0]]).direction(Uvw(0, 5))
    /// array([0., 1.])
    fn direction<'py>(&self, py: Python<'py>, uvw: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "LatticeBasis.direction";
        fn of<'py, const N: usize>(
            b: &CrateBasis<N>,
            py: Python<'py>,
            uvw: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            CrateUvw<N>: Pick<AnyUvw>,
        {
            let uvw = direct::<N>(uvw, Place::argument(OPERATION, "uvw"), THE_BASIS)?;
            with_coefficients!(uvw, |v| vector_result(py, &b.direction(v).of(OPERATION)?))
        }
        with_dimension!(&self.0, AnyBasis, |b| of(b, py, uvw))
    }

    /// The Cartesian unit normal of the face `hkl`, (A⁻¹)ᵀ·(hkl) normalised: the Miller indices of
    /// a face, an `Hkl`, or a vector by its coefficients in the reciprocal basis, an array-like,
    /// exact or in floating point, of the dimension of the basis.
    ///
    /// Raises as `direction`.
    ///
    /// >>> from symcrys import Hkl
    /// >>> LatticeBasis([[2.0, 0.0], [0.0, 3.0]]).face_normal(Hkl(1, 0))
    /// array([1., 0.])
    fn face_normal<'py>(
        &self,
        py: Python<'py>,
        hkl: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "LatticeBasis.face_normal";
        fn of<'py, const N: usize>(
            b: &CrateBasis<N>,
            py: Python<'py>,
            hkl: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            CrateHkl<N>: Pick<AnyHkl>,
        {
            let hkl = reciprocal::<N>(hkl, Place::argument(OPERATION, "hkl"), THE_BASIS)?;
            with_coefficients!(hkl, |h| vector_result(py, &b.face_normal(h).of(OPERATION)?))
        }
        with_dimension!(&self.0, AnyBasis, |b| of(b, py, hkl))
    }

    /// The angle in degrees between the directions `u` and `v`, each as `direction` takes it.
    /// Where the angle computed in floating point lies within a bound on its rounding error from a
    /// multiple of 30° or 45° (0° and 180° included), it is that multiple, exactly; no angle is
    /// moved by more than 3.7e-6 degrees. In a cell whose edges lie nearly on one line or nearly
    /// in one plane, or with edges below about 1e-309, an angle may stay as computed next to the
    /// multiple.
    ///
    /// Raises as `direction`.
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.lattices import CellParameters
    /// >>> LatticeBasis([[2.0, 0.0], [0.0, 2.0]]).angle_between_directions(Uvw(1, 1), [1.0, 0.0])
    /// 45.0
    /// >>> hexagonal = CellParameters(4.76, 4.76, 12.99, 90, 90, 120).lattice_basis()
    /// >>> hexagonal.angle_between_directions(Uvw(1, 1, 0), Uvw(-1, 1, 0))
    /// 90.0
    fn angle_between_directions(&self, u: &Bound<'_, PyAny>, v: &Bound<'_, PyAny>) -> Result<f64> {
        const OPERATION: &str = "LatticeBasis.angle_between_directions";
        fn of<const N: usize>(
            b: &CrateBasis<N>,
            u: &Bound<'_, PyAny>,
            v: &Bound<'_, PyAny>,
        ) -> Result<f64>
        where
            CrateUvw<N>: Pick<AnyUvw>,
        {
            let u = direct::<N>(u, Place::argument(OPERATION, "u"), THE_BASIS)?;
            let v = direct::<N>(v, Place::argument(OPERATION, "v"), THE_BASIS)?;
            with_coefficients!(u, |u| with_coefficients!(v, |v| b
                .angle_between_directions(u, v)
                .of(OPERATION)))
        }
        with_dimension!(&self.0, AnyBasis, |b| of(b, u, v))
    }

    /// The angle in degrees between the normals of the faces `h1` and `h2`, each as
    /// `face_normal` takes it: 180° minus the interior dihedral angle of the two faces. A multiple
    /// of 30° or 45° within a bound on the rounding error of the angle is that multiple, exactly,
    /// as for `angle_between_directions`.
    ///
    /// Raises as `direction`.
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.lattices import CellParameters
    /// >>> LatticeBasis([[2.0, 0.0], [0.0, 2.0]]).angle_between_faces(Hkl(1, 0), Hkl(0, 1))
    /// 90.0
    /// >>> hexagonal = CellParameters(4.76, 4.76, 12.99, 90, 90, 120).lattice_basis()
    /// >>> hexagonal.angle_between_faces(Hkl(1, 0, 0), Hkl(0, 1, 0))
    /// 60.0
    fn angle_between_faces(&self, h1: &Bound<'_, PyAny>, h2: &Bound<'_, PyAny>) -> Result<f64> {
        const OPERATION: &str = "LatticeBasis.angle_between_faces";
        fn of<const N: usize>(
            b: &CrateBasis<N>,
            h1: &Bound<'_, PyAny>,
            h2: &Bound<'_, PyAny>,
        ) -> Result<f64>
        where
            CrateHkl<N>: Pick<AnyHkl>,
        {
            let h1 = reciprocal::<N>(h1, Place::argument(OPERATION, "h1"), THE_BASIS)?;
            let h2 = reciprocal::<N>(h2, Place::argument(OPERATION, "h2"), THE_BASIS)?;
            with_coefficients!(h1, |h1| with_coefficients!(h2, |h2| b
                .angle_between_faces(h1, h2)
                .of(OPERATION)))
        }
        with_dimension!(&self.0, AnyBasis, |b| of(b, h1, h2))
    }

    /// The parameters of the cell: edge lengths and angles in degrees, independent of the
    /// orientation and the handedness of the basis; a `CellParameters` of space, a
    /// `PlaneCellParameters` of the plane. An angle within a bound on its rounding error from a
    /// multiple of 30° or 45° is that multiple, exactly, as for `angle_between_directions`.
    ///
    /// Raises `ValueError` for a basis of the line, which has no parameters of a cell.
    ///
    /// >>> LatticeBasis([[3.0, 0.0], [0.0, 4.0]]).parameters()
    /// PlaneCellParameters(a=3.0, b=4.0, gamma=90.0)
    fn parameters<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        match &self.0 {
            AnyBasis::Three(b) => Ok(Bound::new(py, CellParameters(b.parameters()))?.into_any()),
            AnyBasis::Two(b) => Ok(Bound::new(py, PlaneCellParameters(b.parameters()))?.into_any()),
            AnyBasis::One(_) => Err(Refusal::Value(
                "LatticeBasis.parameters: a question of the bases of the plane and of space, of \
                 dimension 2 or 3, where this one is of dimension 1"
                    .to_owned(),
            )),
        }
    }

    /// The 0-based indices, ascending, of the operations of the list `operations` in the Bravais
    /// group of the lattice of the basis, {W | `WᵀGW` = G} (ITA 2016 § 1.3.3.1, p. 29), within
    /// `tolerance`, a tolerance of metric tensors, `EPSILON` where it is not given: the point
    /// operations of the dimension of the basis, all without or all with time reversal, each
    /// asked by its linear part; an operation with translations is passed by its linear part.
    ///
    /// Raises `NotClosedError` where two operations in the group within the tolerance have a
    /// product in the list that is not, `InvalidToleranceError` for a tolerance that cannot hold,
    /// `TypeError` for a list that is no sequence of point operations of one kind of time
    /// reversal, and `ValueError` for an operation of another dimension.
    ///
    /// >>> from symcrys import SymOp
    /// >>> square = LatticeBasis([[1.0, 0.0], [0.0, 1.0]])
    /// >>> fourfold, mirror = SymOp([[0, -1], [1, 0]]), SymOp([[1, 0], [0, -1]])
    /// >>> square.operations_in_bravais_group([fourfold, mirror])
    /// [0, 1]
    /// >>> LatticeBasis([[1.0, 0.0], [0.0, 2.0]]).operations_in_bravais_group([fourfold, mirror])
    /// [1]
    #[pyo3(signature = (operations, *, tolerance = Keyword::default()))]
    fn operations_in_bravais_group(
        &self,
        operations: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Vec<usize>> {
        const OPERATION: &str = "LatticeBasis.operations_in_bravais_group";
        fn of<const N: usize>(
            b: &CrateBasis<N>,
            operations: &[AnyOp],
            tolerance: Option<f64>,
            place: Place<'_>,
        ) -> Result<Vec<usize>>
        where
            PointOp<N>: Pick<AnyOp>,
            PointOp<N, Magnetic>: Pick<AnyOp>,
        {
            let magnetic = point_kind(operations, N, place)?;
            if magnetic {
                in_bravais_group::<N, Magnetic>(b, operations, tolerance)
            } else {
                in_bravais_group::<N, NonMagnetic>(b, operations, tolerance)
            }
        }
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let place = Place::argument(OPERATION, "operations");
        let operations = instances::<SymOp, _>(operations, place, "SymOp", |op| op.0)?;
        with_dimension!(&self.0, AnyBasis, |b| of(b, &operations, tolerance, place))
    }

    /// The matrix, as the constructor takes it.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "LatticeBasis(basis={})",
            self.basis(py)?.call_method0("tolist")?.repr()?
        ))
    }

    /// The class and the matrix, which its constructor takes, by which `pickle` and `copy` make
    /// the basis again.
    fn __reduce__<'py>(
        slf: &Bound<'py, Self>,
    ) -> PyResult<(Bound<'py, PyType>, (Bound<'py, PyAny>,))> {
        let basis = slf.get().basis(slf.py())?.call_method0("tolist")?;
        Ok((slf.get_type(), (basis,)))
    }
}

impl LatticeBasis {
    /// The crate's basis of the dimension `N` of an object of this class that a caller passes at
    /// `place`: a `TypeError` for another class, a `ValueError` for another dimension, where
    /// `what` is of the dimension `N`.
    pub(crate) fn of_dimension<const N: usize>(
        value: &Bound<'_, PyAny>,
        place: Place<'_>,
        what: &str,
    ) -> Result<CrateBasis<N>>
    where
        CrateBasis<N>: Pick<AnyBasis>,
    {
        let given = instance::<Self>(value, place, "LatticeBasis")?.get();
        <CrateBasis<N>>::pick(&given.0).copied().ok_or_else(|| {
            Refusal::Value(format!(
                "{}: {place} is of dimension {}, where {what} is of dimension {N}",
                place.operation,
                given.0.dimension()
            ))
        })
    }

    /// The object of a basis of a result.
    pub(crate) fn result(py: Python<'_>, basis: impl Into<AnyBasis>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(basis.into()))?.into_any())
    }
}

/// Whether the operations at `place` carry time reversal: all are point operations of the
/// dimension `n`, all without or all with time reversal; another kind is a `TypeError`, another
/// dimension a `ValueError`.
fn point_kind(operations: &[AnyOp], n: usize, place: Place<'_>) -> Result<bool> {
    let first = operations.first().map(|op| op.kind().1);
    for (i, op) in operations.iter().enumerate() {
        let (m, magnetic, affine) = op.kind();
        let at = place.entry(i);
        if affine {
            return Err(Refusal::Type(format!(
                "{}: {at} is {}, where the crate takes point operations: pass its linear part",
                place.operation,
                kind_text(magnetic, affine)
            )));
        }
        if m != n {
            return Err(Refusal::Value(format!(
                "{}: {at} is of dimension {m}, where the basis is of dimension {n}",
                place.operation
            )));
        }
        if Some(magnetic) != first {
            return Err(Refusal::Type(format!(
                "{}: {at} is {}, where entry 0 of {} is {}: pass point operations all without or \
                 all with time reversal",
                place.operation,
                kind_text(magnetic, false),
                place.argument,
                kind_text(!magnetic, false)
            )));
        }
    }
    Ok(first.unwrap_or(false))
}

/// The indices of the operations of the kind `T` in the Bravais group of the basis `b`, within
/// the tolerance where one is given; the operations are checked to be of that kind.
fn in_bravais_group<const N: usize, T: TimeReversal>(
    b: &CrateBasis<N>,
    operations: &[AnyOp],
    tolerance: Option<f64>,
) -> Result<Vec<usize>>
where
    PointOp<N, T>: Pick<AnyOp>,
{
    const OPERATION: &str = "LatticeBasis.operations_in_bravais_group";
    let ops: Vec<PointOp<N, T>> = operations
        .iter()
        .map(|op| {
            *<PointOp<N, T>>::pick(op).expect("the kind of every operation is checked before")
        })
        .collect();
    match tolerance {
        None => b.operations_in_bravais_group(&ops).of(OPERATION),
        Some(t) => Tolerance::try_from(t)
            .and_then(|t| b.operations_in_bravais_group_with(&ops, t))
            .of(OPERATION),
    }
}

/// A number of a caller at `place`, a field of a cell.
fn parameter(value: &Bound<'_, PyAny>, operation: &'static str, name: &str) -> Result<f64> {
    float(value, Place::argument(operation, name))
}

/// The parameters of a cell of space: the edge lengths a, b, c and the angles α (between b and
/// c), β (between a and c) and γ (between a and b) in degrees, each a `float`, made of its fields.
/// The crate's ``CellParameters``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/lattices/struct.CellParameters.html>.
///
/// >>> cell = CellParameters(4.0, 4.0, 6.0, 90.0, 90.0, 120.0)
/// >>> cell.lattice_basis().metric()[0, 1]
/// np.float64(-8.0)
/// >>> cell.angles()
/// CellAngles(alpha=90.0, beta=90.0, gamma=120.0)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys.lattices", frozen, eq)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct CellParameters(pub(crate) CrateCellParameters);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CellParameters {
    /// The parameters of the fields `a`, `b`, `c`, `alpha`, `beta` and `gamma`, each a `float`
    /// (an `int` as the `float` of its value), the angles in degrees.
    ///
    /// Raises `TypeError` for a field that is no number, `ValueError` for a sequence or an array
    /// where a number is asked, and `OverflowError` for an `int` that no `float` holds
    /// (``2**53 + 1``) or beyond the 64-bit integers.
    ///
    /// >>> CellParameters(a=3, b=4, c=5, alpha=90, beta=100, gamma=90).beta
    /// 100.0
    #[new]
    fn new(
        a: &Bound<'_, PyAny>,
        b: &Bound<'_, PyAny>,
        c: &Bound<'_, PyAny>,
        alpha: &Bound<'_, PyAny>,
        beta: &Bound<'_, PyAny>,
        gamma: &Bound<'_, PyAny>,
    ) -> Result<Self> {
        const OPERATION: &str = "CellParameters";
        Ok(Self(CrateCellParameters {
            a: parameter(a, OPERATION, "a")?,
            b: parameter(b, OPERATION, "b")?,
            c: parameter(c, OPERATION, "c")?,
            alpha: parameter(alpha, OPERATION, "alpha")?,
            beta: parameter(beta, OPERATION, "beta")?,
            gamma: parameter(gamma, OPERATION, "gamma")?,
        }))
    }

    /// The length of a.
    ///
    /// >>> CellParameters(1, 2, 3, 90, 90, 90).a
    /// 1.0
    #[getter]
    fn a(&self) -> f64 {
        self.0.a
    }

    /// The length of b.
    ///
    /// >>> CellParameters(1, 2, 3, 90, 90, 90).b
    /// 2.0
    #[getter]
    fn b(&self) -> f64 {
        self.0.b
    }

    /// The length of c.
    ///
    /// >>> CellParameters(1, 2, 3, 90, 90, 90).c
    /// 3.0
    #[getter]
    fn c(&self) -> f64 {
        self.0.c
    }

    /// The angle α between b and c, in degrees.
    ///
    /// >>> CellParameters(1, 2, 3, 80, 90, 100).alpha
    /// 80.0
    #[getter]
    fn alpha(&self) -> f64 {
        self.0.alpha
    }

    /// The angle β between a and c, in degrees.
    ///
    /// >>> CellParameters(1, 2, 3, 80, 90, 100).beta
    /// 90.0
    #[getter]
    fn beta(&self) -> f64 {
        self.0.beta
    }

    /// The angle γ between a and b, in degrees.
    ///
    /// >>> CellParameters(1, 2, 3, 80, 90, 100).gamma
    /// 100.0
    #[getter]
    fn gamma(&self) -> f64 {
        self.0.gamma
    }

    /// The lattice basis of the cell in the Cartesian frame of the crate: a along x, b in the xy
    /// plane with y > 0, c towards +z (ITC Vol. B, 3rd ed. (2008), § 1.1.5.2, p. 8, with `r_L` = a
    /// and r* = c*).
    ///
    /// Raises `NotFiniteError` for a parameter that is not finite, `InvalidInputError` for an
    /// edge length that is not positive or angles of no cell, `OutOfRangeError` for an entry or
    /// an edge length of the basis beyond the range of floating point, and `SingularError` for a
    /// basis that `LatticeBasis` refuses as degenerate.
    ///
    /// >>> CellParameters(1, 1, 1, 90, 90, 90).lattice_basis().basis()
    /// array([[1., 0., 0.],
    ///        [0., 1., 0.],
    ///        [0., 0., 1.]])
    fn lattice_basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        LatticeBasis::result(
            py,
            self.0.lattice_basis().of("CellParameters.lattice_basis")?,
        )
    }

    /// The angles of the cell, a `CellAngles`.
    ///
    /// >>> CellParameters(1, 2, 3, 80, 90, 100).angles()
    /// CellAngles(alpha=80.0, beta=90.0, gamma=100.0)
    fn angles(&self) -> CellAngles {
        CellAngles(self.0.angles())
    }

    /// The fields, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let p = &self.0;
        Ok(format!(
            "CellParameters(a={}, b={}, c={}, alpha={}, beta={}, gamma={})",
            written(py, p.a)?,
            written(py, p.b)?,
            written(py, p.c)?,
            written(py, p.alpha)?,
            written(py, p.beta)?,
            written(py, p.gamma)?
        ))
    }

    /// The class and the fields, which its constructor takes, by which `pickle` and `copy` make
    /// the parameters again.
    #[allow(clippy::type_complexity)]
    fn __reduce__<'py>(
        slf: &Bound<'py, Self>,
    ) -> (Bound<'py, PyType>, (f64, f64, f64, f64, f64, f64)) {
        let p = slf.get().0;
        (slf.get_type(), (p.a, p.b, p.c, p.alpha, p.beta, p.gamma))
    }
}

/// The parameters of a cell of the plane: the edge lengths a, b and the angle γ between them in
/// degrees, each a `float`, made of its fields. The crate's ``PlaneCellParameters``, with its
/// print sources:
/// <https://docs.rs/symcrys/latest/symcrys/lattices/struct.PlaneCellParameters.html>.
///
/// >>> PlaneCellParameters(2.0, 3.0, 90.0).lattice_basis().basis()
/// array([[2., 0.],
///        [0., 3.]])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys.lattices", frozen, eq)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct PlaneCellParameters(pub(crate) CratePlaneCellParameters);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl PlaneCellParameters {
    /// The parameters of the fields `a`, `b` and `gamma`, each a `float` (an `int` as the `float`
    /// of its value), the angle in degrees.
    ///
    /// Raises `TypeError` for a field that is no number, `ValueError` for a sequence or an array
    /// where a number is asked, and `OverflowError` for an `int` that no `float` holds
    /// (``2**53 + 1``) or beyond the 64-bit integers.
    ///
    /// >>> PlaneCellParameters(a=1, b=1, gamma=120).gamma
    /// 120.0
    #[new]
    fn new(a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>, gamma: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "PlaneCellParameters";
        Ok(Self(CratePlaneCellParameters {
            a: parameter(a, OPERATION, "a")?,
            b: parameter(b, OPERATION, "b")?,
            gamma: parameter(gamma, OPERATION, "gamma")?,
        }))
    }

    /// The length of a.
    ///
    /// >>> PlaneCellParameters(1, 2, 90).a
    /// 1.0
    #[getter]
    fn a(&self) -> f64 {
        self.0.a
    }

    /// The length of b.
    ///
    /// >>> PlaneCellParameters(1, 2, 90).b
    /// 2.0
    #[getter]
    fn b(&self) -> f64 {
        self.0.b
    }

    /// The angle γ between a and b, in degrees.
    ///
    /// >>> PlaneCellParameters(1, 2, 90).gamma
    /// 90.0
    #[getter]
    fn gamma(&self) -> f64 {
        self.0.gamma
    }

    /// The lattice basis of the cell of the plane: a along x, b at the angle γ from it with
    /// y > 0, the section z = 0 of the frame of a cell of space with α = β = 90°
    /// (`CellParameters.lattice_basis`).
    ///
    /// Raises `NotFiniteError` for a parameter that is not finite, `InvalidInputError` for an
    /// edge length that is not positive or an angle of no cell, `OutOfRangeError` for an entry
    /// or an edge length of the basis beyond the range of floating point, and `SingularError` for
    /// a basis that `LatticeBasis` refuses as degenerate.
    ///
    /// >>> PlaneCellParameters(1, 1, 90).lattice_basis().basis()
    /// array([[1., 0.],
    ///        [0., 1.]])
    fn lattice_basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        LatticeBasis::result(
            py,
            self.0
                .lattice_basis()
                .of("PlaneCellParameters.lattice_basis")?,
        )
    }

    /// The fields, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let p = &self.0;
        Ok(format!(
            "PlaneCellParameters(a={}, b={}, gamma={})",
            written(py, p.a)?,
            written(py, p.b)?,
            written(py, p.gamma)?
        ))
    }

    /// The class and the fields, which its constructor takes, by which `pickle` and `copy` make
    /// the parameters again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> (Bound<'py, PyType>, (f64, f64, f64)) {
        let p = slf.get().0;
        (slf.get_type(), (p.a, p.b, p.gamma))
    }
}

/// The angles of a cell of space in degrees: α between b and c, β between a and c, γ between a
/// and b, each a `float`, made of its fields. The crate's ``CellAngles``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/lattices/struct.CellAngles.html>.
///
/// >>> CellAngles(90.0, 90.0, 120.0).is_cell()
/// True
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys.lattices", frozen, eq)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct CellAngles(pub(crate) CrateCellAngles);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CellAngles {
    /// The angles of the fields `alpha`, `beta` and `gamma` in degrees, each a `float` (an `int`
    /// as the `float` of its value).
    ///
    /// Raises `TypeError` for a field that is no number, `ValueError` for a sequence or an array
    /// where a number is asked, and `OverflowError` for an `int` that no `float` holds
    /// (``2**53 + 1``) or beyond the 64-bit integers.
    ///
    /// >>> CellAngles(alpha=60, beta=60, gamma=60).alpha
    /// 60.0
    #[new]
    fn new(
        alpha: &Bound<'_, PyAny>,
        beta: &Bound<'_, PyAny>,
        gamma: &Bound<'_, PyAny>,
    ) -> Result<Self> {
        const OPERATION: &str = "CellAngles";
        Ok(Self(CrateCellAngles {
            alpha: parameter(alpha, OPERATION, "alpha")?,
            beta: parameter(beta, OPERATION, "beta")?,
            gamma: parameter(gamma, OPERATION, "gamma")?,
        }))
    }

    /// The angle α between b and c, in degrees.
    ///
    /// >>> CellAngles(80, 90, 100).alpha
    /// 80.0
    #[getter]
    fn alpha(&self) -> f64 {
        self.0.alpha
    }

    /// The angle β between a and c, in degrees.
    ///
    /// >>> CellAngles(80, 90, 100).beta
    /// 90.0
    #[getter]
    fn beta(&self) -> f64 {
        self.0.beta
    }

    /// The angle γ between a and b, in degrees.
    ///
    /// >>> CellAngles(80, 90, 100).gamma
    /// 100.0
    #[getter]
    fn gamma(&self) -> f64 {
        self.0.gamma
    }

    /// Whether the angles belong to a cell: each between 0° and 180°, and the axes not in one
    /// plane (V/(abc) above `FLAT_CELL_RATIO`). The angles alone decide it.
    ///
    /// Raises `NotFiniteError` for an angle that is not finite.
    ///
    /// >>> CellAngles(120, 120, 120).is_cell()
    /// False
    fn is_cell(&self) -> Result<bool> {
        self.0.is_cell().of("CellAngles.is_cell")
    }

    /// The fields, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let p = &self.0;
        Ok(format!(
            "CellAngles(alpha={}, beta={}, gamma={})",
            written(py, p.alpha)?,
            written(py, p.beta)?,
            written(py, p.gamma)?
        ))
    }

    /// The class and the fields, which its constructor takes, by which `pickle` and `copy` make
    /// the angles again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> (Bound<'py, PyType>, (f64, f64, f64)) {
        let p = slf.get().0;
        (slf.get_type(), (p.alpha, p.beta, p.gamma))
    }
}

/// The restrictions that a point group in a setting puts on the parameters of its cell (ITA 2016
/// Table 2.1.1.1, p. 143): the parameters to be determined, the sets of parameters that are
/// equal, the angles fixed with their values in degrees, and the angles conventionally taken
/// non-acute, each a member of `CellParameter` or `CellAngle`. A result that only the crate makes.
/// The crate's ``CellRestrictions``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/lattices/struct.CellRestrictions.html>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> restrictions = CrystalClass.FourOverMmm.standard_setting().cell_restrictions()
/// >>> [str(p) for p in restrictions.parameters], restrictions.equal_parameters
/// (['a', 'c'], [[<CellParameter.A: 'a'>, <CellParameter.B: 'b'>]])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys.lattices", frozen, eq)]
#[derive(Clone, PartialEq)]
pub(crate) struct CellRestrictions(pub(crate) CrateCellRestrictions);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CellRestrictions {
    /// The parameters to be determined, members of `CellParameter`.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.standard_setting().cell_restrictions().parameters
    /// [<CellParameter.A: 'a'>, <CellParameter.B: 'b'>, <CellParameter.C: 'c'>]
    #[getter]
    fn parameters<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.0.parameters.iter(), |p| p.object(py))
    }

    /// The sets of parameters that are equal, each a list of members of `CellParameter`.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.MBar3M.standard_setting().cell_restrictions().equal_parameters
    /// [[<CellParameter.A: 'a'>, <CellParameter.B: 'b'>, <CellParameter.C: 'c'>]]
    #[getter]
    fn equal_parameters<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.0.equal_parameters.iter(), |set| {
            list(py, set.iter(), |p| p.object(py))
        })
    }

    /// The angles fixed, each a member of `CellAngle` with its value in degrees.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.Six.standard_setting().cell_restrictions().fixed_angles
    /// [(<CellAngle.Gamma: 'γ'>, 120.0)]
    #[getter]
    fn fixed_angles<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.0.fixed_angles.iter(), |(angle, value)| {
            Ok(pyo3::types::PyTuple::new(py, [angle.object(py)?, object(py, *value)?])?.into_any())
        })
    }

    /// The angles conventionally taken non-acute, at least 90° (ITA 2016 Table 2.1.1.1, p. 143,
    /// footnote §), members of `CellAngle`.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.TwoOverM.standard_setting().cell_restrictions().non_acute_angles
    /// [<CellAngle.Beta: 'β'>]
    #[getter]
    fn non_acute_angles<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.0.non_acute_angles.iter(), |a| a.object(py))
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
            "CellRestrictions(parameters={}, equal_parameters={}, fixed_angles={}, \
             non_acute_angles={})",
            self.parameters(py)?.repr()?,
            self.equal_parameters(py)?.repr()?,
            self.fixed_angles(py)?.repr()?,
            self.non_acute_angles(py)?.repr()?
        ))
    }
}

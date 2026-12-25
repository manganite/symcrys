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
    GivenAs, Keyword, MatrixInput, Of, Place, Refusal, Result, Takes, VectorInput, by_dimension,
    dimension, float, instance, instances, list, matrix_result, not_asked_of, object,
    other_dimension, tolerance_of, vector_result,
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

/// A basis of a lattice in Cartesian coordinates, its edge vectors the columns of a matrix.
///
/// The edge vectors are a, b, c in space, a and b in the plane, a on the line. The basis gives the
/// metric tensor, the volume of the cell, the reciprocal basis, the Cartesian vectors of directions
/// and of the normals of faces, the coefficients of a Cartesian vector, the angles between
/// directions and between faces, the parameters of the cell, and which operations are symmetries of
/// the lattice. It is made from its matrix, from the parameters of a cell
/// (`CellParameters.lattice_basis`) or for a setting (`Setting.lattice_basis`).
///
/// Parameters
/// ----------
/// basis : array_like of float
///     The edge vectors, the columns of a square matrix of 1, 2 or 3 rows, in any unit of length.
///
/// Raises
/// ------
/// SingularError
///     For a zero edge vector, for edge vectors on one line or in one plane, or so nearly that
///     V/(abc) is at most 10⁻⁶ (`symcrys.tolerances.FLAT_CELL_RATIO`).
/// NotFiniteError
///     For an entry that is not finite.
/// OutOfRangeError
///     For an edge longer than the largest `float`.
/// OverflowError
///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``, or beyond the 64-bit
///     integers.
/// ValueError
///     For a matrix that is not square of 1, 2 or 3 rows.
/// TypeError
///     For an entry that is neither a `float` nor an `int`.
///
/// See Also
/// --------
/// symcrys.lattices.CellParameters : The edge lengths and angles of a cell of space.
/// symcrys.lattices.PlaneCellParameters : Those of a cell of the plane.
///
/// Notes
/// -----
/// The lattice is the one the basis spans; the basis of a centred cell spans the lattice of its
/// corners alone.
///
/// Guide: <https://manganite.github.io/symcrys/lattices.html#the-basis-of-a-lattice>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#cartesian-axes-and-the-reciprocal-lattice>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tolerances>.
///
/// Examples
/// --------
/// The tetragonal cell of rutile, a = 4.594 Å and c = 2.959 Å, from its edge vectors. The direction
/// [101] and the normal of the face (101) are not parallel:
///
/// >>> from symcrys import Hkl, Uvw
/// >>> from symcrys.lattices import LatticeBasis
/// >>> rutile = LatticeBasis(
/// ...     [[4.594, 0, 0], [0, 4.594, 0], [0, 0, 2.959]]
/// ... )
/// >>> rutile.direction(Uvw(1, 0, 1)).round(3)
/// array([0.841, 0.   , 0.541])
/// >>> rutile.face_normal(Hkl(1, 0, 1)).round(3)
/// array([0.541, 0.   , 0.841])
///
/// The hexagonal lattice of graphene, a = 2.46 Å, from the parameters of its cell, and its metric
/// tensor:
///
/// >>> from symcrys.lattices import PlaneCellParameters
/// >>> graphene = PlaneCellParameters(2.46, 2.46, 120).lattice_basis()
/// >>> graphene.metric().round(4)
/// array([[ 6.0516, -3.0258],
///        [-3.0258,  6.0516]])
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
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(basis: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "LatticeBasis";
        let place = Place::argument(OPERATION, "basis");
        let basis = MatrixInput::read(basis, place, Takes::Real)?;
        let n = dimension(basis.len(), place, GivenAs::Rows)?;
        by_dimension!(n, made(basis, OPERATION)).map(Self)
    }

    /// The edge vectors, the columns of a Cartesian matrix.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The matrix.
    ///
    /// Examples
    /// --------
    /// A cell with the angle 120°, with a along x. The second column is b:
    ///
    /// >>> from symcrys.lattices import PlaneCellParameters
    /// >>> basis = PlaneCellParameters(2.0, 2.0, 120).lattice_basis()
    /// >>> basis.basis().round(3)
    /// array([[ 2.   , -1.   ],
    ///        [ 0.   ,  1.732]])
    fn basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyBasis, |b| matrix_result(py, b.basis()))
    }

    /// The metric tensor G: the scalar products of the edge vectors, gᵢⱼ = aᵢ · aⱼ.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The symmetric matrix, in the square of the unit of length.
    ///
    /// Raises
    /// ------
    /// OutOfRangeError
    ///     For an entry too large for a `float`, or one not zero that a `float` rounds to zero.
    ///
    /// See Also
    /// --------
    /// symcrys.CoordinateChange.metric : The metric tensor in another basis.
    ///
    /// Examples
    /// --------
    /// A hexagonal cell with a = 4 and c = 6: a² and c² on the diagonal, and a·b = a² cos 120°:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> cell = CellParameters(4.0, 4.0, 6.0, 90, 90, 120)
    /// >>> g = cell.lattice_basis().metric()
    /// >>> g
    /// array([[16., -8.,  0.],
    ///        [-8., 16.,  0.],
    ///        [ 0.,  0., 36.]])
    ///
    /// The length of the lattice vector [111] from it, the root of uᵀGu:
    ///
    /// >>> import numpy as np
    /// >>> u = np.array([1, 1, 1])
    /// >>> round(float(np.sqrt(u @ g @ u)), 3)
    /// 7.211
    fn metric<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyBasis, |b| matrix_result(
            py,
            &b.metric().of("LatticeBasis.metric")?
        ))
    }

    /// The volume V of the cell, in the plane its area, on a line its length.
    ///
    /// Returns
    /// -------
    /// float
    ///     The volume, positive whatever the handedness of the basis, in the unit of length cubed
    ///     (squared in the plane).
    ///
    /// Raises
    /// ------
    /// OutOfRangeError
    ///     For a volume too large for a `float`, or so small that a `float` rounds it to zero.
    ///
    /// Notes
    /// -----
    /// Over the product of the edge lengths, V/(abc), it says how flat the cell is: 1 for
    /// perpendicular edges, 0 for edges in one plane. This is the volume where the edges have the
    /// length 1.
    ///
    /// Examples
    /// --------
    /// The density of quartz in g/cm³, from its cell in Å, which holds three SiO₂ of 60.084 g/mol
    /// each:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> quartz = CellParameters(4.913, 4.913, 5.405, 90, 90, 120)
    /// >>> volume = quartz.lattice_basis().volume()
    /// >>> round(volume, 2)
    /// 112.98
    /// >>> round(3 * 60.084 / 6.02214076e23 / (volume * 1e-24), 2)
    /// 2.65
    fn volume(&self) -> Result<f64> {
        with_dimension!(&self.0, AnyBasis, |b| b.volume().of("LatticeBasis.volume"))
    }

    /// The reciprocal basis: its vectors a*, b*, c*, the columns of a Cartesian matrix, with aᵢ ·
    /// a*ⱼ = 1 for i = j and 0 otherwise, without the factor 2π.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The matrix, in the inverse of the unit of length.
    ///
    /// Raises
    /// ------
    /// OutOfRangeError
    ///     For an entry beyond the range of a `float`.
    ///
    /// Examples
    /// --------
    /// The reciprocal vectors of a rectangular lattice have the lengths 1/a and 1/b:
    ///
    /// >>> from symcrys.lattices import LatticeBasis
    /// >>> LatticeBasis([[2.0, 0.0], [0.0, 4.0]]).reciprocal()
    /// array([[0.5 , 0.  ],
    ///        [0.  , 0.25]])
    ///
    /// The spacing of the lattice planes (111) of silicon, a = 5.431 Å, the inverse of the length
    /// of h a* + k b* + l c*:
    ///
    /// >>> import numpy as np
    /// >>> from symcrys.lattices import CellParameters
    /// >>> silicon = CellParameters(5.431, 5.431, 5.431, 90, 90, 90)
    /// >>> vector = silicon.lattice_basis().reciprocal() @ [1, 1, 1]
    /// >>> round(1 / float(np.linalg.norm(vector)), 3)
    /// 3.136
    fn reciprocal<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyBasis, |b| matrix_result(
            py,
            &b.reciprocal().of("LatticeBasis.reciprocal")?
        ))
    }

    /// The Cartesian unit vector along a direction [uvw].
    ///
    /// Parameters
    /// ----------
    /// uvw : Uvw or array_like
    ///     The direction, a `Uvw` or a vector by its coefficients in the basis, exact, `int` and
    ///     `Fraction`, or in floating point, `float`.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The vector, of the length 1.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// NotFiniteError
    ///     For a coefficient that is not finite.
    /// OverflowError
    ///     For an array with an integer or a part of a fraction of magnitude 2⁶³ or more, or,
    ///     beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value of another type, or a vector that mixes `Fraction` and `float`.
    ///
    /// See Also
    /// --------
    /// LatticeBasis.face_normal : The normal of a face.
    /// LatticeBasis.direct_coefficients : The way back.
    ///
    /// Examples
    /// --------
    /// The body diagonal of a cube:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.lattices import CellParameters
    /// >>> cube = CellParameters(1, 1, 1, 90, 90, 90).lattice_basis()
    /// >>> cube.direction(Uvw(1, 1, 1)).round(3)
    /// array([0.577, 0.577, 0.577])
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

    /// The Cartesian unit vector normal to a face (hkl), along h a* + k b* + l c*.
    ///
    /// Parameters
    /// ----------
    /// hkl : Hkl or array_like
    ///     The face, an `Hkl` or a vector by its coefficients in the reciprocal basis, exact, `int`
    ///     and `Fraction`, or in floating point, `float`.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The vector, of the length 1.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// NotFiniteError
    ///     For a coefficient that is not finite.
    /// OverflowError
    ///     For an array with an integer or a part of a fraction of magnitude 2⁶³ or more, or,
    ///     beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value of another type, or a vector that mixes `Fraction` and `float`.
    ///
    /// See Also
    /// --------
    /// LatticeBasis.direction : The vector along a direction.
    /// LatticeBasis.reciprocal_coefficients : The way back.
    ///
    /// Examples
    /// --------
    /// On hexagonal axes the normal of the face (100) is not along a, the x axis, but at 30° from
    /// it:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.lattices import CellParameters
    /// >>> hexagonal = CellParameters(1, 1, 1, 90, 90, 120).lattice_basis()
    /// >>> hexagonal.face_normal(Hkl(1, 0, 0)).round(3)
    /// array([0.866, 0.5  , 0.   ])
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

    /// The coefficients u, v, w of a Cartesian vector in the basis: the way back from `direction`.
    ///
    /// The vector is u a + v b + w c.
    ///
    /// Parameters
    /// ----------
    /// vector : array_like of float or int
    ///     The vector.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The coefficients, those of the vector with its length, in general no integers. A coefficient
    ///     that vanishes can be left as a rounding error.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a component that is not finite.
    /// OutOfRangeError
    ///     For a coefficient beyond the range of a `float`, or one not zero that would round to zero.
    /// OverflowError
    ///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value that is no array-like of `float` and `int`.
    ///
    /// See Also
    /// --------
    /// LatticeBasis.reciprocal_coefficients : The coefficients in the reciprocal basis.
    /// symcrys.CoordinateChange.direction : The coefficients in another basis.
    ///
    /// Examples
    /// --------
    /// The fractional coordinates of an atom of an orthorhombic cell, given in Å from the origin:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> basis = CellParameters(4, 5, 8, 90, 90, 90).lattice_basis()
    /// >>> basis.direct_coefficients([2, 2.5, 6])
    /// array([0.5 , 0.5 , 0.75])
    fn direct_coefficients<'py>(
        &self,
        py: Python<'py>,
        vector: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "LatticeBasis.direct_coefficients";
        let vector = VectorInput::read(vector, Place::argument(OPERATION, "vector"), Takes::Real)?;
        with_dimension!(&self.0, AnyBasis, |b| vector_result(
            py,
            &b.direct_coefficients(vector.vector(THE_BASIS)?)
                .of(OPERATION)?
        ))
    }

    /// The coefficients h, k, l of a Cartesian vector in the reciprocal basis: the way back from
    /// `face_normal`.
    ///
    /// The vector is h a* + k b* + l c*.
    ///
    /// Parameters
    /// ----------
    /// vector : array_like of float or int
    ///     The vector.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The coefficients, those of the vector with its length, in general no integers. A coefficient
    ///     that vanishes can be left as a rounding error.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a component that is not finite.
    /// OutOfRangeError
    ///     For a coefficient beyond the range of a `float`, or one not zero that would round to zero.
    /// OverflowError
    ///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value that is no array-like of `float` and `int`.
    ///
    /// See Also
    /// --------
    /// LatticeBasis.direct_coefficients : The coefficients in the basis.
    ///
    /// Examples
    /// --------
    /// A scattering vector of a cubic crystal with a = 5 Å, in 1/Å without the factor 2π, and the
    /// indices of its reflection:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> basis = CellParameters(5, 5, 5, 90, 90, 90).lattice_basis()
    /// >>> basis.reciprocal_coefficients([0.2, 0.2, 0.4]).round(3)
    /// array([1., 1., 2.])
    fn reciprocal_coefficients<'py>(
        &self,
        py: Python<'py>,
        vector: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "LatticeBasis.reciprocal_coefficients";
        let vector = VectorInput::read(vector, Place::argument(OPERATION, "vector"), Takes::Real)?;
        with_dimension!(&self.0, AnyBasis, |b| vector_result(
            py,
            &b.reciprocal_coefficients(vector.vector(THE_BASIS)?)
                .of(OPERATION)?
        ))
    }

    /// The angle between two directions `u` and `v` in degrees, from 0° to 180°.
    ///
    /// Parameters
    /// ----------
    /// u, v : Uvw or array_like
    ///     The directions, each a `Uvw` or a vector by its coefficients in the basis, as for
    ///     `direction`.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle. One within the rounding error of a multiple of 30° or 45°, at most 3.7·10⁻⁶°,
    ///     is that multiple exactly: 90, not 89.99999999999999.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// NotFiniteError
    ///     For a coefficient that is not finite.
    /// OverflowError
    ///     For an array with an integer or a part of a fraction of magnitude 2⁶³ or more, or,
    ///     beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value of another type, or a vector that mixes `Fraction` and `float`.
    ///
    /// See Also
    /// --------
    /// LatticeBasis.angle_between_faces : The angle between the normals of two faces.
    ///
    /// Notes
    /// -----
    /// In a cell that is nearly flat, or with edges below about 10⁻³⁰⁹, a multiple of 30° or 45°
    /// may stay as computed.
    ///
    /// Examples
    /// --------
    /// The bonds of silicon and diamond run along the body diagonals of the cube. The angle between
    /// two of them is the tetrahedral angle:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.lattices import CellParameters
    /// >>> cube = CellParameters(1, 1, 1, 90, 90, 90).lattice_basis()
    /// >>> angle = cube.angle_between_directions(Uvw(1, 1, 1), Uvw(1, -1, -1))
    /// >>> round(angle, 2)
    /// 109.47
    ///
    /// In the hexagonal cell of corundum [110] and [-110] are perpendicular:
    ///
    /// >>> corundum = CellParameters(4.76, 4.76, 12.99, 90, 90, 120)
    /// >>> basis = corundum.lattice_basis()
    /// >>> basis.angle_between_directions(Uvw(1, 1, 0), Uvw(-1, 1, 0))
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

    /// The angle between the normals of two faces `h1` and `h2` in degrees, from 0° to 180°: 180°
    /// minus the interior angle between the faces.
    ///
    /// Parameters
    /// ----------
    /// h1, h2 : Hkl or array_like
    ///     The faces, each an `Hkl` or a vector by its coefficients in the reciprocal basis, as for
    ///     `face_normal`.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle. Multiples of 30° and 45° are exact, as for `angle_between_directions`.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// NotFiniteError
    ///     For a coefficient that is not finite.
    /// OverflowError
    ///     For an array with an integer or a part of a fraction of magnitude 2⁶³ or more, or,
    ///     beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value of another type, or a vector that mixes `Fraction` and `float`.
    ///
    /// See Also
    /// --------
    /// LatticeBasis.angle_between_directions : The angle between two directions.
    ///
    /// Examples
    /// --------
    /// Quartz, a = 4.913 Å and c = 5.405 Å: the angle between two neighbouring prism faces, and the
    /// one between a rhombohedron face and the prism face below it, as a goniometer measures them:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.lattices import CellParameters
    /// >>> quartz = CellParameters(4.913, 4.913, 5.405, 90, 90, 120)
    /// >>> basis = quartz.lattice_basis()
    /// >>> basis.angle_between_faces(Hkl(1, 0, 0), Hkl(0, 1, 0))
    /// 60.0
    /// >>> round(basis.angle_between_faces(Hkl(1, 0, 1), Hkl(1, 0, 0)), 2)
    /// 38.21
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

    /// The parameters of the cell of the basis, edge lengths and angles in degrees, whatever its
    /// orientation and handedness: a `CellParameters` of space, a `PlaneCellParameters` of the
    /// plane.
    ///
    /// Returns
    /// -------
    /// CellParameters or PlaneCellParameters
    ///     The parameters. Multiples of 30° and 45° are exact, as for `angle_between_directions`.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a basis of the line, whose cell has no angle.
    ///
    /// Examples
    /// --------
    /// The primitive cell of silicon, a = 5.431 Å, from its edge vectors, half the face diagonals
    /// of the cube. It is a rhombohedron with the angle 60°:
    ///
    /// >>> from symcrys.lattices import LatticeBasis
    /// >>> half = 5.431 / 2
    /// >>> primitive = LatticeBasis(
    /// ...     [[0, half, half], [half, 0, half], [half, half, 0]]
    /// ... )
    /// >>> cell = primitive.parameters()
    /// >>> round(cell.a, 3), cell.alpha
    /// (3.84, 60.0)
    fn parameters<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        match &self.0 {
            AnyBasis::Three(b) => Ok(Bound::new(py, CellParameters(b.parameters()))?.into_any()),
            AnyBasis::Two(b) => Ok(Bound::new(py, PlaneCellParameters(b.parameters()))?.into_any()),
            AnyBasis::One(_) => Err(not_asked_of("LatticeBasis.parameters", "bases", &[2, 3], 1)),
        }
    }

    /// Which operations of a list are symmetries of the lattice, within a tolerance: their indices
    /// in the list, counted from 0 and ascending.
    ///
    /// Parameters
    /// ----------
    /// operations : sequence of SymOp
    ///     Point operations in the basis, all with or all without time reversal, which plays no
    ///     role. An operation with a translation is passed by its linear part.
    /// tolerance : float, optional
    ///     How closely an operation must keep the lengths and angles of the cell: the bound of the
    ///     magnitude of the entries of ``RᵀR`` − 1, with R the operation in Cartesian coordinates.
    ///     Above 0 and below 1 (`symcrys.tolerances.METRIC_TENSORS_TOLERANCE_BOUND`); 10⁻⁵
    ///     (`EPSILON`) where it is not given.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices of the operations with ``WᵀGW`` = G for the matrix W and the metric tensor
    ///     G, within the tolerance.
    ///
    /// Raises
    /// ------
    /// NotClosedError
    ///     Where two operations of the list are symmetries within the tolerance, but their product,
    ///     also in the list, is not: with this tolerance the answer is no group. The error says how
    ///     much the product distorts the cell.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1.
    /// ValueError
    ///     For an operation of another dimension.
    /// TypeError
    ///     For a value that is no sequence of point operations, or for operations with time
    ///     reversal beside others without.
    ///
    /// Notes
    /// -----
    /// A measured cell may need a larger tolerance: at 0.001, two edges at 90° or 120° that an
    /// operation exchanges may differ by 0.04 %, or an angle that it fixes at 90° by
    /// 0.02°, where nothing else deviates. Otherwise a tolerance of six times the largest
    /// deviation, that of an angle in radians, takes the conventional cell, on hexagonal axes for a
    /// rhombohedral lattice and with a monoclinic angle of at most 135°; in the plane four times
    /// are enough.
    ///
    /// The lattice is the one the basis spans: for the basis of a centred cell, whether an
    /// operation also maps the centring onto itself is not asked.
    ///
    /// Examples
    /// --------
    /// Barium titanate is tetragonal at room temperature, a = 3.992 Å and c = 4.036 Å. Of the 48
    /// operations of the cubic class ``m-3m`` its lattice has 16:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> from symcrys.lattices import CellParameters
    /// >>> cell = CellParameters(3.992, 3.992, 4.036, 90, 90, 90)
    /// >>> basis = cell.lattice_basis()
    /// >>> cubic = CrystalClass("m-3m").standard_setting().operations()
    /// >>> len(basis.operations_in_bravais_group(cubic))
    /// 16
    ///
    /// Its edges differ by about 1 %, so that within a tolerance of 0.03 the lattice is cubic:
    ///
    /// >>> len(basis.operations_in_bravais_group(cubic, tolerance=0.03))
    /// 48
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
        <CrateBasis<N>>::pick(&given.0)
            .copied()
            .ok_or_else(|| other_dimension(place, given.0.dimension(), what, N))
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
                "{}: {at} is {}, where symcrys takes point operations: pass its linear part",
                place.operation,
                kind_text(magnetic, affine)
            )));
        }
        if m != n {
            return Err(other_dimension(at, m, THE_BASIS, n));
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

/// The parameters of a unit cell of space: the lengths of its edges a, b, c, in one unit, and its
/// angles α, β, γ in degrees.
///
/// Parameters
/// ----------
/// a, b, c : float
///     The lengths of the edges, in one unit.
/// alpha, beta, gamma : float
///     The angles in degrees: α between b and c, β between a and c, γ between a and b.
///
/// Raises
/// ------
/// OverflowError
///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``, or beyond the 64-bit
///     integers.
/// ValueError
///     For an array in place of a number.
/// TypeError
///     For a value that is no number.
///
/// See Also
/// --------
/// symcrys.lattices.PlaneCellParameters : The parameters of a cell of the plane.
/// symcrys.Setting.cell_restrictions : What the symmetry fixes of them.
///
/// Notes
/// -----
/// Any numbers are accepted; whether they form a cell, `lattice_basis` checks.
///
/// Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#cartesian-axes-and-the-reciprocal-lattice>.
///
/// Examples
/// --------
/// The monoclinic cell of baddeleyite, ZrO₂, in Å, and its volume in Å³:
///
/// >>> from symcrys.lattices import CellParameters
/// >>> cell = CellParameters(5.151, 5.212, 5.317, 90, 99.23, 90)
/// >>> round(cell.lattice_basis().volume(), 1)
/// 140.9
///
/// The parameters by name, here of a tetragonal cell:
///
/// >>> CellParameters(a=4.6, b=4.6, c=3, alpha=90, beta=90, gamma=90)
/// CellParameters(a=4.6, b=4.6, c=3.0, alpha=90.0, beta=90.0, gamma=90.0)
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
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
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
    /// Returns
    /// -------
    /// float
    ///     The length, in the unit of the caller.
    ///
    /// Examples
    /// --------
    /// The edge a of an orthorhombic cell:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> CellParameters(4.0, 5.0, 6.0, 90, 90, 90).a
    /// 4.0
    #[getter]
    fn a(&self) -> f64 {
        self.0.a
    }

    /// The length of b.
    ///
    /// Returns
    /// -------
    /// float
    ///     The length, in the unit of the caller.
    ///
    /// Examples
    /// --------
    /// The edge b of an orthorhombic cell:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> CellParameters(4.0, 5.0, 6.0, 90, 90, 90).b
    /// 5.0
    #[getter]
    fn b(&self) -> f64 {
        self.0.b
    }

    /// The length of c.
    ///
    /// Returns
    /// -------
    /// float
    ///     The length, in the unit of the caller.
    ///
    /// Examples
    /// --------
    /// The edge c of an orthorhombic cell:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> CellParameters(4.0, 5.0, 6.0, 90, 90, 90).c
    /// 6.0
    #[getter]
    fn c(&self) -> f64 {
        self.0.c
    }

    /// The angle α between b and c, in degrees.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle.
    ///
    /// Examples
    /// --------
    /// The angle α of a triclinic cell:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> CellParameters(4.0, 5.0, 6.0, 80, 95, 100).alpha
    /// 80.0
    #[getter]
    fn alpha(&self) -> f64 {
        self.0.alpha
    }

    /// The angle β between a and c, in degrees.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle.
    ///
    /// Examples
    /// --------
    /// The monoclinic angle of a cell with unique axis b:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> CellParameters(4.0, 5.0, 6.0, 90, 95, 90).beta
    /// 95.0
    #[getter]
    fn beta(&self) -> f64 {
        self.0.beta
    }

    /// The angle γ between a and b, in degrees.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle.
    ///
    /// Examples
    /// --------
    /// The angle γ of a hexagonal cell:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> CellParameters(4.0, 4.0, 6.0, 90, 90, 120).gamma
    /// 120.0
    #[getter]
    fn gamma(&self) -> f64 {
        self.0.gamma
    }

    /// The basis of the cell in Cartesian coordinates: a along x, b in the xy plane with y > 0, c
    /// on the side of +z, so that z is along c*.
    ///
    /// Returns
    /// -------
    /// LatticeBasis
    ///     The basis, its edge vectors in the unit of the lengths.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     For an edge length that is not positive or angles that give no cell
    ///     (`CellAngles.is_cell`).
    /// NotFiniteError
    ///     For a parameter that is not finite.
    /// SingularError
    ///     For a cell so flat that rounding makes its basis degenerate.
    /// OutOfRangeError
    ///     For a basis beyond the range of a `float`.
    ///
    /// See Also
    /// --------
    /// symcrys.Setting.lattice_basis : The basis of a cell on the axes of a setting.
    ///
    /// Examples
    /// --------
    /// A monoclinic cell with β = 100°. The first column is a, along x, the last one c, which leans
    /// towards −x:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> basis = CellParameters(4.0, 5.0, 6.0, 90, 100, 90).lattice_basis()
    /// >>> basis.basis().round(3)
    /// array([[ 4.   ,  0.   , -1.042],
    ///        [ 0.   ,  5.   ,  0.   ],
    ///        [ 0.   ,  0.   ,  5.909]])
    fn lattice_basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        LatticeBasis::result(
            py,
            self.0.lattice_basis().of("CellParameters.lattice_basis")?,
        )
    }

    /// The three angles of the cell.
    ///
    /// Returns
    /// -------
    /// CellAngles
    ///     The angles, which also answer whether a cell with them exists.
    ///
    /// Examples
    /// --------
    /// The angles of a hexagonal cell:
    ///
    /// >>> from symcrys.lattices import CellParameters
    /// >>> CellParameters(4.0, 4.0, 6.0, 90, 90, 120).angles()
    /// CellAngles(alpha=90.0, beta=90.0, gamma=120.0)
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

/// The parameters of a unit cell of the plane: the lengths of its edges a and b, in one unit, and
/// the angle γ between them in degrees.
///
/// Parameters
/// ----------
/// a, b : float
///     The lengths of the edges, in one unit.
/// gamma : float
///     The angle between them in degrees.
///
/// Raises
/// ------
/// OverflowError
///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``, or beyond the 64-bit
///     integers.
/// ValueError
///     For an array in place of a number.
/// TypeError
///     For a value that is no number.
///
/// See Also
/// --------
/// symcrys.lattices.CellParameters : The parameters of a cell of space.
///
/// Notes
/// -----
/// Any numbers are accepted; whether they form a cell, `lattice_basis` checks.
///
/// Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#cartesian-axes-and-the-reciprocal-lattice>.
///
/// Examples
/// --------
/// The hexagonal cell of graphene, a = b = 2.46 Å, and its area in Å²:
///
/// >>> from symcrys.lattices import PlaneCellParameters
/// >>> graphene = PlaneCellParameters(2.46, 2.46, 120)
/// >>> round(graphene.lattice_basis().volume(), 3)
/// 5.241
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
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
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
    /// Returns
    /// -------
    /// float
    ///     The length, in the unit of the caller.
    ///
    /// Examples
    /// --------
    /// The edge a of a rectangular cell:
    ///
    /// >>> from symcrys.lattices import PlaneCellParameters
    /// >>> PlaneCellParameters(3.0, 4.0, 90).a
    /// 3.0
    #[getter]
    fn a(&self) -> f64 {
        self.0.a
    }

    /// The length of b.
    ///
    /// Returns
    /// -------
    /// float
    ///     The length, in the unit of the caller.
    ///
    /// Examples
    /// --------
    /// The edge b of a rectangular cell:
    ///
    /// >>> from symcrys.lattices import PlaneCellParameters
    /// >>> PlaneCellParameters(3.0, 4.0, 90).b
    /// 4.0
    #[getter]
    fn b(&self) -> f64 {
        self.0.b
    }

    /// The angle γ between a and b, in degrees.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle.
    ///
    /// Examples
    /// --------
    /// The angle of a hexagonal cell:
    ///
    /// >>> from symcrys.lattices import PlaneCellParameters
    /// >>> PlaneCellParameters(3.0, 3.0, 120).gamma
    /// 120.0
    #[getter]
    fn gamma(&self) -> f64 {
        self.0.gamma
    }

    /// The basis of the cell in Cartesian coordinates: a along x, b at the angle γ from it with y >
    /// 0.
    ///
    /// Returns
    /// -------
    /// LatticeBasis
    ///     The basis, its edge vectors in the unit of the lengths.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     For an edge length that is not positive or an angle that gives no cell.
    /// NotFiniteError
    ///     For a parameter that is not finite.
    /// SingularError
    ///     For a cell so flat that rounding makes its basis degenerate.
    /// OutOfRangeError
    ///     For a basis beyond the range of a `float`.
    ///
    /// Examples
    /// --------
    /// The basis of a rectangular cell:
    ///
    /// >>> from symcrys.lattices import PlaneCellParameters
    /// >>> PlaneCellParameters(3.0, 4.0, 90).lattice_basis().basis()
    /// array([[3., 0.],
    ///        [0., 4.]])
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

/// The angles of a unit cell in degrees: α between b and c, β between a and c, γ between a and b.
///
/// Parameters
/// ----------
/// alpha, beta, gamma : float
///     The angles in degrees.
///
/// Raises
/// ------
/// OverflowError
///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``, or beyond the 64-bit
///     integers.
/// ValueError
///     For an array in place of a number.
/// TypeError
///     For a value that is no number.
///
/// See Also
/// --------
/// symcrys.lattices.CellParameters : The angles with the lengths of the edges.
///
/// Notes
/// -----
/// Any numbers are accepted; whether they belong to a cell, `is_cell` answers.
///
/// Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.
///
/// Examples
/// --------
/// The angles of the primitive cell of a cubic F lattice belong to a cell, three angles of 120° do
/// not:
///
/// >>> from symcrys.lattices import CellAngles
/// >>> CellAngles(60, 60, 60).is_cell()
/// True
/// >>> CellAngles(120, 120, 120).is_cell()
/// False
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
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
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
    /// Returns
    /// -------
    /// float
    ///     The angle.
    ///
    /// Examples
    /// --------
    /// The angle α of a triclinic cell:
    ///
    /// >>> from symcrys.lattices import CellAngles
    /// >>> CellAngles(80, 95, 100).alpha
    /// 80.0
    #[getter]
    fn alpha(&self) -> f64 {
        self.0.alpha
    }

    /// The angle β between a and c, in degrees.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle.
    ///
    /// Examples
    /// --------
    /// The angle β of a triclinic cell:
    ///
    /// >>> from symcrys.lattices import CellAngles
    /// >>> CellAngles(80, 95, 100).beta
    /// 95.0
    #[getter]
    fn beta(&self) -> f64 {
        self.0.beta
    }

    /// The angle γ between a and b, in degrees.
    ///
    /// Returns
    /// -------
    /// float
    ///     The angle.
    ///
    /// Examples
    /// --------
    /// The angle γ of a triclinic cell:
    ///
    /// >>> from symcrys.lattices import CellAngles
    /// >>> CellAngles(80, 95, 100).gamma
    /// 100.0
    #[getter]
    fn gamma(&self) -> f64 {
        self.0.gamma
    }

    /// Whether a cell with these angles exists: each lies between 0° and 180°, their sum is below
    /// 360°, and each is below the sum of the other two.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `False` also at these limits, where the three edges lie in one plane, and for angles so
    ///     near them that V/(abc) is at most 10⁻⁶ (`symcrys.tolerances.FLAT_CELL_RATIO`).
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For an angle that is not finite.
    ///
    /// Notes
    /// -----
    /// `CellParameters.lattice_basis` can still refuse a cell just above the limit.
    ///
    /// Examples
    /// --------
    /// The angles of a triclinic cell, and three of which one is above the sum of the others:
    ///
    /// >>> from symcrys.lattices import CellAngles
    /// >>> CellAngles(80, 95, 100).is_cell()
    /// True
    /// >>> CellAngles(40, 50, 100).is_cell()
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

/// What a point group in a setting fixes of the parameters of its conventional cell, and what is
/// left to be determined.
///
/// Given by `Setting.cell_restrictions`. For a tetragonal crystal, a and c are to be determined, a
/// = b, and the three angles are 90°.
///
/// See Also
/// --------
/// symcrys.lattices.CellParameters : The parameters themselves.
///
/// Notes
/// -----
/// The cell is that of the axes of the setting, for a trigonal group hexagonal or rhombohedral
/// ones. Each list is in the order a, b, c, α, β, γ.
///
/// Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.
///
/// Examples
/// --------
/// The cell of a tetragonal crystal, such as rutile, is determined by a and c:
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("4/mmm").standard_setting()
/// >>> restrictions = setting.cell_restrictions()
/// >>> [str(p) for p in restrictions.parameters]
/// ['a', 'c']
/// >>> [[str(p) for p in equal] for equal in restrictions.equal_parameters]
/// [['a', 'b']]
/// >>> [(str(angle), value) for angle, value in restrictions.fixed_angles]
/// [('α', 90.0), ('β', 90.0), ('γ', 90.0)]
///
/// A trigonal crystal such as calcite has a and c on hexagonal axes, a and α on rhombohedral ones:
///
/// >>> for setting in CrystalClass("-3m").settings():
/// ...     parameters = setting.cell_restrictions().parameters
/// ...     print(setting.axes(), [str(p) for p in parameters])
/// hexagonal axes ['a', 'c']
/// hexagonal axes ['a', 'c']
/// rhombohedral axes ['a', 'α']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys.lattices", frozen, eq)]
#[derive(Clone, PartialEq)]
pub(crate) struct CellRestrictions(pub(crate) CrateCellRestrictions);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CellRestrictions {
    /// The parameters left to be determined, such as a and c of a tetragonal cell.
    ///
    /// Returns
    /// -------
    /// list of CellParameter
    ///     The parameters, of equal ones the first.
    ///
    /// Examples
    /// --------
    /// A monoclinic cell with unique axis b has four:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("2/m").standard_setting()
    /// >>> [str(p) for p in setting.cell_restrictions().parameters]
    /// ['a', 'b', 'c', 'β']
    #[getter]
    fn parameters<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.0.parameters.iter(), |p| p.object(py))
    }

    /// The sets of parameters that are equal, such as a and b of a tetragonal cell.
    ///
    /// Returns
    /// -------
    /// list of list of CellParameter
    ///     The sets; an empty list where no two parameters are equal.
    ///
    /// Examples
    /// --------
    /// On rhombohedral axes the three edges are equal, and so are the three angles:
    ///
    /// >>> from symcrys import Setting
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = Setting(CrystalClass, "-3m, rhombohedral axes")
    /// >>> for equal in setting.cell_restrictions().equal_parameters:
    /// ...     print(*equal)
    /// a b c
    /// α β γ
    #[getter]
    fn equal_parameters<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.0.equal_parameters.iter(), |set| {
            list(py, set.iter(), |p| p.object(py))
        })
    }

    /// The angles that are fixed, each with its value in degrees, such as γ = 120° of a hexagonal
    /// cell.
    ///
    /// Returns
    /// -------
    /// list of tuple of CellAngle and float
    ///     The angles with their values.
    ///
    /// Examples
    /// --------
    /// The angles of a hexagonal crystal:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("6/mmm").standard_setting()
    /// >>> for angle, value in setting.cell_restrictions().fixed_angles:
    /// ...     print(angle, value)
    /// α 90.0
    /// β 90.0
    /// γ 120.0
    #[getter]
    fn fixed_angles<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.0.fixed_angles.iter(), |(angle, value)| {
            Ok(pyo3::types::PyTuple::new(py, [angle.object(py)?, object(py, *value)?])?.into_any())
        })
    }

    /// The angles that by convention are chosen to be at least 90°, such as β of a monoclinic cell
    /// with unique axis b.
    ///
    /// Returns
    /// -------
    /// list of CellAngle
    ///     The one angle to be determined of a monoclinic cell, and of an oblique one of the plane;
    ///     otherwise the list is empty, also for a triclinic cell.
    ///
    /// Examples
    /// --------
    /// The monoclinic angle in the three settings of the class ``2/m``, with unique axis b, c and
    /// a:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for setting in CrystalClass("2/m").settings():
    /// ...     angles = setting.cell_restrictions().non_acute_angles
    /// ...     print(setting.full_symbol(), "|", *angles)
    /// 1 2/m 1 | β
    /// 1 1 2/m | γ
    /// 2/m 1 1 | α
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

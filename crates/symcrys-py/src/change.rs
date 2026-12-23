//! `CoordinateChange`, a change of the coordinate system (P, p), as a class of the package that
//! holds the crate's value of its dimension (`crates/MAPPING.md`, "Changes of coordinates").

use pyo3::prelude::{Bound, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use pyo3::types::PyType;
use symcrys::{CoordinateChange as Change, Hkl as CrateHkl, Rational, Tolerance, Uvw as CrateUvw};

use crate::boundary::{
    GivenAs, Keyword, Kind, MatrixInput, Of, Place, Result, Takes, VectorInput, by_dimension,
    count, dimension, instance, matrix_result, other_dimension, text, tolerance_of, vector_result,
};
use crate::dimensions::{Pick, dimensional, with_dimension};
use crate::indices::{AnyHkl, AnyUvw};
use crate::vectors::{direct, reciprocal, with_coefficients};

dimensional!(
    /// The crate's change of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq)]
    AnyChange(Change)
);

/// What a refusal of the length of an argument names as of the dimension of the change.
const THE_CHANGE: &str = "the change of coordinates";

/// The dimension of the matrix `linear` of a caller, 1, 2 or 3.
fn dimension_of(linear: &MatrixInput<'_>, place: Place<'_>) -> Result<usize> {
    dimension(linear.len(), place, GivenAs::Rows)
}

/// The change (P, p) of the exact `linear` and `shift`, of the dimension `N` of `linear`.
fn exact<const N: usize>(
    linear: MatrixInput<'_>,
    shift: Option<VectorInput<'_>>,
    operation: &'static str,
) -> Result<AnyChange>
where
    Change<N>: Into<AnyChange>,
{
    let p = linear.matrix::<Rational, N>(THE_CHANGE)?;
    let change = match shift {
        Some(shift) => Change::new(p, shift.vector::<Rational, N>(THE_CHANGE)?),
        None => Change::from_linear(p),
    };
    Ok(change.of(operation)?.into())
}

/// The change (P, p) read from the floating-point `linear` and `shift` within `tolerance`.
fn read<const N: usize>(
    linear: MatrixInput<'_>,
    shift: VectorInput<'_>,
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<AnyChange>
where
    Change<N>: Into<AnyChange>,
{
    let p = linear.matrix::<f64, N>(THE_CHANGE)?;
    let p_shift = shift.vector::<f64, N>(THE_CHANGE)?;
    let change = match tolerance {
        Some(t) => Tolerance::try_from(t)
            .and_then(|t| Change::read_with(p, p_shift, t))
            .of(operation)?,
        None => Change::read(p, p_shift).of(operation)?,
    };
    Ok(change.into())
}

/// The identity of the dimension `N`.
fn identity<const N: usize>() -> AnyChange
where
    Change<N>: Into<AnyChange>,
{
    Change::<N>::identity().into()
}

/// The change of the dimension `N` that the crate reads from `text`.
fn parsed<const N: usize>(text: &str) -> symcrys::Result<AnyChange>
where
    Change<N>: Into<AnyChange>,
{
    text.parse::<Change<N>>().map(Into::into)
}

/// The dimension in which the crate is asked for its refusal of a text that it reads in none:
/// the number of the basis vectors, the entries separated by commas before a `;`, three where that
/// number is not 1, 2 or 3 (`crates/MAPPING.md`, decision 4). It decides only the dimension of the
/// error.
fn vectors_of(text: &str) -> usize {
    let basis = text.split(';').next().unwrap_or(text);
    match basis.split(',').count() {
        n @ 1..=3 => n,
        _ => 3,
    }
}

/// The text of the change of the dimension `N`.
fn written<const N: usize>(c: &Change<N>) -> String {
    c.to_string()
}

/// A change of the coordinate system (P, p): to the new basis (a′, b′, c′) = (a, b, c)·P, and to
/// the new origin at p in the old coordinates.
///
/// It gives the new coordinates of points, directions, faces and metric tensors; an operation is
/// changed by `SymOp.transformed`. The columns of P are the new basis vectors in the old basis. A
/// change is made from P and p, from numbers in floating point (`read`) or from its text (`parse`);
/// that between two cells of a lattice is given by `LatticeCell.change_to`.
///
/// Parameters
/// ----------
/// linear : array_like of int and Fraction
///     The matrix P, a square matrix of 1, 2 or 3 rows. Its determinant is not zero; where it is
///     negative, the handedness changes.
/// shift : array_like of int and Fraction
///     The shift of origin p, a component for each row of P.
///
/// Raises
/// ------
/// SingularError
///     For a matrix of the determinant 0.
/// OverflowError
///     For an entry of P, of P⁻¹ or of the shift with a part of magnitude 2⁶³ or more.
/// ValueError
///     For a matrix that is not square of 1, 2 or 3 rows, or a shift of another length.
/// TypeError
///     For an entry that is neither an `int` nor a `Fraction`.
///
/// See Also
/// --------
/// CoordinateChange.from_linear : A change of basis, which keeps the origin.
/// Setting.change_from_standard : The change from the standard setting of a group to another one.
/// symcrys.lattices.LatticeCell.change_to : The change between two cells of a lattice.
///
/// Notes
/// -----
/// P and p are exact fractions, since a change leads from one description of a lattice to another.
/// A shift computed from a structure, such as √2 − 1, is no such fraction; it is subtracted from
/// the points before the change.
///
/// ``str()`` writes the new basis vectors in the old ones, followed by the shift of origin:
/// ``a-b,a+b,2c;0,0,1/2``. A basis vector with fractions is written with one fraction before it,
/// ``1/3(2a+b+c),b,c;0,0,0``.
///
/// Guide: <https://manganite.github.io/symcrys/operations.html#changes-of-coordinates>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.
///
/// Examples
/// --------
/// A cell doubled along c, as an antiferromagnetic order may ask for, with its origin at 0, 0, 1/2
/// of the old cell. The point 0, 0, 1/2 becomes the origin:
///
/// >>> from fractions import Fraction
/// >>> from symcrys import CoordinateChange
/// >>> half = Fraction(1, 2)
/// >>> doubled = CoordinateChange(
/// ...     [[1, 0, 0], [0, 1, 0], [0, 0, 2]], [0, 0, half]
/// ... )
/// >>> str(doubled)
/// 'a,b,2c;0,0,1/2'
/// >>> [str(coordinate) for coordinate in doubled.point([0, 0, half])]
/// ['0', '0', '0']
///
/// The orthohexagonal cell of a hexagonal lattice, from its text. Its axes a and a + 2b are the
/// columns of P:
///
/// >>> orthohexagonal = CoordinateChange.parse("a,a+2b,c")
/// >>> print(orthohexagonal.linear_part().astype(int))
/// [[1 1 0]
///  [0 2 0]
///  [0 0 1]]
///
/// A lattice direction and a face in the new axes:
///
/// >>> from symcrys import Hkl, Uvw
/// >>> [str(u) for u in orthohexagonal.direction(Uvw(1, 2, 0))]
/// ['0', '1', '0']
/// >>> [str(h) for h in orthohexagonal.face(Hkl(1, 0, 0))]
/// ['1', '1', '0']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq)]
#[derive(Clone, PartialEq)]
pub(crate) struct CoordinateChange(pub(crate) AnyChange);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CoordinateChange {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(linear: &Bound<'_, PyAny>, shift: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "CoordinateChange";
        let place = Place::argument(OPERATION, "linear");
        let linear = MatrixInput::read(linear, place, Takes::Exact)?;
        let n = dimension_of(&linear, place)?;
        let shift = VectorInput::read(shift, Place::argument(OPERATION, "shift"), Takes::Exact)?;
        by_dimension!(n, exact(linear, Some(shift), OPERATION)).map(Self)
    }

    /// The change of basis (P, 0) of the matrix P `linear`, which keeps the origin.
    ///
    /// Parameters
    /// ----------
    /// linear : array_like of int and Fraction
    ///     The matrix P, as in the constructor.
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The change, with the shift of origin 0.
    ///
    /// Raises
    /// ------
    /// SingularError
    ///     For a matrix of the determinant 0.
    /// OverflowError
    ///     For an entry of P or of P⁻¹ with a part of magnitude 2⁶³ or more.
    /// ValueError
    ///     For a matrix that is not square of 1, 2 or 3 rows.
    /// TypeError
    ///     For an entry that is neither an `int` nor a `Fraction`.
    ///
    /// Examples
    /// --------
    /// The axes a and b of the plane exchanged. The determinant of P is −1, so that the handedness
    /// changes:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> str(CoordinateChange.from_linear([[0, 1], [1, 0]]))
    /// 'b,a;0,0'
    #[staticmethod]
    fn from_linear(linear: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "CoordinateChange.from_linear";
        let place = Place::argument(OPERATION, "linear");
        let linear = MatrixInput::read(linear, place, Takes::Exact)?;
        let n = dimension_of(&linear, place)?;
        by_dimension!(n, exact(linear, None, OPERATION)).map(Self)
    }

    /// The change of a matrix P and a shift of origin in floating point, read as fractions, the
    /// entries of P within a tolerance.
    ///
    /// Parameters
    /// ----------
    /// linear : array_like of float
    ///     The matrix P. An entry is the fraction it is written to rounding, within 10⁻⁹ and with a
    ///     denominator of at most 1000: 0.6666666667 is 2/3. Otherwise it is the simplest fraction
    ///     within the `tolerance` with a denominator of at most tolerance^(−1/3), 46 at 10⁻⁵:
    ///     0.666667 is 2/3 as well.
    /// shift : array_like of float
    ///     The shift of origin. A component is the fraction it is written to rounding, 0.25 or
    ///     0.3333333333; the tolerance does not hold for it.
    /// tolerance : float, optional
    ///     The largest difference of an entry of P from its fraction, above 0 and below √2/6 ≈
    ///     0.236 (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`); 10⁻⁵ (`EPSILON`) where it is
    ///     not given.
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The change in exact fractions.
    ///
    /// Raises
    /// ------
    /// NotRationalError
    ///     For an entry of P that is no such fraction, such as 0.8660254, the cosine of 30°.
    /// NotWrittenFractionError
    ///     For such a component of the shift.
    /// SingularError
    ///     For a matrix of the determinant 0.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below √2/6.
    /// NotFiniteError
    ///     For a number that is not finite.
    /// OverflowError
    ///     For an entry that does not fit, or an `int` that no `float` holds exactly, such as
    ///     ``2**53 + 1``.
    /// ValueError
    ///     For a matrix that is not square of 1, 2 or 3 rows, or a shift of another length.
    /// TypeError
    ///     For an entry or a tolerance that is neither a `float` nor an `int`.
    ///
    /// See Also
    /// --------
    /// SymOp.read : An operation with a translation part in floating point.
    ///
    /// Notes
    /// -----
    /// A third or a sixth rounded to two or three decimals, such as 0.33 or 0.167, could be meant
    /// as the decimal. In P it is the third or the sixth where that lies within the tolerance,
    /// 0.333 at 10⁻³, and is refused otherwise; in the shift it is refused.
    ///
    /// Examples
    /// --------
    /// The primitive cell of a rhombohedral lattice in its hexagonal axes, with thirds rounded to
    /// six decimals:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> third = 0.333333
    /// >>> change = CoordinateChange.read(
    /// ...     [[2 * third, -third, -third],
    /// ...      [third, third, -2 * third],
    /// ...      [third, third, third]],
    /// ...     [0, 0, 0],
    /// ... )
    /// >>> str(change)
    /// '1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0'
    ///
    /// Thirds rounded to three decimals need a larger tolerance:
    ///
    /// >>> change = CoordinateChange.read([[0.333]], [0.25], tolerance=1e-3)
    /// >>> str(change)
    /// '1/3a;1/4'
    #[staticmethod]
    #[pyo3(signature = (linear, shift, *, tolerance = Keyword::default()))]
    fn read(
        linear: &Bound<'_, PyAny>,
        shift: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Self> {
        const OPERATION: &str = "CoordinateChange.read";
        let place = Place::argument(OPERATION, "linear");
        let linear = MatrixInput::read(linear, place, Takes::Real)?;
        let n = dimension_of(&linear, place)?;
        let shift = VectorInput::read(shift, Place::argument(OPERATION, "shift"), Takes::Real)?;
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        by_dimension!(n, read(linear, shift, tolerance, OPERATION)).map(Self)
    }

    /// The identity of a `dimension`, 1, 2 or 3, which changes neither the basis nor the origin.
    ///
    /// Parameters
    /// ----------
    /// dimension : int
    ///     1, 2 or 3.
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The identity.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a dimension other than 1, 2 and 3.
    /// TypeError
    ///     For a dimension that is no `int`.
    ///
    /// Examples
    /// --------
    /// The identity of space; a change followed by its inverse is this one:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> identity = CoordinateChange.identity(3)
    /// >>> str(identity)
    /// 'a,b,c;0,0,0'
    /// >>> change = CoordinateChange.parse("a-b,a+b,c")
    /// >>> change.then(change.inverse()) == identity
    /// True
    #[staticmethod]
    fn identity(dimension: &Bound<'_, PyAny>) -> Result<Self> {
        let place = Place::argument("CoordinateChange.identity", "dimension");
        let n = self::dimension(count(dimension, place)?, place, GivenAs::Argument)?;
        Ok(Self(by_dimension!(n, identity())))
    }

    /// Reads a change as ``str()`` writes it, ``a-b,a+b,2c;0,0,1/2``, and in the spellings of
    /// print.
    ///
    /// Parameters
    /// ----------
    /// text : str
    ///     The text. The number of basis vectors gives the dimension.
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The change.
    ///
    /// Raises
    /// ------
    /// ParseError
    ///     For any other text.
    /// SingularError
    ///     For basis vectors that are linearly dependent.
    /// DivisionByZeroError
    ///     For a denominator or a divisor of 0.
    /// OverflowError
    ///     For a number that does not fit.
    /// TypeError
    ///     For a text that is no `str`.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.read : A change in floating point.
    ///
    /// Notes
    /// -----
    /// These spellings are read as well, and change no value:
    ///
    /// - the whole in parentheses, ``(a-b,a+b,2c;0,0,1/2)``, and a text without the shift, which is
    ///   then zero, ``a-b,a+b,2c``;
    /// - a fraction on each term, ``1/2a+b``, and a factor before parentheses or a divisor after
    ///   them, ``1/3(2a+b+c)``, ``-(a+b)``, ``(b+c)/2``;
    /// - an overbar over a letter for a minus sign (``b,a,c̄``), a typographic minus sign, and the
    ///   terms of a basis vector in any order;
    /// - white space, but not between two digits, between a digit and a letter, beside a decimal
    ///   point or before an overbar;
    /// - a decimal in the shift, ``a,b;0.25,0``, by the rule of `read`, but decided on the digits
    ///   written: ``0.330`` is 33/100, while the number 0.33 is refused there. A basis vector has
    ///   no decimals.
    ///
    /// Examples
    /// --------
    /// The C-centred cell of twice the volume of a tetragonal cell, turned by 45°. Its volume, in
    /// units of the old one, is the determinant of P:
    ///
    /// >>> import numpy as np
    /// >>> from symcrys import CoordinateChange
    /// >>> change = CoordinateChange.parse("a-b, a+b, c")
    /// >>> str(change)
    /// 'a-b,a+b,c;0,0,0'
    /// >>> round(np.linalg.det(change.linear_part().astype(float)))
    /// 2
    ///
    /// The primitive cell of an F-centred lattice, its axes as sums divided by 2:
    ///
    /// >>> str(CoordinateChange.parse("(b+c)/2,(a+c)/2,(a+b)/2"))
    /// '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'
    ///
    /// A shift of origin in decimals is read as fractions:
    ///
    /// >>> str(CoordinateChange.parse("a,b;0.25,0.330"))
    /// 'a,b;1/4,33/100'
    #[staticmethod]
    fn parse(text: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "CoordinateChange.parse";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        for n in 1..=3 {
            if let Ok(c) = by_dimension!(n, parsed(&text)) {
                return Ok(Self(c));
            }
        }
        by_dimension!(vectors_of(&text), parsed(&text))
            .of(OPERATION)
            .map(Self)
    }

    /// The matrix P, whose columns are the new basis vectors in the old basis, an array of
    /// `Fraction`.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction
    ///     The matrix.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.inverse_linear_part : The matrix P⁻¹.
    ///
    /// Examples
    /// --------
    /// The axes a − b and a + b, the diagonals of a square cell, are the columns of the matrix:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> change = CoordinateChange.parse("a-b,a+b")
    /// >>> change.linear_part()
    /// array([[Fraction(1, 1), Fraction(1, 1)],
    ///        [Fraction(-1, 1), Fraction(1, 1)]], dtype=object)
    fn linear_part<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize>(c: &Change<N>, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            matrix_result(py, c.linear_part())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py))
    }

    /// The matrix P⁻¹, whose columns are the old basis vectors in the new basis, an array of
    /// `Fraction`.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction
    ///     The matrix.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.linear_part : The matrix P.
    /// CoordinateChange.inverse : The change back, with its shift of origin.
    ///
    /// Examples
    /// --------
    /// In the axes a′ = a − b and b′ = a + b, the old axis a is (a′ + b′)/2, the first column:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> change = CoordinateChange.parse("a-b,a+b")
    /// >>> change.inverse_linear_part()
    /// array([[Fraction(1, 2), Fraction(-1, 2)],
    ///        [Fraction(1, 2), Fraction(1, 2)]], dtype=object)
    fn inverse_linear_part<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize>(c: &Change<N>, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            matrix_result(py, c.inverse_linear_part())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py))
    }

    /// The shift of origin p, the new origin in the old coordinates, an array of `Fraction`.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction
    ///     The components along the old basis vectors.
    ///
    /// Examples
    /// --------
    /// A change of the origin alone, to the point 1/4, 1/4, 1/4:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> change = CoordinateChange.parse("a,b,c;1/4,1/4,1/4")
    /// >>> [str(component) for component in change.origin_shift()]
    /// ['1/4', '1/4', '1/4']
    fn origin_shift<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize>(c: &Change<N>, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            vector_result(py, c.origin_shift())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py))
    }

    /// The change back, (P⁻¹, −P⁻¹p).
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The change from the new coordinates to the old ones.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where a component of the shift does not fit.
    ///
    /// Examples
    /// --------
    /// A cell doubled along a with its origin at 1/2, 0, and the change back. The old origin lies
    /// at −1/4, 0 in the new coordinates:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> str(CoordinateChange.parse("2a,b;1/2,0").inverse())
    /// '1/2a,b;-1/4,0'
    fn inverse(&self) -> Result<Self> {
        fn of<const N: usize>(c: &Change<N>) -> Result<AnyChange>
        where
            Change<N>: Into<AnyChange>,
        {
            Ok(c.inverse().of("CoordinateChange.inverse")?.into())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c)).map(Self)
    }

    /// This change followed by `next`, which is given in the coordinates to which this one leads:
    /// (P, p) followed by (P′, p′) is (PP′, p + Pp′).
    ///
    /// Parameters
    /// ----------
    /// next : CoordinateChange
    ///     The second step, in the coordinates after the first, of the same dimension.
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     Both steps in one.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where an entry does not fit.
    /// ValueError
    ///     For a change of another dimension.
    /// TypeError
    ///     For a value that is no `CoordinateChange`.
    ///
    /// See Also
    /// --------
    /// SymOp.compose : The product of two operations.
    ///
    /// Notes
    /// -----
    /// Changes are composed from left to right, the first step first, whereas the product of two
    /// operations (`SymOp.compose`) applies the right one first.
    ///
    /// Examples
    /// --------
    /// A cell doubled along a, and then the diagonals of that cell as axes. The second step calls
    /// the axes 2a and b, to which the first one leads, a and b:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> doubled = CoordinateChange.parse("2a,b")
    /// >>> diagonal = CoordinateChange.parse("a-b,a+b")
    /// >>> str(doubled.then(diagonal))
    /// '2a-b,2a+b;0,0'
    ///
    /// In the other order the cell on the diagonals is doubled:
    ///
    /// >>> str(diagonal.then(doubled))
    /// '2a-2b,a+b;0,0'
    fn then(&self, next: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "CoordinateChange.then";
        fn of<const N: usize>(c: &Change<N>, next: &Bound<'_, PyAny>) -> Result<AnyChange>
        where
            Change<N>: Into<AnyChange> + Pick<AnyChange>,
        {
            let place = Place::argument(OPERATION, "next");
            let next = CoordinateChange::of_dimension::<N>(next, place, "this change")?;
            Ok(c.then(&next).of(OPERATION)?.into())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, next)).map(Self)
    }

    /// The new coordinates of the point `x`, x′ = P⁻¹(x − p), an array-like: exact for `int` and
    /// `Fraction`, in floating point for `float`, also with `int` beside it.
    ///
    /// Parameters
    /// ----------
    /// x : array_like
    ///     The old coordinates of the point: exact, `int` and `Fraction`, or in floating point,
    ///     `float`.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or ndarray of float
    ///     The new coordinates, exact for a point given exactly.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// OutOfRangeError
    ///     Where a new coordinate in floating point exceeds the range of a `float`, or is not zero
    ///     and would round to zero.
    /// OverflowError
    ///     For an integer or a part of a fraction of magnitude 2⁶³ or more, given or in the result,
    ///     or, beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a point of another dimension.
    /// TypeError
    ///     For a value that is no array-like of numbers, or one that mixes `Fraction` and `float`.
    ///
    /// Examples
    /// --------
    /// In a cell doubled along c, the lattice point 0, 0, 1 of the old cell is the point 0, 0, 1/2:
    ///
    /// >>> from symcrys import CoordinateChange
    /// >>> doubled = CoordinateChange.parse("a,b,2c")
    /// >>> [str(coordinate) for coordinate in doubled.point([0, 0, 1])]
    /// ['0', '0', '1/2']
    ///
    /// An atom in floating point, with the origin moved to 1/4, 1/4, 1/4:
    ///
    /// >>> moved = CoordinateChange.parse("a,b,c;1/4,1/4,1/4")
    /// >>> moved.point([0.25, 0.25, 0.75])
    /// array([0. , 0. , 0.5])
    fn point<'py>(&self, py: Python<'py>, x: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CoordinateChange.point";
        fn of<'py, const N: usize>(
            c: &Change<N>,
            py: Python<'py>,
            x: VectorInput<'_>,
        ) -> Result<Bound<'py, PyAny>> {
            match x.kind()? {
                Kind::Exact => {
                    let x = x.vector::<Rational, N>(THE_CHANGE)?;
                    vector_result(py, &c.point(x).of(OPERATION)?)
                }
                Kind::Float => {
                    let x = x.vector::<f64, N>(THE_CHANGE)?;
                    vector_result(py, &c.point(x).of(OPERATION)?)
                }
            }
        }
        let x = VectorInput::read(x, Place::argument(OPERATION, "x"), Takes::Number)?;
        with_dimension!(&self.0, AnyChange, |c| of(c, py, x))
    }

    /// The coefficients of a direction in the new basis, [uvw]′ = P⁻¹[uvw], which a shift of origin
    /// does not change.
    ///
    /// Parameters
    /// ----------
    /// uvw : Uvw or array_like
    ///     The direction, a `Uvw` or a vector by its coefficients in the old basis: exact, `int`
    ///     and `Fraction`, or in floating point, `float`, also with `int` beside it.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or ndarray of float
    ///     The coefficients of the same vector, with its length, exact for a `Uvw` and a vector
    ///     given exactly. They are in general fractions and not coprime; the indices of the lattice
    ///     direction are the coprime integers in this ratio.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a coefficient that is not finite.
    /// OutOfRangeError
    ///     Where a new coefficient in floating point exceeds the range of a `float`, or is not zero
    ///     and would round to zero.
    /// OverflowError
    ///     For an integer or a part of a fraction of magnitude 2⁶³ or more, given or in the result,
    ///     or, beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value of another type, or a vector that mixes `Fraction` and `float`.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.face : The same for a face.
    ///
    /// Examples
    /// --------
    /// With a cell doubled along a, the direction [100] is half the new axis a; its indices are
    /// [100] again, in this ratio:
    ///
    /// >>> from symcrys import CoordinateChange, Uvw
    /// >>> doubled = CoordinateChange.parse("2a,b,c")
    /// >>> [str(u) for u in doubled.direction(Uvw(1, 0, 0))]
    /// ['1/2', '0', '0']
    ///
    /// A vector in floating point, such as the displacement of an atom:
    ///
    /// >>> doubled.direction([0.5, 0.25, 0.0])
    /// array([0.25, 0.25, 0.  ])
    fn direction<'py>(&self, py: Python<'py>, uvw: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CoordinateChange.direction";
        fn of<'py, const N: usize>(
            c: &Change<N>,
            py: Python<'py>,
            uvw: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            CrateUvw<N>: Pick<AnyUvw>,
        {
            let uvw = direct::<N>(uvw, Place::argument(OPERATION, "uvw"), THE_CHANGE)?;
            with_coefficients!(uvw, |v| vector_result(py, &c.direction(v).of(OPERATION)?))
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py, uvw))
    }

    /// The coefficients of a face in the new reciprocal basis, (hkl)′ = (hkl)P, which a shift of
    /// origin does not change.
    ///
    /// Parameters
    /// ----------
    /// hkl : Hkl or array_like
    ///     The face, an `Hkl` or a vector by its coefficients in the old reciprocal basis: exact,
    ///     `int` and `Fraction`, or in floating point, `float`, also with `int` beside it.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or ndarray of float
    ///     The coefficients of the same vector of reciprocal space, exact for an `Hkl` and a vector
    ///     given exactly. They are in general fractions and not coprime; the Miller indices of the
    ///     face are the coprime integers in this ratio.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a coefficient that is not finite.
    /// OutOfRangeError
    ///     Where a new coefficient in floating point exceeds the range of a `float`, or is not zero
    ///     and would round to zero.
    /// OverflowError
    ///     For an integer or a part of a fraction of magnitude 2⁶³ or more, given or in the result,
    ///     or, beside a `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a vector of another dimension.
    /// TypeError
    ///     For a value of another type, or a vector that mixes `Fraction` and `float`.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.direction : The same for a direction.
    ///
    /// Examples
    /// --------
    /// With a cell doubled along a, the reflection 100 of a diffraction pattern becomes 200:
    ///
    /// >>> from symcrys import CoordinateChange, Hkl
    /// >>> doubled = CoordinateChange.parse("2a,b,c")
    /// >>> [str(h) for h in doubled.face(Hkl(1, 0, 0))]
    /// ['2', '0', '0']
    ///
    /// The octahedron face (111) of a cubic F lattice is the face (111) of its primitive cell too:
    ///
    /// >>> primitive = CoordinateChange.parse("1/2(b+c),1/2(a+c),1/2(a+b)")
    /// >>> [str(h) for h in primitive.face(Hkl(1, 1, 1))]
    /// ['1', '1', '1']
    fn face<'py>(&self, py: Python<'py>, hkl: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CoordinateChange.face";
        fn of<'py, const N: usize>(
            c: &Change<N>,
            py: Python<'py>,
            hkl: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            CrateHkl<N>: Pick<AnyHkl>,
        {
            let hkl = reciprocal::<N>(hkl, Place::argument(OPERATION, "hkl"), THE_CHANGE)?;
            with_coefficients!(hkl, |h| vector_result(py, &c.face(h).of(OPERATION)?))
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py, hkl))
    }

    /// The metric tensor in the new basis, G′ = ``PᵀGP``, of the metric tensor `g` in the old one,
    /// an array-like of `float`.
    ///
    /// Parameters
    /// ----------
    /// g : array_like of float
    ///     The metric tensor in the old basis, the scalar products of its vectors.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     The metric tensor in the new basis.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For an entry that is not finite.
    /// OutOfRangeError
    ///     Where an entry of G′ exceeds the range of a `float`, or is not zero and would round to
    ///     zero.
    /// OverflowError
    ///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``, or beyond the 64-bit
    ///     integers.
    /// ValueError
    ///     For a matrix of another dimension.
    /// TypeError
    ///     For a value that is no array-like of `float`.
    ///
    /// See Also
    /// --------
    /// symcrys.lattices.LatticeBasis.metric : The metric tensor of a cell.
    ///
    /// Examples
    /// --------
    /// Silicon has a cubic F lattice with a = 5.431 Å. The edges of its primitive cell are the
    /// roots of the diagonal of the new tensor:
    ///
    /// >>> import numpy as np
    /// >>> from symcrys import CoordinateChange
    /// >>> primitive = CoordinateChange.parse("1/2(b+c),1/2(a+c),1/2(a+b)")
    /// >>> g = primitive.metric(5.431**2 * np.eye(3))
    /// >>> np.sqrt(np.diag(g)).round(3)
    /// array([3.84, 3.84, 3.84])
    fn metric<'py>(&self, py: Python<'py>, g: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "CoordinateChange.metric";
        fn of<'py, const N: usize>(
            c: &Change<N>,
            py: Python<'py>,
            g: MatrixInput<'_>,
        ) -> Result<Bound<'py, PyAny>> {
            let g = g.matrix::<f64, N>(THE_CHANGE)?;
            matrix_result(py, &c.metric(&g).of(OPERATION)?)
        }
        let g = MatrixInput::read(g, Place::argument(OPERATION, "g"), Takes::Real)?;
        with_dimension!(&self.0, AnyChange, |c| of(c, py, g))
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyChange, |c| written(c))
    }

    /// The fields P and p, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let (linear, shift) = self.fields(py)?;
        Ok(format!(
            "CoordinateChange(linear={}, shift={})",
            linear.repr()?,
            shift.repr()?
        ))
    }

    /// The class and the fields P and p, which its constructor takes, by which `pickle` and
    /// `copy` make the change again.
    #[allow(clippy::type_complexity)]
    fn __reduce__<'py>(
        slf: &Bound<'py, Self>,
    ) -> PyResult<(Bound<'py, PyType>, (Bound<'py, PyAny>, Bound<'py, PyAny>))> {
        Ok((slf.get_type(), slf.get().fields(slf.py())?))
    }
}

impl CoordinateChange {
    /// P and p as nested lists of `Fraction`s, as the constructor takes them.
    fn fields<'py>(&self, py: Python<'py>) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
        Ok((
            self.linear_part(py)?.call_method0("tolist")?,
            self.origin_shift(py)?.call_method0("tolist")?,
        ))
    }

    /// The crate's change of the dimension `N` of an object of this class that a caller passes at
    /// `place`: a `TypeError` for another class, a `ValueError` for another dimension, where
    /// `what` is of the dimension `N`.
    pub(crate) fn of_dimension<const N: usize>(
        value: &Bound<'_, PyAny>,
        place: Place<'_>,
        what: &str,
    ) -> Result<Change<N>>
    where
        Change<N>: Pick<AnyChange>,
    {
        let given = instance::<Self>(value, place, "CoordinateChange")?.get();
        <Change<N>>::pick(&given.0)
            .copied()
            .ok_or_else(|| other_dimension(place, given.0.dimension(), what, N))
    }

    /// The object of a change of a result.
    pub(crate) fn result(py: Python<'_>, change: impl Into<AnyChange>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(change.into()))?.into_any())
    }
}

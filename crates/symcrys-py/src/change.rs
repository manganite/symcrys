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
/// The columns of P are the new basis vectors in the old basis. The change gives the new
/// coordinates of points, directions, faces and metric tensors, and an operation is changed by
/// `SymOp.transformed`. P and p are exact fractions, since a change leads from one description of a
/// lattice to another. A shift computed from a structure, such as √2 − 1, is no such fraction; it
/// is subtracted from the points before the change. The determinant of P is not zero; where it is
/// negative, the handedness changes.
///
/// Made from P, `linear`, a square array-like of 1, 2 or 3 rows, and p, `shift`, an array-like,
/// both of `int` and `Fraction`; from numbers in floating point by `read`, and from a text by
/// `parse`. ``str()`` writes the new basis vectors in the old ones, followed by the shift of
/// origin: ``a-b,a+b,2c;0,0,1/2``. A basis vector with fractions is written with one fraction
/// before it, ``1/3(2a+b+c),b,c;0,0,0``.
///
/// Raises `SingularError` where det P = 0, `ValueError` for a matrix that is not square of 1, 2 or
/// 3 rows or a shift of another length, `TypeError` for an entry that is no `int` or `Fraction`,
/// and `OverflowError` for an entry of P, of P⁻¹ or of the shift beyond the 64-bit integers.
///
/// Guide: <https://manganite.github.io/symcrys/operations.html#changes-of-coordinates>.
///
/// >>> from fractions import Fraction
/// >>> change = CoordinateChange([[0, -1], [1, 0]], [Fraction(1, 2), 0])
/// >>> change.point([Fraction(1, 2), Fraction(1, 4)])
/// array([Fraction(1, 4), Fraction(0, 1)], dtype=object)
/// >>> change == CoordinateChange([[0, -1], [1, 0]], [Fraction(1, 2), 0])
/// True
/// >>> str(change)
/// 'b,-a;1/2,0'
/// >>> CoordinateChange([[1, 0], [0, 1]], [0, 0]) == CoordinateChange.identity(2)
/// True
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
    /// Raises the errors of the constructor.
    ///
    /// >>> CoordinateChange.from_linear([[2, 0], [0, 1]]).origin_shift()
    /// array([Fraction(0, 1), Fraction(0, 1)], dtype=object)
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
    /// - An entry of P, `linear`, is the fraction it is written to rounding, within 10⁻⁹ and with a
    ///   denominator of at most 1000: 0.6666666667 is 2/3. Otherwise it is the simplest fraction
    ///   within `tolerance`, 10⁻⁵ (`symcrys.EPSILON`) where it is not given, with a denominator of
    ///   at most tolerance^(−1/3), 46 at 10⁻⁵: 0.666667 is 2/3 as well. A number that is no such
    ///   fraction, such as 0.8660254, the cosine of 30°, is refused.
    /// - A component of the `shift` is the fraction it is written to rounding, 0.25 or
    ///   0.3333333333, and any other number is refused.
    /// - A third or a sixth rounded to two or three decimals, such as 0.33 or 0.167, could be meant
    ///   as the decimal. In P it is the third or the sixth where that lies within `tolerance`,
    ///   0.333 at 10⁻³, and is refused otherwise; in the shift it is refused.
    ///
    /// Raises `NotRationalError` for an entry of P that is no such fraction,
    /// `NotWrittenFractionError` for such a component of the shift, `NotFiniteError` for a number
    /// that is not finite, `SingularError` where det P = 0, `OverflowError` for an entry that does
    /// not fit, `InvalidToleranceError` for a tolerance that is not above 0 and below √2/6 ≈ 0.236
    /// (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`), `ValueError` for a shape that the
    /// constructor refuses, and `TypeError` for an entry that is no `float` or `int`.
    ///
    /// >>> CoordinateChange.read([[0.5, 0], [0, 1]], [0.25, 0]).linear_part()
    /// array([[Fraction(1, 2), Fraction(0, 1)],
    ///        [Fraction(0, 1), Fraction(1, 1)]], dtype=object)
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
    /// Raises `ValueError` for a dimension other than 1, 2 and 3 and `TypeError` for one that is no
    /// `int`.
    ///
    /// >>> CoordinateChange.identity(2) == CoordinateChange.from_linear([[1, 0], [0, 1]])
    /// True
    #[staticmethod]
    fn identity(dimension: &Bound<'_, PyAny>) -> Result<Self> {
        let place = Place::argument("CoordinateChange.identity", "dimension");
        let n = self::dimension(count(dimension, place)?, place, GivenAs::Argument)?;
        Ok(Self(by_dimension!(n, identity())))
    }

    /// Reads a change as ``str()`` writes it, ``a-b,a+b,2c;0,0,1/2``, and in the spellings of
    /// print. The number of basis vectors gives the dimension.
    ///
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
    /// Raises `ParseError` for any other text, `SingularError` for basis vectors that are linearly
    /// dependent, `DivisionByZeroError` for a denominator or a divisor of 0, `OverflowError` for a
    /// number that does not fit, and `TypeError` for a text that is no `str`.
    ///
    /// >>> CoordinateChange.parse("(a - b, a + b, 2c; 0, 0, 1/2)").linear_part()
    /// array([[Fraction(1, 1), Fraction(1, 1), Fraction(0, 1)],
    ///        [Fraction(-1, 1), Fraction(1, 1), Fraction(0, 1)],
    ///        [Fraction(0, 1), Fraction(0, 1), Fraction(2, 1)]], dtype=object)
    /// >>> str(CoordinateChange.parse("(b+c)/2,a,b"))
    /// '1/2(b+c),a,b;0,0,0'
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
    /// >>> CoordinateChange([[0, -1], [1, 0]], [0, 0]).linear_part()
    /// array([[Fraction(0, 1), Fraction(-1, 1)],
    ///        [Fraction(1, 1), Fraction(0, 1)]], dtype=object)
    fn linear_part<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize>(c: &Change<N>, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            matrix_result(py, c.linear_part())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py))
    }

    /// The matrix P⁻¹, whose columns are the old basis vectors in the new basis, an array of
    /// `Fraction`.
    ///
    /// >>> CoordinateChange([[2, 0], [0, 1]], [0, 0]).inverse_linear_part()
    /// array([[Fraction(1, 2), Fraction(0, 1)],
    ///        [Fraction(0, 1), Fraction(1, 1)]], dtype=object)
    fn inverse_linear_part<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize>(c: &Change<N>, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            matrix_result(py, c.inverse_linear_part())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py))
    }

    /// The shift of origin p, the new origin in the old coordinates, an array of `Fraction`.
    ///
    /// >>> from fractions import Fraction
    /// >>> CoordinateChange([[1, 0], [0, 1]], [Fraction(1, 2), 0]).origin_shift()
    /// array([Fraction(1, 2), Fraction(0, 1)], dtype=object)
    fn origin_shift<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        fn of<'py, const N: usize>(c: &Change<N>, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            vector_result(py, c.origin_shift())
        }
        with_dimension!(&self.0, AnyChange, |c| of(c, py))
    }

    /// The change back, (P⁻¹, −P⁻¹p).
    ///
    /// Raises `OverflowError` where a component of the shift does not fit.
    ///
    /// >>> from fractions import Fraction
    /// >>> CoordinateChange([[2, 0], [0, 1]], [Fraction(1, 2), 0]).inverse().origin_shift()
    /// array([Fraction(-1, 4), Fraction(0, 1)], dtype=object)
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
    /// Changes are composed from left to right, the first step first, whereas the product of two
    /// operations (`SymOp.compose`) applies the right one first.
    ///
    /// Raises `OverflowError` where an entry does not fit, `ValueError` for a change of another
    /// dimension, and `TypeError` for a value that is no `CoordinateChange`.
    ///
    /// >>> double = CoordinateChange([[2, 0], [0, 1]], [0, 0])
    /// >>> double.then(double).linear_part()
    /// array([[Fraction(4, 1), Fraction(0, 1)],
    ///        [Fraction(0, 1), Fraction(1, 1)]], dtype=object)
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
    /// Raises `ValueError` for a point of another dimension, `TypeError` for a value that is no
    /// array-like of numbers or that mixes `Fraction` and `float`, and `OverflowError` where an
    /// exact coordinate does not fit. For a point in floating point, raises `NotFiniteError` for a
    /// coordinate that is not finite and `OutOfRangeError` where a new coordinate exceeds the range
    /// of a `float`, or is not zero and would round to zero.
    ///
    /// >>> from fractions import Fraction
    /// >>> change = CoordinateChange([[2, 0], [0, 1]], [Fraction(1, 2), 0])
    /// >>> change.point([1, 1])
    /// array([Fraction(1, 4), Fraction(1, 1)], dtype=object)
    /// >>> change.point([1.0, 1.0])
    /// array([0.25, 1.  ])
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
    /// The direction `uvw` is a `Uvw` or a vector by its coefficients in the old basis, an
    /// array-like; the result is exact for a `Uvw` and for `int` and `Fraction`, and in floating
    /// point for `float`, also with `int` beside it. It is the same vector, with its length, so
    /// that its coefficients are in general fractions and not coprime: with a cell doubled along a,
    /// [100] becomes 1/2,0,0. The indices of the lattice direction are the coprime integers in this
    /// ratio.
    ///
    /// Raises `ValueError` for a vector of another dimension, `TypeError` for a value of another
    /// type or a vector that mixes `Fraction` and `float`, and the other errors of `point`.
    ///
    /// >>> from symcrys import Uvw
    /// >>> doubled = CoordinateChange.from_linear([[2, 0], [0, 1]])
    /// >>> doubled.direction(Uvw(1, 0))
    /// array([Fraction(1, 2), Fraction(0, 1)], dtype=object)
    /// >>> doubled.direction([1.0, 0.0])
    /// array([0.5, 0. ])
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
    /// The face `hkl` is an `Hkl` or a vector by its coefficients in the old reciprocal basis, an
    /// array-like; the result is exact for an `Hkl` and for `int` and `Fraction`, and in floating
    /// point for `float`, also with `int` beside it. It is the same vector of reciprocal space, so
    /// that its coefficients are in general fractions and not coprime: with a cell doubled along a,
    /// (100) becomes 2,0,0. The Miller indices of the face are the coprime integers in this ratio.
    ///
    /// Raises the errors of `direction`.
    ///
    /// >>> from symcrys import Hkl
    /// >>> CoordinateChange.from_linear([[2, 0], [0, 1]]).face(Hkl(1, 0))
    /// array([Fraction(2, 1), Fraction(0, 1)], dtype=object)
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
    /// Raises `NotFiniteError` for an entry that is not finite, `OutOfRangeError` where an entry of
    /// G′ exceeds the range of a `float`, or is not zero and would round to zero, `ValueError` for
    /// a matrix of another dimension, `OverflowError` for an `int` that no `float` holds exactly,
    /// such as ``2**53 + 1``, and `TypeError` for a value that is no array-like of `float`.
    ///
    /// >>> CoordinateChange([[2, 0], [0, 1]], [0, 0]).metric([[1.0, 0.0], [0.0, 1.0]])
    /// array([[4., 0.],
    ///        [0., 1.]])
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

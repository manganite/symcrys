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

/// A change of coordinates (P, p): the new basis is (a′, b′, c′) = (a, b, c)·P, the columns of P
/// being the new basis vectors in the old basis, and p is the new origin in the old coordinate
/// system (ITA 2016 eq. (1.5.1.4), p. 76; § 1.5.1.3, p. 83). P, its inverse Q and p are exact:
/// fractions, read from an array-like of `int` and `Fraction`, or with `read` from one of
/// `float`. Its dimension, 1, 2 or 3, is that of P. ``str()`` writes the crate's text, the new
/// basis vectors in the old ones, then after a semicolon the origin shift, as ITA writes (P, p)
/// (``a-b,a+b,2c;0,0,1/2``), which `parse` reads. The crate's ``CoordinateChange``, with its print
/// sources: <https://docs.rs/symcrys/latest/symcrys/struct.CoordinateChange.html>.
///
/// The constructor gives the change (P, p) of the exact P `linear` and p `shift`: P a square matrix
/// of the dimension 1, 2 or 3, p a vector of its dimension, each an array-like of `int` and
/// `Fraction`.
///
/// Raises `SingularError` where det P = 0, `OverflowError` for an entry beyond those the crate
/// holds or where an entry of Q = P⁻¹ does not fit, `ValueError` for a matrix that is not square or
/// of another dimension or a shift of another length, and `TypeError` for an entry that is no `int`
/// or `Fraction`.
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

    /// The change of basis (P, 0) of the exact P `linear`, the origin kept.
    ///
    /// Raises as the constructor.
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

    /// The change (P, p) read from floating point: each entry of P the fraction it is written to
    /// rounding (2/3 as 0.6666666667), else the simplest fraction within `tolerance`, whose
    /// denominator is at most tolerance^(−1/3); each component of p the fraction it is written to
    /// rounding. A third or a sixth rounded to two or three decimals (0.333) may be that fraction
    /// or the decimal: in P it is read as the third or sixth where that lies within `tolerance`,
    /// and refused otherwise and in p. `tolerance` is a tolerance of operations, `EPSILON` where it
    /// is not given.
    ///
    /// Raises `NotRationalError` for an entry of P that is no such fraction,
    /// `NotWrittenFractionError` for a component of p that is none, `NotFiniteError` for a number
    /// that is not finite, `SingularError` where det P = 0, `OverflowError` where an entry does not
    /// fit, `InvalidToleranceError` for a tolerance that cannot hold, `ValueError` for a shape that
    /// the constructor refuses, and `TypeError` for an entry that is no `float` or `int`.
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

    /// The identity (I, 0) of the dimension `dimension`, 1, 2 or 3.
    ///
    /// Raises `ValueError` for a dimension other than 1, 2 or 3 and `TypeError` for one that is no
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

    /// The change that the crate reads from `text`, the new basis vectors in the old ones a, b, c,
    /// then after a semicolon the origin shift (``a-b,a+b,2c;0,0,1/2``), also as print writes it
    /// (``(a − b, a + b, 2c; 0, 0, 1/2)``, ``1/3(2a+b+c)``, ``(b+c)/2``, an overbar over a letter)
    /// and without the shift for the shift 0; of the dimension of the text: the first of the
    /// dimensions 1, 2 and 3 in which the crate reads it. A component of the shift is also read
    /// from a decimal (``a,b;0.25,0``), by the bounds of `read`, but decided on the digits and the
    /// places written: ``0.330`` is 33/100 here, while the `float` 0.33 is refused there.
    ///
    /// Every number is read as the value it denotes: an integer written in a basis vector below
    /// 2²⁵⁶, above every number that ``str()`` writes, and a component of the shift as a fraction,
    /// each part as written below 2¹²⁷, or a zero of any length.
    ///
    /// Raises `ParseError` for a text of another form, `DivisionByZeroError` for a denominator or a
    /// divisor of 0 (``1/0a``, ``(a+b)/0``), `SingularError` where the basis vectors read are
    /// linearly dependent, `OverflowError` for a number written beyond these bounds, whatever its
    /// value but zero, and where a value does not fit (a coefficient of a basis vector, a component
    /// of the shift, an entry of Q = P⁻¹), and `TypeError` for a text that is no `str`.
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

    /// P, the new basis vectors in the old basis as columns.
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

    /// Q = P⁻¹, the old basis vectors in the new basis as columns.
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

    /// p, the new origin in the old coordinate system.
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

    /// The change back, (Q, q) = (P⁻¹, −P⁻¹p) (ITA 2016 § 1.5.1.3, p. 83).
    ///
    /// Raises `OverflowError` where a component of q does not fit.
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

    /// This change followed by `next`, given in the coordinates this one leads to:
    /// (P, p) then (P′, p′) is (P·P′, p + P·p′). Both are of one dimension.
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

    /// The coordinates x′ = Q(x − p) of the point `x` (ITA 2016 eq. (1.5.1.7), p. 83): exact
    /// for an array-like of `int` and `Fraction`, in floating point for one with a `float`.
    ///
    /// Raises `OverflowError` where an exact component does not fit, `NotFiniteError` for a
    /// coordinate in floating point that is not finite, `OutOfRangeError` where a component in
    /// floating point exceeds the range of floating point or a non-zero one underflows to zero,
    /// `ValueError` for a point of another dimension, and `TypeError` for a value that is no
    /// array-like of numbers.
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

    /// The coefficients [uvw]′ = Q[uvw] in the new basis of a vector of direct space `uvw`: a
    /// lattice direction, a `Uvw`, or a vector by its coefficients, an array-like, of the
    /// dimension of the change (ITA 2016 eq. (1.5.2.3), p. 83). The origin shift does not change
    /// them. Of a `Uvw` and of an exact vector, of `int` and `Fraction`, exact, in general
    /// fractions, neither scaled nor rounded; of a vector with a `float`, in floating point.
    ///
    /// Raises `OverflowError` where an exact coefficient does not fit, `NotFiniteError` for a
    /// coefficient in floating point that is not finite, `OutOfRangeError` where one in floating
    /// point exceeds the range of floating point or a non-zero one underflows to zero, `ValueError`
    /// for a vector of another dimension, and `TypeError` for a value of another type.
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

    /// The coefficients (hkl)′ = (hkl)P in the new reciprocal basis of a vector of reciprocal
    /// space `hkl`: the Miller indices of a face, an `Hkl`, or a vector by its coefficients, an
    /// array-like, of the dimension of the change (ITA 2016 eq. (1.5.2.2), p. 83), as `direction`
    /// gives them.
    ///
    /// Raises as `direction`.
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

    /// The metric tensor G′ = ``PᵀGP`` in the new basis of the metric tensor `g` in the old one, an
    /// array-like of `float` (ITA 2016 eq. (1.5.2.4), p. 84).
    ///
    /// Raises `NotFiniteError` for an entry that is not finite, `OutOfRangeError` where an entry of
    /// the result exceeds the range of floating point or a non-zero one underflows to zero,
    /// `ValueError` for a matrix of another dimension, and `TypeError` for a value that is no
    /// array-like of `float`.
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

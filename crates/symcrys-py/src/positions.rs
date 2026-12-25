//! The Wyckoff positions of a setting (`crates/MAPPING.md`, "Site symmetry, orbits and Wyckoff
//! positions"): `Coordinates`, the coordinates of a point of a position as ITA writes them, a
//! value with a text form; `WyckoffPosition`, `MagneticWyckoffPosition` and `WyckoffDistance`,
//! results that only the crate makes. Each holds the crate's value of its dimension.

use std::any::Any;

use pyo3::basic::CompareOp;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    Coordinates as CrateCoordinates, MagneticWyckoffPosition as MagneticPosition, Rational,
    WyckoffDistance as Distance, WyckoffPosition as Position,
};

use crate::boundary::{
    GivenAs, Kind, MatrixInput, Of, Place, Result, Takes, VectorInput, by_dimension, dimension,
    list, matrix_result, object, quoted, reduced, text, vector_result,
};
use crate::dimensions::{dimensional, with_dimension};
use crate::sites::{SiteValue, equal_or_not};

dimensional!(
    /// The crate's `Coordinates` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyCoordinates(CrateCoordinates)
);

/// What a refusal of the length of the constant terms names as of the dimension of the
/// coordinates: the argument `linear`, whose rows give it.
const THE_COORDINATES: &str = "linear";

/// The coordinates of the dimension `N` of the parts `linear` and `constant`, or of `linear`
/// alone, without constant terms.
fn made<const N: usize>(
    linear: MatrixInput<'_>,
    constant: Option<VectorInput<'_>>,
) -> Result<AnyCoordinates>
where
    CrateCoordinates<N>: Into<AnyCoordinates>,
{
    let linear = linear.matrix::<i64, N>(THE_COORDINATES)?;
    Ok(match constant {
        Some(c) => CrateCoordinates {
            linear,
            constant: c.vector::<Rational, N>(THE_COORDINATES)?,
        },
        None => CrateCoordinates::from_linear(linear),
    }
    .into())
}

/// The coordinates of the dimension `N` that the crate reads from `text`.
fn parsed<const N: usize>(text: &str) -> symcrys::Result<AnyCoordinates>
where
    CrateCoordinates<N>: Into<AnyCoordinates>,
{
    text.parse::<CrateCoordinates<N>>().map(Into::into)
}

/// The dimension in which the crate is asked for its refusal of a text that it reads in none:
/// the number of the entries separated by commas, three where that number is not 1, 2 or 3
/// (decision 4). It decides only the dimension of the error.
fn entries_of(text: &str) -> usize {
    match text.split(',').count() {
        n @ 1..=3 => n,
        _ => 3,
    }
}

/// The coordinates of points in the parameters x, y, z, such as ``x,-x,z`` or ``x+1/2,-x``: of the
/// points of a Wyckoff position or of a symmetry element.
///
/// Each coordinate is a sum of the parameters with integer coefficients and of a constant, a
/// fraction: the point M·(x, y, z) + c. In the plane the parameters are x and y, on a line x.
/// Coordinates are given by `WyckoffPosition.coordinates`, `SymmetryElement.location` and
/// `AffineOperationDescription.location`, or made from M and c or from a text (`parse`).
///
/// Parameters
/// ----------
/// linear : array_like of int
///     The matrix M, a square matrix of 1, 2 or 3 rows, with the coefficients of a coordinate in
///     its row.
/// constant : array_like of int and Fraction
///     The constants c, one for each coordinate.
///
/// Raises
/// ------
/// OverflowError
///     For an entry of M beyond the 64-bit integers, or a constant with a part of magnitude 2⁶³ or
///     more.
/// ValueError
///     For a matrix that is not square of 1, 2 or 3 rows, or constants of another number.
/// TypeError
///     For an entry of M that is no `int`, or a constant that is neither an `int` nor a `Fraction`.
///
/// See Also
/// --------
/// SymOp : An operation, whose text looks alike.
///
/// Notes
/// -----
/// ``str()`` writes the text.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#wyckoff-positions>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#linear-forms>.
///
/// Examples
/// --------
/// The line x = 1/4 of the plane, on which y is free:
///
/// >>> from fractions import Fraction
/// >>> from symcrys import Coordinates
/// >>> line = Coordinates([[0, 0], [0, 1]], [Fraction(1, 4), 0])
/// >>> str(line)
/// '1/4,y'
/// >>> Coordinates.parse("1/4,y") == line
/// True
///
/// A point on it, for y = 0.3:
///
/// >>> line.substitute([0, 0.3])
/// array([0.25, 0.3 ])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Coordinates(AnyCoordinates);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl Coordinates {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(linear: &Bound<'_, PyAny>, constant: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "Coordinates";
        let place = Place::argument(OPERATION, "linear");
        let linear = MatrixInput::read(linear, place, Takes::Integer)?;
        let n = dimension(linear.len(), place, GivenAs::Rows)?;
        let place = Place::argument(OPERATION, "constant");
        let constant = VectorInput::read(constant, place, Takes::Exact)?;
        by_dimension!(n, made(linear, Some(constant))).map(Self)
    }

    /// The coordinates M·(x, y, z), with every constant zero.
    ///
    /// Parameters
    /// ----------
    /// linear : array_like of int
    ///     The matrix M, as in the constructor.
    ///
    /// Returns
    /// -------
    /// Coordinates
    ///     The coordinates.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     For an entry beyond the 64-bit integers.
    /// ValueError
    ///     For a matrix that is not square of 1, 2 or 3 rows.
    /// TypeError
    ///     For an entry that is no `int`.
    ///
    /// Examples
    /// --------
    /// The diagonal mirror plane x = y of space, on which x and z are free:
    ///
    /// >>> from symcrys import Coordinates
    /// >>> str(Coordinates.from_linear([[1, 0, 0], [1, 0, 0], [0, 0, 1]]))
    /// 'x,x,z'
    #[staticmethod]
    fn from_linear(linear: &Bound<'_, PyAny>) -> Result<Self> {
        let place = Place::argument("Coordinates.from_linear", "linear");
        let linear = MatrixInput::read(linear, place, Takes::Integer)?;
        let n = dimension(linear.len(), place, GivenAs::Rows)?;
        by_dimension!(n, made(linear, None)).map(Self)
    }

    /// Reads coordinates as ``str()`` writes them, ``-x+y,-x,z+1/3``, with the terms of a
    /// coordinate in any order (``1/2-x``) and with white space around the commas.
    ///
    /// Parameters
    /// ----------
    /// text : str
    ///     The text. The number of coordinates gives the dimension. A constant that is zero may be
    ///     written, ``x+0``. Other constants are integers and fractions, not decimals.
    ///
    /// Returns
    /// -------
    /// Coordinates
    ///     The coordinates.
    ///
    /// Raises
    /// ------
    /// ParseError
    ///     For a text of another form.
    /// DivisionByZeroError
    ///     For a denominator of 0 (``x+1/0``).
    /// OverflowError
    ///     For a number that does not fit.
    /// TypeError
    ///     For a value that is no `str`.
    ///
    /// Examples
    /// --------
    /// A diagonal line of the plane through the point 1/2, 0:
    ///
    /// >>> from symcrys import Coordinates
    /// >>> str(Coordinates.parse("1/2+x, -x"))
    /// 'x+1/2,-x'
    #[staticmethod]
    fn parse(text: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "Coordinates.parse";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        for n in 1..=3 {
            if let Ok(c) = by_dimension!(n, parsed(&text)) {
                return Ok(Self(c));
            }
        }
        by_dimension!(entries_of(&text), parsed(&text))
            .of(OPERATION)
            .map(Self)
    }

    /// The point for given values of the parameters, M·(x, y, z) + c: exact for `int` and
    /// `Fraction`, in floating point for `float`, also with `int` beside it.
    ///
    /// Parameters
    /// ----------
    /// values : array_like
    ///     The values of x, y and z, in the plane of x and y, on a line of x. The value of a parameter
    ///     that does not occur plays no role, but is a number as the others.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or ndarray of float
    ///     The point, exact for values given exactly, not reduced modulo the lattice.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a value that is not finite.
    /// OutOfRangeError
    ///     Where a coordinate in floating point exceeds the range of a `float`, or is not zero and
    ///     would round to zero.
    /// OverflowError
    ///     For an integer or a part of a fraction of magnitude 2⁶³ or more, given, in the result or
    ///     as a coefficient, or, beside a `float`, for an `int` that no `float` holds exactly, such
    ///     as ``2**53 + 1``.
    /// ValueError
    ///     For values of another number.
    /// TypeError
    ///     For a value that is no array-like of numbers, or one that mixes `Fraction` and `float`.
    ///
    /// Notes
    /// -----
    /// With some values, such as x = 0, the point can lie on a more special position than the
    /// coordinates say; this is not checked.
    ///
    /// Examples
    /// --------
    /// The four points of the position 4c of `p4gm` for x = 0.1:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> c = PlaneGroup("p4gm").standard_setting().wyckoff_positions()[1]
    /// >>> for coordinates in c.coordinates():
    /// ...     print(f"{str(coordinates):>9}", coordinates.substitute([0.1, 0]))
    ///   x,x+1/2 [0.1 0.6]
    /// -x,-x+1/2 [-0.1  0.4]
    ///  -x+1/2,x [0.4 0.1]
    ///  x+1/2,-x [ 0.6 -0.1]
    ///
    /// Exact for a fraction:
    ///
    /// >>> from fractions import Fraction
    /// >>> point = c.coordinates()[0].substitute([Fraction(1, 4), 0])
    /// >>> [str(coordinate) for coordinate in point]
    /// ['1/4', '3/4']
    fn substitute<'py>(
        &self,
        py: Python<'py>,
        values: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Coordinates.substitute";
        const OF: &str = "the space of the coordinates";
        fn of<'py, const N: usize>(
            c: &CrateCoordinates<N>,
            py: Python<'py>,
            values: VectorInput<'_>,
        ) -> Result<Bound<'py, PyAny>> {
            match values.kind()? {
                Kind::Exact => {
                    let values = values.vector::<Rational, N>(OF)?;
                    vector_result(py, &c.substitute(values).of(OPERATION)?)
                }
                Kind::Float => {
                    let values = values.vector::<f64, N>(OF)?;
                    vector_result(py, &c.substitute(values).of(OPERATION)?)
                }
            }
        }
        let place = Place::argument(OPERATION, "values");
        let values = VectorInput::read(values, place, Takes::Number)?;
        with_dimension!(&self.0, AnyCoordinates, |c| of(c, py, values))
    }

    /// The coefficients of the parameters, a row for each coordinate.
    ///
    /// Returns
    /// -------
    /// ndarray of int
    ///     The matrix M.
    ///
    /// Examples
    /// --------
    /// The line x, −x of the plane:
    ///
    /// >>> from symcrys import Coordinates
    /// >>> Coordinates.parse("x,-x").linear
    /// array([[ 1,  0],
    ///        [-1,  0]])
    #[getter]
    fn linear<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyCoordinates, |c| matrix_result(py, &c.linear))
    }

    /// The constant of each coordinate, exact.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction
    ///     The constants c.
    ///
    /// Examples
    /// --------
    /// The line x = 1/4 of the plane:
    ///
    /// >>> from symcrys import Coordinates
    /// >>> [str(c) for c in Coordinates.parse("1/4,y").constant]
    /// ['1/4', '0']
    #[getter]
    fn constant<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyCoordinates, |c| vector_result(py, &c.constant))
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyCoordinates, |c| c.to_string())
    }

    /// The parts, as the constructor takes them.
    fn __repr__(slf: &Bound<'_, Self>) -> PyResult<String> {
        let (linear, constant) = slf.get().parts(slf.py())?;
        Ok(format!(
            "Coordinates({}, {})",
            linear.repr()?,
            constant.repr()?
        ))
    }

    /// The class and the parts, which its constructor takes, by which `pickle` and `copy` make
    /// the value again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let (linear, constant) = slf.get().parts(slf.py())?;
        reduced(&slf.get_type(), vec![linear, constant], &[])
    }
}

impl Coordinates {
    /// The coefficients and the constant terms as nested lists, as the constructor takes them.
    fn parts<'py>(&self, py: Python<'py>) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
        Ok((
            self.linear(py)?.call_method0("tolist")?,
            self.constant(py)?.call_method0("tolist")?,
        ))
    }

    /// The object of coordinates of a result.
    pub(crate) fn result(
        py: Python<'_>,
        coordinates: impl Into<AnyCoordinates>,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(coordinates.into()))?.into_any())
    }
}

/// A Wyckoff position of the crate, held where the crate holds it.
type PositionOf<const N: usize> = &'static Position<N>;

dimensional!(
    /// A Wyckoff position of the crate of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq)]
    AnyPosition(PositionOf)
);

/// A Wyckoff position of a group in a setting: its letter, its multiplicity, its site symmetry and
/// the coordinates of its points.
///
/// Given by `Setting.wyckoff_positions`, all of a group, and `Setting.wyckoff_position`, that of a
/// point.
///
/// See Also
/// --------
/// MagneticWyckoffPosition : A position of a magnetic point group, with the magnetic moments.
/// WyckoffDistance : How far a point lies from a position.
///
/// Notes
/// -----
/// The letters and the coordinates of the crystal classes, the plane point groups and the plane and
/// frieze groups are those of the International Tables. For the settings with unique axis a,
/// ``2mm`` and ``m2m`` of ``mm2`` and ``11m`` of the plane point group ``m`` they list no
/// positions; these are those of the listed settings on the changed axes, with the same letters.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#wyckoff-positions>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#wyckoff-positions>.
///
/// Examples
/// --------
/// The position 4c of the plane group ``p4gm``, on the mirror lines:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> c = PlaneGroup("p4gm").standard_setting().wyckoff_positions()[1]
/// >>> f"{c.multiplicity()}{c.letter()}", c.site_symmetry_symbol()
/// ('4c', '..m')
/// >>> [str(point) for point in c.coordinates()]
/// ['x,x+1/2', '-x,-x+1/2', '-x+1/2,x', 'x+1/2,-x']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct WyckoffPosition(AnyPosition);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl WyckoffPosition {
    /// The Wyckoff letter: ``a``, ``b`` and so on, from the most special position to the general
    /// one; ``o`` for the origin of a point group where it is a position of its own.
    ///
    /// Returns
    /// -------
    /// str
    ///     One character.
    ///
    /// Examples
    /// --------
    /// The line group ``pm`` has the two mirror points a and b, and the general position c:
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> pm = LineGroup("pm").standard_setting()
    /// >>> [position.letter() for position in pm.wyckoff_positions()]
    /// ['c', 'b', 'a']
    ///
    /// In the crystal class ``222`` the origin, where the three axes meet, is a position of its
    /// own:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> orthorhombic = CrystalClass("222").standard_setting()
    /// >>> [position.letter() for position in orthorhombic.wyckoff_positions()]
    /// ['d', 'c', 'b', 'a', 'o']
    fn letter(&self) -> String {
        with_dimension!(&self.0, AnyPosition, |p| p.letter().to_string())
    }

    /// The multiplicity: the number of equivalent points, in a group with translations those in the
    /// conventional cell, in a frieze group those in one period a.
    ///
    /// Returns
    /// -------
    /// int
    ///     The number of points, those by the centring included.
    ///
    /// Examples
    /// --------
    /// The general position of the plane group ``c2mm`` has eight points in the cell, four for each
    /// of the two lattice points of the centred cell:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> general = PlaneGroup("c2mm").standard_setting().wyckoff_positions()[0]
    /// >>> general.multiplicity(), len(general.coordinates())
    /// (8, 4)
    fn multiplicity(&self) -> usize {
        with_dimension!(&self.0, AnyPosition, |p| p.multiplicity())
    }

    /// The site symmetry as an oriented symbol, such as ``..m``, ``2.mm`` or ``4mm``; ``1`` for the
    /// general position.
    ///
    /// Returns
    /// -------
    /// str
    ///     The symbol. It has an entry for each set of symmetry directions, in the order of the
    ///     Hermann–Mauguin symbol of the group, and in the plane one for the rotation point before
    ///     them: the symmetry elements through the point along the directions of the set, or a dot
    ///     where there are none. In a monoclinic group, whose symmetry has one direction, it is
    ///     written without dots (``2``, ``m``).
    ///
    /// Examples
    /// --------
    /// The positions of the frieze group ``p2mg``. At ``.m.`` the mirror line belongs to the first
    /// set of directions, at ``2..`` there is a rotation point alone:
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> for p in FriezeGroup("p2mg").standard_setting().wyckoff_positions():
    /// ...     print(p.letter(), p.site_symmetry_symbol(), p.coordinates()[0])
    /// c 1 x,y
    /// b .m. 1/4,y
    /// a 2.. 0,0
    fn site_symmetry_symbol(&self) -> String {
        with_dimension!(&self.0, AnyPosition, |p| p
            .site_symmetry_symbol()
            .to_owned())
    }

    /// The coordinates of the points, such as ``x,x+1/2`` and ``-x,-x+1/2``: those of the first
    /// point, then its images under the operations, in their order.
    ///
    /// Returns
    /// -------
    /// list of Coordinates
    ///     ``str()`` writes the coordinates of one as text. In a centred group they are given
    ///     without the centring: together with their translates by the centring they are all the
    ///     points.
    ///
    /// Examples
    /// --------
    /// The points on the mirror lines of the frieze group ``p2mg``:
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> b = FriezeGroup("p2mg").standard_setting().wyckoff_positions()[1]
    /// >>> [str(c) for c in b.coordinates()]
    /// ['1/4,y', '3/4,-y']
    fn coordinates<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyPosition, |p| list(
            py,
            p.coordinates().iter().copied(),
            |c| Coordinates::result(py, c)
        ))
    }

    /// The operations of the site symmetry of the first coordinates: their indices in
    /// `Setting.operations`, counted from 0 and ascending.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices of the operations that leave a point with these coordinates unchanged for
    ///     every value of the parameters, in a group with translations up to a lattice translation.
    ///
    /// See Also
    /// --------
    /// Setting.site_symmetry : The site symmetry of a point given by numbers.
    ///
    /// Examples
    /// --------
    /// The first point of the position 4c of the plane group ``p4gm``, x,x+1/2, is left unchanged
    /// by the identity and a reflection:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p4gm = PlaneGroup("p4gm").standard_setting()
    /// >>> c = p4gm.wyckoff_positions()[1]
    /// >>> c.site_symmetry_operations()
    /// [0, 6]
    /// >>> [str(p4gm.operations()[k]) for k in c.site_symmetry_operations()]
    /// ['x,y', 'y+1/2,x+1/2']
    fn site_symmetry_operations(&self) -> Vec<usize> {
        with_dimension!(&self.0, AnyPosition, |p| p
            .site_symmetry_operations()
            .to_vec())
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
            "WyckoffPosition(letter={}, multiplicity={}, site_symmetry_symbol={}, \
             coordinates={}, site_symmetry_operations={:?})",
            quoted(&self.letter()),
            self.multiplicity(),
            quoted(&self.site_symmetry_symbol()),
            self.coordinates(py)?.repr()?,
            self.site_symmetry_operations()
        ))
    }
}

impl WyckoffPosition {
    /// The object of a Wyckoff position of a result.
    pub(crate) fn result(
        py: Python<'_>,
        position: impl Into<AnyPosition>,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(position.into()))?.into_any())
    }
}

/// A magnetic Wyckoff position of the crate, held where the crate holds it.
type MagneticPositionOf<const N: usize> = &'static MagneticPosition<N>;

dimensional!(
    /// A magnetic Wyckoff position of the crate of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq)]
    AnyMagneticPosition(MagneticPositionOf)
);

/// A Wyckoff position of a magnetic point group: that of its family group, with the magnetic site
/// symmetry and the magnetic moment allowed at each of its points.
///
/// Time reversal moves no point, so that the letter, the multiplicity and the coordinates are those
/// of the family group. Given by `Setting.wyckoff_positions` and `Setting.wyckoff_position`.
///
/// See Also
/// --------
/// WyckoffPosition : A position of a group without time reversal.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#magnetic-moments-at-the-wyckoff-positions>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#magnetic-groups>.
///
/// Examples
/// --------
/// Antiferromagnetic Cr₂O₃ has the magnetic point group ``-3'm'``, with the Cr ions on its
/// threefold axes. The position on the threefold axis, a, and its magnetic site symmetry:
///
/// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
/// >>> setting = MagneticPointGroup("-3'm'").standard_setting()
/// >>> a = next(p for p in setting.wyckoff_positions() if p.letter() == "a")
/// >>> a.site_symmetry_symbol()
/// "3m'."
///
/// Its site symmetry allows a moment along the axis. The matrices M, for the moment M·(u, v, w),
/// say that the moments at 0,0,z and 0,0,−z are opposite:
///
/// >>> for point, moment in zip(a.coordinates(), a.moments()):
/// ...     print(point, moment.tolist())
/// 0,0,z [[0, 0, 0], [0, 0, 0], [0, 0, 1]]
/// 0,0,-z [[0, 0, 0], [0, 0, 0], [0, 0, -1]]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct MagneticWyckoffPosition(AnyMagneticPosition);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl MagneticWyckoffPosition {
    /// The Wyckoff letter, that of the position of the family group.
    ///
    /// Returns
    /// -------
    /// str
    ///     One character, as `WyckoffPosition.letter` gives it.
    ///
    /// Examples
    /// --------
    /// The magnetic point group ``4'`` has the general position b and the fourfold axis, a:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("4'").standard_setting()
    /// >>> [position.letter() for position in setting.wyckoff_positions()]
    /// ['b', 'a']
    fn letter(&self) -> String {
        with_dimension!(&self.0, AnyMagneticPosition, |p| p.letter().to_string())
    }

    /// The multiplicity: the number of equivalent points, that of the position of the family group.
    ///
    /// Returns
    /// -------
    /// int
    ///     The number of points.
    ///
    /// Examples
    /// --------
    /// The general position of the magnetic point group ``4'`` has four points, as that of ``4``:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("4'").standard_setting()
    /// >>> setting.wyckoff_positions()[0].multiplicity()
    /// 4
    fn multiplicity(&self) -> usize {
        with_dimension!(&self.0, AnyMagneticPosition, |p| p.multiplicity())
    }

    /// The magnetic site symmetry as an oriented symbol, such as ``4'..`` or ``m.m'2'``.
    ///
    /// Returns
    /// -------
    /// str
    ///     The symbol of the position of the family group (`WyckoffPosition.site_symmetry_symbol`)
    ///     with a prime on each element that is combined with time reversal. Where 1′ itself
    ///     belongs to the site symmetry, as everywhere in a grey group, ``1'`` follows the symbol
    ///     instead: ``m.m21'``.
    ///
    /// Examples
    /// --------
    /// The positions of the magnetic point group ``4'/mmm'``:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("4'/mmm'").standard_setting()
    /// >>> for p in setting.wyckoff_positions():
    /// ...     print(p.letter(), p.site_symmetry_symbol(), p.coordinates()[0])
    /// g 1 x,y,z
    /// f .m. x,0,z
    /// e ..m' x,x,z
    /// d m.. x,y,0
    /// c m2m. x,0,0
    /// b m.m'2' x,x,0
    /// a 4'mm' 0,0,z
    /// o 4'/mmm' 0,0,0
    ///
    /// The fourfold axis of the grey group ``41'``, that of the paramagnetic state:
    ///
    /// >>> grey = MagneticPointGroup("41'").standard_setting()
    /// >>> grey.wyckoff_positions()[1].site_symmetry_symbol()
    /// "4..1'"
    fn site_symmetry_symbol(&self) -> String {
        with_dimension!(&self.0, AnyMagneticPosition, |p| p
            .site_symmetry_symbol()
            .to_owned())
    }

    /// The coordinates of the points, those of the position of the family group.
    ///
    /// Returns
    /// -------
    /// list of Coordinates
    ///     The points in the order in which `moments` gives their magnetic moments.
    ///
    /// Examples
    /// --------
    /// The points on the threefold axis of the magnetic point group ``-3'm'``:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("-3'm'").standard_setting()
    /// >>> a = next(p for p in setting.wyckoff_positions() if p.letter() == "a")
    /// >>> [str(c) for c in a.coordinates()]
    /// ['0,0,z', '0,0,-z']
    fn coordinates<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyMagneticPosition, |p| list(
            py,
            p.coordinates().iter().copied(),
            |c| Coordinates::result(py, c)
        ))
    }

    /// The operations of the site symmetry of the first coordinates: their indices in
    /// `Setting.operations`, counted from 0 and ascending.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices of the operations that leave a point with these coordinates unchanged for
    ///     every value of the parameters, with or without time reversal.
    ///
    /// Examples
    /// --------
    /// A point on the axis of the magnetic point group ``4'`` is left unchanged by all operations.
    /// The magnetic moment u, v, w stands in brackets:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("4'").standard_setting()
    /// >>> axis = setting.wyckoff_positions()[1]
    /// >>> for k in axis.site_symmetry_operations():
    /// ...     print(setting.operations()[k])
    /// x,y,z [u,v,w]
    /// -x,-y,z [-u,-v,w]
    /// -y,x,z [v,-u,-w]
    /// y,-x,z [-v,u,-w]
    fn site_symmetry_operations(&self) -> Vec<usize> {
        with_dimension!(&self.0, AnyMagneticPosition, |p| p
            .site_symmetry_operations()
            .to_vec())
    }

    /// The magnetic moment that the site symmetry allows at each of the `coordinates`, in their
    /// order: a matrix M of integers for the moment M·(u, v, w), with free u, v, w.
    ///
    /// Returns
    /// -------
    /// list of ndarray of int
    ///     A matrix for each point. Its rows are the components of the moment along the basis
    ///     vectors a, b, c of the setting: the rows 1,0,0, 2,0,0 and 0,0,0 are the moment u,2u,0.
    ///     The matrix is zero where no moment is allowed, as everywhere in a grey group.
    ///
    /// Notes
    /// -----
    /// The moments at all coordinates belong together: that at a further one is the image of the
    /// first, with the same u, v, w.
    ///
    /// Examples
    /// --------
    /// On the threefold axis of the magnetic point group ``-3'm'``, that of antiferromagnetic
    /// Cr₂O₃, the moment is 0,0,w at 0,0,z and 0,0,−w at 0,0,−z, antiparallel to it:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("-3'm'").standard_setting()
    /// >>> a = next(p for p in setting.wyckoff_positions() if p.letter() == "a")
    /// >>> for point, moment in zip(a.coordinates(), a.moments()):
    /// ...     print(point)
    /// ...     print(moment)
    /// 0,0,z
    /// [[0 0 0]
    ///  [0 0 0]
    ///  [0 0 1]]
    /// 0,0,-z
    /// [[ 0  0  0]
    ///  [ 0  0  0]
    ///  [ 0  0 -1]]
    ///
    /// On the mirror plane x,0,z of ``6'm'm`` the moment is u,2u,0, normal to the plane:
    ///
    /// >>> from symcrys import Setting
    /// >>> setting = Setting(MagneticPointGroup, "6'm'm")
    /// >>> b = next(p for p in setting.wyckoff_positions() if p.letter() == "b")
    /// >>> str(b.coordinates()[0])
    /// 'x,0,z'
    /// >>> b.moments()[0].tolist()
    /// [[1, 0, 0], [2, 0, 0], [0, 0, 0]]
    ///
    /// On the axis of ``4'`` no moment is allowed:
    ///
    /// >>> setting = MagneticPointGroup("4'").standard_setting()
    /// >>> setting.wyckoff_positions()[1].moments()[0].tolist()
    /// [[0, 0, 0], [0, 0, 0], [0, 0, 0]]
    fn moments<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyMagneticPosition, |p| list(
            py,
            p.moments().iter(),
            |m| matrix_result(py, m)
        ))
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
        let moments = list(py, self.moments(py)?.try_iter()?, |m| {
            Ok(m?.call_method0("tolist")?)
        })?;
        Ok(format!(
            "MagneticWyckoffPosition(letter={}, multiplicity={}, site_symmetry_symbol={}, \
             coordinates={}, site_symmetry_operations={:?}, moments={})",
            quoted(&self.letter()),
            self.multiplicity(),
            quoted(&self.site_symmetry_symbol()),
            self.coordinates(py)?.repr()?,
            self.site_symmetry_operations(),
            moments.repr()?
        ))
    }
}

/// A Wyckoff position of the crate held where the crate holds it, as an object of the package:
/// a `WyckoffPosition` of a family without time reversal, a `MagneticWyckoffPosition` of a
/// magnetic point group.
pub(crate) trait PositionObject: 'static {
    /// The object of the position.
    fn object<'py>(&'static self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
}

impl<const N: usize> PositionObject for Position<N>
where
    PositionOf<N>: Into<AnyPosition>,
{
    fn object<'py>(&'static self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        WyckoffPosition::result(py, self)
    }
}

impl<const N: usize> PositionObject for MagneticPosition<N>
where
    MagneticPositionOf<N>: Into<AnyMagneticPosition>,
{
    fn object<'py>(&'static self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        Ok(Bound::new(py, MagneticWyckoffPosition(self.into()))?.into_any())
    }
}

/// A distance of the crate as an object of the package: a `Fraction` of an exact point, a
/// `float` of a point in floating point.
pub(crate) trait DistanceValue: Copy + PartialEq + Send + Sync + 'static {
    /// The object of the distance.
    fn object(self, py: Python<'_>) -> Result<Bound<'_, PyAny>>;
}

impl DistanceValue for Rational {
    fn object(self, py: Python<'_>) -> Result<Bound<'_, PyAny>> {
        crate::boundary::fraction(py, self)
    }
}

impl DistanceValue for f64 {
    fn object(self, py: Python<'_>) -> Result<Bound<'_, PyAny>> {
        object(py, self)
    }
}

/// A distance to a Wyckoff position of the crate of whichever kind of point and dimension.
pub(crate) trait DistanceData: Send + Sync + 'static {
    fn position<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn point<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn distance<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn as_any(&self) -> &dyn Any;
    /// Whether `other` is a distance of the same type of the crate, equal to this one.
    fn equals(&self, other: &dyn DistanceData) -> bool;
}

impl<const N: usize, P, D> DistanceData for Distance<N, P, D>
where
    P: SiteValue + Copy,
    D: DistanceValue,
    PositionOf<N>: Into<AnyPosition>,
{
    fn position<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        WyckoffPosition::result(py, self.position)
    }
    fn point<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.point.object(py)
    }
    fn distance<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.distance.object(py)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn DistanceData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

/// How far a point lies from one Wyckoff position, with the point of the position nearest to it.
///
/// Given by `Setting.wyckoff_distances`, one for each position.
///
/// See Also
/// --------
/// Setting.wyckoff_distances : How the distance is measured.
///
/// Notes
/// -----
/// The numbers are exact for an exact point, a `Fraction` and an array of them; in floating point a
/// `float` and an array of floats.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#wyckoff-distances>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#points-in-floating-point>.
///
/// Examples
/// --------
/// The point 1/10,1/3 of the plane group ``pm`` lies 1/10 from the mirror line x = 0, position a:
///
/// >>> from fractions import Fraction
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> pm = PlaneGroup("pm").standard_setting()
/// >>> to_a = pm.wyckoff_distances([Fraction(1, 10), Fraction(1, 3)])[2]
/// >>> to_a.position.letter(), str(to_a.distance)
/// ('a', '1/10')
/// >>> print(*to_a.point)
/// 0 1/3
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct WyckoffDistance(Box<dyn DistanceData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl WyckoffDistance {
    /// The Wyckoff position.
    ///
    /// Returns
    /// -------
    /// WyckoffPosition
    ///     The position from which the distance is measured.
    ///
    /// Examples
    /// --------
    /// The distances of a point come in the order of the positions, the general one first:
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> pm = LineGroup("pm").standard_setting()
    /// >>> [d.position.letter() for d in pm.wyckoff_distances([0.25])]
    /// ['c', 'b', 'a']
    #[getter]
    fn position<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.position(py)
    }

    /// The point of the position that is nearest to the given one; in a group with translations its
    /// translate in the cell, with coordinates along the lattice in [0, 1).
    ///
    /// Returns
    /// -------
    /// ndarray
    ///     The coordinates, `Fraction` for an exact point and `float` for one in floating point.
    ///
    /// Examples
    /// --------
    /// The mirror point of the line group ``pm`` nearest to 3/8 among those of the position b is
    /// 1/2:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> pm = LineGroup("pm").standard_setting()
    /// >>> pm.wyckoff_distances([Fraction(3, 8)])[1].point
    /// array([Fraction(1, 2)], dtype=object)
    #[getter]
    fn point<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.point(py)
    }

    /// The distance: the largest amount by which a coordinate has to change, or, measured with a
    /// lattice basis, the Euclidean distance in the unit of the basis.
    ///
    /// Returns
    /// -------
    /// Fraction or float
    ///     A `Fraction` for an exact point.
    ///
    /// Examples
    /// --------
    /// The point 3/8 of the line group ``pm`` lies 1/8 from the mirror point 1/2, position b:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> pm = LineGroup("pm").standard_setting()
    /// >>> pm.wyckoff_distances([Fraction(3, 8)])[1].distance
    /// Fraction(1, 8)
    ///
    /// With a period of 8 Å this is 1 Å:
    ///
    /// >>> from symcrys.lattices import LatticeBasis
    /// >>> basis = LatticeBasis([[8.0]])
    /// >>> pm.wyckoff_distances([0.375], lattice_basis=basis)[1].distance
    /// 1.0
    #[getter]
    fn distance<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.distance(py)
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
            "WyckoffDistance(position={}, point={}, distance={})",
            self.position(py)?.repr()?,
            self.point(py)?.repr()?,
            self.distance(py)?.repr()?
        ))
    }
}

impl WyckoffDistance {
    /// The distances of a result as a `list`.
    pub(crate) fn list<const N: usize, P, D>(
        py: Python<'_>,
        distances: Vec<Distance<N, P, D>>,
    ) -> Result<Bound<'_, PyAny>>
    where
        Distance<N, P, D>: DistanceData,
    {
        list(py, distances, |d| {
            Ok(Bound::new(py, Self(Box::new(d)))?.into_any())
        })
    }
}

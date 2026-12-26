//! The symmetry elements and the asymmetric units of a setting (`crates/MAPPING.md`, "Symmetry
//! elements and asymmetric units"): `SymmetryElement`, `AsymmetricUnit`,
//! `AsymmetricUnitCondition` and `Facet`, results that only the crate makes, and `Inequality`, a
//! value with a text form, each holding the crate's value of its dimension.

use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    AsymmetricUnit as Unit, AsymmetricUnitCondition as Condition, Facet as CrateFacet,
    Inequality as CrateInequality, SymmetryElement as Element, Vector,
};

use crate::boundary::{
    GivenAs, Place, Result, Takes, VectorInput, by_dimension, dimension, integer, list,
    not_asked_of, object, reduced, text, vector_result,
};
use crate::descriptions::{optional_repr, optional_vector};
use crate::dimensions::{dimensional, with_dimension};
use crate::indices::{Uvw, dimension_of_text, parsed_in, read_dimensional};
use crate::positions::Coordinates;
use crate::vocabulary::Member;

dimensional!(
    /// The crate's `SymmetryElement` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyElement(Element)
);

/// A symmetry element of a group: a point, a line or a plane about which operations of the group
/// rotate, invert or reflect.
///
/// Given by `Setting.symmetry_elements`, each once, and `Setting.symmetry_elements_in`, all that
/// meet a box. One element stands for all rotations about it, a fourfold axis for those by 90°,
/// 180° and 270°, and is named after the one of highest order.
///
/// See Also
/// --------
/// SymmetryElementKind : The kinds of elements.
/// AffineOperationDescription : What a single operation is, and where its element lies.
///
/// Notes
/// -----
/// A rotoinversion axis is an element of its own beside the rotation axis on the same line: ``-4``
/// has 4̄ and 2 along 0,0,z.
///
/// In a grey magnetic point group, such as ``2221'``, each element is there twice, once without and
/// once with time reversal, 2 and 2′ on the same axis.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#symmetry-elements>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#symmetry-elements>.
///
/// Examples
/// --------
/// The elements of the plane group ``p2mg``: four rotation points, two mirror lines and two glide
/// lines:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> setting = PlaneGroup("p2mg").standard_setting()
/// >>> for element in setting.symmetry_elements():
/// ...     print(element.kind, element.n, "|", element.location)
/// rotation 2 | 0,0
/// rotation 2 | 1/2,0
/// rotation 2 | 0,1/2
/// rotation 2 | 1/2,1/2
/// mirror 2 | 1/4,y
/// mirror 2 | 3/4,y
/// glide 2 | x,0
/// glide 2 | x,1/2
///
/// Those of the crystal class ``-4``, two axes on one line:
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("-4").standard_setting()
/// >>> for element in setting.symmetry_elements():
/// ...     print(element.kind, element.n, "|", element.location)
/// rotoinversion 4 | 0,0,z
/// rotation 2 | 0,0,z
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SymmetryElement(AnyElement);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl SymmetryElement {
    /// What the element is: a mirror, a rotation axis and so on.
    ///
    /// Returns
    /// -------
    /// SymmetryElementKind
    ///     The kind, the same in every dimension: a mirror is a plane in space, a line in the plane
    ///     and a point on the line.
    ///
    /// Examples
    /// --------
    /// The mirror line and the glide line of the centred plane group ``cm``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("cm").standard_setting()
    /// >>> for element in setting.symmetry_elements():
    /// ...     print(repr(element.kind), element.location)
    /// <SymmetryElementKind.Mirror: 'mirror'> 0,y
    /// <SymmetryElementKind.Glide: 'glide'> 1/4,y
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElement, |e| e.kind.object(py))
    }

    /// The order of an axis or a rotation point, 4 for a fourfold one and for 4̄, 3 for 3̄; 2 for a
    /// mirror or a glide, 1 for an inversion centre.
    ///
    /// Returns
    /// -------
    /// int
    ///     The number n.
    ///
    /// Examples
    /// --------
    /// The rotation points of the plane group ``p4``, two fourfold and two twofold ones:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("p4").standard_setting()
    /// >>> [(e.n, str(e.location)) for e in setting.symmetry_elements()]
    /// [(4, '0,0'), (4, '1/2,1/2'), (2, '1/2,0'), (2, '0,1/2')]
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyElement, |e| e.n)
    }

    /// Where the element lies: the coordinates of its points, such as ``0,0`` for a point,
    /// ``1/4,y`` for a line and ``x,y,0`` for a plane.
    ///
    /// Returns
    /// -------
    /// Coordinates
    ///     The coordinates. ``str()`` writes them as text.
    ///
    /// Examples
    /// --------
    /// The axes and the planes of the crystal class ``mm2``: the twofold axis c, and the mirror
    /// planes normal to a and to b:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("mm2").standard_setting()
    /// >>> [str(e.location) for e in setting.symmetry_elements()]
    /// ['0,0,z', '0,y,z', 'x,0,z']
    #[getter]
    fn location<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElement, |e| Coordinates::result(py, e.location))
    }

    /// The direction of an axis, or that of the normal of a mirror or a glide; `None` for a
    /// rotation point of the plane and for an inversion centre.
    ///
    /// Returns
    /// -------
    /// Uvw or None
    ///     The direction.
    ///
    /// Examples
    /// --------
    /// The class ``2/m`` with unique axis b: an inversion centre, the twofold axis, and the mirror
    /// plane normal to it:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("2/m").standard_setting()
    /// >>> for element in setting.symmetry_elements():
    /// ...     print(element.kind, "|", element.axis)
    /// inversion centre | None
    /// rotation | [010]
    /// mirror | [010]
    #[getter]
    fn axis<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyElement, |e| e
            .axis
            .map(|a| Uvw::result(py, a))
            .transpose())
    }

    /// The glide vector of a glide, or the screw vector of a screw axis for the rotation by +360°/n
    /// about its direction; `None` for the other kinds.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or None
    ///     The components along the basis vectors.
    ///
    /// Notes
    /// -----
    /// Adding a lattice translation along the element gives the vectors of the other glides in it,
    /// or of the other screw rotations by the same angle; the one given is reduced into the first
    /// period of these translations.
    ///
    /// Examples
    /// --------
    /// The glide lines of the plane group ``pg`` run along b, with a glide vector of half a period:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("pg").standard_setting()
    /// >>> glide = setting.symmetry_elements()[0]
    /// >>> str(glide.location)
    /// '0,y'
    /// >>> [str(component) for component in glide.intrinsic_translation]
    /// ['0', '1/2']
    #[getter]
    fn intrinsic_translation<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyElement, |e| optional_vector(
            py,
            e.intrinsic_translation.as_ref()
        ))
    }

    /// The inversion point of a rotoinversion axis; `None` for the other kinds.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or None
    ///     The coordinates of the point. That of an inversion centre is its `location`.
    ///
    /// Examples
    /// --------
    /// The axis 4̄ of the class ``-42m`` has its inversion point at the origin:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("-42m").standard_setting()
    /// >>> axis = setting.symmetry_elements()[0]
    /// >>> str(axis.kind), axis.n
    /// ('rotoinversion', 4)
    /// >>> [str(coordinate) for coordinate in axis.inversion_point]
    /// ['0', '0', '0']
    #[getter]
    fn inversion_point<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyElement, |e| optional_vector(
            py,
            e.inversion_point.as_ref()
        ))
    }

    /// Whether the element is one with time reversal, such as ``m'`` or ``4'``; `False` in a group
    /// without time reversal.
    ///
    /// Returns
    /// -------
    /// bool
    ///     The operation of highest order decides: the axis of ``4'mm'`` is ``4'``, although its
    ///     rotation by 180° does not reverse time. In a grey group each element is there twice,
    ///     with `False` and with `True`.
    ///
    /// Examples
    /// --------
    /// The elements of the magnetic point group ``4'mm'``: a primed axis, mirrors normal to a and b
    /// without a prime, and primed ones between them:
    ///
    /// >>> from symcrys import Setting
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = Setting(MagneticPointGroup, "4'mm'")
    /// >>> for element in setting.symmetry_elements():
    /// ...     print(element.kind, element.axis, element.has_time_reversal)
    /// rotation [001] True
    /// mirror [100] False
    /// mirror [110] True
    /// mirror [010] False
    /// mirror [1-10] True
    #[getter]
    fn has_time_reversal(&self) -> bool {
        with_dimension!(&self.0, AnyElement, |e| e.has_time_reversal)
    }

    /// The dimension of the element: 0 for a point, 1 for a line or an axis, 2 for a plane.
    ///
    /// Returns
    /// -------
    /// int
    ///     0, 1 or 2.
    ///
    /// Examples
    /// --------
    /// The class ``mmm`` has an inversion centre, three twofold axes and three mirror planes:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("mmm").standard_setting()
    /// >>> [e.dimension() for e in setting.symmetry_elements()]
    /// [0, 1, 1, 1, 2, 2, 2]
    fn dimension(&self) -> usize {
        with_dimension!(&self.0, AnyElement, |e| e.dimension())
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
            "SymmetryElement(kind={}, n={}, location={}, axis={}, intrinsic_translation={}, \
             inversion_point={}, has_time_reversal={})",
            self.kind(py)?.repr()?,
            self.n(),
            self.location(py)?.repr()?,
            optional_repr(self.axis(py)?)?,
            optional_repr(self.intrinsic_translation(py)?)?,
            optional_repr(self.inversion_point(py)?)?,
            if self.has_time_reversal() {
                "True"
            } else {
                "False"
            }
        ))
    }
}

impl SymmetryElement {
    /// The elements of a result as a `list`.
    pub(crate) fn list<'py, E: Copy + Into<AnyElement>>(
        py: Python<'py>,
        elements: &[E],
    ) -> Result<Bound<'py, PyAny>> {
        list(py, elements.iter().copied(), |e| {
            Ok(Bound::new(py, Self(e.into()))?.into_any())
        })
    }
}

dimensional!(
    /// The crate's `Inequality` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyInequality(CrateInequality)
);

/// The inequality of the dimension `N` of the parts of a caller.
fn inequality_made<const N: usize>(
    coefficients: VectorInput<'_>,
    bound: i64,
) -> Result<AnyInequality>
where
    CrateInequality<N>: Into<AnyInequality>,
{
    let coefficients = *coefficients.vector::<i64, N>("coefficients")?.components();
    Ok(CrateInequality {
        coefficients,
        bound,
    }
    .into())
}

/// An inequality a·x ≤ c that bounds an asymmetric unit, in the coordinates of the conventional
/// cell: in the plane a₁x + a₂y ≤ c.
///
/// Given by `AsymmetricUnit.inequalities`, where the numbers are integers without a common factor,
/// so that x ≤ 1/2 is 2x ≤ 1; or made from a and c or from a text (`parse`).
///
/// Parameters
/// ----------
/// coefficients : array_like of int
///     The factors a of the coordinates x, y, z, as many as the dimension, 1, 2 or 3.
/// bound : int
///     The bound c.
///
/// Raises
/// ------
/// OverflowError
///     For an integer beyond the 64-bit integers.
/// ValueError
///     For another number of factors than 1, 2 or 3.
/// TypeError
///     For a factor or a bound that is no `int`.
///
/// See Also
/// --------
/// AsymmetricUnit : The region that the inequalities bound.
///
/// Notes
/// -----
/// ``str()`` writes the inequality solved for one coordinate, as the tables print it. Two values
/// are equal where their numbers are: 2x ≤ 2 and x ≤ 1 bound the same region and are not equal.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#asymmetric-units>.
///
/// Examples
/// --------
/// The asymmetric unit 0 ≤ x ≤ 1/2 of the line group ``pm``, −x ≤ 0 and 2x ≤ 1:
///
/// >>> from symcrys.line_groups import LineGroup
/// >>> unit = LineGroup("pm").standard_setting().asymmetric_unit()
/// >>> for inequality in unit.inequalities():
/// ...     print(inequality.coefficients, inequality.bound)
/// [-1] 0
/// [2] 1
///
/// Their texts, and an inequality read from its text:
///
/// >>> [str(inequality) for inequality in unit.inequalities()]
/// ['0 ≤ x', 'x ≤ 1/2']
/// >>> from symcrys import Inequality
/// >>> Inequality.parse("x <= 1/2", dimension=1) == Inequality([2], 1)
/// True
///
/// Whether a point of the plane lies in the unit of ``p4mm``, by its inequalities:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
/// >>> point = [0.1, 0.3]
/// >>> all(i.coefficients @ point <= i.bound for i in unit.inequalities())
/// True
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Inequality(AnyInequality);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl Inequality {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(coefficients: &Bound<'_, PyAny>, bound: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "Inequality";
        let place = Place::argument(OPERATION, "coefficients");
        let coefficients = VectorInput::read(coefficients, place, Takes::Integer)?;
        let n = dimension(coefficients.len(), place, GivenAs::Entries)?;
        let bound = integer(bound, Place::argument(OPERATION, "bound"))?;
        by_dimension!(n, inequality_made(coefficients, bound)).map(Self)
    }

    /// Reads one inequality as ``str()`` writes it, ``x ≤ 1/2``, with ``<=`` for ``≤`` as well and
    /// solved for any coordinate or for none, ``x - y <= 0``.
    ///
    /// Parameters
    /// ----------
    /// text : str
    ///     The text: on each side a sum of terms in the coordinates and a constant, with integers or
    ///     fractions (``1/2 - x``, ``x/2``), or such a sum in parentheses with a number before them
    ///     or a divisor after them (``(1 + x)/2``). White space may be left out, and may stand
    ///     anywhere but within a number and between a number and its letter.
    /// dimension : int
    ///     1, 2 or 3.
    ///
    /// Returns
    /// -------
    /// Inequality
    ///     The inequality, its numbers without a common factor.
    ///
    /// Raises
    /// ------
    /// ParseError
    ///     For a text of another form, among them a double inequality such as ``0 ≤ x ≤ 1/2``,
    ///     which is two inequalities.
    /// InvalidInputError
    ///     Where no coordinate remains, as in ``x ≤ x + 1``.
    /// DivisionByZeroError
    ///     For a denominator of 0.
    /// OverflowError
    ///     Where a number of the inequality has a magnitude of 2⁶³ or more.
    /// ValueError
    ///     For a dimension other than 1, 2 and 3.
    /// TypeError
    ///     For a text that is no `str`, or a dimension that is no `int` or is left out.
    ///
    /// Examples
    /// --------
    /// An inequality of the plane, 2x − y ≤ 1:
    ///
    /// >>> from symcrys import Inequality
    /// >>> inequality = Inequality.parse("x <= (1 + y)/2", dimension=2)
    /// >>> inequality.coefficients, inequality.bound
    /// (array([ 2, -1]), 1)
    #[staticmethod]
    #[pyo3(signature = (text, *, dimension))]
    fn parse(text: &Bound<'_, PyAny>, dimension: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "Inequality.parse";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        let n = dimension_of_text(Some(dimension), OPERATION)?;
        parsed_in(&text, n, OPERATION, |t, m| {
            read_dimensional!(AnyInequality, CrateInequality, t, m)
        })
        .map(Self)
    }

    /// The factors a of the coordinates x, y, z, as many as the dimension.
    ///
    /// Returns
    /// -------
    /// ndarray of int
    ///     The factors.
    ///
    /// Examples
    /// --------
    /// The last inequality of the unit of the plane group ``p4mm`` is x ≤ y, or x − y ≤ 0:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
    /// >>> unit.inequalities()[-1].coefficients
    /// array([ 1, -1])
    #[getter]
    fn coefficients<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyInequality, |e| vector_result(
            py,
            &Vector::new(e.coefficients)
        ))
    }

    /// The bound c.
    ///
    /// Returns
    /// -------
    /// int
    ///     The bound.
    ///
    /// Examples
    /// --------
    /// The second inequality of the unit of the plane group ``p4mm`` is x ≤ 1/2, or 2x ≤ 1:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
    /// >>> inequality = unit.inequalities()[1]
    /// >>> inequality.coefficients, inequality.bound
    /// (array([2, 0]), 1)
    #[getter]
    fn bound(&self) -> i64 {
        with_dimension!(&self.0, AnyInequality, |e| e.bound)
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyInequality, |e| e.to_string())
    }

    /// The parts, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "Inequality({}, {})",
            self.coefficients_listed(py)?.repr()?,
            self.bound()
        ))
    }

    /// The class and the parts, which its constructor takes, by which `pickle` and `copy` make
    /// the value again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let (py, this) = (slf.py(), slf.get());
        reduced(
            &slf.get_type(),
            vec![this.coefficients_listed(py)?, object(py, this.bound())?],
            &[],
        )
    }
}

impl Inequality {
    /// The coefficients as a list, as the constructor takes them.
    fn coefficients_listed<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.coefficients(py)?.call_method0("tolist")
    }
}

dimensional!(
    /// The crate's `AsymmetricUnitCondition` of the dimension 1, 2 or 3.
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyCondition(Condition)
);

/// A condition of an asymmetric unit as the tables print it: one inequality, a double inequality
/// such as 0 ≤ x ≤ 1/2, or a bound by the least of several values, y ≤ min(1 − x, 2x).
///
/// Given by `AsymmetricUnit.conditions`.
///
/// See Also
/// --------
/// Inequality : The inequalities of which a condition consists.
///
/// Notes
/// -----
/// ``str()`` writes the condition.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#asymmetric-units>.
///
/// Examples
/// --------
/// The last condition of the unit of the plane group ``p31m`` is two inequalities:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> unit = PlaneGroup("p31m").standard_setting().asymmetric_unit()
/// >>> condition = unit.conditions()[-1]
/// >>> str(condition)
/// 'y ≤ min(1 - x, x)'
/// >>> [str(inequality) for inequality in condition.inequalities()]
/// ['y ≤ 1 - x', 'y ≤ x']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct AsymmetricUnitCondition(AnyCondition);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl AsymmetricUnitCondition {
    /// The inequalities of the condition, which hold together.
    ///
    /// Returns
    /// -------
    /// list of Inequality
    ///     One, the lower and the upper bound of a double inequality, or one for each value of a
    ///     ``min``.
    ///
    /// Examples
    /// --------
    /// The first condition of the unit of the plane group ``p2``, 0 ≤ x ≤ 1/2:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p2").standard_setting().asymmetric_unit()
    /// >>> unit.conditions()[0].inequalities()
    /// [Inequality([-1, 0], 0), Inequality([2, 0], 1)]
    fn inequalities<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyCondition, |c| list(
            py,
            c.inequalities().iter().copied(),
            |e| Ok(Bound::new(py, Inequality(e.into()))?.into_any())
        ))
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyCondition, |c| c.to_string())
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
            "AsymmetricUnitCondition(inequalities={})",
            self.inequalities(py)?.repr()?
        ))
    }
}

/// A side of an asymmetric unit: in the plane an edge, on the line an end point.
///
/// Given by `AsymmetricUnit.facets`.
///
/// See Also
/// --------
/// AsymmetricUnit.edges : The edges of a unit of the plane along its boundary.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#asymmetric-units>.
///
/// Examples
/// --------
/// The unit of the plane group ``p4mm`` is a triangle. Each side has its two corners and the
/// inequality on whose limit it lies:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
/// >>> corners = [", ".join(str(c) for c in v) for v in unit.vertices()]
/// >>> for side in unit.facets():
/// ...     limit = unit.inequalities()[side.inequality]
/// ...     ends = [corners[k] for k in side.vertices]
/// ...     print(ends, limit.coefficients, limit.bound)
/// ['0, 0', '0, 1/2'] [-1  0] 0
/// ['1/2, 1/2', '0, 1/2'] [0 2] 1
/// ['0, 0', '1/2, 1/2'] [ 1 -1] 0
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Facet(&'static CrateFacet);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl Facet {
    /// The index of the inequality on whose limit the side lies, in `AsymmetricUnit.inequalities`,
    /// counted from 0; of several the first.
    ///
    /// Returns
    /// -------
    /// int
    ///     The index.
    ///
    /// Examples
    /// --------
    /// The first side of the unit of ``p4mm`` lies on the limit of −x ≤ 0, the line x = 0:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
    /// >>> side = unit.facets()[0]
    /// >>> unit.inequalities()[side.inequality]
    /// Inequality([-1, 0], 0)
    #[getter]
    fn inequality(&self) -> usize {
        self.0.inequality
    }

    /// The indices of the corners on the side, in `AsymmetricUnit.vertices`, counted from 0 and
    /// ascending.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     Two indices for an edge, one for an end point on the line. An edge that runs to infinity
    ///     has one, and so has each line of a strip.
    ///
    /// Examples
    /// --------
    /// The first side of the unit of ``p4mm`` runs from 0, 0 to 0, 1/2:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
    /// >>> side = unit.facets()[0]
    /// >>> for k in side.vertices:
    /// ...     print(*unit.vertices()[k])
    /// 0 0
    /// 0 1/2
    #[getter]
    fn vertices(&self) -> Vec<usize> {
        self.0.vertices.to_vec()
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
    fn __repr__(&self) -> String {
        format!(
            "Facet(inequality={}, vertices={:?})",
            self.inequality(),
            self.vertices()
        )
    }
}

/// An asymmetric unit of the crate, held where the crate holds it.
type UnitOf<const N: usize> = &'static Unit<N>;

dimensional!(
    /// An asymmetric unit of the crate of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq)]
    AnyUnit(UnitOf)
);

/// The asymmetric unit of a group with translations: a region that holds a point of every orbit,
/// and two points of one orbit only on its boundary.
///
/// Given by `Setting.asymmetric_unit`. It is described by its inequalities and by the region they
/// bound: its vertices, its sides (facets) and the directions in which it extends to infinity, all
/// exact, in the coordinates of the conventional cell.
///
/// See Also
/// --------
/// Setting.orbit : The images of a point in one cell.
///
/// Notes
/// -----
/// Another region would serve as well; this is the one that the International Tables give for a
/// plane or frieze group, and the tables of Litvin for a line group. ``str()`` writes it as they
/// print it.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#asymmetric-units>.
///
/// Examples
/// --------
/// The unit of the plane group ``p4mm`` is a triangle, an eighth of the cell. Its corners are the
/// two fourfold points and a twofold one:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
/// >>> str(unit)
/// '0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y'
/// >>> for corner in unit.vertices():
/// ...     print(*corner)
/// 0 0
/// 1/2 1/2
/// 0 1/2
///
/// The unit of the frieze group ``p2mm`` has two corners and extends to infinity along +y:
///
/// >>> from symcrys.frieze_groups import FriezeGroup
/// >>> unit = FriezeGroup("p2mm").standard_setting().asymmetric_unit()
/// >>> for corner in unit.vertices():
/// ...     print(*corner)
/// 0 0
/// 1/2 0
/// >>> unit.directions()
/// [array([0, 1])]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct AsymmetricUnit(AnyUnit);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl AsymmetricUnit {
    /// For each edge of a unit of the plane between two successive `vertices`, the index of its
    /// inequality, counted from 0.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     Edge i runs from vertex i to vertex i + 1, in a bounded unit the last one back to the
    ///     first. A strip has no edge between vertices, and the list is empty.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a unit of another dimension.
    ///
    /// See Also
    /// --------
    /// AsymmetricUnit.facets : All sides, with those that run to infinity.
    ///
    /// Examples
    /// --------
    /// The edges of the unit of ``p4mm`` along its boundary: first the diagonal x = y from 0, 0 to
    /// 1/2, 1/2, then y = 1/2 and x = 0:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p4mm").standard_setting().asymmetric_unit()
    /// >>> for k in unit.edges():
    /// ...     limit = unit.inequalities()[k]
    /// ...     print(limit.coefficients, limit.bound)
    /// [ 1 -1] 0
    /// [0 2] 1
    /// [-1  0] 0
    fn edges(&self) -> Result<Vec<usize>> {
        match &self.0 {
            AnyUnit::Two(unit) => Ok(unit.edges()),
            other => Err(not_asked_of(
                "AsymmetricUnit.edges",
                "units",
                &[2],
                other.dimension(),
            )),
        }
    }

    /// The inequalities that bound the unit, two for a condition such as 0 ≤ x ≤ 1/2: −x ≤ 0 and 2x
    /// ≤ 1.
    ///
    /// Returns
    /// -------
    /// list of Inequality
    ///     Those of the tables from which the unit is taken, in their order, also one on whose
    ///     limit no side lies, such as x ≤ 2/3 of ``p3``.
    ///
    /// See Also
    /// --------
    /// AsymmetricUnit.conditions : The inequalities joined as the tables print them.
    ///
    /// Examples
    /// --------
    /// The unit 0 ≤ x ≤ 1/2, 0 ≤ y ≤ 1 of the plane group ``pm``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("pm").standard_setting().asymmetric_unit()
    /// >>> for inequality in unit.inequalities():
    /// ...     print(inequality.coefficients, inequality.bound)
    /// [-1  0] 0
    /// [2 0] 1
    /// [ 0 -1] 0
    /// [0 1] 1
    fn inequalities<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(
            py,
            u.inequalities().iter().copied(),
            |e| Ok(Bound::new(py, Inequality(e.into()))?.into_any())
        ))
    }

    /// The conditions of the unit as the tables print them, each with its inequalities.
    ///
    /// Returns
    /// -------
    /// list of AsymmetricUnitCondition
    ///     The conditions in the order of `inequalities`, each of which belongs to one of them. A
    ///     coordinate that no condition bounds is free, as in a strip of a frieze group.
    ///
    /// Examples
    /// --------
    /// The conditions of the unit of the plane group ``p3``, with the number of inequalities of
    /// each:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p3").standard_setting().asymmetric_unit()
    /// >>> for condition in unit.conditions():
    /// ...     print(condition, len(condition.inequalities()))
    /// 0 ≤ x ≤ 2/3 2
    /// 0 ≤ y ≤ 2/3 2
    /// x ≤ (1 + y)/2 1
    /// y ≤ min(1 - x, (1 + x)/2) 2
    fn conditions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(
            py,
            u.conditions().into_iter(),
            |c| Ok(Bound::new(py, AsymmetricUnitCondition(c.into()))?.into_any())
        ))
    }

    /// The corners of the unit, in the plane counter-clockwise (from a towards b), on the line its
    /// end points.
    ///
    /// Returns
    /// -------
    /// list of ndarray of Fraction
    ///     The coordinates of the corners. In the plane they begin with the lowest corner, the
    ///     smallest y and then the smallest x; in a half-strip with the corner where the boundary
    ///     comes in from infinity. A strip has no corners: given is the point with y = 0 on each of
    ///     its two lines, 0,0 and 1,0 for 0 ≤ x ≤ 1.
    ///
    /// Examples
    /// --------
    /// The five corners of the unit of the plane group ``p3``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p3").standard_setting().asymmetric_unit()
    /// >>> for corner in unit.vertices():
    /// ...     print(*corner)
    /// 0 0
    /// 1/2 0
    /// 2/3 1/3
    /// 1/3 2/3
    /// 0 1/2
    fn vertices<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.vertices().iter(), |v| {
            vector_result(py, v)
        }))
    }

    /// The sides of the unit, in the order of their inequalities: in the plane its edges, those
    /// that run to infinity included, on the line its end points.
    ///
    /// Returns
    /// -------
    /// list of Facet
    ///     The sides, each with its inequality and its corners.
    ///
    /// See Also
    /// --------
    /// AsymmetricUnit.edges : The edges between corners, along the boundary.
    ///
    /// Examples
    /// --------
    /// The half-strip of the frieze group ``p2mm`` has three sides. Each of the first two runs to
    /// infinity from a corner, the third lies between both:
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> unit = FriezeGroup("p2mm").standard_setting().asymmetric_unit()
    /// >>> [side.vertices for side in unit.facets()]
    /// [[0], [1], [0, 1]]
    fn facets<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.facets().iter(), |f| {
            Ok(Bound::new(py, Facet(f))?.into_any())
        }))
    }

    /// The directions in which the unit extends to infinity, each the shortest integer vector along
    /// it; empty for a bounded unit.
    ///
    /// Returns
    /// -------
    /// list of ndarray of int
    ///     The vectors. A half-strip of a frieze group has one, 0,1; a strip has both senses, 0,−1
    ///     and 0,1.
    ///
    /// Examples
    /// --------
    /// The strip of the frieze group ``p1``, the half-strip of ``p11m``, with a mirror line along
    /// a, and the bounded unit of a plane group:
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> groups = [FriezeGroup("p1"), FriezeGroup("p11m"), PlaneGroup("p1")]
    /// >>> for group in groups:
    /// ...     unit = group.standard_setting().asymmetric_unit()
    /// ...     print(repr(group), [d.tolist() for d in unit.directions()])
    /// <FriezeGroup.P1: 'p1'> [[0, -1], [0, 1]]
    /// <FriezeGroup.P11m: 'p11m'> [[0, 1]]
    /// <PlaneGroup.P1: 'p1'> []
    fn directions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.directions().iter(), |d| {
            vector_result(py, d)
        }))
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyUnit, |u| u.to_string())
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
            "AsymmetricUnit(inequalities={}, vertices={}, facets={}, directions={})",
            self.inequalities(py)?.repr()?,
            self.vertices(py)?.repr()?,
            self.facets(py)?.repr()?,
            self.directions(py)?.repr()?
        ))
    }
}

impl AsymmetricUnit {
    /// The object of an asymmetric unit of a result.
    pub(crate) fn result(py: Python<'_>, unit: impl Into<AnyUnit>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(unit.into()))?.into_any())
    }
}

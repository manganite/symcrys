//! The symmetry elements and the asymmetric units of a setting (`crates/MAPPING.md`, "Symmetry
//! elements and asymmetric units"): `SymmetryElement`, `AsymmetricUnit`, `Inequality` and
//! `Facet`, results that only the crate makes, each holding the crate's value of its dimension.

use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    AsymmetricUnit as Unit, Facet as CrateFacet, Inequality as CrateInequality,
    SymmetryElement as Element, Vector,
};

use crate::boundary::{Result, list, not_asked_of, vector_result};
use crate::descriptions::{optional_repr, optional_vector};
use crate::dimensions::{dimensional, with_dimension};
use crate::indices::Uvw;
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
/// One element stands for all rotations about it, a fourfold axis for those by 90°, 180° and 270°,
/// and is named after the one of highest order. A rotoinversion axis is an element of its own
/// beside the rotation axis on the same line: ``-4`` has 4̄ and 2 along 0,0,z. Given by
/// `Setting.symmetry_elements` and `Setting.symmetry_elements_in`.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#symmetry-elements>.
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> [str(e.location) for e in PlaneGroup.Cm.standard_setting().symmetry_elements()]
/// ['0,y', '1/4,y']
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
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.Cm.standard_setting().symmetry_elements()[1].kind
    /// <SymmetryElementKind.Glide: 'glide'>
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElement, |e| e.kind.object(py))
    }

    /// The order of an axis or a rotation point, 4 for a fourfold one and for 4̄, 3 for 3̄; 2 for a
    /// mirror or a glide, 1 for an inversion centre.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [e.n for e in PlaneGroup.P4.standard_setting().symmetry_elements()]
    /// [4, 4, 2, 2]
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyElement, |e| e.n)
    }

    /// Where the element lies: the coordinates of its points, such as ``0,0`` for a point,
    /// ``1/4,y`` for a line and ``x,y,0`` for a plane.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> str(FriezeGroup.P2mg.standard_setting().symmetry_elements()[2].location)
    /// '1/4,y'
    #[getter]
    fn location<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElement, |e| Coordinates::result(py, e.location))
    }

    /// The direction of an axis, or that of the normal of a mirror or a glide; `None` for a
    /// rotation point of the plane and for an inversion centre.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.Pm.standard_setting().symmetry_elements()[0].axis
    /// Uvw(1, 0)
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
    /// Adding a lattice translation along the element gives the vectors of the other glides in it,
    /// or of the other screw rotations by the same angle; the one given is reduced into the first
    /// period of these translations.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.Pg.standard_setting().symmetry_elements()[0].intrinsic_translation
    /// array([Fraction(0, 1), Fraction(1, 2)], dtype=object)
    #[getter]
    fn intrinsic_translation<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyElement, |e| optional_vector(
            py,
            e.intrinsic_translation.as_ref()
        ))
    }

    /// The inversion point of a rotoinversion axis; `None` for the other kinds.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> axis = CrystalClass.Bar4.standard_setting().symmetry_elements()[0]
    /// >>> axis.kind, list(axis.inversion_point)
    /// (<SymmetryElementKind.Rotoinversion: 'rotoinversion'>, [Fraction(0, 1), Fraction(0, 1), Fraction(0, 1)])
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
    /// The operation of highest order decides: the axis of ``4'mm'`` is ``4'``, although its
    /// rotation by 180° does not reverse time.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P2.standard_setting().symmetry_elements()[0].has_time_reversal
    /// False
    #[getter]
    fn has_time_reversal(&self) -> bool {
        with_dimension!(&self.0, AnyElement, |e| e.has_time_reversal)
    }

    /// The dimension of the element: 0 for a point, 1 for a line or an axis, 2 for a plane.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [e.dimension() for e in CrystalClass.Mmm.standard_setting().symmetry_elements()]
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

/// An inequality a·x ≤ c that bounds an asymmetric unit, in the coordinates of the conventional
/// cell: in the plane a₁x + a₂y ≤ c.
///
/// The numbers are integers without a common factor, so that x ≤ 1/2 is 2x ≤ 1. Given by
/// `AsymmetricUnit.inequalities`.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units>.
///
/// >>> from symcrys.frieze_groups import FriezeGroup
/// >>> upper = FriezeGroup.P2mm.standard_setting().asymmetric_unit().inequalities()[1]
/// >>> upper.coefficients, upper.bound
/// (array([2, 0]), 1)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Inequality(AnyInequality);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl Inequality {
    /// The factors a of the coordinates x, y, z, as many as the dimension.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P4mm.standard_setting().asymmetric_unit().inequalities()[4].coefficients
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
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P4mm.standard_setting().asymmetric_unit().inequalities()[4].bound
    /// 0
    #[getter]
    fn bound(&self) -> i64 {
        with_dimension!(&self.0, AnyInequality, |e| e.bound)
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
            "Inequality(coefficients={}, bound={})",
            self.coefficients(py)?.repr()?,
            self.bound()
        ))
    }
}

/// A side of an asymmetric unit: in the plane an edge, on the line an end point.
///
/// Given by `AsymmetricUnit.facets`.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units>.
///
/// >>> from symcrys.line_groups import LineGroup
/// >>> [(f.inequality, f.vertices) for f in LineGroup.Pm.standard_setting().asymmetric_unit().facets()]
/// [(0, [0]), (1, [1])]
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
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P4mm.standard_setting().asymmetric_unit().facets()[0].inequality
    /// 0
    #[getter]
    fn inequality(&self) -> usize {
        self.0.inequality
    }

    /// The indices of the corners on the side, in `AsymmetricUnit.vertices`, counted from 0 and
    /// ascending.
    ///
    /// An edge that runs to infinity has one, and so has each line of a strip.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P4mm.standard_setting().asymmetric_unit().facets()[0].vertices
    /// [0, 2]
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
/// It is given by its inequalities and by the region they bound: its vertices, its sides (facets)
/// and the directions in which it extends to infinity, all exact, in the coordinates of the
/// conventional cell. Another region would serve as well; this is the one printed for the group.
/// Given by `Setting.asymmetric_unit`.
///
/// Printed source: ITA 2016 Chapter 2.2 (pp. 176–192) for the plane groups, ITC Vol. E (2010)
/// Part 2 (pp. 32–38) for the frieze groups, D. B. Litvin, *Magnetic Space Groups* (2007),
/// Table 3-1D for the line groups.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units>.
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> unit = PlaneGroup.P4mm.standard_setting().asymmetric_unit()
/// >>> [", ".join(str(c) for c in v) for v in unit.vertices()]
/// ['0, 0', '1/2, 1/2', '0, 1/2']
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
    /// Edge i runs from vertex i to vertex i + 1, in a bounded unit the last one back to the first.
    /// A strip has no edge between vertices, and the list is empty.
    ///
    /// Raises `ValueError` for a unit of another dimension.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P4mm.standard_setting().asymmetric_unit().edges()
    /// [4, 3, 0]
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

    /// The inequalities that bound the unit, two for a condition such as 0 ≤ x ≤ 1/2: −x ≤ 0 and
    /// 2x ≤ 1.
    ///
    /// They are those printed for the group, also where one touches no side, such as x ≤ 2/3 of
    /// ``p3``.
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> [(i.coefficients, i.bound) for i in LineGroup.Pm.standard_setting().asymmetric_unit().inequalities()]
    /// [(array([-1]), 0), (array([2]), 1)]
    fn inequalities<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(
            py,
            u.inequalities().iter().copied(),
            |e| Ok(Bound::new(py, Inequality(e.into()))?.into_any())
        ))
    }

    /// The corners of the unit, in the plane counter-clockwise (from a towards b), on the line its
    /// end points.
    ///
    /// In the plane they begin with the lowest corner, the smallest y and then the smallest x; in a
    /// half-strip with the corner where the boundary comes in from infinity. A strip has no
    /// corners: given is the point with y = 0 on each of its two lines, 0,0 and 1,0 for 0 ≤ x ≤ 1.
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> LineGroup.Pm.standard_setting().asymmetric_unit().vertices()
    /// [array([Fraction(0, 1)], dtype=object), array([Fraction(1, 2)], dtype=object)]
    fn vertices<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.vertices().iter(), |v| {
            vector_result(py, v)
        }))
    }

    /// The sides of the unit, in the order of their inequalities: in the plane its edges, those
    /// that run to infinity included, on the line its end points.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> len(PlaneGroup.P4mm.standard_setting().asymmetric_unit().facets())
    /// 3
    fn facets<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.facets().iter(), |f| {
            Ok(Bound::new(py, Facet(f))?.into_any())
        }))
    }

    /// The directions in which the unit extends to infinity, each the shortest integer vector along
    /// it; empty for a bounded unit.
    ///
    /// A half-strip of a frieze group has one, 0,1; a strip has both senses, 0,−1 and 0,1.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> FriezeGroup.P2mm.standard_setting().asymmetric_unit().directions()
    /// [array([0, 1])]
    fn directions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.directions().iter(), |d| {
            vector_result(py, d)
        }))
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

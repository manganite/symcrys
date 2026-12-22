//! The symmetry elements and the asymmetric units of a setting (`crates/MAPPING.md`, "Symmetry
//! elements and asymmetric units"): `SymmetryElement`, `AsymmetricUnit`, `Inequality` and
//! `Facet`, results that only the crate makes, each holding the crate's value of its dimension.

use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    AsymmetricUnit as Unit, Facet as CrateFacet, Inequality as CrateInequality,
    SymmetryElement as Element, Vector,
};

use crate::boundary::{Refusal, Result, list, vector_result};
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

/// A symmetry element of a group with translations or of a point group (ITA 2016 § 1.2.3, Table
/// 1.2.3.1, pp. 20–21): its kind, after its defining operation, the n of that operation, its
/// geometric element (the location: a point, a line or a plane, written as ITA writes the location
/// of an operation), the axis of its defining operation, its glide or screw vector, its inversion
/// point, and whether its defining operation reverses time. A result that only the crate makes.
/// The crate's ``SymmetryElement``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.SymmetryElement.html>.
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
    /// The kind, after the defining operation, a member of `SymmetryElementKind`.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.Cm.standard_setting().symmetry_elements()[1].kind
    /// <SymmetryElementKind.Glide: 'glide'>
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElement, |e| e.kind.object(py))
    }

    /// The n of the defining operation: of a rotation point or axis the highest n of a rotation
    /// about it, of a rotoinversion axis the n of n̄, 2 for a mirror or glide, 1 for a centre.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [e.n for e in PlaneGroup.P4.standard_setting().symmetry_elements()]
    /// [4, 4, 2, 2]
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyElement, |e| e.n)
    }

    /// The geometric element, a `Coordinates`: a point, a line or a plane, with as many
    /// parameters as it has directions; for a rotoinversion its axis.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> str(FriezeGroup.P2mg.standard_setting().symmetry_elements()[2].location)
    /// '1/4,y'
    #[getter]
    fn location<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElement, |e| Coordinates::result(py, e.location))
    }

    /// The axis of the defining operation as the setting describes it, a `Uvw`: the normal of a
    /// mirror or glide, the axis of a rotation or rotoinversion of space; `None` for a rotation of
    /// the plane and for a centre.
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

    /// The glide vector of a glide, the screw vector of a screw axis, exact fractions; `None`
    /// for the other kinds.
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

    /// The inversion point of a rotoinversion axis, exact fractions; `None` otherwise.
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

    /// Whether the defining operation is combined with time reversal; ``False`` in a family
    /// without time reversal.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P2.standard_setting().symmetry_elements()[0].has_time_reversal
    /// False
    #[getter]
    fn has_time_reversal(&self) -> bool {
        with_dimension!(&self.0, AnyElement, |e| e.has_time_reversal)
    }

    /// The dimension of the geometric element: 0 for a point, 1 for a line, 2 for a plane; for a
    /// rotoinversion that of its axis.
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

/// An inequality a·x ≤ c of an asymmetric unit in the basis of the conventional cell: its
/// coefficients a, one per coordinate, and its bound c, integers without a common factor. A
/// result that only the crate makes. The crate's ``Inequality``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.Inequality.html>.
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
    /// The coefficients a of the coordinates x, y, z, as many as the dimension.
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

/// A facet of an asymmetric unit: a face of one dimension less than the space (on the line an
/// end point, in the plane an edge), on the line, plane or point of an inequality that holds it
/// with equality: the index of the first such inequality and the indices of its vertices. A
/// result that only the crate makes. The crate's ``Facet``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.Facet.html>.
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
    /// The 0-based index into the inequalities of the unit of the first, in their order, that
    /// holds the facet with equality.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P4mm.standard_setting().asymmetric_unit().facets()[0].inequality
    /// 0
    #[getter]
    fn inequality(&self) -> usize {
        self.0.inequality
    }

    /// The 0-based indices into the vertices of the unit of the vertices of the facet,
    /// ascending.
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

/// The asymmetric unit of a group with translations as its family prints it (ITA 2016 § 2.1.3.8,
/// pp. 159–160; ITC Vol. E § 1.2.8.1, p. 15): its inequalities, all of them in their printed
/// order, and the convex region they bound, given by its vertices, its facets and the directions
/// in which it is unbounded, exactly, in the basis of the conventional cell. A result that only
/// the crate makes. The crate's ``AsymmetricUnit``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.AsymmetricUnit.html>.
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
    /// The edges of a unit of the plane in the order of its boundary, counter-clockwise: the
    /// index of the inequality of each. Of the units of the plane only.
    ///
    /// Raises `ValueError` for a unit of another dimension.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P4mm.standard_setting().asymmetric_unit().edges()
    /// [4, 3, 0]
    fn edges(&self) -> Result<Vec<usize>> {
        match &self.0 {
            AnyUnit::Two(unit) => Ok(unit.edges()),
            other => Err(Refusal::Value(format!(
                "AsymmetricUnit.edges: a question of the units of the plane, of dimension 2, \
                 where this one is of dimension {}",
                other.dimension()
            ))),
        }
    }

    /// The printed inequalities, all of them in their printed order, each an `Inequality`: a
    /// double inequality gives one per bound (0 ≤ x ≤ 1/2: −x ≤ 0, then 2x ≤ 1).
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

    /// The vertices, exact fractions in the basis of the conventional cell; in the plane in the
    /// order of the boundary, counter-clockwise.
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> LineGroup.Pm.standard_setting().asymmetric_unit().vertices()
    /// [array([Fraction(0, 1)], dtype=object), array([Fraction(1, 2)], dtype=object)]
    fn vertices<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.vertices().iter(), |v| {
            vector_result(py, v)
        }))
    }

    /// The facets, in the order of their inequalities, each a `Facet`: on the line the end
    /// points, in the plane the edges, in space the faces.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> len(PlaneGroup.P4mm.standard_setting().asymmetric_unit().facets())
    /// 3
    fn facets<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyUnit, |u| list(py, u.facets().iter(), |f| {
            Ok(Bound::new(py, Facet(f))?.into_any())
        }))
    }

    /// The directions in which the unit is unbounded, integer vectors; empty for a bounded unit.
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

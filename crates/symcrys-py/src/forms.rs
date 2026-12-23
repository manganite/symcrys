//! `CrystalForm`, a crystal form of a point group (`crates/MAPPING.md`, "Crystal forms and
//! indices"), one class generic over its type of form, holding the crate's form of its dimension.

use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::CrystalForm as Form;

use crate::boundary::{Result, quoted};
use crate::dimensions::{dimensional, with_dimension};
use crate::indices::SymbolicIndices;
use crate::vocabulary::Member;

dimensional!(
    /// The crate's `CrystalForm` of the dimension 1, 2 or 3.
    #[derive(Clone, PartialEq, Eq)]
    AnyForm(Form)
);

/// One crystal form of a point group, a set of equivalent faces: its type, the indices of one face,
/// the number of its faces and their symmetry.
///
/// In the plane it is an edge form, on the line a form of one or two points. Given by
/// `Setting.crystal_forms`. Generic over the type of the form, a `CrystalFormType`, a
/// `PlaneCrystalFormType` or a `LineCrystalFormType`, by the dimension.
///
/// Printed source: ITA 2016 Table 3.2.3.2 (pp. 745–769) for the crystal classes and
/// Table 3.2.3.1 (pp. 742–744) for the plane point groups.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#crystal-forms>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> form = CrystalClass.MBar3M.standard_setting().crystal_forms()[-1]
/// >>> form.letter(), form.multiplicity(), form.form_type()
/// ('a', 6, <CrystalFormType.Cube: 'cube'>)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, generic)]
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct CrystalForm(AnyForm);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl CrystalForm {
    /// The letter of the Wyckoff position to which the faces belong.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[0].letter()
    /// 'd'
    fn letter(&self) -> String {
        with_dimension!(&self.0, AnyForm, |f| f.letter().to_string())
    }

    /// The number of faces of the form, in the plane of edges, on the line of points.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[0].multiplicity()
    /// 8
    fn multiplicity(&self) -> usize {
        with_dimension!(&self.0, AnyForm, |f| f.multiplicity())
    }

    /// The face symmetry as an oriented symbol, such as ``..m`` or ``4mm``: the site symmetry of
    /// the Wyckoff position of the faces (`WyckoffPosition.site_symmetry_symbol`).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[2].face_symmetry_symbol()
    /// '.m.'
    fn face_symmetry_symbol(&self) -> String {
        with_dimension!(&self.0, AnyForm, |f| f.face_symmetry_symbol().to_owned())
    }

    /// The operations of the face symmetry, those that leave the face of `miller_indices` unchanged
    /// for every value of its indices: their indices in `Setting.operations`, counted from 0 and
    /// ascending.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mm2.standard_setting().crystal_forms()[-1].face_symmetry_operations()
    /// [0, 1, 2, 3]
    fn face_symmetry_operations(&self) -> Vec<usize> {
        with_dimension!(&self.0, AnyForm, |f| f.face_symmetry_operations().to_vec())
    }

    /// Whether the form is a basic form of its position; otherwise it is a limiting form, a special
    /// shape that the basic form takes at certain indices.
    ///
    /// A position has one basic form, but two for the faces (hhl) of ``-43m`` and ``m-3m``, for
    /// ``|h| < |l|`` and ``|h| > |l|``. A limiting form has the number of faces and the face
    /// symmetry of the basic form, but another type: the ditetragonal prism (hk0) of ``4mm`` beside
    /// the ditetragonal pyramid (hkl).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[0].is_basic()
    /// True
    fn is_basic(&self) -> bool {
        with_dimension!(&self.0, AnyForm, |f| f.is_basic())
    }

    /// The type of the form, such as the tetragonal prism.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.Four.standard_setting().crystal_forms()[0].form_type()
    /// <PlaneCrystalFormType.Square: 'square'>
    fn form_type<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyForm, |f| f.form_type().object(py))
    }

    /// The Miller indices of one face of the form, from which the group makes the others: letters
    /// where an index is free, as in ``h,h,l``, otherwise numbers, as in ``1,0,0``.
    ///
    /// On hexagonal axes the index i = −(h + k) is added: h, k, i, l in space, as in ``h,0,-h,l``,
    /// and h, k, i in the plane.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> str(CrystalClass.MBar3M.standard_setting().crystal_forms()[-1].miller_indices())
    /// '1,0,0'
    fn miller_indices<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyForm, |f| SymbolicIndices::result(
            py,
            *f.miller_indices()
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
        Ok(format!(
            "CrystalForm(letter={}, multiplicity={}, face_symmetry_symbol={}, \
             face_symmetry_operations={:?}, is_basic={}, form_type={}, miller_indices={})",
            quoted(&self.letter()),
            self.multiplicity(),
            quoted(&self.face_symmetry_symbol()),
            self.face_symmetry_operations(),
            if self.is_basic() { "True" } else { "False" },
            self.form_type(py)?.repr()?,
            self.miller_indices(py)?.repr()?
        ))
    }
}

impl CrystalForm {
    /// The object of a form of a result.
    pub(crate) fn result<'py, F: Clone + Into<AnyForm>>(
        py: Python<'py>,
        form: &F,
    ) -> Result<Bound<'py, PyAny>> {
        Ok(Bound::new(py, Self(form.clone().into()))?.into_any())
    }
}

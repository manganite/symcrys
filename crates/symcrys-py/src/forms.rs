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

/// A crystal form of a point group: the set of the faces (in the plane the edges, on the line
/// the points) that the group generates from one, a basic or a limiting form of a Wyckoff position
/// of the faces (ITA 2016 § 3.2.1.2, pp. 721–723): its Wyckoff letter, its multiplicity, the
/// oriented symbol of the site symmetry of its faces, whether it is basic (characteristic) or
/// limiting, its type and the Miller indices of its first face. Generic over its type of form
/// `F`: `CrystalFormType` in space, `PlaneCrystalFormType` in the plane, `LineCrystalFormType` on
/// the line. A result that
/// only the crate makes. The crate's ``CrystalForm``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.CrystalForm.html>.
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
    /// The Wyckoff letter of the form, a string of one character.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[0].letter()
    /// 'd'
    fn letter(&self) -> String {
        with_dimension!(&self.0, AnyForm, |f| f.letter().to_string())
    }

    /// The multiplicity: the number of the faces of the form.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[0].multiplicity()
    /// 8
    fn multiplicity(&self) -> usize {
        with_dimension!(&self.0, AnyForm, |f| f.multiplicity())
    }

    /// The oriented symbol of the site symmetry of the faces (``..m``, ``4mm``).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[2].face_symmetry_symbol()
    /// '.m.'
    fn face_symmetry_symbol(&self) -> String {
        with_dimension!(&self.0, AnyForm, |f| f.face_symmetry_symbol().to_owned())
    }

    /// The face symmetry of the form: the indices, counted from 0, of the operations of the
    /// setting that map its first face onto itself for every value of its indices, ascending.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mm2.standard_setting().crystal_forms()[-1].face_symmetry_operations()
    /// [0, 1, 2, 3]
    fn face_symmetry_operations(&self) -> Vec<usize> {
        with_dimension!(&self.0, AnyForm, |f| f.face_symmetry_operations().to_vec())
    }

    /// Whether the form is basic (characteristic) rather than limiting.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().crystal_forms()[0].is_basic()
    /// True
    fn is_basic(&self) -> bool {
        with_dimension!(&self.0, AnyForm, |f| f.is_basic())
    }

    /// The type of the form, a member of the types of crystal forms of its dimension.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.Four.standard_setting().crystal_forms()[0].form_type()
    /// <PlaneCrystalFormType.Square: 'square'>
    fn form_type<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyForm, |f| f.form_type().object(py))
    }

    /// The Miller indices of the first face of the form, written with the letters h, k, l.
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

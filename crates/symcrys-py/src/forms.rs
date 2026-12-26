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
/// Given by `Setting.crystal_forms` and `Setting.crystal_form`. In the plane it is an edge form, on the line a form of one or
/// two points.
///
/// See Also
/// --------
/// WyckoffPosition : The position to which the faces of a form belong.
/// SymbolicIndices : The indices of a face in letters.
///
/// Notes
/// -----
/// For the crystal classes and the plane point groups the forms are those of the International
/// Tables. For the settings with unique axis a, ``2mm`` and ``m2m`` of ``mm2`` and ``11m`` of the
/// plane point group ``m`` they list no forms; these are those of the listed settings on the
/// changed axes.
///
/// For annotations the class is generic over the type of the form, a `CrystalFormType`, a
/// `PlaneCrystalFormType` or a `LineCrystalFormType`, by the dimension.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#crystal-forms>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#crystal-forms>.
///
/// Examples
/// --------
/// The forms of the class ``m-3``, that of pyrite, whose crystals show the pentagon-dodecahedron,
/// the cube and the octahedron:
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("m-3").standard_setting()
/// >>> for form in setting.crystal_forms():
/// ...     print(form.multiplicity(), form.miller_indices(), form.form_type())
/// 24 h,k,l didodecahedron
/// 24 h,h,l tetragon-trioctahedron
/// 24 h,h,l trigon-trioctahedron
/// 12 0,k,l pentagon-dodecahedron
/// 12 0,1,1 rhomb-dodecahedron
/// 8 1,1,1 octahedron
/// 6 1,0,0 cube
///
/// The faces of a form are the orbit of one of them, here those of the pentagon-dodecahedron (210):
///
/// >>> from symcrys import Hkl
/// >>> len(setting.orbit(Hkl(2, 1, 0)))
/// 12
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
    /// Returns
    /// -------
    /// str
    ///     One character, the `WyckoffPosition.letter` of the position.
    ///
    /// Examples
    /// --------
    /// In the class ``4mm`` two forms, a pyramid and a prism, belong to each of the positions d, c
    /// and b:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("4mm").standard_setting()
    /// >>> [form.letter() for form in setting.crystal_forms()]
    /// ['d', 'd', 'c', 'c', 'b', 'b', 'a']
    fn letter(&self) -> String {
        with_dimension!(&self.0, AnyForm, |f| f.letter().to_string())
    }

    /// The number of faces of the form, in the plane of edges, on the line of points.
    ///
    /// Returns
    /// -------
    /// int
    ///     The number, that of the points of the Wyckoff position.
    ///
    /// Examples
    /// --------
    /// The general form of the class ``m-3m``, the hexaoctahedron, has 48 faces:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("m-3m").standard_setting()
    /// >>> setting.crystal_forms()[0].multiplicity()
    /// 48
    fn multiplicity(&self) -> usize {
        with_dimension!(&self.0, AnyForm, |f| f.multiplicity())
    }

    /// The face symmetry as an oriented symbol, such as ``..m`` or ``4mm``: the site symmetry of
    /// the Wyckoff position of the faces (`WyckoffPosition.site_symmetry_symbol`).
    ///
    /// Returns
    /// -------
    /// str
    ///     The symbol.
    ///
    /// See Also
    /// --------
    /// CrystalForm.face_symmetry_operations : The operations themselves.
    ///
    /// Examples
    /// --------
    /// The faces of the cube, the octahedron and the rhomb-dodecahedron in the class ``m-3m``:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("m-3m").standard_setting()
    /// >>> for form in setting.crystal_forms()[-3:]:
    /// ...     print(form.form_type(), form.face_symmetry_symbol())
    /// rhomb-dodecahedron m.m2
    /// octahedron .3m
    /// cube 4m.m
    fn face_symmetry_symbol(&self) -> String {
        with_dimension!(&self.0, AnyForm, |f| f.face_symmetry_symbol().to_owned())
    }

    /// The operations of the face symmetry, those that leave the face of `miller_indices` unchanged
    /// for every value of its indices: their indices in `Setting.operations`, counted from 0 and
    /// ascending.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices.
    ///
    /// See Also
    /// --------
    /// CrystalForm.face_symmetry_symbol : Their symbol.
    ///
    /// Examples
    /// --------
    /// The reflection normal to a leaves the face (0kl) of the class ``mm2``, which is parallel to
    /// a, unchanged:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("mm2").standard_setting()
    /// >>> form = setting.crystal_forms()[2]
    /// >>> str(form.miller_indices())
    /// '0,k,l'
    /// >>> operations = setting.operations()
    /// >>> [str(operations[k]) for k in form.face_symmetry_operations()]
    /// ['x,y,z', '-x,y,z']
    fn face_symmetry_operations(&self) -> Vec<usize> {
        with_dimension!(&self.0, AnyForm, |f| f.face_symmetry_operations().to_vec())
    }

    /// Whether the form is a basic form of its position; otherwise it is a limiting form, a special
    /// shape that the basic form takes at certain indices.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a basic form. A position has one, but two for the faces (hhl) of ``-43m`` and
    ///     ``m-3m``, for ``|h| < |l|`` and ``|h| > |l|``.
    ///
    /// Notes
    /// -----
    /// A limiting form has the number of faces and the face symmetry of the basic form, but another
    /// type.
    ///
    /// Examples
    /// --------
    /// The faces (hkl) of the class ``4mm`` form a pyramid of eight faces, and with l = 0 a prism,
    /// a limiting form:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("4mm").standard_setting()
    /// >>> for form in setting.crystal_forms()[:2]:
    /// ...     print(form.miller_indices(), form.form_type(), form.is_basic())
    /// h,k,l ditetragonal pyramid True
    /// h,k,0 ditetragonal prism False
    fn is_basic(&self) -> bool {
        with_dimension!(&self.0, AnyForm, |f| f.is_basic())
    }

    /// The type of the form, such as the tetragonal prism.
    ///
    /// Returns
    /// -------
    /// CrystalFormType, PlaneCrystalFormType or LineCrystalFormType
    ///     The type, by the dimension. ``str()`` writes its name.
    ///
    /// Examples
    /// --------
    /// The form of the faces (100) in the class ``m-3m``, and the one of the edges of the plane
    /// point group ``4``:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> CrystalClass("m-3m").standard_setting().crystal_forms()[-1].form_type()
    /// <CrystalFormType.Cube: 'cube'>
    /// >>> PlanePointGroup("4").standard_setting().crystal_forms()[0].form_type()
    /// <PlaneCrystalFormType.Square: 'square'>
    fn form_type<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyForm, |f| f.form_type().object(py))
    }

    /// The Miller indices of one face of the form, from which the group makes the others: letters
    /// where an index is free, as in ``h,h,l``, otherwise numbers, as in ``1,0,0``.
    ///
    /// Returns
    /// -------
    /// SymbolicIndices
    ///     The indices. On hexagonal axes the index i = −(h + k) is added: h, k, i, l in space, as
    ///     in ``h,0,-h,l``, and h, k, i in the plane.
    ///
    /// Examples
    /// --------
    /// The forms of the class ``32``, that of quartz, among them the hexagonal prism and the
    /// rhombohedron, the forms that its crystals show most often:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("32").standard_setting()
    /// >>> for form in setting.crystal_forms():
    /// ...     print(form.miller_indices(), form.form_type())
    /// h,k,i,l trigonal trapezohedron
    /// h,k,i,0 ditrigonal prism
    /// h,h,-2h,l trigonal dipyramid
    /// h,0,-h,l rhombohedron
    /// 1,0,-1,0 hexagonal prism
    /// 1,1,-2,0 trigonal prism
    /// 0,0,0,1 pinacoid
    ///
    /// One face of the rhombohedron, with h = l = 1:
    ///
    /// >>> from symcrys import Hkl
    /// >>> rhombohedron = setting.crystal_forms()[3]
    /// >>> str(rhombohedron.miller_indices().substitute(Hkl(1, 0, 1)))
    /// '(101)'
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

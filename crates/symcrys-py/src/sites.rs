//! The results of the actions of a group (`crates/MAPPING.md`, "Site symmetry, orbits and Wyckoff
//! positions"): `SiteSymmetry` and `OrbitEntry`, generic over what the group acts on and the
//! operations of the group, `SymOp` or `CartesianOp`; `Identified`, the point group of the
//! catalogue that a group of operations is identified as, and `AffineIdentified`, the group with
//! translations of the catalogue that a group of a caller is identified as, each generic over its
//! key. Each holds the crate's value, of whichever site, operation and dimension, behind a trait
//! of this module that converts its fields.

use std::any::Any;

use pyo3::IntoPyObjectExt;
use pyo3::basic::CompareOp;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    AffineGroupKey, AffineIdentified as CrateAffineIdentified, CartesianOp as CrateCartesianOp,
    CoordinateChange as Change, Hkl as CrateHkl, Identified as CrateIdentified, Magnetic,
    NonMagnetic, OrbitEntry as CrateEntry, PointGroupKey, Site, SiteSymmetry as CrateSite,
    SymOp as Op, TranslationPart, Uvw as CrateUvw, Vector,
};

use crate::boundary::{Of, Result, ToEntry, list, vector_result};
use crate::cartesian::{AnyCartesianOp, CartesianOp, Identifies};
use crate::change::{AnyChange, CoordinateChange};
use crate::indices::{AnyHkl, AnyUvw, Hkl, Uvw};
use crate::keys::Key;
use crate::operations::{AnyOp, SymOp};
use crate::settings::{AnySetting, Setting};

/// A site of the crate as an object of the package: a `Uvw`, an `Hkl`, a point, exact
/// (`FractionArray`) or in floating point (`FloatArray`).
pub(crate) trait SiteValue: PartialEq + Send + Sync + 'static {
    /// The object of the site.
    fn object<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
}

impl<const N: usize> SiteValue for CrateUvw<N>
where
    CrateUvw<N>: Into<AnyUvw>,
{
    fn object<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        Uvw::result(py, *self)
    }
}

impl<const N: usize> SiteValue for CrateHkl<N>
where
    CrateHkl<N>: Into<AnyHkl>,
{
    fn object<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        Hkl::result(py, *self)
    }
}

impl<T, const N: usize> SiteValue for Vector<T, N>
where
    T: ToEntry + PartialEq + Send + Sync + 'static,
{
    fn object<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        vector_result(py, self)
    }
}

/// The point group of a site symmetry, identified as a point group of the catalogue of its
/// family, by the time reversal of its operations and its dimension: a crystal class, a plane
/// point group or a point group of the line of operations without time reversal, a magnetic point
/// group of operations of space with time reversal, whether the operations of the site-symmetry
/// group are point operations or affine ones.
pub(crate) trait PointGroupOfSite<const N: usize>: Sized {
    /// The identified point group of the site symmetry `site`, as an object of the package.
    fn point_group<'py, X: Site, W: TranslationPart<N>>(
        site: &CrateSite<X, Op<N, Self, W>>,
        py: Python<'py>,
    ) -> Result<Bound<'py, PyAny>>;
}

/// [`PointGroupOfSite`] of the time reversal `$t` in the dimension `$n`.
macro_rules! point_group_of_site {
    ($($t:ty: $n:literal),*) => {$(
        impl PointGroupOfSite<$n> for $t {
            fn point_group<'py, X: Site, W: TranslationPart<$n>>(
                site: &CrateSite<X, Op<$n, Self, W>>,
                py: Python<'py>,
            ) -> Result<Bound<'py, PyAny>> {
                Identified::result(py, site.point_group().of("SiteSymmetry.point_group")?)
            }
        }
    )*};
}
point_group_of_site!(NonMagnetic: 1, NonMagnetic: 2, NonMagnetic: 3, Magnetic: 3);

/// A site symmetry of the crate of whichever site, operation and dimension.
pub(crate) trait SiteData: Send + Sync + 'static {
    fn site<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn operations(&self) -> Vec<usize>;
    fn group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn translations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn multiplicity(&self) -> usize;
    fn is_general(&self) -> bool;
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn as_any(&self) -> &dyn Any;
    /// Whether `other` is a site symmetry of the same type of the crate, equal to this one.
    fn equals(&self, other: &dyn SiteData) -> bool;
}

impl<X, const N: usize, T, W> SiteData for CrateSite<X, Op<N, T, W>>
where
    X: SiteValue + Site<Translation = Vector<i64, N>>,
    T: PointGroupOfSite<N> + symcrys::TimeReversal + Send + Sync,
    W: TranslationPart<N> + Send + Sync,
    Op<N, T, W>: Into<AnyOp>,
{
    fn site<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.site.object(py)
    }
    fn operations(&self) -> Vec<usize> {
        self.operations.clone()
    }
    fn group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        SymOp::list(py, &self.group)
    }
    fn translations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.translations.iter(), |t| vector_result(py, t))
    }
    fn multiplicity(&self) -> usize {
        self.multiplicity
    }
    fn is_general(&self) -> bool {
        self.is_general
    }
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        T::point_group(self, py)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn SiteData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

impl<const N: usize, T> SiteData for CrateSite<Vector<f64, N>, CrateCartesianOp<N, T>>
where
    T: Identifies<N>,
    CrateCartesianOp<N, T>: Into<AnyCartesianOp>,
{
    fn site<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.site.object(py)
    }
    fn operations(&self) -> Vec<usize> {
        self.operations.clone()
    }
    fn group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        CartesianOp::list(py, &self.group)
    }
    fn translations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        list(py, self.translations.iter(), |t| vector_result(py, t))
    }
    fn multiplicity(&self) -> usize {
        self.multiplicity
    }
    fn is_general(&self) -> bool {
        self.is_general
    }
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        Ok(T::site_point_group(self, py, "SiteSymmetry.point_group")?
            .unwrap_or_else(|| py.None().into_bound(py)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn SiteData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

/// The comparison `==`, `!=` of two results of one class by the crate's equality of their values;
/// `NotImplemented` for a value of another class and for an order, which the crate does not give.
pub(crate) fn equal_or_not(
    py: Python<'_>,
    equal: Option<bool>,
    op: CompareOp,
) -> PyResult<Py<PyAny>> {
    match (equal, op) {
        (Some(e), CompareOp::Eq) => e.into_py_any(py),
        (Some(e), CompareOp::Ne) => (!e).into_py_any(py),
        _ => Ok(py.NotImplemented()),
    }
}

/// The site symmetry of a direction, a face or a point under a group: which operations leave it
/// unchanged, the group they form, and the number of equivalent sites.
///
/// Given by `Setting.site_symmetry`, `PointGroupMap.site_symmetry`, `AffineGroup.site_symmetry` and
/// `CartesianGroup.site_symmetry`.
///
/// See Also
/// --------
/// Setting.site_symmetry : The site symmetry under a group of the catalogue.
/// OrbitEntry : One of the equivalent sites.
///
/// Notes
/// -----
/// For annotations the class is generic over the type of the site and that of the operations of the
/// group: ``SiteSymmetry[Uvw, PointOp]`` for a direction under a point group.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#site-symmetry>.
///
/// Examples
/// --------
/// The direction [111] of the class ``m-3m``, a body diagonal of the cube, has the site symmetry
/// ``3m`` and is one of eight equivalent directions:
///
/// >>> from symcrys import Uvw
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> cubic = CrystalClass("m-3m").standard_setting()
/// >>> site = cubic.site_symmetry(Uvw(1, 1, 1))
/// >>> str(site.point_group().key())
/// '3m'
/// >>> site.multiplicity, site.is_general
/// (8, False)
///
/// The six operations that leave it unchanged permute the coordinates:
///
/// >>> [str(op) for op in site.group]
/// ['x,y,z', 'z,x,y', 'y,z,x', 'y,x,z', 'x,z,y', 'z,y,x']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct SiteSymmetry(Box<dyn SiteData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl SiteSymmetry {
    /// The site itself: a direction or a face as it was given, a point in a group with translations
    /// as its translate in the cell, with coordinates along the lattice in [0, 1).
    ///
    /// Returns
    /// -------
    /// Uvw, Hkl or ndarray
    ///     A point is an array of `Fraction` where it was given exactly, else of `float`. A point
    ///     in floating point is the one moved onto the symmetry element it lies on within the
    ///     tolerance; a direction in Cartesian coordinates is moved alike, and a unit vector.
    ///
    /// Examples
    /// --------
    /// A face stays as it was given:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> mmm = CrystalClass("mmm").standard_setting()
    /// >>> mmm.site_symmetry(Hkl(1, 0, 0)).site
    /// Hkl(1, 0, 0)
    ///
    /// A point of the plane group ``pm`` in floating point, 10⁻⁹ from the mirror line x = 1/2 and
    /// outside the cell, is moved onto the line and into the cell:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> pm = PlaneGroup("pm").standard_setting()
    /// >>> pm.site_symmetry([0.5 + 1e-9, 1.25]).site
    /// array([0.5 , 0.25])
    #[getter]
    fn site<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.site(py)
    }

    /// The operations that leave the site unchanged: their indices, counted from 0 and ascending.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices in the list of the operations of the group asked: `Setting.operations`,
    ///     `PointGroupMap.operations`, `AffineGroup.reduced_operations` or
    ///     `CartesianGroup.exact_operations`.
    ///
    /// See Also
    /// --------
    /// SiteSymmetry.group : The operations themselves.
    ///
    /// Examples
    /// --------
    /// The face (100) of the class ``mmm`` is left unchanged by four of its eight operations:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("mmm").standard_setting()
    /// >>> site = setting.site_symmetry(Hkl(1, 0, 0))
    /// >>> site.operations
    /// [0, 3, 5, 6]
    ///
    /// What these operations are, a twofold rotation about a and two reflections besides the
    /// identity, says the list of the descriptions with the same indices:
    ///
    /// >>> descriptions = setting.describe_operations()
    /// >>> [str(descriptions[k]) for k in site.operations]
    /// ['1', '2_100', 'm_001', 'm_010']
    #[getter]
    fn operations(&self) -> Vec<usize> {
        self.0.operations()
    }

    /// The site-symmetry group: the operations that leave the site unchanged, in the order of
    /// `operations`.
    ///
    /// Returns
    /// -------
    /// list of SymOp or list of CartesianOp
    ///     The operations, of the second type under a `CartesianGroup`. In a group with
    ///     translations each is taken with the lattice translation that brings the point back
    ///     (`translations`), so that it leaves the point itself unchanged, not only modulo the
    ///     lattice.
    ///
    /// See Also
    /// --------
    /// SiteSymmetry.point_group : The point group of the catalogue that this group is.
    ///
    /// Examples
    /// --------
    /// The direction [100] of the class ``mm2`` lies on a mirror plane:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> mm2 = CrystalClass("mm2").standard_setting()
    /// >>> site = mm2.site_symmetry(Uvw(1, 0, 0))
    /// >>> [str(op) for op in site.group]
    /// ['x,y,z', 'x,-y,z']
    ///
    /// The point 1/2,1/2 of the plane group ``p2`` is a twofold rotation point. The rotation −x, −y
    /// of the group carries it to −1/2,−1/2; with the translation 1,1 it leaves the point where it
    /// is:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> half = Fraction(1, 2)
    /// >>> p2 = PlaneGroup("p2").standard_setting()
    /// >>> site = p2.site_symmetry([half, half])
    /// >>> [str(op) for op in site.group]
    /// ['x,y', '-x+1,-y+1']
    #[getter]
    fn group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.group(py)
    }

    /// For each operation, in the same order, the lattice translation that brings the image of the
    /// point back onto it: t with W·x + w + t = x.
    ///
    /// Returns
    /// -------
    /// list of ndarray of int
    ///     The translations. They are zero for a direction or a face, and in a point group.
    ///
    /// See Also
    /// --------
    /// SiteSymmetry.group : The operations with these translations.
    ///
    /// Examples
    /// --------
    /// The rotation −x, −y of the plane group ``p2`` carries the twofold rotation point 1/2,1/2 to
    /// −1/2,−1/2, and the translation 1,1 brings it back. The first translation is that of the
    /// identity:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> half = Fraction(1, 2)
    /// >>> p2 = PlaneGroup("p2").standard_setting()
    /// >>> p2.site_symmetry([half, half]).translations
    /// [array([0, 0]), array([1, 1])]
    ///
    /// For a direction they are zero:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> mm2 = CrystalClass("mm2").standard_setting()
    /// >>> mm2.site_symmetry(Uvw(1, 0, 0)).translations
    /// [array([0, 0, 0]), array([0, 0, 0])]
    #[getter]
    fn translations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.translations(py)
    }

    /// The number of equivalent sites, the length of the orbit: the order of the group divided by
    /// that of the site symmetry.
    ///
    /// Returns
    /// -------
    /// int
    ///     In a group with translations it counts the points in one cell, in a frieze group those
    ///     in one period a.
    ///
    /// See Also
    /// --------
    /// Setting.orbit : The equivalent sites themselves.
    ///
    /// Examples
    /// --------
    /// The face (123) of the class ``m-3m``, in general position, is one of 48 equivalent faces,
    /// those of a hexaoctahedron, and the cube face (100) one of six:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("m-3m").standard_setting()
    /// >>> setting.site_symmetry(Hkl(1, 2, 3)).multiplicity
    /// 48
    /// >>> setting.site_symmetry(Hkl(1, 0, 0)).multiplicity
    /// 6
    #[getter]
    fn multiplicity(&self) -> usize {
        self.0.multiplicity()
    }

    /// Whether the site is in general position: only the identity leaves it unchanged, in a grey
    /// group also the identity combined with time reversal, 1′.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a site in general position.
    ///
    /// Examples
    /// --------
    /// The face (123) of the class ``m-3m`` is in general position, the face (110) lies normal to a
    /// twofold axis:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("m-3m").standard_setting()
    /// >>> setting.site_symmetry(Hkl(1, 2, 3)).is_general
    /// True
    /// >>> setting.site_symmetry(Hkl(1, 1, 0)).is_general
    /// False
    #[getter]
    fn is_general(&self) -> bool {
        self.0.is_general()
    }

    /// The point group of the site symmetry, identified, with the change of basis from its standard
    /// setting.
    ///
    /// That of a face is the point group of the surface with this face, and its tensors are those
    /// of the surface; in a magnetic crystal it is a magnetic point group: ``m'm'2`` for the
    /// surface (001) of ``m'm'm``. That of a point in a group with translations is the group of the
    /// linear parts, which acts about the point.
    ///
    /// Returns
    /// -------
    /// Identified, CartesianIdentified or None
    ///     The group, `Identified.key`, with the change of basis. Of a direction in Cartesian
    ///     coordinates it is a `CartesianIdentified`, with the orientation of the group, or `None`
    ///     where the group is no crystallographic point group.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where an entry of the change does not fit.
    /// ValueError
    ///     For operations with time reversal of the plane or the line, whose magnetic point groups
    ///     the package does not hold.
    ///
    /// See Also
    /// --------
    /// Setting.wyckoff_position : Gives the site symmetry of a point as an oriented symbol.
    ///
    /// Examples
    /// --------
    /// The surface (110) of a crystal of the class ``4/mmm`` has the point group ``mm2``:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> tetragonal = CrystalClass("4/mmm").standard_setting()
    /// >>> site = tetragonal.site_symmetry(Hkl(1, 1, 0))
    /// >>> str(site.point_group().key())
    /// 'mm2'
    ///
    /// The change of basis tells how this group lies in the crystal: it gives the axes of the
    /// crystal in the axes a, b, c of ``mm2``. The sum of the first two is c, so that the twofold
    /// axis of ``mm2`` is the direction [110] of the crystal, normal to the surface:
    ///
    /// >>> str(site.point_group().change_from_standard())
    /// '1/2(b+c),1/2(-b+c),a;0,0,0'
    ///
    /// The surface (001) of a magnetic crystal, a ferromagnet with its moment along c:
    ///
    /// >>> from symcrys import Setting
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = Setting(MagneticPointGroup, "m'm'm")
    /// >>> str(setting.site_symmetry(Hkl(0, 0, 1)).point_group().key())
    /// "m'm'2"
    ///
    /// A direction in Cartesian coordinates, under a group of matrices: the y axis in the plane,
    /// which lies on a mirror line:
    ///
    /// >>> from symcrys import CartesianGroup, CartesianOp
    /// >>> group = CartesianGroup([CartesianOp([[-1.0, 0.0], [0.0, 1.0]])])
    /// >>> str(group.site_symmetry([0.0, 1.0]).point_group().key())
    /// 'm'
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.point_group(py)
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
            "SiteSymmetry(site={}, operations={:?}, group={}, translations={}, multiplicity={}, \
             is_general={})",
            self.site(py)?.repr()?,
            self.operations(),
            self.group(py)?.repr()?,
            self.translations(py)?.repr()?,
            self.multiplicity(),
            if self.is_general() { "True" } else { "False" }
        ))
    }
}

impl SiteSymmetry {
    /// The object of a site symmetry of a result.
    pub(crate) fn result(py: Python<'_>, site: impl SiteData) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(Box::new(site)))?.into_any())
    }
}

/// An entry of an orbit of the crate of whichever site.
pub(crate) trait OrbitData: Send + Sync + 'static {
    fn image<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn operations(&self) -> Vec<usize>;
    fn as_any(&self) -> &dyn Any;
    /// Whether `other` is an entry of the same type of the crate, equal to this one.
    fn equals(&self, other: &dyn OrbitData) -> bool;
}

impl<X: SiteValue> OrbitData for CrateEntry<X> {
    fn image<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.image.object(py)
    }
    fn operations(&self) -> Vec<usize> {
        self.operations.clone()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn OrbitData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

/// One member of the orbit of a direction, a face or a point: an image of it, and the operations
/// that map it there.
///
/// Given by `Setting.orbit`, `PointGroupMap.orbit`, `AffineGroup.orbit` and `CartesianGroup.orbit`.
///
/// See Also
/// --------
/// Setting.orbit : The orbit under a group of the catalogue.
/// SiteSymmetry : The operations that leave the site itself unchanged.
///
/// Notes
/// -----
/// For annotations the class is generic over the type of the site: ``OrbitEntry[Hkl]`` for a face.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#orbits>.
///
/// Examples
/// --------
/// The direction [100] of the class ``mm2`` is one of two equivalent directions, the other its
/// opposite. Two operations map [100] onto that, the rotation about c and the reflection normal to
/// a:
///
/// >>> from symcrys import Uvw
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("mm2").standard_setting()
/// >>> given, opposite = setting.orbit(Uvw(1, 0, 0))
/// >>> opposite.image
/// Uvw(-1, 0, 0)
/// >>> [str(setting.operations()[k]) for k in opposite.operations]
/// ['-x,-y,z', '-x,y,z']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct OrbitEntry(Box<dyn OrbitData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl OrbitEntry {
    /// The image: of a direction or a face with its indices not reduced, of a point in a group with
    /// translations its translate in the cell, with coordinates along the lattice in [0, 1).
    ///
    /// Returns
    /// -------
    /// Uvw, Hkl or ndarray
    ///     Of the type of the given site; a point is an array of `Fraction` or of `float`.
    ///
    /// Examples
    /// --------
    /// The images of the direction [20] under the plane point group ``4``; the common factor of its
    /// indices stays:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> orbit = PlanePointGroup("4").standard_setting().orbit(Uvw(2, 0))
    /// >>> [str(entry.image) for entry in orbit]
    /// ['[20]', '[-20]', '[02]', '[0-2]']
    ///
    /// The images of a point in the plane group ``p4`` lie in the cell:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p4 = PlaneGroup("p4").standard_setting()
    /// >>> for entry in p4.orbit([Fraction(1, 8), Fraction(1, 4)]):
    /// ...     print(*entry.image)
    /// 1/8 1/4
    /// 7/8 3/4
    /// 3/4 1/8
    /// 1/4 7/8
    #[getter]
    fn image<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.image(py)
    }

    /// The operations that map the given site onto the image: their indices, counted from 0 and
    /// ascending, in the same list as `SiteSymmetry.operations`.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices, in the operations of the group asked, such as `Setting.operations`.
    ///
    /// Examples
    /// --------
    /// The direction [01] is the image of [10] under one operation of the plane point group ``4``,
    /// the rotation by 90°, −y, x:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> setting = PlanePointGroup("4").standard_setting()
    /// >>> entry = setting.orbit(Uvw(1, 0))[2]
    /// >>> entry.image, entry.operations
    /// (Uvw(0, 1), [2])
    /// >>> str(setting.operations()[2])
    /// '-y,x'
    #[getter]
    fn operations(&self) -> Vec<usize> {
        self.0.operations()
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
            "OrbitEntry(image={}, operations={:?})",
            self.image(py)?.repr()?,
            self.operations()
        ))
    }
}

impl OrbitEntry {
    /// The entries of an orbit of a result as a `list`.
    pub(crate) fn list<X: SiteValue>(
        py: Python<'_>,
        entries: Vec<CrateEntry<X>>,
    ) -> Result<Bound<'_, PyAny>> {
        list(py, entries, |e| {
            Ok(Bound::new(py, Self(Box::new(e)))?.into_any())
        })
    }
}

/// An identification of the crate of whichever family and dimension.
pub(crate) trait IdentifiedData: Send + Sync + 'static {
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>>;
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn correspondence(&self) -> Vec<usize>;
    fn as_any(&self) -> &dyn Any;
    /// Whether `other` is an identification of the same type of the crate, equal to this one.
    fn equals(&self, other: &dyn IdentifiedData) -> bool;
}

impl<K, const N: usize> IdentifiedData for CrateIdentified<K, N>
where
    K: Key + PointGroupKey + Send + Sync,
    symcrys::Setting<K>: Into<AnySetting>,
    Change<N>: Into<AnyChange>,
{
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.key().object(py)
    }
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.setting().map(|s| Setting::result(py, s)).transpose()
    }
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        CoordinateChange::result(py, *self.change_from_standard())
    }
    fn correspondence(&self) -> Vec<usize> {
        self.correspondence().to_vec()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn IdentifiedData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

/// The point group that a list of point operations makes, with the change of basis that carries its
/// standard setting onto them.
///
/// It names the point group of a group with translations (`AffineGroup.point_group`), of a site
/// (`SiteSymmetry.point_group`) or of the operations without time reversal of a magnetic group
/// (`Setting.unitary_subgroup`). Operations that carry time reversal have a magnetic point group.
///
/// See Also
/// --------
/// AffineIdentified : The plane group or the line group of a list of operations.
/// CartesianIdentified : The point group of Cartesian matrices, with their orientation.
///
/// Notes
/// -----
/// For annotations the class is generic over the type of the key: ``Identified[CrystalClass]``.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#the-point-group-of-a-list>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-of-a-list-of-operations>.
///
/// Examples
/// --------
/// The point group of quartz from two operations of its space group P3₁21. The operations are those
/// of the setting ``321``, so that the tensors of quartz are asked of this setting:
///
/// >>> from symcrys import AffineGroup, SymOp, TensorProperty
/// >>> texts = ["-y,x-y,z+1/3", "y,x,-z"]
/// >>> quartz = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
/// >>> found = quartz.point_group()
/// >>> str(found.key()), found.setting().symbol()
/// ('32', '321')
/// >>> spec = TensorProperty.Piezoelectric.spec()
/// >>> found.setting().tensor_form(spec).parameters()
/// [[0, 0, 0], [0, 1, 2]]
///
/// A group in a primitive basis has a point group, but no setting. The change gives its basis
/// vectors by those of the standard setting of ``m``, as halves of the diagonals of a rectangular
/// cell:
///
/// >>> primitive = AffineGroup([SymOp.parse("y,x", affine=True)])
/// >>> found = primitive.point_group()
/// >>> str(found.key()), found.setting() is None
/// ('m', True)
/// >>> str(found.change_from_standard())
/// '1/2(a+b),1/2(-a+b);0,0'
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct Identified(Box<dyn IdentifiedData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl Identified {
    /// The point group.
    ///
    /// Returns
    /// -------
    /// CrystalClass, MagneticPointGroup, PlanePointGroup or LinePointGroup
    ///     The key. It names the group, not its orientation.
    ///
    /// Examples
    /// --------
    /// The space group P4₂/mnm of rutile belongs to the class ``4/mmm``:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2",
    /// ...          "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
    /// >>> rutile = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> rutile.point_group().key()
    /// <CrystalClass.FourOverMmm: '4/mmm'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.key(py)
    }

    /// The setting whose operations they are, matrix and time reversal; `None` where they are those
    /// of the group on other axes, such as the reflection y, x of the plane.
    ///
    /// Returns
    /// -------
    /// Setting or None
    ///     The setting of the group with these operations, whatever their order.
    ///
    /// See Also
    /// --------
    /// Identified.change_from_standard : How the axes lie, also where there is no setting.
    ///
    /// Examples
    /// --------
    /// A group with a fourfold rotoinversion and a reflection normal to a. That is the second
    /// orientation of the class ``-42m``, the setting ``-4m2``:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["y,-x,-z", "-x,y,z"]
    /// >>> group = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> found = group.point_group()
    /// >>> str(found.key()), found.setting().symbol()
    /// ('-42m', '-4m2')
    ///
    /// The site symmetry of the direction [110] in the class ``4/mmm`` is ``mm2`` with its twofold
    /// axis along [110], and no setting of ``mm2`` has this axis:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("4/mmm").standard_setting()
    /// >>> found = setting.site_symmetry(Uvw(1, 1, 0)).point_group()
    /// >>> str(found.key()), found.setting() is None
    /// ('mm2', True)
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.0.setting(py)
    }

    /// A change of basis (P, 0) that carries the operations of the standard setting onto those
    /// identified: each is P⁻¹WP for an operation W of the standard setting, with the same time
    /// reversal (`SymOp.transformed`).
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The change, without a shift of origin. Where the operations are those of a `setting`, it
    ///     is the change of that setting from the standard one (`Setting.change_from_standard`),
    ///     the identity for the standard setting itself.
    ///
    /// See Also
    /// --------
    /// Identified.correspondence : Which operation is carried onto which.
    /// CoordinateChange.inverse : The way back, to the standard setting.
    ///
    /// Notes
    /// -----
    /// Where the operations are those of no setting, the columns of P⁻¹ are the edge vectors, in
    /// the basis of the operations, of the smallest cell of their lattice in which the group has
    /// the operations of its standard setting: for a cubic group given in a primitive basis, the
    /// cubic cell. Several changes do this; which one is given is stated in the conventions,
    /// "Groups of a list of operations".
    ///
    /// Examples
    /// --------
    /// The class ``m-3m`` in a primitive basis of a face-centred cubic lattice, from three of its
    /// operations. The columns of P⁻¹ are the edges of the cubic cell in this basis:
    ///
    /// >>> from symcrys import AffineGroup, Hkl, SymOp
    /// >>> texts = ["z,x,y", "x+y+z,-z,-x", "-x,-y,-z"]
    /// >>> group = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> found = group.point_group()
    /// >>> str(found.key())
    /// 'm-3m'
    /// >>> change = found.change_from_standard()
    /// >>> for row in change.inverse_linear_part():
    /// ...     print(*row)
    /// 1 1 1
    /// 1 -1 -1
    /// -1 1 -1
    ///
    /// The inverse of the change carries a face of this basis to the cubic axes, where it is a face
    /// of the octahedron:
    ///
    /// >>> print(*change.inverse().face(Hkl(1, 0, 0)))
    /// 1 1 1
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.change_from_standard(py)
    }

    /// For each operation identified, in its order, the index of the operation of the standard
    /// setting that the change carries onto it, counted from 0.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices in `Setting.operations` of the standard setting. The operations identified
    ///     are for `AffineGroup.point_group` those of the `AffineGroup.point_group_map`, for
    ///     `SiteSymmetry.point_group` those of the `SiteSymmetry.group` of the site, and for
    ///     `Setting.unitary_subgroup` the operations of the setting without time reversal, each in
    ///     its order.
    ///
    /// Examples
    /// --------
    /// A group with a fourfold rotoinversion and a reflection normal to a. Its operations beside
    /// those of the standard setting ``-42m`` of its class, in which the mirror planes lie between
    /// a and b:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["y,-x,-z", "-x,y,z"]
    /// >>> group = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> found = group.point_group()
    /// >>> standard = found.key().standard_setting().operations()
    /// >>> operations = group.point_group_map().operations()
    /// >>> for op, k in zip(operations, found.correspondence()):
    /// ...     print(op, "from", standard[k])
    /// x,y,z from x,y,z
    /// y,-x,-z from y,-x,-z
    /// -x,y,z from y,x,z
    /// -x,-y,z from -x,-y,z
    /// y,x,-z from x,-y,-z
    /// -y,-x,-z from -x,y,-z
    /// -y,x,-z from -y,x,-z
    /// x,-y,z from -y,-x,z
    fn correspondence(&self) -> Vec<usize> {
        self.0.correspondence()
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
        let setting = match self.setting(py)? {
            Some(s) => s.repr()?.to_string(),
            None => "None".to_owned(),
        };
        Ok(format!(
            "Identified(key={}, setting={setting}, change_from_standard={}, correspondence={:?})",
            self.key(py)?.repr()?,
            self.change_from_standard(py)?.repr()?,
            self.correspondence()
        ))
    }
}

impl Identified {
    /// The object of an identification of a result.
    pub(crate) fn result(
        py: Python<'_>,
        identified: impl IdentifiedData,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(Box::new(identified)))?.into_any())
    }
}

impl<K, const N: usize> IdentifiedData for CrateAffineIdentified<K, N>
where
    K: Key + AffineGroupKey + Send + Sync,
    symcrys::Setting<K>: Into<AnySetting>,
    Change<N>: Into<AnyChange>,
{
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.key().object(py)
    }
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.setting().map(|s| Setting::result(py, s)).transpose()
    }
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        CoordinateChange::result(py, *self.change_from_standard())
    }
    fn correspondence(&self) -> Vec<usize> {
        self.correspondence().to_vec()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn IdentifiedData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

/// The plane group or the line group that a list of operations makes, with the change of
/// coordinates that carries its standard setting onto them.
///
/// Given by `AffineGroup.space_group`.
///
/// See Also
/// --------
/// Identified : The point group of a list of operations.
///
/// Notes
/// -----
/// For annotations the class is generic over the type of the key: ``AffineIdentified[PlaneGroup]``.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#the-plane-group-of-a-list>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-of-a-list-of-operations>.
///
/// Examples
/// --------
/// A pattern described with a mirror line along a through the origin and a twofold rotation point
/// at 0,1/4. It has the plane group ``p2mg``, on other axes and with another origin than the
/// standard setting:
///
/// >>> from symcrys import AffineGroup, SymOp
/// >>> texts = ["x,-y", "-x,-y+1/2"]
/// >>> pattern = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
/// >>> found = pattern.space_group()
/// >>> str(found.key()), found.setting() is None
/// ('p2mg', True)
///
/// By the inverse of the change a point of the pattern is described in the standard setting, which
/// knows its Wyckoff position. The point 1/3,0 on the mirror line belongs to 2c:
///
/// >>> from fractions import Fraction
/// >>> to_standard = found.change_from_standard().inverse()
/// >>> point = to_standard.point([Fraction(1, 3), 0])
/// >>> position = found.key().standard_setting().wyckoff_position(point)
/// >>> position.multiplicity(), position.letter()
/// (2, 'c')
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct AffineIdentified(Box<dyn IdentifiedData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl AffineIdentified {
    /// The plane group or the line group.
    ///
    /// Returns
    /// -------
    /// PlaneGroup or LineGroup
    ///     The key. It names the group, not its axes or its origin.
    ///
    /// Examples
    /// --------
    /// A fourfold rotation and a glide reflection of a pattern on a square lattice:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-y,x", "-x+1/2,y+1/2"]
    /// >>> pattern = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> pattern.space_group().key()
    /// <PlaneGroup.P4gm: 'p4gm'>
    ///
    /// A chain with a mirror point, on a line:
    ///
    /// >>> chain = AffineGroup([SymOp.parse("-x", affine=True)])
    /// >>> chain.space_group().key()
    /// <LineGroup.Pm: 'pm'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.key(py)
    }

    /// The setting whose operations the group has, translations modulo the lattice; `None` where
    /// the group has another origin or other axes.
    ///
    /// Returns
    /// -------
    /// Setting or None
    ///     The setting of the group.
    ///
    /// See Also
    /// --------
    /// AffineIdentified.change_from_standard : The axes and the origin where there is no setting.
    ///
    /// Examples
    /// --------
    /// A pattern with a mirror line x = 0 has the operations of the standard setting of ``pm``, and
    /// one with a mirror line x = 1/4 has not:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> at_origin = AffineGroup([SymOp.parse("-x,y", affine=True)])
    /// >>> str(at_origin.space_group().setting())
    /// 'p 1 m 1'
    /// >>> moved = AffineGroup([SymOp.parse("-x+1/2,y", affine=True)])
    /// >>> moved.space_group().setting() is None
    /// True
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.0.setting(py)
    }

    /// The change of coordinates (P, p) that carries the operations of the standard setting onto
    /// those of the group, modulo the lattice (`SymOp.transformed`).
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The change. Its origin shift p is the origin of the group in the standard setting, and
    ///     the columns of P are its basis vectors there.
    ///
    /// See Also
    /// --------
    /// CoordinateChange.inverse : The way back, to the standard setting.
    ///
    /// Notes
    /// -----
    /// The change is not unique: another one that maps the group onto itself can be put before it.
    /// How the one given is chosen is stated at `AffineGroup.space_group`.
    ///
    /// Examples
    /// --------
    /// A pattern with a mirror line x = 1/4. In the standard setting of ``pm`` the mirror lines are
    /// x = 0 and x = 1/2, and the origin of the pattern lies at 1/4,0:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> moved = AffineGroup([SymOp.parse("-x+1/2,y", affine=True)])
    /// >>> change = moved.space_group().change_from_standard()
    /// >>> print(*change.origin_shift())
    /// 1/4 0
    ///
    /// A mirror line along a, where the standard setting has it along b. The text of the change
    /// gives a and b of the pattern in the standard axes:
    ///
    /// >>> along_a = AffineGroup([SymOp.parse("x,-y", affine=True)])
    /// >>> str(along_a.space_group().change_from_standard())
    /// 'b,-a;0,0'
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.change_from_standard(py)
    }

    /// For each element of the group, in the order of `AffineGroup.reduced_operations`, the index
    /// of the operation of the standard setting that the change carries onto it, counted from 0.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices in `Setting.operations` of the standard setting.
    ///
    /// Examples
    /// --------
    /// The operations of a pattern with its mirror line along a and those of the standard setting
    /// of ``p2mg``, whose mirror lines run along b:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["x,y", "x,-y", "-x,-y+1/2", "-x,y+1/2"]
    /// >>> pattern = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> found = pattern.space_group()
    /// >>> standard = found.key().standard_setting().operations()
    /// >>> for op, k in zip(texts, found.correspondence()):
    /// ...     print(op, "from", standard[k])
    /// x,y from x,y
    /// x,-y from -x+1/2,y
    /// -x,-y+1/2 from -x,-y
    /// -x,y+1/2 from x+1/2,-y
    fn correspondence(&self) -> Vec<usize> {
        self.0.correspondence()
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
        let setting = match self.setting(py)? {
            Some(s) => s.repr()?.to_string(),
            None => "None".to_owned(),
        };
        Ok(format!(
            "AffineIdentified(key={}, setting={setting}, change_from_standard={}, correspondence={:?})",
            self.key(py)?.repr()?,
            self.change_from_standard(py)?.repr()?,
            self.correspondence()
        ))
    }
}

impl AffineIdentified {
    /// The object of an identification of a result.
    pub(crate) fn result(
        py: Python<'_>,
        identified: impl IdentifiedData,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(Box::new(identified)))?.into_any())
    }
}

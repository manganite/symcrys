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
/// `CartesianGroup.site_symmetry`. Generic over the type of the site and that of the operations of
/// the group: ``SiteSymmetry[Uvw, PointOp]`` for a direction under a point group.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#site-symmetry>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> site = CrystalClass.MBar3M.standard_setting().site_symmetry(Uvw(1, 1, 1))
/// >>> site.multiplicity, site.is_general
/// (8, False)
/// >>> str(site.point_group().key())
/// '3m'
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
    /// A point in floating point is the one moved onto the symmetry element it lies on within the
    /// tolerance; a direction in Cartesian coordinates is moved alike, and a unit vector.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.standard_setting().site_symmetry(Hkl(1, 0, 0)).site
    /// Hkl(1, 0, 0)
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.Pm.standard_setting().site_symmetry([0.5 + 1e-9, 0.25]).site
    /// array([0.5 , 0.25])
    #[getter]
    fn site<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.site(py)
    }

    /// The operations that leave the site unchanged: their indices, counted from 0 and ascending.
    ///
    /// They count in the list of the operations of the group asked: `Setting.operations`,
    /// `PointGroupMap.operations`, `AffineGroup.reduced_operations` or
    /// `CartesianGroup.exact_operations`.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.standard_setting().site_symmetry(Hkl(1, 0, 0)).operations
    /// [0, 3, 5, 6]
    #[getter]
    fn operations(&self) -> Vec<usize> {
        self.0.operations()
    }

    /// The site-symmetry group: the operations that leave the site unchanged, in the order of
    /// `operations`.
    ///
    /// In a group with translations each is taken with the lattice translation that brings the
    /// point back (`translations`), so that it leaves the point itself unchanged, not only modulo
    /// the lattice.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> site = CrystalClass.Mm2.standard_setting().site_symmetry(Uvw(1, 0, 0))
    /// >>> [str(op) for op in site.group]
    /// ['x,y,z', 'x,-y,z']
    #[getter]
    fn group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.group(py)
    }

    /// For each operation, in the same order, the lattice translation that brings the image of the
    /// point back onto it: t with W·x + w + t = x.
    ///
    /// It is zero for a direction or a face, and in a point group.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mm2.standard_setting().site_symmetry(Uvw(1, 0, 0)).translations
    /// [array([0, 0, 0]), array([0, 0, 0])]
    #[getter]
    fn translations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.translations(py)
    }

    /// The number of equivalent sites, the length of the orbit: the order of the group divided by
    /// that of the site symmetry.
    ///
    /// In a group with translations it counts the points in one cell, in a frieze group those in
    /// one period a.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.MBar3M.standard_setting().site_symmetry(Hkl(1, 2, 3)).multiplicity
    /// 48
    #[getter]
    fn multiplicity(&self) -> usize {
        self.0.multiplicity()
    }

    /// Whether the site is in general position: only the identity leaves it unchanged, in a grey
    /// group also the identity combined with time reversal, 1′.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.MBar3M.standard_setting().site_symmetry(Hkl(1, 2, 3)).is_general
    /// True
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
    /// linear parts, which acts about the point. Of a direction in Cartesian coordinates it is a
    /// `CartesianIdentified`, with the orientation of the group, or `None` where the group is no
    /// crystallographic point group.
    ///
    /// Raises `OverflowError` where an entry of the change does not fit, and `ValueError` for
    /// operations with time reversal of the plane or the line, whose magnetic point groups the
    /// package does not hold.
    ///
    /// >>> CartesianGroup([CartesianOp([[-1.0, 0.0], [0.0, 1.0]])]).site_symmetry([0.0, 1.0]).point_group().key()
    /// <PlanePointGroup.M: 'm'>
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> site = CrystalClass.FourOverMmm.standard_setting().site_symmetry(Hkl(1, 1, 0))
    /// >>> site.point_group().key()
    /// <CrystalClass.Mm2: 'mm2'>
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> Setting(MagneticPointGroup, "m'm'm").site_symmetry(Hkl(0, 0, 1)).point_group().key()
    /// <MagneticPointGroup.MPMP2: "m'm'2">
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
/// Generic over the type of the site.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#orbits>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> entry = CrystalClass.Mm2.standard_setting().orbit(Uvw(1, 0, 0))[1]
/// >>> entry.image, entry.operations
/// (Uvw(-1, 0, 0), [1, 3])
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
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.Four.standard_setting().orbit(Uvw(1, 0))[2].image
    /// Uvw(0, 1)
    #[getter]
    fn image<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.image(py)
    }

    /// The operations that map the given site onto the image: their indices, counted from 0 and
    /// ascending, in the same list as `SiteSymmetry.operations`.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.Four.standard_setting().orbit(Uvw(1, 0))[2].operations
    /// [2]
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
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#the-point-group-of-a-list>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> identified = CrystalClass.Mmm.standard_setting().site_symmetry(Uvw(0, 0, 1)).point_group()
/// >>> identified.key(), str(identified.setting())
/// (<CrystalClass.Mm2: 'mm2'>, 'm m 2')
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
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> site = PlanePointGroup.FourMm.standard_setting().site_symmetry(Uvw(1, 1))
    /// >>> site.point_group().key()
    /// <PlanePointGroup.M: 'm'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.key(py)
    }

    /// The setting whose operations they are, matrix and time reversal; `None` where they are those
    /// of the group on other axes, such as the reflection y, x of the plane.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> site = CrystalClass.FourOverMmm.standard_setting().site_symmetry(Uvw(1, 1, 0))
    /// >>> site.point_group().setting() is None
    /// True
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.0.setting(py)
    }

    /// A change of basis (P, 0) that carries the operations of the standard setting onto those
    /// identified: each is P⁻¹WP for an operation W of the standard setting, with the same time
    /// reversal (`SymOp.transformed`).
    ///
    /// Where they are the operations of a `setting`, it is the change of that setting from the
    /// standard one (`Setting.change_from_standard`), the identity for the standard setting itself.
    /// Otherwise the columns of P⁻¹ are the edge vectors, in the basis of the operations, of the
    /// smallest cell of their lattice in which the group has the operations of its standard
    /// setting: for a cubic group given in a primitive basis, the cubic cell. Several changes do
    /// this; which one is given is stated in the conventions, "Groups of a list of operations".
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> site = CrystalClass.Mmm.standard_setting().site_symmetry(Uvw(0, 0, 1))
    /// >>> site.point_group().change_from_standard() == CoordinateChange.identity(3)
    /// True
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.change_from_standard(py)
    }

    /// For each operation identified, in its order, the index of the operation of the standard
    /// setting that the change carries onto it, counted from 0.
    ///
    /// The operations are for `AffineGroup.point_group` those of the `AffineGroup.point_group_map`,
    /// for `SiteSymmetry.point_group` those of the `SiteSymmetry.group` of the site, and for
    /// `Setting.unitary_subgroup` the operations of the setting without time reversal, each in its
    /// order.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> site = CrystalClass.Mmm.standard_setting().site_symmetry(Uvw(0, 0, 1))
    /// >>> site.point_group().correspondence()
    /// [0, 1, 2, 3]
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
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#the-plane-group-of-a-list>.
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> found = AffineGroup(PlaneGroup.P2mg.standard_setting().operations()).space_group()
/// >>> found.key(), str(found.setting())
/// (<PlaneGroup.P2mg: 'p2mg'>, 'p 2 m g')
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
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> AffineGroup(LineGroup.Pm.standard_setting().operations()).space_group().key()
    /// <LineGroup.Pm: 'pm'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.key(py)
    }

    /// The setting whose operations the group has, translations modulo the lattice; `None` where
    /// the group has another origin or other axes.
    ///
    /// >>> from fractions import Fraction
    /// >>> moved = SymOp([[-1, 0], [0, 1]], [Fraction(1, 2), 0])
    /// >>> AffineGroup([moved]).space_group().setting() is None
    /// True
    fn setting<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        self.0.setting(py)
    }

    /// The change of coordinates (P, p) that carries the operations of the standard setting onto
    /// those of the group, modulo the lattice (`SymOp.transformed`).
    ///
    /// The change is not unique: another one that maps the group onto itself can be put before it.
    /// How the one given is chosen is stated at `AffineGroup.space_group`.
    ///
    /// >>> from fractions import Fraction
    /// >>> moved = SymOp([[-1, 0], [0, 1]], [Fraction(1, 2), 0])
    /// >>> AffineGroup([moved]).space_group().change_from_standard().origin_shift()
    /// array([Fraction(1, 4), Fraction(0, 1)], dtype=object)
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.change_from_standard(py)
    }

    /// For each element of the group, in the order of `AffineGroup.reduced_operations`, the index
    /// of the operation of the standard setting that the change carries onto it, counted from 0.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> AffineGroup(PlaneGroup.P2.standard_setting().operations()).space_group().correspondence()
    /// [0, 1]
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

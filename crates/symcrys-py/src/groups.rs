//! The groups with translations of a caller (`crates/MAPPING.md`, "Groups of a caller and their
//! identification"): `AffineGroup`, the operations of a caller closed modulo the lattice once when
//! it is made, and `PointGroupMap`, the map of a group with translations onto its point group, of
//! a group of a caller, which it shares, or of a setting, static data of the crate of which the
//! class holds a reference. Every answer is the crate's.

use std::ops::Deref;
use std::sync::Arc;

use pyo3::basic::CompareOp;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{AffineGroup as Group, AffineOp, PointGroupMap as Map, Tolerance, Vector};

use crate::boundary::{
    Keyword, Of, Place, Refusal, Result, count, dimension_of_list, instances, list, not_asked_of,
    reduced, tolerance_of, type_name,
};
use crate::descriptions::AffineOperationDescription;
use crate::dimensions::Pick;
use crate::indices::{Hkl, Uvw};
use crate::operations::{AnyOp, SymOp, kind_text};
use crate::settings::{PointOf, point};
use crate::sites::{AffineIdentified, Identified, OrbitEntry, SiteSymmetry, equal_or_not};

/// What a refusal of the length of an argument names as of the dimension of the group.
const THE_GROUP: &str = "the group";

/// A group with translations of a caller of every dimension, shared with its point-group maps.
#[derive(Clone, PartialEq)]
enum AnyGroup {
    One(Arc<Group<1>>),
    Two(Arc<Group<2>>),
    Three(Arc<Group<3>>),
}

/// Evaluates `$body` with `$g` the group of `$any`, of any dimension, and `$N` its dimension.
macro_rules! with_group {
    ($any:expr, |$g:ident, $N:ident| $body:expr) => {
        match $any {
            AnyGroup::One($g) => {
                #[allow(dead_code)]
                const $N: usize = 1;
                $body
            }
            AnyGroup::Two($g) => {
                #[allow(dead_code)]
                const $N: usize = 2;
                $body
            }
            AnyGroup::Three($g) => {
                #[allow(dead_code)]
                const $N: usize = 3;
                $body
            }
        }
    };
}

/// The group of the operations, all affine operations without time reversal of the dimension
/// `N`, checked before.
fn made<const N: usize>(ops: &[AnyOp], operation: &'static str) -> Result<Group<N>>
where
    AffineOp<N>: Pick<AnyOp>,
{
    let ops: Vec<AffineOp<N>> = ops
        .iter()
        .map(|op| *<AffineOp<N>>::pick(op).expect("the kind of every operation is checked before"))
        .collect();
    Group::new(&ops).of(operation)
}

/// A group with translations made from a list of its operations, such as the operations of a
/// pattern, in a basis of its lattice.
///
/// The lattice is that of the basis: two operations whose translation parts differ by integers are
/// the same element. A centring is given by its translations, ``x+1/2,y+1/2``. The translation
/// parts are fractions; those in floating point are read by `SymOp.read`. Questions on lattice
/// directions and faces are asked of its point group (`point_group_map`).
///
/// Made from its generators, or from all of its operations: `operations` is a sequence of `SymOp`
/// of one dimension, with a translation part and without time reversal. Where it holds every
/// element of the group once, the elements (`reduced_operations`) keep its order, and so do the
/// indices of a site symmetry or an orbit. Otherwise the elements are the identity, the operations
/// of the list that are new, and then their products. Two groups are equal where they were made
/// from the same list.
///
/// Raises `OrderExceededError` for a group of more than 240 elements, an infinite group, as
/// ``x+y,y`` generates it, or a translation with a large denominator, `OverflowError` where an
/// entry of a product does not fit, `ValueError` for an empty list, which gives no dimension, or
/// operations of different dimensions, and `TypeError` for a value that is no sequence of `SymOp`
/// or an operation without a translation part or of a magnetic group.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#a-list-of-operations-and-its-lattice>.
///
/// >>> from fractions import Fraction
/// >>> pg = AffineGroup([SymOp([[1, 0], [0, -1]], [Fraction(1, 2), 0])])
/// >>> [str(op) for op in pg.reduced_operations()], pg.space_group().key()
/// (['x,y', 'x+1/2,-y'], <PlaneGroup.Pg: 'pg'>)
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> group = AffineGroup(PlaneGroup.C2mm.standard_setting().generators())
/// >>> group.is_complete(), len(group.reduced_operations())
/// (False, 8)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq)]
#[derive(PartialEq)]
pub(crate) struct AffineGroup(AnyGroup);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl AffineGroup {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(operations: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "AffineGroup";
        let place = Place::argument(OPERATION, "operations");
        let ops = instances::<SymOp, _>(operations, place, "SymOp", |op| op.0)?;
        let n = dimension_of_list(ops.iter().map(|op| op.kind().0), place)?;
        if let Some((i, (_, magnetic, affine))) = ops
            .iter()
            .map(AnyOp::kind)
            .enumerate()
            .find(|&(_, (_, magnetic, affine))| magnetic || !affine)
        {
            return Err(Refusal::Type(format!(
                "{OPERATION}: {} is {}, where a group with translations is made of affine \
                 operations without time reversal",
                place.entry(i),
                kind_text(magnetic, affine)
            )));
        }
        let group = match n {
            1 => AnyGroup::One(Arc::new(made::<1>(&ops, OPERATION)?)),
            2 => AnyGroup::Two(Arc::new(made::<2>(&ops, OPERATION)?)),
            _ => AnyGroup::Three(Arc::new(made::<3>(&ops, OPERATION)?)),
        };
        Ok(Self(group))
    }

    /// The operations from which the group was made, as they were given.
    ///
    /// >>> from fractions import Fraction
    /// >>> glide = SymOp([[1, 0], [0, -1]], [Fraction(1, 2), 0])
    /// >>> AffineGroup([glide]).operations() == [glide]
    /// True
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_group!(&self.0, |g, N| SymOp::list(py, g.operations()))
    }

    /// The elements of the group, each once, with the components of its translation part in [0, 1).
    ///
    /// They stand in the order of the list from which the group was made where that is the whole
    /// group, and otherwise as the class states. The indices of a site symmetry or an orbit of a
    /// point refer to them.
    ///
    /// >>> from fractions import Fraction
    /// >>> group = AffineGroup([SymOp([[-1]], [Fraction(3, 2)])])
    /// >>> [str(op) for op in group.reduced_operations()]
    /// ['x', '-x+1/2']
    fn reduced_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_group!(&self.0, |g, N| SymOp::list(py, g.reduced_operations()))
    }

    /// Whether the list from which the group was made holds every element of the group once, so
    /// that the elements keep its order.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> AffineGroup(PlaneGroup.P2mg.standard_setting().operations()).is_complete()
    /// True
    fn is_complete(&self) -> bool {
        with_group!(&self.0, |g, N| g.is_complete())
    }

    /// What each operation of the group is, an `AffineOperationDescription`, in the order of
    /// `reduced_operations`, each described by itself as `SymOp.describe` describes it.
    ///
    /// Raises `OverflowError` where a field of a description does not fit.
    ///
    /// >>> from fractions import Fraction
    /// >>> pg = AffineGroup([SymOp([[1, 0], [0, -1]], [Fraction(1, 2), 0])])
    /// >>> [d.kind.name for d in pg.describe_operations()]
    /// ['Identity', 'GlideReflection']
    fn describe_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "AffineGroup.describe_operations";
        with_group!(&self.0, |g, N| {
            let descriptions = g.describe_operations().of(OPERATION)?;
            list(py, descriptions, |d| {
                AffineOperationDescription::result(py, d)
            })
        })
    }

    /// The point group of the group, that of the linear parts of its operations, with the change of
    /// basis from its standard setting, an `Identified`.
    ///
    /// It is found in every basis of the lattice. The operations are those of the
    /// `point_group_map`.
    ///
    /// Raises `OverflowError` where an entry of the change does not fit.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> AffineGroup(PlaneGroup.P4gm.standard_setting().operations()).point_group().key()
    /// <PlanePointGroup.FourMm: '4mm'>
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "AffineGroup.point_group";
        with_group!(&self.0, |g, N| Identified::result(
            py,
            g.point_group().of(OPERATION)?
        ))
    }

    /// The plane group of the operations, on a line the line group, with the change of coordinates
    /// from its standard setting, an `AffineIdentified`.
    ///
    /// The origin can lie anywhere. The basis must be that of a conventional cell, or follow from
    /// one by a matrix P of determinant 1 with the entries −1, 0 and 1. A group with its axes a and
    /// b exchanged is found, but not a centred group in a primitive basis: ``y,x`` alone, a
    /// reflection of ``cm``, is refused.
    ///
    /// Where several changes (P, p) lead from the standard setting to the operations, the identity
    /// is preferred as P, then the first matrix in the order of the entries, row by row and −1
    /// before 0 before 1; of the origins p it is the one with the least coordinates in [0, 1).
    ///
    /// Raises `NotConventionalError` for operations that no such change reaches, `OverflowError`
    /// where an entry of the change does not fit, and `ValueError` for a group of space: the
    /// package has no space groups.
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> AffineGroup([SymOp.identity(1, affine=True)]).space_group().key()
    /// <LineGroup.P1: 'p1'>
    fn space_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "AffineGroup.space_group";
        match &self.0 {
            AnyGroup::One(g) => AffineIdentified::result(py, g.space_group().of(OPERATION)?),
            AnyGroup::Two(g) => AffineIdentified::result(py, g.space_group().of(OPERATION)?),
            AnyGroup::Three(_) => Err(not_asked_of(OPERATION, "groups", &[1, 2], 3)),
        }
    }

    /// The site symmetry of a point: the operations of the group that map it onto itself or onto a
    /// lattice translate.
    ///
    /// An exact `point`, an array-like of `int` and `Fraction`, is decided exactly. A point of
    /// `float`, also with `int` beside it, is first moved onto the most special position within a
    /// tolerance: a rotation point rather than a mirror line through it, and of equally special
    /// positions the nearest. The `tolerance`, 10⁻⁵ (`symcrys.EPSILON`) where it is not given,
    /// bounds the difference of each coordinate; a coordinate rounded to four places, 0.3333 for
    /// 1/3, needs one of 10⁻⁴. The indices of the operations count in `reduced_operations`. A
    /// lattice direction or a face is asked of `point_group_map`.
    ///
    /// Raises `ValueError` for a point of another dimension, `TypeError` for a point that is no
    /// array-like of numbers, one that mixes `Fraction` and `float` or an exact point with a
    /// tolerance, `NotFiniteError` for a coordinate that is not finite, `InvalidToleranceError` for
    /// a tolerance that is not above 0 and below 1/2 (`symcrys.tolerances.POINTS_TOLERANCE_BOUND`),
    /// and `OverflowError` for a coordinate or a lattice translation that does not fit.
    ///
    /// >>> from fractions import Fraction
    /// >>> pm = AffineGroup([SymOp([[-1, 0], [0, 1]], [0, 0])])
    /// >>> site = pm.site_symmetry([Fraction(1, 2), 0])
    /// >>> site.operations, site.translations[1]
    /// ([0, 1], array([1, 0]))
    /// >>> pm.site_symmetry([1e-6, 0.3]).site
    /// array([0. , 0.3])
    #[pyo3(signature = (point, *, tolerance = Keyword::default()))]
    fn site_symmetry<'py>(
        &self,
        py: Python<'py>,
        point: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "AffineGroup.site_symmetry";
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let input = self::point(point, Place::argument(OPERATION, "point"))?;
        with_group!(&self.0, |g, N| {
            match PointOf::<N>::read(input, tolerance, OPERATION, THE_GROUP)? {
                PointOf::Exact(v) => SiteSymmetry::result(py, g.site_symmetry(v).of(OPERATION)?),
                PointOf::Float(v, t) => SiteSymmetry::result(py, site_of(g, v, t, OPERATION)?),
            }
        })
    }

    /// The orbit of a point: all points that the group makes of it, modulo the lattice, each with
    /// the operations that carry the point onto it.
    ///
    /// There is one entry for each point, its coordinates in [0, 1), in the order in which the
    /// operations of `reduced_operations` first reach it. The `point` and the `tolerance` are those
    /// of `site_symmetry`; a point in floating point is first moved as `site_symmetry` moves it.
    /// The orbit of a lattice direction or a face is asked of `point_group_map`.
    ///
    /// Raises the errors of `site_symmetry`, and `OverflowError` where an image does not fit.
    ///
    /// >>> from fractions import Fraction
    /// >>> pm = AffineGroup([SymOp([[-1, 0], [0, 1]], [0, 0])])
    /// >>> [entry.image.tolist() for entry in pm.orbit([Fraction(1, 4), 0])]
    /// [[Fraction(1, 4), Fraction(0, 1)], [Fraction(3, 4), Fraction(0, 1)]]
    #[pyo3(signature = (point, *, tolerance = Keyword::default()))]
    fn orbit<'py>(
        &self,
        py: Python<'py>,
        point: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "AffineGroup.orbit";
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let input = self::point(point, Place::argument(OPERATION, "point"))?;
        with_group!(&self.0, |g, N| {
            match PointOf::<N>::read(input, tolerance, OPERATION, THE_GROUP)? {
                PointOf::Exact(v) => OrbitEntry::list(py, g.orbit(v).of(OPERATION)?),
                PointOf::Float(v, t) => OrbitEntry::list(py, orbit_of(g, v, t, OPERATION)?),
            }
        })
    }

    /// The point group and the map of the elements onto it, (W, w) ↦ W, a `PointGroupMap`; the site
    /// symmetry and the orbit of a lattice direction or a face are asked of it.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> group = AffineGroup(PlaneGroup.C2mm.standard_setting().operations())
    /// >>> group.point_group_map().correspondence()
    /// [0, 1, 2, 3, 0, 1, 2, 3]
    fn point_group_map(&self) -> PointGroupMap {
        PointGroupMap(match &self.0 {
            AnyGroup::One(g) => AnyMap::One(MapOf::Group(Arc::clone(g))),
            AnyGroup::Two(g) => AnyMap::Two(MapOf::Group(Arc::clone(g))),
            AnyGroup::Three(g) => AnyMap::Three(MapOf::Group(Arc::clone(g))),
        })
    }

    /// The group itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The group itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The operations the caller gave, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!("AffineGroup({})", self.operations(py)?.repr()?))
    }

    /// The class and the operations the caller gave, which its constructor takes, by which
    /// `pickle` makes the group again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let operations = slf.get().operations(slf.py())?;
        reduced(&slf.get_type(), vec![operations], &[])
    }
}

/// The site symmetry of a point in floating point within the tolerance, where one is given.
fn site_of<const N: usize>(
    g: &Group<N>,
    v: Vector<f64, N>,
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<symcrys::SiteSymmetry<Vector<f64, N>, AffineOp<N>>> {
    match tolerance {
        None => g.site_symmetry(v),
        Some(t) => Tolerance::try_from(t).and_then(|t| g.site_symmetry_with(v, t)),
    }
    .of(operation)
}

/// The orbit of a point in floating point within the tolerance, where one is given.
fn orbit_of<const N: usize>(
    g: &Group<N>,
    v: Vector<f64, N>,
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<Vec<symcrys::OrbitEntry<Vector<f64, N>>>> {
    match tolerance {
        None => g.orbit(v),
        Some(t) => Tolerance::try_from(t).and_then(|t| g.orbit_with(v, t)),
    }
    .of(operation)
}

/// The map of a group onto its point group, of a group of a caller, which it shares, or of a
/// setting, static data of the crate.
pub(crate) enum MapOf<const N: usize> {
    Group(Arc<Group<N>>),
    Static(&'static Map<N>),
}

impl<const N: usize> Deref for MapOf<N> {
    type Target = Map<N>;

    fn deref(&self) -> &Map<N> {
        match self {
            Self::Group(g) => g.point_group_map(),
            Self::Static(m) => m,
        }
    }
}

/// The map of a group of every dimension.
pub(crate) enum AnyMap {
    One(MapOf<1>),
    Two(MapOf<2>),
    Three(MapOf<3>),
}

/// [`From`] of the map of a setting of each dimension.
macro_rules! of_setting {
    ($($v:ident: $n:literal),*) => {$(
        impl From<&'static Map<$n>> for AnyMap {
            fn from(map: &'static Map<$n>) -> Self {
                Self::$v(MapOf::Static(map))
            }
        }
    )*};
}
of_setting!(One: 1, Two: 2, Three: 3);

/// Evaluates `$body` with `$m` the map of `$any`, of any dimension, and `$N` its dimension.
macro_rules! with_map {
    ($any:expr, |$m:ident, $N:ident| $body:expr) => {
        match $any {
            AnyMap::One($m) => {
                #[allow(dead_code)]
                const $N: usize = 1;
                $body
            }
            AnyMap::Two($m) => {
                #[allow(dead_code)]
                const $N: usize = 2;
                $body
            }
            AnyMap::Three($m) => {
                #[allow(dead_code)]
                const $N: usize = 3;
                $body
            }
        }
    };
}

/// The point group of a group with translations, with the map of the operations onto it, (W, w) ↦
/// W.
///
/// Each operation of the group has an operation of the point group as its linear part. The
/// operations with the same linear part differ by a translation, in a centred cell by the centring
/// translations; they are a coset of the translations. The point group answers the questions on
/// lattice directions and faces, which depend on the linear parts alone. Given by
/// `Setting.point_group_map` and `AffineGroup.point_group_map`.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#the-point-group-as-a-map>.
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> map = PlaneGroup.C2mm.standard_setting().point_group_map()
/// >>> [str(op) for op in map.operations()], map.coset(1)
/// (['x,y', '-x,-y', '-x,y', 'x,-y'], [1, 5])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct PointGroupMap(AnyMap);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl PointGroupMap {
    /// The site symmetry of a lattice direction or a face, a `Uvw` or an `Hkl` (an edge in the
    /// plane) in a group with translations: the operations of its point group that leave it
    /// unchanged.
    ///
    /// Their indices count in `operations`; the operations of the group itself that leave the
    /// direction unchanged are those of the `coset` of each. A direction counts with its sense:
    /// [001] is not [00-1].
    ///
    /// Raises `ZeroVectorError` for the zero vector, `TypeError` for a value that is no `Uvw` or
    /// `Hkl`, `ValueError` for one of another dimension, and `OverflowError` for the index −2⁶³.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> map = PlaneGroup.P4mm.standard_setting().point_group_map()
    /// >>> edge = map.site_symmetry(Hkl(1, 0))
    /// >>> edge.operations, edge.multiplicity
    /// ([0, 5], 4)
    fn site_symmetry<'py>(
        &self,
        py: Python<'py>,
        direction: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "PointGroupMap.site_symmetry";
        let place = Place::argument(OPERATION, "direction");
        let face = is_face(direction, place)?;
        with_map!(&self.0, |m, N| if face {
            let hkl = Hkl::of_dimension::<N>(direction, place, THE_GROUP)?;
            SiteSymmetry::result(py, m.site_symmetry(hkl).of(OPERATION)?)
        } else {
            let uvw = Uvw::of_dimension::<N>(direction, place, THE_GROUP)?;
            SiteSymmetry::result(py, m.site_symmetry(uvw).of(OPERATION)?)
        })
    }

    /// The orbit of a lattice direction or a face, a `Uvw` or an `Hkl` (an edge in the plane) under
    /// the point group: all that the point group makes of it, each with the operations that carry
    /// it there.
    ///
    /// They stand in the order in which `operations` first reach them, so that the direction given
    /// is the first where the identity is the first operation.
    ///
    /// Raises the errors of `site_symmetry`, and `OverflowError` where an image does not fit.
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> map = LineGroup.Pm.standard_setting().point_group_map()
    /// >>> [entry.image for entry in map.orbit(Uvw(1))]
    /// [Uvw(1), Uvw(-1)]
    fn orbit<'py>(
        &self,
        py: Python<'py>,
        direction: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "PointGroupMap.orbit";
        let place = Place::argument(OPERATION, "direction");
        let face = is_face(direction, place)?;
        with_map!(&self.0, |m, N| if face {
            let hkl = Hkl::of_dimension::<N>(direction, place, THE_GROUP)?;
            OrbitEntry::list(py, m.orbit(hkl).of(OPERATION)?)
        } else {
            let uvw = Uvw::of_dimension::<N>(direction, place, THE_GROUP)?;
            OrbitEntry::list(py, m.orbit(uvw).of(OPERATION)?)
        })
    }

    /// The operations of the point group, in the basis of the group.
    ///
    /// They stand in the order in which the operations of the group first have them as linear
    /// parts; for a setting that is the order of the operations of its point group.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> [str(op) for op in FriezeGroup.P11g.standard_setting().point_group_map().operations()]
    /// ['x,y', 'x,-y']
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_map!(&self.0, |m, N| SymOp::list(py, m.operations()))
    }

    /// For each operation of the group, in its order, the index of its linear part in `operations`,
    /// counted from 0.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.Cm.standard_setting().point_group_map().correspondence()
    /// [0, 1, 0, 1]
    fn correspondence(&self) -> Vec<usize> {
        with_map!(&self.0, |m, N| m.correspondence().to_vec())
    }

    /// The operations of the group whose linear part is the operation `index` of the point group,
    /// by their indices, counted from 0 and ascending; none for an index beyond the point group.
    ///
    /// They are one coset of the translations: one operation in a primitive cell, two in the
    /// centred cell ``c``.
    ///
    /// Raises `ValueError` for a negative index and `TypeError` for one that is no `int`.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> map = PlaneGroup.Cm.standard_setting().point_group_map()
    /// >>> map.coset(1), map.coset(2)
    /// ([1, 3], [])
    fn coset(&self, index: &Bound<'_, PyAny>) -> Result<Vec<usize>> {
        let i = count(index, Place::argument("PointGroupMap.coset", "index"))?;
        Ok(with_map!(&self.0, |m, N| m.coset(i).collect()))
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        let equal = other
            .cast::<Self>()
            .ok()
            .map(|o| match (&self.0, &o.get().0) {
                (AnyMap::One(a), AnyMap::One(b)) => **a == **b,
                (AnyMap::Two(a), AnyMap::Two(b)) => **a == **b,
                (AnyMap::Three(a), AnyMap::Three(b)) => **a == **b,
                _ => false,
            });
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
            "PointGroupMap(operations={}, correspondence={:?})",
            self.operations(py)?.repr()?,
            self.correspondence()
        ))
    }
}

impl PointGroupMap {
    /// The object of the map of a setting, a reference to static data of the crate.
    pub(crate) fn of_setting(py: Python<'_>, map: impl Into<AnyMap>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(map.into()))?.into_any())
    }
}

/// Whether the direction `value` at `place` is a face, an `Hkl`, or a lattice direction, a `Uvw`;
/// any other value is a `TypeError`.
fn is_face(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<bool> {
    if value.cast::<Hkl>().is_ok() {
        return Ok(true);
    }
    if value.cast::<Uvw>().is_ok() {
        return Ok(false);
    }
    Err(Refusal::Type(format!(
        "{}: {place} must be a Uvw or an Hkl, not {}",
        place.operation,
        type_name(value)
    )))
}

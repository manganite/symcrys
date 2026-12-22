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

/// A group with translations of a caller, an immutable object: the group that its operations,
/// affine operations (W, w) without time reversal, generate modulo the lattice ℤᴺ, closed once
/// when it is made, so that no question closes it again. Its elements are `reduced_operations`, to
/// which the indices of the site symmetries and orbits of points refer; the questions of lattice
/// directions and faces are asked of its point group (`point_group_map`). Two groups are equal
/// where the caller gave the same operations. The crate's ``AffineGroup``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.AffineGroup.html>.
///
/// The constructor gives the group that the operations `operations`, a sequence of affine
/// operations without time reversal (`AffineOp`) of one dimension, generate modulo the lattice.
/// Where the list is the whole group already, each element once modulo the lattice, the elements
/// keep its order; otherwise they are the identity, the operations of the list that are new, then
/// products in the order in which they are found.
///
/// Raises `OrderExceededError` for a group of more elements than the crate closes (an
/// infinite group, a translation of a large denominator), `OverflowError` where an entry of a
/// product does not fit, `ValueError` for an empty list or operations of different dimensions,
/// and `TypeError` for a value that is no sequence of `SymOp` or an operation of another kind.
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

    /// The operations as the caller gave them.
    ///
    /// >>> from fractions import Fraction
    /// >>> glide = SymOp([[1, 0], [0, -1]], [Fraction(1, 2), 0])
    /// >>> AffineGroup([glide]).operations() == [glide]
    /// True
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_group!(&self.0, |g, N| SymOp::list(py, g.operations()))
    }

    /// The elements of the group, each with its translation reduced modulo the lattice into
    /// [0, 1): in the order of the caller's list where it is the whole group, otherwise in the
    /// order of the closure.
    ///
    /// >>> from fractions import Fraction
    /// >>> group = AffineGroup([SymOp([[-1]], [Fraction(3, 2)])])
    /// >>> [str(op) for op in group.reduced_operations()]
    /// ['x', '-x+1/2']
    fn reduced_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_group!(&self.0, |g, N| SymOp::list(py, g.reduced_operations()))
    }

    /// Whether the caller's list is the whole group, each element once modulo the lattice, so
    /// that the indices of `reduced_operations` are those of the list.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> AffineGroup(PlaneGroup.P2mg.standard_setting().operations()).is_complete()
    /// True
    fn is_complete(&self) -> bool {
        with_group!(&self.0, |g, N| g.is_complete())
    }

    /// The descriptions of the elements of the group, in the order of `reduced_operations`, as
    /// ITA describes the symmetry operations (ITA 2016 § 1.2.2.4, pp. 15–17), in the basis of the
    /// caller.
    ///
    /// Raises `OverflowError` where a part of a description does not fit.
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

    /// The point group of the linear parts, the operations of `point_group_map`, identified as a
    /// point group of the catalogue of its dimension (a point group of the line, a plane point
    /// group or a crystal class), with the change of basis that carries its standard setting onto
    /// them and the setting whose matrices they are, in any basis of the lattice.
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

    /// The group of the catalogue with a lattice of full rank that the group is: a line group in
    /// one dimension, a plane group in two, with the change of coordinates (P, p) that carries its
    /// standard setting onto the operations modulo the lattice: P the identity, or else the first
    /// matrix of determinant 1 with entries from {−1, 0, 1} that carries it, p the least such
    /// origin in [0, 1).
    ///
    /// Raises `NotConventionalError` for operations that no such change carries from a group of
    /// the catalogue, `OverflowError` where a value of the change does not fit, and `ValueError`
    /// for a group of space, of which the crate has no such family.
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

    /// The site symmetry of the point `point`, exact for an array-like of `int` and `Fraction`,
    /// decided exactly, and in floating point for one with a `float`, first set onto the fixed
    /// set of the site-symmetry group of the highest order whose distance to it, per coordinate
    /// modulo the lattice, is below `tolerance`, a tolerance of points, `EPSILON` where it is not
    /// given, which an exact point does not take: the elements of the group that map it onto
    /// itself modulo the lattice, each with the lattice translation that makes it fix the point,
    /// their indices those of `reduced_operations`. The site symmetry of a lattice direction or a
    /// face is asked of `point_group_map`.
    ///
    /// Raises `TypeError` for a point that is no array-like or an exact point with a tolerance,
    /// `ValueError` for a point of another dimension, `NotFiniteError` for a coordinate that is
    /// not finite, `InvalidToleranceError` for a tolerance that cannot hold, and `OverflowError`
    /// for a coordinate or a lattice translation that does not fit.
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

    /// The orbit of the point `point`, as `site_symmetry` takes it: one entry per left coset of
    /// its site symmetry, in the order of `reduced_operations`, each with the image of the point
    /// in [0, 1) (set onto its element first, for a point in floating point, as `site_symmetry`
    /// sets it) and the elements that map the point onto it. The orbit of a lattice direction or a
    /// face is asked of `point_group_map`.
    ///
    /// Raises as `site_symmetry`, and `OverflowError` where an image does not fit.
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

    /// The map of the group onto its point group, (W, w) ↦ W, a `PointGroupMap`: the questions of
    /// lattice directions and faces are asked of it. It shares the group.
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

/// The map of a group with translations onto its point group, the image of the homomorphism
/// (W, w) ↦ W (ITA 2016 § 1.3.3, pp. 28–30): the operations of the point group, in the order in
/// which the operations of the group first reach them, and for each operation of the group the
/// index of its linear part, so that the operations with one linear part are a coset of the
/// translations. The questions of lattice directions and faces are asked of it. Of a group of a
/// caller (`AffineGroup.point_group_map`) or of a setting (`Setting.point_group_map`); a result
/// that only the crate makes. The crate's ``PointGroupMap``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.PointGroupMap.html>.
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
    /// The site symmetry of the lattice direction or the face `direction`, a `Uvw` or an `Hkl` of
    /// the dimension of the group, under the point group, with the indices of `operations`.
    ///
    /// Raises `TypeError` for a value that is no `Uvw` or `Hkl`, `ValueError` for one of another
    /// dimension, `ZeroVectorError` for the zero vector, and `OverflowError` for an index that the
    /// crate does not take.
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

    /// The orbit of the lattice direction or the face `direction`, as `site_symmetry` takes it,
    /// under the point group, with the indices of `operations`.
    ///
    /// Raises as `site_symmetry`, and `OverflowError` where an image does not fit.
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

    /// The operations of the point group, the matrices W in the basis of the group, in the order
    /// in which the operations of the group first reach them; for a setting of the catalogue
    /// those of the setting of its point group, in their order.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> [str(op) for op in FriezeGroup.P11g.standard_setting().point_group_map().operations()]
    /// ['x,y', 'x,-y']
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_map!(&self.0, |m, N| SymOp::list(py, m.operations()))
    }

    /// For each operation of the group, in its order, the 0-based index into `operations` of its
    /// linear part.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.Cm.standard_setting().point_group_map().correspondence()
    /// [0, 1, 0, 1]
    fn correspondence(&self) -> Vec<usize> {
        with_map!(&self.0, |m, N| m.correspondence().to_vec())
    }

    /// The coset of the translations that the operation `index` of the point group corresponds to:
    /// the 0-based indices of the operations of the group with that linear part, in their order;
    /// none for an index that is no operation of the point group.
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

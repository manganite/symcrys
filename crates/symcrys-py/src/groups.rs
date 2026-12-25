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
/// The list comes from a structure program, from a table or from a pattern: the operations of a
/// space group, a plane group or a group of the line, each with a translation part. The
/// translations by the basis vectors belong to the group without being listed.
///
/// Parameters
/// ----------
/// operations : sequence of SymOp
///     Operations of one dimension, with a translation part and without time reversal, one or more:
///     all operations of the group, or some that generate it.
///
/// Raises
/// ------
/// OrderExceededError
///     For a group of more than 240 elements modulo the lattice: an infinite group, as ``x+y,y``
///     generates it, one with a translation of a large denominator, or a space group of high order
///     in the basis of a supercell; in its conventional cell a space group has 192 at most.
/// OverflowError
///     Where an entry of a product does not fit.
/// ValueError
///     For an empty list, which gives no dimension, or for operations of different dimensions.
/// TypeError
///     For a value that is no sequence of `SymOp`, or for an operation without a translation part
///     or of a magnetic group.
///
/// See Also
/// --------
/// SymOp.parse : An operation from its text, with ``affine=True`` for one with a translation part.
/// SymOp.read : An operation from a matrix and a translation in floating point.
/// CartesianGroup : A group of orthogonal matrices, without translations.
///
/// Notes
/// -----
/// The lattice is that of the basis: two operations whose translation parts differ by integers are
/// the same element. A centring is given by its translations, ``x+1/2,y+1/2``, as an operation of
/// the list.
///
/// The group is exact, its translation parts are fractions. Decimals of another program, 0.333 for
/// 1/3, are read as fractions when the operations are made, by `SymOp.parse` and `SymOp.read`; no
/// tolerance is involved.
///
/// Where the list holds every element of the group once, the elements (`reduced_operations`) keep
/// its order, and so do the indices of a site symmetry or an orbit. Otherwise the elements are the
/// identity, the operations of the list that are new, and then their products.
///
/// Questions on lattice directions and faces are asked of the point group (`point_group_map`).
///
/// Two groups are equal where they were made from the same list.
///
/// Guide: <https://manganite.github.io/symcrys/own-groups.html#a-list-of-operations-and-its-lattice>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-given-by-their-operations>.
///
/// Examples
/// --------
/// The operations of P3₁21, a space group of low-temperature quartz, as a program may write them,
/// with thirds to three decimals. They are the whole group, and its point group is the crystal
/// class ``32``:
///
/// >>> from symcrys import AffineGroup, SymOp
/// >>> texts = ["x,y,z", "-y,x-y,z+0.333", "-x+y,-x,z+0.667",
/// ...          "y,x,-z", "x-y,-y,-z+0.667", "-x,-x+y,-z+0.333"]
/// >>> quartz = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
/// >>> quartz.is_complete(), str(quartz.point_group().key())
/// (True, '32')
///
/// Two of these operations, the threefold screw rotation and a twofold rotation, generate the
/// others:
///
/// >>> generators = ["-y,x-y,z+1/3", "y,x,-z"]
/// >>> group = AffineGroup([SymOp.parse(t, affine=True) for t in generators])
/// >>> print(*group.reduced_operations())
/// x,y,z -y,x-y,z+1/3 y,x,-z -x+y,-x,z+2/3 -x,-x+y,-z+1/3 x-y,-y,-z+2/3
///
/// The silicon atoms of quartz lie on twofold axes, at x,0,1/3 with x near 0.47. Coordinates
/// rounded to four places are taken for a point on the axis within 10⁻⁴, and there are three such
/// atoms in the cell:
///
/// >>> silicon = [0.4697, 0, 0.3333]
/// >>> quartz.site_symmetry(silicon, tolerance=1e-4).multiplicity
/// 3
///
/// A pattern in the plane with a glide line along a, identified as a plane group:
///
/// >>> glide = SymOp.parse("x+1/2,-y", affine=True)
/// >>> str(AffineGroup([glide]).space_group().key())
/// 'pg'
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
    /// Returns
    /// -------
    /// list of SymOp
    ///     The list of the constructor, in its order, with the translation parts unreduced.
    ///
    /// See Also
    /// --------
    /// AffineGroup.reduced_operations : All elements of the group.
    ///
    /// Examples
    /// --------
    /// A twofold rotation of the plane about the point 3/4,0 is kept as it was given. Among the
    /// elements of the group its translation part is reduced:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> twofold = SymOp.parse("-x+3/2,-y", affine=True)
    /// >>> group = AffineGroup([twofold])
    /// >>> [str(op) for op in group.operations()]
    /// ['-x+3/2,-y']
    /// >>> [str(op) for op in group.reduced_operations()]
    /// ['x,y', '-x+1/2,-y']
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_group!(&self.0, |g, N| SymOp::list(py, g.operations()))
    }

    /// The elements of the group, each once, with the components of its translation part in [0, 1).
    ///
    /// They stand in the order of the list from which the group was made where that is the whole
    /// group. Otherwise the identity comes first, then the operations of the list that are new,
    /// then their products.
    ///
    /// Returns
    /// -------
    /// list of SymOp
    ///     The elements modulo the lattice. Their number is the multiplicity of the general
    ///     position. The indices of a site symmetry or an orbit of a point refer to them.
    ///
    /// See Also
    /// --------
    /// AffineGroup.is_complete : Whether the list was the whole group.
    /// AffineGroup.describe_operations : What each element is.
    ///
    /// Examples
    /// --------
    /// The space group P4₂/mnm of rutile, TiO₂, from four generators. It has 16 operations, the
    /// general position of the group:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2",
    /// ...          "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
    /// >>> rutile = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> len(rutile.reduced_operations())
    /// 16
    ///
    /// The identity comes first, then the generators:
    ///
    /// >>> [str(op) for op in rutile.reduced_operations()[:3]]
    /// ['x,y,z', '-x,-y,z', '-y+1/2,x+1/2,z+1/2']
    fn reduced_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_group!(&self.0, |g, N| SymOp::list(py, g.reduced_operations()))
    }

    /// Whether the list from which the group was made holds every element of the group once, so
    /// that the elements keep its order.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `False` for a list that lacks an element of the group, and for one that holds an element
    ///     twice.
    ///
    /// See Also
    /// --------
    /// AffineGroup.reduced_operations : The elements of the group.
    ///
    /// Notes
    /// -----
    /// Where every operation was meant to be listed, `False` tells of a mistake in the list. `True`
    /// does not tell that the group is the one that was meant: compare the number of operations
    /// with the multiplicity of the general position.
    ///
    /// Examples
    /// --------
    /// The four operations of the plane group ``p2gg``, and the same list with a mistake in the
    /// last one, whose translation 1/2 along b is missing. The mistake adds the translation by half
    /// of b, and the list generates eight operations:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> def group_of(*texts):
    /// ...     operations = [SymOp.parse(t, affine=True) for t in texts]
    /// ...     return AffineGroup(operations)
    /// >>> first = ["x,y", "-x,-y", "-x+1/2,y+1/2"]
    /// >>> group_of(*first, "x+1/2,-y+1/2").is_complete()
    /// True
    /// >>> mistaken = group_of(*first, "x+1/2,-y")
    /// >>> mistaken.is_complete(), len(mistaken.reduced_operations())
    /// (False, 8)
    ///
    /// A forgotten centring is not found in this way. Tables give the four coordinates of ``c2mm``
    /// without the centring translation, which they give once above them. By themselves they are a
    /// complete group, but that of ``p2mm``:
    ///
    /// >>> printed = ["x,y", "-x,-y", "-x,y", "x,-y"]
    /// >>> group = group_of(*printed)
    /// >>> group.is_complete(), str(group.space_group().key())
    /// (True, 'p2mm')
    ///
    /// With the centring translation in the list the group has eight operations. The list is then
    /// one of generators, since the products are not listed:
    ///
    /// >>> group = group_of(*printed, "x+1/2,y+1/2")
    /// >>> group.is_complete(), str(group.space_group().key())
    /// (False, 'c2mm')
    fn is_complete(&self) -> bool {
        with_group!(&self.0, |g, N| g.is_complete())
    }

    /// What each operation of the group is, an `AffineOperationDescription`, in the order of
    /// `reduced_operations`, each described by itself as `SymOp.describe` describes it.
    ///
    /// Returns
    /// -------
    /// list of AffineOperationDescription
    ///     The kind of each operation, its rotation or reflection, and where its symmetry element
    ///     lies.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where a field of a description does not fit.
    ///
    /// See Also
    /// --------
    /// AffineGroup.reduced_operations : The operations themselves.
    ///
    /// Examples
    /// --------
    /// The space group P3₁21 of quartz has threefold screw axes along c and twofold axes normal to
    /// them. The points on each axis stand last:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-y,x-y,z+1/3", "y,x,-z"]
    /// >>> quartz = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> descriptions = quartz.describe_operations()
    /// >>> for op, d in zip(quartz.reduced_operations(), descriptions):
    /// ...     print(f"{op}: {d.kind} {d.linear}, {d.location}")
    /// x,y,z: identity 1, None
    /// -y,x-y,z+1/3: screw rotation 3+_001, 0,0,z
    /// y,x,-z: rotation 2_110, x,x,0
    /// -x+y,-x,z+2/3: screw rotation 3-_001, 0,0,z
    /// -x,-x+y,-z+1/3: rotation 2_010, 0,y,1/6
    /// x-y,-y,-z+2/3: rotation 2_100, x,0,1/3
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
    /// It is found in every basis of the lattice, a primitive one of a centred lattice included.
    ///
    /// Returns
    /// -------
    /// Identified
    ///     The point group: a `CrystalClass` for a group of space, a `PlanePointGroup` for one of
    ///     the plane, a `LinePointGroup` for one of the line. Its operations are those of the
    ///     `point_group_map`.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where an entry of the change does not fit.
    ///
    /// See Also
    /// --------
    /// AffineGroup.space_group : The plane group or the line group.
    /// AffineGroup.point_group_map : The operations of the point group.
    ///
    /// Examples
    /// --------
    /// The crystal class of rutile from generators of its space group P4₂/mnm:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2",
    /// ...          "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
    /// >>> rutile = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> rutile.point_group().key()
    /// <CrystalClass.FourOverMmm: '4/mmm'>
    ///
    /// What the symmetry allows is asked of the crystal class. The class ``32`` of quartz allows
    /// optical activity and piezoelectricity:
    ///
    /// >>> texts = ["-y,x-y,z+1/3", "y,x,-z"]
    /// >>> quartz = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> found = quartz.point_group()
    /// >>> [str(p) for p in found.key().allowed_properties()]
    /// ['gyrotropic', 'piezoelectric']
    ///
    /// The setting says how the axes lie, here with a twofold axis along a:
    ///
    /// >>> found.setting().symbol()
    /// '321'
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
    /// one by a matrix P of determinant 1 with the entries −1, 0 and 1.
    ///
    /// Returns
    /// -------
    /// AffineIdentified
    ///     The `PlaneGroup` or `LineGroup`, with the change of coordinates.
    ///
    /// Raises
    /// ------
    /// NotConventionalError
    ///     For operations that no such change reaches.
    /// OverflowError
    ///     Where an entry of the change does not fit.
    /// ValueError
    ///     For a group of space: the package has no space groups.
    ///
    /// See Also
    /// --------
    /// AffineGroup.point_group : The point group, also of a group of space and in every basis.
    ///
    /// Notes
    /// -----
    /// A group with its axes a and b exchanged is found, but not a centred group in a primitive
    /// basis: ``y,x`` alone, a reflection of ``cm``, is refused. In the centred cell, with the
    /// centring translation in the list, it is found.
    ///
    /// Where several changes (P, p) lead from the standard setting to the operations, the identity
    /// is preferred as P, then the first matrix in the order of the entries, row by row and −1
    /// before 0 before 1; of the origins p it is the one with the least coordinates in [0, 1).
    ///
    /// Examples
    /// --------
    /// A pattern with a mirror line along a through the origin and a twofold rotation point at
    /// 0,1/4. It is ``p2mg``, whose mirror lines run along b in the standard setting. The change
    /// tells how the axes lie: a of the pattern along b, b along −a, and the origin at 1/4,0:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["x,y", "x,-y", "-x,-y+1/2", "-x,y+1/2"]
    /// >>> pattern = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> found = pattern.space_group()
    /// >>> str(found.key()), str(found.change_from_standard())
    /// ('p2mg', 'b,-a;1/4,0')
    ///
    /// A reflection of a centred pattern, first in a primitive basis, where the plane group is not
    /// found, then in the centred cell:
    ///
    /// >>> from symcrys import NotConventionalError
    /// >>> primitive = AffineGroup([SymOp.parse("y,x", affine=True)])
    /// >>> try:
    /// ...     primitive.space_group()
    /// ... except NotConventionalError:
    /// ...     print("no conventional cell")
    /// no conventional cell
    /// >>> texts = ["-x,y", "x+1/2,y+1/2"]
    /// >>> centred = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> centred.space_group().key()
    /// <PlaneGroup.Cm: 'cm'>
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
    /// Parameters
    /// ----------
    /// point : array_like of int and Fraction, or of float
    ///     The coordinates of the point in the basis of the group. `int` and `Fraction` are decided
    ///     exactly. A point of `float`, also with `int` beside it, is first moved onto the most
    ///     special position within the tolerance.
    /// tolerance : float, optional
    ///     For a point in floating point only: the largest difference of a coordinate by which the
    ///     point is moved, above 0 and below 1/2 (`symcrys.tolerances.POINTS_TOLERANCE_BOUND`);
    ///     10⁻⁵ (`EPSILON`) where it is not given. It lies above the error of the coordinates: 10⁻⁴
    ///     for coordinates rounded to four places, such as 0.3333 for 1/3.
    ///
    /// Returns
    /// -------
    /// SiteSymmetry
    ///     The point in the cell, the operations that leave it unchanged by their indices in
    ///     `reduced_operations`, the group they form, and the multiplicity.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1/2.
    /// OverflowError
    ///     For a coordinate or a lattice translation that does not fit.
    /// ValueError
    ///     For a point of another dimension or shape.
    /// TypeError
    ///     For a point that is no array-like of numbers, one that mixes `Fraction` and `float`, a
    ///     tolerance that is no number, or an exact point with a tolerance.
    ///
    /// See Also
    /// --------
    /// AffineGroup.orbit : The equivalent points.
    /// PointGroupMap.site_symmetry : The question of a lattice direction or a face.
    ///
    /// Notes
    /// -----
    /// A point in floating point is moved onto a rotation point rather than a mirror line through
    /// it, and of equally special positions onto the nearest.
    ///
    /// Examples
    /// --------
    /// The titanium atom of rutile at the origin. The point group of its site is ``mmm``, and there
    /// are two such atoms in the cell:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2",
    /// ...          "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
    /// >>> rutile = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> site = rutile.site_symmetry([0, 0, 0])
    /// >>> str(site.point_group().key()), site.multiplicity
    /// ('mmm', 2)
    ///
    /// A measured point: the silicon atom of quartz lies on a twofold axis at x,0,1/3. With the
    /// coordinates rounded to four places it is not on the axis within 10⁻⁵, where no tolerance is
    /// given, and would be one of six equivalent atoms. Within 10⁻⁴ it is moved onto the axis, and
    /// is one of three:
    ///
    /// >>> texts = ["-y,x-y,z+1/3", "y,x,-z"]
    /// >>> quartz = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> silicon = [0.4697, 0, 0.3333]
    /// >>> quartz.site_symmetry(silicon).multiplicity
    /// 6
    /// >>> site = quartz.site_symmetry(silicon, tolerance=1e-4)
    /// >>> site.multiplicity, site.site
    /// (3, array([0.4697    , 0.        , 0.33333333]))
    ///
    /// The operation that leaves the atom where it is, besides the identity:
    ///
    /// >>> str(site.group[1])
    /// 'x-y,-y,-z+2/3'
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
    /// Parameters
    /// ----------
    /// point : array_like of int and Fraction, or of float
    ///     The coordinates of the point in the basis of the group, exact or in floating point, as
    ///     `site_symmetry` takes them.
    /// tolerance : float, optional
    ///     For a point in floating point only: the largest difference of a coordinate by which the
    ///     point is first moved onto the most special position, above 0 and below 1/2, as in
    ///     `site_symmetry`; 10⁻⁵ (`EPSILON`) where it is not given.
    ///
    /// Returns
    /// -------
    /// list of OrbitEntry
    ///     One entry for each point, its coordinates in [0, 1), in the order in which the
    ///     operations of `reduced_operations` first reach it, whose indices the entries hold.
    ///
    /// Raises
    /// ------
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1/2.
    /// OverflowError
    ///     For a coordinate, a lattice translation or an image that does not fit.
    /// ValueError
    ///     For a point of another dimension or shape.
    /// TypeError
    ///     For a point that is no array-like of numbers, one that mixes `Fraction` and `float`, a
    ///     tolerance that is no number, or an exact point with a tolerance.
    ///
    /// See Also
    /// --------
    /// AffineGroup.site_symmetry : The operations that leave the point unchanged.
    /// PointGroupMap.orbit : The orbit of a lattice direction or a face.
    ///
    /// Examples
    /// --------
    /// The atoms of rutile, two titanium atoms at 0,0,0 and 1/2,1/2,1/2 and four oxygen atoms at
    /// x,x,0 with x near 0.305 and the points equivalent to it:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2",
    /// ...          "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
    /// >>> rutile = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> for entry in rutile.orbit([0, 0, 0]):
    /// ...     print(*entry.image)
    /// 0 0 0
    /// 1/2 1/2 1/2
    /// >>> for entry in rutile.orbit([0.305, 0.305, 0]):
    /// ...     print(*entry.image.round(3))
    /// 0.305 0.305 0.0
    /// 0.695 0.695 0.0
    /// 0.195 0.805 0.5
    /// 0.805 0.195 0.5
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
    /// Returns
    /// -------
    /// PointGroupMap
    ///     The operations of the point group in the basis of the group, and which of them each of
    ///     the `reduced_operations` has as its linear part.
    ///
    /// See Also
    /// --------
    /// AffineGroup.point_group : Which point group it is.
    ///
    /// Examples
    /// --------
    /// The faces of a rutile crystal that are equivalent to (110), those of a tetragonal prism:
    ///
    /// >>> from symcrys import AffineGroup, Hkl, SymOp
    /// >>> texts = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2",
    /// ...          "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
    /// >>> rutile = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> point_group = rutile.point_group_map()
    /// >>> [str(entry.image) for entry in point_group.orbit(Hkl(1, 1, 0))]
    /// ['(110)', '(-1-10)', '(-110)', '(1-10)']
    ///
    /// In a centred group several elements have the same linear part. A reflection and the centring
    /// translation generate four elements over the two operations of the point group:
    ///
    /// >>> texts = ["-x,y", "x+1/2,y+1/2"]
    /// >>> centred = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> linear_parts = centred.point_group_map()
    /// >>> correspondence = linear_parts.correspondence()
    /// >>> for op, k in zip(centred.reduced_operations(), correspondence):
    /// ...     print(op, "onto", linear_parts.operations()[k])
    /// x,y onto x,y
    /// -x,y onto -x,y
    /// x+1/2,y+1/2 onto x,y
    /// -x+1/2,y+1/2 onto -x,y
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
/// Each operation of the group has an operation of the point group as its linear part. The point
/// group answers the questions on lattice directions and faces, which depend on the linear parts
/// alone.
///
/// Given by `Setting.point_group_map` and `AffineGroup.point_group_map`.
///
/// See Also
/// --------
/// AffineGroup.point_group : Which point group it is, identified.
///
/// Notes
/// -----
/// The operations with the same linear part differ by a translation, in a centred cell by the
/// centring translations; they are a coset of the translations.
///
/// Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#the-point-group-as-a-map>.
///
/// Examples
/// --------
/// The plane group ``c2mm`` has eight operations, its point group four. Two rotations, which differ
/// by the centring translation, have the linear part −x, −y, the second in the list:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> c2mm = PlaneGroup("c2mm").standard_setting()
/// >>> point_group = c2mm.point_group_map()
/// >>> [str(op) for op in point_group.operations()]
/// ['x,y', '-x,-y', '-x,y', 'x,-y']
/// >>> [str(c2mm.operations()[k]) for k in point_group.coset(1)]
/// ['-x,-y', '-x+1/2,-y+1/2']
///
/// The equivalent faces of a crystal whose space group is given by its operations, here the
/// rhombohedron {101} of quartz, space group P3₁21:
///
/// >>> from symcrys import AffineGroup, Hkl, SymOp
/// >>> texts = ["-y,x-y,z+1/3", "y,x,-z"]
/// >>> quartz = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
/// >>> faces = quartz.point_group_map().orbit(Hkl(1, 0, 1))
/// >>> [str(entry.image) for entry in faces]
/// ['(101)', '(-111)', '(01-1)', '(0-11)', '(-10-1)', '(1-1-1)']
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
    /// A direction counts with its sense: [001] is not [00-1].
    ///
    /// Parameters
    /// ----------
    /// direction : Uvw or Hkl
    ///     A lattice direction or a face, an edge in the plane, of the dimension of the group.
    ///
    /// Returns
    /// -------
    /// SiteSymmetry
    ///     The operations by their indices in `operations`. The operations of the group itself that
    ///     leave the direction unchanged are those of the `coset` of each.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// OverflowError
    ///     For the index −2⁶³.
    /// ValueError
    ///     For a direction or a face of another dimension.
    /// TypeError
    ///     For a value that is no `Uvw` or `Hkl`.
    ///
    /// See Also
    /// --------
    /// AffineGroup.site_symmetry : The question of a point.
    /// PointGroupMap.orbit : The equivalent directions or faces.
    ///
    /// Examples
    /// --------
    /// The edge (10) of a crystal of the plane group ``p4mm`` has the symmetry ``m`` and is one of
    /// four equivalent edges:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> point_group = PlaneGroup("p4mm").standard_setting().point_group_map()
    /// >>> edge = point_group.site_symmetry(Hkl(1, 0))
    /// >>> str(edge.point_group().key()), edge.multiplicity
    /// ('m', 4)
    ///
    /// The point group of the surface (110) of rutile, space group P4₂/mnm:
    ///
    /// >>> from symcrys import AffineGroup, SymOp
    /// >>> texts = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2",
    /// ...          "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
    /// >>> rutile = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    /// >>> surface = rutile.point_group_map().site_symmetry(Hkl(1, 1, 0))
    /// >>> str(surface.point_group().key())
    /// 'mm2'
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
    /// Parameters
    /// ----------
    /// direction : Uvw or Hkl
    ///     A lattice direction or a face, an edge in the plane, of the dimension of the group.
    ///
    /// Returns
    /// -------
    /// list of OrbitEntry
    ///     One entry for each direction or face, in the order in which `operations` first reach
    ///     them, so that the given one is the first where the identity is the first operation.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// OverflowError
    ///     For the index −2⁶³, or where an index of an image does not fit.
    /// ValueError
    ///     For a direction or a face of another dimension.
    /// TypeError
    ///     For a value that is no `Uvw` or `Hkl`.
    ///
    /// See Also
    /// --------
    /// PointGroupMap.site_symmetry : The operations that leave the direction or the face unchanged.
    /// AffineGroup.orbit : The orbit of a point.
    ///
    /// Examples
    /// --------
    /// The directions equivalent to [10] in a crystal of the plane group ``p4gm``:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> point_group = PlaneGroup("p4gm").standard_setting().point_group_map()
    /// >>> [str(entry.image) for entry in point_group.orbit(Uvw(1, 0))]
    /// ['[10]', '[-10]', '[01]', '[0-1]']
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
    /// Returns
    /// -------
    /// list of SymOp
    ///     The operations, without a translation part, in the order in which the operations of the
    ///     group first have them as linear parts. For a setting that is the order of the operations
    ///     of its point group.
    ///
    /// See Also
    /// --------
    /// PointGroupMap.correspondence : The linear part of each operation of the group.
    ///
    /// Examples
    /// --------
    /// The frieze group ``p11g`` holds a glide reflection. In its point group that is a reflection:
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> frieze = FriezeGroup("p11g").standard_setting()
    /// >>> [str(op) for op in frieze.operations()]
    /// ['x,y', 'x+1/2,-y']
    /// >>> [str(op) for op in frieze.point_group_map().operations()]
    /// ['x,y', 'x,-y']
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_map!(&self.0, |m, N| SymOp::list(py, m.operations()))
    }

    /// For each operation of the group, in its order, the index of its linear part in `operations`,
    /// counted from 0.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     One index for each operation: of `Setting.operations`, or of
    ///     `AffineGroup.reduced_operations`.
    ///
    /// See Also
    /// --------
    /// PointGroupMap.coset : The operations with a given linear part.
    ///
    /// Examples
    /// --------
    /// In the plane group ``cm`` a reflection and a glide reflection have the same linear part −x,
    /// y:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> cm = PlaneGroup("cm").standard_setting()
    /// >>> point_group = cm.point_group_map()
    /// >>> point_group.correspondence()
    /// [0, 1, 0, 1]
    /// >>> for op, k in zip(cm.operations(), point_group.correspondence()):
    /// ...     print(op, "onto", point_group.operations()[k])
    /// x,y onto x,y
    /// -x,y onto -x,y
    /// x+1/2,y+1/2 onto x,y
    /// -x+1/2,y+1/2 onto -x,y
    fn correspondence(&self) -> Vec<usize> {
        with_map!(&self.0, |m, N| m.correspondence().to_vec())
    }

    /// The operations of the group whose linear part is the operation `index` of the point group,
    /// by their indices, counted from 0 and ascending; none for an index beyond the point group.
    ///
    /// They are one coset of the translations: one operation in a primitive cell, two in the
    /// centred cell ``c`` of the plane.
    ///
    /// Parameters
    /// ----------
    /// index : int
    ///     The index of an operation of the point group in `operations`, 0 or more.
    ///
    /// Returns
    /// -------
    /// list of int
    ///     The indices in the operations of the group: in `Setting.operations`, or in
    ///     `AffineGroup.reduced_operations`.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     For an index of magnitude 2⁶³ or more.
    /// ValueError
    ///     For a negative index.
    /// TypeError
    ///     For an index that is no `int`.
    ///
    /// See Also
    /// --------
    /// PointGroupMap.correspondence : The linear part of each operation.
    ///
    /// Examples
    /// --------
    /// The operations of the plane group ``cm`` over the reflection −x, y of its point group: a
    /// reflection and a glide reflection, whose translation part is the centring translation:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> cm = PlaneGroup("cm").standard_setting()
    /// >>> point_group = cm.point_group_map()
    /// >>> str(point_group.operations()[1])
    /// '-x,y'
    /// >>> [str(cm.operations()[k]) for k in point_group.coset(1)]
    /// ['-x,y', '-x+1/2,y+1/2']
    ///
    /// The point group has two operations, so that there is none with the index 2:
    ///
    /// >>> point_group.coset(2)
    /// []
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

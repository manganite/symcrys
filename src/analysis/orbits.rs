//! Site symmetry and orbits of what a group acts on ([`Site`]): of the directions a point group
//! acts on, lattice directions `[uvw]` and faces (hkl), decided exactly in integers; of points
//! ([`points`]); of Cartesian directions ([`crate::cartesian`]). One result type per question,
//! [`SiteSymmetry<X>`] and [`OrbitEntry<X>`], generic over the site; and the one method per
//! question of a setting of every family, dispatched by the operations of the family and the kind
//! of site, a direction or a point ([`family`]).

use crate::analysis::Identified;
use crate::analysis::identification::identified_group;
use crate::basis::{Hkl, Uvw};
use crate::catalogue::point_group::family::PointGroups;
use crate::catalogue::sealed::Operations;
use crate::catalogue::{CatalogueKey, PointGroupKey, Setting};
use crate::error::{Error, Result};
use crate::group::{Group, PointGroupMap, PointLaw, action};
use crate::math::{Rational, Vector};
use crate::op::{PointOp, SymOp, TimeReversal, TranslationPart};
use crate::tolerances::Tolerance;

pub(crate) mod caller;
pub(crate) mod placement;
pub(crate) mod points;

pub use points::Point;

mod sealed {
    use crate::error::Result;
    use crate::op::{PointOp, TimeReversal};

    /// The seal of a site: the kinds are those of the crate.
    pub trait Site {}

    /// What the analyses ask of a direction; not part of the public interface.
    pub trait Direction<const N: usize>: Sized + Copy {
        /// The components.
        fn components(self) -> [i64; N];

        /// The image under a point operation: W·`[uvw]` for a lattice direction, W⁻ᵀ·(hkl) for a
        /// face.
        fn image<T: TimeReversal>(self, op: &PointOp<N, T>) -> Result<Self>;

        /// Whether the operation maps it onto itself, decided without the image, which need not
        /// fit: W·u = u for a lattice direction, Wᵀ·h = h for a face (h·W⁻¹ = h).
        fn is_fixed_by<T: TimeReversal>(self, op: &PointOp<N, T>) -> bool {
            let w = op.linear_part().rows();
            let v = self.components();
            let transpose = self.is_face();
            (0..N).all(|i| {
                let sum = (0..N).try_fold(0_i128, |acc, k| {
                    let entry = if transpose { w[k][i] } else { w[i][k] };
                    acc.checked_add(i128::from(entry).checked_mul(i128::from(v[k]))?)
                });
                // A sum beyond i128 is far from any component of a direction.
                sum == Some(i128::from(v[i]))
            })
        }

        /// Whether it is a face.
        fn is_face(self) -> bool;
    }
}

/// What a group acts on, of which it is asked the site symmetry ([`SiteSymmetry`]) and the orbit
/// ([`OrbitEntry`]): a lattice direction [`Uvw`] or a face [`Hkl`] under a point group
/// ([`Direction`]); a point, exact ([`Vector<Rational, N>`]) or in floating point
/// ([`Vector<f64, N>`]), under a group of every rank of lattice ([`Point`]); a Cartesian direction
/// ([`Vector<f64, N>`]) under a [`CartesianGroup`](crate::CartesianGroup).
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Site: sealed::Site {
    /// The lattice translation that makes an operation fix the site
    /// ([`SiteSymmetry::translations`]): a [`Vector<i64, N>`] of the dimension N of the site.
    type Translation: Copy + Eq + std::fmt::Debug;
}

macro_rules! site {
    ($($t:ty),*) => {$(
        impl<const N: usize> sealed::Site for $t {}

        impl<const N: usize> Site for $t {
            type Translation = Vector<i64, N>;
        }
    )*};
}

site!(Uvw<N>, Hkl<N>, Vector<Rational, N>, Vector<f64, N>);

/// A direction a point group acts on: a lattice direction [`Uvw`] or a face [`Hkl`], each in the
/// basis of a setting; in the plane (`N` = 2) a lattice direction `[uv]` or an edge (hk). Its
/// length matters: `[220]` is not `[110]`.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Direction<const N: usize>:
    sealed::Direction<N>
    + Site<Translation = Vector<i64, N>>
    + family::Kind<Kind = family::OfDirections>
    + Copy
    + Eq
    + std::fmt::Debug
{
}

impl<const N: usize> family::Kind for Uvw<N> {
    type Kind = family::OfDirections;
}

impl<const N: usize> family::Kind for Hkl<N> {
    type Kind = family::OfDirections;
}

impl<const N: usize> sealed::Direction<N> for Uvw<N> {
    fn components(self) -> [i64; N] {
        self.0
    }

    fn image<T: TimeReversal>(self, op: &PointOp<N, T>) -> Result<Self> {
        op.direction(self)
    }

    fn is_face(self) -> bool {
        false
    }
}

impl<const N: usize> Direction<N> for Uvw<N> {}

impl<const N: usize> sealed::Direction<N> for Hkl<N> {
    fn components(self) -> [i64; N] {
        self.0
    }

    fn image<T: TimeReversal>(self, op: &PointOp<N, T>) -> Result<Self> {
        op.face(self)
    }

    fn is_face(self) -> bool {
        true
    }
}

impl<const N: usize> Direction<N> for Hkl<N> {}

/// The site symmetry of a site ([`Site`]) under a group: the operations of the group that map it
/// onto itself, a subgroup, each with the lattice translation that makes it fix the site, and the
/// site-symmetry group they form ([`group`](Self::group)), whose point group
/// [`point_group`](Self::point_group) identifies. `O` is the operation of the group asked: a
/// [`PointOp`] of a point group and of the point group of a group with translations, an
/// [`AffineOp`](crate::AffineOp) of a group with translations, a
/// [`CartesianOp`](crate::CartesianOp) of a [`CartesianGroup`](crate::CartesianGroup), each with
/// the time reversal of its group.
///
/// - **A lattice direction or a face** under a point group, or under the point group of a group
///   with translations ([`PointGroupMap`]): the operations W with W·`[uvw]` = `[uvw]`
///   (W⁻ᵀ·(hkl) = (hkl) for a face), decided exactly.
/// - **A point** under a group of every rank of lattice, a point group (r = 0) included: the
///   operations (W, w) with W·x + w = x modulo the lattice (W·x = x for a point group).
/// - **A Cartesian direction** under a [`CartesianGroup`](crate::CartesianGroup): the elements of
///   the group made exact that fix the direction set onto its symmetry element.
///
/// Time reversal moves neither a direction nor a point, so in a magnetic group an operation fixes
/// one with or without it: the site symmetry of a point under a magnetic group holds its own
/// operations that fix the point, primed or not, decided on them with the symmetry elements of its
/// family group F ([`Setting::family_group_map`]), which time reversal does not change.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[cfg_attr(
    feature = "serde",
    serde(bound(
        serialize = "X: serde::Serialize, X::Translation: serde::Serialize, O: serde::Serialize",
        deserialize = "X: serde::Deserialize<'de>, X::Translation: serde::Deserialize<'de>, \
                       O: serde::Deserialize<'de>"
    ))
)]
#[must_use]
pub struct SiteSymmetry<X: Site, O> {
    /// The site set onto its symmetry element: a lattice direction, a face and an exact point as
    /// given, an exact point modulo the lattice of a group with translations, its periodic
    /// coordinates in [0, 1) (for a frieze group x in [0, 1), y as it is). A point in floating
    /// point is set onto the symmetry element it lies on within the tolerance (for a setting, the
    /// element of its Wyckoff position, for a magnetic group one of its family group F), which
    /// removes its deviation; the point set onto its element is exact, then each coordinate
    /// correctly rounded: one below the subnormal range becomes zero, and a periodic one that
    /// rounds to 1 is written 0, with the translations of that representative. A Cartesian
    /// direction is the unit vector set onto its element.
    pub site: X,
    /// The 0-based indices of the operations, ascending: in [`operations`](Setting::operations) of
    /// a setting, in [`operations`](PointGroupMap::operations) of the point group of a group with
    /// translations, in [`reduced_operations`](crate::AffineGroup::reduced_operations) of a
    /// caller's group, in [`exact_operations`](crate::CartesianGroup::exact_operations) of a
    /// Cartesian group.
    pub operations: Vec<usize>,
    /// The site-symmetry group: per operation (W, w), in the same order, the operation that fixes
    /// the site, (W, w + t) with the translation t of [`translations`](Self::translations), with
    /// its time reversal; for a point of a group with translations its operations fix the point
    /// itself, not only modulo the lattice (a point in floating point as it is set onto its
    /// element, before its coordinates are rounded). Of a direction, a point under a point group
    /// and a Cartesian direction, the operation itself.
    pub group: Vec<O>,
    /// Per operation (W, w), in the same order, the lattice translation t
    /// ([`Site::Translation`], a [`Vector<i64, N>`]) with W·x + w + t = x: the operations of the
    /// site-symmetry group are (W, w + t) ([`group`](Self::group)). The zero vector where the
    /// lattice has rank 0: under a point group, a Cartesian group, and for a direction, which the
    /// point group answers.
    pub translations: Vec<X::Translation>,
    /// The number of sites equivalent to it: the order of the group divided by the order of the
    /// site symmetry. Of a point under a group with translations, the order of the group modulo its
    /// lattice, so the number per cell of the lattice, the centring included: of ℤᴺ for a group
    /// with a lattice of full rank and a caller's group (in a supercell, every translation besides
    /// ℤᴺ), per period a of ℤa for a frieze group.
    pub multiplicity: usize,
    /// Whether it lies in the general position: every operation of its site symmetry is the
    /// identity, with or without time reversal.
    pub is_general: bool,
}

impl<const N: usize, X: Site<Translation = Vector<i64, N>>, T, W> SiteSymmetry<X, SymOp<N, T, W>>
where
    T: TimeReversal,
    W: TranslationPart<N>,
{
    /// The site symmetry of a site of a group of `order` operations, modulo its lattice, whose
    /// `operations`, indices into `elements`, fix it, each with its translation.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a translation part of the site-symmetry group does not fit.
    pub(crate) fn new(
        site: X,
        elements: &[SymOp<N, T, W>],
        order: usize,
        operations: Vec<usize>,
        translations: Vec<Vector<i64, N>>,
        is_general: bool,
    ) -> Result<Self> {
        let group = operations
            .iter()
            .zip(&translations)
            .map(|(&i, t)| elements[i].translated(t))
            .collect::<Result<_>>()?;
        Ok(Self {
            site,
            multiplicity: order / operations.len().max(1),
            operations,
            group,
            translations,
            is_general,
        })
    }
}

impl<const N: usize, X: Site<Translation = Vector<i64, N>>, O: Clone> SiteSymmetry<X, O> {
    /// The site symmetry of a site of the group `elements`, whose lattice has rank 0, so that
    /// every translation is zero and the site-symmetry group holds the operations themselves.
    pub(crate) fn linear(
        site: X,
        elements: &[O],
        operations: Vec<usize>,
        is_general: bool,
    ) -> Self {
        Self {
            site,
            multiplicity: elements.len() / operations.len().max(1),
            group: operations.iter().map(|&i| elements[i].clone()).collect(),
            translations: vec![Vector::zero(); operations.len()],
            operations,
            is_general,
        }
    }
}

impl<X: Site, const N: usize, T, W> SiteSymmetry<X, SymOp<N, T, W>>
where
    T: PointGroups<N>,
    W: TranslationPart<N>,
{
    /// The point group of the site-symmetry group: its linear parts, each with its time reversal,
    /// identified as a point group of the catalogue of the dimension of the site ([`Identified`]),
    /// as [`AffineGroup::point_group`](crate::AffineGroup::point_group) identifies the linear
    /// parts of a caller's operations, with the change of basis (P, 0) that carries its standard
    /// setting onto them and the correspondence, read from [`group`](Self::group) in its order,
    /// that of [`operations`](Self::operations). A magnetic group gives a magnetic point group,
    /// white, grey or black-and-white, the time reversal of each operation kept: the magnetic
    /// point group of a face (hkl) of a magnetic crystal, whose tensor forms are those of the
    /// surface. Of a point of a group with translations the site-symmetry group is affine, and its
    /// point group the linear parts (ITA 2016 § 1.3.3.1, p. 28): the change is one of the basis,
    /// (P, 0), and the point group acts about the point [`site`](Self::site)
    /// (`docs/conventions.md`, "Groups of a list of operations"). For the positions about the
    /// site, the change (P, −P·x), with x the point, carries the operations of the standard
    /// setting as affine operations (W, 0) onto those of [`group`](Self::group): onto P⁻¹WP and
    /// P⁻¹(W − I)(−P·x) = x − P⁻¹WP·x (ITA 2016 § 1.5.2, p. 84); for a point in floating point x is
    /// the point set onto its element, exact, of which [`site`](Self::site) holds the rounded
    /// coordinates. The point group of a site of a frieze group is a plane point group, that of a
    /// point of the line a point group of one dimension.
    ///
    /// ```
    /// use symcrys::{Hkl, Setting};
    /// use symcrys::magnetic_point_groups::MagneticPointGroup;
    /// use symcrys::MagneticTensorProperty::{Ferromagnetic, Piezoelectric};
    ///
    /// // The setting m'm'm, with the mirrors normal to a and b primed, holds the inversion: no
    /// // second-harmonic generation in the bulk.
    /// let s: Setting<MagneticPointGroup> = "m'm'm".parse()?;
    /// assert!(!s.key().allows_property(Piezoelectric));
    /// // Its surface (001) keeps 2 along z and the two primed mirrors: m'm'2.
    /// let surface = s.site_symmetry(Hkl([0, 0, 1]))?.point_group()?;
    /// assert_eq!(surface.key(), "m'm'2".parse::<MagneticPointGroup>()?);
    /// assert_eq!(surface.setting(), Some(surface.key().standard_setting()));
    /// assert!(surface.key().allows_property(Piezoelectric));
    /// assert!(surface.key().allows_property(Ferromagnetic));
    /// // Its tensor forms are asked of it directly, in the frame of its setting: the time-odd
    /// // susceptibility of second-harmonic generation, χ_ijk = χ_ikj, has χ_xyz, χ_yxz and χ_zxy.
    /// use symcrys::{IntrinsicSymmetry, MagneticTensorSpec, TensorKind, TensorRank, TensorSpec};
    /// use symcrys::TimeParity;
    /// let spec = TensorSpec::new(
    ///     TensorRank::Three,
    ///     TensorKind::Polar,
    ///     IntrinsicSymmetry::SymmetricLastPair,
    /// )?;
    /// let odd = MagneticTensorSpec::new(spec, TimeParity::Odd);
    /// let form = surface.setting().expect("a setting").tensor_form(odd);
    /// let parameters: Vec<&[u8]> = form.parameters().iter().map(|p| &p[..]).collect();
    /// assert_eq!(parameters, [[0, 1, 2], [1, 0, 2], [2, 0, 1]]);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry of the change or of its inverse does not fit, which only
    /// the matrices of a caller's group can reach. A site symmetry the crate made always has a
    /// group; one made otherwise (its fields are public) is refused where its linear parts are no
    /// group: [`Error::NotGroup`] with the first defect (the identity missing, an operation
    /// twice, a product missing), and [`Error::OrderExceeded`] beyond the largest order of a
    /// group of the family of its point group:
    /// [`CRYSTAL_CLASS_ORDER`](crate::tolerances::CRYSTAL_CLASS_ORDER),
    /// [`MAGNETIC_POINT_GROUP_ORDER`](crate::tolerances::MAGNETIC_POINT_GROUP_ORDER),
    /// [`PLANE_POINT_GROUP_ORDER`](crate::tolerances::PLANE_POINT_GROUP_ORDER) or
    /// [`LINE_POINT_GROUP_ORDER`](crate::tolerances::LINE_POINT_GROUP_ORDER).
    ///
    /// # Panics
    ///
    /// Never: the linear part of every operation is unimodular, as its constructor checks.
    pub fn point_group(&self) -> Result<Identified<T::Key, N>> {
        crate::error::named("SiteSymmetry::point_group", || {
            let linear: Vec<PointOp<N, T>> = self
                .group
                .iter()
                .map(|op| {
                    PointOp::new(*op.linear_part(), (), op.time_reversal())
                        .expect("an operation has a unimodular linear part")
                })
                .collect();
            // The group made of the linear parts is checked once, and identified as it is built.
            identified_group(&Group::from_elements(
                PointLaw::default(),
                &linear,
                T::ORDER,
            )?)
        })
    }
}

/// One site of the orbit of a site ([`Site`]), with the operations that map the given site onto
/// it, a left coset g·H of its site symmetry H.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct OrbitEntry<X> {
    /// The image: of a lattice direction or a face exactly as the operations give it; of a point
    /// modulo the lattice, in [0, 1)ᴺ (for a frieze group x in [0, 1), y as it is), exact for an
    /// exact point, for a point in floating point the image of the point set onto its symmetry
    /// element, exact, then each coordinate correctly rounded (one below the subnormal range
    /// becomes zero, and one that rounds to 1 is written 0); of a Cartesian direction the image of
    /// the direction set onto its element, a unit vector.
    pub image: X,
    /// The 0-based indices of the operations that map the given site onto it, ascending, in the
    /// operations of the group as for [`SiteSymmetry::operations`].
    pub operations: Vec<usize>,
}

const OPERATION: &str = "site symmetry and orbit";

fn checked<const N: usize, D: Direction<N>>(direction: D) -> Result<D> {
    let v = direction.components();
    if v.contains(&i64::MIN) {
        return Err(Error::Overflow {
            operation: OPERATION,
        });
    }
    if v.iter().all(|&x| x == 0) {
        return Err(Error::ZeroVector {
            operation: OPERATION,
        });
    }
    Ok(direction)
}

pub(super) fn site_symmetry<const N: usize, T: TimeReversal, D: Direction<N>>(
    elements: &[PointOp<N, T>],
    direction: D,
) -> Result<SiteSymmetry<D, PointOp<N, T>>> {
    let direction = checked(direction)?;
    let operations = action::stabiliser(elements, |op| Ok(direction.is_fixed_by(op)))?;
    let identity = crate::math::Matrix::identity();
    let is_general = operations
        .iter()
        .all(|&i| elements[i].linear_part() == &identity);
    Ok(SiteSymmetry::linear(
        direction, elements, operations, is_general,
    ))
}

pub(super) fn orbit<const N: usize, T: TimeReversal, D: Direction<N>>(
    elements: &[PointOp<N, T>],
    direction: D,
) -> Result<Vec<OrbitEntry<D>>> {
    let direction = checked(direction)?;
    let orbit = action::orbit(elements, |op| {
        direction.image(op).map_err(|_| Error::Overflow {
            operation: OPERATION,
        })
    })?;
    Ok(orbit
        .into_iter()
        .map(|(image, operations)| OrbitEntry { image, operations })
        .collect())
}

/// The site symmetry and orbit of a direction in a setting of a point group.
impl<K, const N: usize, T, D> family::SitesOf<K, D, family::OfDirections> for PointOp<N, T>
where
    K: PointGroupKey<Operation = PointOp<N, T>>,
    T: TimeReversal,
    D: Direction<N>,
{
    fn site_symmetry_of(setting: Setting<K>, direction: D) -> Result<SiteSymmetry<D, Self>> {
        site_symmetry(setting.operations(), direction)
    }

    fn orbit_of(setting: Setting<K>, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        orbit(setting.operations(), direction)
    }
}

pub(crate) mod family {
    use super::{OrbitEntry, Site, SiteSymmetry};
    use crate::catalogue::{CatalogueKey, Setting};
    use crate::error::Result;
    use crate::math::Vector;
    use crate::tolerances::Tolerance;
    use crate::tolerances::kinds::ToleranceKind;

    /// The kind of site that directions are: lattice directions and faces.
    pub struct OfDirections;

    /// The kind of site that points are.
    pub struct OfPoints;

    /// The kind of a site, [`OfDirections`] or [`OfPoints`], by which its questions are answered: a
    /// point group answers both, each by its own implementation.
    pub trait Kind {
        /// The kind.
        type Kind;
    }

    /// What the settings of a family answer of a site `X` of the kind `S`, by the operations of
    /// the family: a point group of a lattice direction or a face, a group of every rank of
    /// lattice of a point.
    pub trait SitesOf<K: CatalogueKey, X: Site, S>: Sized {
        /// The site symmetry of the site in a setting.
        fn site_symmetry_of(setting: Setting<K>, x: X) -> Result<SiteSymmetry<X, Self>>;

        /// The orbit of the site in a setting.
        fn orbit_of(setting: Setting<K>, x: X) -> Result<Vec<OrbitEntry<X>>>;
    }

    /// What the settings of a family answer of a site `X`: that of its kind ([`SitesOf`]).
    pub trait Sites<K: CatalogueKey, X: Site>: Sized {
        /// The site symmetry of the site in a setting.
        fn site_symmetry_of(setting: Setting<K>, x: X) -> Result<SiteSymmetry<X, Self>>;

        /// The orbit of the site in a setting.
        fn orbit_of(setting: Setting<K>, x: X) -> Result<Vec<OrbitEntry<X>>>;
    }

    impl<K: CatalogueKey, X: Site + Kind, O: SitesOf<K, X, X::Kind>> Sites<K, X> for O {
        fn site_symmetry_of(setting: Setting<K>, x: X) -> Result<SiteSymmetry<X, Self>> {
            O::site_symmetry_of(setting, x)
        }

        fn orbit_of(setting: Setting<K>, x: X) -> Result<Vec<OrbitEntry<X>>> {
            O::orbit_of(setting, x)
        }
    }

    /// What the settings of a family answer of a point in floating point within a tolerance: a
    /// point group, a group with translations, and a magnetic point group.
    pub trait SitesWith<K: CatalogueKey, const N: usize>: Sized {
        /// The kind of the tolerance.
        type Kind: ToleranceKind;

        /// The site symmetry of the vector in a setting within the tolerance.
        fn site_symmetry_with_of(
            setting: Setting<K>,
            x: Vector<f64, N>,
            tolerance: Tolerance<Self::Kind>,
        ) -> Result<SiteSymmetry<Vector<f64, N>, Self>>;

        /// The orbit of the vector in a setting within the tolerance.
        fn orbit_with_of(
            setting: Setting<K>,
            x: Vector<f64, N>,
            tolerance: Tolerance<Self::Kind>,
        ) -> Result<Vec<OrbitEntry<Vector<f64, N>>>>;
    }

    /// What the settings of a family with Wyckoff positions answer of the position of a site `X`.
    pub trait Located<K: CatalogueKey, X> {
        /// A Wyckoff position.
        type Position: 'static;

        /// The Wyckoff position of the site in a setting.
        fn wyckoff_position_of(setting: Setting<K>, x: X) -> Result<&'static Self::Position>;
    }

    /// What the settings of a family with Wyckoff positions answer of the position of a vector in
    /// floating point within a tolerance.
    pub trait LocatedWith<K: CatalogueKey, const N: usize> {
        /// The kind of the tolerance.
        type Kind: ToleranceKind;
        /// A Wyckoff position.
        type Position: 'static;

        /// The Wyckoff position of the vector in a setting within the tolerance.
        fn wyckoff_position_with_of(
            setting: Setting<K>,
            x: Vector<f64, N>,
            tolerance: Tolerance<Self::Kind>,
        ) -> Result<&'static Self::Position>;
    }

    /// The families whose settings have Wyckoff positions.
    pub trait Listed<K: CatalogueKey> {
        /// A Wyckoff position.
        type Position: 'static;

        /// The Wyckoff positions of a setting, in ITA's order.
        fn wyckoff_positions_of(setting: Setting<K>) -> &'static [Self::Position];
    }
}

/// The kind of tolerance of a vector in floating point of a setting.
type KindOf<K, const N: usize> = <<K as Operations>::Operation as family::SitesWith<K, N>>::Kind;
/// The Wyckoff position of a site of a setting.
type PositionOf<K, X> = <<K as Operations>::Operation as family::Located<K, X>>::Position;
/// The kind of tolerance of the Wyckoff position of a vector in floating point of a setting.
type PositionKindOf<K, const N: usize> =
    <<K as Operations>::Operation as family::LocatedWith<K, N>>::Kind;
/// The Wyckoff position of a vector in floating point of a setting.
type PositionWithOf<K, const N: usize> =
    <<K as Operations>::Operation as family::LocatedWith<K, N>>::Position;
/// A Wyckoff position of a setting.
type ListedOf<K> = <<K as Operations>::Operation as family::Listed<K>>::Position;

impl<K: CatalogueKey + Operations> Setting<K> {
    /// The site symmetry of a site, decided by the operations of the setting.
    ///
    /// - **A direction under a point group** ([`PointGroupKey`]): of a lattice direction or a face,
    ///   an edge in the plane ([`Direction`]), decided exactly: the operations W with W·`[uvw]` =
    ///   `[uvw]` (W⁻ᵀ·(hkl) = (hkl) for a face, its face symmetry, ITA 2016 § 3.2.1.2.2, pp.
    ///   722–723), also where another image would not fit, each with the zero translation. Time
    ///   reversal does not change a direction, so in a magnetic point group an operation counts
    ///   with or without it.
    /// - **A point** ([`Point`]) under a point group or a group with translations
    ///   ([`AffineGroupKey`](crate::AffineGroupKey)): the operations that map it onto itself,
    ///   W·x = x for a point group, W·x + w = x modulo the lattice for a group with translations,
    ///   each with the lattice translation that makes it fix the point (the zero vector for a
    ///   point group); for a frieze group modulo ℤa, x in [0, 1), y as it is. An exact point is
    ///   decided exactly; a point in floating point within the tolerance
    ///   [`EPSILON`](crate::EPSILON) ([`site_symmetry_with`](Self::site_symmetry_with)). Under a
    ///   magnetic point group, whose time reversal moves no point, its operations W·x = x, with
    ///   or without time reversal.
    ///
    /// ```
    /// use symcrys::{Hkl, Rational, Uvw, Vector};
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::line_groups::LineGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    /// use symcrys::plane_point_groups::PlanePointGroup;
    ///
    /// let s = PlanePointGroup::_4Mm.standard_setting();
    /// assert_eq!(s.site_symmetry(Uvw([1, 1]))?.multiplicity, 4);
    /// assert!(s.site_symmetry(Hkl([2, 1]))?.is_general);
    /// // The point 1/2,1/2 lies on the mirror line x,x, the origin on every element.
    /// let half = Rational::new(1, 2)?;
    /// assert_eq!(s.site_symmetry(Vector::new([half, half]))?.multiplicity, 4);
    /// assert_eq!(s.site_symmetry(Vector::new([Rational::ZERO; 2]))?.multiplicity, 1);
    ///
    /// let p4mm = PlaneGroup::P4mm.standard_setting();
    /// let third = |n| Rational::new(n, 3);
    /// let site = p4mm.site_symmetry(Vector::new([third(1)?, third(2)?]))?;
    /// // -y,-x maps 1/3,2/3 onto -2/3,-1/3, which the lattice translation (1, 1) brings back.
    /// assert_eq!(site.operations, [0, 7]);
    /// assert_eq!(site.translations[1], Vector::new([1, 1]));
    /// assert_eq!(site.multiplicity, 4);
    ///
    /// let p11m = FriezeGroup::P11m.standard_setting();
    /// // On the mirror line y = 0, but not at y = 1/2: the frieze has no translation along b.
    /// let on = p11m.site_symmetry(Vector::new([half, Rational::ZERO]))?;
    /// assert_eq!((on.operations, on.multiplicity), (vec![0, 1], 1));
    /// assert!(p11m.site_symmetry(Vector::new([Rational::ZERO, half]))?.is_general);
    ///
    /// // The mirror points 0 and 1/2 of the line group pm.
    /// let pm = LineGroup::Pm.standard_setting();
    /// assert_eq!(pm.site_symmetry(Vector::new([half]))?.multiplicity, 1);
    ///
    /// // In 4'/m the point 0,0,1/2 on the fourfold axis is fixed by 1, 2, 4⁺' and 4⁻'.
    /// use symcrys::magnetic_point_groups::MagneticPointGroup;
    /// let s = "4'/m".parse::<MagneticPointGroup>()?.standard_setting();
    /// let site = s.site_symmetry(Vector::new([Rational::ZERO, Rational::ZERO, half]))?;
    /// let primed: Vec<bool> = site
    ///     .operations
    ///     .iter()
    ///     .map(|&k| s.operations()[k].has_time_reversal())
    ///     .collect();
    /// assert_eq!(primed, [false, false, true, true]);
    /// assert_eq!(site.multiplicity, 2);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// For a direction [`Error::ZeroVector`] for the zero vector and [`Error::Overflow`] for a
    /// component `i64::MIN`; for a point [`Error::NotFinite`] for a coordinate in floating point
    /// that is not finite, and [`Error::OutOfRange`] where a coordinate of the point set onto its
    /// symmetry element lies above `f64::MAX` in magnitude.
    pub fn site_symmetry<X: Site>(self, x: X) -> Result<SiteSymmetry<X, K::Operation>>
    where
        K::Operation: family::Sites<K, X>,
    {
        crate::error::named("Setting::site_symmetry", || {
            <K::Operation as family::Sites<K, X>>::site_symmetry_of(self, x)
        })
    }

    /// The orbit of a site, exactly: one entry per left coset g·H of its site symmetry H, in the
    /// order of the operations g, the given site first, each with the operations that map it onto
    /// the entry. Its length is the multiplicity of the [`site_symmetry`](Self::site_symmetry).
    ///
    /// - **A direction under a point group:** the distinct images of a lattice direction or a face
    ///   ([`OrbitEntry`]).
    /// - **A point:** its images W·x under a point group, W·x + w modulo the lattice under a group
    ///   with translations, under a magnetic point group by its operations with or without time
    ///   reversal; a point in floating point is set onto its Wyckoff position first (under a
    ///   magnetic group one of its family group F, [`family_group_map`](Self::family_group_map)),
    ///   as [`site_symmetry`](Self::site_symmetry) sets it, within the tolerance
    ///   [`EPSILON`](crate::EPSILON).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] where an image does not
    /// fit; for a point in floating point [`Error::OutOfRange`] where a coordinate of an image lies
    /// above `f64::MAX` in magnitude.
    pub fn orbit<X: Site>(self, x: X) -> Result<Vec<OrbitEntry<X>>>
    where
        K::Operation: family::Sites<K, X>,
    {
        crate::error::named("Setting::orbit", || {
            <K::Operation as family::Sites<K, X>>::orbit_of(self, x)
        })
    }

    /// The site symmetry of a point in floating point within a
    /// [`Tolerance<Points>`](crate::tolerances::Points), in the basis of the setting, under a point
    /// group, a magnetic point group or a group with translations; a Cartesian direction is a
    /// question of the Cartesian group of a setting
    /// ([`cartesian_group`](Self::cartesian_group)).
    ///
    /// Per coordinate modulo the lattice, for a point group as it is (`docs/conventions.md`,
    /// "Points in floating point"): the point is set onto the most special position within the
    /// tolerance (the smallest multiplicity; under a magnetic group the positions of its family
    /// group F, whose symmetry elements time reversal does not change), of those of equal
    /// multiplicity the nearest, where equally near the one whose point the given one is set onto
    /// is nearer in the Euclidean norm of the lattice coordinates, then the one whose point is
    /// least, compared from the first coordinate; its site symmetry is that of the point there. The
    /// distance to a position decides, not that of an image: a point 0.012 from the mirror line of
    /// `pm` lies on it at the tolerance 0.02, although its image is 0.024 away. The distance to a
    /// fixed set is the largest amount by which a coordinate moves onto it, the least over its
    /// points and lattice translates, the coordinates along which the lattice has no translations
    /// taken as they are; the point is set onto the point of the set at that distance nearest in
    /// the lattice coordinates (onto a point its coordinates, onto a line parallel to an axis the
    /// fixed coordinates with the others kept, onto another line of the plane both coordinates
    /// moved by the same amount), then rounded to the nearest doubles. Every decision is exact for
    /// the numbers given: the point is the binary fraction it is, the fixed sets and their
    /// distances are exact, and each distance is compared with the tolerance exactly. So a point on
    /// an element is found at any tolerance, and the answer of a group with translations is that of
    /// the same point under the operations as a caller's group
    /// ([`AffineGroup::site_symmetry_with`](crate::group::AffineGroup::site_symmetry_with)).
    ///
    /// ```
    /// use symcrys::{Tolerance, Vector};
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let mmm = CrystalClass::Mmm.standard_setting();
    /// // 10⁻⁶ from the twofold axis along z, the line 0,0,z.
    /// let site = mmm.site_symmetry_with(Vector::new([1e-6, 0.0, 0.5]), Tolerance::default())?;
    /// assert_eq!((site.operations.len(), site.multiplicity), (4, 2));
    /// assert_eq!(site.site, Vector::new([0.0, 0.0, 0.5]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::OutOfRange`] where a
    /// coordinate of the point set onto its symmetry element lies above `f64::MAX` in magnitude.
    pub fn site_symmetry_with<const N: usize>(
        self,
        x: Vector<f64, N>,
        tolerance: Tolerance<KindOf<K, N>>,
    ) -> Result<SiteSymmetry<Vector<f64, N>, K::Operation>>
    where
        K::Operation: family::SitesWith<K, N>,
    {
        crate::error::named("Setting::site_symmetry_with", || {
            <K::Operation as family::SitesWith<K, N>>::site_symmetry_with_of(self, x, tolerance)
        })
    }

    /// The orbit of a point in floating point within `tolerance`: of the point set onto its
    /// Wyckoff position (under a magnetic group one of its family group F) within the tolerance as
    /// [`site_symmetry_with`](Self::site_symmetry_with) sets it.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with), and [`Error::OutOfRange`] where a
    /// coordinate of an image lies above `f64::MAX` in magnitude.
    pub fn orbit_with<const N: usize>(
        self,
        x: Vector<f64, N>,
        tolerance: Tolerance<KindOf<K, N>>,
    ) -> Result<Vec<OrbitEntry<Vector<f64, N>>>>
    where
        K::Operation: family::SitesWith<K, N>,
    {
        crate::error::named("Setting::orbit_with", || {
            <K::Operation as family::SitesWith<K, N>>::orbit_with_of(self, x, tolerance)
        })
    }

    /// The Wyckoff position of a point, under a point group, a magnetic point group or a group with
    /// translations: of an exact point the one whose orbit holds the fixed set of its site
    /// symmetry, decided exactly; of a point in floating point the one it lies on within the
    /// tolerance [`EPSILON`](crate::EPSILON), as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it. Of a magnetic point group a
    /// [`MagneticWyckoffPosition`](crate::MagneticWyckoffPosition), that of its family group F with
    /// the site symmetry and the moments of the magnetic group. The faces of a point group are
    /// those of its crystal forms.
    ///
    /// ```
    /// use symcrys::{Rational, Vector};
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::line_groups::LineGroup;
    ///
    /// let pm = LineGroup::Pm.standard_setting();
    /// let b = pm.wyckoff_position(Vector::new([Rational::new(1, 2)?]))?;
    /// assert_eq!((b.letter(), b.site_symmetry_symbol()), ('b', "m"));
    ///
    /// // In m-3m the point 1,1,0 lies on the line x,x,0, the origin is the position o.
    /// let m3m = CrystalClass::MBar3M.standard_setting();
    /// let one = Rational::ONE;
    /// let c = m3m.wyckoff_position(Vector::new([one, one, Rational::ZERO]))?;
    /// assert_eq!((c.letter(), c.site_symmetry_symbol()), ('c', "m.m2"));
    /// let o = m3m.wyckoff_position(Vector::new([Rational::ZERO; 3]))?;
    /// assert_eq!((o.letter(), o.multiplicity()), ('o', 1));
    ///
    /// // In 4/mm'm' the fourfold axis 0,0,z keeps a moment along it, 0,0,w along c.
    /// use symcrys::Matrix;
    /// use symcrys::magnetic_point_groups::MagneticPointGroup;
    /// let s = "4/mm'm'".parse::<MagneticPointGroup>()?.standard_setting();
    /// let a = s.wyckoff_position(Vector::new([Rational::ZERO, Rational::ZERO, one]))?;
    /// assert_eq!((a.letter(), a.site_symmetry_symbol()), ('a', "4m'm'"));
    /// assert_eq!(a.moments()[0], Matrix::new([[0, 0, 0], [0, 0, 0], [0, 0, 1]]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Panics
    ///
    /// Where a site symmetry is that of no position, a fault of the crate.
    pub fn wyckoff_position<X>(self, x: X) -> Result<&'static PositionOf<K, X>>
    where
        K::Operation: family::Located<K, X>,
    {
        crate::error::named("Setting::wyckoff_position", || {
            <K::Operation as family::Located<K, X>>::wyckoff_position_of(self, x)
        })
    }

    /// The Wyckoff position of a point in floating point within `tolerance`: the one it lies on, as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it.
    ///
    /// ```
    /// use symcrys::{Tolerance, Vector};
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let m3m = CrystalClass::MBar3M.standard_setting();
    /// let position = m3m.wyckoff_position_with(Vector::new([1.0, 1.0, 1e-6]), Tolerance::default())?;
    /// assert_eq!(position.letter(), 'c'); // x,x,0, m.m2
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with).
    ///
    /// # Panics
    ///
    /// Where a site symmetry is that of no position, a fault of the crate.
    pub fn wyckoff_position_with<const N: usize>(
        self,
        x: Vector<f64, N>,
        tolerance: Tolerance<PositionKindOf<K, N>>,
    ) -> Result<&'static PositionWithOf<K, N>>
    where
        K::Operation: family::LocatedWith<K, N>,
    {
        crate::error::named("Setting::wyckoff_position_with", || {
            <K::Operation as family::LocatedWith<K, N>>::wyckoff_position_with_of(
                self, x, tolerance,
            )
        })
    }

    /// The Wyckoff positions, positions of points ([`WyckoffPosition`](crate::WyckoffPosition);
    /// of a magnetic point group [`MagneticWyckoffPosition`](crate::MagneticWyckoffPosition)),
    /// the general position first, then by descending letter; each with its multiplicity,
    /// oriented site-symmetry symbol, coordinates (of a group with translations those of the
    /// (0,…,0)+ set) and the operations that fix its first coordinates. Computed from the
    /// operations of the group by one rule for every rank of lattice (`docs/conventions.md`,
    /// "Wyckoff positions").
    ///
    /// - **A point group without time reversal:** of a crystal class as ITA 2016 Table 3.2.3.2
    ///   (pp. 745–769) prints them, of a plane point group as Table 3.2.3.1 (pp. 742–744) prints
    ///   them, of a point group of one dimension by the same rule; the origin last as the position
    ///   `o` where it is the only fixed point of the group. A setting ITA does not print (`mm2`
    ///   settings 2 and 3, monoclinic unique axis a) has the positions of the setting it is derived
    ///   from carried into its frame, each with the letter it has there. The first face of each is
    ///   that of its basic crystal form.
    /// - **A magnetic point group:** those of its family group F, in their order, with the site
    ///   symmetry of the magnetic group, its oriented symbol primed where an operation carries time
    ///   reversal (`1'` appended for a grey site-symmetry group), and the magnetic moment allowed
    ///   at each coordinate ([`MagneticWyckoffPosition`](crate::MagneticWyckoffPosition)).
    /// - **A group with translations:** of a plane group as ITA 2016 Chapter 2.2 (pp. 176–192)
    ///   prints them under "Positions", of a frieze group as ITC Vol. E Part 2 (pp. 32–38) prints
    ///   them, of a line group the mirror points and the general position.
    ///
    /// ```
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    /// use symcrys::plane_point_groups::PlanePointGroup;
    ///
    /// let positions = PlanePointGroup::_4Mm.standard_setting().wyckoff_positions();
    /// let b = &positions[1];
    /// assert_eq!((b.letter(), b.multiplicity(), b.site_symmetry_symbol()), ('b', 4, "..m"));
    /// assert_eq!(b.coordinates()[0].to_string(), "x,x");
    /// assert_eq!(positions.last().map(|o| o.letter()), Some('o'));
    ///
    /// let c = &PlaneGroup::P4gm.standard_setting().wyckoff_positions()[1];
    /// assert_eq!((c.letter(), c.multiplicity(), c.site_symmetry_symbol()), ('c', 4, "..m"));
    /// assert_eq!(c.coordinates()[0].to_string(), "x,x+1/2");
    ///
    /// let b = &FriezeGroup::P2mg.standard_setting().wyckoff_positions()[1];
    /// assert_eq!((b.letter(), b.multiplicity(), b.site_symmetry_symbol()), ('b', 2, ".m."));
    /// assert_eq!(b.coordinates()[1].to_string(), "3/4,-y");
    /// ```
    #[must_use]
    pub fn wyckoff_positions(self) -> &'static [ListedOf<K>]
    where
        K::Operation: family::Listed<K>,
    {
        <K::Operation as family::Listed<K>>::wyckoff_positions_of(self)
    }
}

impl<const N: usize> PointGroupMap<N> {
    /// The site symmetry of a lattice direction or a face (an edge in the plane) in the group with
    /// translations, decided by its point group exactly: the operations W with W·`[uvw]` = `[uvw]`
    /// (W⁻ᵀ·(hkl) = (hkl) for a face), with indices into [`operations`](Self::operations); the
    /// operations of the group that fix it are their cosets ([`coset`](Self::coset)).
    ///
    /// ```
    /// use symcrys::Hkl;
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// // p4mm: the edge (10) is mapped onto itself by the reflection x,ȳ, whose mirror line along a
    /// // holds its normal.
    /// let map = PlaneGroup::P4mm.standard_setting().point_group_map();
    /// let site = map.site_symmetry(Hkl([1, 0]))?;
    /// assert_eq!((site.operations.len(), site.multiplicity), (2, 4));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for the zero vector; [`Error::Overflow`] for a component `i64::MIN`.
    pub fn site_symmetry<D: Direction<N>>(
        &self,
        direction: D,
    ) -> Result<SiteSymmetry<D, PointOp<N>>> {
        crate::error::named("PointGroupMap::site_symmetry", || {
            site_symmetry(self.operations(), direction)
        })
    }

    /// The orbit of a lattice direction or a face (an edge in the plane) in the group with
    /// translations, by its point group exactly: the distinct images in the order the operations
    /// of the point group reach them, the given one first, each with the operations that map the
    /// given one onto it, indices into [`operations`](Self::operations). Its length is the
    /// multiplicity of the [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] where an image does not
    /// fit.
    pub fn orbit<D: Direction<N>>(&self, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        crate::error::named("PointGroupMap::orbit", || {
            orbit(self.operations(), direction)
        })
    }
}

#[cfg(test)]
mod tests;

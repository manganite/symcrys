//! Site symmetry and orbits of what a group acts on ([`Site`]): of the directions a point group
//! acts on, lattice directions `[uvw]` and faces (hkl), decided exactly in integers; of points
//! ([`points`]); of Cartesian directions ([`crate::cartesian`]). One result type per question,
//! [`SiteSymmetry<X>`] and [`OrbitEntry<X>`], generic over the site; and the one method per
//! question of a setting of every family, dispatched by the operations of the family and the kind
//! of site, a direction or a point ([`family`]).

use crate::analysis::Identified;
use crate::analysis::identification::identified_group;
use crate::analysis::orbits::caller::fixes_every_point;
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

/// What a group acts on: a lattice direction [`Uvw`], a face [`Hkl`], or a point given by its
/// coordinates.
///
/// Site symmetry and orbits are asked of it. A point is exact, a [`Vector<Rational, N>`](Vector),
/// or in floating point, a [`Vector<f64, N>`](Vector), which is also a direction in Cartesian
/// coordinates where a [`CartesianGroup`](crate::CartesianGroup) is asked. The trait is sealed:
/// these types alone have it.
pub trait Site: sealed::Site {
    /// A lattice translation of the dimension of the site, a [`Vector<i64, N>`].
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

/// A lattice direction or a face, [`Uvw`] or [`Hkl`]; in the plane a direction `[uv]` or an edge
/// (hk).
///
/// Its indices are not reduced, nor are those of its images: `[220]` is not `[110]`. The trait is
/// sealed: these types alone have it.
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

/// The site symmetry of a direction, a face or a point under a group: which operations leave it
/// unchanged, the group they form, and the number of equivalent sites.
///
/// Given by [`Setting::site_symmetry`], [`PointGroupMap::site_symmetry`],
/// [`AffineGroup::site_symmetry`](crate::AffineGroup::site_symmetry) and
/// [`CartesianGroup::site_symmetry`](crate::CartesianGroup::site_symmetry). `X` is the type of the
/// site and `O` that of the operations of the group: [`PointOp`], [`AffineOp`](crate::AffineOp) or
/// [`CartesianOp`](crate::CartesianOp).
// Time reversal moves neither a direction nor a point: the site symmetry of a point under a
// magnetic group holds its own operations that fix the point, primed or not, decided on them with
// the symmetry elements of its family group F, which time reversal does not change.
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
    /// The site itself: a direction or a face as it was given, a point in a group with translations
    /// as its translate in the cell, with coordinates along the lattice in [0, 1).
    ///
    /// A point in floating point is the one moved onto the symmetry element it lies on within the
    /// tolerance; a direction in Cartesian coordinates is moved alike, and a unit vector.
    // The point set onto its element is exact, then each coordinate correctly rounded: one below
    // the subnormal range becomes zero, and a periodic one that rounds to 1 is written 0, with the
    // translations of that representative.
    pub site: X,
    /// The operations that leave the site unchanged: their indices, counted from 0 and ascending.
    ///
    /// They count in the list of the operations of the group asked: [`Setting::operations`],
    /// [`PointGroupMap::operations`],
    /// [`AffineGroup::reduced_operations`](crate::AffineGroup::reduced_operations) or
    /// [`CartesianGroup::exact_operations`](crate::CartesianGroup::exact_operations).
    pub operations: Vec<usize>,
    /// The site-symmetry group: the operations that leave the site unchanged, in the order of
    /// [`operations`](Self#structfield.operations).
    ///
    /// In a group with translations each is taken with the lattice translation that brings the
    /// point back ([`translations`](Self#structfield.translations)), so that it leaves the point
    /// itself unchanged, not only modulo the lattice.
    pub group: Vec<O>,
    /// For each operation, in the same order, the lattice translation that brings the image of the
    /// point back onto it: t with W·x + w + t = x.
    ///
    /// It is zero for a direction or a face, and in a point group.
    pub translations: Vec<X::Translation>,
    /// The number of equivalent sites, the length of the orbit: the order of the group divided by
    /// that of the site symmetry.
    ///
    /// In a group with translations it counts the points in one cell, in a frieze group those in
    /// one period a.
    pub multiplicity: usize,
    /// Whether the site is in general position: only the identity leaves it unchanged, in a grey
    /// group also the identity combined with time reversal, 1′.
    pub is_general: bool,
}

impl<const N: usize, X: Site<Translation = Vector<i64, N>>, T, W> SiteSymmetry<X, SymOp<N, T, W>>
where
    T: TimeReversal,
    W: TranslationPart<N>,
{
    /// The site symmetry of a point of a group of `order` operations, modulo its lattice, whose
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
    ) -> Result<Self> {
        let group = operations
            .iter()
            .zip(&translations)
            .map(|(&i, t)| elements[i].translated(t))
            .collect::<Result<_>>()?;
        Ok(Self {
            site,
            multiplicity: order / operations.len().max(1),
            is_general: operations.iter().all(|&i| fixes_every_point(&elements[i])),
            operations,
            group,
            translations,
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
    /// The point group of the site symmetry, identified, with the change of basis from its standard
    /// setting.
    ///
    /// That of a face is the point group of the surface with this face, and its tensors are those
    /// of the surface; in a magnetic crystal it is a magnetic point group: `m'm'2` for the surface
    /// (001) of `m'm'm`. That of a point in a group with translations is the group of the linear
    /// parts, which acts about the point.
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
    /// [`Error::Overflow`] where an entry of the change does not fit, which needs a caller's group
    /// with large matrices. [`Error::NotGroup`] or [`Error::OrderExceeded`] for a value whose
    /// fields were set by hand to operations that form no group.
    ///
    /// # Panics
    ///
    /// Never: the linear part of every operation is unimodular, as its constructor checks.
    // For the positions about the site, the change (P, −P·x), with x the point, carries the
    // operations of the standard setting as affine operations (W, 0) onto those of the group
    // (ITA 2016 § 1.5.2, p. 84); the linear parts are the image of the homomorphism (W, w) ↦ W
    // (§ 1.3.3.1, p. 28). For a point in floating point x is the exact point set onto its element,
    // of which `site` holds the rounded coordinates.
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

/// One member of the orbit of a direction, a face or a point: an image of it, and the operations
/// that map it there.
///
/// Given by [`Setting::orbit`], [`PointGroupMap::orbit`],
/// [`AffineGroup::orbit`](crate::AffineGroup::orbit) and
/// [`CartesianGroup::orbit`](crate::CartesianGroup::orbit). `X` is the type of the site.
// The operations are a left coset g·H of the site symmetry H of the given site.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct OrbitEntry<X> {
    /// The image: of a direction or a face with its indices not reduced, of a point in a group with
    /// translations its translate in the cell, with coordinates along the lattice in [0, 1).
    // In floating point the image of the point set onto its element, exact, then each coordinate
    // correctly rounded: one below the subnormal range becomes zero, and one that rounds to 1 is
    // written 0.
    pub image: X,
    /// The operations that map the given site onto the image: their indices, counted from 0 and
    /// ascending, in the same list as [`SiteSymmetry::operations`].
    pub operations: Vec<usize>,
}

const OPERATION: &str = "site symmetry and orbit";

/// The direction or face, refused where it is zero or has an index of −2⁶³.
pub(super) fn checked<const N: usize, D: Direction<N>>(direction: D) -> Result<D> {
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

    /// The families of point groups, whose settings have the Wyckoff position of a direction.
    pub trait Directed<K: CatalogueKey>: Listed<K> {
        /// The Wyckoff position of the directions whose site symmetry consists of the operations
        /// of these indices.
        fn position_of_site_symmetry(
            setting: Setting<K>,
            operations: &[usize],
        ) -> Result<&'static Self::Position>;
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
    /// The site symmetry of a direction, a face or a point: the operations of the group that leave
    /// it unchanged.
    ///
    /// - **A lattice direction or a face,** [`Uvw`] or [`Hkl`] (an edge in the plane), is asked of
    ///   a point group; for a group with translations, [`PointGroupMap`] answers it. A direction
    ///   counts with its sense: the reflection normal to `[001]` maps it onto `[00-1]`, and does
    ///   not belong to its site symmetry.
    /// - **A point** is given by its coordinates in the basis of the setting. In a group with
    ///   translations an operation belongs to its site symmetry where it maps the point onto itself
    ///   or onto a lattice translate; in a frieze group these are the translates along a. Exact
    ///   coordinates, a [`Vector<Rational, N>`](crate::Vector), are decided exactly.
    ///
    /// A point in floating point is first moved onto the most special position within a tolerance:
    /// a rotation point rather than a mirror line through it, and of equally special positions the
    /// nearest. The tolerance, here 10⁻⁵ ([`EPSILON`](crate::EPSILON)), bounds the difference of
    /// each coordinate; [`site_symmetry_with`](Self::site_symmetry_with) takes another. A
    /// coordinate rounded to four places, 0.3333 for 1/3, needs a tolerance of 10⁻⁴.
    ///
    /// Time reversal moves neither a direction nor a point, so that an operation of a magnetic
    /// point group counts with or without it.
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
    /// [`Error::ZeroVector`] for a direction that is the zero vector; [`Error::NotFinite`] for a
    /// coordinate that is not finite; [`Error::Overflow`] for an index of −2⁶³;
    /// [`Error::OutOfRange`] where a coordinate of the point moved onto its position is beyond the
    /// range of `f64`.
    pub fn site_symmetry<X: Site>(self, x: X) -> Result<SiteSymmetry<X, K::Operation>>
    where
        K::Operation: family::Sites<K, X>,
    {
        crate::error::named("Setting::site_symmetry", || {
            <K::Operation as family::Sites<K, X>>::site_symmetry_of(self, x)
        })
    }

    /// The orbit of a direction, a face or a point: all that the group makes of it, each once.
    ///
    /// The given one comes first, the others in the order in which [`operations`](Self::operations)
    /// reach them; each entry holds the operations that map the given one onto it. The faces of a
    /// crystal form are the orbit of one of them. The number of entries is the
    /// [`SiteSymmetry::multiplicity`] of the site symmetry. In a group with translations the orbit
    /// of a point holds its images in one cell, with coordinates along the lattice in [0, 1).
    ///
    /// The site is passed as to [`site_symmetry`](Self::site_symmetry), and a point in floating
    /// point is first moved as there ([`orbit_with`](Self::orbit_with) takes a tolerance).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] or [`Error::OutOfRange`]
    /// for an image that does not fit.
    pub fn orbit<X: Site>(self, x: X) -> Result<Vec<OrbitEntry<X>>>
    where
        K::Operation: family::Sites<K, X>,
    {
        crate::error::named("Setting::orbit", || {
            <K::Operation as family::Sites<K, X>>::orbit_of(self, x)
        })
    }

    /// The site symmetry of a point in floating point within a tolerance.
    ///
    /// The point is moved onto the most special position within `tolerance`: a rotation point
    /// rather than a mirror line through it, and of equally special positions the nearest. The
    /// tolerance bounds the difference of each coordinate in the basis of the setting; coordinates
    /// along lattice translations are compared modulo 1. It is the distance to the position that
    /// counts, not that to an image: a point 0.012 from the mirror point 0 of the line group `pm`
    /// lies on it at the tolerance 0.02, although its image is 0.024 away. A coordinate rounded to
    /// four places, 0.3333 for 1/3, needs a tolerance of 10⁻⁴. A Cartesian direction is asked of
    /// [`cartesian_group`](Self::cartesian_group).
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
    /// coordinate of the point moved onto its position is beyond the range of `f64`.
    // Of equally near positions of equal multiplicity the one whose nearest point is nearer in the
    // Euclidean norm of the lattice coordinates, then the one whose point is least
    // (`docs/process/conventions.md`, "Points in floating point"). Every decision is exact for the
    // numbers given.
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

    /// The orbit of a point in floating point, first moved onto the most special position within
    /// `tolerance`, as [`site_symmetry_with`](Self::site_symmetry_with) moves it.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry_with`](Self::site_symmetry_with), and [`Error::OutOfRange`] for an image
    /// beyond the range of `f64`.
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

    /// The Wyckoff position to which a point belongs.
    ///
    /// The point is passed as to [`site_symmetry`](Self::site_symmetry): exact, or in floating
    /// point, then the most special position within 10⁻⁵ ([`EPSILON`](crate::EPSILON))
    /// ([`wyckoff_position_with`](Self::wyckoff_position_with) takes another tolerance). Of a
    /// magnetic point group it is a [`MagneticWyckoffPosition`](crate::MagneticWyckoffPosition).
    /// The position of a face is that of its crystal form ([`crystal_form`](Self::crystal_form)).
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
    /// As [`site_symmetry`](Self::site_symmetry) for a point.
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

    /// The Wyckoff position to which a point in floating point belongs, the most special one within
    /// `tolerance`, as [`site_symmetry_with`](Self::site_symmetry_with) decides it.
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

    /// The Wyckoff positions of the group: the general position first, then the special ones by
    /// descending letter.
    ///
    /// A point group has positions too, such as the points on its axes and mirror planes. The
    /// origin is a position of its own, the last, with the letter `o`, where it is the only point
    /// that every operation leaves unchanged; in a polar group such as `4mm` it lies on the axis,
    /// the position `a`. A magnetic point group has the positions of its family group, each a
    /// [`MagneticWyckoffPosition`](crate::MagneticWyckoffPosition) with the magnetic site symmetry
    /// and the magnetic moment allowed there.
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
    /// The site symmetry of a lattice direction or a face (an edge in the plane) in a group with
    /// translations: the operations of its point group that leave it unchanged.
    ///
    /// Their indices count in [`operations`](Self::operations); the operations of the group itself
    /// that leave the direction unchanged are those of the [`coset`](Self::coset) of each. A
    /// direction counts with its sense: `[001]` is not `[00-1]`.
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
    /// [`Error::ZeroVector`] for the zero vector; [`Error::Overflow`] for an index of −2⁶³.
    pub fn site_symmetry<D: Direction<N>>(
        &self,
        direction: D,
    ) -> Result<SiteSymmetry<D, PointOp<N>>> {
        crate::error::named("PointGroupMap::site_symmetry", || {
            site_symmetry(self.operations(), direction)
        })
    }

    /// The orbit of a lattice direction or a face (an edge in the plane) under the point group: all
    /// that the point group makes of it, each with the operations that carry it there.
    ///
    /// They stand in the order in which [`operations`](Self::operations) first reach them, so that
    /// the direction given is the first where the identity is the first operation.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] for an image that does
    /// not fit.
    pub fn orbit<D: Direction<N>>(&self, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        crate::error::named("PointGroupMap::orbit", || {
            orbit(self.operations(), direction)
        })
    }
}

#[cfg(test)]
mod tests;

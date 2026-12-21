//! What the families of groups with translations share, in every dimension: the key of such a
//! family ([`AffineGroupKey`]), the operations, generators and point group of a setting, and the
//! construction of a group from its lattice of translations, its centring translations and its
//! selected generators (W, w), the data of its family.

use super::point_group::{PointGroupKey, same_set, setting_of_operations, with_centre};
use super::{CatalogueKey, CoordinateSystems, Setting};
use crate::analysis::wyckoff::{Conventions, WyckoffPosition};
use crate::analysis::{AffineOperationDescription, AsymmetricUnit, SymmetryElement};
use crate::basis::CoordinateChange;
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group, Law, PointGroupMap};
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};
use std::sync::OnceLock;

pub(crate) mod sealed {
    use super::Setting;
    use crate::catalogue::PointGroupKey;
    use crate::catalogue::sealed::Operations;

    /// What a family of groups with translations holds beyond its operations.
    pub trait Affine: Operations {
        /// The family of the point groups of its groups.
        type PointGroup: PointGroupKey;

        /// What the catalogue derives for a setting: its generators, group, point-group map and
        /// the descriptions of its operations.
        fn affine_of(setting: Setting<Self>) -> &'static <Self::Operation as Operation>::Affine
        where
            Self::Operation: Operation;

        /// The asymmetric unit of a setting, from the inequalities the family prints.
        fn asymmetric_unit_of(
            setting: Setting<Self>,
        ) -> <Self::Operation as Operation>::AsymmetricUnit
        where
            Self::Operation: Operation;

        /// What the family decides of the Wyckoff positions of a setting.
        fn wyckoff_conventions(
            setting: Setting<Self>,
        ) -> <Self::Operation as Operation>::Conventions
        where
            Self::Operation: Operation;
    }

    /// What an operation of a group with translations brings along: what the catalogue derives
    /// for a setting, of the dimension of the operation.
    pub trait Operation {
        /// What the catalogue derives for a setting, of the dimension of the operation.
        type Affine: 'static;
        /// What a family decides of the Wyckoff positions of a setting, of the dimension of the
        /// operation.
        type Conventions;
        /// The asymmetric unit of a setting, of the dimension of the operation.
        type AsymmetricUnit;
    }
}

impl<const N: usize> sealed::Operation for AffineOp<N> {
    type Affine = AffineSetting<N>;
    type Conventions = Conventions<N>;
    type AsymmetricUnit = AsymmetricUnit<N>;
}

/// The key of a family of groups with translations: the plane groups, the frieze groups and the
/// line groups. Each family has its dimension, which its operations carry: the operations of a
/// [`PlaneGroup`](crate::plane_groups::PlaneGroup) and of a
/// [`FriezeGroup`](crate::frieze_groups::FriezeGroup) are [`AffineOp<2>`](crate::AffineOp), those
/// of a [`LineGroup`](crate::line_groups::LineGroup) `AffineOp<1>`; and the family of its point
/// groups, the [`PlanePointGroup`](crate::plane_point_groups::PlanePointGroup) for the first two,
/// the [`LinePointGroup`](crate::line_point_groups::LinePointGroup) for the line groups.
///
/// The trait is sealed: the families are those of the crate.
pub trait AffineGroupKey: CatalogueKey + sealed::Affine {}

impl<K: AffineGroupKey> Setting<K> {
    /// The point group and the map of the [`operations`](Self::operations) onto it, (W, w) ↦ W:
    /// its operations are those of the setting of the point group
    /// ([`point_group`](Self::point_group)), in their order.
    #[must_use]
    pub fn point_group_map<const N: usize>(self) -> &'static PointGroupMap<N>
    where
        K: AffineGroupKey<Operation = AffineOp<N>>,
    {
        &<K as sealed::Affine>::affine_of(self).point_group_map
    }

    /// The point group and its setting: the setting of the point group whose operations are the
    /// linear parts of the operations, those of the [`point_group_map`](Self::point_group_map) in
    /// their order (`3m` in setting 2, `31m`, for `p31m`; `4mm` for `p4gm`; for the frieze groups
    /// the group ITC Vol. E names in the headline, Table 1.2.1.3, p. 6: `p1m1` has the setting `m`
    /// of ITA, with the reflection −x, y, `p11m` and `p11g` the setting `11m`, with the reflection
    /// x, −y, pp. 34–36).
    ///
    /// It is a [`Setting`], not the [`Identified`](crate::Identified) that
    /// [`AffineGroup::point_group`](crate::AffineGroup::point_group) and
    /// [`SiteSymmetry::point_group`](crate::SiteSymmetry::point_group) give of operations of a
    /// caller, since the linear parts of a setting of the catalogue are a setting of the
    /// catalogue, found by a lookup among the settings of the family, whose operations are those
    /// of the map in their order, so that the change from it is the identity, the correspondence
    /// the order of the map, and nothing a caller passes can fail.
    ///
    /// # Panics
    ///
    /// Where the linear parts are no setting of a point group of the family, a fault of the
    /// crate's data.
    pub fn point_group<const N: usize>(self) -> Setting<K::PointGroup>
    where
        K: AffineGroupKey<Operation = AffineOp<N>>,
        K::PointGroup: PointGroupKey<Operation = PointOp<N>>,
    {
        setting_of_operations(self.point_group_map().operations()).expect(
            "the linear parts of a group with translations of the catalogue are a point group of \
             its family in a setting",
        )
    }
}

/// A group with translations has the conventional coordinate system of its point group, whose
/// operations are its linear parts: the point group first (GUIDE.md §4).
impl<K, const N: usize> CoordinateSystems for K
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
    K::PointGroup: CoordinateSystems + PointGroupKey<Operation = PointOp<N>>,
{
    type CoordinateSystem = <K::PointGroup as CoordinateSystems>::CoordinateSystem;

    fn coordinate_system_of(setting: Setting<Self>) -> Self::CoordinateSystem {
        setting.point_group().coordinate_system()
    }
}

/// The operations of the catalogue have small entries.
const DATA: &str = "the operations of a group of the catalogue have small entries";

/// The generators of a setting of a group with translations, the group they generate, its
/// centring translations, its map onto its point group and, on first use, the descriptions of its
/// operations, its symmetry elements, its Wyckoff positions and its asymmetric unit. Declared
/// `pub` for the sealed trait that hands it out; it has no public path.
#[derive(Debug)]
pub struct AffineSetting<const N: usize> {
    /// The centring translations as operations (I, t), then the selected generators.
    pub(crate) generators: Box<[AffineOp<N>]>,
    /// The operations modulo the lattice: the general position, in ITA's order, then for each
    /// centring translation, in its order, the general position shifted by it.
    pub(crate) group: Group<AffineLaw<N, NonMagnetic>>,
    /// The centring translations besides the zero vector.
    pub(crate) centring: Box<[Vector<Rational, N>]>,
    /// The point group and the map of the operations onto it.
    pub(crate) point_group_map: PointGroupMap<N>,
    /// The change from the standard setting: the identity, since a group with translations of the
    /// catalogue has one setting, its standard (`docs/conventions.md`, "Settings").
    pub(crate) change: CoordinateChange<N>,
    /// The descriptions of the operations, computed on first use.
    pub(crate) descriptions: OnceLock<Box<[AffineOperationDescription<N>]>>,
    /// The symmetry elements, computed on first use.
    pub(crate) elements: OnceLock<Box<[SymmetryElement<N>]>>,
    /// The Wyckoff positions, computed on first use.
    pub(crate) positions: OnceLock<Box<[WyckoffPosition<N>]>>,
    /// The asymmetric unit, computed on first use.
    pub(crate) asymmetric_unit: OnceLock<AsymmetricUnit<N>>,
}

impl<const N: usize> AffineSetting<N> {
    /// The group of the selected generators modulo `lattice`, with the copies of its general
    /// position shifted by each centring translation, of at most `bound` operations: the general
    /// position in the order of ITA's rule (ITA 2016 § 1.4.3, p. 60), then the copies, as ITA
    /// prints the sets "t +" of a centred group (for the plane groups ITA 2016 Chapter 2.2,
    /// pp. 176–192).
    ///
    /// # Panics
    ///
    /// Where the generators and centring translations generate no group of that bound modulo the
    /// lattice, a fault of the crate's data.
    pub(crate) fn generated(
        lattice: TranslationLattice<N>,
        centring: &[Vector<Rational, N>],
        selected: &[AffineOp<N>],
        bound: usize,
    ) -> Self {
        let law = AffineLaw::new(lattice);
        let general = Group::from_generators(law.clone(), selected, bound).expect(
            "the selected generators of a group of the catalogue generate it modulo its lattice",
        );
        if centring.is_empty() {
            // The group generated keeps the indices of its generators.
            return Self {
                generators: selected.into(),
                point_group_map: PointGroupMap::of(general.elements()),
                change: CoordinateChange::identity(),
                group: general,
                centring: Box::new([]),
                descriptions: OnceLock::new(),
                elements: OnceLock::new(),
                positions: OnceLock::new(),
                asymmetric_unit: OnceLock::new(),
            };
        }
        let shifts: Vec<_> = centring
            .iter()
            .map(|&t| AffineOp::new(Matrix::identity(), t, NonMagnetic).expect(DATA))
            .collect();
        let mut elements = general.elements().to_vec();
        for shift in &shifts {
            for op in general.elements() {
                elements.push(law.canonical(&shift.compose(op).expect(DATA)).expect(DATA));
            }
        }
        let group = Group::from_elements(law, &elements, bound)
            .expect("the general position with its centred copies is a group modulo the lattice");
        Self {
            generators: shifts.into_iter().chain(selected.iter().copied()).collect(),
            point_group_map: PointGroupMap::of(group.elements()),
            change: CoordinateChange::identity(),
            group,
            centring: centring.into(),
            descriptions: OnceLock::new(),
            elements: OnceLock::new(),
            positions: OnceLock::new(),
            asymmetric_unit: OnceLock::new(),
        }
    }
}

impl<K: AffineGroupKey> Setting<K> {
    /// The centring translations besides the zero vector.
    pub(crate) fn centring<const N: usize>(self) -> &'static [Vector<Rational, N>]
    where
        K: AffineGroupKey<Operation = AffineOp<N>>,
    {
        &<K as sealed::Affine>::affine_of(self).centring
    }

    /// Whether the group is symmorphic in this setting: with each operation (W, w) it holds
    /// (W, 0), so that the site symmetry of the origin is its point group. The elements of the
    /// group have their translations reduced modulo the lattice, so that (W, 0) is the element
    /// with the linear part W and the translation zero.
    pub(crate) fn is_symmorphic<const N: usize>(self) -> bool
    where
        K: AffineGroupKey<Operation = AffineOp<N>>,
    {
        let affine = <K as sealed::Affine>::affine_of(self);
        let elements = affine.group.elements();
        affine.point_group_map.operations().iter().all(|w| {
            elements
                .iter()
                .any(|e| e.linear_part() == w.linear_part() && e.translation_part().is_zero())
        })
    }
}

/// The Patterson symmetry of a group of a family with translations: the symmorphic group of the
/// family with the same centring translations whose linear parts are those of the point group of
/// the group with −I added, its Laue class in the same orientation (ITA 2016 § 2.1.3.5, p. 152;
/// ITC Vol. E § 1.2.5, p. 8).
///
/// # Panics
///
/// Where not exactly one group of the family is such a group, a fault of the crate's data.
pub(crate) fn patterson_symmetry<K, const N: usize>(key: K) -> K
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
{
    let setting = Setting { key, number: 1 };
    let linear: Vec<Matrix<i64, N>> = setting
        .point_group_map()
        .operations()
        .iter()
        .map(|op| *op.linear_part())
        .collect();
    let laue = with_centre(&linear);
    // Of the groups of the lattice whose linear parts are the Laue class, exactly one is
    // symmorphic, whatever the order of the catalogue.
    let candidates: Vec<K> = K::ALL
        .iter()
        .copied()
        .filter(|g| {
            let s = Setting { key: *g, number: 1 };
            s.centring() == setting.centring()
                && s.is_symmorphic()
                && same_set(
                    s.point_group_map()
                        .operations()
                        .iter()
                        .map(PointOp::linear_part),
                    &laue,
                )
        })
        .collect();
    match candidates[..] {
        [patterson] => patterson,
        _ => {
            unreachable!("one symmorphic group of each Laue class and lattice, not {candidates:?}")
        }
    }
}

pub(crate) mod family {
    use super::AffineGroupKey;
    use crate::catalogue::point_group::family::PointGroups;
    use crate::op::AffineOp;

    /// The family of groups of the catalogue in N dimensions whose lattice of translations has
    /// the full rank N: the space groups of the dimension, the line groups in one and the plane
    /// groups in two.
    pub trait SpaceGroups<const N: usize>: PointGroups<N> {
        /// The key of the family.
        type Key: AffineGroupKey<Operation = AffineOp<N>, PointGroup = <Self as PointGroups<N>>::Key>;
    }
}

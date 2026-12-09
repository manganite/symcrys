//! The 17 plane groups and the 10 plane point groups: their settings, their operations from ITA's
//! selected generators, and the properties those operations decide; the asymmetric unit of each
//! plane group as convention data; and the four crystal systems of the plane with the
//! restrictions on their cells, from their holohedries.
//!
//! A plane group is a group modulo the lattice ℤ² of the integer translations: one operation per
//! coset, its translation in [0, 1). A plane point group in a setting is generated from the linear
//! parts of ITA's selected generators of a symmorphic plane group with a primitive lattice, so that
//! it is the group of the linear parts of that plane group, and the point group of a plane group
//! is the set of its linear parts; its settings follow those plane groups in ITA's order (`3m`:
//! `p3m1`, then `p31m`). The setting `11m` of `m`, with the reflection x, −y, is that of the frieze
//! groups `p11m` and `p11g`; no plane group has it.

#![allow(clippy::used_underscore_items)]

mod cartesian;
mod data;
mod descriptions;
mod forms;
mod positions;
mod symbols;

use super::affine_group::{self, AffineGroupKey, AffineSetting};
use super::point_group::{
    self, PointGroupKey, PointSetting, Properties, Requirement, same_set, with_centre,
};
use super::{Cache, CatalogueKey, Setting, sealed, select};
use crate::analysis::wyckoff::{Conventions, Letters, SetOrder, Symbol};
use crate::analysis::{AsymmetricUnit, Inequality};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group, PointLaw};
use crate::lattice::PlaneBravaisLattice;
use crate::math::{Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};
use crate::tolerances::{PLANE_GROUP_ORDER, PLANE_POINT_GROUP_ORDER};

/// A plane group: one of the 17 two-dimensional space groups, in ITA's order (ITA 2016 Chapter
/// 2.2, pp. 176–192; plane group n is at index n − 1).
///
/// A variant is named after the short Hermann–Mauguin symbol of the group, its lattice letter upper
/// case (`P2mg` for `p2mg`), as the keys of the crystal classes are named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum PlaneGroup {
    /// `p1`
    P1,
    /// `p2`
    P2,
    /// `pm`
    Pm,
    /// `pg`
    Pg,
    /// `cm`
    Cm,
    /// `p2mm`
    P2mm,
    /// `p2mg`
    P2mg,
    /// `p2gg`
    P2gg,
    /// `c2mm`
    C2mm,
    /// `p4`
    P4,
    /// `p4mm`
    P4mm,
    /// `p4gm`
    P4gm,
    /// `p3`
    P3,
    /// `p3m1`
    P3m1,
    /// `p31m`
    P31m,
    /// `p6`
    P6,
    /// `p6mm`
    P6mm,
}

impl sealed::Key for PlaneGroup {}

impl sealed::Operations for PlaneGroup {
    type Operation = AffineOp<2>;

    fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        setting.entry().affine.group.elements()
    }

    fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        &setting.entry().affine.generators
    }

    fn settings_of(key: Self) -> &'static [Setting<Self>] {
        key.settings()
    }
}

impl affine_group::sealed::Affine for PlaneGroup {
    type PointGroup = PlanePointGroup;

    fn affine_of(setting: Setting<Self>) -> &'static AffineSetting<2> {
        &setting.entry().affine
    }

    fn asymmetric_unit_of(setting: Setting<Self>) -> AsymmetricUnit<2> {
        AsymmetricUnit::new(inequalities(setting.asymmetric_unit_bounds())).in_boundary_order()
    }

    fn wyckoff_conventions(
        setting: Setting<Self>,
    ) -> <Self::Operation as affine_group::sealed::Operation>::Conventions {
        Conventions {
            symbol: Symbol::Oriented {
                rotation_point: true,
                directions: setting.key().crystal_system().symmetry_directions(),
                set_order: SetOrder::Kind,
            },
            first: positions::FIRST_POINTS
                .iter()
                .find(|(group, _)| *group == setting.key())
                .map_or_else(Vec::new, |(_, points)| points.to_vec()),
            letters: Letters::Rule,
        }
    }
}

impl AffineGroupKey for PlaneGroup {}

impl CatalogueKey for PlaneGroup {
    const ALL: &'static [Self] = &[
        Self::P1,
        Self::P2,
        Self::Pm,
        Self::Pg,
        Self::Cm,
        Self::P2mm,
        Self::P2mg,
        Self::P2gg,
        Self::C2mm,
        Self::P4,
        Self::P4mm,
        Self::P4gm,
        Self::P3,
        Self::P3m1,
        Self::P31m,
        Self::P6,
        Self::P6mm,
    ];

    fn ordinal(self) -> usize {
        self as usize
    }
}

/// A plane point group: one of the 10 two-dimensional crystallographic point groups, in the order
/// of ITA 2016 Table 3.2.1.1 (p. 720).
///
/// A variant is named after the symbol of the group by the rule of
/// [`CrystalClass`](super::CrystalClass): a name that would begin with a digit begins with `_`, and
/// the first letter of the symbol is upper case (`_2Mm` for `2mm`, `M` for `m`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum PlanePointGroup {
    /// `1`
    _1,
    /// `2`
    _2,
    /// `m`
    M,
    /// `2mm`
    _2Mm,
    /// `4`
    _4,
    /// `4mm`
    _4Mm,
    /// `3`
    _3,
    /// `3m`, in the settings `3m1` and `31m`.
    _3M,
    /// `6`
    _6,
    /// `6mm`
    _6Mm,
}

impl sealed::Key for PlanePointGroup {}

impl CatalogueKey for PlanePointGroup {
    const ALL: &'static [Self] = &[
        Self::_1,
        Self::_2,
        Self::M,
        Self::_2Mm,
        Self::_4,
        Self::_4Mm,
        Self::_3,
        Self::_3M,
        Self::_6,
        Self::_6Mm,
    ];

    fn ordinal(self) -> usize {
        self as usize
    }
}

impl sealed::Operations for PlanePointGroup {
    type Operation = PointOp<2>;

    fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        setting.entry().group.elements()
    }

    fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        &setting.entry().generators
    }

    fn settings_of(key: Self) -> &'static [Setting<Self>] {
        key.settings()
    }
}

impl PointGroupKey for PlanePointGroup {}

/// A crystal system of the plane (ITA 2016 Table 2.1.1.1, p. 143).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum PlaneCrystalSystem {
    /// Oblique.
    Oblique,
    /// Rectangular.
    Rectangular,
    /// Square.
    Square,
    /// Hexagonal.
    Hexagonal,
}

impl PlaneCrystalSystem {
    /// The holohedry: the point group of the lattices of the system, of its plane point groups the
    /// one of the highest order (`2`, `2mm`, `4mm`, `6mm`; ITA 2016 Table 2.1.1.1, p. 143, the
    /// groups in full boxes).
    pub(crate) fn holohedry(self) -> PlanePointGroup {
        PlanePointGroup::ALL
            .iter()
            .copied()
            .filter(|g| g.crystal_system() == self)
            .max_by_key(|g| g.order())
            .expect("every crystal system of the plane has a plane point group")
    }
}

/// What the catalogue derives for a plane group from its data, computed on first use.
struct GroupEntry {
    settings: [Setting<PlaneGroup>; 1],
    affine: AffineSetting<2>,
    centring: Box<[Vector<Rational, 2>]>,
    system: PlaneCrystalSystem,
}

/// What the catalogue derives for a plane group from the catalogue: its Patterson symmetry,
/// computed on first use.
struct Relations {
    patterson: PlaneGroup,
}

/// What the catalogue derives for a plane point group, computed on first use.
struct PointEntry {
    settings: Box<[Setting<PlanePointGroup>]>,
    groups: Box<[PointSetting<2, NonMagnetic>]>,
    properties: Properties<PlaneCrystalSystem>,
}

/// The rules of the crystal systems of the plane, in their order: each system by its minimum
/// symmetry (ITA 2016 Table 2.1.1.1, p. 143). Convention data: the classification of that table.
pub(super) const SYSTEMS: &[(Requirement, PlaneCrystalSystem)] = &[
    (
        Requirement::Rotations {
            order: 3,
            more_than: 0,
        },
        PlaneCrystalSystem::Hexagonal,
    ),
    (
        Requirement::Rotations {
            order: 4,
            more_than: 0,
        },
        PlaneCrystalSystem::Square,
    ),
    (Requirement::Reflection, PlaneCrystalSystem::Rectangular),
    (Requirement::Always, PlaneCrystalSystem::Oblique),
];

static GROUPS: Cache<PlaneGroup, GroupEntry> = Cache::new();
static RELATIONS: Cache<PlaneGroup, Relations> = Cache::new();
static POINT_GROUPS: Cache<PlanePointGroup, PointEntry> = Cache::new();
static LAUE_CLASSES: Cache<PlanePointGroup, PlanePointGroup> = Cache::new();

impl PlaneGroup {
    /// The oriented site-symmetry symbol of the origin of the conventional cell, that of its
    /// Wyckoff position (`4..` for `p4gm`, `1` for `pg`). ITA's line "Origin" names the elements
    /// through the origin instead ("at 4 1 g", "on g").
    ///
    /// # Panics
    ///
    /// Where the origin lies in no Wyckoff position, a fault of the crate.
    #[must_use]
    pub fn origin_site_symmetry(self) -> &'static str {
        crate::analysis::orbits::points::origin_site_symmetry(self.default_setting())
    }

    fn entry(self) -> &'static GroupEntry {
        GROUPS.get(self, GroupEntry::new)
    }

    fn relations(self) -> &'static Relations {
        RELATIONS.get(self, Relations::new)
    }

    /// The settings: a plane group has one, the setting ITA prints.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The setting ITA prints, setting 1.
    pub fn default_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            index: 1,
        }
    }

    /// The setting with the 1-based `index`: 1.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) for any other index.
    pub fn setting(self, index: usize) -> Result<Setting<Self>> {
        select(self.settings(), index)
    }

    /// The number of the group in ITA, 1 to 17.
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The crystal system: hexagonal with a threefold or sixfold rotation, square with a fourfold
    /// one, rectangular with a reflection or glide reflection, oblique otherwise.
    pub fn crystal_system(self) -> PlaneCrystalSystem {
        self.entry().system
    }

    /// The Bravais lattice: the crystal family of the crystal system, centred where the group has
    /// a centring translation (`oc` for `cm` and `c2mm`).
    ///
    /// # Panics
    ///
    /// Where a centred group is not rectangular, a fault of the crate's data.
    pub fn bravais_lattice(self) -> PlaneBravaisLattice {
        let centred = !self.centring_translations().is_empty();
        match (self.crystal_system(), centred) {
            (PlaneCrystalSystem::Oblique, false) => PlaneBravaisLattice::Mp,
            (PlaneCrystalSystem::Rectangular, false) => PlaneBravaisLattice::Op,
            (PlaneCrystalSystem::Rectangular, true) => PlaneBravaisLattice::Oc,
            (PlaneCrystalSystem::Square, false) => PlaneBravaisLattice::Tp,
            (PlaneCrystalSystem::Hexagonal, false) => PlaneBravaisLattice::Hp,
            (system, true) => unreachable!("a centred plane group is rectangular, not {system:?}"),
        }
    }

    /// The Patterson symmetry: the symmorphic plane group of the lattice of the group whose point
    /// group is its Laue class (ITA 2016 § 2.1.3.5, p. 152): `p2mm` for `p2mg`, `c2mm` for `cm`,
    /// `p6mm` for `p3m1`. A group is symmorphic where with each operation (W, w) it holds (W, 0).
    pub fn patterson_symmetry(self) -> PlaneGroup {
        self.relations().patterson
    }

    /// The centring translations besides (0, 0): (1/2, 1/2) for `cm` and `c2mm`, none for the
    /// others.
    #[must_use]
    pub fn centring_translations(self) -> &'static [Vector<Rational, 2>] {
        &self.entry().centring
    }
}

impl Setting<PlaneGroup> {
    fn entry(self) -> &'static GroupEntry {
        self.key.entry()
    }

    /// The operations of the setting as a group modulo ℤ², for the analyses.
    pub(crate) fn group(self) -> &'static Group<AffineLaw<2, NonMagnetic>> {
        &self.entry().affine.group
    }

    /// ITA's inequalities of the asymmetric unit, `[a, b, c]` for a·x + b·y ≤ c in the basis of
    /// the conventional cell, in their printed order: convention data.
    pub(crate) fn asymmetric_unit_bounds(self) -> &'static [[i64; 3]] {
        data::plane_group(self.key).asymmetric_unit
    }
}

/// The inequalities `[a, b, c]`, a·x + b·y ≤ c, of the data of an asymmetric unit of the plane.
pub(crate) fn inequalities(bounds: &[[i64; 3]]) -> Box<[Inequality<2>]> {
    bounds
        .iter()
        .map(|&[a, b, c]| Inequality {
            coefficients: [a, b],
            bound: c,
        })
        .collect()
}

impl PlanePointGroup {
    fn entry(self) -> &'static PointEntry {
        POINT_GROUPS.get(self, PointEntry::new)
    }

    /// The settings, in the order of their indices: one per symmorphic plane group with a primitive
    /// lattice whose linear parts are the group, in ITA's order of the plane groups, then for `m`
    /// that of the frieze groups with the reflection x, −y. `3m` has two, `3m1` (the default, after
    /// `p3m1`) and `31m` (after `p31m`), the two orientations ITA prints (ITA 2016 Chapter 3.2,
    /// p. 721, item (d)). `m` has two, `m` (the default, after `pm`, with the reflection −x, y) and
    /// `11m` (with the reflection x, −y, that of the frieze groups `p11m` and `p11g`, ITC Vol. E,
    /// 2nd ed. (2010), pp. 35–36); the others one.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The default setting, setting 1.
    pub fn default_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            index: 1,
        }
    }

    /// The setting with the 1-based `index`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) where the group has no setting of
    /// that index.
    pub fn setting(self, index: usize) -> Result<Setting<Self>> {
        select(self.settings(), index)
    }

    /// The number of operations.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().groups[0].group.order()
    }

    /// The crystal system: hexagonal with a threefold or sixfold rotation, square with a fourfold
    /// one, rectangular with a reflection, oblique otherwise.
    pub fn crystal_system(self) -> PlaneCrystalSystem {
        self.entry().properties.system
    }

    /// Whether the group contains −I, the twofold rotation, which is the symmetry centre of the
    /// plane: `2`, `2mm`, `4`, `4mm`, `6` and `6mm`, the Laue classes of the plane (ITA 2016 Table
    /// 2.1.1.1, p. 143).
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.entry().properties.centrosymmetric
    }

    /// Whether a direction of the plane is fixed by every operation: `1` and `m`, which allow a
    /// property vector in the plane.
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.entry().properties.polar
    }

    /// Whether every operation is a rotation: `1`, `2`, `4`, `3` and `6`, whose patterns occur in
    /// two forms related by a reflection.
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.entry().properties.enantiomorphic
    }

    /// The Laue class: the group one of whose settings has the operations of the default setting
    /// together with their products with −I, the twofold rotation (ITA 2016 § 3.2.1.1, p. 720):
    /// one of `2`, `2mm`, `4`, `4mm`, `6`, `6mm`.
    ///
    /// # Panics
    ///
    /// Where the catalogue lacks that group, a fault of the crate's data.
    pub fn laue_class(self) -> Self {
        *LAUE_CLASSES.get(self, point_group::laue_class)
    }
}

impl Setting<PlanePointGroup> {
    fn entry(self) -> &'static PointSetting<2, NonMagnetic> {
        &self.key.entry().groups[usize::from(self.index) - 1]
    }

    /// The operations of the setting as a group, for the analyses.
    pub(crate) fn group(self) -> &'static Group<PointLaw<2, NonMagnetic>> {
        &self.entry().group
    }
}

/// The operations of the catalogue have small entries.
const DATA: &str = "an operation of a plane group has entries 0 and ±1 and translations in [0, 1)";

impl GroupEntry {
    fn new(key: PlaneGroup) -> Self {
        let data = data::plane_group(key);
        let centring: Box<[Vector<Rational, 2>]> =
            data.centring.iter().map(|&t| translation(t)).collect();
        let selected: Box<[_]> = data
            .generators
            .iter()
            .map(|g| {
                AffineOp::new(g.linear, translation(g.translation), NonMagnetic)
                    .expect("a selected generator of a plane group is unimodular")
            })
            .collect();
        let affine = AffineSetting::generated(
            TranslationLattice::full(),
            &centring,
            &selected,
            PLANE_GROUP_ORDER,
        );
        let system = point_group::crystal_system(
            affine.group.elements().iter().map(|op| *op.linear_part()),
            SYSTEMS,
        );
        Self {
            settings: [key.default_setting()],
            affine,
            centring,
            system,
        }
    }
}

impl Relations {
    fn new(key: PlaneGroup) -> Self {
        let linear: Vec<_> = key
            .default_setting()
            .point_group_map()
            .operations()
            .iter()
            .map(|op| *op.linear_part())
            .collect();
        let laue = with_centre(&linear);
        let centred = key.bravais_lattice().is_centred();
        // Of the groups of the lattice whose linear parts are the Laue class, exactly one is
        // symmorphic, whatever the order of the catalogue.
        let candidates: Vec<PlaneGroup> = PlaneGroup::ALL
            .iter()
            .copied()
            .filter(|g| {
                g.bravais_lattice().is_centred() == centred
                    && is_symmorphic(*g)
                    && same_set(
                        g.default_setting()
                            .operations()
                            .iter()
                            .map(AffineOp::linear_part),
                        &laue,
                    )
            })
            .collect();
        let [patterson] = candidates[..] else {
            unreachable!("the lattice of a plane group has one symmorphic group of each Laue class")
        };
        Self { patterson }
    }
}

impl PointEntry {
    fn new(key: PlanePointGroup) -> Self {
        let groups: Box<[_]> = data::plane_point_group(key)
            .iter()
            .map(|generators| {
                let generators = generators
                    .iter()
                    .map(|&w| PointOp::new(w, (), NonMagnetic).expect(DATA))
                    .collect();
                PointSetting::generated(generators, PLANE_POINT_GROUP_ORDER)
            })
            .collect();
        let settings = (1..=groups.len())
            .map(|index| Setting {
                key,
                index: u8::try_from(index).expect("a plane point group has at most two settings"),
            })
            .collect();
        Self {
            properties: Properties::of(&groups[0], SYSTEMS),
            settings,
            groups,
        }
    }
}

/// The translation of the data as rationals.
fn translation(t: [data::Fraction; 2]) -> Vector<Rational, 2> {
    Vector::new(
        t.map(|(n, d)| Rational::new(n, d).expect("a translation of the data is a fraction")),
    )
}

/// Whether with each operation (W, w) the plane group holds (W, 0).
fn is_symmorphic(group: PlaneGroup) -> bool {
    let setting = group.default_setting();
    setting.operations().iter().all(|op| {
        let point = AffineOp::new(*op.linear_part(), Vector::zero(), NonMagnetic).expect(DATA);
        setting.group().find(&point).expect(DATA).is_some()
    })
}

impl point_group::family::PointGroups<2> for NonMagnetic {
    type Key = PlanePointGroup;
}

#[cfg(test)]
mod tests;

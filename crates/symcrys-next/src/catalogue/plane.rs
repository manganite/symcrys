//! The 17 plane groups and the 10 plane point groups: their settings, their operations from ITA's
//! selected generators, and the properties those operations decide; the asymmetric unit of each
//! plane group as convention data; and the four crystal systems of the plane with the
//! restrictions on their cells, from their holohedries.
//!
//! A plane group is a group modulo the lattice ℤ² of the integer translations: one operation per
//! coset, its translation in [0, 1). A plane point group in a setting is the group of the linear
//! parts of a symmorphic plane group with a primitive lattice, so that the point group of a plane
//! group is the set of its linear parts; its settings are those plane groups in ITA's order (`3m`:
//! `p3m1`, then `p31m`).

#![allow(clippy::used_underscore_items)]

mod cell;
mod data;

use super::{Cache, CatalogueKey, Setting, sealed, select};
use crate::analysis::classification::classify;
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group, Law, PointLaw};
use crate::lattice::PlaneBravaisLattice;
use crate::math::{Matrix, Rational, Vector};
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
    /// Whether a Hermann–Mauguin symbol of the system leaves out its positions after the rotation
    /// point where all of them are `1`, as ITA writes the symbols of the square and hexagonal
    /// systems (`p4`, `p6`). Convention data (GUIDE.md §3): which systems do cannot be derived.
    pub(crate) fn omits_ones(self) -> bool {
        matches!(self, Self::Square | Self::Hexagonal)
    }
}

/// What the catalogue derives for a plane group from its data, computed on first use.
struct GroupEntry {
    settings: [Setting<PlaneGroup>; 1],
    generators: Box<[AffineOp<2>]>,
    group: Group<AffineLaw<2, NonMagnetic>>,
    centring: Box<[Vector<Rational, 2>]>,
    system: PlaneCrystalSystem,
}

/// What the catalogue derives for a plane group from the catalogue: its point group and its
/// Patterson symmetry, computed on first use.
struct Relations {
    point_group: Setting<PlanePointGroup>,
    patterson: PlaneGroup,
}

/// What the catalogue derives for a plane point group, computed on first use.
struct PointEntry {
    settings: Box<[Setting<PlanePointGroup>]>,
    groups: Box<[PointSetting]>,
    system: PlaneCrystalSystem,
}

struct PointSetting {
    source: PlaneGroup,
    generators: Box<[PointOp<2>]>,
    group: Group<PointLaw<2, NonMagnetic>>,
}

static GROUPS: Cache<PlaneGroup, GroupEntry> = Cache::new();
static RELATIONS: Cache<PlaneGroup, Relations> = Cache::new();
static POINT_GROUPS: Cache<PlanePointGroup, PointEntry> = Cache::new();
static LAUE_CLASSES: Cache<PlanePointGroup, PlanePointGroup> = Cache::new();

impl PlaneGroup {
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

    /// The plane point group and its setting: the one whose operations are the linear parts of the
    /// operations of the group (`3m` in setting 2, `31m`, for `p31m`; `4mm` for `p4gm`).
    pub fn point_group(self) -> Setting<PlanePointGroup> {
        self.relations().point_group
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
        &self.entry().group
    }

    /// The operations, one per coset of the integer translations, their translations in [0, 1), in
    /// the basis of the conventional cell: the general position in ITA's order, then for a centred
    /// group the same sequence with the centring (1/2, 1/2) added, as ITA prints the
    /// "(1/2,1/2)+ set" (ITA 2016 Chapter 2.2, pp. 176–192). The order of the general position is
    /// that of ITA's rule (ITA 2016 § 1.4.3, p. 60): from the identity, each selected generator g
    /// extends the group H built so far by the cosets gH, g²H, … until a power of g lies in H.
    #[must_use]
    pub fn operations(self) -> &'static [AffineOp<2>] {
        self.entry().group.elements()
    }

    /// ITA's selected generators, in their order, without the identity and the integer
    /// translations: for a centred group the centring translation first.
    #[must_use]
    pub fn generators(self) -> &'static [AffineOp<2>] {
        &self.entry().generators
    }

    /// ITA's inequalities of the asymmetric unit, `[a, b, c]` for a·x + b·y ≤ c in the basis of
    /// the conventional cell, in their printed order: convention data.
    pub(crate) fn asymmetric_unit_bounds(self) -> &'static [[i64; 3]] {
        data::plane_group(self.key).asymmetric_unit
    }
}

impl PlanePointGroup {
    fn entry(self) -> &'static PointEntry {
        POINT_GROUPS.get(self, PointEntry::new)
    }

    /// The settings, in the order of their indices: one per symmorphic plane group with a primitive
    /// lattice whose linear parts are the group, in ITA's order of the plane groups. `3m` has two,
    /// `3m1` (the default, from `p3m1`) and `31m` (from `p31m`), the two orientations ITA prints
    /// (ITA 2016 Chapter 3.2, p. 721, item (d)); the others one.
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
        self.entry().system
    }

    /// The Laue class: the point group with the twofold rotation, the symmetry centre of the
    /// plane, added (ITA 2016 § 3.2.1.1, p. 720): one of `2`, `2mm`, `4`, `4mm`, `6`, `6mm`.
    ///
    /// # Panics
    ///
    /// Where the catalogue lacks that group, a fault of the crate's data.
    pub fn laue_class(self) -> Self {
        *LAUE_CLASSES.get(self, |group| {
            point_group_of(&with_centre(&linear_parts(
                group
                    .default_setting()
                    .operations()
                    .iter()
                    .map(|op| *op.linear_part()),
            )))
        })
    }
}

impl Setting<PlanePointGroup> {
    fn entry(self) -> &'static PointSetting {
        &self.key.entry().groups[usize::from(self.index) - 1]
    }

    /// The operations of the setting as a group, for the analyses.
    // Not used outside the tests yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn group(self) -> &'static Group<PointLaw<2, NonMagnetic>> {
        &self.entry().group
    }

    /// The symmorphic plane group whose linear parts the setting is: `pm` for `m`, `p3m1` and
    /// `p31m` for the settings of `3m`.
    // Not used outside the tests yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn symmorphic_plane_group(self) -> PlaneGroup {
        self.entry().source
    }

    /// The operations, as matrices W in the basis of the conventional cell: the linear parts of
    /// the operations of the symmorphic plane group of the setting (`pm` for `m`, `p3m1` and `p31m`
    /// for the settings of `3m`), in its order.
    #[must_use]
    pub fn operations(self) -> &'static [PointOp<2>] {
        self.entry().group.elements()
    }

    /// The linear parts of ITA's selected generators of the symmorphic plane group of the setting,
    /// in their order.
    #[must_use]
    pub fn generators(self) -> &'static [PointOp<2>] {
        &self.entry().generators
    }
}

/// The operations of the catalogue have small entries.
const DATA: &str = "an operation of a plane group has entries 0 and ±1 and translations in [0, 1)";

impl GroupEntry {
    fn new(key: PlaneGroup) -> Self {
        let data = data::plane_group(key);
        let law = AffineLaw::new(TranslationLattice::full());
        let centring: Box<[Vector<Rational, 2>]> =
            data.centring.iter().map(|&t| translation(t)).collect();
        let selected: Vec<AffineOp<2>> = data
            .generators
            .iter()
            .map(|g| {
                AffineOp::new(g.linear, translation(g.translation), NonMagnetic)
                    .expect("a selected generator of a plane group is unimodular")
            })
            .collect();
        let general = Group::from_generators(law.clone(), &selected, PLANE_GROUP_ORDER)
            .expect("ITA's selected generators generate a plane group modulo the lattice");
        let shifts: Vec<AffineOp<2>> = centring
            .iter()
            .map(|&t| AffineOp::new(Matrix::identity(), t, NonMagnetic).expect(DATA))
            .collect();
        let mut elements: Vec<AffineOp<2>> = general.elements().to_vec();
        for shift in &shifts {
            for op in general.elements() {
                elements.push(law.canonical(&shift.compose(op).expect(DATA)).expect(DATA));
            }
        }
        let group = Group::from_elements(law, &elements, PLANE_GROUP_ORDER)
            .expect("the general position with its centred copies is a group modulo the lattice");
        let system = crystal_system(group.elements().iter().map(|op| *op.linear_part()));
        Self {
            settings: [key.default_setting()],
            generators: shifts.into_iter().chain(selected).collect(),
            group,
            centring,
            system,
        }
    }
}

impl Relations {
    fn new(key: PlaneGroup) -> Self {
        let operations = key.default_setting().operations();
        let linear = linear_parts(operations.iter().map(|op| *op.linear_part()));
        let point_group = PlanePointGroup::ALL
            .iter()
            .flat_map(|g| g.settings())
            .copied()
            .find(|s| same_set(s.operations().iter().map(PointOp::linear_part), &linear))
            .expect("the linear parts of a plane group are a plane point group in a setting");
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
        Self {
            point_group,
            patterson,
        }
    }
}

impl PointEntry {
    fn new(key: PlanePointGroup) -> Self {
        // The settings follow ITA's numbering of the plane groups, the order of `PlaneGroup::ALL`:
        // p3m1 (No. 14) before p31m (No. 15) makes 3m1 the default of 3m. Unlike the search of
        // the Patterson symmetry, this depends on the order of the catalogue.
        let groups: Box<[PointSetting]> = PlaneGroup::ALL
            .iter()
            .filter(|&&plane| {
                !plane.bravais_lattice().is_centred()
                    && is_symmorphic(plane)
                    && point_group_of(&linear_parts(
                        plane
                            .default_setting()
                            .operations()
                            .iter()
                            .map(|op| *op.linear_part()),
                    )) == key
            })
            .map(|&plane| {
                let setting = plane.default_setting();
                let point = |op: &AffineOp<2>| {
                    PointOp::new(*op.linear_part(), (), NonMagnetic).expect(DATA)
                };
                let operations: Vec<PointOp<2>> = setting.operations().iter().map(point).collect();
                PointSetting {
                    source: plane,
                    generators: setting.generators().iter().map(point).collect(),
                    group: Group::from_elements(
                        PointLaw::default(),
                        &operations,
                        PLANE_POINT_GROUP_ORDER,
                    )
                    .expect("the linear parts of a symmorphic plane group are a point group"),
                }
            })
            .collect();
        let settings = (1..=groups.len())
            .map(|index| Setting {
                key,
                index: u8::try_from(index).expect("a plane point group has at most two settings"),
            })
            .collect();
        let system = crystal_system(
            groups[0]
                .group
                .elements()
                .iter()
                .map(|op| *op.linear_part()),
        );
        Self {
            settings,
            groups,
            system,
        }
    }
}

/// The plane point group of a group of linear parts, told by its order and whether it holds a
/// reflection: a group without one is the cyclic group of its rotations, written by their order
/// (`4`); a group with one is the dihedral group of rotations of half its order, written `m` for
/// the reflection alone and with `mm` after the order otherwise, `3m` where the threefold rotation
/// leaves one set of mirror lines (`4mm`, `3m`).
///
/// # Panics
///
/// Where the linear parts are no plane point group, a fault of the crate's data.
pub(super) fn point_group_of(linear: &[Matrix<i64, 2>]) -> PlanePointGroup {
    let reflection = linear.iter().any(|w| w.det() == Ok(-1));
    match (linear.len(), reflection) {
        (1, false) => PlanePointGroup::_1,
        (2, false) => PlanePointGroup::_2,
        (2, true) => PlanePointGroup::M,
        (4, true) => PlanePointGroup::_2Mm,
        (4, false) => PlanePointGroup::_4,
        (8, true) => PlanePointGroup::_4Mm,
        (3, false) => PlanePointGroup::_3,
        (6, true) => PlanePointGroup::_3M,
        (6, false) => PlanePointGroup::_6,
        (12, true) => PlanePointGroup::_6Mm,
        (order, reflection) => {
            unreachable!("no plane point group has {order} operations, reflection {reflection}")
        }
    }
}

/// The translation of the data as rationals.
fn translation(t: [data::Fraction; 2]) -> Vector<Rational, 2> {
    Vector::new(
        t.map(|(n, d)| Rational::new(n, d).expect("a translation of the data is a fraction")),
    )
}

/// The distinct matrices of a list, in the order of their first occurrence.
pub(super) fn linear_parts(matrices: impl Iterator<Item = Matrix<i64, 2>>) -> Vec<Matrix<i64, 2>> {
    let mut distinct = Vec::new();
    for w in matrices {
        if !distinct.contains(&w) {
            distinct.push(w);
        }
    }
    distinct
}

/// The matrices of a list without repetitions together with their products with the twofold
/// rotation −I, without repetitions.
fn with_centre(matrices: &[Matrix<i64, 2>]) -> Vec<Matrix<i64, 2>> {
    linear_parts(
        matrices
            .iter()
            .copied()
            .chain(matrices.iter().map(|w| w.checked_neg().expect(DATA))),
    )
}

/// Whether the distinct matrices of a list are those of `set`, a list without repetitions.
fn same_set<'a>(
    matrices: impl Iterator<Item = &'a Matrix<i64, 2>>,
    set: &[Matrix<i64, 2>],
) -> bool {
    let distinct = linear_parts(matrices.copied());
    distinct.len() == set.len() && distinct.iter().all(|w| set.contains(w))
}

/// Whether with each operation (W, w) the plane group holds (W, 0).
fn is_symmorphic(group: PlaneGroup) -> bool {
    let setting = group.default_setting();
    setting.operations().iter().all(|op| {
        let point = AffineOp::new(*op.linear_part(), Vector::zero(), NonMagnetic).expect(DATA);
        setting.group().find(&point).expect(DATA).is_some()
    })
}

/// The crystal system from the linear parts of the operations: hexagonal with a rotation of order
/// 3 or 6, square with one of order 4, rectangular with a reflection (determinant −1), oblique
/// otherwise.
fn crystal_system(linear: impl Iterator<Item = Matrix<i64, 2>>) -> PlaneCrystalSystem {
    let mut highest = 1;
    let mut reflection = false;
    for w in linear {
        if w.det().expect(DATA) == 1 {
            let n = classify(&w)
                .expect("a rotation of a plane group is crystallographic")
                .n;
            highest = highest.max(n);
        } else {
            reflection = true;
        }
    }
    match highest {
        3 | 6 => PlaneCrystalSystem::Hexagonal,
        4 => PlaneCrystalSystem::Square,
        _ if reflection => PlaneCrystalSystem::Rectangular,
        _ => PlaneCrystalSystem::Oblique,
    }
}

#[cfg(test)]
mod tests;

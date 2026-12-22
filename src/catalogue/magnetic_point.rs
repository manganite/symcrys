//! The 122 magnetic point groups: the crystal classes as white groups, their grey groups and the
//! 58 black-and-white groups, with their settings and their operations with time reversal.

#![allow(clippy::used_underscore_items)]

mod cartesian;
mod data;
mod descriptions;
mod symbols;
mod tensors;

use super::magnetic::unitary_subgroup;
use super::point::AxesChoice;
use super::point::CoordinateSystem;
use super::point_group::{self, PointGroupKey, PointSetting};
use super::{
    AxialSystem, Cache, CatalogueKey, CoordinateSystems, CrystalClass, CrystalSystem,
    LatticeSystem, Setting, SettingQuery, sealed, select,
};
use super::{FamilyGroupMap, MagneticGroupKey};
use crate::analysis::Identified;
use crate::analysis::orbits::points::{MagneticPoints, magnetic_point_positions};
use crate::analysis::wyckoff::MagneticWyckoffPosition;
use crate::basis::{
    HexagonalCell, LatticeCell, OrthorhombicSetting, PrimitiveTetragonalCell, RhombohedralCell,
    UniqueAxis,
};
use crate::error::Result;
use crate::group::Products;
use crate::group::magnetic::Member;
use crate::op::{Magnetic, PointOp};
use crate::tolerances::MAGNETIC_POINT_GROUP_ORDER;
use std::sync::OnceLock;

/// One of the 58 black-and-white point groups, the magnetic point groups in which half of the
/// operations are combined with time reversal.
///
/// It names the group only; settings, operations and tensors are asked of its magnetic point group
/// ([`MagneticPointGroup::BlackWhite`]). A variant is named after the symbol as a [`CrystalClass`]
/// is, with `P` for a prime: `_4POverMmmP`. Made from its symbol, `"4'/mmm'".parse()`. `Ord`
/// compares the groups from triclinic to cubic.
///
/// ```
/// use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
///
/// let group = MagneticPointGroup::from(BlackWhitePointGroup::_2PMPM);
/// assert_eq!(group.settings().len(), 6);
/// ```
///
/// # Printed source
///
/// ITC Vol. D, 2nd ed. (2013), Table 1.5.2.3 (pp. 111–112), with the Schoenflies and the Shubnikov
/// symbol of each group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum BlackWhitePointGroup {
    /// `-1'`
    Bar1P,
    /// `2'`
    _2P,
    /// `m'`
    MP,
    /// `2'/m'`
    _2POverMP,
    /// `2/m'`
    _2OverMP,
    /// `2'/m`
    _2POverM,
    /// `2'2'2`
    _2P2P2,
    /// `m'm'2`
    MPMP2,
    /// `2'm'm`
    _2PMPM,
    /// `mm'm'`
    MmPMP,
    /// `m'm'm'`
    MPMPMP,
    /// `mmm'`
    MmmP,
    /// `4'`
    _4P,
    /// `-4'`
    Bar4P,
    /// `4'/m`
    _4POverM,
    /// `4/m'`
    _4OverMP,
    /// `4'/m'`
    _4POverMP,
    /// `4'22'`
    _4P22P,
    /// `42'2'`
    _42P2P,
    /// `4'mm'`
    _4PMmP,
    /// `4m'm'`
    _4MPMP,
    /// `-4'2m'`
    Bar4P2MP,
    /// `-4'm2'`
    Bar4PM2P,
    /// `-42'm'`
    Bar42PMP,
    /// `4'/mmm'`
    _4POverMmmP,
    /// `4/mm'm'`
    _4OverMmPMP,
    /// `4/m'm'm'`
    _4OverMPMPMP,
    /// `4/m'mm`
    _4OverMPMm,
    /// `4'/m'm'm`
    _4POverMPMPM,
    /// `-3'`
    Bar3P,
    /// `32'`
    _32P,
    /// `3m'`
    _3MP,
    /// `-3m'`
    Bar3MP,
    /// `-3'm'`
    Bar3PMP,
    /// `-3'm`
    Bar3PM,
    /// `6'`
    _6P,
    /// `-6'`
    Bar6P,
    /// `6'/m'`
    _6POverMP,
    /// `6/m'`
    _6OverMP,
    /// `6'/m`
    _6POverM,
    /// `6'22'`
    _6P22P,
    /// `62'2'`
    _62P2P,
    /// `6'mm'`
    _6PMmP,
    /// `6m'm'`
    _6MPMP,
    /// `-6'2m'`
    Bar6P2MP,
    /// `-6'm2'`
    Bar6PM2P,
    /// `-6m'2'`
    Bar6MP2P,
    /// `6'/m'mm'`
    _6POverMPMmP,
    /// `6/mm'm'`
    _6OverMmPMP,
    /// `6/m'm'm'`
    _6OverMPMPMP,
    /// `6/m'mm`
    _6OverMPMm,
    /// `6'/mmm'`
    _6POverMmmP,
    /// `m'-3'`
    MPBar3P,
    /// `4'32'`
    _4P32P,
    /// `-4'3m'`
    Bar4P3MP,
    /// `m-3m'`
    MBar3MP,
    /// `m'-3'm'`
    MPBar3PMP,
    /// `m'-3'm`
    MPBar3PM,
}

impl sealed::Key for BlackWhitePointGroup {}

impl CatalogueKey for BlackWhitePointGroup {
    const ALL: &'static [Self] = &[
        Self::Bar1P,
        Self::_2P,
        Self::MP,
        Self::_2POverMP,
        Self::_2OverMP,
        Self::_2POverM,
        Self::_2P2P2,
        Self::MPMP2,
        Self::_2PMPM,
        Self::MmPMP,
        Self::MPMPMP,
        Self::MmmP,
        Self::_4P,
        Self::Bar4P,
        Self::_4POverM,
        Self::_4OverMP,
        Self::_4POverMP,
        Self::_4P22P,
        Self::_42P2P,
        Self::_4PMmP,
        Self::_4MPMP,
        Self::Bar4P2MP,
        Self::Bar4PM2P,
        Self::Bar42PMP,
        Self::_4POverMmmP,
        Self::_4OverMmPMP,
        Self::_4OverMPMPMP,
        Self::_4OverMPMm,
        Self::_4POverMPMPM,
        Self::Bar3P,
        Self::_32P,
        Self::_3MP,
        Self::Bar3MP,
        Self::Bar3PMP,
        Self::Bar3PM,
        Self::_6P,
        Self::Bar6P,
        Self::_6POverMP,
        Self::_6OverMP,
        Self::_6POverM,
        Self::_6P22P,
        Self::_62P2P,
        Self::_6PMmP,
        Self::_6MPMP,
        Self::Bar6P2MP,
        Self::Bar6PM2P,
        Self::Bar6MP2P,
        Self::_6POverMPMmP,
        Self::_6OverMmPMP,
        Self::_6OverMPMPMP,
        Self::_6OverMPMm,
        Self::_6POverMmmP,
        Self::MPBar3P,
        Self::_4P32P,
        Self::Bar4P3MP,
        Self::MBar3MP,
        Self::MPBar3PMP,
        Self::MPBar3PM,
    ];

    fn ordinal(self) -> usize {
        self as usize
    }
}

impl BlackWhitePointGroup {
    /// The crystal class: the group with time reversal dropped from its operations, `4/mmm` for
    /// `4'/mmm'`.
    pub const fn crystal_class(self) -> CrystalClass {
        data::assignment(self).class
    }
}

/// One of the 122 magnetic point groups: a white, a grey or a black-and-white group.
///
/// A white group is a crystal class, none of its operations combined with time reversal; a grey
/// group holds every operation of a class with and without time reversal, the symmetry of a crystal
/// without magnetic order; in a black-and-white group, half of the operations of a class are
/// combined with time reversal. Thus `32` is the white group, and a crystal of the class `32`
/// without magnetic order has the grey group `321'`. Made from its symbol, `"4'/mmm'".parse()`, or
/// as a variant. `Ord` compares the groups white, grey, black-and-white, each from triclinic to
/// cubic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum MagneticPointGroup {
    /// The white group of a crystal class (type I): its operations, none combined with time
    /// reversal.
    White(CrystalClass),
    /// The grey group of a crystal class (type II): every operation of the class with and without
    /// time reversal, the symmetry of a crystal without magnetic order.
    Grey(CrystalClass),
    /// A black-and-white group (type III): the operations of a crystal class, half of them combined
    /// with time reversal.
    BlackWhite(BlackWhitePointGroup),
}

/// The number of crystal classes: the offset of the grey groups among the magnetic point groups.
const CLASSES: usize = 32;

/// The number of black-and-white point groups.
const BLACK_WHITE: usize = 58;

impl sealed::Key for MagneticPointGroup {}

impl sealed::Choices for MagneticPointGroup {
    type Choice = AxesChoice;
}

/// The choices of a magnetic point group are those of its setting of the class.
impl sealed::Choice<MagneticPointGroup> for AxesChoice {
    type Qualifier = <Self as sealed::Choice<CrystalClass>>::Qualifier;

    fn qualified() -> impl Iterator<Item = Self> {
        <Self as sealed::Choice<CrystalClass>>::qualified()
    }

    fn refusal(self, key: MagneticPointGroup) -> Option<&'static str> {
        sealed::Choice::<CrystalClass>::refusal(self, key.crystal_class())
    }

    fn meets(self, setting: Setting<MagneticPointGroup>) -> bool {
        sealed::Choice::<CrystalClass>::meets(self, setting.family_group_map().setting())
    }

    fn of(setting: Setting<MagneticPointGroup>) -> Self {
        <Self as sealed::Choice<CrystalClass>>::of(setting.family_group_map().setting())
    }

    fn qualifier(self) -> Option<Self::Qualifier> {
        sealed::Choice::<CrystalClass>::qualifier(self)
    }
}

impl CatalogueKey for MagneticPointGroup {
    const ALL: &'static [Self] = &{
        let classes = <CrystalClass as CatalogueKey>::ALL;
        let black_white = <BlackWhitePointGroup as CatalogueKey>::ALL;
        let mut all = [Self::White(CrystalClass::_1); 2 * CLASSES + BLACK_WHITE];
        let mut i = 0;
        while i < CLASSES {
            all[i] = Self::White(classes[i]);
            all[CLASSES + i] = Self::Grey(classes[i]);
            i += 1;
        }
        let mut j = 0;
        while j < BLACK_WHITE {
            all[2 * CLASSES + j] = Self::BlackWhite(black_white[j]);
            j += 1;
        }
        all
    };

    fn ordinal(self) -> usize {
        match self {
            Self::White(class) => class.ordinal(),
            Self::Grey(class) => CLASSES + class.ordinal(),
            Self::BlackWhite(group) => 2 * CLASSES + group.ordinal(),
        }
    }
}

impl sealed::Operations for MagneticPointGroup {
    type Operation = PointOp<3, Magnetic>;

    fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        setting.entry().point.group.elements()
    }

    fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        &setting.entry().point.generators
    }

    fn settings_of(key: Self) -> &'static [Setting<Self>] {
        key.settings()
    }

    fn change_from_standard_of(
        setting: Setting<Self>,
    ) -> &'static <Self::Operation as sealed::Changes>::Change {
        let entry = setting.entry();
        match entry.change {
            SettingChange::OfClass => setting.family_group_map().setting().change_from_standard(),
            // Computed on first use.
            SettingChange::InCell(cell) => entry
                .point
                .change(|| point_group::change_to_basis(cell.map(LatticeCell::basis))),
        }
    }
}

impl PointGroupKey for MagneticPointGroup {}

impl sealed::MagneticMaps for MagneticPointGroup {
    type FamilyGroup = CrystalClass;
    type Identified = Identified<CrystalClass, 3>;

    fn family_group_map_of(setting: Setting<Self>) -> &'static FamilyGroupMap<CrystalClass> {
        &setting.entry().family
    }

    fn unitary_subgroup_of(setting: Setting<Self>) -> &'static Self::Identified {
        let entry = setting.entry();
        entry.unitary.get_or_init(|| {
            unitary_subgroup(entry.point.group.elements())
                .expect("the unitary subgroup of a magnetic point group has small entries")
        })
    }
}

impl MagneticGroupKey for MagneticPointGroup {}

impl MagneticPoints<3> for MagneticPointGroup {
    fn products(setting: Setting<Self>) -> &'static dyn Products {
        &setting.entry().point.group
    }

    fn wyckoff_positions(setting: Setting<Self>) -> &'static [MagneticWyckoffPosition<3>] {
        setting
            .entry()
            .wyckoff
            .get_or_init(|| magnetic_point_positions(setting))
    }
}

impl From<CrystalClass> for MagneticPointGroup {
    /// The white group of the crystal class.
    fn from(class: CrystalClass) -> Self {
        Self::White(class)
    }
}

impl From<BlackWhitePointGroup> for MagneticPointGroup {
    /// The magnetic point group of the black-and-white point group.
    fn from(group: BlackWhitePointGroup) -> Self {
        Self::BlackWhite(group)
    }
}

/// What the catalogue derives for a magnetic point group, computed on first use.
struct GroupEntry {
    settings: Box<[Setting<MagneticPointGroup>]>,
    groups: Box<[SettingEntry]>,
}

/// What the catalogue derives for one setting: its group, the map onto its family group, and its
/// unitary subgroup, identified on first use.
struct SettingEntry {
    point: PointSetting<3, Magnetic>,
    change: SettingChange,
    family: FamilyGroupMap<CrystalClass>,
    unitary: OnceLock<<MagneticPointGroup as sealed::MagneticMaps>::Identified>,
    wyckoff: OnceLock<Box<[MagneticWyckoffPosition<3>]>>,
}

static GROUPS: Cache<MagneticPointGroup, GroupEntry> = Cache::new();

/// Where the change of a setting of a magnetic point group from its standard setting comes from.
#[derive(Debug, Clone, Copy)]
enum SettingChange {
    /// The change of the setting of the class, whose standard setting the group has: of a white,
    /// grey or monoclinic black-and-white group.
    OfClass,
    /// The basis of a cell, the one that turns the standard setting of a black-and-white group of
    /// another system into the setting; none for the standard setting, which may be another setting
    /// of its class.
    InCell(Option<LatticeCell>),
}

/// A setting of a black-and-white group: the setting of its class, the time reversal of each of
/// its generators, and where its change from the standard setting comes from
/// ([`black_white_settings`]).
type BlackWhiteSetting = (Setting<CrystalClass>, Box<[bool]>, SettingChange);

impl MagneticPointGroup {
    fn entry(self) -> &'static GroupEntry {
        GROUPS.get(self, GroupEntry::new)
    }

    /// The crystal class: the group with time reversal dropped from its operations, `4/mmm` for
    /// `4'/mmm'`.
    pub const fn crystal_class(self) -> CrystalClass {
        match self {
            Self::White(class) | Self::Grey(class) => class,
            Self::BlackWhite(group) => group.crystal_class(),
        }
    }

    /// The key of a black-and-white group as a [`BlackWhitePointGroup`]; `None` for a white or a
    /// grey group.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
    ///
    /// let group: MagneticPointGroup = "4'/mmm'".parse()?;
    /// assert_eq!(group.black_white_point_group(), Some(BlackWhitePointGroup::_4POverMmmP));
    /// assert_eq!(MagneticPointGroup::Grey(CrystalClass::_4OverMmm).black_white_point_group(), None);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    #[must_use]
    pub const fn black_white_point_group(self) -> Option<BlackWhitePointGroup> {
        match self {
            Self::White(_) | Self::Grey(_) => None,
            Self::BlackWhite(group) => Some(group),
        }
    }

    /// The settings of the group, the standard setting first, in the order of their numbers.
    ///
    /// A white or a grey group has those of its crystal class. A black-and-white group has, if
    /// monoclinic, one for each unique axis, b, c and a; if orthorhombic, one for each different
    /// orientation to the axes a, b, c (six for `2'm'm`, one for `m'm'm'`, three for the others);
    /// if tetragonal, a second one in the axes a′ = a − b, b′ = a + b, and if trigonal or hexagonal
    /// in a′ = a − b, b′ = a + 2b, where it differs from the first; if trigonal, a last one on
    /// rhombohedral axes; if triclinic or cubic, one.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The standard setting, setting 1: with unique axis b for a monoclinic group, on hexagonal
    /// axes for a trigonal one.
    pub fn standard_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            number: 1,
        }
    }

    /// The setting with a given number; the standard setting has number 1.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) for a number that no setting of the
    /// group has.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("MagneticPointGroup::setting", || {
            select(self.settings(), number)
        })
    }

    /// The setting that meets the given criteria, each optional: a symbol, the axes of a trigonal
    /// or hexagonal group, the unique axis of a monoclinic one.
    ///
    /// Where several settings meet them, it is the standard setting, as it is without criteria. The
    /// symbol is that of the group or of one of its settings, short or full, without the axes that
    /// the text of a setting may add (`3 2, rhombohedral axes`): give those as `axes`. The whole
    /// text is read by [`Setting`], `"3 2, rhombohedral axes".parse()`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) for a criterion that does not apply to
    /// the group, such as axes of a cubic one, or that none of its settings meets;
    /// [`Error::Parse`](crate::Error::Parse) for a symbol of none of its settings, or of none that
    /// meets the other criteria.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("MagneticPointGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of operations of the group, with and without time reversal.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().groups[0].point.group.order()
    }

    /// The crystal system, that of its crystal class.
    pub fn crystal_system(self) -> CrystalSystem {
        self.crystal_class().crystal_system()
    }

    /// The lattice systems on whose lattices the group acts, those of its crystal class.
    #[must_use]
    pub fn lattice_systems(self) -> &'static [LatticeSystem] {
        self.crystal_class().lattice_systems()
    }

    /// Whether the group contains the inversion without time reversal: `m'm'm'`, which holds it
    /// only combined with time reversal, is not centrosymmetric.
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.standard_setting()
            .unitary_subgroup()
            .key()
            .is_centrosymmetric()
    }

    /// Whether the crystal class of the group is polar; time reversal changes no electric
    /// polarization.
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.crystal_class().is_polar()
    }

    /// Whether the crystal class of the group contains rotations only; time reversal changes no
    /// handedness.
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.crystal_class().is_enantiomorphic()
    }

    /// The Laue class of its crystal class, the class with the inversion added.
    pub fn laue_class(self) -> CrystalClass {
        self.crystal_class().laue_class()
    }
}

impl Setting<MagneticPointGroup> {
    fn entry(self) -> &'static SettingEntry {
        &self.key.entry().groups[usize::from(self.number) - 1]
    }

    /// The unique axis of a setting of a monoclinic group, the one along the twofold axis or normal
    /// to the mirror plane; `None` for every other group.
    #[must_use]
    pub fn unique_axis(self) -> Option<UniqueAxis> {
        self.family_group_map().setting().unique_axis()
    }

    /// The axes of a setting of a trigonal or hexagonal group, hexagonal or rhombohedral; `None`
    /// for every other group.
    #[must_use]
    pub fn axes(self) -> Option<AxialSystem> {
        self.family_group_map().setting().axes()
    }
}

impl CoordinateSystems for MagneticPointGroup {
    type CoordinateSystem = CoordinateSystem;

    /// That of the setting of its class ([`family_group_map`](Setting::family_group_map)).
    fn coordinate_system_of(setting: Setting<Self>) -> CoordinateSystem {
        setting.family_group_map().setting().coordinate_system()
    }
}

impl GroupEntry {
    fn new(key: MagneticPointGroup) -> Self {
        let groups: Box<[SettingEntry]> = match key {
            MagneticPointGroup::White(class) => class
                .settings()
                .iter()
                .map(|&s| SettingEntry::new(s, Member::White, SettingChange::OfClass))
                .collect(),
            MagneticPointGroup::Grey(class) => class
                .settings()
                .iter()
                .map(|&s| SettingEntry::new(s, Member::Grey, SettingChange::OfClass))
                .collect(),
            MagneticPointGroup::BlackWhite(group) => black_white_settings(group)
                .iter()
                .map(|(s, reversed, change)| {
                    SettingEntry::new(*s, Member::BlackWhite(reversed), *change)
                })
                .collect(),
        };
        let settings = (1..=groups.len())
            .map(|number| Setting {
                key,
                number: u8::try_from(number)
                    .expect("a magnetic point group has at most six settings"),
            })
            .collect();
        Self { settings, groups }
    }
}

impl SettingEntry {
    /// The setting of the group `member` of the magnetic superfamily of the group of
    /// `class_setting`, whose change from the standard setting of the magnetic group comes from
    /// `change`.
    fn new(
        class_setting: Setting<CrystalClass>,
        member: Member<'_>,
        change: SettingChange,
    ) -> Self {
        let point = PointSetting::magnetic(class_setting, member, MAGNETIC_POINT_GROUP_ORDER);
        Self {
            family: FamilyGroupMap::new(class_setting, point.group.elements()),
            point,
            change,
            unitary: OnceLock::new(),
            wyckoff: OnceLock::new(),
        }
    }
}

/// The settings of a black-and-white group, each a setting of its class with the time reversal
/// of each of its generators, computed from its standard setting as
/// [`MagneticPointGroup::settings`] describes, each with where its change from the standard setting
/// comes from: the cell that turns the standard setting into it, the identity for the standard
/// setting, and for a monoclinic group the changes of the settings of the class.
fn black_white_settings(group: BlackWhitePointGroup) -> Vec<BlackWhiteSetting> {
    let assignment = data::assignment(group);
    let class = assignment.class;
    let standard = class
        .setting(assignment.setting)
        .expect("the standard setting of a black-and-white group is a setting of its class");
    // The cells of the further bases by the conventional coordinate system of the standard setting.
    let turns: Vec<LatticeCell> = match standard.coordinate_system() {
        CoordinateSystem::Monoclinic => {
            // Unique axis b, c and a: the settings of the class, whose generators correspond; their
            // changes are those of the settings of the class, whose standard setting the group has.
            assert!(
                standard.is_standard(),
                "a monoclinic black-and-white group has the standard setting of its class"
            );
            return class
                .settings()
                .iter()
                .map(|&setting| (setting, assignment.reversed.into(), SettingChange::OfClass))
                .collect();
        }
        CoordinateSystem::Orthorhombic => OrthorhombicSetting::ALL[1..]
            .iter()
            .map(|&s| LatticeCell::OP(s))
            .collect(),
        // The cell C₁ of tP, a′ = a − b, b′ = a + b: the basis turned by 45° about c.
        CoordinateSystem::Tetragonal => vec![LatticeCell::TP(PrimitiveTetragonalCell::C1)],
        // The cell H₁ of hP, a′ = a − b, b′ = a + 2b: the basis turned by 30° about c.
        CoordinateSystem::Hexagonal => vec![LatticeCell::HP(HexagonalCell::H1)],
        CoordinateSystem::Triclinic | CoordinateSystem::Cubic => Vec::new(),
        CoordinateSystem::Rhombohedral => {
            unreachable!("the standard setting of a black-and-white group has hexagonal axes")
        }
    };
    // A group of the trigonal crystal system on rhombohedral axes as well.
    let rhombohedral = (class.crystal_system() == CrystalSystem::Trigonal)
        .then_some(LatticeCell::HR(RhombohedralCell::Rhombohedral));
    let cells: Vec<LatticeCell> = turns.into_iter().chain(rhombohedral).collect();
    let bases: Vec<_> = cells.iter().map(|cell| cell.basis()).collect();
    point_group::settings_in_bases(
        standard,
        assignment.reversed,
        &bases,
        MAGNETIC_POINT_GROUP_ORDER,
    )
    .into_iter()
    .map(|(setting, reversed, basis)| {
        let cell = basis.map(|i| cells[i]);
        (setting, reversed, SettingChange::InCell(cell))
    })
    .collect()
}

impl point_group::family::PointGroups<3> for Magnetic {
    type Key = MagneticPointGroup;
    const ORDER: usize = MAGNETIC_POINT_GROUP_ORDER;
}

#[cfg(test)]
mod tests;

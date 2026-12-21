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
    CoordinateChange, HexagonalCell, LatticeCell, OrthorhombicSetting, PrimitiveTetragonalCell,
    RhombohedralCell, UniqueAxis,
};
use crate::error::Result;
use crate::group::Products;
use crate::group::magnetic::Member;
use crate::op::{Magnetic, PointOp};
use crate::tolerances::MAGNETIC_POINT_GROUP_ORDER;
use std::sync::OnceLock;

/// A black-and-white point group (type III): a crystal class with half of its operations combined
/// with time reversal, one of the 58 of ITC Vol. D Table 1.5.2.3 (pp. 111–112), in its order.
///
/// A variant is named after the short Hermann–Mauguin symbol of the group by the rule of
/// [`CrystalClass`], with a prime `'` written `P`, after which a letter is upper case too.
///
/// The key names the group; its settings, operations and properties are asked of it as a
/// magnetic point group:
///
/// ```
/// use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
///
/// let group = MagneticPointGroup::from(BlackWhitePointGroup::_2PMPM);
/// assert_eq!(group.settings().len(), 6);
/// ```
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
    /// The crystal class: the group with time reversal dropped from every operation.
    pub const fn crystal_class(self) -> CrystalClass {
        data::assignment(self).class
    }
}

/// A magnetic point group: one of the 122 groups of type I, II or III (ITC Vol. D Table 1.2.6.12,
/// p. 66), in the order white, grey, black-and-white, each in the order of its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum MagneticPointGroup {
    /// The white group of a crystal class (type I): its operations, none combined with time
    /// reversal; one of the symmetries a magnetically ordered crystal can have.
    White(CrystalClass),
    /// The grey group of a crystal class (type II): every operation of the class, with and
    /// without time reversal; the symmetry of a crystal without magnetic order (ITC Vol. D
    /// eq. (1.5.2.1), p. 110).
    Grey(CrystalClass),
    /// A black-and-white group (type III).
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
    const QUALIFIERS: Option<&'static str> = <Self as sealed::Choice<CrystalClass>>::QUALIFIERS;

    fn refusal(self, key: MagneticPointGroup) -> Option<&'static str> {
        sealed::Choice::<CrystalClass>::refusal(self, key.crystal_class())
    }

    fn meets(self, setting: Setting<MagneticPointGroup>) -> bool {
        sealed::Choice::<CrystalClass>::meets(self, setting.family_group_map().setting())
    }

    fn of(setting: Setting<MagneticPointGroup>) -> Self {
        <Self as sealed::Choice<CrystalClass>>::of(setting.family_group_map().setting())
    }

    fn text(self) -> Option<&'static str> {
        sealed::Choice::<CrystalClass>::text(self)
    }

    fn read(qualifier: &str) -> Option<Self> {
        <Self as sealed::Choice<CrystalClass>>::read(qualifier)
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
            SettingChange::Standard => entry.point.change(CoordinateChange::identity),
            SettingChange::InCell(cell) => entry.point.change(|| {
                CoordinateChange::from_linear(cell.basis())
                    .expect("the basis of a cell is invertible")
            }),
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
    /// The white group of the class: the class read among the magnetic point groups.
    fn from(class: CrystalClass) -> Self {
        Self::White(class)
    }
}

impl From<BlackWhitePointGroup> for MagneticPointGroup {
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
    /// The identity: the standard setting of a black-and-white group of another system, which may
    /// be another setting of its class.
    Standard,
    /// The basis of a cell, the one that turns the standard setting of a black-and-white group
    /// into the setting.
    InCell(LatticeCell),
}

/// A setting of a black-and-white group: the setting of its class, the time reversal of each of
/// its generators, and where its change from the standard setting comes from
/// ([`black_white_settings`]).
type BlackWhiteSetting = (Setting<CrystalClass>, Box<[bool]>, SettingChange);

impl MagneticPointGroup {
    fn entry(self) -> &'static GroupEntry {
        GROUPS.get(self, GroupEntry::new)
    }

    /// The crystal class: the group with time reversal dropped from every operation.
    pub const fn crystal_class(self) -> CrystalClass {
        match self {
            Self::White(class) | Self::Grey(class) => class,
            Self::BlackWhite(group) => group.crystal_class(),
        }
    }

    /// The black-and-white point group (type III, ITA 2016 § 3.6.2.1, p. 852; one of the 58 of
    /// ITC Vol. D Table 1.5.2.3, pp. 111–112) that the group is, or `None` for a white group
    /// (type I) and a grey group (type II): on the black-and-white groups, the inverse of
    /// `MagneticPointGroup::from(BlackWhitePointGroup)`.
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

    /// Every setting, in the order of their indices.
    ///
    /// A white or grey group has the settings of its class. A black-and-white group has those of
    /// `docs/conventions.md`, "Settings": unique axis b, c and a for a monoclinic group; for an
    /// orthorhombic one the distinct images of the standard setting under the six orientations of
    /// ITA 2016 Table 1.5.4.4 (p. 98), in its column order; for a tetragonal one the standard
    /// setting and the standard setting turned by 45° about c, for a trigonal or hexagonal one by
    /// 30°, where the two differ; and for a trigonal one, last, the standard setting in
    /// rhombohedral axes.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The ITC standard setting, setting 1.
    pub fn standard_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            number: 1,
        }
    }

    /// The setting numbered `number`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) where the group has no setting
    /// of that number.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("MagneticPointGroup::setting", || {
            select(self.settings(), number)
        })
    }

    /// The setting `query` selects: of the settings its symbol names (every setting where it has
    /// none), the only one with its axes and unique axis, or the standard setting where several
    /// have them.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) for axes of a group that is neither
    /// trigonal nor hexagonal, a unique axis of a group that is not monoclinic, or axes no setting
    /// of the group has; [`Error::Parse`](crate::Error::Parse) for a symbol that names no setting
    /// of the group, or none with the axes and unique axis of the query.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("MagneticPointGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of operations.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().groups[0].point.group.order()
    }

    /// The crystal system: that of the crystal class.
    pub fn crystal_system(self) -> CrystalSystem {
        self.crystal_class().crystal_system()
    }

    /// The lattice systems on whose lattices the group acts: those of the crystal class
    /// ([`CrystalClass::lattice_systems`]).
    #[must_use]
    pub fn lattice_systems(self) -> &'static [LatticeSystem] {
        self.crystal_class().lattice_systems()
    }

    /// Whether the group contains the inversion without time reversal, so that its unitary
    /// subgroup ([`Setting::unitary_subgroup`]) is centrosymmetric: `m'm'm'`, which holds the
    /// inversion only combined with time reversal, is not centrosymmetric; its class `mmm` is.
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.standard_setting()
            .unitary_subgroup()
            .key()
            .is_centrosymmetric()
    }

    /// Whether the crystal class is polar: time reversal changes no polar vector.
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.crystal_class().is_polar()
    }

    /// Whether the crystal class is enantiomorphic: time reversal changes no handedness.
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.crystal_class().is_enantiomorphic()
    }

    /// The Laue class of the crystal class.
    pub fn laue_class(self) -> CrystalClass {
        self.crystal_class().laue_class()
    }
}

impl Setting<MagneticPointGroup> {
    fn entry(self) -> &'static SettingEntry {
        &self.key.entry().groups[usize::from(self.number) - 1]
    }

    /// The unique axis of a monoclinic group: that of the setting of its class
    /// ([`family_group_map`](Setting::family_group_map)).
    #[must_use]
    pub fn unique_axis(self) -> Option<UniqueAxis> {
        self.family_group_map().setting().unique_axis()
    }

    /// The axes of a trigonal or hexagonal group: those of the setting of its class
    /// ([`family_group_map`](Setting::family_group_map)).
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
        let change = basis.map_or(SettingChange::Standard, |i| SettingChange::InCell(cells[i]));
        (setting, reversed, change)
    })
    .collect()
}

impl point_group::family::PointGroups<3> for Magnetic {
    type Key = MagneticPointGroup;
    const ORDER: usize = MAGNETIC_POINT_GROUP_ORDER;
}

#[cfg(test)]
mod tests;

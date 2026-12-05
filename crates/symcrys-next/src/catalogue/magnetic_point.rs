//! The 122 magnetic point groups: the crystal classes as white groups, their grey groups and the
//! 58 black-and-white groups, with their settings and their operations with time reversal.

#![allow(clippy::used_underscore_items)]

mod data;

use super::{
    Cache, CatalogueKey, CrystalClass, CrystalSystem, LatticeAxes, LatticeSystem, Setting, sealed,
    select,
};
use crate::error::Result;
use crate::group::{Group, PointLaw};
use crate::lattice::{
    CoordinateChange, HexagonalCell, LatticeCell, OrthorhombicSetting, PrimitiveTetragonalCell,
    RhombohedralCell, UniqueAxis,
};
use crate::math::{Matrix, Rational};
use crate::op::{Magnetic, PointOp};
use crate::tolerances::MAGNETIC_POINT_GROUP_ORDER;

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
/// use symcrys_next::magnetic::{BlackWhitePointGroup, MagneticPointGroup};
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
    centrosymmetric: bool,
}

/// What the catalogue derives for one setting.
struct SettingEntry {
    class_setting: Setting<CrystalClass>,
    generators: Box<[PointOp<3, Magnetic>]>,
    group: Group<PointLaw<3, Magnetic>>,
}

static GROUPS: Cache<MagneticPointGroup, GroupEntry> = Cache::new();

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

    /// Every setting, in the order of their indices.
    ///
    /// A white or grey group has the settings of its class. A black-and-white group has those of
    /// `docs/conventions.md`, "Settings": unique axis b, c and a for a monoclinic group; for an
    /// orthorhombic one the distinct images of the default under the six orientations of ITA 2016
    /// Table 1.5.4.4 (p. 98), in its column order; for a tetragonal one the default and the
    /// default turned by 45° about c, for a trigonal or hexagonal one by 30°, where the two
    /// differ; and for a trigonal one, last, the default in rhombohedral axes.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The ITC default, setting 1.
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
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) where the group has no setting
    /// with that index.
    pub fn setting(self, index: usize) -> Result<Setting<Self>> {
        select(self.settings(), index)
    }

    /// The setting with the given axes, as the headlines of ITA 2016 Table 3.2.3.2 name them
    /// ("rhombohedral axes"): the only one, or the default where several have them (every setting
    /// of a trigonal group but the last, and every setting of a hexagonal group, has hexagonal
    /// axes). It chooses among all settings of the group; among those a symbol names, it is
    /// [`setting_named_with_axes`](Self::setting_named_with_axes).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) for a group that is neither trigonal nor
    /// hexagonal, or that has no setting with these axes.
    pub fn setting_with_axes(self, axes: LatticeAxes) -> Result<Setting<Self>> {
        const OPERATION: &str = "setting with axes";
        self.axes_apply(OPERATION)?;
        super::meeting(
            self.settings(),
            |s| s.axes().unwrap_or(LatticeAxes::Hexagonal) == axes,
            OPERATION,
        )
    }

    /// The setting with the given unique axis, as the headlines of ITA 2016 Table 3.2.3.2 name
    /// them ("unique axis c"). It chooses among all settings of the group; among those a symbol
    /// names, it is [`setting_named_with_unique_axis`](Self::setting_named_with_unique_axis).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) for a group that is not monoclinic;
    /// every monoclinic group has a setting with each unique axis.
    pub fn setting_with_unique_axis(self, axis: UniqueAxis) -> Result<Setting<Self>> {
        const OPERATION: &str = "setting with unique axis";
        self.unique_axis_applies(OPERATION)?;
        super::meeting(
            self.settings(),
            |s| s.unique_axis() == Some(axis),
            OPERATION,
        )
    }

    /// The setting of the group that `symbol` names (the key, the short or the full symbol of a
    /// setting), read as [`Setting<MagneticPointGroup>`](crate::Setting) reads it: a symbol several
    /// settings share names the default.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for a symbol that names no setting of the group;
    /// [`Error::Ambiguous`](crate::Error::Ambiguous) for a symbol of several settings without the
    /// default.
    pub fn setting_named(self, symbol: &str) -> Result<Setting<Self>> {
        self.named(symbol, |_| true, "")
    }

    /// The setting of the group that `symbol` names and that has the given axes: of the settings
    /// whose symbol it is, the only one with these axes, or the default where several have them.
    ///
    /// # Errors
    ///
    /// As [`setting_named`](Self::setting_named) and
    /// [`setting_with_axes`](Self::setting_with_axes);
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) where no setting of the group has these
    /// axes; [`Error::Parse`](crate::Error::Parse) where no setting the symbol names has them.
    pub fn setting_named_with_axes(self, symbol: &str, axes: LatticeAxes) -> Result<Setting<Self>> {
        const OPERATION: &str = "setting named with axes";
        self.axes_apply(OPERATION)?;
        // Axes no setting of the group has are refused as such, not as the symbol.
        if !self
            .settings()
            .iter()
            .any(|s| s.axes().unwrap_or(LatticeAxes::Hexagonal) == axes)
        {
            return Err(crate::Error::InvalidInput {
                operation: OPERATION,
                reason: "the group has no setting with these axes",
            });
        }
        let axes_name = match axes {
            LatticeAxes::Hexagonal => "hexagonal",
            LatticeAxes::Rhombohedral => "rhombohedral",
        };
        self.named(
            symbol,
            |s| s.axes().unwrap_or(LatticeAxes::Hexagonal) == axes,
            &format!(" with {axes_name} axes"),
        )
    }

    /// The setting of the group that `symbol` names and that has the given unique axis: of the
    /// settings whose symbol it is, the only one with this unique axis, or the default where
    /// several have it.
    ///
    /// # Errors
    ///
    /// As [`setting_named`](Self::setting_named) and
    /// [`setting_with_unique_axis`](Self::setting_with_unique_axis);
    /// [`Error::Parse`](crate::Error::Parse) where no setting the symbol names has this unique
    /// axis.
    pub fn setting_named_with_unique_axis(
        self,
        symbol: &str,
        axis: UniqueAxis,
    ) -> Result<Setting<Self>> {
        const OPERATION: &str = "setting named with unique axis";
        self.unique_axis_applies(OPERATION)?;
        self.named(
            symbol,
            |s| s.unique_axis() == Some(axis),
            &format!(" with unique axis {axis}"),
        )
    }

    /// The setting among those `symbol` names that `meets`, the criterion described by `criterion`
    /// (" with rhombohedral axes", empty for none).
    fn named(
        self,
        symbol: &str,
        meets: impl Fn(Setting<Self>) -> bool,
        criterion: &str,
    ) -> Result<Setting<Self>> {
        let named =
            crate::notation::settings_named(symbol, self, crate::notation::Family::Magnetic)?;
        super::named_meeting(
            self.settings(),
            symbol,
            &named,
            meets,
            |s| format!("{self} setting {} ({})", s.index(), s.full_symbol()),
            format!("the symbol of a setting of {self}{criterion}"),
        )
    }

    /// Refuses axes for a group that is neither trigonal nor hexagonal.
    fn axes_apply(self, operation: &'static str) -> Result<()> {
        if matches!(
            self.crystal_system(),
            CrystalSystem::Trigonal | CrystalSystem::Hexagonal
        ) {
            Ok(())
        } else {
            Err(crate::Error::InvalidInput {
                operation,
                reason: "axes apply to the trigonal and hexagonal groups",
            })
        }
    }

    /// Refuses a unique axis for a group that is not monoclinic.
    fn unique_axis_applies(self, operation: &'static str) -> Result<()> {
        if self.crystal_system() == CrystalSystem::Monoclinic {
            Ok(())
        } else {
            Err(crate::Error::InvalidInput {
                operation,
                reason: "a unique axis applies to the monoclinic groups",
            })
        }
    }

    /// The number of operations.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().groups[0].group.order()
    }

    /// The crystal system: that of the crystal class.
    pub fn crystal_system(self) -> CrystalSystem {
        self.crystal_class().crystal_system()
    }

    /// The lattice systems: those of the crystal class
    /// ([`CrystalClass::lattice_systems`]).
    #[must_use]
    pub fn lattice_systems(self) -> &'static [LatticeSystem] {
        self.crystal_class().lattice_systems()
    }

    /// Whether the group contains the inversion without time reversal: `m'm'm'`, which holds the
    /// inversion only combined with time reversal, is not centrosymmetric; its class `mmm` is.
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.entry().centrosymmetric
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
        &self.key.entry().groups[usize::from(self.index) - 1]
    }

    /// The operations of the setting as a group, for the analyses.
    pub(crate) fn group(self) -> &'static Group<PointLaw<3, Magnetic>> {
        &self.entry().group
    }

    /// The setting of the crystal class in the same frame: the one with the same operations
    /// without time reversal.
    pub fn class_setting(self) -> Setting<CrystalClass> {
        self.entry().class_setting
    }

    /// The unique axis of a monoclinic group: that of the setting of the class.
    #[must_use]
    pub fn unique_axis(self) -> Option<UniqueAxis> {
        self.class_setting().unique_axis()
    }

    /// The axes of a trigonal group: those of the setting of the class.
    #[must_use]
    pub fn axes(self) -> Option<LatticeAxes> {
        self.class_setting().axes()
    }

    /// The operations, as matrices W in the basis of the setting with their time reversal.
    ///
    /// Operation k of a white or black-and-white group is operation k of the setting of the class
    /// ([`class_setting`](Self::class_setting)) with its time reversal; a grey group lists the
    /// operations of the class, then the same ones combined with time reversal.
    #[must_use]
    pub fn operations(self) -> &'static [PointOp<3, Magnetic>] {
        self.entry().group.elements()
    }

    /// The generators: ITA's selected generators of the setting of the class, each with the time
    /// reversal it has in the group; for a grey group followed by time reversal `1'`.
    #[must_use]
    pub fn generators(self) -> &'static [PointOp<3, Magnetic>] {
        &self.entry().generators
    }
}

/// A setting of a black-and-white group: a setting of its class, and whether each of ITA's
/// selected generators of that setting is combined with time reversal.
#[derive(Debug, Clone, PartialEq)]
struct Frame {
    setting: Setting<CrystalClass>,
    reversed: Box<[bool]>,
}

impl Frame {
    fn generators(&self) -> Box<[PointOp<3, Magnetic>]> {
        self.setting
            .generators()
            .iter()
            .zip(&self.reversed)
            .map(|(g, &reversed)| magnetic(g, reversed))
            .collect()
    }
}

impl GroupEntry {
    fn new(key: MagneticPointGroup) -> Self {
        let groups: Box<[SettingEntry]> = match key {
            MagneticPointGroup::White(class) => class
                .settings()
                .iter()
                .map(|&s| {
                    SettingEntry::new(
                        s,
                        s.generators().iter().map(|g| magnetic(g, false)).collect(),
                    )
                })
                .collect(),
            MagneticPointGroup::Grey(class) => {
                let reversal = PointOp::new(Matrix::identity(), (), Magnetic(true))
                    .expect("the identity is unimodular");
                class
                    .settings()
                    .iter()
                    .map(|&s| {
                        let generators = s
                            .generators()
                            .iter()
                            .map(|g| magnetic(g, false))
                            .chain([reversal])
                            .collect();
                        SettingEntry::new(s, generators)
                    })
                    .collect()
            }
            MagneticPointGroup::BlackWhite(group) => black_white_frames(group)
                .into_iter()
                .map(|frame| SettingEntry::new(frame.setting, frame.generators()))
                .collect(),
        };
        let settings = (1..=groups.len())
            .map(|index| Setting {
                key,
                index: u8::try_from(index)
                    .expect("a magnetic point group has at most six settings"),
            })
            .collect();
        let centrosymmetric = groups[0].group.elements().iter().any(|op| {
            !op.reverses_time() && op.linear_part().rows() == &[[-1, 0, 0], [0, -1, 0], [0, 0, -1]]
        });
        Self {
            settings,
            groups,
            centrosymmetric,
        }
    }
}

impl SettingEntry {
    fn new(class_setting: Setting<CrystalClass>, generators: Box<[PointOp<3, Magnetic>]>) -> Self {
        Self {
            group: generate(&generators),
            class_setting,
            generators,
        }
    }
}

fn magnetic(op: &PointOp<3>, reversed: bool) -> PointOp<3, Magnetic> {
    PointOp::new(*op.linear_part(), (), Magnetic(reversed))
        .expect("an operation of a class is unimodular")
}

fn generate(generators: &[PointOp<3, Magnetic>]) -> Group<PointLaw<3, Magnetic>> {
    Group::from_generators(PointLaw::default(), generators, MAGNETIC_POINT_GROUP_ORDER)
        .expect("the generators of a magnetic point group generate it")
}

/// The settings of a black-and-white group, computed from its default as
/// [`MagneticPointGroup::settings`] describes.
fn black_white_frames(group: BlackWhitePointGroup) -> Vec<Frame> {
    let assignment = data::assignment(group);
    let class = assignment.class;
    let system = class.crystal_system();
    if system == CrystalSystem::Monoclinic {
        // Unique axis b, c and a: the settings of the class, whose generators correspond.
        return class
            .settings()
            .iter()
            .map(|&setting| Frame {
                setting,
                reversed: assignment.reversed.into(),
            })
            .collect();
    }
    let default = Frame {
        setting: class
            .setting(assignment.setting)
            .expect("the default of a black-and-white group is a setting of its class"),
        reversed: assignment.reversed.into(),
    };
    let operations = generate(&default.generators()).elements().to_vec();
    let turns: Vec<Matrix<Rational, 3>> = match system {
        CrystalSystem::Orthorhombic => OrthorhombicSetting::ALL[1..]
            .iter()
            .map(|s| {
                s.basis()
                    .to_rational()
                    .expect("a setting basis has entries ±1")
            })
            .collect(),
        // The cell C₁ of tP, a′ = a − b, b′ = a + b: the basis turned by 45° about c.
        CrystalSystem::Tetragonal => vec![LatticeCell::TP(PrimitiveTetragonalCell::C1).basis()],
        // The cell H₁ of hP, a′ = a − b, b′ = a + 2b: the basis turned by 30° about c.
        CrystalSystem::Trigonal | CrystalSystem::Hexagonal => {
            vec![LatticeCell::HP(HexagonalCell::H1).basis()]
        }
        CrystalSystem::Triclinic | CrystalSystem::Monoclinic | CrystalSystem::Cubic => Vec::new(),
    };
    let mut frames = vec![default];
    for basis in turns {
        let frame = frame_of(class, &image(&operations, basis), false)
            .expect("the default of a black-and-white group, turned, is a setting of its class");
        if !frames.contains(&frame) {
            frames.push(frame);
        }
    }
    if system == CrystalSystem::Trigonal {
        let basis = LatticeCell::HR(RhombohedralCell::Rhombohedral).basis();
        frames.push(frame_of(class, &image(&operations, basis), true).expect(
            "the default of a trigonal black-and-white group is a setting of its class in \
             rhombohedral axes",
        ));
    }
    frames
}

/// The operations in the basis `basis`, whose columns are its vectors in the current one.
fn image(
    operations: &[PointOp<3, Magnetic>],
    basis: Matrix<Rational, 3>,
) -> Vec<PointOp<3, Magnetic>> {
    let change = CoordinateChange::of_basis(basis).expect("the basis of a cell is invertible");
    operations
        .iter()
        .map(|op| {
            let changed = op
                .transformed(&change)
                .expect("the operations of the default keep the lattice of the cell");
            PointOp::new(*changed.linear_part(), (), changed.time_reversal())
                .expect("a changed operation is unimodular")
        })
        .collect()
}

/// The setting of `class`, in rhombohedral axes or not, whose operations are `operations` without
/// their time reversal, with the time reversal its generators have there.
fn frame_of(
    class: CrystalClass,
    operations: &[PointOp<3, Magnetic>],
    rhombohedral: bool,
) -> Option<Frame> {
    let find = |w: &Matrix<i64, 3>| operations.iter().find(|op| op.linear_part() == w);
    class.settings().iter().find_map(|&setting| {
        let own = setting.operations();
        let matches = (setting.axes() == Some(LatticeAxes::Rhombohedral)) == rhombohedral
            && own.len() == operations.len()
            && own.iter().all(|op| find(op.linear_part()).is_some());
        matches.then(|| Frame {
            setting,
            reversed: setting
                .generators()
                .iter()
                .map(|g| {
                    find(g.linear_part())
                        .expect("every operation of the setting is among the operations")
                        .reverses_time()
                })
                .collect(),
        })
    })
}

#[cfg(test)]
mod tests;

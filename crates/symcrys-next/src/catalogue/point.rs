//! The 32 crystal classes: their settings, their operations from ITA's selected generators, and
//! the properties those operations decide.

#![allow(clippy::used_underscore_items)]

mod cartesian;
mod data;
mod descriptions;
mod positions;
mod symbols;
mod tensors;

use super::point_group::{self, PointGroupKey, PointSetting, Properties, Requirement};
use super::{Cache, CatalogueKey, MagneticPointGroup, Setting, sealed, select};
use crate::error::Result;
use crate::group::{Group, PointLaw};
use crate::lattice::{BravaisLattice, CoordinateChange, UniqueAxis};
use crate::math::Matrix;
use crate::op::{NonMagnetic, PointOp};
use crate::tolerances::CRYSTAL_CLASS_ORDER;
use data::Source;

/// A crystal class: one of the 32 crystallographic point groups, in the order of ITA 2016 Table
/// 3.2.3.2 (pp. 745–769).
///
/// A variant is named after the short Hermann–Mauguin symbol of the class: an overbar is `Bar`,
/// `/` is `Over`, an identifier that would begin with a digit begins with `_`, and a letter is
/// upper case as the first letter of the symbol and as the first letter after `Bar` or `Over`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CrystalClass {
    /// `1`
    _1,
    /// `-1`
    Bar1,
    /// `2`
    _2,
    /// `m`
    M,
    /// `2/m`
    _2OverM,
    /// `222`
    _222,
    /// `mm2`
    Mm2,
    /// `mmm`
    Mmm,
    /// `4`
    _4,
    /// `-4`
    Bar4,
    /// `4/m`
    _4OverM,
    /// `422`
    _422,
    /// `4mm`
    _4Mm,
    /// `-42m`
    Bar42M,
    /// `4/mmm`
    _4OverMmm,
    /// `3`
    _3,
    /// `-3`
    Bar3,
    /// `32`
    _32,
    /// `3m`
    _3M,
    /// `-3m`
    Bar3M,
    /// `6`
    _6,
    /// `-6`
    Bar6,
    /// `6/m`
    _6OverM,
    /// `622`
    _622,
    /// `6mm`
    _6Mm,
    /// `-6m2`
    Bar6M2,
    /// `6/mmm`
    _6OverMmm,
    /// `23`
    _23,
    /// `m-3`
    MBar3,
    /// `432`
    _432,
    /// `-43m`
    Bar43M,
    /// `m-3m`
    MBar3M,
}

impl sealed::Key for CrystalClass {}

impl CatalogueKey for CrystalClass {
    const ALL: &'static [Self] = &[
        Self::_1,
        Self::Bar1,
        Self::_2,
        Self::M,
        Self::_2OverM,
        Self::_222,
        Self::Mm2,
        Self::Mmm,
        Self::_4,
        Self::Bar4,
        Self::_4OverM,
        Self::_422,
        Self::_4Mm,
        Self::Bar42M,
        Self::_4OverMmm,
        Self::_3,
        Self::Bar3,
        Self::_32,
        Self::_3M,
        Self::Bar3M,
        Self::_6,
        Self::Bar6,
        Self::_6OverM,
        Self::_622,
        Self::_6Mm,
        Self::Bar6M2,
        Self::_6OverMmm,
        Self::_23,
        Self::MBar3,
        Self::_432,
        Self::Bar43M,
        Self::MBar3M,
    ];

    fn ordinal(self) -> usize {
        self as usize
    }
}

impl sealed::Operations for CrystalClass {
    type Operation = PointOp<3>;

    fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        setting.entry().point.group.elements()
    }

    fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        &setting.entry().point.generators
    }

    fn settings_of(key: Self) -> &'static [Setting<Self>] {
        key.settings()
    }
}

impl PointGroupKey for CrystalClass {}

/// A crystal system (ITA 2016 Table 3.2.2.1, p. 738).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum CrystalSystem {
    /// Triclinic.
    Triclinic,
    /// Monoclinic.
    Monoclinic,
    /// Orthorhombic.
    Orthorhombic,
    /// Tetragonal.
    Tetragonal,
    /// Trigonal.
    Trigonal,
    /// Hexagonal.
    Hexagonal,
    /// Cubic.
    Cubic,
}

impl CrystalSystem {
    /// The crystal family (ITA 2016 Table 2.1.1.1, p. 143): the trigonal and the hexagonal systems
    /// form the hexagonal family, every other system the family of its name. Convention data: the
    /// classification of that table.
    pub const fn family(self) -> CrystalFamily {
        match self {
            Self::Triclinic => CrystalFamily::Triclinic,
            Self::Monoclinic => CrystalFamily::Monoclinic,
            Self::Orthorhombic => CrystalFamily::Orthorhombic,
            Self::Tetragonal => CrystalFamily::Tetragonal,
            Self::Trigonal | Self::Hexagonal => CrystalFamily::Hexagonal,
            Self::Cubic => CrystalFamily::Cubic,
        }
    }

    /// The lattice systems the classes of the system belong to (ITA 2016 § 1.3.4.4.2 and Table
    /// 1.3.4.1, p. 39): those of the Bravais lattices of the crystal system in ITA 2016 Table
    /// 2.1.1.1 (p. 143). A trigonal class belongs, depending on the basis, to the hexagonal (hP) or
    /// to the rhombohedral (hR) lattice system; every other class to the lattice system of the name
    /// of its crystal system. Convention data: lattice systems classify lattices, not point groups.
    #[must_use]
    pub const fn lattice_systems(self) -> &'static [LatticeSystem] {
        match self {
            Self::Triclinic => &[LatticeSystem::Triclinic],
            Self::Monoclinic => &[LatticeSystem::Monoclinic],
            Self::Orthorhombic => &[LatticeSystem::Orthorhombic],
            Self::Tetragonal => &[LatticeSystem::Tetragonal],
            Self::Trigonal => &[LatticeSystem::Hexagonal, LatticeSystem::Rhombohedral],
            Self::Hexagonal => &[LatticeSystem::Hexagonal],
            Self::Cubic => &[LatticeSystem::Cubic],
        }
    }
}

/// A crystal family (ITA 2016 Table 2.1.1.1, p. 143), with its symbol: a classification of the
/// crystal systems, one family per system, but the hexagonal family, which holds the trigonal and
/// the hexagonal system, whose lattices are those of the hexagonal and rhombohedral lattice
/// systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum CrystalFamily {
    /// Triclinic (anorthic), a.
    Triclinic,
    /// Monoclinic, m.
    Monoclinic,
    /// Orthorhombic, o.
    Orthorhombic,
    /// Tetragonal, t.
    Tetragonal,
    /// Hexagonal, h.
    Hexagonal,
    /// Cubic, c.
    Cubic,
}

/// A lattice system (ITA 2016 Table 1.3.4.1, p. 39): the Bravais lattices of one holohedry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum LatticeSystem {
    /// Triclinic (anorthic): aP.
    Triclinic,
    /// Monoclinic: mP, mS.
    Monoclinic,
    /// Orthorhombic: oP, oS, oF, oI.
    Orthorhombic,
    /// Tetragonal: tP, tI.
    Tetragonal,
    /// Hexagonal: hP.
    Hexagonal,
    /// Rhombohedral: hR.
    Rhombohedral,
    /// Cubic: cP, cF, cI.
    Cubic,
}

impl LatticeSystem {
    /// The seven lattice systems, in the order of ITA 2016 Table 1.3.4.1 (p. 39).
    pub const ALL: [Self; 7] = [
        Self::Triclinic,
        Self::Monoclinic,
        Self::Orthorhombic,
        Self::Tetragonal,
        Self::Hexagonal,
        Self::Rhombohedral,
        Self::Cubic,
    ];

    /// The Bravais lattices of the system (ITA 2016 Table 1.3.4.1, p. 39), in the order of
    /// [`BravaisLattice::ALL`]. Convention data: the classification of that table.
    #[must_use]
    pub const fn bravais_lattices(self) -> &'static [BravaisLattice] {
        use BravaisLattice as B;
        match self {
            Self::Triclinic => &[B::AP],
            Self::Monoclinic => &[B::MP, B::MS],
            Self::Orthorhombic => &[B::OP, B::OS, B::OI, B::OF],
            Self::Tetragonal => &[B::TP, B::TI],
            Self::Hexagonal => &[B::HP],
            Self::Rhombohedral => &[B::HR],
            Self::Cubic => &[B::CP, B::CI, B::CF],
        }
    }

    /// The holohedry, the point symmetry of the lattices of the system (ITA 2016 § 1.3.4.4.2 and
    /// Table 1.3.4.1, p. 39): of the classes that belong to the system
    /// ([`CrystalClass::lattice_systems`]), the one of the highest order: `-1`, `2/m`, `mmm`,
    /// `4/mmm`, `6/mmm` (hexagonal), `-3m` (rhombohedral), `m-3m`.
    ///
    /// ```
    /// use symcrys_next::crystal_classes::{CrystalClass, LatticeSystem};
    ///
    /// assert_eq!(LatticeSystem::Rhombohedral.holohedry(), CrystalClass::Bar3M);
    /// assert_eq!(LatticeSystem::Hexagonal.holohedry(), CrystalClass::_6OverMmm);
    /// ```
    ///
    /// A crystal system has no holohedry of its own (the trigonal system has two lattice systems),
    /// so the call does not compile:
    ///
    /// ```compile_fail
    /// use symcrys_next::crystal_classes::CrystalSystem;
    /// let _ = CrystalSystem::Trigonal.holohedry();
    /// ```
    ///
    /// # Panics
    ///
    /// Where no class or more than one of the highest order acts on the lattices of the system, a
    /// fault of the crate's data.
    pub fn holohedry(self) -> CrystalClass {
        let acting: Vec<CrystalClass> = CrystalClass::ALL
            .iter()
            .copied()
            .filter(|c| c.lattice_systems().contains(&self))
            .collect();
        let order = acting
            .iter()
            .map(|c| c.order())
            .max()
            .expect("classes act on the lattices of every lattice system");
        match acting
            .iter()
            .filter(|c| c.order() == order)
            .collect::<Vec<_>>()[..]
        {
            [&c] => c,
            _ => unreachable!("one class of the highest order acts on the lattices of {self:?}"),
        }
    }
}

/// The axes of a setting of a trigonal class (ITA 2016 Table 3.2.3.2, pp. 752–759).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum LatticeAxes {
    /// Hexagonal axes.
    Hexagonal,
    /// Rhombohedral axes.
    Rhombohedral,
}

/// What the catalogue derives for a crystal class, computed on first use.
struct ClassEntry {
    settings: Box<[Setting<CrystalClass>]>,
    groups: Box<[SettingEntry]>,
    properties: Properties<CrystalSystem>,
}

struct SettingEntry {
    point: PointSetting<3, NonMagnetic>,
    unique_axis: Option<UniqueAxis>,
    axes: Option<LatticeAxes>,
}

static CLASSES: Cache<CrystalClass, ClassEntry> = Cache::new();
static LAUE_CLASSES: Cache<CrystalClass, CrystalClass> = Cache::new();

/// The rules of the crystal systems of three dimensions, in their order: each system by its
/// minimum symmetry (ITA 2016 Table 2.1.1.1, p. 143), a rotoinversion counting as its rotation
/// and a reflection as the twofold rotation about its normal. Convention data: the classification
/// of that table.
pub(super) const SYSTEMS: &[(Requirement, CrystalSystem)] = &[
    (
        Requirement::Rotations {
            order: 3,
            more_than: 2,
        },
        CrystalSystem::Cubic,
    ),
    (
        Requirement::Rotations {
            order: 6,
            more_than: 0,
        },
        CrystalSystem::Hexagonal,
    ),
    (
        Requirement::Rotations {
            order: 3,
            more_than: 0,
        },
        CrystalSystem::Trigonal,
    ),
    (
        Requirement::Rotations {
            order: 4,
            more_than: 0,
        },
        CrystalSystem::Tetragonal,
    ),
    (
        Requirement::Rotations {
            order: 2,
            more_than: 2,
        },
        CrystalSystem::Orthorhombic,
    ),
    (
        Requirement::Rotations {
            order: 2,
            more_than: 0,
        },
        CrystalSystem::Monoclinic,
    ),
    (Requirement::Always, CrystalSystem::Triclinic),
];

impl CrystalClass {
    fn entry(self) -> &'static ClassEntry {
        CLASSES.get(self, ClassEntry::new)
    }

    /// The settings ITC prints, in the order of their indices.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The ITC default setting, setting 1.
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
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) where the class has no setting of
    /// that index.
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

    /// The setting of the class that `symbol` names (the key, the short or the full symbol of a
    /// setting), read as [`Setting<CrystalClass>`](crate::Setting) reads it: a symbol several
    /// settings share names the default.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for a symbol that names no setting of the class;
    /// [`Error::Ambiguous`](crate::Error::Ambiguous) for a symbol of several settings without the
    /// default.
    pub fn setting_named(self, symbol: &str) -> Result<Setting<Self>> {
        self.named(symbol, |_| true, "")
    }

    /// The setting of the class that `symbol` names and that has the given axes: of the settings
    /// whose symbol it is, the only one with these axes, or the default where several have them.
    ///
    /// ```
    /// use symcrys_next::crystal_classes::{CrystalClass, LatticeAxes};
    ///
    /// let m = CrystalClass::Bar3M;
    /// assert!(m.setting_named("-3m")?.is_default());
    /// let rhombohedral = m.setting_named_with_axes("−3m", LatticeAxes::Rhombohedral)?;
    /// assert_eq!(rhombohedral.axes(), Some(LatticeAxes::Rhombohedral));
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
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

    /// The setting of the class that `symbol` names and that has the given unique axis: of the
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
        let named = crate::notation::settings_named(
            symbol,
            MagneticPointGroup::White(self),
            crate::notation::Family::Classes,
        )?;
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
        self.entry().groups[0].point.group.order()
    }

    /// The crystal system: cubic with more than one threefold axis, hexagonal with a sixfold
    /// axis of rotation or rotoinversion, trigonal with one threefold axis, tetragonal with a
    /// fourfold axis, orthorhombic with three twofold axes (of rotation or normal to a mirror
    /// plane), monoclinic with one, triclinic otherwise.
    pub fn crystal_system(self) -> CrystalSystem {
        self.entry().properties.system
    }

    /// The lattice systems the class belongs to, those of its crystal system
    /// ([`CrystalSystem::lattice_systems`]): hexagonal and rhombohedral for a trigonal class.
    #[must_use]
    pub fn lattice_systems(self) -> &'static [LatticeSystem] {
        self.crystal_system().lattice_systems()
    }

    /// Whether the class contains the inversion −I.
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.entry().properties.centrosymmetric
    }

    /// Whether a direction is fixed by every operation: the 10 polar classes, which allow a
    /// property vector such as the pyroelectric one (ITA 2016 Table 3.2.2.1, p. 738).
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.entry().properties.polar
    }

    /// Whether every operation is a rotation: the 11 enantiomorphic classes, whose crystals occur
    /// in a right- and a left-handed form (ITA 2016 Table 3.2.2.1, p. 738).
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.entry().properties.enantiomorphic
    }

    /// The Laue class: the class one of whose settings has the operations of the default setting
    /// together with their products with the inversion −I (ITA 2016 § 3.2.1.1, p. 720).
    ///
    /// # Panics
    ///
    /// Where the catalogue lacks that class, a fault of the crate's data.
    pub fn laue_class(self) -> Self {
        *LAUE_CLASSES.get(self, point_group::laue_class)
    }

    /// The Schoenflies symbol of the class, vocabulary of the class data.
    pub(crate) fn schoenflies_name(self) -> &'static str {
        data::schoenflies(self)
    }
}

impl Setting<CrystalClass> {
    fn entry(self) -> &'static SettingEntry {
        &self.key.entry().groups[usize::from(self.index) - 1]
    }

    /// The setting this one is derived from by a change of basis, and the basis P of this one in
    /// that one (a vector x′ here is P·x′ there); none for a setting ITA prints.
    pub(crate) fn derivation(self) -> Option<(Setting<CrystalClass>, Matrix<i64, 3>)> {
        match data::settings(self.key)[usize::from(self.index) - 1] {
            Source::Printed(_) => None,
            Source::Changed { from, basis } => Some((
                self.key
                    .setting(from)
                    .expect("a setting is derived from one of its class"),
                basis.basis(),
            )),
        }
    }

    /// The operations of the setting as a group, for the analyses.
    pub(crate) fn group(self) -> &'static Group<PointLaw<3, NonMagnetic>> {
        &self.entry().point.group
    }

    /// Whether the setting writes faces with Bravais–Miller indices: hexagonal axes.
    pub(crate) fn bravais_miller(self) -> bool {
        matches!(
            self.key.crystal_system(),
            CrystalSystem::Trigonal | CrystalSystem::Hexagonal
        ) && self.axes() != Some(LatticeAxes::Rhombohedral)
    }

    /// The unique axis of a setting of a monoclinic class: the basis vector along the twofold
    /// axis of rotation or normal to the mirror plane.
    #[must_use]
    pub fn unique_axis(self) -> Option<UniqueAxis> {
        self.entry().unique_axis
    }

    /// The axes of a setting of a trigonal class: hexagonal where c is the threefold axis,
    /// rhombohedral otherwise.
    #[must_use]
    pub fn axes(self) -> Option<LatticeAxes> {
        self.entry().axes
    }
}

impl ClassEntry {
    fn new(class: CrystalClass) -> Self {
        let data = data::settings(class);
        let mut generators: Vec<Box<[PointOp<3>]>> = Vec::with_capacity(data.len());
        for setting in data {
            let list = match *setting {
                Source::Printed(matrices) => matrices.iter().map(|&w| operation(w)).collect(),
                Source::Changed { from, basis } => {
                    let change = CoordinateChange::of_basis(
                        basis
                            .basis()
                            .to_rational()
                            .expect("a setting basis has entries ±1"),
                    )
                    .expect("a setting basis is invertible");
                    generators[from - 1]
                        .iter()
                        .map(|g| {
                            g.transformed(&change)
                                .expect("a setting basis keeps the lattice of a class")
                        })
                        .collect()
                }
            };
            generators.push(list);
        }
        let groups: Box<[SettingEntry]> = generators
            .into_iter()
            .map(|generators| {
                let point = PointSetting::generated(generators, CRYSTAL_CLASS_ORDER);
                let system = point_group::crystal_system(point.matrices(), SYSTEMS);
                SettingEntry {
                    unique_axis: (system == CrystalSystem::Monoclinic).then(|| unique_axis(&point)),
                    axes: (system == CrystalSystem::Trigonal).then(|| axes(&point)),
                    point,
                }
            })
            .collect();
        let settings = (1..=groups.len())
            .map(|index| Setting {
                key: class,
                index: u8::try_from(index).expect("a class has at most three settings"),
            })
            .collect();
        Self {
            settings,
            properties: Properties::of(&groups[0].point, SYSTEMS),
            groups,
        }
    }
}

fn operation(w: Matrix<i64, 3>) -> PointOp<3> {
    PointOp::new(w, (), NonMagnetic).expect("the generators of a class are unimodular")
}

/// The unique axis of a monoclinic class: the basis vector along the axis of its twofold rotation
/// or the normal of its mirror, its principal axis, named as [`UniqueAxis`] names the basis vectors
/// of three dimensions.
fn unique_axis(point: &PointSetting<3, NonMagnetic>) -> UniqueAxis {
    let axis = point_group::first_axis(point.matrices())
        .and_then(|axis| point_group::basis_vector(&axis))
        .expect("a monoclinic class keeps one basis vector");
    match axis {
        0 => UniqueAxis::A,
        1 => UniqueAxis::B,
        2 => UniqueAxis::C,
        _ => unreachable!("a basis vector of three dimensions has an index below 3"),
    }
}

/// Hexagonal axes where the threefold rotations of a trigonal class keep c, rhombohedral
/// otherwise.
fn axes(point: &PointSetting<3, NonMagnetic>) -> LatticeAxes {
    let keeps_c = point_group::axes_of_order(point.matrices(), 3)
        .iter()
        .all(|axis| axis.and_then(|a| point_group::basis_vector(&a)) == Some(2));
    if keeps_c {
        LatticeAxes::Hexagonal
    } else {
        LatticeAxes::Rhombohedral
    }
}

#[cfg(test)]
mod tests;

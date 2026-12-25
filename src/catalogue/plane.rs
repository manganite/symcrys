//! The 17 plane groups and the 10 plane point groups: their settings, their operations from ITA's
//! selected generators, and the properties those operations decide; the asymmetric unit of each
//! plane group as convention data; the four crystal systems of the plane; and the four lattice
//! systems of the plane with their Bravais lattices and holohedries, whose metrics give the
//! restrictions on the cells.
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
pub(super) mod data;
mod descriptions;
mod forms;
mod positions;
mod symbols;

use std::fmt;
use std::str::FromStr;

use super::affine_group::{self, AffineGroupKey, AffineSetting};
use super::point_group::{self, PointGroupKey, PointSetting, Properties, Requirement};
use super::{Cache, CatalogueKey, CoordinateSystems, Setting, SettingQuery, sealed, select};
use crate::analysis::wyckoff::{Conventions, Letters, SetOrder, Symbol};
use crate::analysis::{AsymmetricUnit, Inequality};
use crate::basis::PlaneBravaisLattice;
use crate::error::{Error, Result};
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::math::{Rational, Vector};
use crate::notation::names::read_name;
use crate::op::{AffineOp, NonMagnetic, PointOp};
use crate::tolerances::{PLANE_GROUP_ORDER, PLANE_POINT_GROUP_ORDER};

/// One of the 17 plane groups, the space groups of the plane.
///
/// Operations, Wyckoff positions, symmetry elements and the asymmetric unit are asked of its one
/// setting ([`standard_setting`](Self::standard_setting)). A variant is named after the symbol, its
/// lattice letter in upper case: `P2mg`. Made from its symbol, `"p2mg".parse()`. `Ord` compares the
/// groups by their number.
///
/// # Printed source
///
/// ITA 2016 Chapter 2.2 (pp. 176–192), the tables of the 17 groups.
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

impl sealed::Choices for PlaneGroup {
    type Choice = ();
}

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

    fn change_from_standard_of(
        setting: Setting<Self>,
    ) -> &'static <Self::Operation as sealed::Changes>::Change {
        &setting.entry().affine.change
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
            symbol: Symbol::oriented(setting.coordinate_system(), SetOrder::Kind),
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

/// One of the 10 plane point groups, the crystallographic point groups of the plane.
///
/// It names the group, not its orientation: `3m1` and `31m` are the group `3m`. Operations,
/// positions and edge forms are asked of one of its settings
/// ([`standard_setting`](Self::standard_setting), [`settings`](Self::settings)). A variant is named
/// after the symbol, with `_` before a first digit: `_2Mm`. Made from its symbol, `"2mm".parse()`.
/// `Ord` compares the groups from oblique to hexagonal.
///
/// # Printed source
///
/// ITA 2016 Table 3.2.3.1 (pp. 742–744), with the Wyckoff positions and edge forms of each group.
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

impl sealed::Choices for PlanePointGroup {
    type Choice = ();
}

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

    fn change_from_standard_of(
        setting: Setting<Self>,
    ) -> &'static <Self::Operation as sealed::Changes>::Change {
        // The change of the data, computed on first use.
        setting.entry().change(|| {
            data::plane_point_group(setting.key)[usize::from(setting.number) - 1].change()
        })
    }
}

impl PointGroupKey for PlanePointGroup {}

impl CoordinateSystems for PlanePointGroup {
    type CoordinateSystem = PlaneCoordinateSystem;

    /// That of the crystal family of the group.
    fn coordinate_system_of(setting: Setting<Self>) -> PlaneCoordinateSystem {
        setting
            .key()
            .crystal_system()
            .crystal_family()
            .coordinate_system()
    }
}

impl point_group::Holohedries for PlanePointGroup {
    type System = PlaneLatticeSystem;

    fn lattice_systems_of(key: Self) -> &'static [PlaneLatticeSystem] {
        key.lattice_systems()
    }
}

/// A crystal system of the plane: the plane point groups that act on the same kinds of lattices.
///
/// [`PlanePointGroup::crystal_system`] gives the crystal system of a plane point group,
/// [`PlaneGroup::crystal_system`] that of a plane group. Made from its name,
/// `"rectangular".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    /// The four crystal systems of the plane, from oblique to hexagonal. `Ord` compares them in
    /// this order.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalSystem;
    ///
    /// assert_eq!(PlaneCrystalSystem::ALL.len(), 4);
    /// assert_eq!(PlaneCrystalSystem::ALL[0], PlaneCrystalSystem::Oblique);
    /// ```
    pub const ALL: [Self; 4] = [
        Self::Oblique,
        Self::Rectangular,
        Self::Square,
        Self::Hexagonal,
    ];

    /// The crystal family, in the plane the one of the same name.
    // Convention data: the classification of ITA 2016 Table 2.1.1.1, p. 143.
    pub const fn crystal_family(self) -> PlaneCrystalFamily {
        match self {
            Self::Oblique => PlaneCrystalFamily::Oblique,
            Self::Rectangular => PlaneCrystalFamily::Rectangular,
            Self::Square => PlaneCrystalFamily::Square,
            Self::Hexagonal => PlaneCrystalFamily::Hexagonal,
        }
    }

    /// The lattice systems on whose lattices the groups of the system act: in the plane one, of the
    /// same name.
    // Convention data: the classification of ITA 2016 Table 2.1.1.1, p. 143.
    #[must_use]
    pub const fn lattice_systems(self) -> &'static [PlaneLatticeSystem] {
        match self {
            Self::Oblique => &[PlaneLatticeSystem::Oblique],
            Self::Rectangular => &[PlaneLatticeSystem::Rectangular],
            Self::Square => &[PlaneLatticeSystem::Square],
            Self::Hexagonal => &[PlaneLatticeSystem::Hexagonal],
        }
    }
}

impl fmt::Display for PlaneCrystalSystem {
    /// Writes the name in lower case: `oblique`, `rectangular`, `square` or `hexagonal`.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalSystem;
    ///
    /// assert_eq!(PlaneCrystalSystem::Rectangular.to_string(), "rectangular");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Oblique => "oblique",
            Self::Rectangular => "rectangular",
            Self::Square => "square",
            Self::Hexagonal => "hexagonal",
        })
    }
}

impl FromStr for PlaneCrystalSystem {
    type Err = Error;

    /// Reads the name, such as `rectangular`, in any case and with white space around it.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalSystem;
    ///
    /// assert_eq!("square".parse::<PlaneCrystalSystem>()?, PlaneCrystalSystem::Square);
    /// assert_eq!(" Oblique ".parse::<PlaneCrystalSystem>()?, PlaneCrystalSystem::Oblique);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("PlaneCrystalSystem::from_str", || {
            read_name(text, &Self::ALL, &[], "a crystal system of the plane")
        })
    }
}

/// A kind of conventional coordinate system of the plane (ITA 2016 Table 2.1.1.1, p. 143, block
/// "Two dimensions", and § 2.1.1.2, p. 144): one for each crystal family. It fixes the restrictions
/// on the parameters of the conventional cell, the symmetry directions along which the symbols
/// read after the rotation point, the Cartesian basis and the Bravais–Miller indices of the
/// hexagonal one. The counterpart of [`CoordinateSystem`](super::point::CoordinateSystem) in
/// space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlaneCoordinateSystem {
    /// Of the oblique crystal family.
    Oblique,
    /// Of the rectangular crystal family, γ = 90°.
    Rectangular,
    /// Of the square crystal family, a = b, γ = 90°.
    Square,
    /// Of the hexagonal crystal family, a = b, γ = 120°.
    Hexagonal,
}

impl PlaneCrystalFamily {
    /// The kind of conventional coordinate system of the crystal family, its counterpart.
    pub(crate) const fn coordinate_system(self) -> PlaneCoordinateSystem {
        match self {
            Self::Oblique => PlaneCoordinateSystem::Oblique,
            Self::Rectangular => PlaneCoordinateSystem::Rectangular,
            Self::Square => PlaneCoordinateSystem::Square,
            Self::Hexagonal => PlaneCoordinateSystem::Hexagonal,
        }
    }
}

/// A crystal family of the plane, which is one crystal system of the same name.
///
/// Made from its name, `"rectangular".parse()`; `monoclinic`, `orthorhombic` and `tetragonal`, the
/// names of the corresponding crystal families of space, are read as oblique, rectangular and
/// square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum PlaneCrystalFamily {
    /// Oblique (monoclinic), m.
    Oblique,
    /// Rectangular (orthorhombic), o.
    Rectangular,
    /// Square (tetragonal), t.
    Square,
    /// Hexagonal, h.
    Hexagonal,
}

impl PlaneCrystalFamily {
    /// The four crystal families of the plane, from oblique to hexagonal. `Ord` compares them in
    /// this order.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalFamily;
    ///
    /// assert_eq!(PlaneCrystalFamily::ALL.len(), 4);
    /// assert_eq!(PlaneCrystalFamily::ALL[0], PlaneCrystalFamily::Oblique);
    /// ```
    pub const ALL: [Self; 4] = [
        Self::Oblique,
        Self::Rectangular,
        Self::Square,
        Self::Hexagonal,
    ];

    /// The symbol, `m`, `o`, `t` or `h`, with which the symbols of its Bravais lattices begin.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalFamily;
    ///
    /// assert_eq!(PlaneCrystalFamily::Oblique.symbol(), "m");
    /// assert_eq!(PlaneCrystalFamily::Square.symbol(), "t");
    /// ```
    // Vocabulary: the symbols of ITA 2016 Table 2.1.1.1 (p. 143, block "Two dimensions").
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Oblique => "m",
            Self::Rectangular => "o",
            Self::Square => "t",
            Self::Hexagonal => "h",
        }
    }
}

impl fmt::Display for PlaneCrystalFamily {
    /// Writes the name in lower case: `oblique`, `rectangular`, `square` or `hexagonal`.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalFamily;
    ///
    /// assert_eq!(PlaneCrystalFamily::Oblique.to_string(), "oblique");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Oblique => "oblique",
            Self::Rectangular => "rectangular",
            Self::Square => "square",
            Self::Hexagonal => "hexagonal",
        })
    }
}

impl FromStr for PlaneCrystalFamily {
    type Err = Error;

    /// Reads the name, such as `rectangular`, in any case and with white space around it;
    /// `monoclinic`, `orthorhombic` and `tetragonal`, the names of the corresponding crystal
    /// families of space, are read as oblique, rectangular and square.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalFamily;
    ///
    /// assert_eq!("rectangular".parse::<PlaneCrystalFamily>()?, PlaneCrystalFamily::Rectangular);
    /// assert_eq!("Monoclinic".parse::<PlaneCrystalFamily>()?, PlaneCrystalFamily::Oblique);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("PlaneCrystalFamily::from_str", || {
            read_name(
                text,
                &Self::ALL,
                &[
                    ("monoclinic", Self::Oblique),
                    ("orthorhombic", Self::Rectangular),
                    ("tetragonal", Self::Square),
                ],
                "a crystal family of the plane",
            )
        })
    }
}

/// A lattice system of the plane: the Bravais lattices that have the same point symmetry, the
/// holohedry.
///
/// A crystal of the plane is classified by its own symmetry, in a [`PlaneCrystalSystem`]; it has a
/// lattice of the lattice system of the same name. Made from its name, `"rectangular".parse()`.
// ITA counts four (ITA 2016 § 1.3.4.4.2, p. 39) and names them in no table of their own; the names
// are those of `docs/process/conventions.md`, "Keys", with their anchors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum PlaneLatticeSystem {
    /// Oblique: mp.
    Oblique,
    /// Rectangular: op, oc.
    Rectangular,
    /// Square: tp.
    Square,
    /// Hexagonal: hp.
    Hexagonal,
}

impl PlaneLatticeSystem {
    /// The four lattice systems, from oblique to hexagonal. `Ord` compares them in this order.
    pub const ALL: [Self; 4] = [
        Self::Oblique,
        Self::Rectangular,
        Self::Square,
        Self::Hexagonal,
    ];

    /// The Bravais lattices of the system, such as `op` and `oc` of the rectangular one.
    // Convention data: the classification of ITA 2016 Table 2.1.1.1, p. 143.
    #[must_use]
    pub const fn bravais_lattices(self) -> &'static [PlaneBravaisLattice] {
        use PlaneBravaisLattice as B;
        match self {
            Self::Oblique => &[B::Mp],
            Self::Rectangular => &[B::Op, B::Oc],
            Self::Square => &[B::Tp],
            Self::Hexagonal => &[B::Hp],
        }
    }

    /// The holohedry, the point symmetry of the lattices of the system: `2`, `2mm`, `4mm` or `6mm`.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlanePointGroup;
    /// use symcrys::lattices::PlaneLatticeSystem;
    ///
    /// assert_eq!(PlaneLatticeSystem::Oblique.holohedry(), PlanePointGroup::_2);
    /// assert_eq!(PlaneLatticeSystem::Hexagonal.holohedry(), PlanePointGroup::_6Mm);
    /// ```
    // Of the plane point groups that act on the lattices of the system, the one of the highest order
    // (ITA 2016 § 1.3.4.4.2, p. 39; Table 3.1.1.1 (a), p. 699; the groups in full boxes of Table
    // 2.1.1.1, p. 143); it panics where none or more than one is, a fault of the data of the
    // catalogue.
    pub fn holohedry(self) -> PlanePointGroup {
        point_group::holohedry(&[self])
    }
}

impl fmt::Display for PlaneLatticeSystem {
    /// Writes the name in lower case: `oblique`, `rectangular`, `square` or `hexagonal`.
    ///
    /// ```
    /// use symcrys::lattices::PlaneLatticeSystem;
    ///
    /// assert_eq!(PlaneLatticeSystem::Square.to_string(), "square");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Oblique => "oblique",
            Self::Rectangular => "rectangular",
            Self::Square => "square",
            Self::Hexagonal => "hexagonal",
        })
    }
}

impl FromStr for PlaneLatticeSystem {
    type Err = Error;

    /// Reads the name, such as `rectangular`, in any case and with white space around it.
    ///
    /// ```
    /// use symcrys::lattices::PlaneLatticeSystem;
    ///
    /// assert_eq!("hexagonal".parse::<PlaneLatticeSystem>()?, PlaneLatticeSystem::Hexagonal);
    /// assert_eq!("RECTANGULAR".parse::<PlaneLatticeSystem>()?, PlaneLatticeSystem::Rectangular);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("PlaneLatticeSystem::from_str", || {
            read_name(text, &Self::ALL, &[], "a lattice system of the plane")
        })
    }
}

/// What the catalogue derives for a plane group from its data, computed on first use.
struct GroupEntry {
    settings: [Setting<PlaneGroup>; 1],
    affine: AffineSetting<2>,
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
static PATTERSON: Cache<PlaneGroup, PlaneGroup> = Cache::new();
static POINT_GROUPS: Cache<PlanePointGroup, PointEntry> = Cache::new();
static LAUE_CLASSES: Cache<PlanePointGroup, PlanePointGroup> = Cache::new();

impl PlaneGroup {
    fn entry(self) -> &'static GroupEntry {
        GROUPS.get(self, GroupEntry::new)
    }

    /// The settings of the group: one, the standard setting.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The standard setting, the only one.
    pub fn standard_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            number: 1,
        }
    }

    /// The setting with a given number: 1, the only one.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`] for a number that no setting of the group has.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("PlaneGroup::setting", || select(self.settings(), number))
    }

    /// The one setting of the group, for a symbol of the group, short or full, or without one.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol that is not one of the group.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("PlaneGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of the group, 1 (`p1`) to 17 (`p6mm`).
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The crystal system: hexagonal with a threefold or sixfold rotation, square with a fourfold
    /// one, rectangular with a reflection or glide reflection, oblique otherwise.
    pub fn crystal_system(self) -> PlaneCrystalSystem {
        self.standard_setting().point_group().key().crystal_system()
    }

    /// The Bravais lattice of the group: `oc` for `cm` and `c2mm`, the primitive one of its crystal
    /// system for the others.
    ///
    /// # Panics
    ///
    /// Never: every plane group has a Bravais lattice.
    // The code would panic where the crystal system had not one lattice system, or that no Bravais
    // lattice of the centring, a fault of the data.
    pub fn bravais_lattice(self) -> PlaneBravaisLattice {
        let centred = !self.centring_translations().is_empty();
        let [lattice_system] = self.crystal_system().lattice_systems() else {
            unreachable!("a crystal system of the plane has one lattice system")
        };
        *lattice_system
            .bravais_lattices()
            .iter()
            .find(|b| b.is_centred() == centred)
            .expect("the lattice system of a plane group has a Bravais lattice of its centring")
    }

    /// The Patterson symmetry, that of the map of interatomic vectors of a structure with this
    /// group: the symmorphic group with the lattice of the group and with its Laue class as point
    /// group; `p2mm` for `p2mg`, `c2mm` for `cm`, `p6mm` for `p3m1`.
    // ITA 2016 § 2.1.3.5, p. 152. A group is symmorphic where with each operation (W, w) it holds
    // (W, 0). It panics where not exactly one symmorphic group of the family has the Laue class, a
    // fault of the data.
    pub fn patterson_symmetry(self) -> PlaneGroup {
        *PATTERSON.get(self, affine_group::patterson_symmetry)
    }

    /// The centring translations of the conventional cell besides (0, 0): (1/2, 1/2) for `cm` and
    /// `c2mm`, none for the others.
    #[must_use]
    pub fn centring_translations(self) -> &'static [Vector<Rational, 2>] {
        self.standard_setting().centring()
    }
}

impl Setting<PlaneGroup> {
    fn entry(self) -> &'static GroupEntry {
        self.key.entry()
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

    /// The settings of the group, the standard setting first, in the order of their numbers.
    ///
    /// `3m` has two, `3m1`, whose mirror lines are normal to a, b and a + b, and `31m`, whose
    /// mirror lines lie along them. `m` has two, `m`, whose mirror line lies along b, and `11m`,
    /// whose mirror line lies along a, the orientation of the frieze groups `p11m` and `p11g`.
    /// Every other group has one.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The standard setting, setting 1.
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
    /// [`Error::UnknownSetting`] for a number that no setting of the group has.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("PlanePointGroup::setting", || {
            select(self.settings(), number)
        })
    }

    /// The setting of a symbol, that of the group or of one of its settings, short or full; the
    /// standard setting where several have the symbol, or without one.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol that is not one of the group.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("PlanePointGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of operations of the group.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().groups[0].group.order()
    }

    /// The crystal system: hexagonal with a threefold or sixfold rotation, square with a fourfold
    /// one, rectangular with a reflection, oblique otherwise.
    pub fn crystal_system(self) -> PlaneCrystalSystem {
        self.entry().properties.system
    }

    /// The lattice systems on whose lattices the group acts: one, that of its crystal system.
    #[must_use]
    pub fn lattice_systems(self) -> &'static [PlaneLatticeSystem] {
        self.crystal_system().lattice_systems()
    }

    /// Whether the group contains the twofold rotation, which is the inversion of the plane: `2`,
    /// `2mm`, `4`, `4mm`, `6` and `6mm`.
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.entry().properties.centrosymmetric
    }

    /// Whether there is a direction of the plane that every operation leaves unchanged: `1` and
    /// `m`.
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.entry().properties.polar
    }

    /// Whether the group contains rotations only, so that its patterns can occur in two forms,
    /// mirror images of each other: `1`, `2`, `4`, `3` and `6`.
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.entry().properties.enantiomorphic
    }

    /// The Laue class, the group with the twofold rotation added, which is the inversion of the
    /// plane: `2`, `2mm`, `4`, `4mm`, `6` or `6mm`.
    // ITA 2016 § 3.2.1.1, p. 720; the Laue classes of the plane, Table 2.1.1.1, p. 143. It
    // panics where the catalogue lacks the group, a fault of its data.
    pub fn laue_class(self) -> Self {
        *LAUE_CLASSES.get(self, point_group::laue_class)
    }
}

impl Setting<PlanePointGroup> {
    fn entry(self) -> &'static PointSetting<2, NonMagnetic> {
        &self.key.entry().groups[usize::from(self.number) - 1]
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
        Self {
            settings: [key.standard_setting()],
            affine,
        }
    }
}

impl PointEntry {
    fn new(key: PlanePointGroup) -> Self {
        let groups: Box<[_]> = data::plane_point_group(key)
            .iter()
            .map(|setting| {
                let generators = setting
                    .generators
                    .iter()
                    .map(|&w| PointOp::new(w, (), NonMagnetic).expect(DATA))
                    .collect();
                PointSetting::generated(generators, PLANE_POINT_GROUP_ORDER)
            })
            .collect();
        let settings = (1..=groups.len())
            .map(|number| Setting {
                key,
                number: u8::try_from(number).expect("a plane point group has at most two settings"),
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

impl point_group::family::PointGroups<2> for NonMagnetic {
    type Key = PlanePointGroup;
    const ORDER: usize = PLANE_POINT_GROUP_ORDER;
}

impl affine_group::family::SpaceGroups<2> for NonMagnetic {
    type Key = PlaneGroup;
}

#[cfg(test)]
mod tests;

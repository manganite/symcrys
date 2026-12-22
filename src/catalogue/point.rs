//! The 32 crystal classes: their settings, their operations from ITA's selected generators, and
//! the properties those operations decide.

#![allow(clippy::used_underscore_items)]

mod cartesian;
mod data;
mod descriptions;
mod forms;
mod positions;
pub(crate) mod symbols;
mod tensors;

use std::fmt;
use std::str::FromStr;

use super::point_group::{self, PointGroupKey, PointSetting, Properties, Requirement};
use super::{Cache, CatalogueKey, CoordinateSystems, Setting, SettingQuery, sealed, select};
use crate::basis::{BravaisLattice, LatticeCell, UniqueAxis};
use crate::error::{Error, Result};
use crate::group::{Group, PointLaw};
use crate::math::Matrix;
use crate::notation::names::read_name;
use crate::op::{NonMagnetic, PointOp};
use crate::tolerances::CRYSTAL_CLASS_ORDER;
use data::Source;

/// One of the 32 crystal classes, the crystallographic point groups of space.
///
/// It names the class, not its orientation: `-6m2` and `-62m` are one class. Operations, positions,
/// crystal forms and tensors are asked of one of its settings
/// ([`standard_setting`](Self::standard_setting), [`settings`](Self::settings)). A variant is named
/// after the symbol, with `Bar` for an overbar, `Over` for `/`, and `_` before a first digit:
/// `Bar42M`, `_4OverMmm`. Made from its symbol, `"4/mmm".parse()`. `Ord` compares the classes from
/// triclinic to cubic.
///
/// # Printed source
///
/// ITA 2016 Table 3.2.3.2 (pp. 745–769), with the Wyckoff positions and crystal forms of each
/// class.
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

impl sealed::Choices for CrystalClass {
    type Choice = AxesChoice;
}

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

    fn change_from_standard_of(
        setting: Setting<Self>,
    ) -> &'static <Self::Operation as sealed::Changes>::Change {
        // The change of the data, computed on first use: the identity for the standard setting,
        // the basis of the cell of a printed setting, and for a setting derived from another the
        // change of that one followed by the basis of the derivation.
        setting.entry().point.change(|| {
            match data::settings(setting.key)[usize::from(setting.number) - 1] {
                Source::Printed { basis, .. } => {
                    point_group::change_to_basis(basis.map(LatticeCell::basis))
                }
                Source::Changed { .. } => {
                    let (from, basis) = setting
                        .derivation()
                        .expect("a setting derived from another has its derivation");
                    let basis = point_group::change_to_basis(Some(
                        basis.to_rational().expect("a setting basis has entries ±1"),
                    ));
                    from.change_from_standard()
                        .then(&basis)
                        .expect("the changes between the settings have small entries")
                }
            }
        })
    }
}

impl PointGroupKey for CrystalClass {}

impl point_group::Holohedries for CrystalClass {
    type System = LatticeSystem;

    fn lattice_systems_of(key: Self) -> &'static [LatticeSystem] {
        key.lattice_systems()
    }
}

impl CoordinateSystems for CrystalClass {
    type CoordinateSystem = CoordinateSystem;

    /// That of the crystal family of the class, and in the hexagonal crystal family that of the
    /// axes of the setting: hexagonal for every hexagonal class and for a trigonal class on
    /// hexagonal axes, rhombohedral for a trigonal class on rhombohedral axes.
    fn coordinate_system_of(setting: Setting<Self>) -> CoordinateSystem {
        match setting.key().crystal_system().crystal_family() {
            CrystalFamily::Triclinic => CoordinateSystem::Triclinic,
            CrystalFamily::Monoclinic => CoordinateSystem::Monoclinic,
            CrystalFamily::Orthorhombic => CoordinateSystem::Orthorhombic,
            CrystalFamily::Tetragonal => CoordinateSystem::Tetragonal,
            CrystalFamily::Hexagonal => match setting
                .axes()
                .expect("a setting of the hexagonal crystal family has axes")
            {
                AxialSystem::Rhombohedral => CoordinateSystem::Rhombohedral,
                AxialSystem::Hexagonal => CoordinateSystem::Hexagonal,
            },
            CrystalFamily::Cubic => CoordinateSystem::Cubic,
        }
    }
}

/// A crystal system of space: the crystal classes that act on the same kinds of lattices.
///
/// It belongs to a class, not to the axes or to the lattice of a crystal: `-3m` is trigonal on
/// hexagonal axes and on a hexagonal lattice too. [`CrystalClass::crystal_system`] gives the
/// crystal system of a class. Made from its name, `"trigonal".parse()`; `anorthic` is read as
/// triclinic.
///
/// ```
/// use symcrys::crystal_classes::{CrystalClass, CrystalSystem};
///
/// assert_eq!(CrystalClass::Bar3M.crystal_system(), CrystalSystem::Trigonal);
/// assert_eq!(CrystalClass::_6OverMmm.crystal_system(), CrystalSystem::Hexagonal);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    /// The seven crystal systems, from triclinic to cubic. `Ord` compares them in this order.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalSystem;
    ///
    /// assert_eq!(CrystalSystem::ALL.len(), 7);
    /// assert_eq!(CrystalSystem::ALL[0], CrystalSystem::Triclinic);
    /// ```
    // The order of ITA 2016 Table 3.2.2.1 (p. 738).
    pub const ALL: [Self; 7] = [
        Self::Triclinic,
        Self::Monoclinic,
        Self::Orthorhombic,
        Self::Tetragonal,
        Self::Trigonal,
        Self::Hexagonal,
        Self::Cubic,
    ];

    /// The crystal family: the hexagonal one for the trigonal and the hexagonal crystal system, the
    /// one of the same name for every other.
    // Convention data: the classification of ITA 2016 Table 2.1.1.1, p. 143.
    pub const fn crystal_family(self) -> CrystalFamily {
        match self {
            Self::Triclinic => CrystalFamily::Triclinic,
            Self::Monoclinic => CrystalFamily::Monoclinic,
            Self::Orthorhombic => CrystalFamily::Orthorhombic,
            Self::Tetragonal => CrystalFamily::Tetragonal,
            Self::Trigonal | Self::Hexagonal => CrystalFamily::Hexagonal,
            Self::Cubic => CrystalFamily::Cubic,
        }
    }

    /// The lattice systems on whose lattices the classes of the system act: the hexagonal and the
    /// rhombohedral one for the trigonal crystal system, the one of the same name for every other.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalSystem;
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// let trigonal = CrystalSystem::Trigonal.lattice_systems();
    /// assert_eq!(trigonal, [LatticeSystem::Hexagonal, LatticeSystem::Rhombohedral]);
    /// ```
    // Convention data: the classification of ITA 2016 Table 2.1.1.1, p. 143.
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

impl fmt::Display for CrystalSystem {
    /// Writes the name in lower case: `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`,
    /// `trigonal`, `hexagonal` or `cubic`.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalSystem;
    ///
    /// assert_eq!(CrystalSystem::Trigonal.to_string(), "trigonal");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Triclinic => "triclinic",
            Self::Monoclinic => "monoclinic",
            Self::Orthorhombic => "orthorhombic",
            Self::Tetragonal => "tetragonal",
            Self::Trigonal => "trigonal",
            Self::Hexagonal => "hexagonal",
            Self::Cubic => "cubic",
        })
    }
}

impl FromStr for CrystalSystem {
    type Err = Error;

    /// Reads the name, such as `trigonal`, and `anorthic` for the triclinic system, in any case and
    /// with white space around it.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalSystem;
    ///
    /// assert_eq!("trigonal".parse::<CrystalSystem>()?, CrystalSystem::Trigonal);
    /// assert_eq!(" Anorthic ".parse::<CrystalSystem>()?, CrystalSystem::Triclinic);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CrystalSystem::from_str", || {
            read_name(
                text,
                &Self::ALL,
                &[("anorthic", Self::Triclinic)],
                "a crystal system",
            )
        })
    }
}

/// A crystal family of space: the crystal systems whose classes share a lattice system.
///
/// The trigonal and the hexagonal crystal system form the hexagonal crystal family, since trigonal
/// and hexagonal crystals can both have a hexagonal lattice; every other crystal family is one
/// crystal system. Made from its name, `"hexagonal".parse()`; `anorthic` is read as triclinic.
///
/// ```
/// use symcrys::crystal_classes::{CrystalFamily, CrystalSystem};
/// use symcrys::lattices::LatticeSystem;
///
/// let (trigonal, hexagonal) = (CrystalSystem::Trigonal, CrystalSystem::Hexagonal);
/// assert_eq!(trigonal.crystal_family(), CrystalFamily::Hexagonal);
/// assert_eq!(hexagonal.crystal_family(), CrystalFamily::Hexagonal);
/// // Both crystal systems act on the lattices hP.
/// assert!(trigonal.lattice_systems().contains(&LatticeSystem::Hexagonal));
/// assert_eq!(hexagonal.lattice_systems(), [LatticeSystem::Hexagonal]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

impl CrystalFamily {
    /// The six crystal families, from triclinic to cubic. `Ord` compares them in this order.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalFamily;
    ///
    /// assert_eq!(CrystalFamily::ALL.len(), 6);
    /// assert_eq!(CrystalFamily::ALL[0], CrystalFamily::Triclinic);
    /// ```
    pub const ALL: [Self; 6] = [
        Self::Triclinic,
        Self::Monoclinic,
        Self::Orthorhombic,
        Self::Tetragonal,
        Self::Hexagonal,
        Self::Cubic,
    ];

    /// The symbol, `a`, `m`, `o`, `t`, `h` or `c`, with which the symbols of its Bravais lattices
    /// begin.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalFamily;
    ///
    /// assert_eq!(CrystalFamily::Triclinic.symbol(), "a");
    /// assert_eq!(CrystalFamily::Hexagonal.symbol(), "h");
    /// ```
    // Vocabulary: the symbols of ITA 2016 Table 2.1.1.1 (p. 143), which the International Union of
    // Crystallography adopted in 1985 (de Wolff et al. (1985), as footnote † of the table cites
    // them).
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Triclinic => "a",
            Self::Monoclinic => "m",
            Self::Orthorhombic => "o",
            Self::Tetragonal => "t",
            Self::Hexagonal => "h",
            Self::Cubic => "c",
        }
    }
}

impl fmt::Display for CrystalFamily {
    /// Writes the name in lower case: `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`,
    /// `hexagonal` or `cubic`.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalFamily;
    ///
    /// assert_eq!(CrystalFamily::Triclinic.to_string(), "triclinic");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Triclinic => "triclinic",
            Self::Monoclinic => "monoclinic",
            Self::Orthorhombic => "orthorhombic",
            Self::Tetragonal => "tetragonal",
            Self::Hexagonal => "hexagonal",
            Self::Cubic => "cubic",
        })
    }
}

impl FromStr for CrystalFamily {
    type Err = Error;

    /// Reads the name, such as `hexagonal`, and `anorthic` for the triclinic family, in any case
    /// and with white space around it.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalFamily;
    ///
    /// assert_eq!("hexagonal".parse::<CrystalFamily>()?, CrystalFamily::Hexagonal);
    /// assert_eq!("Anorthic".parse::<CrystalFamily>()?, CrystalFamily::Triclinic);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CrystalFamily::from_str", || {
            read_name(
                text,
                &Self::ALL,
                &[("anorthic", Self::Triclinic)],
                "a crystal family",
            )
        })
    }
}

/// A lattice system of space: the Bravais lattices that have the same point symmetry, the
/// holohedry.
///
/// It belongs to a lattice, not to the axes on which it is described: a lattice `hR` is
/// rhombohedral on hexagonal axes too. A crystal is classified by its own symmetry, in a
/// [`CrystalSystem`]; a trigonal crystal has a hexagonal or a rhombohedral lattice
/// ([`CrystalClass::lattice_systems`]). Made from its name, `"rhombohedral".parse()`, the triclinic
/// one also from `anorthic`.
///
/// ```
/// use symcrys::lattices::{BravaisLattice, LatticeCell, LatticeSystem, RhombohedralCell};
///
/// assert_eq!(LatticeSystem::Rhombohedral.bravais_lattices(), [BravaisLattice::HR]);
/// // The lattice hR in its cell on rhombohedral axes and in the triple cell on hexagonal axes.
/// assert_eq!(LatticeCell::HR(RhombohedralCell::Rhombohedral).lattice(), BravaisLattice::HR);
/// assert_eq!(LatticeCell::HR(RhombohedralCell::default()).lattice(), BravaisLattice::HR);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    /// The seven lattice systems, from triclinic to cubic. `Ord` compares them in this order.
    pub const ALL: [Self; 7] = [
        Self::Triclinic,
        Self::Monoclinic,
        Self::Orthorhombic,
        Self::Tetragonal,
        Self::Hexagonal,
        Self::Rhombohedral,
        Self::Cubic,
    ];

    /// The Bravais lattices of the system, such as `cP`, `cI` and `cF` of the cubic one.
    // Convention data: the classification of ITA 2016 Table 1.3.4.1, p. 39.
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

    /// The holohedry, the point symmetry of the lattices of the system: `-1`, `2/m`, `mmm`, `4/mmm`,
    /// `6/mmm`, `-3m` (rhombohedral) or `m-3m`.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// assert_eq!(LatticeSystem::Rhombohedral.holohedry(), CrystalClass::Bar3M);
    /// assert_eq!(LatticeSystem::Hexagonal.holohedry(), CrystalClass::_6OverMmm);
    /// ```
    ///
    /// A crystal system has none of its own, since a trigonal crystal has a lattice of one of two
    /// systems:
    ///
    /// ```compile_fail
    /// use symcrys::crystal_classes::CrystalSystem;
    /// let _ = CrystalSystem::Trigonal.holohedry();
    /// ```
    // Of the classes that act on the lattices of the system, the one of the highest order (ITA 2016
    // § 1.3.4.4.2 and Table 1.3.4.1, p. 39); it panics where none or more than one is, a fault of the
    // data of the catalogue.
    pub fn holohedry(self) -> CrystalClass {
        point_group::holohedry(&[self])
    }
}

impl fmt::Display for LatticeSystem {
    /// Writes the name in lower case: `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`,
    /// `hexagonal`, `rhombohedral` or `cubic`.
    ///
    /// ```
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// assert_eq!(LatticeSystem::Rhombohedral.to_string(), "rhombohedral");
    /// ```
    // The first name that ITA 2016 Table 1.3.4.1 (p. 39) prints; the second is read.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Triclinic => "triclinic",
            Self::Monoclinic => "monoclinic",
            Self::Orthorhombic => "orthorhombic",
            Self::Tetragonal => "tetragonal",
            Self::Hexagonal => "hexagonal",
            Self::Rhombohedral => "rhombohedral",
            Self::Cubic => "cubic",
        })
    }
}

impl FromStr for LatticeSystem {
    type Err = Error;

    /// Reads the name, such as `rhombohedral`, and `anorthic` for the triclinic system, in any case
    /// and with white space around it.
    ///
    /// ```
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// assert_eq!("rhombohedral".parse::<LatticeSystem>()?, LatticeSystem::Rhombohedral);
    /// assert_eq!("anorthic".parse::<LatticeSystem>()?, LatticeSystem::Triclinic);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("LatticeSystem::from_str", || {
            read_name(
                text,
                &Self::ALL,
                &[("anorthic", Self::Triclinic)],
                "a lattice system",
            )
        })
    }
}

/// The axes on which a setting describes a trigonal or hexagonal group of space: hexagonal or
/// rhombohedral ones.
///
/// Hexagonal axes have c along the threefold or sixfold axis, and a and b of equal length normal to
/// it, at 120° to each other. Rhombohedral axes have equal lengths and equal angles, and the
/// threefold axis turns them into one another; only trigonal groups have settings on them. It
/// selects a setting ([`SettingQuery::axes`](crate::SettingQuery::axes)). Made from its text,
/// `"rhombohedral axes".parse()`.
///
/// ```
/// use symcrys::crystal_classes::CrystalClass;
/// use symcrys::lattices::AxialSystem;
///
/// assert_eq!(CrystalClass::_3.standard_setting().axes(), Some(AxialSystem::Hexagonal));
/// assert_eq!(CrystalClass::_3.setting(2)?.axes(), Some(AxialSystem::Rhombohedral));
/// # Ok::<(), symcrys::Error>(())
/// ```
// The names of ITA 2016 § 3.2.1.2.1 (p. 721) and of the headings of Table 3.2.3.2 (pp. 752–764).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum AxialSystem {
    /// Hexagonal axes.
    Hexagonal,
    /// Rhombohedral axes.
    Rhombohedral,
}

impl AxialSystem {
    /// The two axial systems, hexagonal and rhombohedral axes.
    ///
    /// ```
    /// use symcrys::lattices::AxialSystem;
    ///
    /// assert_eq!(AxialSystem::ALL.len(), 2);
    /// assert_eq!(AxialSystem::ALL[0], AxialSystem::Hexagonal);
    /// ```
    pub const ALL: [Self; 2] = [Self::Hexagonal, Self::Rhombohedral];
}

impl fmt::Display for AxialSystem {
    /// Writes `hexagonal axes` or `rhombohedral axes`, as the text of a setting does.
    ///
    /// ```
    /// use symcrys::lattices::AxialSystem;
    ///
    /// assert_eq!(AxialSystem::Rhombohedral.to_string(), "rhombohedral axes");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Hexagonal => "hexagonal axes",
            Self::Rhombohedral => "rhombohedral axes",
        })
    }
}

impl FromStr for AxialSystem {
    type Err = Error;

    /// Reads `hexagonal axes` or `rhombohedral axes`, in any case, with any white space around the
    /// words and white space or a `-` between them.
    ///
    /// ```
    /// use symcrys::lattices::AxialSystem;
    ///
    /// assert_eq!("hexagonal axes".parse::<AxialSystem>()?, AxialSystem::Hexagonal);
    /// assert_eq!(" Rhombohedral  Axes ".parse::<AxialSystem>()?, AxialSystem::Rhombohedral);
    /// assert!("rhombohedral".parse::<AxialSystem>().is_err());
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("AxialSystem::from_str", || {
            read_name(text, &Self::ALL, &[], "an axial system")
        })
    }
}

/// A kind of conventional coordinate system of space (ITA 2016 Table 2.1.1.1, p. 143, and
/// § 2.1.1.2, p. 144): one for each crystal family, but two for the hexagonal crystal family, the
/// hexagonal and the rhombohedral coordinate system ("hexagonal axes" and "rhombohedral axes").
/// It fixes the symmetry directions along which the symbols read (D. Schwarzenbach,
/// _Kristallographie_ (2001), p. 63 and Tab. 2.10, p. 64), the Cartesian basis, the Bravais–Miller
/// indices of hexagonal axes (Schwarzenbach § 2.9, p. 91) and, with the unique axis of a
/// monoclinic setting, the restrictions on the parameters of the conventional cell
/// (Schwarzenbach Tab. 2.9, p. 62). The unique axis is no part of the kind: a monoclinic setting
/// reads along a, b and c whatever its unique axis, and the restrictions are computed from the
/// operations of the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CoordinateSystem {
    /// Of the triclinic crystal family.
    Triclinic,
    /// Of the monoclinic crystal family, with either unique axis.
    Monoclinic,
    /// Of the orthorhombic crystal family.
    Orthorhombic,
    /// Of the tetragonal crystal family.
    Tetragonal,
    /// Hexagonal axes, a = b, α = β = 90°, γ = 120°: of every hexagonal class and of a trigonal
    /// class on hexagonal axes.
    Hexagonal,
    /// Rhombohedral axes, a = b = c, α = β = γ: of a trigonal class on rhombohedral axes.
    Rhombohedral,
    /// Of the cubic crystal family.
    Cubic,
}

/// The axes and the unique axis by which a [`SettingQuery`] selects a setting of a crystal class or
/// of a magnetic point group, each optional.
///
/// Set by [`SettingQuery::axes`] and [`SettingQuery::unique_axis`].
// The choices that the headings of ITA 2016 Table 3.2.3.2 (pp. 745–769) name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct AxesChoice {
    axes: Option<AxialSystem>,
    unique_axis: Option<UniqueAxis>,
}

impl sealed::Choice<CrystalClass> for AxesChoice {
    type Qualifier = AxesQualifier;

    fn qualified() -> impl Iterator<Item = Self> {
        let axes = AxialSystem::ALL.map(|a| Self {
            axes: Some(a),
            unique_axis: None,
        });
        let unique_axes = UniqueAxis::ALL.map(|u| Self {
            axes: None,
            unique_axis: Some(u),
        });
        axes.into_iter().chain(unique_axes)
    }

    fn refusal(self, key: CrystalClass) -> Option<&'static str> {
        let system = key.crystal_system();
        if self.axes.is_some()
            && !matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal)
        {
            Some(
                "the choice of axes exists for the trigonal and hexagonal groups only: leave it \
                 out for this group",
            )
        } else if self.unique_axis.is_some() && system != CrystalSystem::Monoclinic {
            Some(
                "the choice of a unique axis exists for the monoclinic groups only: leave it out \
                 for this group",
            )
        } else {
            None
        }
    }

    fn meets(self, setting: Setting<CrystalClass>) -> bool {
        self.axes.is_none_or(|a| setting.axes() == Some(a))
            && self
                .unique_axis
                .is_none_or(|u| setting.unique_axis() == Some(u))
    }

    fn of(setting: Setting<CrystalClass>) -> Self {
        Self {
            axes: setting.axes(),
            unique_axis: setting.unique_axis(),
        }
    }

    fn qualifier(self) -> Option<AxesQualifier> {
        match (self.axes, self.unique_axis) {
            (Some(axes), None) => Some(AxesQualifier::Axes(axes)),
            (None, Some(axis)) => Some(AxesQualifier::UniqueAxis(axis)),
            _ => None,
        }
    }
}

/// What the text of a setting adds to its symbol where the symbol alone names another setting: its
/// axes or its unique axis.
#[derive(Debug, Clone, Copy)]
pub enum AxesQualifier {
    /// The axes, `hexagonal axes` or `rhombohedral axes`.
    Axes(AxialSystem),
    /// The unique axis, `unique axis a`, `b` or `c`.
    UniqueAxis(UniqueAxis),
}

impl fmt::Display for AxesQualifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Axes(axes) => axes.fmt(f),
            Self::UniqueAxis(axis) => {
                f.write_str("unique axis ")?;
                axis.fmt(f)
            }
        }
    }
}

/// The criteria of the point groups of three dimensions: of the crystal classes and of the
/// magnetic point groups, whose settings have the axes and the unique axis of their settings of
/// the class.
impl<K: sealed::Choices<Choice = AxesChoice>> SettingQuery<'_, K> {
    /// Asks for the setting on the given axes, of a trigonal or hexagonal group: the last setting
    /// of a trigonal group is on rhombohedral axes, every other one on hexagonal axes.
    pub fn axes(self, axes: AxialSystem) -> Self {
        Self {
            choice: AxesChoice {
                axes: Some(axes),
                ..self.choice
            },
            ..self
        }
    }

    /// Asks for the setting with the given unique axis, of a monoclinic group.
    pub fn unique_axis(self, axis: UniqueAxis) -> Self {
        Self {
            choice: AxesChoice {
                unique_axis: Some(axis),
                ..self.choice
            },
            ..self
        }
    }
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
    axes: Option<AxialSystem>,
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

    /// The settings of the class, the standard setting first, in the order of their numbers.
    ///
    /// A monoclinic class has one for each unique axis, b, c and a; `mm2` one for each direction of
    /// the twofold axis, c, a and b; `-42m` and `-6m2` a second orientation, `-4m2` and `-62m`. A
    /// trigonal class has one on rhombohedral axes, the last, after those on hexagonal axes: two
    /// for `32`, `3m` and `-3m` (`321`, `312`), one for `3` and `-3`. Every other class has one.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The standard setting, setting 1: with unique axis b for a monoclinic class, on hexagonal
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
    /// [`Error::UnknownSetting`] for a number that no setting of the class has.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("CrystalClass::setting", || select(self.settings(), number))
    }

    /// The setting that meets the given criteria, each optional: a symbol, the axes of a trigonal
    /// or hexagonal class, the unique axis of a monoclinic one.
    ///
    /// Where several settings meet them, it is the standard setting, as it is without criteria. The
    /// symbol is that of the class or of one of its settings, short or full, without the axes that
    /// the text of a setting may add (`3 2, rhombohedral axes`): give those as `axes`. The whole
    /// text is read by [`Setting`], `"3 2, rhombohedral axes".parse()`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a criterion that does not apply to the class, such as axes of a
    /// cubic one, or that none of its settings meets; [`Error::Parse`] for a symbol of none of its
    /// settings, or of none that meets the other criteria.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("CrystalClass::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of operations of the class.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().groups[0].point.group.order()
    }

    /// The crystal system: cubic with more than one threefold axis, hexagonal with a sixfold one,
    /// trigonal with one threefold axis, tetragonal with a fourfold one, orthorhombic with three
    /// twofold axes, monoclinic with one, triclinic otherwise.
    ///
    /// An axis of rotoinversion counts as one of rotation, and the normal of a mirror plane as a
    /// twofold axis.
    pub fn crystal_system(self) -> CrystalSystem {
        self.entry().properties.system
    }

    /// The lattice systems on whose lattices the class acts, the same in every setting: the
    /// hexagonal and the rhombohedral one for a trigonal class, that of its crystal system for
    /// every other.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// let both = [LatticeSystem::Hexagonal, LatticeSystem::Rhombohedral];
    /// assert_eq!(CrystalClass::Bar3M.lattice_systems(), both);
    /// assert_eq!(CrystalClass::_6OverMmm.lattice_systems(), [LatticeSystem::Hexagonal]);
    /// ```
    #[must_use]
    pub fn lattice_systems(self) -> &'static [LatticeSystem] {
        self.crystal_system().lattice_systems()
    }

    /// Whether the class contains the inversion.
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.entry().properties.centrosymmetric
    }

    /// Whether the class is polar: whether there is a direction that every operation leaves
    /// unchanged, along which a crystal can have a spontaneous electric polarization.
    ///
    /// The 10 polar classes are `1`, `2`, `m`, `mm2`, `4`, `4mm`, `3`, `3m`, `6` and `6mm`.
    // The polar and the enantiomorphic classes: ITA 2016 Table 3.2.2.1, p. 738.
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.entry().properties.polar
    }

    /// Whether the class contains rotations only, so that its crystals can occur in a right- and a
    /// left-handed form.
    ///
    /// The 11 enantiomorphic classes are `1`, `2`, `222`, `4`, `422`, `3`, `32`, `6`, `622`, `23`
    /// and `432`.
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.entry().properties.enantiomorphic
    }

    /// The Laue class, the class with the inversion added: `m-3m` for `-43m`.
    ///
    /// There are 11: `-1`, `2/m`, `mmm`, `4/m`, `4/mmm`, `-3`, `-3m`, `6/m`, `6/mmm`, `m-3` and
    /// `m-3m`.
    // ITA 2016 § 3.2.1.1, p. 720. The class is the one of whose settings has the operations of the
    // standard setting and their products with −I; it panics where the catalogue lacks it, a fault
    // of its data.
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
        &self.key.entry().groups[usize::from(self.number) - 1]
    }

    /// The setting this one is derived from by a change of basis, and the basis P of this one in
    /// that one (a vector x′ here is P·x′ there); none for a setting ITA prints.
    pub(crate) fn derivation(self) -> Option<(Setting<CrystalClass>, Matrix<i64, 3>)> {
        match data::settings(self.key)[usize::from(self.number) - 1] {
            Source::Printed { .. } => None,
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

    /// The unique axis of a setting of a monoclinic class, the one along the twofold axis or normal
    /// to the mirror plane; `None` for every other class.
    #[must_use]
    pub fn unique_axis(self) -> Option<UniqueAxis> {
        self.entry().unique_axis
    }

    /// The axes of a setting of a trigonal or hexagonal class, hexagonal or rhombohedral; `None`
    /// for every other class.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::lattices::AxialSystem;
    ///
    /// let axes: Vec<_> = CrystalClass::Bar3M.settings().iter().map(|s| s.axes()).collect();
    /// let hexagonal = Some(AxialSystem::Hexagonal);
    /// let rhombohedral = Some(AxialSystem::Rhombohedral);
    /// assert_eq!(axes, [hexagonal, hexagonal, rhombohedral]); // -3m1, -31m, -3m
    /// assert_eq!(CrystalClass::_4OverMmm.standard_setting().axes(), None);
    /// ```
    #[must_use]
    pub fn axes(self) -> Option<AxialSystem> {
        self.entry().axes
    }
}

impl ClassEntry {
    fn new(class: CrystalClass) -> Self {
        let data = data::settings(class);
        let mut generators: Vec<Box<[PointOp<3>]>> = Vec::with_capacity(data.len());
        for setting in data {
            let list = match *setting {
                Source::Printed {
                    generators: matrices,
                    ..
                } => matrices.iter().map(|&w| operation(w)).collect(),
                Source::Changed { from, basis } => point_group::carried(
                    &generators[from - 1],
                    basis
                        .basis()
                        .to_rational()
                        .expect("a setting basis has entries ±1"),
                )
                .into_boxed_slice(),
            };
            generators.push(list);
        }
        let points: Vec<_> = generators
            .into_iter()
            .map(|generators| PointSetting::generated(generators, CRYSTAL_CLASS_ORDER))
            .collect();
        // The crystal system is that of the class, the same in each of its settings.
        let properties = Properties::of(&points[0], SYSTEMS);
        let system = properties.system;
        let groups: Box<[SettingEntry]> = points
            .into_iter()
            .map(|point| SettingEntry {
                unique_axis: (system == CrystalSystem::Monoclinic).then(|| unique_axis(&point)),
                axes: matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal)
                    .then(|| axes(&point)),
                point,
            })
            .collect();
        let settings = (1..=groups.len())
            .map(|number| Setting {
                key: class,
                number: u8::try_from(number).expect("a class has at most three settings"),
            })
            .collect();
        Self {
            settings,
            groups,
            properties,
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

/// Hexagonal axes where the threefold rotations of a trigonal or hexagonal class keep c,
/// rhombohedral otherwise.
fn axes(point: &PointSetting<3, NonMagnetic>) -> AxialSystem {
    let keeps_c = point_group::axes_of_order(point.matrices(), 3)
        .iter()
        .all(|axis| axis.and_then(|a| point_group::basis_vector(&a)) == Some(2));
    if keeps_c {
        AxialSystem::Hexagonal
    } else {
        AxialSystem::Rhombohedral
    }
}

impl point_group::family::PointGroups<3> for NonMagnetic {
    type Key = CrystalClass;
    const ORDER: usize = CRYSTAL_CLASS_ORDER;
}

#[cfg(test)]
mod tests;

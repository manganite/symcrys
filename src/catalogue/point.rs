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
use crate::basis::{BravaisLattice, CoordinateChange, UniqueAxis};
use crate::error::{Error, Result};
use crate::group::{Group, PointLaw};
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
                    basis.map_or_else(CoordinateChange::identity, |cell| {
                        CoordinateChange::from_linear(cell.basis())
                            .expect("the basis of a cell is invertible")
                    })
                }
                Source::Changed { .. } => {
                    let (from, basis) = setting
                        .derivation()
                        .expect("a setting derived from another has its derivation");
                    let basis = CoordinateChange::from_linear(
                        basis.to_rational().expect("a setting basis has entries ±1"),
                    )
                    .expect("a setting basis is invertible");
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

/// A crystal system (ITA 2016 § 1.3.4.4.3 and Table 1.3.4.2, p. 39; Table 2.1.1.1, p. 143): a
/// classification of the point groups by the Bravais types of lattices on which they act, joining
/// the geometric crystal classes that act on the same Bravais types. In the order of ITA 2016
/// Table 3.2.2.1 (p. 738). It is a property of the class, the same in every setting
/// (`docs/conventions.md`, "Classifications").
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
    /// The seven crystal systems, in the order of ITA 2016 Table 3.2.2.1 (p. 738), which `Ord`
    /// follows.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalSystem;
    ///
    /// assert_eq!(CrystalSystem::ALL.len(), 7);
    /// assert_eq!(CrystalSystem::ALL[0], CrystalSystem::Triclinic);
    /// ```
    pub const ALL: [Self; 7] = [
        Self::Triclinic,
        Self::Monoclinic,
        Self::Orthorhombic,
        Self::Tetragonal,
        Self::Trigonal,
        Self::Hexagonal,
        Self::Cubic,
    ];

    /// The crystal family (ITA 2016 Table 2.1.1.1, p. 143): the trigonal and the hexagonal systems
    /// form the hexagonal crystal family, every other crystal system the crystal family of its
    /// name. Convention data: the classification of that table.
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

    /// The lattice systems on whose lattices the classes of the system act: those of its Bravais
    /// lattices in ITA 2016 Table 2.1.1.1 (p. 143), the hexagonal and the rhombohedral one for the
    /// trigonal system (`docs/conventions.md`, "Classifications"). Convention data: the
    /// classification of that table.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalSystem;
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// let trigonal = CrystalSystem::Trigonal.lattice_systems();
    /// assert_eq!(trigonal, [LatticeSystem::Hexagonal, LatticeSystem::Rhombohedral]);
    /// ```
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
    /// Writes the name that ITA 2016 Table 2.1.1.1 (p. 143) and Table 1.3.4.2 (p. 39) print for
    /// the crystal system, in lower case: `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`,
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

    /// Reads the name as [`Display`](fmt::Display) writes it, in any case and with white space
    /// around it. The two tables print no second name of a crystal system: `anorthic` is that of
    /// the triclinic crystal family and lattice system only.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalSystem;
    ///
    /// assert_eq!("trigonal".parse::<CrystalSystem>()?, CrystalSystem::Trigonal);
    /// assert_eq!(" Cubic ".parse::<CrystalSystem>()?, CrystalSystem::Cubic);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CrystalSystem::from_str", || {
            /// The operation of the error, which `named` replaces by this method.
            const OPERATION: &str = "reading of a crystal system";
            super::read_name(text, &Self::ALL, &[]).ok_or_else(|| Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: crate::error::one_of("a crystal system", Self::ALL).into(),
            })
        })
    }
}

/// A crystal family (ITA 2016 § 1.3.4.4.4, p. 40; Table 2.1.1.1, p. 143), with its symbol: the
/// crystal systems linked by a lattice system their groups share, one crystal family per crystal
/// system but the hexagonal one, which joins the trigonal and the hexagonal crystal system
/// (`docs/conventions.md`, "Classifications").
///
/// ```
/// use symcrys::crystal_classes::{CrystalFamily, CrystalSystem};
/// use symcrys::lattices::LatticeSystem;
///
/// let (trigonal, hexagonal) = (CrystalSystem::Trigonal, CrystalSystem::Hexagonal);
/// assert_eq!(trigonal.crystal_family(), CrystalFamily::Hexagonal);
/// assert_eq!(hexagonal.crystal_family(), CrystalFamily::Hexagonal);
/// // The two crystal systems share the lattice system hP.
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
    /// The six crystal families of space, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which
    /// `Ord` follows.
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

    /// The symbol (ITA 2016 Table 2.1.1.1, p. 143): `a`, `m`, `o`, `t`, `h` or `c`, the first
    /// letter of the symbols of its Bravais lattices ([`BravaisLattice::symbol`]). Vocabulary: the
    /// symbols of that table, which the International Union of Crystallography adopted in 1985
    /// (de Wolff et al. (1985), as ITA 2016 Table 2.1.1.1, footnote †, cites them).
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalFamily;
    ///
    /// assert_eq!(CrystalFamily::Triclinic.symbol(), "a");
    /// assert_eq!(CrystalFamily::Hexagonal.symbol(), "h");
    /// ```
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
    /// Writes the first name that ITA 2016 Table 2.1.1.1 (p. 143) prints for the crystal family,
    /// in lower case: `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`, `hexagonal` or
    /// `cubic`.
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

    /// Reads the name as [`Display`](fmt::Display) writes it, and the second name that ITA 2016
    /// Table 2.1.1.1 (p. 143) prints beside it, `anorthic` for the triclinic crystal family, in any
    /// case and with white space around it.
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
            /// The operation of the error, which `named` replaces by this method.
            const OPERATION: &str = "reading of a crystal family";
            super::read_name(text, &Self::ALL, &[("anorthic", Self::Triclinic)]).ok_or_else(|| {
                Error::Parse {
                    operation: OPERATION,
                    input: text.to_string(),
                    expected: crate::error::one_of("a crystal family", Self::ALL).into(),
                }
            })
        })
    }
}

/// A lattice system (ITA 2016 Table 1.3.4.1, p. 39): the Bravais lattices of one holohedry, a
/// property of a lattice, the same on whatever axes it is described (`docs/conventions.md`,
/// "Classifications").
///
/// ```
/// use symcrys::lattices::{BravaisLattice, LatticeCell, LatticeSystem, RhombohedralCell};
///
/// assert_eq!(LatticeSystem::Rhombohedral.bravais_lattices(), [BravaisLattice::HR]);
/// // A lattice hR on rhombohedral axes and on hexagonal axes, its triple obverse cell.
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
    /// Table 1.3.4.1, p. 39): of the classes that act on the lattices of the system
    /// ([`CrystalClass::lattice_systems`]), the one of the highest order: `-1`, `2/m`, `mmm`,
    /// `4/mmm`, `6/mmm` (hexagonal), `-3m` (rhombohedral), `m-3m`.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// assert_eq!(LatticeSystem::Rhombohedral.holohedry(), CrystalClass::Bar3M);
    /// assert_eq!(LatticeSystem::Hexagonal.holohedry(), CrystalClass::_6OverMmm);
    /// ```
    ///
    /// A crystal system has no holohedry of its own (the trigonal system has two lattice systems),
    /// so the call does not compile:
    ///
    /// ```compile_fail
    /// use symcrys::crystal_classes::CrystalSystem;
    /// let _ = CrystalSystem::Trigonal.holohedry();
    /// ```
    ///
    /// # Panics
    ///
    /// Where no class or more than one of the highest order acts on the lattices of the system, a
    /// fault of the crate's data.
    pub fn holohedry(self) -> CrystalClass {
        point_group::holohedry(&[self])
    }
}

impl fmt::Display for LatticeSystem {
    /// Writes the first name that ITA 2016 Table 1.3.4.1 (p. 39) prints for the lattice system,
    /// in lower case: `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`, `hexagonal`,
    /// `rhombohedral` or `cubic`.
    ///
    /// ```
    /// use symcrys::lattices::LatticeSystem;
    ///
    /// assert_eq!(LatticeSystem::Rhombohedral.to_string(), "rhombohedral");
    /// ```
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

    /// Reads the name as [`Display`](fmt::Display) writes it, and the second name that ITA 2016
    /// Table 1.3.4.1 (p. 39) prints beside it, `anorthic` for the triclinic lattice system, in any
    /// case and with white space around it.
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
            /// The operation of the error, which `named` replaces by this method.
            const OPERATION: &str = "reading of a lattice system";
            super::read_name(text, &Self::ALL, &[("anorthic", Self::Triclinic)]).ok_or_else(|| {
                Error::Parse {
                    operation: OPERATION,
                    input: text.to_string(),
                    expected: crate::error::one_of("a lattice system", Self::ALL).into(),
                }
            })
        })
    }
}

/// The axial system of a setting of a trigonal or hexagonal class, as ITA 2016 § 3.2.1.2.1 (p. 721)
/// names the two descriptions of the trigonal classes, "hexagonal axes" and "rhombohedral axes":
/// hexagonal where c is the threefold or sixfold axis, as in every setting of a hexagonal class,
/// rhombohedral otherwise (ITA 2016 Table 3.2.3.2, pp. 752–764). The two name the two kinds of
/// conventional coordinate system of the hexagonal crystal family (`docs/conventions.md`,
/// "Classifications").
///
/// ```
/// use symcrys::crystal_classes::CrystalClass;
/// use symcrys::lattices::AxialSystem;
///
/// assert_eq!(CrystalClass::_3.standard_setting().axes(), Some(AxialSystem::Hexagonal));
/// assert_eq!(CrystalClass::_3.setting(2)?.axes(), Some(AxialSystem::Rhombohedral));
/// # Ok::<(), symcrys::Error>(())
/// ```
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
    /// Writes `hexagonal axes` or `rhombohedral axes`, as ITA 2016 § 3.2.1.2.1 (p. 721) names the
    /// two and as the text of a setting writes its qualifier (`3 2, rhombohedral axes`).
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

    /// Reads the text as [`Display`](fmt::Display) writes it, its words separated by any white
    /// space and in any case: the qualifier of the text of a setting, read by its reader.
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
            /// The operation of the error, which `named` replaces by this method.
            const OPERATION: &str = "reading of an axial system";
            <AxesChoice as sealed::Choice<CrystalClass>>::read(text)
                .and_then(|choice| choice.axes)
                .ok_or_else(|| Error::Parse {
                    operation: OPERATION,
                    input: text.to_string(),
                    expected: crate::error::one_of("an axial system", Self::ALL).into(),
                })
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

/// The choices of a setting of a point group of three dimensions beyond its symbol, the criteria
/// of a [`SettingQuery`] of the crystal classes and the magnetic point groups: its axes and its
/// unique axis, as the headings of ITA 2016 Table 3.2.3.2 (pp. 745–769) name them, each optional.
/// A query sets them by [`SettingQuery::axes`] and [`SettingQuery::unique_axis`], which exist for
/// these two families only.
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

/// The qualifier of a choice of a setting of a point group of three dimensions with one
/// criterion, after the symbol in the text of the setting: written by the `Display` of its
/// criterion, the unique axis after `unique axis`.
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
    /// The query for the settings with the given axes, of a trigonal or hexagonal group: every
    /// setting but the last of a trigonal group, and every setting of a hexagonal group, has
    /// hexagonal axes.
    pub fn axes(self, axes: AxialSystem) -> Self {
        Self {
            choice: AxesChoice {
                axes: Some(axes),
                ..self.choice
            },
            ..self
        }
    }

    /// The query for the settings with the given unique axis, of a monoclinic group.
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

    /// The settings ITC prints, in the order of their indices.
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
    /// [`Error::UnknownSetting`] where the class has no setting of that number.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("CrystalClass::setting", || select(self.settings(), number))
    }

    /// The setting `query` selects: of the settings its symbol names (every setting where it has
    /// none), the only one with its axes and unique axis, or the standard setting where several
    /// have them.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for axes of a class that is neither trigonal nor hexagonal, a unique
    /// axis of a class that is not monoclinic, or axes no setting of the class has;
    /// [`Error::Parse`] for a symbol that names no setting of the class, or none with the axes and
    /// unique axis of the query.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("CrystalClass::setting_with", || {
            super::setting_with(self, query)
        })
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

    /// The lattice systems on whose lattices the class acts, those of its crystal system
    /// ([`CrystalSystem::lattice_systems`]), the same in every setting (`docs/conventions.md`,
    /// "Classifications").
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

    /// The Laue class: the class one of whose settings has the operations of the standard setting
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

    /// The unique axis of a setting of a monoclinic class: the basis vector along the twofold
    /// axis of rotation or normal to the mirror plane.
    #[must_use]
    pub fn unique_axis(self) -> Option<UniqueAxis> {
        self.entry().unique_axis
    }

    /// The axes of a setting of a trigonal or hexagonal class: hexagonal where c is the threefold
    /// or sixfold axis, as in every setting of a hexagonal class, rhombohedral otherwise; they
    /// choose its conventional coordinate system (`docs/conventions.md`, "Classifications").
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

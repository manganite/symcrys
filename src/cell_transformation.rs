//! Coordinate-system transformations between cells of a Bravais lattice (ITA Table 1.5.1.1).

use std::fmt;
use std::str::FromStr;

use crate::coordinates::CoordinateTransformation;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IntMat3, Mat3};
use crate::rational::{Rational, mat3_inv, mat3_mul};

/// One of the 14 three-dimensional Bravais lattice types in ITA notation (Table 1.3.4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BravaisLattice {
    /// Triclinic primitive (`aP`).
    #[cfg_attr(feature = "serde", serde(rename = "aP"))]
    AP,
    /// Monoclinic primitive (`mP`).
    #[cfg_attr(feature = "serde", serde(rename = "mP"))]
    MP,
    /// Monoclinic base-centred (`mS`).
    #[cfg_attr(feature = "serde", serde(rename = "mS"))]
    MS,
    /// Orthorhombic primitive (`oP`).
    #[cfg_attr(feature = "serde", serde(rename = "oP"))]
    OP,
    /// Orthorhombic one-face-centred (`oS`).
    #[cfg_attr(feature = "serde", serde(rename = "oS"))]
    OS,
    /// Orthorhombic body-centred (`oI`).
    #[cfg_attr(feature = "serde", serde(rename = "oI"))]
    OI,
    /// Orthorhombic face-centred (`oF`).
    #[cfg_attr(feature = "serde", serde(rename = "oF"))]
    OF,
    /// Tetragonal primitive (`tP`).
    #[cfg_attr(feature = "serde", serde(rename = "tP"))]
    TP,
    /// Tetragonal body-centred (`tI`).
    #[cfg_attr(feature = "serde", serde(rename = "tI"))]
    TI,
    /// Hexagonal primitive (`hP`).
    #[cfg_attr(feature = "serde", serde(rename = "hP"))]
    HP,
    /// Rhombohedral (`hR`).
    #[cfg_attr(feature = "serde", serde(rename = "hR"))]
    HR,
    /// Cubic primitive (`cP`).
    #[cfg_attr(feature = "serde", serde(rename = "cP"))]
    CP,
    /// Cubic body-centred (`cI`).
    #[cfg_attr(feature = "serde", serde(rename = "cI"))]
    CI,
    /// Cubic face-centred (`cF`).
    #[cfg_attr(feature = "serde", serde(rename = "cF"))]
    CF,
}

impl BravaisLattice {
    /// ITA Bravais lattice symbol (e.g. `"hR"`, `"cF"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AP => "aP",
            Self::MP => "mP",
            Self::MS => "mS",
            Self::OP => "oP",
            Self::OS => "oS",
            Self::OI => "oI",
            Self::OF => "oF",
            Self::TP => "tP",
            Self::TI => "tI",
            Self::HP => "hP",
            Self::HR => "hR",
            Self::CP => "cP",
            Self::CI => "cI",
            Self::CF => "cF",
        }
    }
}

impl fmt::Display for BravaisLattice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for BravaisLattice {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "aP" => Ok(Self::AP),
            "mP" => Ok(Self::MP),
            "mS" => Ok(Self::MS),
            "oP" => Ok(Self::OP),
            "oS" => Ok(Self::OS),
            "oI" => Ok(Self::OI),
            "oF" => Ok(Self::OF),
            "tP" => Ok(Self::TP),
            "tI" => Ok(Self::TI),
            "hP" => Ok(Self::HP),
            "hR" => Ok(Self::HR),
            "cP" => Ok(Self::CP),
            "cI" => Ok(Self::CI),
            "cF" => Ok(Self::CF),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidKey,
                format!("Unknown Bravais lattice: {s:?}"),
            )),
        }
    }
}

/// Six settings of an orthorhombic cell (ITA Table 1.5.4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OrthorhombicSetting {
    /// Standard setting `abc`.
    #[cfg_attr(feature = "serde", serde(rename = "abc"))]
    Abc,
    /// Setting `ba-c`.
    #[cfg_attr(feature = "serde", serde(rename = "ba-c"))]
    BaMinusC,
    /// Setting `cab`.
    #[cfg_attr(feature = "serde", serde(rename = "cab"))]
    Cab,
    /// Setting `-cba`.
    #[cfg_attr(feature = "serde", serde(rename = "-cba"))]
    MinusCba,
    /// Setting `bca`.
    #[cfg_attr(feature = "serde", serde(rename = "bca"))]
    Bca,
    /// Setting `a-cb`.
    #[cfg_attr(feature = "serde", serde(rename = "a-cb"))]
    AMinusCb,
}

/// All six orthorhombic settings in ITA Table 1.5.4.4 column order.
pub const ORTHORHOMBIC_SETTINGS: [OrthorhombicSetting; 6] = [
    OrthorhombicSetting::Abc,
    OrthorhombicSetting::BaMinusC,
    OrthorhombicSetting::Cab,
    OrthorhombicSetting::MinusCba,
    OrthorhombicSetting::Bca,
    OrthorhombicSetting::AMinusCb,
];

impl OrthorhombicSetting {
    /// ITA symbol of the orthorhombic setting.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Abc => "abc",
            Self::BaMinusC => "ba-c",
            Self::Cab => "cab",
            Self::MinusCba => "-cba",
            Self::Bca => "bca",
            Self::AMinusCb => "a-cb",
        }
    }
}

impl fmt::Display for OrthorhombicSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for OrthorhombicSetting {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "abc" => Ok(Self::Abc),
            "ba-c" => Ok(Self::BaMinusC),
            "cab" => Ok(Self::Cab),
            "-cba" => Ok(Self::MinusCba),
            "bca" => Ok(Self::Bca),
            "a-cb" => Ok(Self::AMinusCb),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidSetting,
                format!("Unknown orthorhombic setting: {s:?}"),
            )),
        }
    }
}

/// Unique axis of a monoclinic cell or setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum UniqueAxis {
    /// Unique axis `a`.
    A,
    /// Unique axis `b` (standard).
    B,
    /// Unique axis `c`.
    C,
}

impl UniqueAxis {
    /// Axis letter (`"a"`, `"b"`, or `"c"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
            Self::C => "c",
        }
    }
}

impl fmt::Display for UniqueAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for UniqueAxis {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            "c" => Ok(Self::C),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidSetting,
                format!("uniqueAxis must be a, b or c, not {s:?}"),
            )),
        }
    }
}

/// Conventional axes of a trigonal / `hR` cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum LatticeAxes {
    /// Hexagonal axes (triple hexagonal cell for `hR`).
    Hexagonal,
    /// Rhombohedral axes (primitive cell for `hR`).
    Rhombohedral,
}

impl FromStr for LatticeAxes {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "hexagonal" => Ok(Self::Hexagonal),
            "rhombohedral" => Ok(Self::Rhombohedral),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidSetting,
                format!("axes must be hexagonal or rhombohedral, not {s:?}"),
            )),
        }
    }
}

/// Setting option of a [`Cell`]: either an [`OrthorhombicSetting`] or `'obverse'`/`'reverse'` for `hR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum CellSetting {
    /// Orthorhombic setting.
    Orthorhombic(OrthorhombicSetting),
    /// Obverse setting of `hR` hexagonal axes.
    Obverse,
    /// Reverse setting of `hR` hexagonal axes.
    Reverse,
}

impl From<OrthorhombicSetting> for CellSetting {
    fn from(s: OrthorhombicSetting) -> Self {
        Self::Orthorhombic(s)
    }
}

impl FromStr for CellSetting {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "obverse" => Ok(Self::Obverse),
            "reverse" => Ok(Self::Reverse),
            _ => Ok(Self::Orthorhombic(OrthorhombicSetting::from_str(s)?)),
        }
    }
}

/// Cell centring specifier for [`Cell`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CellCentring {
    /// Primitive (`P`).
    P,
    /// A-face centred (`A`).
    A,
    /// C-face centred (`C`).
    C,
    /// Body-centred (`I`).
    I,
    /// All-face centred (`F`).
    F,
    /// Triple hexagonal (`H`).
    H,
    /// Triple rhombohedral (`D`).
    D,
}

impl CellCentring {
    /// Single-letter centring symbol.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::P => "P",
            Self::A => "A",
            Self::C => "C",
            Self::I => "I",
            Self::F => "F",
            Self::H => "H",
            Self::D => "D",
        }
    }
}

impl FromStr for CellCentring {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "P" => Ok(Self::P),
            "A" => Ok(Self::A),
            "C" => Ok(Self::C),
            "I" => Ok(Self::I),
            "F" => Ok(Self::F),
            "H" => Ok(Self::H),
            "D" => Ok(Self::D),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidSetting,
                format!("Unknown centring: {s:?}"),
            )),
        }
    }
}

/// Description of a cell of a Bravais lattice for [`cell_transformation`].
///
/// Any omitted (`None`) field takes the value of the conventional cell in the standard setting, so
/// `Cell::default()` denotes the conventional cell in the standard setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cell {
    /// Unique axis of a monoclinic cell (`mP`, `mS`).
    pub unique_axis: Option<UniqueAxis>,
    /// Cell choice (`1`, `2`, or `3`) of a monoclinic cell.
    pub cell_choice: Option<u8>,
    /// Orthorhombic setting, or `Obverse`/`Reverse` for hexagonal axes of `hR`.
    pub setting: Option<CellSetting>,
    /// Cell centring (`P`, `A`, `C`, `I`, `F`, `H`, or `D`).
    pub centring: Option<CellCentring>,
    /// Axes of an `hR` lattice (`Hexagonal` or `Rhombohedral`).
    pub axes: Option<LatticeAxes>,
    /// 1-based cell index where several cells share a centring (e.g. `1` for `C_1`).
    pub cell: Option<u8>,
}

impl Cell {
    /// Creates the default conventional cell in the standard setting.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            unique_axis: None,
            cell_choice: None,
            setting: None,
            centring: None,
            axes: None,
            cell: None,
        }
    }

    /// Sets `unique_axis`.
    #[must_use]
    pub const fn with_unique_axis(mut self, axis: UniqueAxis) -> Self {
        self.unique_axis = Some(axis);
        self
    }

    /// Sets `cell_choice` (1, 2, or 3).
    #[must_use]
    pub const fn with_cell_choice(mut self, choice: u8) -> Self {
        self.cell_choice = Some(choice);
        self
    }

    /// Sets `setting`.
    #[must_use]
    pub fn with_setting(mut self, setting: impl Into<CellSetting>) -> Self {
        self.setting = Some(setting.into());
        self
    }

    /// Sets `centring`.
    #[must_use]
    pub const fn with_centring(mut self, centring: CellCentring) -> Self {
        self.centring = Some(centring);
        self
    }

    /// Sets `axes`.
    #[must_use]
    pub const fn with_axes(mut self, axes: LatticeAxes) -> Self {
        self.axes = Some(axes);
        self
    }

    /// Sets the 1-based `cell` index.
    #[must_use]
    pub const fn with_cell(mut self, cell: u8) -> Self {
        self.cell = Some(cell);
        self
    }
}

/// Basis matrix `P` (columns `a', b', c'` in `a, b, c`) of an orthorhombic setting.
#[must_use]
pub(crate) const fn orthorhombic_setting_basis(setting: OrthorhombicSetting) -> IntMat3 {
    match setting {
        OrthorhombicSetting::Abc => [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        OrthorhombicSetting::BaMinusC => [[0, 1, 0], [1, 0, 0], [0, 0, -1]],
        OrthorhombicSetting::Cab => [[0, 1, 0], [0, 0, 1], [1, 0, 0]],
        OrthorhombicSetting::MinusCba => [[0, 0, 1], [0, 1, 0], [-1, 0, 0]],
        OrthorhombicSetting::Bca => [[0, 0, 1], [1, 0, 0], [0, 1, 0]],
        OrthorhombicSetting::AMinusCb => [[1, 0, 0], [0, 0, 1], [0, -1, 0]],
    }
}

const fn int_mat_to_rational(m: IntMat3) -> [[Rational; 3]; 3] {
    [
        [
            Rational::from_int(m[0][0]),
            Rational::from_int(m[0][1]),
            Rational::from_int(m[0][2]),
        ],
        [
            Rational::from_int(m[1][0]),
            Rational::from_int(m[1][1]),
            Rational::from_int(m[1][2]),
        ],
        [
            Rational::from_int(m[2][0]),
            Rational::from_int(m[2][1]),
            Rational::from_int(m[2][2]),
        ],
    ]
}

const R_IDENTITY: [[Rational; 3]; 3] = int_mat_to_rational([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
const SIXFOLD: [[Rational; 3]; 3] = int_mat_to_rational([[1, -1, 0], [1, 0, 0], [0, 0, 1]]);
const THREEFOLD: [[Rational; 3]; 3] = int_mat_to_rational([[0, -1, 0], [1, -1, 0], [0, 0, 1]]);
const TWOFOLD: [[Rational; 3]; 3] = int_mat_to_rational([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
const FOURFOLD: [[Rational; 3]; 3] = int_mat_to_rational([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);

const MONOCLINIC_CHOICE2: [[Rational; 3]; 3] =
    int_mat_to_rational([[-1, 0, 1], [0, 1, 0], [-1, 0, 0]]);
const TETRAGONAL_1: [[Rational; 3]; 3] = int_mat_to_rational([[1, 1, 0], [-1, 1, 0], [0, 0, 1]]);
const ORTHOHEXAGONAL_1: [[Rational; 3]; 3] = int_mat_to_rational([[1, 1, 0], [0, 2, 0], [0, 0, 1]]);
const TRIPLE_HEXAGONAL_1: [[Rational; 3]; 3] =
    int_mat_to_rational([[1, 1, 0], [-1, 2, 0], [0, 0, 1]]);
const TRIPLE_RHOMBOHEDRAL_1: [[Rational; 3]; 3] =
    int_mat_to_rational([[1, 0, -1], [0, 1, -1], [1, 1, 1]]);

fn rational_power(m: [[Rational; 3]; 3], k: u8) -> Result<[[Rational; 3]; 3]> {
    let mut acc = R_IDENTITY;
    for _ in 0..k {
        acc = mat3_mul(acc, m)?;
    }
    Ok(acc)
}

/// Primitive rhombohedral basis `(a_R, b_R, c_R)` of the obverse setting in the triple hexagonal
/// cell `R_1` (ITA 2016 Table 1.5.1.1, p. 78).
pub(crate) fn obverse_rhombohedral_basis() -> Result<[[Rational; 3]; 3]> {
    let third = Rational::new(1, 3)?;
    let two_thirds = Rational::new(2, 3)?;
    let neg_third = Rational::new(-1, 3)?;
    let neg_two_thirds = Rational::new(-2, 3)?;
    Ok([
        [two_thirds, neg_third, neg_third],
        [third, third, neg_two_thirds],
        [third, third, third],
    ])
}

#[derive(Debug, Clone, Copy)]
enum ResolvedCell {
    Identity,
    Monoclinic { axis: UniqueAxis, choice: u8 },
    Orthorhombic(OrthorhombicSetting),
    PrimitiveOfI,
    PrimitiveOfF,
    TetragonalIndexed(u8),
    HexPC(u8),
    HexPH(u8),
    HexPD(u8),
    RhombohedralPrimitive,
    RhombohedralTriple { cell: u8, reverse: bool },
    RhombohedralMonoclinic { a_centred: bool, cell: u8 },
}

fn check_index(v: Option<u8>, max: u8, name: &str, who: &str) -> Result<u8> {
    match v {
        Some(n) if (1..=max).contains(&n) => Ok(n),
        _ => Err(SymcrysError::new(
            ErrorKind::InvalidSetting,
            format!("{who}: {name} must be between 1 and {max}"),
        )),
    }
}

fn validate_cell_fields(lattice: BravaisLattice, c: Cell, who: &str) -> Result<()> {
    let reject = |msg: &str| SymcrysError::new(ErrorKind::InvalidSetting, format!("{who}: {msg}"));
    match lattice {
        BravaisLattice::AP | BravaisLattice::CP | BravaisLattice::CI | BravaisLattice::CF => {
            if c.unique_axis.is_some()
                || c.cell_choice.is_some()
                || c.setting.is_some()
                || c.axes.is_some()
                || c.cell.is_some()
            {
                return Err(reject("this lattice takes only centring"));
            }
        }
        BravaisLattice::MP => {
            if c.setting.is_some() || c.axes.is_some() || c.cell.is_some() {
                return Err(reject(
                    "mP takes only unique_axis, cell_choice, and centring",
                ));
            }
        }
        BravaisLattice::MS => {
            if c.setting.is_some() || c.centring.is_some() || c.axes.is_some() || c.cell.is_some() {
                return Err(reject("mS takes only unique_axis and cell_choice"));
            }
        }
        BravaisLattice::OS => {
            if c.unique_axis.is_some()
                || c.cell_choice.is_some()
                || c.centring.is_some()
                || c.axes.is_some()
                || c.cell.is_some()
            {
                return Err(reject("oS takes only setting"));
            }
        }
        BravaisLattice::OP | BravaisLattice::OI | BravaisLattice::OF => {
            if c.unique_axis.is_some()
                || c.cell_choice.is_some()
                || c.axes.is_some()
                || c.cell.is_some()
            {
                return Err(reject(
                    "this orthorhombic lattice takes only setting and centring",
                ));
            }
        }
        BravaisLattice::TP | BravaisLattice::TI | BravaisLattice::HP => {
            if c.unique_axis.is_some()
                || c.cell_choice.is_some()
                || c.setting.is_some()
                || c.axes.is_some()
            {
                return Err(reject("this lattice takes only centring and cell"));
            }
        }
        BravaisLattice::HR => {
            if c.unique_axis.is_some() || c.cell_choice.is_some() {
                return Err(reject("hR does not take unique_axis or cell_choice"));
            }
        }
    }
    Ok(())
}

fn resolve_custom_centring(
    lattice: BravaisLattice,
    centring: CellCentring,
    c: Cell,
    who: &str,
) -> Result<ResolvedCell> {
    let reject = |msg: &str| SymcrysError::new(ErrorKind::InvalidSetting, format!("{who}: {msg}"));
    match (lattice, centring) {
        (BravaisLattice::TP, CellCentring::C) | (BravaisLattice::TI, CellCentring::F) => Ok(
            ResolvedCell::TetragonalIndexed(check_index(c.cell, 2, "cell", who)?),
        ),
        (BravaisLattice::HP, CellCentring::C) => {
            Ok(ResolvedCell::HexPC(check_index(c.cell, 3, "cell", who)?))
        }
        (BravaisLattice::HP, CellCentring::H) => {
            Ok(ResolvedCell::HexPH(check_index(c.cell, 3, "cell", who)?))
        }
        (BravaisLattice::HP, CellCentring::D) => {
            Ok(ResolvedCell::HexPD(check_index(c.cell, 2, "cell", who)?))
        }
        (BravaisLattice::HR, CellCentring::C | CellCentring::A) => {
            if c.axes.is_some() || c.setting.is_some() {
                return Err(reject("centring C or A of hR takes cell alone"));
            }
            let n = check_index(c.cell, 3, "cell", who)?;
            Ok(ResolvedCell::RhombohedralMonoclinic {
                a_centred: centring == CellCentring::A,
                cell: n,
            })
        }
        (
            BravaisLattice::OI
            | BravaisLattice::OF
            | BravaisLattice::TI
            | BravaisLattice::CI
            | BravaisLattice::CF,
            CellCentring::P,
        ) => {
            if let Some(s) = c.setting
                && s != CellSetting::Orthorhombic(OrthorhombicSetting::Abc)
            {
                return Err(reject(
                    "the primitive cell is given for the setting abc only",
                ));
            }
            Ok(
                if matches!(lattice, BravaisLattice::OF | BravaisLattice::CF) {
                    ResolvedCell::PrimitiveOfF
                } else {
                    ResolvedCell::PrimitiveOfI
                },
            )
        }
        _ => Err(reject(&format!(
            "centring {centring:?} is not valid for {lattice}"
        ))),
    }
}

fn resolve_cell(lattice: BravaisLattice, c: Cell, who: &str) -> Result<ResolvedCell> {
    let reject = |msg: &str| SymcrysError::new(ErrorKind::InvalidSetting, format!("{who}: {msg}"));
    validate_cell_fields(lattice, c, who)?;

    let own_centring = match lattice {
        BravaisLattice::AP
        | BravaisLattice::MP
        | BravaisLattice::OP
        | BravaisLattice::TP
        | BravaisLattice::HP
        | BravaisLattice::CP => Some(CellCentring::P),
        BravaisLattice::OI | BravaisLattice::TI | BravaisLattice::CI => Some(CellCentring::I),
        BravaisLattice::OF | BravaisLattice::CF => Some(CellCentring::F),
        BravaisLattice::MS | BravaisLattice::OS | BravaisLattice::HR => None,
    };

    if let Some(centring) = c.centring
        && Some(centring) != own_centring
    {
        return resolve_custom_centring(lattice, centring, c, who);
    }

    if c.cell.is_some() && lattice != BravaisLattice::HR {
        return Err(reject("cell is only given with an indexed centring"));
    }

    match lattice {
        BravaisLattice::MP | BravaisLattice::MS => {
            let axis = c.unique_axis.unwrap_or(UniqueAxis::B);
            let choice = match c.cell_choice {
                None => 1,
                Some(n) => check_index(Some(n), 3, "cell_choice", who)?,
            };
            Ok(ResolvedCell::Monoclinic { axis, choice })
        }
        BravaisLattice::OP | BravaisLattice::OS | BravaisLattice::OI | BravaisLattice::OF => {
            let setting = match c.setting {
                None => OrthorhombicSetting::Abc,
                Some(CellSetting::Orthorhombic(s)) => s,
                Some(_) => return Err(reject("setting must be an orthorhombic setting")),
            };
            Ok(ResolvedCell::Orthorhombic(setting))
        }
        BravaisLattice::HR => {
            if c.axes == Some(LatticeAxes::Rhombohedral) {
                if c.cell.is_some() || c.setting.is_some() {
                    return Err(reject("rhombohedral axes have one cell"));
                }
                return Ok(ResolvedCell::RhombohedralPrimitive);
            }
            let reverse = match c.setting {
                None | Some(CellSetting::Obverse) => false,
                Some(CellSetting::Reverse) => true,
                Some(CellSetting::Orthorhombic(_)) => {
                    return Err(reject("hR setting must be obverse or reverse"));
                }
            };
            let cell = match c.cell {
                None => 1,
                Some(n) => check_index(Some(n), 3, "cell", who)?,
            };
            Ok(ResolvedCell::RhombohedralTriple { cell, reverse })
        }
        _ => Ok(ResolvedCell::Identity),
    }
}

fn basis_of(resolved: ResolvedCell) -> Result<[[Rational; 3]; 3]> {
    let half = Rational::new(1, 2)?;
    let neg_half = Rational::new(-1, 2)?;
    let i_primitive = [
        [neg_half, half, half],
        [half, neg_half, half],
        [half, half, neg_half],
    ];
    let f_primitive = [
        [Rational::ZERO, half, half],
        [half, Rational::ZERO, half],
        [half, half, Rational::ZERO],
    ];

    match resolved {
        ResolvedCell::Identity => Ok(R_IDENTITY),
        ResolvedCell::PrimitiveOfI => Ok(i_primitive),
        ResolvedCell::PrimitiveOfF => Ok(f_primitive),
        ResolvedCell::Monoclinic { axis, choice } => {
            let relabel = match axis {
                UniqueAxis::B => R_IDENTITY,
                UniqueAxis::C => {
                    int_mat_to_rational(orthorhombic_setting_basis(OrthorhombicSetting::Cab))
                }
                UniqueAxis::A => {
                    int_mat_to_rational(orthorhombic_setting_basis(OrthorhombicSetting::Bca))
                }
            };
            mat3_mul(rational_power(MONOCLINIC_CHOICE2, choice - 1)?, relabel)
        }
        ResolvedCell::Orthorhombic(s) => Ok(int_mat_to_rational(orthorhombic_setting_basis(s))),
        ResolvedCell::TetragonalIndexed(n) => {
            mat3_mul(rational_power(FOURFOLD, n - 1)?, TETRAGONAL_1)
        }
        ResolvedCell::HexPC(n) => mat3_mul(rational_power(SIXFOLD, n - 1)?, ORTHOHEXAGONAL_1),
        ResolvedCell::HexPH(n) => mat3_mul(rational_power(SIXFOLD, n - 1)?, TRIPLE_HEXAGONAL_1),
        ResolvedCell::HexPD(n) => mat3_mul(rational_power(TWOFOLD, n - 1)?, TRIPLE_RHOMBOHEDRAL_1),
        ResolvedCell::RhombohedralPrimitive => obverse_rhombohedral_basis(),
        ResolvedCell::RhombohedralTriple { cell, reverse } => {
            let obverse = rational_power(THREEFOLD, cell - 1)?;
            if reverse {
                mat3_mul(TWOFOLD, obverse)
            } else {
                Ok(obverse)
            }
        }
        ResolvedCell::RhombohedralMonoclinic { a_centred, cell } => {
            let monoclinic_c1 = [
                [Rational::new(2, 3)?, Rational::ZERO, Rational::ZERO],
                [Rational::new(1, 3)?, Rational::ONE, Rational::ZERO],
                [Rational::new(-2, 3)?, Rational::ZERO, Rational::ONE],
            ];
            let c = mat3_mul(rational_power(THREEFOLD, cell - 1)?, monoclinic_c1)?;
            if a_centred {
                mat3_mul(
                    c,
                    int_mat_to_rational(orthorhombic_setting_basis(OrthorhombicSetting::Cab)),
                )
            } else {
                Ok(c)
            }
        }
    }
}

/// Computes the coordinate-system change `(P, 0)` from `from_cell` to `to_cell` of
/// `bravais_lattice` such that `(a', b', c') = (a, b, c) · P` (ITA Table 1.5.1.1).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`] if either cell specification is invalid for
/// `bravais_lattice`.
pub fn cell_transformation(
    bravais_lattice: BravaisLattice,
    from_cell: Cell,
    to_cell: Cell,
) -> Result<CoordinateTransformation> {
    let from = basis_of(resolve_cell(
        bravais_lattice,
        from_cell,
        "cell_transformation (from_cell)",
    )?)?;
    let to = basis_of(resolve_cell(
        bravais_lattice,
        to_cell,
        "cell_transformation (to_cell)",
    )?)?;
    let p = mat3_mul(mat3_inv(from)?, to)?;
    let linear_part: Mat3 = [
        [p[0][0].to_f64(), p[0][1].to_f64(), p[0][2].to_f64()],
        [p[1][0].to_f64(), p[1][1].to_f64(), p[1][2].to_f64()],
        [p[2][0].to_f64(), p[2][1].to_f64(), p[2][2].to_f64()],
    ];
    Ok(CoordinateTransformation::new(linear_part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rhombohedral_to_hexagonal_matches_ita_table() {
        let t = cell_transformation(
            BravaisLattice::HR,
            Cell::new().with_axes(LatticeAxes::Rhombohedral),
            Cell::new(),
        )
        .unwrap();
        let expected: Mat3 = [[1.0, 0.0, 1.0], [-1.0, 1.0, 1.0], [0.0, -1.0, 1.0]];
        for (i, row) in t.linear_part.iter().enumerate() {
            for (j, &val) in row.iter().enumerate() {
                assert!((val - expected[i][j]).abs() < 1e-12);
            }
        }
    }
}

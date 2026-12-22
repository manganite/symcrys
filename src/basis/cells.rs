//! The cells of the 14 Bravais lattices and the changes of basis between them (ITA 2016
//! Table 1.5.1.1, pp. 77–80), and the 5 Bravais lattices of the plane (ITA 2016 Table 2.1.1.1,
//! p. 143).
//!
//! Each cell has a basis in the conventional cell of the standard setting, the matrix whose columns
//! are its basis vectors in a, b, c; the change from one cell to another is P = B⁻¹·B′, computed
//! exactly. The bases follow from rules where ITA's definitions give one:
//!
//! - an orthorhombic setting from its symbol (`ba-c`: a′ = b, b′ = a, c′ = −c);
//! - the primitive cell of an I lattice t − a, t − b, t − c with t = (a + b + c)/2, of an F lattice
//!   its three centring vectors (b + c)/2, (a + c)/2, (a + b)/2;
//! - the primitive cell of `hR` the obverse centring vector (2/3, 1/3, 1/3) and its turns by the
//!   threefold rotation about c;
//! - monoclinic unique axes c and a the settings cab and bca, and cell choice k the step 1 → 2 of
//!   unique axis b applied k − 1 times, relabelled for the other axes;
//! - the further cells of each kind as the first turned by a rotation about c: tetragonal C₂ (F₂)
//!   by the fourfold, hexagonal C₂, C₃ and H₂, H₃ by the sixfold once and twice, D₂ by the twofold;
//!   the triple hexagonal cells R₂, R₃ of `hR` by the threefold, the monoclinic C₂, C₃ of `hR` from
//!   C₁ likewise, and A₁–A₃ as C₁–C₃ with unique axis c. These rotations are symmetries of their
//!   lattices;
//! - the reverse cells of `hR` as the obverse ones with a and b reversed, (−a, −b, c): a rotation
//!   by 180° about c, which is not a symmetry of the `hR` lattice and takes the obverse centring
//!   points onto the reverse ones.
//!
//! The first cell of each kind is convention data, as ITA defines it (marked below).

use std::fmt;
use std::str::FromStr;

use super::change::CoordinateChange;
use crate::error::{Error, Result, one_of};
use crate::math::{Matrix, Rational, Vector};
use crate::notation::names::{not_read, read_name};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "cells of lattices";

/// One of the 14 Bravais lattices of space, by its symbol, such as `hR` or `cF`: a letter for the
/// crystal family and a letter for the centring.
///
/// The first letter is `a` triclinic, `m` monoclinic, `o` orthorhombic, `t` tetragonal, `h`
/// hexagonal or `c` cubic; the second `P` primitive, `S` centred on one pair of faces, `I` body
/// centred, `F` centred on all faces or `R` rhombohedral. Made from its symbol, `"hR".parse()`,
/// whose case counts: `mP` is a lattice of space, `mp` one of the plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum BravaisLattice {
    /// `aP`, triclinic.
    AP,
    /// `mP`, monoclinic primitive.
    MP,
    /// `mS`, monoclinic centred.
    MS,
    /// `oP`, orthorhombic primitive.
    OP,
    /// `oS`, orthorhombic one-face centred.
    OS,
    /// `oI`, orthorhombic body centred.
    OI,
    /// `oF`, orthorhombic all-face centred.
    OF,
    /// `tP`, tetragonal primitive.
    TP,
    /// `tI`, tetragonal body centred.
    TI,
    /// `hP`, hexagonal primitive.
    HP,
    /// `hR`, rhombohedral.
    HR,
    /// `cP`, cubic primitive.
    CP,
    /// `cI`, cubic body centred.
    CI,
    /// `cF`, cubic face centred.
    CF,
}

impl BravaisLattice {
    /// The 14 lattices, from triclinic to cubic.
    pub const ALL: [Self; 14] = [
        Self::AP,
        Self::MP,
        Self::MS,
        Self::OP,
        Self::OS,
        Self::OI,
        Self::OF,
        Self::TP,
        Self::TI,
        Self::HP,
        Self::HR,
        Self::CP,
        Self::CI,
        Self::CF,
    ];

    /// The symbol, such as `mS`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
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

    /// Whether the conventional cell holds lattice points besides its corners: `false` for `aP`,
    /// `mP`, `oP`, `tP`, `hP` and `cP`, `true` for the others.
    ///
    /// The conventional cell of `hR` is the triple hexagonal cell R₁, so that `hR` is centred.
    ///
    /// ```
    /// use symcrys::lattices::BravaisLattice;
    ///
    /// assert!(BravaisLattice::OI.is_centred());
    /// assert!(BravaisLattice::HR.is_centred());
    /// assert!(!BravaisLattice::HP.is_centred());
    /// ```
    // Convention data: the centring types of the second letters of the symbols (ITA 2016
    // Table 2.1.1.2, p. 144; `S` stands for C, A, B or I, Table 2.1.1.1, p. 143, footnote ¶). ITA
    // gives `hR` two descriptions (Table 2.1.1.1); hexagonal axes are "preferred" (Table 2.1.1.2,
    // p. 144).
    #[must_use]
    pub const fn is_centred(self) -> bool {
        !matches!(
            self,
            Self::AP | Self::MP | Self::OP | Self::TP | Self::HP | Self::CP
        )
    }

    /// The conventional cell of the lattice in its standard setting: for a monoclinic lattice with
    /// unique axis b and cell choice 1, for `hR` the triple hexagonal cell R₁, obverse.
    pub fn conventional_cell(self) -> LatticeCell {
        match self {
            Self::AP => LatticeCell::AP,
            Self::MP => LatticeCell::MP(MonoclinicCell::default()),
            Self::MS => LatticeCell::MS(MonoclinicCell::default()),
            Self::OP => LatticeCell::OP(OrthorhombicSetting::default()),
            Self::OS => LatticeCell::OS(OrthorhombicSetting::default()),
            Self::OI => LatticeCell::OI(CentredOrthorhombicCell::default()),
            Self::OF => LatticeCell::OF(CentredOrthorhombicCell::default()),
            Self::TP => LatticeCell::TP(PrimitiveTetragonalCell::default()),
            Self::TI => LatticeCell::TI(BodyCentredTetragonalCell::default()),
            Self::HP => LatticeCell::HP(HexagonalCell::default()),
            Self::HR => LatticeCell::HR(RhombohedralCell::default()),
            Self::CP => LatticeCell::CP,
            Self::CI => LatticeCell::CI(CentredCubicCell::default()),
            Self::CF => LatticeCell::CF(CentredCubicCell::default()),
        }
    }
}

impl fmt::Display for BravaisLattice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl FromStr for BravaisLattice {
    type Err = Error;

    /// Reads the symbol, such as `hR`, with white space around it. Its case counts: `mP` is a
    /// lattice of space, `mp` one of the plane.
    ///
    /// ```
    /// use symcrys::lattices::BravaisLattice;
    ///
    /// assert_eq!(" hR ".parse::<BravaisLattice>()?, BravaisLattice::HR);
    /// assert!("hr".parse::<BravaisLattice>().is_err());
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("BravaisLattice::from_str", || {
            read_lattice(text, &Self::ALL, "a Bravais lattice")
        })
    }
}

/// The Bravais lattice of `all` whose symbol `text` is, with any white space around it. Not by
/// `read_name`, since the case of its letters has a meaning: the letter of the centring is upper
/// case for a lattice of space (`mP`, `oP`) and lower case for one of the plane (`mp`, `op`; ITA
/// 2016 Table 2.1.1.1, p. 143).
fn read_lattice<L: Copy + fmt::Display>(text: &str, all: &[L], what: &str) -> Result<L> {
    let symbol = text.trim();
    all.iter()
        .copied()
        .find(|lattice| lattice.to_string() == symbol)
        .ok_or_else(|| not_read(text, one_of(what, all)))
}

/// One of the 5 Bravais lattices of the plane, by its symbol: `mp` oblique, `op` rectangular, `oc`
/// rectangular and centred, `tp` square, `hp` hexagonal.
///
/// [`PlaneGroup::bravais_lattice`](crate::plane_groups::PlaneGroup::bravais_lattice) gives the
/// lattice of a plane group. Made from its symbol, `"oc".parse()`, whose case counts: `mp` is a
/// lattice of the plane, `mP` one of space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum PlaneBravaisLattice {
    /// `mp`, oblique primitive.
    Mp,
    /// `op`, rectangular primitive.
    Op,
    /// `oc`, rectangular centred.
    Oc,
    /// `tp`, square primitive.
    Tp,
    /// `hp`, hexagonal primitive.
    Hp,
}

impl PlaneBravaisLattice {
    /// The 5 lattices, `mp`, `op`, `oc`, `tp` and `hp`.
    pub const ALL: [Self; 5] = [Self::Mp, Self::Op, Self::Oc, Self::Tp, Self::Hp];

    /// The symbol, such as `oc`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Mp => "mp",
            Self::Op => "op",
            Self::Oc => "oc",
            Self::Tp => "tp",
            Self::Hp => "hp",
        }
    }

    /// Whether the conventional cell holds a lattice point at its centre: `true` for `oc` alone.
    ///
    /// ```
    /// use symcrys::lattices::PlaneBravaisLattice;
    ///
    /// assert!(PlaneBravaisLattice::Oc.is_centred());
    /// assert!(!PlaneBravaisLattice::Op.is_centred());
    /// ```
    // Convention data: the centring type `c` of the second letter of the symbol (ITA 2016
    // Table 2.1.1.2, p. 144).
    #[must_use]
    pub const fn is_centred(self) -> bool {
        matches!(self, Self::Oc)
    }
}

impl fmt::Display for PlaneBravaisLattice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl FromStr for PlaneBravaisLattice {
    type Err = Error;

    /// Reads the symbol, such as `oc`, with white space around it. Its case counts: `mp` is a
    /// lattice of the plane, `mP` one of space.
    ///
    /// ```
    /// use symcrys::lattices::PlaneBravaisLattice;
    ///
    /// assert_eq!(" oc ".parse::<PlaneBravaisLattice>()?, PlaneBravaisLattice::Oc);
    /// assert!("oP".parse::<PlaneBravaisLattice>().is_err());
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("PlaneBravaisLattice::from_str", || {
            read_lattice(text, &Self::ALL, "a Bravais lattice of the plane")
        })
    }
}

/// The unique axis of a monoclinic cell, the one along the twofold axis or normal to the mirror
/// plane: a, b (the standard) or c.
///
/// It selects a setting of a monoclinic group
/// ([`SettingQuery::unique_axis`](crate::SettingQuery::unique_axis)) and a cell of a monoclinic
/// lattice ([`MonoclinicCell`]). Made from its letter, `"c".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum UniqueAxis {
    /// Unique axis a.
    A,
    /// Unique axis b, the standard.
    #[default]
    B,
    /// Unique axis c.
    C,
}

impl UniqueAxis {
    /// The three unique axes, a, b and c.
    ///
    /// ```
    /// use symcrys::lattices::UniqueAxis;
    ///
    /// assert_eq!(UniqueAxis::ALL.len(), 3);
    /// assert_eq!(UniqueAxis::ALL[0], UniqueAxis::A);
    /// ```
    pub const ALL: [Self; 3] = [Self::A, Self::B, Self::C];

    /// The letter: `a`, `b` or `c`.
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::A => 'a',
            Self::B => 'b',
            Self::C => 'c',
        }
    }
}

impl fmt::Display for UniqueAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Write::write_char(f, self.letter())
    }
}

impl FromStr for UniqueAxis {
    type Err = Error;

    /// Reads the letter, `a`, `b` or `c`, in any case and with white space around it.
    ///
    /// ```
    /// use symcrys::lattices::UniqueAxis;
    ///
    /// assert_eq!("c".parse::<UniqueAxis>()?, UniqueAxis::C);
    /// assert_eq!(" B ".parse::<UniqueAxis>()?, UniqueAxis::B);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("UniqueAxis::from_str", || {
            read_name(text, &Self::ALL, &[], "a unique axis")
        })
    }
}

/// One of the three choices of the edges normal to the unique axis of a monoclinic cell, numbered 1
/// (the standard), 2 and 3.
///
/// They give the centred lattice `mS` a cell of another centring each: C, A and I with unique axis
/// b; A, B and I with unique axis c; B, C and I with unique axis a. Made from its number,
/// `CellChoice::try_from(2)` or `"2".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum CellChoice {
    /// Cell choice 1, the standard.
    #[default]
    One,
    /// Cell choice 2.
    Two,
    /// Cell choice 3.
    Three,
}

impl CellChoice {
    /// The three cell choices, 1, 2 and 3.
    ///
    /// ```
    /// use symcrys::lattices::CellChoice;
    ///
    /// assert_eq!(CellChoice::ALL.len(), 3);
    /// assert_eq!(CellChoice::ALL[0], CellChoice::One);
    /// ```
    pub const ALL: [Self; 3] = [Self::One, Self::Two, Self::Three];

    /// The number: 1, 2 or 3.
    #[must_use]
    pub const fn number(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
        }
    }
}

impl fmt::Display for CellChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.number())
    }
}

impl FromStr for CellChoice {
    type Err = Error;

    /// Reads the number, `1`, `2` or `3`, with white space around it.
    ///
    /// ```
    /// use symcrys::lattices::CellChoice;
    ///
    /// assert_eq!(" 2 ".parse::<CellChoice>()?, CellChoice::Two);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CellChoice::from_str", || {
            read_name(text, &Self::ALL, &[], "a cell choice")
        })
    }
}

impl TryFrom<u8> for CellChoice {
    type Error = Error;

    /// The cell choice of the number 1, 2 or 3.
    fn try_from(n: u8) -> Result<Self> {
        crate::error::named("CellChoice::try_from", || {
            Self::ALL
                .into_iter()
                .find(|choice| choice.number() == n)
                .ok_or(Error::InvalidInput {
                    operation: OPERATION,
                    // The numbers are written out: the reason of this variant is a constant text.
                    reason: "the number is no cell choice: pass 1, 2 or 3",
                })
        })
    }
}

/// A cell of a monoclinic lattice, given by its unique axis and its cell choice; the default is the
/// standard one, unique axis b and cell choice 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct MonoclinicCell {
    /// The unique axis.
    pub unique_axis: UniqueAxis,
    /// The cell choice.
    pub cell_choice: CellChoice,
}

/// One of the six ways to name the axes of an orthorhombic cell.
///
/// Its symbol gives the new axes a′, b′, c′ in the standard axes a, b, c, a reversed one with `-`:
/// `cab` is a′ = c, b′ = a, c′ = b, and `ba-c` is a′ = b, b′ = a, c′ = −c. Made from its symbol,
/// `"ba-c".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum OrthorhombicSetting {
    /// `abc`, the standard.
    #[default]
    Abc,
    /// `ba-c`: a′ = b, b′ = a, c′ = −c.
    BaMinusC,
    /// `cab`: a′ = c, b′ = a, c′ = b.
    Cab,
    /// `-cba`: a′ = −c, b′ = b, c′ = a.
    MinusCba,
    /// `bca`: a′ = b, b′ = c, c′ = a.
    Bca,
    /// `a-cb`: a′ = a, b′ = −c, c′ = b.
    AMinusCb,
}

impl OrthorhombicSetting {
    /// The six settings, the standard `abc` first.
    pub const ALL: [Self; 6] = [
        Self::Abc,
        Self::BaMinusC,
        Self::Cab,
        Self::MinusCba,
        Self::Bca,
        Self::AMinusCb,
    ];

    /// The new basis vectors a′, b′, c′, each as the index of the standard vector (0 for a) and
    /// its sign.
    const fn axes(self) -> [(usize, i64); 3] {
        match self {
            Self::Abc => [(0, 1), (1, 1), (2, 1)],
            Self::BaMinusC => [(1, 1), (0, 1), (2, -1)],
            Self::Cab => [(2, 1), (0, 1), (1, 1)],
            Self::MinusCba => [(2, -1), (1, 1), (0, 1)],
            Self::Bca => [(1, 1), (2, 1), (0, 1)],
            Self::AMinusCb => [(0, 1), (2, -1), (1, 1)],
        }
    }

    /// The matrix whose columns are the axes a′, b′, c′ of the setting in the standard axes a, b,
    /// c.
    // The matrix P of ITA 2016 eq. (1.5.1.4), p. 76.
    #[must_use]
    pub fn basis(self) -> Matrix<i64, 3> {
        let mut p = [[0; 3]; 3];
        for (j, (i, sign)) in self.axes().into_iter().enumerate() {
            p[i][j] = sign;
        }
        Matrix::new(p)
    }

    /// The symbol, such as `ba-c`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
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
        f.write_str(self.symbol())
    }
}

impl FromStr for OrthorhombicSetting {
    type Err = Error;

    /// Reads the symbol, such as `ba-c`, in any case and with white space around it, but none in
    /// place of its `-`, which is a sign.
    ///
    /// ```
    /// use symcrys::lattices::OrthorhombicSetting;
    ///
    /// assert_eq!("ba-c".parse::<OrthorhombicSetting>()?, OrthorhombicSetting::BaMinusC);
    /// assert!("ba c".parse::<OrthorhombicSetting>().is_err());
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("OrthorhombicSetting::from_str", || {
            // Not by `read_name`: the `-` of a symbol is the overbar of the letter after it, no
            // join of two words, so that `ba c` is not `ba-c`.
            let symbol = text.trim();
            Self::ALL
                .into_iter()
                .find(|setting| setting.symbol().eq_ignore_ascii_case(symbol))
                .ok_or_else(|| not_read(text, one_of("an orthorhombic setting", Self::ALL)))
        })
    }
}

/// A cell of a centred orthorhombic lattice, `oI` or `oF`: the conventional cell in one of the six
/// settings, or a primitive cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum CentredOrthorhombicCell {
    /// The conventional cell in a setting; in the setting `abc` the default.
    Conventional(OrthorhombicSetting),
    /// The primitive cell of the setting `abc`: for `oI` a′ = (−a + b + c)/2, b′ = (a − b + c)/2,
    /// c′ = (a + b − c)/2, for `oF` a′ = (b + c)/2, b′ = (a + c)/2, c′ = (a + b)/2.
    Primitive,
}

impl Default for CentredOrthorhombicCell {
    fn default() -> Self {
        Self::Conventional(OrthorhombicSetting::Abc)
    }
}

/// A cell of a primitive tetragonal lattice `tP`: the conventional cell, or a C-centred cell C₁ or
/// C₂ of twice its volume.
///
/// Made from its name, `"conventional".parse()` or `"C1".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum PrimitiveTetragonalCell {
    /// The conventional cell, the default.
    #[default]
    Conventional,
    /// The C-centred cell C₁: a′ = a − b, b′ = a + b, c′ = c.
    C1,
    /// The C-centred cell C₂: a′ = a + b, b′ = −a + b, c′ = c.
    C2,
}

impl PrimitiveTetragonalCell {
    /// The three cells, the conventional one first.
    ///
    /// ```
    /// use symcrys::lattices::PrimitiveTetragonalCell;
    ///
    /// assert_eq!(PrimitiveTetragonalCell::ALL.len(), 3);
    /// assert_eq!(PrimitiveTetragonalCell::ALL[0], PrimitiveTetragonalCell::Conventional);
    /// ```
    pub const ALL: [Self; 3] = [Self::Conventional, Self::C1, Self::C2];
}

impl fmt::Display for PrimitiveTetragonalCell {
    /// Writes `conventional`, `C1` or `C2`.
    ///
    /// ```
    /// use symcrys::lattices::PrimitiveTetragonalCell;
    ///
    /// assert_eq!(PrimitiveTetragonalCell::C1.to_string(), "C1");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Conventional => "conventional",
            Self::C1 => "C1",
            Self::C2 => "C2",
        })
    }
}

impl FromStr for PrimitiveTetragonalCell {
    type Err = Error;

    /// Reads `conventional`, `C1` or `C2`, in any case and with white space around it, the number
    /// also as a subscript (`C₁`).
    ///
    /// ```
    /// use symcrys::lattices::PrimitiveTetragonalCell;
    ///
    /// assert_eq!("C₂".parse::<PrimitiveTetragonalCell>()?, PrimitiveTetragonalCell::C2);
    /// assert_eq!(
    ///     "Conventional".parse::<PrimitiveTetragonalCell>()?,
    ///     PrimitiveTetragonalCell::Conventional
    /// );
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("PrimitiveTetragonalCell::from_str", || {
            read_name(text, &Self::ALL, &[], "a cell of a tP lattice")
        })
    }
}

/// A cell of a body-centred tetragonal lattice `tI`: the conventional cell, an F-centred cell F₁ or
/// F₂ of twice its volume, or a primitive cell.
///
/// Made from its name, `"conventional".parse()`, `"F1".parse()` or `"primitive".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum BodyCentredTetragonalCell {
    /// The conventional cell, the default.
    #[default]
    Conventional,
    /// The F-centred cell F₁: a′ = a − b, b′ = a + b, c′ = c.
    F1,
    /// The F-centred cell F₂: a′ = a + b, b′ = −a + b, c′ = c.
    F2,
    /// The primitive cell: a′ = (−a + b + c)/2, b′ = (a − b + c)/2, c′ = (a + b − c)/2.
    Primitive,
}

impl BodyCentredTetragonalCell {
    /// The four cells, the conventional one first.
    ///
    /// ```
    /// use symcrys::lattices::BodyCentredTetragonalCell;
    ///
    /// assert_eq!(BodyCentredTetragonalCell::ALL.len(), 4);
    /// assert_eq!(BodyCentredTetragonalCell::ALL[0], BodyCentredTetragonalCell::Conventional);
    /// ```
    pub const ALL: [Self; 4] = [Self::Conventional, Self::F1, Self::F2, Self::Primitive];
}

impl fmt::Display for BodyCentredTetragonalCell {
    /// Writes `conventional`, `F1`, `F2` or `primitive`.
    ///
    /// ```
    /// use symcrys::lattices::BodyCentredTetragonalCell;
    ///
    /// assert_eq!(BodyCentredTetragonalCell::F2.to_string(), "F2");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Conventional => "conventional",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::Primitive => "primitive",
        })
    }
}

impl FromStr for BodyCentredTetragonalCell {
    type Err = Error;

    /// Reads `conventional`, `F1`, `F2` or `primitive`, in any case and with white space around it,
    /// the number also as a subscript (`F₁`).
    ///
    /// ```
    /// use symcrys::lattices::BodyCentredTetragonalCell;
    ///
    /// assert_eq!("f1".parse::<BodyCentredTetragonalCell>()?, BodyCentredTetragonalCell::F1);
    /// assert_eq!("F₂".parse::<BodyCentredTetragonalCell>()?, BodyCentredTetragonalCell::F2);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("BodyCentredTetragonalCell::from_str", || {
            read_name(text, &Self::ALL, &[], "a cell of a tI lattice")
        })
    }
}

/// A cell of a hexagonal lattice `hP`: the conventional cell, or one of the larger cells C₁ to C₃,
/// H₁ to H₃, D₁ and D₂.
///
/// C₁ to C₃ are orthohexagonal, C-centred with right angles, H₁ to H₃ triple hexagonal, and D₁ and
/// D₂ triple rhombohedral. Made from its name, `"conventional".parse()` or `"H1".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum HexagonalCell {
    /// The conventional cell, the default.
    #[default]
    Conventional,
    /// The orthohexagonal C-centred cell C₁: a′ = a, b′ = a + 2b, c′ = c.
    C1,
    /// The orthohexagonal C-centred cell C₂: a′ = a + b, b′ = −a + b, c′ = c.
    C2,
    /// The orthohexagonal C-centred cell C₃: a′ = b, b′ = −2a − b, c′ = c.
    C3,
    /// The triple hexagonal cell H₁: a′ = a − b, b′ = a + 2b, c′ = c.
    H1,
    /// The triple hexagonal cell H₂: a′ = 2a + b, b′ = −a + b, c′ = c.
    H2,
    /// The triple hexagonal cell H₃: a′ = a + 2b, b′ = −2a − b, c′ = c.
    H3,
    /// The triple rhombohedral cell D₁: a′ = a + c, b′ = b + c, c′ = −a − b + c.
    D1,
    /// The triple rhombohedral cell D₂: a′ = −a + c, b′ = −b + c, c′ = a + b + c.
    D2,
}

impl HexagonalCell {
    /// The nine cells, the conventional one first.
    ///
    /// ```
    /// use symcrys::lattices::HexagonalCell;
    ///
    /// assert_eq!(HexagonalCell::ALL.len(), 9);
    /// assert_eq!(HexagonalCell::ALL[0], HexagonalCell::Conventional);
    /// ```
    pub const ALL: [Self; 9] = [
        Self::Conventional,
        Self::C1,
        Self::C2,
        Self::C3,
        Self::H1,
        Self::H2,
        Self::H3,
        Self::D1,
        Self::D2,
    ];
}

impl fmt::Display for HexagonalCell {
    /// Writes `conventional`, `C1` to `C3`, `H1` to `H3`, `D1` or `D2`.
    ///
    /// ```
    /// use symcrys::lattices::HexagonalCell;
    ///
    /// assert_eq!(HexagonalCell::H3.to_string(), "H3");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Conventional => "conventional",
            Self::C1 => "C1",
            Self::C2 => "C2",
            Self::C3 => "C3",
            Self::H1 => "H1",
            Self::H2 => "H2",
            Self::H3 => "H3",
            Self::D1 => "D1",
            Self::D2 => "D2",
        })
    }
}

impl FromStr for HexagonalCell {
    type Err = Error;

    /// Reads `conventional`, `C1` to `C3`, `H1` to `H3`, `D1` or `D2`, in any case and with white
    /// space around it, the number also as a subscript (`H₁`).
    ///
    /// ```
    /// use symcrys::lattices::HexagonalCell;
    ///
    /// assert_eq!("D₁".parse::<HexagonalCell>()?, HexagonalCell::D1);
    /// assert_eq!(" c2 ".parse::<HexagonalCell>()?, HexagonalCell::C2);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("HexagonalCell::from_str", || {
            read_name(text, &Self::ALL, &[], "a cell of an hP lattice")
        })
    }
}

/// How the triple hexagonal cell of a rhombohedral lattice `hR` is centred: obverse (the standard)
/// or reverse.
///
/// The reverse cell has the axes −a, −b, c of the obverse cell. Made from its name,
/// `"reverse".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum RhombohedralSetting {
    /// Lattice points at 0, 0, 0; 2/3, 1/3, 1/3 and 1/3, 2/3, 2/3; the standard.
    #[default]
    Obverse,
    /// Lattice points at 0, 0, 0; 1/3, 2/3, 1/3 and 2/3, 1/3, 2/3.
    Reverse,
}

impl RhombohedralSetting {
    /// The two settings, obverse and reverse.
    ///
    /// ```
    /// use symcrys::lattices::RhombohedralSetting;
    ///
    /// assert_eq!(RhombohedralSetting::ALL.len(), 2);
    /// assert_eq!(RhombohedralSetting::ALL[0], RhombohedralSetting::Obverse);
    /// ```
    pub const ALL: [Self; 2] = [Self::Obverse, Self::Reverse];
}

impl fmt::Display for RhombohedralSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Obverse => "obverse",
            Self::Reverse => "reverse",
        })
    }
}

impl FromStr for RhombohedralSetting {
    type Err = Error;

    /// Reads `obverse` or `reverse`, in any case and with white space around it.
    ///
    /// ```
    /// use symcrys::lattices::RhombohedralSetting;
    ///
    /// assert_eq!("Reverse".parse::<RhombohedralSetting>()?, RhombohedralSetting::Reverse);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("RhombohedralSetting::from_str", || {
            read_name(text, &Self::ALL, &[], "a setting of a rhombohedral lattice")
        })
    }
}

/// One of the three triple hexagonal cells R₁, R₂, R₃ of a rhombohedral lattice `hR`, which have
/// the axis c in common.
///
/// In the axes of R₁ (the standard), R₂ has a′ = b, b′ = −a − b and R₃ a′ = −a − b, b′ = a. Whether
/// the cell is obverse or reverse, a [`RhombohedralSetting`] says. Made from its name,
/// `"R1".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum TripleHexagonalCell {
    /// R₁, the standard.
    #[default]
    R1,
    /// R₂: a′ = b, b′ = −a − b, c′ = c in the axes of R₁.
    R2,
    /// R₃: a′ = −a − b, b′ = a, c′ = c in the axes of R₁.
    R3,
}

impl TripleHexagonalCell {
    /// The three cells R₁, R₂, R₃.
    ///
    /// ```
    /// use symcrys::lattices::TripleHexagonalCell;
    ///
    /// assert_eq!(TripleHexagonalCell::ALL.len(), 3);
    /// assert_eq!(TripleHexagonalCell::ALL[0], TripleHexagonalCell::R1);
    /// ```
    pub const ALL: [Self; 3] = [Self::R1, Self::R2, Self::R3];
}

impl fmt::Display for TripleHexagonalCell {
    /// Writes `R1`, `R2` or `R3`.
    ///
    /// ```
    /// use symcrys::lattices::TripleHexagonalCell;
    ///
    /// assert_eq!(TripleHexagonalCell::R2.to_string(), "R2");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::R1 => "R1",
            Self::R2 => "R2",
            Self::R3 => "R3",
        })
    }
}

impl FromStr for TripleHexagonalCell {
    type Err = Error;

    /// Reads `R1`, `R2` or `R3`, in any case and with white space around it, the number also as a
    /// subscript (`R₁`).
    ///
    /// ```
    /// use symcrys::lattices::TripleHexagonalCell;
    ///
    /// assert_eq!("r1".parse::<TripleHexagonalCell>()?, TripleHexagonalCell::R1);
    /// assert_eq!("R₃".parse::<TripleHexagonalCell>()?, TripleHexagonalCell::R3);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("TripleHexagonalCell::from_str", || {
            read_name(text, &Self::ALL, &[], "a triple hexagonal cell")
        })
    }
}

/// A cell of a rhombohedral lattice `hR`: the primitive cell of rhombohedral axes, a triple
/// hexagonal cell R₁ to R₃, or a centred monoclinic cell C₁ to C₃, A₁ to A₃.
///
/// The default is the triple hexagonal cell R₁, obverse; the axes of the others are given in its
/// axes a, b, c. ITA calls the three monoclinic cells of a centring cell choices 1 to 3; unlike
/// those of a [`CellChoice`], they are centred alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum RhombohedralCell {
    /// The primitive cell of rhombohedral axes: a′ = (2a + b + c)/3, b′ = (−a + b + c)/3,
    /// c′ = (−a − 2b + c)/3.
    Rhombohedral,
    /// A triple hexagonal cell, obverse or reverse.
    Hexagonal(TripleHexagonalCell, RhombohedralSetting),
    /// The C-centred monoclinic cell C₁, unique axis b: a′ = (2a + b − 2c)/3, b′ = b, c′ = c.
    C1,
    /// The C-centred monoclinic cell C₂, unique axis b: a′ = (−a + b − 2c)/3, b′ = −a − b, c′ = c.
    C2,
    /// The C-centred monoclinic cell C₃, unique axis b: a′ = (−a − 2b − 2c)/3, b′ = a, c′ = c.
    C3,
    /// The A-centred monoclinic cell A₁, unique axis c: the axes c′, a′, b′ of C₁.
    A1,
    /// The A-centred monoclinic cell A₂, unique axis c: the axes c′, a′, b′ of C₂.
    A2,
    /// The A-centred monoclinic cell A₃, unique axis c: the axes c′, a′, b′ of C₃.
    A3,
}

impl Default for RhombohedralCell {
    /// The triple hexagonal cell R₁, obverse.
    fn default() -> Self {
        Self::Hexagonal(TripleHexagonalCell::R1, RhombohedralSetting::Obverse)
    }
}

/// A cell of a centred cubic lattice, `cI` or `cF`: the conventional cell or a primitive cell.
///
/// Made from its name, `"conventional".parse()` or `"primitive".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum CentredCubicCell {
    /// The conventional cell, the default.
    #[default]
    Conventional,
    /// The primitive cell: for `cI` a′ = (−a + b + c)/2, b′ = (a − b + c)/2, c′ = (a + b − c)/2,
    /// for `cF` a′ = (b + c)/2, b′ = (a + c)/2, c′ = (a + b)/2.
    Primitive,
}

impl CentredCubicCell {
    /// The two cells, conventional and primitive.
    ///
    /// ```
    /// use symcrys::lattices::CentredCubicCell;
    ///
    /// assert_eq!(CentredCubicCell::ALL.len(), 2);
    /// assert_eq!(CentredCubicCell::ALL[0], CentredCubicCell::Conventional);
    /// ```
    pub const ALL: [Self; 2] = [Self::Conventional, Self::Primitive];
}

impl fmt::Display for CentredCubicCell {
    /// Writes `conventional` or `primitive`.
    ///
    /// ```
    /// use symcrys::lattices::CentredCubicCell;
    ///
    /// assert_eq!(CentredCubicCell::Primitive.to_string(), "primitive");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Conventional => "conventional",
            Self::Primitive => "primitive",
        })
    }
}

impl FromStr for CentredCubicCell {
    type Err = Error;

    /// Reads `conventional` or `primitive`, in any case and with white space around it.
    ///
    /// ```
    /// use symcrys::lattices::CentredCubicCell;
    ///
    /// assert_eq!("Primitive".parse::<CentredCubicCell>()?, CentredCubicCell::Primitive);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CentredCubicCell::from_str", || {
            read_name(text, &Self::ALL, &[], "a cell of a cI or cF lattice")
        })
    }
}

/// A cell of a Bravais lattice of space: it names the lattice and one of its usual cells.
///
/// One lattice is described in many cells, the conventional one, primitive ones and larger ones;
/// [`change_to`](Self::change_to) gives the change of coordinates from one to another.
/// [`BravaisLattice::conventional_cell`] gives the conventional cell of a lattice.
///
/// # Printed source
///
/// ITA 2016 Table 1.5.1.1 (pp. 77–80), which prints the main changes; the cell R from which it
/// gives the monoclinic cells of `hR` is R₁, obverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum LatticeCell {
    /// A cell of `aP`: the conventional cell only.
    #[cfg_attr(feature = "serde", serde(rename = "aP"))]
    AP,
    /// A cell of `mP`.
    #[cfg_attr(feature = "serde", serde(rename = "mP"))]
    MP(MonoclinicCell),
    /// A cell of `mS`.
    #[cfg_attr(feature = "serde", serde(rename = "mS"))]
    MS(MonoclinicCell),
    /// A cell of `oP`.
    #[cfg_attr(feature = "serde", serde(rename = "oP"))]
    OP(OrthorhombicSetting),
    /// A cell of `oS`.
    #[cfg_attr(feature = "serde", serde(rename = "oS"))]
    OS(OrthorhombicSetting),
    /// A cell of `oI`.
    #[cfg_attr(feature = "serde", serde(rename = "oI"))]
    OI(CentredOrthorhombicCell),
    /// A cell of `oF`.
    #[cfg_attr(feature = "serde", serde(rename = "oF"))]
    OF(CentredOrthorhombicCell),
    /// A cell of `tP`.
    #[cfg_attr(feature = "serde", serde(rename = "tP"))]
    TP(PrimitiveTetragonalCell),
    /// A cell of `tI`.
    #[cfg_attr(feature = "serde", serde(rename = "tI"))]
    TI(BodyCentredTetragonalCell),
    /// A cell of `hP`.
    #[cfg_attr(feature = "serde", serde(rename = "hP"))]
    HP(HexagonalCell),
    /// A cell of `hR`.
    #[cfg_attr(feature = "serde", serde(rename = "hR"))]
    HR(RhombohedralCell),
    /// A cell of `cP`: the conventional cell only.
    #[cfg_attr(feature = "serde", serde(rename = "cP"))]
    CP,
    /// A cell of `cI`.
    #[cfg_attr(feature = "serde", serde(rename = "cI"))]
    CI(CentredCubicCell),
    /// A cell of `cF`.
    #[cfg_attr(feature = "serde", serde(rename = "cF"))]
    CF(CentredCubicCell),
}

/// The matrices of the cells below have entries of magnitude at most 2 with denominators 1, 2, 3
/// and products of a few of them: no operation on them overflows.
const SMALL: &str = "the bases of the cells have small entries";

fn integer(m: [[i64; 3]; 3]) -> Matrix<Rational, 3> {
    Matrix::new(m).to_rational().expect(SMALL)
}

fn thirds(m: [[i64; 3]; 3]) -> Matrix<Rational, 3> {
    Matrix::new(m).map(|x| Rational::new(x, 3).expect(SMALL))
}

fn product(a: &Matrix<Rational, 3>, b: &Matrix<Rational, 3>) -> Matrix<Rational, 3> {
    a.checked_mul(b).expect(SMALL)
}

fn inverse(m: &Matrix<Rational, 3>) -> Matrix<Rational, 3> {
    m.inverse()
        .expect("the bases of the cells are not singular and have small entries")
}

fn power(m: [[i64; 3]; 3], k: u8) -> Matrix<Rational, 3> {
    let m = integer(m);
    (0..k).fold(Matrix::identity(), |acc, _| product(&acc, &m))
}

/// Rotations about c of a hexagonal basis, a → a + b (sixfold), a → b (threefold), a → −a
/// (twofold), and of a tetragonal one, a → b (fourfold): the images of a, b, c as columns.
const SIXFOLD: [[i64; 3]; 3] = [[1, -1, 0], [1, 0, 0], [0, 0, 1]];
const THREEFOLD: [[i64; 3]; 3] = [[0, -1, 0], [1, -1, 0], [0, 0, 1]];
const TWOFOLD: [[i64; 3]; 3] = [[-1, 0, 0], [0, -1, 0], [0, 0, 1]];
const FOURFOLD: [[i64; 3]; 3] = [[0, -1, 0], [1, 0, 0], [0, 0, 1]];

// Convention data (GUIDE.md §3): the first cell of each kind, as ITA 2016 Table 1.5.1.1
// (pp. 77–79) defines it.

/// The step from monoclinic cell choice 1 to 2, unique axis b (row 1, p. 77; the cell choices:
/// § 1.5.4.3). Rows 2 and 3, the same step with unique axis c and a, follow from it by the change
/// of the unique axis.
const MONOCLINIC_CELL_CHOICE_STEP: [[i64; 3]; 3] = [[-1, 0, 1], [0, 1, 0], [-1, 0, 0]];
/// The tetragonal cell C₁ (F₁) (row 14, p. 78).
const TETRAGONAL_C1: [[i64; 3]; 3] = [[1, 1, 0], [-1, 1, 0], [0, 0, 1]];
/// The orthohexagonal cell C₁ (row 22, p. 78).
const ORTHOHEXAGONAL_C1: [[i64; 3]; 3] = [[1, 1, 0], [0, 2, 0], [0, 0, 1]];
/// The triple hexagonal cell H₁ (row 25, p. 79).
const TRIPLE_HEXAGONAL_H1: [[i64; 3]; 3] = [[1, 1, 0], [-1, 2, 0], [0, 0, 1]];
/// The triple rhombohedral cell D₁ (row 28, p. 79).
const TRIPLE_RHOMBOHEDRAL_D1: [[i64; 3]; 3] = [[1, 0, -1], [0, 1, -1], [1, 1, 1]];
/// Three times the C-centred monoclinic cell C₁ of `hR` in R₁ obverse (row 30, p. 79).
const RHOMBOHEDRAL_MONOCLINIC_C1_TIMES_3: [[i64; 3]; 3] = [[2, 0, 0], [1, 3, 0], [-2, 0, 3]];

/// Three times the obverse centring vector of R₁, (2/3, 1/3, 1/3) (ITA 2016 Fig. 1.5.1.6, p. 81):
/// a centring, library data from which the primitive cell of rhombohedral axes follows.
const OBVERSE_CENTRING_TIMES_3: [i64; 3] = [2, 1, 1];

/// The primitive cell of an I lattice: t − a, t − b, t − c with t = (a + b + c)/2. Convention
/// data (GUIDE.md §3): one primitive cell of the lattice among infinitely many, the one ITA 2016
/// Table 1.5.1.1 prints (row 7, p. 77).
fn body_centred_primitive() -> Matrix<Rational, 3> {
    let t = Rational::new(1, 2).expect(SMALL);
    let mut m = [[t; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = -t;
    }
    Matrix::new(m)
}

/// The primitive cell of an F lattice: its centring vectors (b + c)/2, (a + c)/2, (a + b)/2.
/// Convention data (GUIDE.md §3): the one ITA 2016 Table 1.5.1.1 prints (row 8, p. 77).
fn face_centred_primitive() -> Matrix<Rational, 3> {
    let t = Rational::new(1, 2).expect(SMALL);
    let mut m = [[t; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = Rational::ZERO;
    }
    Matrix::new(m)
}

/// The primitive cell of rhombohedral axes in R₁ obverse: the obverse centring vector t and its
/// turns by the threefold rotation, `a_R` = (2a + b + c)/3, `b_R` = (−a + b + c)/3,
/// `c_R` = (−a − 2b + c)/3 (the matrix Q of row 16 of Table 1.5.1.1, p. 78). Convention data
/// (GUIDE.md §3): the turns of t, the primitive cell ITA prints.
fn rhombohedral_primitive() -> Matrix<Rational, 3> {
    let t = Vector::new(OBVERSE_CENTRING_TIMES_3.map(|x| Rational::new(x, 3).expect(SMALL)));
    let turn = integer(THREEFOLD);
    let a = t;
    let b = turn.checked_apply(&a).expect(SMALL);
    let c = turn.checked_apply(&b).expect(SMALL);
    Matrix::new(std::array::from_fn(|i| [a[i], b[i], c[i]]))
}

impl LatticeCell {
    /// The Bravais lattice of the cell.
    pub const fn lattice(self) -> BravaisLattice {
        match self {
            Self::AP => BravaisLattice::AP,
            Self::MP(_) => BravaisLattice::MP,
            Self::MS(_) => BravaisLattice::MS,
            Self::OP(_) => BravaisLattice::OP,
            Self::OS(_) => BravaisLattice::OS,
            Self::OI(_) => BravaisLattice::OI,
            Self::OF(_) => BravaisLattice::OF,
            Self::TP(_) => BravaisLattice::TP,
            Self::TI(_) => BravaisLattice::TI,
            Self::HP(_) => BravaisLattice::HP,
            Self::HR(_) => BravaisLattice::HR,
            Self::CP => BravaisLattice::CP,
            Self::CI(_) => BravaisLattice::CI,
            Self::CF(_) => BravaisLattice::CF,
        }
    }

    /// The basis vectors of the cell, the columns of the matrix, in the axes a, b, c of the
    /// conventional cell of the lattice in its standard setting.
    #[must_use]
    pub fn basis(self) -> Matrix<Rational, 3> {
        match self {
            Self::AP | Self::CP => Matrix::identity(),
            Self::MP(m) | Self::MS(m) => {
                let relabel = match m.unique_axis {
                    UniqueAxis::B => OrthorhombicSetting::Abc,
                    UniqueAxis::C => OrthorhombicSetting::Cab,
                    UniqueAxis::A => OrthorhombicSetting::Bca,
                };
                let step = power(MONOCLINIC_CELL_CHOICE_STEP, m.cell_choice.number() - 1);
                product(&step, &integer(*relabel.basis().rows()))
            }
            Self::OP(s)
            | Self::OS(s)
            | Self::OI(CentredOrthorhombicCell::Conventional(s))
            | Self::OF(CentredOrthorhombicCell::Conventional(s)) => integer(*s.basis().rows()),
            Self::OI(CentredOrthorhombicCell::Primitive)
            | Self::CI(CentredCubicCell::Primitive) => body_centred_primitive(),
            Self::OF(CentredOrthorhombicCell::Primitive)
            | Self::CF(CentredCubicCell::Primitive) => face_centred_primitive(),
            Self::TP(c) => match c {
                PrimitiveTetragonalCell::Conventional => Matrix::identity(),
                PrimitiveTetragonalCell::C1 => integer(TETRAGONAL_C1),
                PrimitiveTetragonalCell::C2 => product(&integer(FOURFOLD), &integer(TETRAGONAL_C1)),
            },
            Self::TI(c) => match c {
                BodyCentredTetragonalCell::Conventional => Matrix::identity(),
                BodyCentredTetragonalCell::F1 => integer(TETRAGONAL_C1),
                BodyCentredTetragonalCell::F2 => {
                    product(&integer(FOURFOLD), &integer(TETRAGONAL_C1))
                }
                BodyCentredTetragonalCell::Primitive => body_centred_primitive(),
            },
            Self::HP(c) => {
                let (rotation, k, first) = match c {
                    HexagonalCell::Conventional => return Matrix::identity(),
                    HexagonalCell::C1 => (SIXFOLD, 0, ORTHOHEXAGONAL_C1),
                    HexagonalCell::C2 => (SIXFOLD, 1, ORTHOHEXAGONAL_C1),
                    HexagonalCell::C3 => (SIXFOLD, 2, ORTHOHEXAGONAL_C1),
                    HexagonalCell::H1 => (SIXFOLD, 0, TRIPLE_HEXAGONAL_H1),
                    HexagonalCell::H2 => (SIXFOLD, 1, TRIPLE_HEXAGONAL_H1),
                    HexagonalCell::H3 => (SIXFOLD, 2, TRIPLE_HEXAGONAL_H1),
                    HexagonalCell::D1 => (TWOFOLD, 0, TRIPLE_RHOMBOHEDRAL_D1),
                    HexagonalCell::D2 => (TWOFOLD, 1, TRIPLE_RHOMBOHEDRAL_D1),
                };
                product(&power(rotation, k), &integer(first))
            }
            Self::HR(c) => rhombohedral_basis(c),
            Self::CI(CentredCubicCell::Conventional) | Self::CF(CentredCubicCell::Conventional) => {
                Matrix::identity()
            }
        }
    }

    /// The change of coordinates from this cell to the cell `to` of the same lattice, exact and
    /// with the same origin.
    ///
    /// Its linear part P gives the axes of `to` in those of this cell, (a′, b′, c′) = (a, b, c)·P;
    /// the change back is `to.change_to(self)`.
    ///
    /// ```
    /// use symcrys::Rational;
    /// use symcrys::lattices::{LatticeCell, RhombohedralCell};
    ///
    /// // From the primitive rhombohedral cell to the triple hexagonal cell R₁, obverse.
    /// let rhombohedral = LatticeCell::HR(RhombohedralCell::Rhombohedral);
    /// let hexagonal = LatticeCell::HR(RhombohedralCell::default());
    /// let p = rhombohedral.change_to(hexagonal)?;
    /// assert_eq!(
    ///     p.linear_part().map(Rational::numer).rows(),
    ///     &[[1, 0, 1], [-1, 1, 1], [0, -1, 1]]
    /// );
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for two cells of different lattices.
    pub fn change_to(self, to: Self) -> Result<CoordinateChange<3>> {
        crate::error::named("LatticeCell::change_to", || {
            if self.lattice() != to.lattice() {
                return Err(Error::InvalidInput {
                    operation: OPERATION,
                    reason: "the two cells are cells of different Bravais lattices, and a change \
                             between cells is defined only for cells of one lattice: pass two \
                             cells of one Bravais lattice",
                });
            }
            let p = product(&inverse(&self.basis()), &to.basis());
            CoordinateChange::from_linear(p)
        })
    }
}

fn rhombohedral_basis(cell: RhombohedralCell) -> Matrix<Rational, 3> {
    let monoclinic = |k: u8, a_centred: bool| {
        let c = product(
            &power(THREEFOLD, k),
            &thirds(RHOMBOHEDRAL_MONOCLINIC_C1_TIMES_3),
        );
        if a_centred {
            product(&c, &integer(*OrthorhombicSetting::Cab.basis().rows()))
        } else {
            c
        }
    };
    match cell {
        RhombohedralCell::Rhombohedral => rhombohedral_primitive(),
        RhombohedralCell::Hexagonal(r, setting) => {
            let k = match r {
                TripleHexagonalCell::R1 => 0,
                TripleHexagonalCell::R2 => 1,
                TripleHexagonalCell::R3 => 2,
            };
            let obverse = power(THREEFOLD, k);
            match setting {
                RhombohedralSetting::Obverse => obverse,
                RhombohedralSetting::Reverse => product(&integer(TWOFOLD), &obverse),
            }
        }
        RhombohedralCell::C1 => monoclinic(0, false),
        RhombohedralCell::C2 => monoclinic(1, false),
        RhombohedralCell::C3 => monoclinic(2, false),
        RhombohedralCell::A1 => monoclinic(0, true),
        RhombohedralCell::A2 => monoclinic(1, true),
        RhombohedralCell::A3 => monoclinic(2, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether the columns of `p` span exactly the lattice of the centring vectors, Zᴺ and
    /// `centrings` modulo Zᴺ: each column is congruent to zero or to a centring vector, so that
    /// they span a sublattice, and |det p| is the volume of a primitive cell of the lattice, one
    /// over its number of points per cell, so that the sublattice is the lattice.
    fn spans_the_centred_lattice<const N: usize>(
        p: &Matrix<Rational, N>,
        centrings: &[Vector<Rational, N>],
    ) -> bool {
        let in_lattice = (0..N).all(|j| {
            let column: Vector<Rational, N> = Vector::new(std::array::from_fn(|i| p.rows()[i][j]));
            std::iter::once(Vector::zero())
                .chain(centrings.iter().copied())
                .any(|t| (0..N).all(|i| column[i].checked_sub(t[i]).unwrap().is_integer()))
        });
        let points = i64::try_from(centrings.len() + 1).unwrap();
        let det = p.det().unwrap();
        in_lattice
            && (det == Rational::new(1, points).unwrap()
                || det == -Rational::new(1, points).unwrap())
    }

    /// ITA 2016 Table 2.1.1.2, p. 144.
    const TABLE_2_1_1_2: &str = include_str!("../../references/itc/vol-a-2016-table-2.1.1.2.md");

    /// The centring vectors of the cell `symbol` of the block `block` of Table 2.1.1.2, the row
    /// of the centring type `centring` (the table has two rows R): its printed lattice points
    /// other than the origin, for R those of the obverse setting.
    fn centrings<const N: usize>(
        block: &str,
        symbol: &str,
        centring: &str,
    ) -> Vec<Vector<Rational, N>> {
        let table = crate::tests::table(TABLE_2_1_1_2, block);
        let found = crate::tests::row(&table, "Centring type of cell", centring);
        assert_eq!(found[table.column("Symbol").unwrap()], symbol, "{centring}");
        let printed = &found[table
            .column("Coordinates of lattice points within cell")
            .unwrap()];
        let obverse = printed.split(" / ").next().unwrap();
        let obverse = obverse.trim_end_matches(" ('obverse setting')");
        obverse
            .split("; ")
            .skip(1)
            .map(|point| {
                let parts: Vec<Rational> = point.split(", ").map(|x| x.parse().unwrap()).collect();
                Vector::new(std::array::from_fn(|i| parts[i]))
            })
            .collect()
    }

    #[test]
    fn each_primitive_cell_spans_the_lattice_of_its_centring_vectors() {
        // The centring vectors of I, F and R in the obverse triple hexagonal cell (ITA 2016 Table
        // 2.1.1.2, p. 144).
        let body = centrings::<3>("Three dimensions", "I", "Body centred");
        let faces = centrings::<3>("Three dimensions", "F", "All-face centred");
        let obverse = centrings::<3>(
            "Three dimensions",
            "R",
            "Rhombohedrally centred (description with 'hexagonal axes')",
        );
        assert!(spans_the_centred_lattice(&body_centred_primitive(), &body));
        assert!(spans_the_centred_lattice(&face_centred_primitive(), &faces));
        assert!(spans_the_centred_lattice(
            &rhombohedral_primitive(),
            &obverse
        ));
        // The test tells a cell of a sublattice and a cell of another lattice from one of it.
        assert!(!spans_the_centred_lattice(
            &Matrix::<Rational, 3>::identity(),
            &body
        ));
        assert!(!spans_the_centred_lattice(&face_centred_primitive(), &body));
        // In the plane: the c-centred lattice, (a − b)/2 and (a + b)/2 (ITA 2016 Table 2.1.1.2,
        // p. 144, centring c).
        let half = |n: i64| Rational::new(n, 2).unwrap();
        let rhombic = Matrix::new([[half(1), half(1)], [half(-1), half(1)]]);
        assert!(spans_the_centred_lattice(
            &rhombic,
            &centrings::<2>("Two dimensions", "c", "Centred")
        ));
    }

    #[test]
    fn text_forms_read_back() {
        for l in BravaisLattice::ALL {
            assert_eq!(l.symbol().parse(), Ok(l));
            assert_eq!(l.conventional_cell().lattice(), l);
        }
        for s in OrthorhombicSetting::ALL {
            assert_eq!(s.symbol().parse(), Ok(s));
        }
        assert_eq!(" ba-c ".parse(), Ok(OrthorhombicSetting::BaMinusC));
        assert!("bac".parse::<OrthorhombicSetting>().is_err());
        assert!("HR".parse::<BravaisLattice>().is_err());
        for a in [UniqueAxis::A, UniqueAxis::B, UniqueAxis::C] {
            assert_eq!(a.to_string().parse(), Ok(a));
        }
        for n in 1..=3 {
            assert_eq!(CellChoice::try_from(n).map(CellChoice::number), Ok(n));
        }
        assert!(CellChoice::try_from(0).is_err());
        assert!(CellChoice::try_from(4).is_err());
    }

    #[test]
    fn cells_of_two_lattices_are_refused() {
        let r = LatticeCell::CP.change_to(LatticeCell::AP);
        assert!(matches!(r, Err(Error::InvalidInput { .. })));
    }

    #[test]
    fn plane_bravais_lattices_are_written_and_read_by_their_symbols() {
        for l in PlaneBravaisLattice::ALL {
            assert_eq!(l.to_string().parse(), Ok(l));
            assert_eq!(format!(" {l} ").parse(), Ok(l));
        }
        assert!(matches!(
            "mP".parse::<PlaneBravaisLattice>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!(
            "hR".parse::<PlaneBravaisLattice>(),
            Err(Error::Parse { .. })
        ));
    }

    #[test]
    fn a_rhombohedral_setting_is_written_by_its_name_and_read_back() {
        for (setting, name) in [
            (RhombohedralSetting::Obverse, "obverse"),
            (RhombohedralSetting::Reverse, "reverse"),
        ] {
            assert_eq!(setting.to_string(), name);
            assert_eq!(name.parse::<RhombohedralSetting>(), Ok(setting));
        }
    }

    /// Every member of `all` reads back from its text, in any case, with white space around it
    /// and with its index as a subscript (`C₁`); `refused` is refused, the error naming `name`.
    fn reads_back<T>(all: &[T], refused: &[&str], name: &str)
    where
        T: Copy + PartialEq + std::fmt::Debug + fmt::Display + FromStr<Err = Error>,
    {
        let subscript = |text: &str| -> String {
            text.chars()
                .map(|c| match c.to_digit(10) {
                    Some(d) => char::from_u32(u32::from('₀') + d).unwrap(),
                    None => c,
                })
                .collect()
        };
        for &cell in all {
            let text = cell.to_string();
            assert!(text.is_ascii(), "{cell:?}");
            for read in [
                text.clone(),
                text.to_lowercase(),
                text.to_uppercase(),
                format!(" {}\t", subscript(&text)),
            ] {
                assert_eq!(read.parse::<T>(), Ok(cell), "{read:?}");
            }
        }
        for &text in refused {
            let error = text.parse::<T>().unwrap_err();
            assert!(
                matches!(&error, Error::Parse { operation, input, .. }
                    if *operation == name && input == text),
                "{text:?}: {error}"
            );
        }
    }

    #[test]
    fn every_cell_named_by_print_reads_back_from_its_text() {
        reads_back(
            &TripleHexagonalCell::ALL,
            &["R4", "R", "R₁₁", "obverse"],
            "TripleHexagonalCell::from_str",
        );
        reads_back(
            &PrimitiveTetragonalCell::ALL,
            &["C3", "F1", "P", ""],
            "PrimitiveTetragonalCell::from_str",
        );
        reads_back(
            &BodyCentredTetragonalCell::ALL,
            &["C1", "F3", "I"],
            "BodyCentredTetragonalCell::from_str",
        );
        reads_back(
            &HexagonalCell::ALL,
            &["C4", "D3", "R1", "c 1"],
            "HexagonalCell::from_str",
        );
        reads_back(
            &CentredCubicCell::ALL,
            &["F1", "standard"],
            "CentredCubicCell::from_str",
        );
        assert_eq!(HexagonalCell::D2.to_string(), "D2");
        assert_eq!(
            BodyCentredTetragonalCell::Conventional.to_string(),
            "conventional"
        );
    }
}

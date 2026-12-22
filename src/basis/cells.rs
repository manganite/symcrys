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

/// The 14 Bravais lattices of three dimensions, by their symbols (ITA 2016 Table 1.3.4.1, p. 39).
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
    /// The 14 lattices in the order of ITA 2016 Table 1.3.4.1.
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

    /// Whether the lattice is centred: its conventional cell in the standard setting
    /// ([`conventional_cell`](Self::conventional_cell)) holds lattice points besides its corners,
    /// those of the centring type of the second letter of its symbol (ITA 2016 Table 2.1.1.2,
    /// p. 144): `I`, `F`, `S`, which stands for C, A, B or I (Table 2.1.1.1, p. 143, footnote ¶),
    /// and `R`. ITA gives `hR` two descriptions (Table 2.1.1.1); the conventional cell of the
    /// crate is the triple obverse cell of hexagonal axes, rhombohedrally centred (Table 2.1.1.2,
    /// p. 144, where hexagonal axes are "preferred"). Convention data: the centring types of
    /// those tables.
    ///
    /// ```
    /// use symcrys::lattices::BravaisLattice;
    ///
    /// assert!(BravaisLattice::OI.is_centred());
    /// assert!(BravaisLattice::HR.is_centred());
    /// assert!(!BravaisLattice::HP.is_centred());
    /// ```
    #[must_use]
    pub const fn is_centred(self) -> bool {
        !matches!(
            self,
            Self::AP | Self::MP | Self::OP | Self::TP | Self::HP | Self::CP
        )
    }

    /// The conventional cell in the standard setting.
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

    /// Reads a symbol such as `hR`, in the case [`Display`](fmt::Display) writes it and with any
    /// white space around it: `mP` is a lattice of space, `mp` one of the plane.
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

/// The 5 Bravais lattices of the plane, by their symbols (ITA 2016 Table 2.1.1.1, p. 143): the
/// symbol of the crystal family and the lattice letter. A variant is named after its symbol, the
/// first letter upper case.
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
    /// The 5 lattices in the order of ITA 2016 Table 2.1.1.1.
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

    /// Whether the lattice is centred: its conventional cell holds the centring (1/2, 1/2), the
    /// centring type `c` of the second letter of its symbol (ITA 2016 Table 2.1.1.2, p. 144).
    /// Convention data: the centring types of that table.
    ///
    /// ```
    /// use symcrys::lattices::PlaneBravaisLattice;
    ///
    /// assert!(PlaneBravaisLattice::Oc.is_centred());
    /// assert!(!PlaneBravaisLattice::Op.is_centred());
    /// ```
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

    /// Reads a symbol such as `oc`, in the case [`Display`](fmt::Display) writes it and with any
    /// white space around it: `mp` is a lattice of the plane, `mP` one of space.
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

/// The unique axis of a monoclinic cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum UniqueAxis {
    /// a.
    A,
    /// b, the standard.
    #[default]
    B,
    /// c.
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

    /// The letter, `a`, `b` or `c`.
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

    /// Reads the letter as [`Display`](fmt::Display) writes it, in any case and with any white
    /// space around it, as the qualifier of a setting is read (`unique axis B`).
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

/// A monoclinic cell choice (ITA 2016 § 1.5.4.3 and Table 1.5.1.1, p. 77): of unique axis b the
/// cells of a centred lattice are C, A and I centred, of c A, B and I, of a B, C and I.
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

    /// The number, 1, 2 or 3.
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

    /// Reads the number as [`Display`](fmt::Display) writes it, with any white space around it.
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

    /// The cell choice of a number 1, 2 or 3.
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

/// A cell of a monoclinic lattice: its unique axis and cell choice.
///
/// It has no text form: print gives no symbol for all of its cells, and the crate makes up
/// none (ITA 2016 Table 1.5.1.1, p. 77, names them by the unique axis and the cell choice).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct MonoclinicCell {
    /// The unique axis, standard b.
    pub unique_axis: UniqueAxis,
    /// The cell choice, standard 1.
    pub cell_choice: CellChoice,
}

/// The six settings of an orthorhombic cell, by the basis of the cell in the standard one
/// (ITA 2016 Table 1.5.4.4, p. 98, in its column order).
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
    /// The six settings in the column order of ITA 2016 Table 1.5.4.4.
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

    /// The basis of the setting in the standard one: the integer matrix P whose columns are
    /// a′, b′, c′ in a, b, c (ITA 2016 eq. (1.5.1.4), p. 76).
    #[must_use]
    pub fn basis(self) -> Matrix<i64, 3> {
        let mut p = [[0; 3]; 3];
        for (j, (i, sign)) in self.axes().into_iter().enumerate() {
            p[i][j] = sign;
        }
        Matrix::new(p)
    }

    /// The symbol, such as `ba-c`: a′, b′, c′ as the letters of the standard vectors, with their
    /// signs.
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

    /// Reads a symbol such as `ba-c`, in any case and with any white space around it; its `-` is a
    /// sign, for which no space stands.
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

/// A cell of an `oI` or `oF` lattice.
///
/// It has no text form: print gives no symbol for all of its cells, and the crate makes up
/// none (ITA 2016 Table 1.5.1.1, pp. 77–78, gives them by their centring or their basis vectors).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum CentredOrthorhombicCell {
    /// The conventional cell in a setting.
    Conventional(OrthorhombicSetting),
    /// The primitive cell of the standard setting.
    Primitive,
}

impl Default for CentredOrthorhombicCell {
    fn default() -> Self {
        Self::Conventional(OrthorhombicSetting::Abc)
    }
}

/// A cell of a `tP` lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum PrimitiveTetragonalCell {
    /// The conventional cell P.
    #[default]
    Conventional,
    /// The C-centred cell C₁, a′ = a − b, b′ = a + b.
    C1,
    /// The C-centred cell C₂, C₁ turned by the fourfold rotation about c.
    C2,
}

impl PrimitiveTetragonalCell {
    /// The three cells, in the order of the variants.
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
    /// Writes `conventional`, or the symbol that ITA 2016 Table 1.5.1.1 (p. 78) gives the cell,
    /// in ASCII: `C1` or `C2`.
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

    /// Reads the text as [`Display`](fmt::Display) writes it, in any case and with white
    /// space around it, a subscript as print writes it as well (`C₁`).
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

/// A cell of a `tI` lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum BodyCentredTetragonalCell {
    /// The conventional cell I.
    #[default]
    Conventional,
    /// The F-centred cell F₁, a′ = a − b, b′ = a + b.
    F1,
    /// The F-centred cell F₂, F₁ turned by the fourfold rotation about c.
    F2,
    /// The primitive cell t − a, t − b, t − c with t = (a + b + c)/2.
    Primitive,
}

impl BodyCentredTetragonalCell {
    /// The four cells, in the order of the variants.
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
    /// Writes `conventional` or `primitive`, or the symbol that ITA 2016 Table 1.5.1.1 (p. 78)
    /// gives the cell, in ASCII: `F1` or `F2`.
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

    /// Reads the text as [`Display`](fmt::Display) writes it, in any case and with white
    /// space around it, a subscript as print writes it as well (`F₁`).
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

/// A cell of an `hP` lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum HexagonalCell {
    /// The conventional cell P.
    #[default]
    Conventional,
    /// The orthohexagonal C-centred cell C₁.
    C1,
    /// The orthohexagonal C-centred cell C₂, C₁ turned by the sixfold rotation about c.
    C2,
    /// The orthohexagonal C-centred cell C₃, C₁ turned twice by the sixfold rotation.
    C3,
    /// The triple hexagonal cell H₁.
    H1,
    /// The triple hexagonal cell H₂, H₁ turned by the sixfold rotation about c.
    H2,
    /// The triple hexagonal cell H₃, H₁ turned twice by the sixfold rotation.
    H3,
    /// The triple rhombohedral cell D₁.
    D1,
    /// The triple rhombohedral cell D₂, D₁ turned by the twofold rotation about c.
    D2,
}

impl HexagonalCell {
    /// The nine cells, in the order of the variants.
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
    /// Writes `conventional`, or the symbol that ITA 2016 Table 1.5.1.1 (pp. 78–79) gives the
    /// cell, in ASCII: `C1` to `C3` (orthohexagonal), `H1` to `H3` (triple hexagonal), `D1` or
    /// `D2` (triple rhombohedral).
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

    /// Reads the text as [`Display`](fmt::Display) writes it, in any case and with white
    /// space around it, a subscript as print writes it as well (`H₁`).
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

/// The setting of the triple hexagonal cell of an `hR` lattice (ITA 2016 Fig. 1.5.1.6, p. 81).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum RhombohedralSetting {
    /// Obverse, lattice points 0, 0, 0; 2/3, 1/3, 1/3; 1/3, 2/3, 2/3; the standard.
    #[default]
    Obverse,
    /// Reverse, lattice points 0, 0, 0; 1/3, 2/3, 1/3; 2/3, 1/3, 2/3.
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

    /// Reads the name as [`Display`](fmt::Display) writes it, in any case and with any white space
    /// around it.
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

/// One of the three triple hexagonal cells R₁, R₂, R₃ of an `hR` lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum TripleHexagonalCell {
    /// R₁, the standard.
    #[default]
    R1,
    /// R₂, R₁ turned by the threefold rotation about c.
    R2,
    /// R₃, R₁ turned twice by the threefold rotation.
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
    /// Writes the symbol that ITA 2016 Table 1.5.1.1 (p. 78) gives the cell, in ASCII: `R1`,
    /// `R2` or `R3`.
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

    /// Reads the text as [`Display`](fmt::Display) writes it, in any case and with white
    /// space around it, a subscript as print writes it as well (`R₁`).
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

/// A cell of an `hR` lattice.
///
/// The three monoclinic cells of one centring are named by an index, not a cell choice: they are
/// centred alike, and their unique axes are the three twofold axes of the lattice, 120° apart
/// (ITA 2016 Figs. 1.5.1.9 and 1.5.1.10, p. 82).
///
/// It has no text form: print gives no symbol for all of its cells, and the crate makes up
/// none (ITA 2016 Table 1.5.1.1, pp. 78–80, names the primitive and the monoclinic ones in words).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum RhombohedralCell {
    /// The primitive cell of rhombohedral axes.
    Rhombohedral,
    /// A triple hexagonal cell in the obverse or reverse setting.
    Hexagonal(TripleHexagonalCell, RhombohedralSetting),
    /// The C-centred monoclinic cell C₁, unique axis b₁ along a twofold axis of the lattice.
    C1,
    /// The C-centred monoclinic cell C₂, C₁ turned by the threefold rotation about c.
    C2,
    /// The C-centred monoclinic cell C₃, C₁ turned twice by the threefold rotation.
    C3,
    /// The A-centred monoclinic cell A₁, C₁ with unique axis c.
    A1,
    /// The A-centred monoclinic cell A₂, C₂ with unique axis c.
    A2,
    /// The A-centred monoclinic cell A₃, C₃ with unique axis c.
    A3,
}

impl Default for RhombohedralCell {
    /// R₁ in the obverse setting.
    fn default() -> Self {
        Self::Hexagonal(TripleHexagonalCell::R1, RhombohedralSetting::Obverse)
    }
}

/// A cell of a `cI` or `cF` lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[must_use]
pub enum CentredCubicCell {
    /// The conventional cell.
    #[default]
    Conventional,
    /// The primitive cell, the one ITA gives for the conventional cell.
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
    /// Writes `conventional` or `primitive`, the cells of ITA 2016 Table 1.5.1.1 (p. 77, rows
    /// I → P and F → P).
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

    /// Reads the text as [`Display`](fmt::Display) writes it, in any case and with white
    /// space around it.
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

/// A cell of a Bravais lattice: the lattice and the cells it has (ITA 2016 Table 1.5.1.1,
/// pp. 77–80). The default of each lattice is its conventional cell in the standard setting
/// ([`BravaisLattice::conventional_cell`]).
///
/// It has no text form: print gives no symbol for all of its cells, and the crate makes up
/// none (ITA 2016 Table 1.5.1.1, pp. 77–80, names many of them in words).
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

/// The step from monoclinic cell choice 1 to 2, unique axis b (row 1, p. 77).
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
    /// The lattice of the cell.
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

    /// The basis of the cell in the conventional cell of the standard setting: the columns are its
    /// basis vectors in a, b, c.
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

    /// The change of basis from this cell of a lattice to the cell `to`, (P, 0) with
    /// (a′, b′, c′) = (a, b, c)·P, where (a, b, c) is the basis of this cell and (a′, b′, c′) that
    /// of `to`; the origin stays. The change back is `to.change_to(self)`, its
    /// [`inverse`](CoordinateChange::inverse).
    ///
    /// Every printed change of ITA 2016 Table 1.5.1.1 (pp. 77–80) is the one computed here,
    /// exactly. The triple hexagonal cell R from which the table gives the monoclinic cells of an
    /// `hR` lattice is R₁ obverse.
    ///
    /// ```
    /// use symcrys::Rational;
    /// use symcrys::lattices::{LatticeCell, RhombohedralCell};
    ///
    /// // Primitive rhombohedral cell → triple hexagonal cell R₁, obverse (Table 1.5.1.1, p. 78).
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
    /// [`Error::InvalidInput`] for cells of two different lattices.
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

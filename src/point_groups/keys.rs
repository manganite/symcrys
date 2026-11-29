//! Typed keys for the 32 crystal classes and 122 magnetic point groups.

use std::fmt;
use std::str::FromStr;

use crate::error::{ErrorKind, Result, SymcrysError};

/// Key of one of the 32 crystallographic point groups (crystal classes) in ITC short Hermann–Mauguin
/// notation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PointGroupKey {
    /// `1`
    #[cfg_attr(feature = "serde", serde(rename = "1"))]
    Pg1,
    /// `-1`
    #[cfg_attr(feature = "serde", serde(rename = "-1"))]
    PgBar1,
    /// `2`
    #[cfg_attr(feature = "serde", serde(rename = "2"))]
    Pg2,
    /// `m`
    #[cfg_attr(feature = "serde", serde(rename = "m"))]
    PgM,
    /// `2/m`
    #[cfg_attr(feature = "serde", serde(rename = "2/m"))]
    Pg2OverM,
    /// `222`
    #[cfg_attr(feature = "serde", serde(rename = "222"))]
    Pg222,
    /// `mm2`
    #[cfg_attr(feature = "serde", serde(rename = "mm2"))]
    PgMm2,
    /// `mmm`
    #[cfg_attr(feature = "serde", serde(rename = "mmm"))]
    PgMmm,
    /// `4`
    #[cfg_attr(feature = "serde", serde(rename = "4"))]
    Pg4,
    /// `-4`
    #[cfg_attr(feature = "serde", serde(rename = "-4"))]
    PgBar4,
    /// `4/m`
    #[cfg_attr(feature = "serde", serde(rename = "4/m"))]
    Pg4OverM,
    /// `422`
    #[cfg_attr(feature = "serde", serde(rename = "422"))]
    Pg422,
    /// `4mm`
    #[cfg_attr(feature = "serde", serde(rename = "4mm"))]
    Pg4Mm,
    /// `-42m`
    #[cfg_attr(feature = "serde", serde(rename = "-42m"))]
    PgBar42M,
    /// `4/mmm`
    #[cfg_attr(feature = "serde", serde(rename = "4/mmm"))]
    Pg4OverMmm,
    /// `3`
    #[cfg_attr(feature = "serde", serde(rename = "3"))]
    Pg3,
    /// `-3`
    #[cfg_attr(feature = "serde", serde(rename = "-3"))]
    PgBar3,
    /// `32`
    #[cfg_attr(feature = "serde", serde(rename = "32"))]
    Pg32,
    /// `3m`
    #[cfg_attr(feature = "serde", serde(rename = "3m"))]
    Pg3M,
    /// `-3m`
    #[cfg_attr(feature = "serde", serde(rename = "-3m"))]
    PgBar3M,
    /// `6`
    #[cfg_attr(feature = "serde", serde(rename = "6"))]
    Pg6,
    /// `-6`
    #[cfg_attr(feature = "serde", serde(rename = "-6"))]
    PgBar6,
    /// `6/m`
    #[cfg_attr(feature = "serde", serde(rename = "6/m"))]
    Pg6OverM,
    /// `622`
    #[cfg_attr(feature = "serde", serde(rename = "622"))]
    Pg622,
    /// `6mm`
    #[cfg_attr(feature = "serde", serde(rename = "6mm"))]
    Pg6Mm,
    /// `-6m2`
    #[cfg_attr(feature = "serde", serde(rename = "-6m2"))]
    PgBar6M2,
    /// `6/mmm`
    #[cfg_attr(feature = "serde", serde(rename = "6/mmm"))]
    Pg6OverMmm,
    /// `23`
    #[cfg_attr(feature = "serde", serde(rename = "23"))]
    Pg23,
    /// `m-3`
    #[cfg_attr(feature = "serde", serde(rename = "m-3"))]
    PgMBar3,
    /// `432`
    #[cfg_attr(feature = "serde", serde(rename = "432"))]
    Pg432,
    /// `-43m`
    #[cfg_attr(feature = "serde", serde(rename = "-43m"))]
    PgBar43M,
    /// `m-3m`
    #[cfg_attr(feature = "serde", serde(rename = "m-3m"))]
    PgMBar3M,
}

/// Keys of the 32 crystal classes in ITC order.
pub const POINT_GROUP_KEYS: [PointGroupKey; 32] = [
    PointGroupKey::Pg1,
    PointGroupKey::PgBar1,
    PointGroupKey::Pg2,
    PointGroupKey::PgM,
    PointGroupKey::Pg2OverM,
    PointGroupKey::Pg222,
    PointGroupKey::PgMm2,
    PointGroupKey::PgMmm,
    PointGroupKey::Pg4,
    PointGroupKey::PgBar4,
    PointGroupKey::Pg4OverM,
    PointGroupKey::Pg422,
    PointGroupKey::Pg4Mm,
    PointGroupKey::PgBar42M,
    PointGroupKey::Pg4OverMmm,
    PointGroupKey::Pg3,
    PointGroupKey::PgBar3,
    PointGroupKey::Pg32,
    PointGroupKey::Pg3M,
    PointGroupKey::PgBar3M,
    PointGroupKey::Pg6,
    PointGroupKey::PgBar6,
    PointGroupKey::Pg6OverM,
    PointGroupKey::Pg622,
    PointGroupKey::Pg6Mm,
    PointGroupKey::PgBar6M2,
    PointGroupKey::Pg6OverMmm,
    PointGroupKey::Pg23,
    PointGroupKey::PgMBar3,
    PointGroupKey::Pg432,
    PointGroupKey::PgBar43M,
    PointGroupKey::PgMBar3M,
];

impl PointGroupKey {
    /// Exact ITC short symbol of this crystal class (e.g. `"32"`, `"-6m2"`, `"m-3m"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pg1 => "1",
            Self::PgBar1 => "-1",
            Self::Pg2 => "2",
            Self::PgM => "m",
            Self::Pg2OverM => "2/m",
            Self::Pg222 => "222",
            Self::PgMm2 => "mm2",
            Self::PgMmm => "mmm",
            Self::Pg4 => "4",
            Self::PgBar4 => "-4",
            Self::Pg4OverM => "4/m",
            Self::Pg422 => "422",
            Self::Pg4Mm => "4mm",
            Self::PgBar42M => "-42m",
            Self::Pg4OverMmm => "4/mmm",
            Self::Pg3 => "3",
            Self::PgBar3 => "-3",
            Self::Pg32 => "32",
            Self::Pg3M => "3m",
            Self::PgBar3M => "-3m",
            Self::Pg6 => "6",
            Self::PgBar6 => "-6",
            Self::Pg6OverM => "6/m",
            Self::Pg622 => "622",
            Self::Pg6Mm => "6mm",
            Self::PgBar6M2 => "-6m2",
            Self::Pg6OverMmm => "6/mmm",
            Self::Pg23 => "23",
            Self::PgMBar3 => "m-3",
            Self::Pg432 => "432",
            Self::PgBar43M => "-43m",
            Self::PgMBar3M => "m-3m",
        }
    }

    /// 0-based index in [`POINT_GROUP_KEYS`].
    #[must_use]
    pub const fn ordinal(self) -> usize {
        self as usize
    }
}

impl fmt::Display for PointGroupKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PointGroupKey {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        POINT_GROUP_KEYS
            .iter()
            .copied()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| {
                SymcrysError::new(
                    ErrorKind::InvalidKey,
                    format!("Unknown point group key: {s:?}"),
                )
            })
    }
}

/// Key of one of the 58 black-and-white magnetic point groups (ITC Vol. D Table 1.5.2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BlackWhitePointGroupKey {
    /// `-1'`
    #[cfg_attr(feature = "serde", serde(rename = "-1'"))]
    BwBar1Prime,
    /// `2'`
    #[cfg_attr(feature = "serde", serde(rename = "2'"))]
    Bw2Prime,
    /// `m'`
    #[cfg_attr(feature = "serde", serde(rename = "m'"))]
    BwMPrime,
    /// `2'/m'`
    #[cfg_attr(feature = "serde", serde(rename = "2'/m'"))]
    Bw2PrimeOverMPrime,
    /// `2/m'`
    #[cfg_attr(feature = "serde", serde(rename = "2/m'"))]
    Bw2OverMPrime,
    /// `2'/m`
    #[cfg_attr(feature = "serde", serde(rename = "2'/m"))]
    Bw2PrimeOverM,
    /// `2'2'2`
    #[cfg_attr(feature = "serde", serde(rename = "2'2'2"))]
    Bw2Prime2Prime2,
    /// `m'm'2`
    #[cfg_attr(feature = "serde", serde(rename = "m'm'2"))]
    BwMPrimeMPrime2,
    /// `2'm'm`
    #[cfg_attr(feature = "serde", serde(rename = "2'm'm"))]
    Bw2PrimeMPrimeM,
    /// `mm'm'`
    #[cfg_attr(feature = "serde", serde(rename = "mm'm'"))]
    BwMMPrimeMPrime,
    /// `m'm'm'`
    #[cfg_attr(feature = "serde", serde(rename = "m'm'm'"))]
    BwMPrimeMPrimeMPrime,
    /// `mmm'`
    #[cfg_attr(feature = "serde", serde(rename = "mmm'"))]
    BwMmMPrime,
    /// `4'`
    #[cfg_attr(feature = "serde", serde(rename = "4'"))]
    Bw4Prime,
    /// `-4'`
    #[cfg_attr(feature = "serde", serde(rename = "-4'"))]
    BwBar4Prime,
    /// `4'/m`
    #[cfg_attr(feature = "serde", serde(rename = "4'/m"))]
    Bw4PrimeOverM,
    /// `4/m'`
    #[cfg_attr(feature = "serde", serde(rename = "4/m'"))]
    Bw4OverMPrime,
    /// `4'/m'`
    #[cfg_attr(feature = "serde", serde(rename = "4'/m'"))]
    Bw4PrimeOverMPrime,
    /// `4'22'`
    #[cfg_attr(feature = "serde", serde(rename = "4'22'"))]
    Bw4Prime22Prime,
    /// `42'2'`
    #[cfg_attr(feature = "serde", serde(rename = "42'2'"))]
    Bw42Prime2Prime,
    /// `4'mm'`
    #[cfg_attr(feature = "serde", serde(rename = "4'mm'"))]
    Bw4PrimeMMPrime,
    /// `4m'm'`
    #[cfg_attr(feature = "serde", serde(rename = "4m'm'"))]
    Bw4MPrimeMPrime,
    /// `-4'2m'`
    #[cfg_attr(feature = "serde", serde(rename = "-4'2m'"))]
    BwBar4Prime2MPrime,
    /// `-4'm2'`
    #[cfg_attr(feature = "serde", serde(rename = "-4'm2'"))]
    BwBar4PrimeM2Prime,
    /// `-42'm'`
    #[cfg_attr(feature = "serde", serde(rename = "-42'm'"))]
    BwBar42PrimeMPrime,
    /// `4'/mmm'`
    #[cfg_attr(feature = "serde", serde(rename = "4'/mmm'"))]
    Bw4PrimeOverMmMPrime,
    /// `4/mm'm'`
    #[cfg_attr(feature = "serde", serde(rename = "4/mm'm'"))]
    Bw4OverMMPrimeMPrime,
    /// `4/m'm'm'`
    #[cfg_attr(feature = "serde", serde(rename = "4/m'm'm'"))]
    Bw4OverMPrimeMPrimeMPrime,
    /// `4/m'mm`
    #[cfg_attr(feature = "serde", serde(rename = "4/m'mm"))]
    Bw4OverMPrimeMM,
    /// `4'/m'm'm`
    #[cfg_attr(feature = "serde", serde(rename = "4'/m'm'm"))]
    Bw4PrimeOverMPrimeMPrimeM,
    /// `-3'`
    #[cfg_attr(feature = "serde", serde(rename = "-3'"))]
    BwBar3Prime,
    /// `32'`
    #[cfg_attr(feature = "serde", serde(rename = "32'"))]
    Bw32Prime,
    /// `3m'`
    #[cfg_attr(feature = "serde", serde(rename = "3m'"))]
    Bw3MPrime,
    /// `-3m'`
    #[cfg_attr(feature = "serde", serde(rename = "-3m'"))]
    BwBar3MPrime,
    /// `-3'm'`
    #[cfg_attr(feature = "serde", serde(rename = "-3'm'"))]
    BwBar3PrimeMPrime,
    /// `-3'm`
    #[cfg_attr(feature = "serde", serde(rename = "-3'm"))]
    BwBar3PrimeM,
    /// `6'`
    #[cfg_attr(feature = "serde", serde(rename = "6'"))]
    Bw6Prime,
    /// `-6'`
    #[cfg_attr(feature = "serde", serde(rename = "-6'"))]
    BwBar6Prime,
    /// `6'/m'`
    #[cfg_attr(feature = "serde", serde(rename = "6'/m'"))]
    Bw6PrimeOverMPrime,
    /// `6/m'`
    #[cfg_attr(feature = "serde", serde(rename = "6/m'"))]
    Bw6OverMPrime,
    /// `6'/m`
    #[cfg_attr(feature = "serde", serde(rename = "6'/m"))]
    Bw6PrimeOverM,
    /// `6'22'`
    #[cfg_attr(feature = "serde", serde(rename = "6'22'"))]
    Bw6Prime22Prime,
    /// `62'2'`
    #[cfg_attr(feature = "serde", serde(rename = "62'2'"))]
    Bw62Prime2Prime,
    /// `6'mm'`
    #[cfg_attr(feature = "serde", serde(rename = "6'mm'"))]
    Bw6PrimeMMPrime,
    /// `6m'm'`
    #[cfg_attr(feature = "serde", serde(rename = "6m'm'"))]
    Bw6MPrimeMPrime,
    /// `-6'2m'`
    #[cfg_attr(feature = "serde", serde(rename = "-6'2m'"))]
    BwBar6Prime2MPrime,
    /// `-6'm2'`
    #[cfg_attr(feature = "serde", serde(rename = "-6'm2'"))]
    BwBar6PrimeM2Prime,
    /// `-6m'2'`
    #[cfg_attr(feature = "serde", serde(rename = "-6m'2'"))]
    BwBar6MPrime2Prime,
    /// `6'/m'mm'`
    #[cfg_attr(feature = "serde", serde(rename = "6'/m'mm'"))]
    Bw6PrimeOverMPrimeMMPrime,
    /// `6/mm'm'`
    #[cfg_attr(feature = "serde", serde(rename = "6/mm'm'"))]
    Bw6OverMMPrimeMPrime,
    /// `6/m'm'm'`
    #[cfg_attr(feature = "serde", serde(rename = "6/m'm'm'"))]
    Bw6OverMPrimeMPrimeMPrime,
    /// `6/m'mm`
    #[cfg_attr(feature = "serde", serde(rename = "6/m'mm"))]
    Bw6OverMPrimeMM,
    /// `6'/mmm'`
    #[cfg_attr(feature = "serde", serde(rename = "6'/mmm'"))]
    Bw6PrimeOverMmMPrime,
    /// `m'-3'`
    #[cfg_attr(feature = "serde", serde(rename = "m'-3'"))]
    BwMPrimeBar3Prime,
    /// `4'32'`
    #[cfg_attr(feature = "serde", serde(rename = "4'32'"))]
    Bw4Prime32Prime,
    /// `-4'3m'`
    #[cfg_attr(feature = "serde", serde(rename = "-4'3m'"))]
    BwBar4Prime3MPrime,
    /// `m-3m'`
    #[cfg_attr(feature = "serde", serde(rename = "m-3m'"))]
    BwMBar3MPrime,
    /// `m'-3'm'`
    #[cfg_attr(feature = "serde", serde(rename = "m'-3'm'"))]
    BwMPrimeBar3PrimeMPrime,
    /// `m'-3'm`
    #[cfg_attr(feature = "serde", serde(rename = "m'-3'm"))]
    BwMPrimeBar3PrimeM,
}

/// Keys of the 58 black-and-white magnetic point groups in ITC Vol. D Table 1.5.2.3 order.
pub const BLACK_WHITE_POINT_GROUP_KEYS: [BlackWhitePointGroupKey; 58] = [
    BlackWhitePointGroupKey::BwBar1Prime,
    BlackWhitePointGroupKey::Bw2Prime,
    BlackWhitePointGroupKey::BwMPrime,
    BlackWhitePointGroupKey::Bw2PrimeOverMPrime,
    BlackWhitePointGroupKey::Bw2OverMPrime,
    BlackWhitePointGroupKey::Bw2PrimeOverM,
    BlackWhitePointGroupKey::Bw2Prime2Prime2,
    BlackWhitePointGroupKey::BwMPrimeMPrime2,
    BlackWhitePointGroupKey::Bw2PrimeMPrimeM,
    BlackWhitePointGroupKey::BwMMPrimeMPrime,
    BlackWhitePointGroupKey::BwMPrimeMPrimeMPrime,
    BlackWhitePointGroupKey::BwMmMPrime,
    BlackWhitePointGroupKey::Bw4Prime,
    BlackWhitePointGroupKey::BwBar4Prime,
    BlackWhitePointGroupKey::Bw4PrimeOverM,
    BlackWhitePointGroupKey::Bw4OverMPrime,
    BlackWhitePointGroupKey::Bw4PrimeOverMPrime,
    BlackWhitePointGroupKey::Bw4Prime22Prime,
    BlackWhitePointGroupKey::Bw42Prime2Prime,
    BlackWhitePointGroupKey::Bw4PrimeMMPrime,
    BlackWhitePointGroupKey::Bw4MPrimeMPrime,
    BlackWhitePointGroupKey::BwBar4Prime2MPrime,
    BlackWhitePointGroupKey::BwBar4PrimeM2Prime,
    BlackWhitePointGroupKey::BwBar42PrimeMPrime,
    BlackWhitePointGroupKey::Bw4PrimeOverMmMPrime,
    BlackWhitePointGroupKey::Bw4OverMMPrimeMPrime,
    BlackWhitePointGroupKey::Bw4OverMPrimeMPrimeMPrime,
    BlackWhitePointGroupKey::Bw4OverMPrimeMM,
    BlackWhitePointGroupKey::Bw4PrimeOverMPrimeMPrimeM,
    BlackWhitePointGroupKey::BwBar3Prime,
    BlackWhitePointGroupKey::Bw32Prime,
    BlackWhitePointGroupKey::Bw3MPrime,
    BlackWhitePointGroupKey::BwBar3MPrime,
    BlackWhitePointGroupKey::BwBar3PrimeMPrime,
    BlackWhitePointGroupKey::BwBar3PrimeM,
    BlackWhitePointGroupKey::Bw6Prime,
    BlackWhitePointGroupKey::BwBar6Prime,
    BlackWhitePointGroupKey::Bw6PrimeOverMPrime,
    BlackWhitePointGroupKey::Bw6OverMPrime,
    BlackWhitePointGroupKey::Bw6PrimeOverM,
    BlackWhitePointGroupKey::Bw6Prime22Prime,
    BlackWhitePointGroupKey::Bw62Prime2Prime,
    BlackWhitePointGroupKey::Bw6PrimeMMPrime,
    BlackWhitePointGroupKey::Bw6MPrimeMPrime,
    BlackWhitePointGroupKey::BwBar6Prime2MPrime,
    BlackWhitePointGroupKey::BwBar6PrimeM2Prime,
    BlackWhitePointGroupKey::BwBar6MPrime2Prime,
    BlackWhitePointGroupKey::Bw6PrimeOverMPrimeMMPrime,
    BlackWhitePointGroupKey::Bw6OverMMPrimeMPrime,
    BlackWhitePointGroupKey::Bw6OverMPrimeMPrimeMPrime,
    BlackWhitePointGroupKey::Bw6OverMPrimeMM,
    BlackWhitePointGroupKey::Bw6PrimeOverMmMPrime,
    BlackWhitePointGroupKey::BwMPrimeBar3Prime,
    BlackWhitePointGroupKey::Bw4Prime32Prime,
    BlackWhitePointGroupKey::BwBar4Prime3MPrime,
    BlackWhitePointGroupKey::BwMBar3MPrime,
    BlackWhitePointGroupKey::BwMPrimeBar3PrimeMPrime,
    BlackWhitePointGroupKey::BwMPrimeBar3PrimeM,
];

impl BlackWhitePointGroupKey {
    /// Exact ITC Vol. D short symbol of this black-and-white group.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BwBar1Prime => "-1'",
            Self::Bw2Prime => "2'",
            Self::BwMPrime => "m'",
            Self::Bw2PrimeOverMPrime => "2'/m'",
            Self::Bw2OverMPrime => "2/m'",
            Self::Bw2PrimeOverM => "2'/m",
            Self::Bw2Prime2Prime2 => "2'2'2",
            Self::BwMPrimeMPrime2 => "m'm'2",
            Self::Bw2PrimeMPrimeM => "2'm'm",
            Self::BwMMPrimeMPrime => "mm'm'",
            Self::BwMPrimeMPrimeMPrime => "m'm'm'",
            Self::BwMmMPrime => "mmm'",
            Self::Bw4Prime => "4'",
            Self::BwBar4Prime => "-4'",
            Self::Bw4PrimeOverM => "4'/m",
            Self::Bw4OverMPrime => "4/m'",
            Self::Bw4PrimeOverMPrime => "4'/m'",
            Self::Bw4Prime22Prime => "4'22'",
            Self::Bw42Prime2Prime => "42'2'",
            Self::Bw4PrimeMMPrime => "4'mm'",
            Self::Bw4MPrimeMPrime => "4m'm'",
            Self::BwBar4Prime2MPrime => "-4'2m'",
            Self::BwBar4PrimeM2Prime => "-4'm2'",
            Self::BwBar42PrimeMPrime => "-42'm'",
            Self::Bw4PrimeOverMmMPrime => "4'/mmm'",
            Self::Bw4OverMMPrimeMPrime => "4/mm'm'",
            Self::Bw4OverMPrimeMPrimeMPrime => "4/m'm'm'",
            Self::Bw4OverMPrimeMM => "4/m'mm",
            Self::Bw4PrimeOverMPrimeMPrimeM => "4'/m'm'm",
            Self::BwBar3Prime => "-3'",
            Self::Bw32Prime => "32'",
            Self::Bw3MPrime => "3m'",
            Self::BwBar3MPrime => "-3m'",
            Self::BwBar3PrimeMPrime => "-3'm'",
            Self::BwBar3PrimeM => "-3'm",
            Self::Bw6Prime => "6'",
            Self::BwBar6Prime => "-6'",
            Self::Bw6PrimeOverMPrime => "6'/m'",
            Self::Bw6OverMPrime => "6/m'",
            Self::Bw6PrimeOverM => "6'/m",
            Self::Bw6Prime22Prime => "6'22'",
            Self::Bw62Prime2Prime => "62'2'",
            Self::Bw6PrimeMMPrime => "6'mm'",
            Self::Bw6MPrimeMPrime => "6m'm'",
            Self::BwBar6Prime2MPrime => "-6'2m'",
            Self::BwBar6PrimeM2Prime => "-6'm2'",
            Self::BwBar6MPrime2Prime => "-6m'2'",
            Self::Bw6PrimeOverMPrimeMMPrime => "6'/m'mm'",
            Self::Bw6OverMMPrimeMPrime => "6/mm'm'",
            Self::Bw6OverMPrimeMPrimeMPrime => "6/m'm'm'",
            Self::Bw6OverMPrimeMM => "6/m'mm",
            Self::Bw6PrimeOverMmMPrime => "6'/mmm'",
            Self::BwMPrimeBar3Prime => "m'-3'",
            Self::Bw4Prime32Prime => "4'32'",
            Self::BwBar4Prime3MPrime => "-4'3m'",
            Self::BwMBar3MPrime => "m-3m'",
            Self::BwMPrimeBar3PrimeMPrime => "m'-3'm'",
            Self::BwMPrimeBar3PrimeM => "m'-3'm",
        }
    }

    /// 0-based index in [`BLACK_WHITE_POINT_GROUP_KEYS`].
    #[must_use]
    pub const fn ordinal(self) -> usize {
        self as usize
    }
}

impl fmt::Display for BlackWhitePointGroupKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for BlackWhitePointGroupKey {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        BLACK_WHITE_POINT_GROUP_KEYS
            .iter()
            .copied()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| {
                SymcrysError::new(
                    ErrorKind::InvalidKey,
                    format!("Unknown black-and-white point group key: {s:?}"),
                )
            })
    }
}

/// Key of one of the 122 magnetic point groups: white (type I), grey (type II), or
/// black-and-white (type III).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MagneticPointGroupKey {
    /// White (single-colour) group of a crystal class (type I).
    White(PointGroupKey),
    /// Grey group of a crystal class, e.g. `"321'"` (type II).
    Grey(PointGroupKey),
    /// Black-and-white group (type III).
    BlackWhite(BlackWhitePointGroupKey),
}

impl From<PointGroupKey> for MagneticPointGroupKey {
    fn from(k: PointGroupKey) -> Self {
        Self::White(k)
    }
}

impl From<BlackWhitePointGroupKey> for MagneticPointGroupKey {
    fn from(k: BlackWhitePointGroupKey) -> Self {
        Self::BlackWhite(k)
    }
}

const GREY_KEY_STRINGS: [&str; 32] = [
    "11'", "-11'", "21'", "m1'", "2/m1'", "2221'", "mm21'", "mmm1'", "41'", "-41'", "4/m1'",
    "4221'", "4mm1'", "-42m1'", "4/mmm1'", "31'", "-31'", "321'", "3m1'", "-3m1'", "61'", "-61'",
    "6/m1'", "6221'", "6mm1'", "-6m21'", "6/mmm1'", "231'", "m-31'", "4321'", "-43m1'", "m-3m1'",
];

impl MagneticPointGroupKey {
    /// Exact ITC short symbol of this magnetic point group (e.g. `"32"`, `"321'"`, `"4'/mmm'"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::White(k) => k.as_str(),
            Self::Grey(k) => GREY_KEY_STRINGS[k.ordinal()],
            Self::BlackWhite(k) => k.as_str(),
        }
    }

    /// 0-based index in [`MAGNETIC_POINT_GROUP_KEYS`].
    #[must_use]
    pub const fn ordinal(self) -> usize {
        match self {
            Self::White(k) => k.ordinal(),
            Self::Grey(k) => 32 + k.ordinal(),
            Self::BlackWhite(k) => 64 + k.ordinal(),
        }
    }
}

impl fmt::Display for MagneticPointGroupKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MagneticPointGroupKey {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        if let Ok(k) = PointGroupKey::from_str(s) {
            return Ok(Self::White(k));
        }
        if let Some(base) = s.strip_suffix("1'")
            && let Ok(k) = PointGroupKey::from_str(base)
        {
            return Ok(Self::Grey(k));
        }
        if let Ok(k) = BlackWhitePointGroupKey::from_str(s) {
            return Ok(Self::BlackWhite(k));
        }
        Err(SymcrysError::new(
            ErrorKind::InvalidKey,
            format!("Unknown magnetic point group key: {s:?}"),
        ))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for MagneticPointGroupKey {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for MagneticPointGroupKey {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

/// Keys of the 32 grey magnetic point groups, in crystal-class order.
pub const GREY_POINT_GROUP_KEYS: [MagneticPointGroupKey; 32] = {
    let mut arr = [MagneticPointGroupKey::Grey(PointGroupKey::Pg1); 32];
    let mut i = 0;
    while i < 32 {
        arr[i] = MagneticPointGroupKey::Grey(POINT_GROUP_KEYS[i]);
        i += 1;
    }
    arr
};

/// Keys of all 122 magnetic point groups: 32 white, 32 grey, 58 black-and-white.
pub const MAGNETIC_POINT_GROUP_KEYS: [MagneticPointGroupKey; 122] = {
    let mut arr = [MagneticPointGroupKey::White(PointGroupKey::Pg1); 122];
    let mut i = 0;
    while i < 32 {
        arr[i] = MagneticPointGroupKey::White(POINT_GROUP_KEYS[i]);
        arr[32 + i] = MagneticPointGroupKey::Grey(POINT_GROUP_KEYS[i]);
        i += 1;
    }
    let mut j = 0;
    while j < 58 {
        arr[64 + j] = MagneticPointGroupKey::BlackWhite(BLACK_WHITE_POINT_GROUP_KEYS[j]);
        j += 1;
    }
    arr
};

/// Returns the Schoenflies symbol of a grey group (`<class>R`, ITC Vol. D Table 1.5.2.1).
#[must_use]
pub(crate) fn grey_schoenflies(class_symbol: &str) -> String {
    format!("{class_symbol}R")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_122_keys_round_trip_via_display_and_from_str() {
        for (idx, &k) in MAGNETIC_POINT_GROUP_KEYS.iter().enumerate() {
            assert_eq!(k.ordinal(), idx);
            let parsed: MagneticPointGroupKey = k.to_string().parse().unwrap();
            assert_eq!(parsed, k);
        }
    }
}

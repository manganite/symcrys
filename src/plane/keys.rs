//! Typed keys for the 17 plane groups and 10 plane point groups.

use std::fmt;
use std::str::FromStr;

use crate::error::{ErrorKind, Result, SymcrysError};

/// Key of one of the 17 crystallographic plane groups in ITC short Hermann–Mauguin notation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlaneGroupKey {
    /// Plane group No. 1: `p1`.
    #[cfg_attr(feature = "serde", serde(rename = "p1"))]
    P1,
    /// Plane group No. 2: `p2`.
    #[cfg_attr(feature = "serde", serde(rename = "p2"))]
    P2,
    /// Plane group No. 3: `pm`.
    #[cfg_attr(feature = "serde", serde(rename = "pm"))]
    Pm,
    /// Plane group No. 4: `pg`.
    #[cfg_attr(feature = "serde", serde(rename = "pg"))]
    Pg,
    /// Plane group No. 5: `cm`.
    #[cfg_attr(feature = "serde", serde(rename = "cm"))]
    Cm,
    /// Plane group No. 6: `p2mm`.
    #[cfg_attr(feature = "serde", serde(rename = "p2mm"))]
    P2mm,
    /// Plane group No. 7: `p2mg`.
    #[cfg_attr(feature = "serde", serde(rename = "p2mg"))]
    P2mg,
    /// Plane group No. 8: `p2gg`.
    #[cfg_attr(feature = "serde", serde(rename = "p2gg"))]
    P2gg,
    /// Plane group No. 9: `c2mm`.
    #[cfg_attr(feature = "serde", serde(rename = "c2mm"))]
    C2mm,
    /// Plane group No. 10: `p4`.
    #[cfg_attr(feature = "serde", serde(rename = "p4"))]
    P4,
    /// Plane group No. 11: `p4mm`.
    #[cfg_attr(feature = "serde", serde(rename = "p4mm"))]
    P4mm,
    /// Plane group No. 12: `p4gm`.
    #[cfg_attr(feature = "serde", serde(rename = "p4gm"))]
    P4gm,
    /// Plane group No. 13: `p3`.
    #[cfg_attr(feature = "serde", serde(rename = "p3"))]
    P3,
    /// Plane group No. 14: `p3m1`.
    #[cfg_attr(feature = "serde", serde(rename = "p3m1"))]
    P3m1,
    /// Plane group No. 15: `p31m`.
    #[cfg_attr(feature = "serde", serde(rename = "p31m"))]
    P31m,
    /// Plane group No. 16: `p6`.
    #[cfg_attr(feature = "serde", serde(rename = "p6"))]
    P6,
    /// Plane group No. 17: `p6mm`.
    #[cfg_attr(feature = "serde", serde(rename = "p6mm"))]
    P6mm,
}

/// All 17 plane group keys in ITA order (plane group `n` at index `n - 1`).
pub const PLANE_GROUP_KEYS: [PlaneGroupKey; 17] = [
    PlaneGroupKey::P1,
    PlaneGroupKey::P2,
    PlaneGroupKey::Pm,
    PlaneGroupKey::Pg,
    PlaneGroupKey::Cm,
    PlaneGroupKey::P2mm,
    PlaneGroupKey::P2mg,
    PlaneGroupKey::P2gg,
    PlaneGroupKey::C2mm,
    PlaneGroupKey::P4,
    PlaneGroupKey::P4mm,
    PlaneGroupKey::P4gm,
    PlaneGroupKey::P3,
    PlaneGroupKey::P3m1,
    PlaneGroupKey::P31m,
    PlaneGroupKey::P6,
    PlaneGroupKey::P6mm,
];

impl PlaneGroupKey {
    /// Canonical ITA short Hermann–Mauguin symbol.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::P1 => "p1",
            Self::P2 => "p2",
            Self::Pm => "pm",
            Self::Pg => "pg",
            Self::Cm => "cm",
            Self::P2mm => "p2mm",
            Self::P2mg => "p2mg",
            Self::P2gg => "p2gg",
            Self::C2mm => "c2mm",
            Self::P4 => "p4",
            Self::P4mm => "p4mm",
            Self::P4gm => "p4gm",
            Self::P3 => "p3",
            Self::P3m1 => "p3m1",
            Self::P31m => "p31m",
            Self::P6 => "p6",
            Self::P6mm => "p6mm",
        }
    }

    /// 1-based ITC plane group number (`1..=17`).
    #[must_use]
    pub const fn number(self) -> usize {
        match self {
            Self::P1 => 1,
            Self::P2 => 2,
            Self::Pm => 3,
            Self::Pg => 4,
            Self::Cm => 5,
            Self::P2mm => 6,
            Self::P2mg => 7,
            Self::P2gg => 8,
            Self::C2mm => 9,
            Self::P4 => 10,
            Self::P4mm => 11,
            Self::P4gm => 12,
            Self::P3 => 13,
            Self::P3m1 => 14,
            Self::P31m => 15,
            Self::P6 => 16,
            Self::P6mm => 17,
        }
    }

    /// Looks up a plane group by its 1-based number (`1..=17`).
    ///
    /// # Errors
    ///
    /// Returns [`ErrorKind::InvalidKey`] if `number` is outside `1..=17`.
    pub fn from_number(number: usize) -> Result<Self> {
        if (1..=17).contains(&number) {
            Ok(PLANE_GROUP_KEYS[number - 1])
        } else {
            Err(SymcrysError::new(
                ErrorKind::InvalidKey,
                format!("Unknown plane group number: {number}"),
            ))
        }
    }
}

impl fmt::Display for PlaneGroupKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PlaneGroupKey {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        PLANE_GROUP_KEYS
            .iter()
            .copied()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| {
                SymcrysError::new(ErrorKind::InvalidKey, format!("Unknown plane group: {s}"))
            })
    }
}

/// Key of one of the 10 crystallographic plane point groups in ITC Table 3.2.1.1 order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlanePointGroupKey {
    /// `1`
    #[cfg_attr(feature = "serde", serde(rename = "1"))]
    Pg1,
    /// `2`
    #[cfg_attr(feature = "serde", serde(rename = "2"))]
    Pg2,
    /// `m`
    #[cfg_attr(feature = "serde", serde(rename = "m"))]
    PgM,
    /// `2mm`
    #[cfg_attr(feature = "serde", serde(rename = "2mm"))]
    Pg2Mm,
    /// `4`
    #[cfg_attr(feature = "serde", serde(rename = "4"))]
    Pg4,
    /// `4mm`
    #[cfg_attr(feature = "serde", serde(rename = "4mm"))]
    Pg4Mm,
    /// `3`
    #[cfg_attr(feature = "serde", serde(rename = "3"))]
    Pg3,
    /// `3m`
    #[cfg_attr(feature = "serde", serde(rename = "3m"))]
    Pg3M,
    /// `6`
    #[cfg_attr(feature = "serde", serde(rename = "6"))]
    Pg6,
    /// `6mm`
    #[cfg_attr(feature = "serde", serde(rename = "6mm"))]
    Pg6Mm,
}

/// All 10 plane point-group keys in ITA Table 3.2.1.1 order.
pub const PLANE_POINT_GROUP_KEYS: [PlanePointGroupKey; 10] = [
    PlanePointGroupKey::Pg1,
    PlanePointGroupKey::Pg2,
    PlanePointGroupKey::PgM,
    PlanePointGroupKey::Pg2Mm,
    PlanePointGroupKey::Pg4,
    PlanePointGroupKey::Pg4Mm,
    PlanePointGroupKey::Pg3,
    PlanePointGroupKey::Pg3M,
    PlanePointGroupKey::Pg6,
    PlanePointGroupKey::Pg6Mm,
];

impl PlanePointGroupKey {
    /// Canonical ITA key string (`"1"`, `"2"`, `"m"`, `"2mm"`, `"4"`, `"4mm"`, `"3"`, `"3m"`,
    /// `"6"`, `"6mm"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pg1 => "1",
            Self::Pg2 => "2",
            Self::PgM => "m",
            Self::Pg2Mm => "2mm",
            Self::Pg4 => "4",
            Self::Pg4Mm => "4mm",
            Self::Pg3 => "3",
            Self::Pg3M => "3m",
            Self::Pg6 => "6",
            Self::Pg6Mm => "6mm",
        }
    }
}

impl fmt::Display for PlanePointGroupKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PlanePointGroupKey {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        PLANE_POINT_GROUP_KEYS
            .iter()
            .copied()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| {
                SymcrysError::new(
                    ErrorKind::InvalidKey,
                    format!("Unknown plane point group: {s}"),
                )
            })
    }
}

/// Either a plane group key or a plane point-group key, accepted by functions shared across both
/// families (`symbol`, `operations`, `generators`, `describe_operations`, `settings`,
/// `wyckoff_positions`, `site_symmetry`, `wyckoff_position`, `orbit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum PlaneKey {
    /// One of the 17 plane groups.
    PlaneGroup(PlaneGroupKey),
    /// One of the 10 plane point groups.
    PointGroup(PlanePointGroupKey),
}

impl PlaneKey {
    /// Canonical symbol string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PlaneGroup(k) => k.as_str(),
            Self::PointGroup(k) => k.as_str(),
        }
    }
}

impl From<PlaneGroupKey> for PlaneKey {
    fn from(value: PlaneGroupKey) -> Self {
        Self::PlaneGroup(value)
    }
}

impl From<PlanePointGroupKey> for PlaneKey {
    fn from(value: PlanePointGroupKey) -> Self {
        Self::PointGroup(value)
    }
}

impl fmt::Display for PlaneKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PlaneKey {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        if let Ok(g) = PlaneGroupKey::from_str(s) {
            return Ok(Self::PlaneGroup(g));
        }
        if let Ok(p) = PlanePointGroupKey::from_str(s) {
            return Ok(Self::PointGroup(p));
        }
        Err(SymcrysError::new(
            ErrorKind::InvalidKey,
            format!("Unknown plane group or plane point group: {s}"),
        ))
    }
}

/// Returns `true` if `key` is the canonical short symbol of one of the 17 plane groups.
#[must_use]
pub fn is_plane_group_key(key: &str) -> bool {
    PlaneGroupKey::from_str(key).is_ok()
}

/// Returns `true` if `key` is the canonical key string of one of the 10 plane point groups.
#[must_use]
pub fn is_point_group_key(key: &str) -> bool {
    PlanePointGroupKey::from_str(key).is_ok()
}

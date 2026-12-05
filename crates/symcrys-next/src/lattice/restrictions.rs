//! The parameters of a cell and the restrictions a crystal system puts on them (ITA 2016 Table
//! 2.1.1.1, p. 143).

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

/// A parameter of a cell: an edge length or an angle, in the order of ITA 2016 Table 2.1.1.1
/// (p. 143). Its text form is ITA's symbol: `a`, `b`, `c`, `α`, `β`, `γ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CellParameter {
    /// The length of a.
    A,
    /// The length of b.
    B,
    /// The length of c.
    C,
    /// The angle α between b and c.
    Alpha,
    /// The angle β between a and c.
    Beta,
    /// The angle γ between a and b.
    Gamma,
}

/// An angle of a cell, in the order of ITA 2016 Table 2.1.1.1 (p. 143). Its text form is ITA's
/// symbol: `α`, `β`, `γ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CellAngle {
    /// The angle α between b and c.
    Alpha,
    /// The angle β between a and c.
    Beta,
    /// The angle γ between a and b.
    Gamma,
}

impl From<CellAngle> for CellParameter {
    fn from(angle: CellAngle) -> Self {
        Self::from_angle(angle)
    }
}

/// The restrictions on the parameters of the conventional cell of a crystal system, as ITA 2016
/// Table 2.1.1.1 (p. 143) gives them: the parameters to be determined, the parameters that are
/// equal, the angles the system fixes, and the angles conventionally taken non-acute. Each list
/// is in the order of [`CellParameter`] and [`CellAngle`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct CellRestrictions {
    /// The parameters to be determined: those of the cell that the others do not give (`a` for
    /// the square system, where b = a and γ = 90°).
    pub parameters: Vec<CellParameter>,
    /// The sets of parameters that are equal (`[[A, B]]` for the square system).
    pub equal: Vec<Vec<CellParameter>>,
    /// The angles the system fixes, with their values in degrees (`[(Gamma, 120.0)]` for the
    /// hexagonal system of the plane).
    pub fixed_angles: Vec<(CellAngle, f64)>,
    /// The angles to be determined that are conventionally taken non-acute, at least 90° (`γ` of
    /// the oblique system of the plane).
    pub non_acute: Vec<CellAngle>,
}

impl CellParameter {
    /// ITA's symbol: `a`, `b`, `c`, `α`, `β`, `γ`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
            Self::C => "c",
            Self::Alpha => "α",
            Self::Beta => "β",
            Self::Gamma => "γ",
        }
    }

    /// The parameter that is the angle.
    const fn from_angle(angle: CellAngle) -> Self {
        match angle {
            CellAngle::Alpha => Self::Alpha,
            CellAngle::Beta => Self::Beta,
            CellAngle::Gamma => Self::Gamma,
        }
    }
}

impl CellAngle {
    /// ITA's symbol: `α`, `β`, `γ`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        CellParameter::from_angle(self).symbol()
    }
}

impl fmt::Display for CellParameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl fmt::Display for CellAngle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl FromStr for CellParameter {
    type Err = Error;

    /// Reads ITA's symbol `a`, `b`, `c`, `α`, `β` or `γ`, an angle also by its name `alpha`,
    /// `beta` or `gamma`, spaces around it allowed.
    fn from_str(s: &str) -> Result<Self> {
        match s.trim() {
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            "c" => Ok(Self::C),
            other => angle(other)
                .map(Self::from_angle)
                .ok_or_else(|| Error::Parse {
                    input: s.to_string(),
                    expected: "a cell parameter: a, b, c, α (alpha), β (beta) or γ (gamma)".into(),
                }),
        }
    }
}

impl FromStr for CellAngle {
    type Err = Error;

    /// Reads ITA's symbol `α`, `β` or `γ`, or the name `alpha`, `beta` or `gamma`, spaces around
    /// it allowed.
    fn from_str(s: &str) -> Result<Self> {
        angle(s.trim()).ok_or_else(|| Error::Parse {
            input: s.to_string(),
            expected: "an angle of a cell: α (alpha), β (beta) or γ (gamma)".into(),
        })
    }
}

/// The angle of a symbol or a name.
fn angle(s: &str) -> Option<CellAngle> {
    match s {
        "α" | "alpha" => Some(CellAngle::Alpha),
        "β" | "beta" => Some(CellAngle::Beta),
        "γ" | "gamma" => Some(CellAngle::Gamma),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{CellAngle, CellParameter};
    use crate::error::Error;

    const PARAMETERS: [CellParameter; 6] = [
        CellParameter::A,
        CellParameter::B,
        CellParameter::C,
        CellParameter::Alpha,
        CellParameter::Beta,
        CellParameter::Gamma,
    ];
    const ANGLES: [CellAngle; 3] = [CellAngle::Alpha, CellAngle::Beta, CellAngle::Gamma];

    #[test]
    fn every_parameter_is_written_as_ita_writes_it_and_read_back() {
        let written: Vec<String> = PARAMETERS.iter().map(ToString::to_string).collect();
        assert_eq!(written, ["a", "b", "c", "α", "β", "γ"]);
        for p in PARAMETERS {
            assert_eq!(p.to_string().parse::<CellParameter>().unwrap(), p);
            assert_eq!(format!(" {p} ").parse::<CellParameter>().unwrap(), p);
        }
        for a in ANGLES {
            assert_eq!(a.to_string(), CellParameter::from(a).to_string());
            assert_eq!(a.to_string().parse::<CellAngle>().unwrap(), a);
        }
    }

    #[test]
    fn an_angle_is_read_by_its_name_too() {
        for (name, a) in [("alpha", 0), ("beta", 1), ("gamma", 2)] {
            assert_eq!(name.parse::<CellAngle>().unwrap(), ANGLES[a]);
            assert_eq!(
                name.parse::<CellParameter>().unwrap(),
                CellParameter::from(ANGLES[a])
            );
        }
    }

    #[test]
    fn other_texts_are_refused() {
        for text in ["", "A", "Gamma", "δ", "a b", "aa", "ab"] {
            assert!(
                matches!(text.parse::<CellParameter>(), Err(Error::Parse { input, .. }) if input == text),
                "{text:?}"
            );
        }
        for text in ["a", "c", "", "GAMMA"] {
            assert!(
                matches!(text.parse::<CellAngle>(), Err(Error::Parse { input, .. }) if input == text),
                "{text:?}"
            );
        }
    }
}

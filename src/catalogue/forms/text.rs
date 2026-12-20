//! The types of crystal forms, their eigensymmetries and the condition on (hhl) as text.

use std::fmt;
use std::str::FromStr;

use super::{
    CrystalFormType, Eigensymmetry, HhlCondition, LineCrystalFormType, PlaneCrystalFormType,
};
use crate::error::{Error, Result};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of a type of forms";

/// The type of `all` whose key is `text`, read in any case, with spaces for the `-` of a key of
/// several words and spaces around it allowed; `expected` says what else would have been read.
fn kind_of_key<T: Copy>(
    text: &str,
    all: &[T],
    key: impl Fn(T) -> &'static str,
    expected: &'static str,
) -> Result<T> {
    let normal = text.trim().to_ascii_lowercase().replace(' ', "-");
    all.iter()
        .copied()
        .find(|&t| key(t) == normal)
        .ok_or_else(|| Error::Parse {
            operation: OPERATION,
            input: text.to_string(),
            expected: expected.into(),
        })
}

impl fmt::Display for CrystalFormType {
    /// The key: the first name with its words joined by `-` (`tetragonal-prism`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

impl FromStr for CrystalFormType {
    type Err = Error;

    /// Reads the key as [`Display`](fmt::Display) writes it, in any case and with spaces for the
    /// `-` (`Tetragonal prism`), spaces around it allowed; the other names of a type
    /// ([`CrystalFormType::names`]: `hexahedron` for the cube) are not keys.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CrystalFormType::from_str", || {
            kind_of_key(
                text,
                Self::ALL,
                Self::key,
                "the key of a type of crystal form, such as tetragonal-prism",
            )
        })
    }
}

impl fmt::Display for PlaneCrystalFormType {
    /// The key: the name with its words joined by `-` (`pair-of-parallel-edges`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

impl FromStr for PlaneCrystalFormType {
    type Err = Error;

    /// Reads the key as [`Display`](fmt::Display) writes it, in any case and with spaces for the
    /// `-` (`Pair of parallel edges`), spaces around it allowed.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("PlaneCrystalFormType::from_str", || {
            kind_of_key(
                text,
                Self::ALL,
                Self::key,
                "the key of a type of edge form, such as pair-of-parallel-edges",
            )
        })
    }
}

impl fmt::Display for LineCrystalFormType {
    /// The key: the name (`pinacoid`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

impl FromStr for LineCrystalFormType {
    type Err = Error;

    /// Reads the key as [`Display`](fmt::Display) writes it, in any case, spaces around it
    /// allowed.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("LineCrystalFormType::from_str", || {
            kind_of_key(
                text,
                Self::ALL,
                Self::key,
                "the key of a type of crystal form of the line: pedion or pinacoid",
            )
        })
    }
}

impl fmt::Display for Eigensymmetry {
    /// The key of the class (`-6m2`), or `∞m` and `∞/mm`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Class(c) => write!(f, "{c}"),
            Self::Cone => f.write_str("∞m"),
            Self::Cylinder => f.write_str("∞/mm"),
        }
    }
}

impl FromStr for Eigensymmetry {
    type Err = Error;

    /// Reads `∞m`, `∞/mm` or any symbol of a crystal class, in any orientation (`-62m` is the
    /// class `-6m2`).
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Eigensymmetry::from_str", || {
            let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            match compact.as_str() {
                "∞m" => Ok(Self::Cone),
                "∞/mm" => Ok(Self::Cylinder),
                _ => compact.parse().map(Self::Class).map_err(|_| Error::Parse {
                    operation: OPERATION,
                    input: text.to_string(),
                    expected: "an eigensymmetry: ∞m, ∞/mm or the symbol of a crystal class".into(),
                }),
            }
        })
    }
}

impl fmt::Display for HhlCondition {
    /// `|h|<|l|` or `|h|>|l|`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HSmaller => "|h|<|l|",
            Self::HLarger => "|h|>|l|",
        })
    }
}

impl FromStr for HhlCondition {
    type Err = Error;

    /// Reads `|h|<|l|` or `|h|>|l|`, spaces allowed.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("HhlCondition::from_str", || {
            let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            match compact.as_str() {
                "|h|<|l|" => Ok(Self::HSmaller),
                "|h|>|l|" => Ok(Self::HLarger),
                _ => Err(Error::Parse {
                    operation: OPERATION,
                    input: text.to_string(),
                    expected: "a condition on the indices of (hhl): |h|<|l| or |h|>|l|".into(),
                }),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::CrystalClass;

    #[test]
    fn every_text_form_reads_back() {
        for &t in CrystalFormType::ALL {
            assert_eq!(t.to_string().parse(), Ok(t));
            assert_eq!(t.eigensymmetry().to_string().parse(), Ok(t.eigensymmetry()));
        }
        for &t in PlaneCrystalFormType::ALL {
            assert_eq!(t.to_string().parse(), Ok(t));
        }
        assert_eq!(
            " Pair of parallel edges ".parse(),
            Ok(PlaneCrystalFormType::PairOfParallelEdges)
        );
        for bad in ["pair", "pedion", "pair_of_edges", ""] {
            assert!(bad.parse::<PlaneCrystalFormType>().is_err(), "{bad}");
        }
        for &t in LineCrystalFormType::ALL {
            assert_eq!(t.to_string().parse(), Ok(t));
        }
        assert_eq!(" Pinacoid ".parse(), Ok(LineCrystalFormType::Pinacoid));
        for bad in ["monohedron", "pair-of-parallel-edges", ""] {
            assert!(bad.parse::<LineCrystalFormType>().is_err(), "{bad}");
        }
        for c in [HhlCondition::HSmaller, HhlCondition::HLarger] {
            assert_eq!(c.to_string().parse(), Ok(c));
        }
    }

    #[test]
    fn tolerant_input_keeps_the_meaning() {
        assert_eq!(
            " Rhomb dodecahedron ".parse(),
            Ok(CrystalFormType::RhombDodecahedron)
        );
        assert_eq!(
            "-62m".parse(),
            Ok(Eigensymmetry::Class(CrystalClass::Bar6M2))
        );
        assert_eq!(
            Eigensymmetry::Class(CrystalClass::Bar6M2).to_string(),
            "-6m2"
        );
        assert_eq!(" | h | > | l | ".parse(), Ok(HhlCondition::HLarger));
        for bad in ["prism", "tetragonal_prism", "rhombdodecahedron", ""] {
            assert!(bad.parse::<CrystalFormType>().is_err(), "{bad}");
        }
        for bad in ["∞", "∞mm", "6'/m", "x"] {
            assert!(bad.parse::<Eigensymmetry>().is_err(), "{bad}");
        }
        assert!("h<l".parse::<HhlCondition>().is_err());
    }
}

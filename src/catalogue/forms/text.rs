//! The types of crystal forms, their eigensymmetries and the condition on (hhl) as text.

use std::fmt;
use std::str::FromStr;

use super::{
    CrystalFormType, Eigensymmetry, HhlCondition, LineCrystalFormType, PlaneCrystalFormType,
};
use crate::error::{Error, Result, one_of};
use crate::notation::names::{find_name, not_read, read_name};

impl fmt::Display for CrystalFormType {
    /// The first of its [`names`](CrystalFormType::names), such as `tetragonal prism` or
    /// `rhomb-dodecahedron`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.names()[0])
    }
}

impl FromStr for CrystalFormType {
    type Err = Error;

    /// Reads any of its [`names`](CrystalFormType::names), or `pentagon-icositetrahedron` for the
    /// pentagon-trioctahedron, in any case and with white space around it, its words also joined by
    /// `-`. , in any case, with white space or a `-` between its words and white space around it.
    ///
    /// `pentagon-icositetrahedron` is read as the pentagon-trioctahedron as well.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalFormType;
    ///
    /// for text in ["tetragonal prism", "Tetragonal prism", "tetragonal-prism"] {
    ///     assert_eq!(text.parse::<CrystalFormType>()?, CrystalFormType::TetragonalPrism);
    /// }
    /// assert_eq!("hexahedron".parse::<CrystalFormType>()?, CrystalFormType::Cube);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a text that is none of the names.
    // `pentagon-icositetrahedron` is the third name that ITA 2016 Table 3.2.3.2 (p. 767) prints and
    // Table 3.2.1.3 lacks (`docs/conventions.md`, "Crystal forms").
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CrystalFormType::from_str", || {
            let others = Self::ALL
                .iter()
                .flat_map(|&t| t.names()[1..].iter().map(move |&name| (name, t)))
                .chain(Self::READ_NAMES.iter().copied());
            // The error gives an example: the 47 names are no list to read in a message.
            find_name(text, &Self::ALL, others).ok_or_else(|| {
                let example = Self::TetragonalPrism;
                not_read(
                    text,
                    format!("the name of a type of crystal form, such as {example}"),
                )
            })
        })
    }
}

impl fmt::Display for PlaneCrystalFormType {
    /// The name, such as `pair of parallel edges`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.names()[0])
    }
}

impl FromStr for PlaneCrystalFormType {
    type Err = Error;

    /// Reads the name, in any case and with white space around it, its words also joined by `-`. ,
    /// in any case, with white space or a `-` between its words and white space around it.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlaneCrystalFormType;
    ///
    /// for text in ["single edge", "Single edge", "single-edge"] {
    ///     assert_eq!(text.parse::<PlaneCrystalFormType>()?, PlaneCrystalFormType::SingleEdge);
    /// }
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a text that is none of the names.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("PlaneCrystalFormType::from_str", || {
            read_name(text, &Self::ALL, &[], "a type of edge form")
        })
    }
}

impl fmt::Display for LineCrystalFormType {
    /// The name, `pedion` or `pinacoid`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.names()[0])
    }
}

impl FromStr for LineCrystalFormType {
    type Err = Error;

    /// Reads the name, `pedion` or `pinacoid`, in any case and with white space around it.
    ///
    /// ```
    /// use symcrys::line_point_groups::LineCrystalFormType;
    ///
    /// assert_eq!("Pinacoid".parse::<LineCrystalFormType>()?, LineCrystalFormType::Pinacoid);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a text that is none of the names.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("LineCrystalFormType::from_str", || {
            read_name(text, &Self::ALL, &[], "a type of crystal form of the line")
        })
    }
}

impl fmt::Display for Eigensymmetry {
    /// The symbol of the crystal class, such as `m-3m`, or `∞m` or `∞/mm`.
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

    /// Reads `∞m`, `∞/mm` or a symbol of a crystal class in any of its settings: `-62m` is the
    /// class `-6m2`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a text that is no such symbol.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Eigensymmetry::from_str", || {
            // Not by `read_name`: a symbol of a point group, read as the crystal classes read
            // theirs, where a `-` is an overbar and a space may stand between any two characters.
            let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            let curie = [Self::Cone, Self::Cylinder];
            if let Some(group) = curie.into_iter().find(|g| g.to_string() == compact) {
                return Ok(group);
            }
            compact.parse().map(Self::Class).map_err(|_| {
                // The 32 classes are named by what they are, not one by one.
                let names = curie.map(|g| g.to_string()).into_iter();
                let class = "the symbol of a crystal class".to_string();
                not_read(text, one_of("an eigensymmetry", names.chain([class])))
            })
        })
    }
}

impl fmt::Display for HhlCondition {
    /// The condition, `|h|<|l|` or `|h|>|l|`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HSmaller => "|h|<|l|",
            Self::HLarger => "|h|>|l|",
        })
    }
}

impl FromStr for HhlCondition {
    type Err = Error;

    /// Reads `|h|<|l|` or `|h|>|l|`, with or without spaces.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a text that is neither of the two.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("HhlCondition::from_str", || {
            // Not by `read_name`: a formula, no name, in which a space may stand between any two
            // characters and the letters are those of the indices, read as written (`h,h,l`).
            let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            Self::ALL
                .into_iter()
                .find(|condition| condition.to_string() == compact)
                .ok_or_else(|| {
                    let what = "a condition on the indices of (hhl)";
                    not_read(text, one_of(what, Self::ALL))
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::CrystalClass;

    #[test]
    fn every_text_form_reads_back() {
        for t in CrystalFormType::ALL {
            assert_eq!(t.to_string().parse(), Ok(t));
            assert_eq!(t.eigensymmetry().to_string().parse(), Ok(t.eigensymmetry()));
        }
        for t in PlaneCrystalFormType::ALL {
            assert_eq!(t.to_string().parse(), Ok(t));
        }
        assert_eq!(
            " Pair of parallel edges ".parse(),
            Ok(PlaneCrystalFormType::PairOfParallelEdges)
        );
        for bad in ["pair", "pedion", "pair_of_edges", ""] {
            assert!(bad.parse::<PlaneCrystalFormType>().is_err(), "{bad}");
        }
        for t in LineCrystalFormType::ALL {
            assert_eq!(t.to_string().parse(), Ok(t));
        }
        assert_eq!(" Pinacoid ".parse(), Ok(LineCrystalFormType::Pinacoid));
        for bad in ["monohedron", "pair of parallel edges", ""] {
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
        assert_eq!("Dome".parse(), Ok(CrystalFormType::Sphenoid));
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

//! Reading the symbols of the frieze groups.
//!
//! A symbol of a frieze group (ITC Vol. E § 1.2.4 and Table 1.2.4.1(b), pp. 7–8) is the lattice
//! letter `p`, then the highest order of a rotation and one character for each of the directions
//! \[10\] and \[01\]; the group without symmetry, `p1`, has one entry after the lattice letter.
//! Vol. E prints the lattice letter as a script 𝓅; it is written `p`, and the symbol `pa2mg` of
//! Table 1.2.6.4, which names the setting (ab) by the subscript a, is read as the same group.

use std::str::FromStr;

use super::reading::compact;
use crate::catalogue::{CatalogueKey, FriezeGroup, Setting};
use crate::error::{Error, Result};

const EXPECTED: &str = "the symbol of a frieze group in the setting (ab): the lattice letter p, \
                        or pa, then the rotation and the characters of [10] and [01] (p1, p211, \
                        p1m1, p11m, p11g, p2mm, p2mg; p 2 m g, pa2mg)";

impl FromStr for FriezeGroup {
    type Err = Error;

    /// Reads the symbol in the setting (ab) with or without spaces (`p2mg`, `p 2 m g`), and the
    /// symbol of Vol. E Table 1.2.6.4 that names the setting by its subscript (`pa2mg`). The
    /// lattice letter is lower case.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no frieze group in the setting (ab): `P2mg`, `p2gm` (the
    /// group p2mg in the setting (bā), `pb2gm`), `pm`.
    fn from_str(text: &str) -> Result<Self> {
        let compacted = compact(text);
        let name = compacted
            .strip_prefix("pa")
            .map_or(compacted.clone(), |rest| format!("p{rest}"));
        FriezeGroup::ALL
            .iter()
            .copied()
            .find(|g| g.default_setting().symbol() == name)
            .ok_or_else(|| Error::Parse {
                input: text.to_string(),
                expected: EXPECTED.into(),
            })
    }
}

impl FromStr for Setting<FriezeGroup> {
    type Err = Error;

    /// The setting a symbol names, as [`FriezeGroup::from_str`] reads it: (ab), setting 1.
    ///
    /// # Errors
    ///
    /// As [`FriezeGroup::from_str`].
    fn from_str(text: &str) -> Result<Self> {
        text.parse::<FriezeGroup>()
            .map(FriezeGroup::default_setting)
    }
}

#[cfg(test)]
mod tests {
    use crate::catalogue::{CatalogueKey, FriezeGroup};
    use crate::error::Error;

    #[test]
    fn every_symbol_reads_back_as_its_group_and_no_other_spelling_names_one() {
        for &g in FriezeGroup::ALL {
            let s = g.to_string();
            assert_eq!(s.parse::<FriezeGroup>(), Ok(g));
            let spaced: String = s.chars().flat_map(|c| [c, ' ']).collect();
            assert_eq!(spaced.trim().parse::<FriezeGroup>(), Ok(g));
            assert_eq!(format!("pa{}", &s[1..]).parse::<FriezeGroup>(), Ok(g));
        }
        for text in ["P2mg", "p2gm", "pb2gm", "pm", "p2", "p1g1", ""] {
            assert!(
                matches!(text.parse::<FriezeGroup>(), Err(Error::Parse { .. })),
                "{text}"
            );
        }
    }
}

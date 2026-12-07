//! The symbols of the frieze groups, written from their operations and read back.
//!
//! A symbol of a frieze group (ITC Vol. E § 1.2.4 and Table 1.2.4.1(b), pp. 7–8) is the lattice
//! letter `p`, then the highest order of a rotation and one character for each of the directions
//! \[10\] and \[01\]: `m` where a reflection has its line normal to it, `g` where only a glide
//! reflection has, `1` otherwise. The group without symmetry, `p1`, has one entry after the
//! lattice letter. The symbols are those of Table 1.2.17.1 (p. 22). Vol. E prints the
//! lattice letter as a script 𝓅; it is written `p`, and the symbol `pa2mg` of Table 1.2.6.4, which
//! names the setting (ab) by the subscript a, is read as the same group.

use std::fmt;
use std::str::FromStr;

use super::plane::character;
use super::reading::compact;
use crate::analysis::classification::classify;
use crate::catalogue::{Cache, CatalogueKey, FriezeGroup, Setting};
use crate::error::{Error, Result};
use crate::lattice::Uvw;

static SYMBOLS: Cache<FriezeGroup, Box<str>> = Cache::new();

fn symbol(group: FriezeGroup) -> Box<str> {
    let operations = group.default_setting().operations();
    if operations.len() == 1 {
        return "p1".into();
    }
    let rotation = operations
        .iter()
        .filter(|op| op.linear_part().det() == Ok(1))
        .map(|op| {
            classify(op.linear_part())
                .expect("a rotation of a frieze group is crystallographic")
                .n
        })
        .max()
        .unwrap_or(1);
    let mut out = String::from("p");
    out.push(char::from_digit(u32::from(rotation), 10).expect("an order below 10"));
    out.push(character(operations, &[Uvw([1, 0])]));
    out.push(character(operations, &[Uvw([0, 1])]));
    out.into()
}

impl Setting<FriezeGroup> {
    /// The Hermann–Mauguin symbol of the group in this setting, as ITC Vol. E prints it in the
    /// setting (ab) (`p11g`, `p2mg`), the script lattice letter written `p`: computed from the
    /// operations.
    ///
    /// ```
    /// use symcrys_next::frieze_groups::FriezeGroup;
    ///
    /// assert_eq!(FriezeGroup::P2mg.default_setting().symbol(), "p2mg");
    /// assert_eq!(FriezeGroup::P1.default_setting().symbol(), "p1");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        SYMBOLS.get(self.key(), symbol)
    }
}

impl fmt::Display for FriezeGroup {
    /// The symbol of the group, `p11g`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.default_setting().symbol())
    }
}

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

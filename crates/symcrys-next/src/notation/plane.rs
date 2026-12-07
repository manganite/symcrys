//! Reading the symbols of the plane groups and the plane point groups.
//!
//! Reading is a pure normalisation of the spelling before the comparison, as for the point groups
//! (spaces and the other spellings of `compact` dropped); the lattice letter is lower case, as ITA
//! prints it, so that `P2mg` names no plane group.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use super::reading::compact;
use crate::catalogue::{CatalogueKey, PlaneGroup, PlanePointGroup, Setting};
use crate::error::{Error, Result};

/// Vocabulary: the short symbols of International Tables (1952) still in common use, for the plane
/// groups whose present short symbol is the full symbol (ITA 2016 § 2.1.3.4, item (i), and Table
/// 2.1.3.2, p. 152). The further changes the same text names, `mm` for the point group `2mm` and
/// `p211` for the full symbol of `p2`, are not read.
const FORMER_SHORT_SYMBOLS: [(&str, PlaneGroup); 7] = [
    ("pmm", PlaneGroup::P2mm),
    ("pmg", PlaneGroup::P2mg),
    ("pgg", PlaneGroup::P2gg),
    ("cmm", PlaneGroup::C2mm),
    ("p4m", PlaneGroup::P4mm),
    ("p4g", PlaneGroup::P4gm),
    ("p6m", PlaneGroup::P6mm),
];

/// The symbols of a family, indexed once: each symbol without spaces with the settings it names.
type Index<K> = HashMap<String, Vec<(K, usize)>>;

static GROUP_INDEX: OnceLock<Index<PlaneGroup>> = OnceLock::new();
static POINT_INDEX: OnceLock<Index<PlanePointGroup>> = OnceLock::new();

fn add<K: Copy + PartialEq>(index: &mut Index<K>, name: &str, key: K, setting: usize) {
    let named = index.entry(name.replace(' ', "")).or_default();
    if !named.contains(&(key, setting)) {
        named.push((key, setting));
    }
}

/// The plane groups by their key, their full symbol and their short symbol of 1952.
fn group_index() -> &'static Index<PlaneGroup> {
    GROUP_INDEX.get_or_init(|| {
        let mut index = Index::new();
        for &g in PlaneGroup::ALL {
            let s = g.default_setting();
            add(&mut index, s.symbol(), g, 1);
            add(&mut index, s.full_symbol(), g, 1);
        }
        for (name, g) in FORMER_SHORT_SYMBOLS {
            add(&mut index, name, g, 1);
        }
        index
    })
}

/// The plane point groups by the symbols of their settings, and by their key for the default.
fn point_index() -> &'static Index<PlanePointGroup> {
    POINT_INDEX.get_or_init(|| {
        let mut index = Index::new();
        for &g in PlanePointGroup::ALL {
            for s in g.settings() {
                add(&mut index, s.symbol(), g, s.index());
                add(&mut index, s.full_symbol(), g, s.index());
            }
            add(&mut index, &g.to_string(), g, 1);
        }
        index
    })
}

/// The group and setting a symbol names in a family: the only setting it names, or the default
/// where it names several.
fn find<K: CatalogueKey + fmt::Display>(
    text: &str,
    index: &Index<K>,
    expected: &'static str,
) -> Result<(K, usize)> {
    let named = index.get(&compact(text)).map_or(&[][..], Vec::as_slice);
    let mut groups: Vec<K> = Vec::new();
    for &(g, _) in named {
        if !groups.contains(&g) {
            groups.push(g);
        }
    }
    match groups[..] {
        [] => Err(Error::Parse {
            input: text.to_string(),
            expected: expected.into(),
        }),
        [g] => {
            let settings: Vec<usize> = named.iter().map(|&(_, i)| i).collect();
            match settings[..] {
                [i] => Ok((g, i)),
                _ if settings.contains(&1) => Ok((g, 1)),
                _ => Err(Error::Ambiguous {
                    input: text.to_string(),
                    candidates: settings
                        .iter()
                        .map(|i| format!("{g} setting {i}"))
                        .collect(),
                }),
            }
        }
        _ => Err(Error::Ambiguous {
            input: text.to_string(),
            candidates: groups.iter().map(ToString::to_string).collect(),
        }),
    }
}

const GROUP: &str = "the symbol of a plane group: its lattice letter lower case, then the full or \
                     short symbol (p2mg, p 2 m g, pm), or a short symbol of 1952 (pmg)";
const POINT_GROUP: &str = "the symbol of a plane point group or of a setting of one, without a \
                           lattice letter (2mm, 3m, 3m1, 31m)";

impl FromStr for PlaneGroup {
    type Err = Error;

    /// Reads the key (`pm`), the full symbol with or without spaces (`p1m1`, `p 1 m 1`) and the
    /// short symbols of International Tables (1952) still in common use (`pmm`, `pmg`, `pgg`,
    /// `cmm`, `p4m`, `p4g`, `p6m`; ITA 2016 Table 2.1.3.2, p. 152). The lattice letter is lower
    /// case.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no plane group (`P2mg`, `p211`, `2mm`);
    /// [`Error::Ambiguous`] for a symbol of several plane groups, which no symbol of the crate is.
    fn from_str(text: &str) -> Result<Self> {
        find(text, group_index(), GROUP).map(|(g, _)| g)
    }
}

impl FromStr for Setting<PlaneGroup> {
    type Err = Error;

    /// Reads the symbols [`PlaneGroup`] reads, as the one setting of the group.
    ///
    /// # Errors
    ///
    /// As for [`PlaneGroup`].
    fn from_str(text: &str) -> Result<Self> {
        let (g, index) = find(text, group_index(), GROUP)?;
        g.setting(index)
    }
}

impl FromStr for PlanePointGroup {
    type Err = Error;

    /// Reads the key (`3m`) or the symbol of a setting (`3m1`, `31m`, `3 1 m`).
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no plane point group (`mm`, `p2mm`); [`Error::Ambiguous`]
    /// for a symbol of several groups, which no symbol of the crate is.
    fn from_str(text: &str) -> Result<Self> {
        find(text, point_index(), POINT_GROUP).map(|(g, _)| g)
    }
}

impl FromStr for Setting<PlanePointGroup> {
    type Err = Error;

    /// Reads the symbol of a setting (`3m1`, `31m`, `3 1 m`); the key gives the default setting
    /// (`3m` is `3m1`).
    ///
    /// # Errors
    ///
    /// As for [`PlanePointGroup`].
    fn from_str(text: &str) -> Result<Self> {
        let (g, index) = find(text, point_index(), POINT_GROUP)?;
        g.setting(index)
    }
}

#[cfg(test)]
mod tests;

//! The plane groups and the plane point groups, families of two dimensions: the conventions of
//! their Hermann–Mauguin symbols and their key as text.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use super::{PlaneCrystalSystem, PlaneGroup, PlanePointGroup};
use crate::catalogue::Cache;
use crate::error::{Error, Result};
use crate::notation::reading::{Index, ReadingFamily, read_group};
use crate::notation::symbols::{
    AffineStyle, Conventions, OmittedOnes, PointStyle, SymbolFamily, Symbols, affine_symbols,
    point_symbols,
};

static GROUPS: Cache<PlaneGroup, Symbols> = Cache::new();
static POINT_GROUPS: Cache<PlanePointGroup, Symbols> = Cache::new();
static GROUP_INDEX: OnceLock<Index<PlaneGroup>> = OnceLock::new();
static POINT_INDEX: OnceLock<Index<PlanePointGroup>> = OnceLock::new();

impl PlaneCrystalSystem {
    /// The print conventions of the Hermann–Mauguin symbols of the system (ITA 2016 § 2.1.3.4,
    /// pp. 151–152). Convention data (GUIDE.md §3): a symbol begins with the rotation point; one of
    /// the square or hexagonal system whose positions after it are all `1` is its rotation (`p4`,
    /// `p6`); the short symbol of the rectangular system leaves out its `1`s (`pm` for `p1m1`).
    /// The rectangular groups whose short symbol leaves out a `1` are those without a twofold
    /// rotation: one with a twofold rotation and a reflection has a mirror or glide line normal to
    /// both directions.
    pub(crate) fn symbol_conventions(self) -> Conventions {
        Conventions {
            rotation_point: true,
            omitted: if matches!(self, Self::Square | Self::Hexagonal) {
                OmittedOnes::AfterFirst
            } else {
                OmittedOnes::None
            },
            short_mirrors: &[],
            short_without_ones: self == Self::Rectangular,
        }
    }
}

impl SymbolFamily for PlanePointGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &POINT_GROUPS
    }

    fn compute(key: Self) -> Symbols {
        point_symbols(
            key,
            key.crystal_system().symbol_conventions(),
            PointStyle {
                printed_full: false,
                distinct_short: true,
            },
        )
    }
}

impl SymbolFamily for PlaneGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &GROUPS
    }

    fn compute(key: Self) -> Symbols {
        affine_symbols(
            key.default_setting().operations(),
            key.default_setting().point_group_map(),
            key.default_setting()
                .point_group()
                .lattice_system()
                .symmetry_directions(),
            key.crystal_system().symbol_conventions(),
            AffineStyle {
                letter: if key.centring_translations().is_empty() {
                    'p'
                } else {
                    'c'
                },
                glide: 'g',
                printed_full: true,
            },
        )
    }
}

impl PlaneGroup {
    /// The key as text: the short symbol (`p2mg`, `pm`). It is the text that
    /// [`Display`](fmt::Display) writes and [`FromStr`] reads back as the group.
    ///
    /// ```
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// assert_eq!(PlaneGroup::P2mg.symbol(), "p2mg");
    /// assert_eq!(PlaneGroup::P2mg.to_string(), "p2mg");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &Self::symbols(self).key
    }
}

impl fmt::Display for PlaneGroup {
    /// The key, its [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl PlanePointGroup {
    /// The key as text: the symbol of the default setting without the `1` that fixes the orientation
    /// (`3m` for `3m1`), as ITA 2016 Table 3.2.1.1 (p. 720) writes the groups. It is the text that
    /// [`Display`](fmt::Display) writes and [`FromStr`] reads back as the group.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlanePointGroup;
    ///
    /// assert_eq!(PlanePointGroup::_3M.symbol(), "3m");
    /// assert_eq!(PlanePointGroup::_3M.to_string(), "3m");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &Self::symbols(self).key
    }
}

impl fmt::Display for PlanePointGroup {
    /// The key, its [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

/// Vocabulary: the short symbols of International Tables (1952) still in common use, for the plane
/// groups whose present short symbol is the full symbol (ITA 2016 § 2.1.3.4, item (i), and Table
/// 2.1.3.2, p. 152). The further changes the same text names, `mm` for the point group `2mm` and
/// `p211` for the full symbol of `p2`, are not read.
const FORMER_SHORT_SYMBOLS: [(PlaneGroup, &[&str]); 7] = [
    (PlaneGroup::P2mm, &["pmm"]),
    (PlaneGroup::P2mg, &["pmg"]),
    (PlaneGroup::P2gg, &["pgg"]),
    (PlaneGroup::C2mm, &["cmm"]),
    (PlaneGroup::P4mm, &["p4m"]),
    (PlaneGroup::P4gm, &["p4g"]),
    (PlaneGroup::P6mm, &["p6m"]),
];

impl ReadingFamily for PlaneGroup {
    const EXPECTED: &'static str = "the symbol of a plane group: its lattice letter lower case, \
                                    then the full or short symbol (p2mg, p 2 m g, pm), or a short \
                                    symbol of 1952 (pmg)";

    fn index() -> &'static Index<Self> {
        GROUP_INDEX.get_or_init(Index::new)
    }

    fn former_symbols(group: Self) -> &'static [&'static str] {
        FORMER_SHORT_SYMBOLS
            .iter()
            .find(|(g, _)| *g == group)
            .map_or(&[], |(_, names)| names)
    }
}

impl ReadingFamily for PlanePointGroup {
    const EXPECTED: &'static str = "the symbol of a plane point group or of a setting of one, \
                                    without a lattice letter (2mm, 3m, 3m1, 31m)";

    fn index() -> &'static Index<Self> {
        POINT_INDEX.get_or_init(Index::new)
    }
}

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
        crate::error::named("PlaneGroup::from_str", || read_group(text))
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
        crate::error::named("PlanePointGroup::from_str", || read_group(text))
    }
}

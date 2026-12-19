//! The point groups and the line groups of one dimension: the conventions of their
//! Hermann–Mauguin symbols and their keys as text.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use super::{LineGroup, LinePointGroup};
use crate::catalogue::Cache;
use crate::error::{Error, Result};
use crate::notation::reading::{Index, ReadingFamily, read_group};
use crate::notation::symbols::{
    AffineStyle, Conventions, OmittedOnes, PointStyle, SymbolFamily, Symbols, affine_symbols,
    point_symbols,
};

static POINT_GROUPS: Cache<LinePointGroup, Symbols> = Cache::new();
static GROUPS: Cache<LineGroup, Symbols> = Cache::new();
static POINT_INDEX: OnceLock<Index<LinePointGroup>> = OnceLock::new();
static GROUP_INDEX: OnceLock<Index<LineGroup>> = OnceLock::new();

/// Convention data (GUIDE.md §3): a symbol of one dimension has one position, along the line,
/// and no rotation point (ITA 2016 § 2.1.3.16, p. 172: `1`, `m`, `p1`, `pm`).
const CONVENTIONS: Conventions = Conventions {
    rotation_point: false,
    omitted: OmittedOnes::None,
    short_mirrors: &[],
    short_without_ones: false,
};

impl SymbolFamily for LinePointGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &POINT_GROUPS
    }

    fn compute(key: Self) -> Symbols {
        point_symbols(
            key,
            CONVENTIONS,
            PointStyle {
                printed_full: false,
                distinct_short: true,
            },
        )
    }
}

impl SymbolFamily for LineGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &GROUPS
    }

    /// The symbol ITA prints, its script lattice letter 𝓅 written `p`; a line has no glide
    /// reflection.
    fn compute(key: Self) -> Symbols {
        affine_symbols(
            key.default_setting().operations(),
            key.default_setting().point_group_map(),
            key.default_setting()
                .coordinate_system()
                .symmetry_directions(),
            CONVENTIONS,
            AffineStyle {
                letter: 'p',
                glide: 'g',
                printed_full: false,
            },
        )
    }
}

impl LinePointGroup {
    /// The key as text: the symbol, `1` or `m`. It is the text that
    /// [`Display`](fmt::Display) writes and [`FromStr`] reads back as the group.
    ///
    /// ```
    /// use symcrys::line_point_groups::LinePointGroup;
    ///
    /// assert_eq!(LinePointGroup::M.symbol(), "m");
    /// assert_eq!(LinePointGroup::M.to_string(), "m");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &Self::symbols(self).key
    }
}

impl fmt::Display for LinePointGroup {
    /// The key, its [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl LineGroup {
    /// The key as text: the symbol, `p1` or `pm`. It is the text that
    /// [`Display`](fmt::Display) writes and [`FromStr`] reads back as the group.
    ///
    /// ```
    /// use symcrys::line_groups::LineGroup;
    ///
    /// assert_eq!(LineGroup::Pm.symbol(), "pm");
    /// assert_eq!(LineGroup::Pm.to_string(), "pm");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &Self::symbols(self).key
    }
}

impl fmt::Display for LineGroup {
    /// The key, its [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl ReadingFamily for LinePointGroup {
    const EXPECTED: &'static str = "the symbol of a point group of one dimension: 1, or m, which \
                                    is also written -1";

    fn index() -> &'static Index<Self> {
        POINT_INDEX.get_or_init(Index::new)
    }

    /// The printed spelling `1̄` of `m` (ITA 2016 § 2.1.3.16, p. 172: m ≡ 1̄).
    fn key_spelling(compact: &str) -> Option<String> {
        (compact == "-1").then(|| "m".to_string())
    }
}

impl ReadingFamily for LineGroup {
    const EXPECTED: &'static str = "the symbol of a line group: p1, or pm, which is also written \
                                    p-1";

    fn index() -> &'static Index<Self> {
        GROUP_INDEX.get_or_init(Index::new)
    }

    /// The printed spelling `p1̄` of `pm` (ITA 2016 § 2.1.3.16, p. 172: pm ≡ p1̄).
    fn key_spelling(compact: &str) -> Option<String> {
        (compact == "p-1").then(|| "pm".to_string())
    }
}

impl FromStr for LinePointGroup {
    type Err = Error;

    /// Reads the symbol (`1`, `m`) and the printed spelling `-1` of `m`, its overbar in any of the
    /// spellings the crate reads.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no point group of one dimension (`2`, `pm`).
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("LinePointGroup::from_str", || read_group(text))
    }
}

impl FromStr for LineGroup {
    type Err = Error;

    /// Reads the symbol (`p1`, `pm`) and the printed spelling `p-1` of `pm`. The lattice letter is
    /// lower case.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no line group (`P1`, `m`, `p2`).
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("LineGroup::from_str", || read_group(text))
    }
}

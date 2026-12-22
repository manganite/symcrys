//! The frieze groups, a family of two dimensions: the conventions of their Hermann–Mauguin symbols
//! and their key as text.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use super::FriezeGroup;
use crate::catalogue::Cache;
use crate::catalogue::plane::PlaneCoordinateSystem;
use crate::error::{Error, Result};
use crate::notation::reading::{Index, ReadingFamily, read_group};
use crate::notation::symbols::{
    AffineStyle, Conventions, OmittedOnes, SymbolFamily, Symbols, affine_symbols,
};

static SYMBOLS: Cache<FriezeGroup, Symbols> = Cache::new();
static INDEX: OnceLock<Index<FriezeGroup>> = OnceLock::new();

/// Convention data (GUIDE.md §3): a frieze symbol keeps its `1`s, except the symbol of the group
/// without symmetry, `p1` (ITC Vol. E Table 1.2.17.1, p. 22).
const CONVENTIONS: Conventions = Conventions {
    omitted: OmittedOnes::All,
    short_mirrors: &[],
    short_without_ones: false,
};

impl SymbolFamily for FriezeGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &SYMBOLS
    }

    /// The symbol ITC Vol. E prints in the setting (ab), its script lattice letter 𝓅 written `p`,
    /// a glide reflection `g`, with one character for each of the directions \[10\] and \[01\] of
    /// the conventional basis (§ 1.2.4 and Table 1.2.4.1(b), pp. 7–8, the symmetry directions of
    /// the rectangular frieze groups), a along x; the symbols of the oblique groups, whose symmetry
    /// direction is the rotation point alone, write `1` at both (`p211`). Vol. E prints no full
    /// symbol of a frieze group.
    fn compute(key: Self) -> Symbols {
        affine_symbols(
            key.standard_setting().operations(),
            key.standard_setting().point_group_map(),
            PlaneCoordinateSystem::Rectangular,
            CONVENTIONS,
            AffineStyle {
                letter: 'p',
                glide: 'g',
                printed_full: false,
            },
        )
    }
}

impl FriezeGroup {
    /// The key as text: the symbol of the group (`p11g`). It is the text that
    /// [`Display`](fmt::Display) writes and [`FromStr`] reads back as the group.
    ///
    /// ```
    /// use symcrys::frieze_groups::FriezeGroup;
    ///
    /// assert_eq!(FriezeGroup::P11g.symbol(), "p11g");
    /// assert_eq!(FriezeGroup::P11g.to_string(), "p11g");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &Self::symbols(self).key
    }
}

impl fmt::Display for FriezeGroup {
    /// The key, its [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

/// Vocabulary: the name in common use for the group whose symbol in ITC is `p211` (Vol. E, 2nd ed.,
/// 2010, Table 1.2.17.1, p. 22), read but not written (GUIDE.md §2). Vol. E itself prints it once,
/// as the Patterson symmetry of `p1` (p. 32).
const COMMON_NAMES_OF_P211: &[&str] = &["p2"];

impl ReadingFamily for FriezeGroup {
    const EXPECTED: &'static str = "the symbol of a frieze group in the setting (ab): the lattice \
                                    letter p, or pa, then the rotation and the characters of [10] \
                                    and [01] (p1, p211, p1m1, p11m, p11g, p2mm, p2mg; p 2 m g, \
                                    pa2mg), or p2, in common use for p211";

    fn index() -> &'static Index<Self> {
        INDEX.get_or_init(Index::new)
    }

    /// The symbol of Vol. E Table 1.2.6.4 (p. 14), which names the setting (ab) by the subscript
    /// a of the lattice letter (`pa2mg`), as the symbol.
    fn key_spelling(compact: &str) -> Option<String> {
        compact.strip_prefix("pa").map(|rest| format!("p{rest}"))
    }

    fn further_symbols(group: Self) -> &'static [&'static str] {
        match group {
            Self::P211 => COMMON_NAMES_OF_P211,
            _ => &[],
        }
    }
}

impl FromStr for FriezeGroup {
    type Err = Error;

    /// Reads the symbol in the setting (ab) with or without spaces (`p2mg`, `p 2 m g`), and the
    /// symbol of Vol. E Table 1.2.6.4 that names the setting by its subscript (`pa2mg`); and the
    /// name `p2`, in common use for the group whose symbol in ITC is `p211`. The lattice letter is
    /// lower case.
    ///
    /// ```
    /// use symcrys::frieze_groups::FriezeGroup;
    ///
    /// assert_eq!("p2".parse(), Ok(FriezeGroup::P211));
    /// assert_eq!(FriezeGroup::P211.to_string(), "p211");
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no frieze group in the setting (ab): `P2mg`, `p2gm` (the
    /// group p2mg in the setting (bā), `pb2gm`), `pm`.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("FriezeGroup::from_str", || read_group(text))
    }
}

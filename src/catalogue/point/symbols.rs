//! The crystal classes, a family of three dimensions: the conventions of their Hermann–Mauguin
//! symbols, their Schoenflies and Shubnikov symbols, and their key as text.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use super::{CrystalClass, CrystalSystem};
use crate::analysis::elements::elements;
use crate::catalogue::Cache;
use crate::error::{Error, Result};
use crate::notation::reading::{Index, ReadingFamily, read_group};
use crate::notation::shubnikov::shubnikov;
use crate::notation::symbols::{
    Conventions, OmittedOnes, PointStyle, SymbolFamily, Symbols, point_symbols,
};

static SYMBOLS: Cache<CrystalClass, Symbols> = Cache::new();
static SHUBNIKOV: Cache<CrystalClass, Box<str>> = Cache::new();
static INDEX: OnceLock<Index<CrystalClass>> = OnceLock::new();

impl CrystalSystem {
    /// The print conventions of the Hermann–Mauguin symbols of the system (ITA 2016 § 2.1.3.4,
    /// pp. 151–152). Convention data (GUIDE.md §3): a monoclinic full symbol keeps its `1`s, which
    /// name the unique axis by its position, and its short symbol keeps `2/m` and leaves out the
    /// `1`s; a cubic full symbol leaves out a last `1` and its short symbol writes `4/m` as `m`;
    /// any other full symbol whose further positions are all `1` is its first.
    pub(crate) fn symbol_conventions(self) -> Conventions {
        let (omitted, short_mirrors, short_without_ones): (_, &'static [u8], _) = match self {
            Self::Monoclinic => (OmittedOnes::None, &[], true),
            Self::Cubic => (OmittedOnes::Last, &[2, 4], false),
            _ => (OmittedOnes::AfterFirst, &[2], false),
        };
        Conventions {
            omitted,
            short_mirrors,
            short_without_ones,
        }
    }
}

impl SymbolFamily for CrystalClass {
    fn cache() -> &'static Cache<Self, Symbols> {
        &SYMBOLS
    }

    fn compute(key: Self) -> Symbols {
        point_symbols(
            key,
            key.crystal_system().symbol_conventions(),
            PointStyle {
                printed_full: true,
                distinct_short: false,
            },
        )
    }
}

impl CrystalClass {
    /// The Schoenflies symbol, such as `D2d`, its subscripts written on the line; the same in every
    /// setting. That of `-3` is `C3i`, which is also written `S6`.
    #[must_use]
    pub fn schoenflies_symbol(self) -> &'static str {
        self.schoenflies_name()
    }

    /// The Shubnikov symbol, such as `m·2:m` for `mmm`; the same in every setting.
    ///
    /// An overbar marks a rotoreflection, not a rotoinversion as in a Hermann–Mauguin symbol: `6̅`
    /// is the class `-3`. It is the combining character U+0305 after its digit.
    #[must_use]
    pub fn shubnikov_symbol(self) -> &'static str {
        SHUBNIKOV.get(self, |c| {
            shubnikov(&elements(c.standard_setting().operations())).into()
        })
    }
}

impl CrystalClass {
    /// The short Hermann–Mauguin symbol, without a `1` that only fixes the orientation: `-3m`, not
    /// `-3m1`.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// assert_eq!(CrystalClass::Bar3M.symbol(), "-3m");
    /// assert_eq!(CrystalClass::Bar3M.to_string(), "-3m");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &Self::symbols(self).key
    }
}

impl fmt::Display for CrystalClass {
    /// Writes the [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl ReadingFamily for CrystalClass {
    const EXPECTED: &'static str = "the symbol of a crystal class";

    fn index() -> &'static Index<Self> {
        INDEX.get_or_init(Index::new)
    }

    fn key_spelling(compact: &str) -> Option<String> {
        cubic_spelling(compact)
    }

    /// The Schoenflies symbol, as ITA writes it and as ITC Vol. D writes it (`C3i` and `S6`).
    fn group_names(class: Self) -> Vec<String> {
        let name = class.schoenflies_symbol();
        vec![name.to_string(), schoenflies_in_vol_d(name)]
    }

    fn shubnikov_of(class: Self) -> Option<&'static str> {
        Some(class.shubnikov_symbol())
    }
}

impl FromStr for CrystalClass {
    type Err = Error;

    /// Reads the symbol of a crystal class: Hermann–Mauguin, short or full and in any setting
    /// (`-62m` is `-6m2`), a spelling such as `m3m` for `m-3m`, or Schoenflies, such as `D4h`; `S6`
    /// and `C3i` are both `-3`.
    ///
    /// An overbar is read also over its digit (`3̅`) or in LaTeX, white space anywhere; letters in
    /// their own case. `6̅` alone is refused, since in Shubnikov's notation it is the class `-3`:
    /// write `-6` or `-3`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a text that is no symbol of a crystal class, one with a prime or `1'`
    /// included.
    // An error for a symbol of several classes, `Error::Ambiguous`, never occurs: no symbol of the
    // catalogue is one.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CrystalClass::from_str", || read_group(text))
    }
}

/// The Schoenflies symbol as ITC Vol. D writes it: `S6` where ITA writes `C3i`, also within a
/// symbol (`S6R`, `D3d(S6)`).
pub(crate) fn schoenflies_in_vol_d(name: &str) -> String {
    name.replace("C3i", "S6")
}

/// The Schoenflies symbol as ITA writes it: `C3i` where ITC Vol. D writes `S6`.
pub(crate) fn schoenflies_in_ita(name: &str) -> String {
    name.replace("S6", "C3i")
}

/// Another printed spelling of the key of a cubic point group, as the key: without the overbar on
/// the 3 or its prime, the 3 taking the prime of the mirror before it (Birss Tables 3 and 6:
/// `m3m`, `m'3m`; ITC Vol. D Table 1.2.6.12: `m'-3`, `m'-3m'`). None of them names another group.
pub(crate) fn cubic_spelling(compact: &str) -> Option<String> {
    let rest = compact.strip_prefix('m')?;
    let (prime, rest) = match rest.strip_prefix('\'') {
        Some(rest) => ("'", rest),
        None => ("", rest),
    };
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    let rest = rest.strip_prefix('3').filter(|r| !r.starts_with('\''))?;
    Some(format!("m{prime}-3{prime}{rest}"))
}

/// Another printed spelling of the key of a grey point group, as the key: its `1'` after the first
/// position, and `1'` alone for the grey group of 1 (ITC Vol. D Table 1.2.6.12: `21'/m`, `1'`).
/// None of them names another group.
pub(crate) fn grey_spelling(compact: &str) -> Option<String> {
    if compact == "1'" {
        return Some("11'".to_string());
    }
    let (bar, rest) = match compact.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", compact),
    };
    let mut chars = rest.chars();
    let digit = chars.next().filter(char::is_ascii_digit)?;
    let after = chars
        .as_str()
        .strip_prefix("1'/")
        .filter(|r| !r.is_empty())?;
    Some(format!("{bar}{digit}/{after}1'"))
}

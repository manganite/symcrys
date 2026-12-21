//! The magnetic point groups, a family of three dimensions: their Hermann–Mauguin symbols from
//! those of the crystal classes and from their operations with time reversal, their Schoenflies and
//! Shubnikov symbols, and their key as text.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use super::{BlackWhitePointGroup, MagneticPointGroup};
use crate::analysis::elements::elements;
use crate::catalogue::magnetic::unitary_class;
use crate::catalogue::point::symbols::{
    cubic_spelling, grey_spelling, schoenflies_in_ita, schoenflies_in_vol_d,
};
use crate::catalogue::{Cache, CrystalClass, Setting};
use crate::error::{Error, Result};
use crate::notation::reading::{Index, ReadingFamily, read_group};
use crate::notation::shubnikov::shubnikov;
use crate::notation::symbols::{
    SettingSymbols, SymbolFamily, Symbols, entries, full, key, setting_positions, short,
};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of a symbol";

static SYMBOLS: Cache<MagneticPointGroup, Symbols> = Cache::new();
static SCHOENFLIES: Cache<MagneticPointGroup, Box<str>> = Cache::new();
static SHUBNIKOV: Cache<MagneticPointGroup, Box<str>> = Cache::new();
static INDEX: OnceLock<Index<MagneticPointGroup>> = OnceLock::new();

impl SymbolFamily for MagneticPointGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &SYMBOLS
    }

    /// A white group has the symbols of its class; a grey group those of its class followed by
    /// `1'`; a black-and-white group those of its operations, by the conventions of its system.
    /// The standard setting of a grey or black-and-white group has its key as short symbol.
    fn compute(group: Self) -> Symbols {
        match group {
            Self::White(c) => Symbols {
                settings: c
                    .settings()
                    .iter()
                    .map(|s| SettingSymbols {
                        short: s.symbol().into(),
                        full: s.full_symbol().into(),
                        rule: s.symbol().into(),
                        entries: class_entries(*s),
                    })
                    .collect(),
                key: c.to_string().into(),
            },
            Self::Grey(c) => {
                let key = format!("{c}1'");
                let settings = c
                    .settings()
                    .iter()
                    .map(|s| {
                        let rule = format!("{}1'", s.symbol());
                        SettingSymbols {
                            short: if s.is_standard() { &key } else { &rule }.as_str().into(),
                            full: format!("{} 1'", s.full_symbol()).into(),
                            rule: rule.into(),
                            entries: class_entries(*s),
                        }
                    })
                    .collect();
                Symbols {
                    settings,
                    key: key.into(),
                }
            }
            Self::BlackWhite(_) => {
                let conventions = group.crystal_system().symbol_conventions();
                let key = key(
                    &setting_positions(group.standard_setting(), conventions),
                    conventions,
                );
                let settings = group
                    .settings()
                    .iter()
                    .map(|&s| {
                        let p = setting_positions(s, conventions);
                        let rule = short(&p, conventions);
                        SettingSymbols {
                            short: if s.is_standard() { &key } else { &rule }.as_str().into(),
                            full: full(&p).into(),
                            rule: rule.into(),
                            entries: entries(&p, s.coordinate_system()),
                        }
                    })
                    .collect();
                Symbols {
                    settings,
                    key: key.into(),
                }
            }
        }
    }
}

impl MagneticPointGroup {
    /// The Schoenflies symbol, subscripts inline, as ITC Vol. D writes it: that of the class for a
    /// white group, `S6` for `-3` (ITA writes `C3i`); `GR` for a grey group (`D4R`; Table 1.5.2.1,
    /// p. 110); `G(H)` for a black-and-white group, H the class of the operations without time
    /// reversal (`D4h(D2d)`; Table 1.5.2.3, pp. 111–112). It names no orientation.
    #[must_use]
    pub fn schoenflies_symbol(self) -> &'static str {
        SCHOENFLIES.get(self, schoenflies)
    }

    /// The Shubnikov symbol of ITC Vol. D Table 1.5.2.3 (pp. 111–112), as print shows it: the
    /// overbar, a rotoreflection, as the combining overbar U+0305 and the underline, an element
    /// combined with time reversal, as the combining low line U+0332, each after its character,
    /// the low line first where both mark one, and `·` for the centred dot (`m·4̲:m` for
    /// `4'/mmm'`). A grey group is its class, a centred dot and an underlined 1 (`3:2·1̲` for
    /// `321'`), as Shubnikov and Belov, _Colored Symmetry_ (1964), pp. 113–114, write it; ITC Vol. D
    /// prints one grey group, without the dot (`4:21̲`, Table 1.5.2.1, p. 110). It names no
    /// orientation.
    #[must_use]
    pub fn shubnikov_symbol(self) -> &'static str {
        SHUBNIKOV.get(self, |group| match group {
            Self::White(c) => c.shubnikov_symbol().into(),
            Self::Grey(c) => format!("{}\u{b7}1\u{332}", c.shubnikov_symbol()).into(),
            Self::BlackWhite(_) => {
                shubnikov(&elements(group.standard_setting().operations())).into()
            }
        })
    }
}

impl MagneticPointGroup {
    /// The key as text: the crystal class for a white group, the class followed by `1'` for a grey
    /// group (`321'`), the short symbol of ITC Vol. D Table 1.5.2.3 for a black-and-white group
    /// (`4'/mmm'`, `32'`). It is the text that
    /// [`Display`](fmt::Display) writes and [`FromStr`] reads back as the group.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::magnetic_point_groups::MagneticPointGroup;
    ///
    /// assert_eq!(MagneticPointGroup::Grey(CrystalClass::_32).symbol(), "321'");
    /// assert_eq!(MagneticPointGroup::Grey(CrystalClass::_32).to_string(), "321'");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &Self::symbols(self).key
    }
}

impl fmt::Display for MagneticPointGroup {
    /// The key, its [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl BlackWhitePointGroup {
    /// The key as text, the short symbol of ITC Vol. D Table 1.5.2.3 (`4'/mmm'`), that of the
    /// group as a magnetic point group. It is the text that [`Display`](fmt::Display) writes and
    /// [`FromStr`] reads back as the group.
    ///
    /// ```
    /// use symcrys::magnetic_point_groups::BlackWhitePointGroup;
    ///
    /// assert_eq!(BlackWhitePointGroup::_4POverMmmP.symbol(), "4'/mmm'");
    /// assert_eq!(BlackWhitePointGroup::_4POverMmmP.to_string(), "4'/mmm'");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        MagneticPointGroup::BlackWhite(self).symbol()
    }
}

impl fmt::Display for BlackWhitePointGroup {
    /// The key, its [`symbol`](Self::symbol).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

/// The Schoenflies symbol of a magnetic point group, as [`MagneticPointGroup::schoenflies_symbol`]
/// describes it.
fn schoenflies(group: MagneticPointGroup) -> Box<str> {
    let name = |c: CrystalClass| schoenflies_in_vol_d(c.schoenflies_symbol());
    match group {
        MagneticPointGroup::White(c) => name(c).into(),
        MagneticPointGroup::Grey(c) => format!("{}R", name(c)).into(),
        MagneticPointGroup::BlackWhite(g) => {
            let subgroup = unitary_class(group.standard_setting().operations());
            format!("{}({})", name(g.crystal_class()), name(subgroup)).into()
        }
    }
}

impl ReadingFamily for MagneticPointGroup {
    const EXPECTED: &'static str = "the symbol of a magnetic point group";

    fn index() -> &'static Index<Self> {
        INDEX.get_or_init(Index::new)
    }

    fn key_spelling(compact: &str) -> Option<String> {
        cubic_spelling(compact).or_else(|| grey_spelling(compact))
    }

    /// The Schoenflies symbol, as ITC Vol. D writes it and with `C3i` for `S6`, as ITA writes it.
    fn group_names(group: Self) -> Vec<String> {
        let name = group.schoenflies_symbol();
        vec![name.to_string(), schoenflies_in_ita(name)]
    }

    fn shubnikov_of(group: Self) -> Option<&'static str> {
        Some(group.shubnikov_symbol())
    }
}

impl FromStr for MagneticPointGroup {
    type Err = Error;

    /// Reads every symbol that names a magnetic point group: the key, the short or full symbol of
    /// a setting and the short symbol by the rule (`32'1`), the Schoenflies symbol (`D4h(D2d)`,
    /// `D4R`), and the spellings of print (`m'3m`, `m'-3`, `21'/m`, `1'`). A symbol without time
    /// reversal is the white group.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no group, or a Shubnikov symbol that does not read as the
    /// same group in Hermann–Mauguin; [`Error::Ambiguous`] for a symbol of several groups, which no
    /// symbol of the crate is.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("MagneticPointGroup::from_str", || read_group(text))
    }
}

impl FromStr for BlackWhitePointGroup {
    type Err = Error;

    /// Reads the symbols of a black-and-white group as [`MagneticPointGroup`] does.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no black-and-white group; [`Error::Ambiguous`] as for
    /// [`MagneticPointGroup`].
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("BlackWhitePointGroup::from_str", || match text
            .parse::<MagneticPointGroup>()?
        {
            MagneticPointGroup::BlackWhite(g) => Ok(g),
            _ => Err(Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: "the symbol of a black-and-white point group".into(),
            }),
        })
    }
}

/// The entries of the full symbol of a setting of a crystal class along its symmetry directions:
/// those of its white and grey groups, whose `1'` is no position.
fn class_entries(setting: Setting<CrystalClass>) -> Box<[Option<Box<str>>]> {
    CrystalClass::symbols(setting.key()).settings[setting.number() - 1]
        .entries
        .clone()
}

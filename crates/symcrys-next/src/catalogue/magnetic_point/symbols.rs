//! The magnetic point groups, a family of three dimensions: their Hermann–Mauguin symbols from
//! those of the crystal classes and from their operations with time reversal, their Schoenflies and
//! Shubnikov symbols, and their key as text.

use std::fmt;

use super::{BlackWhitePointGroup, MagneticPointGroup};
use crate::analysis::elements::{elements, signature};
use crate::catalogue::{Cache, CatalogueKey, CrystalClass};
use crate::notation::shubnikov::shubnikov;
use crate::notation::symbols::{
    SettingSymbols, SymbolFamily, Symbols, full, key, setting_positions, short,
};

static SYMBOLS: Cache<MagneticPointGroup, Symbols> = Cache::new();
static SCHOENFLIES: Cache<MagneticPointGroup, Box<str>> = Cache::new();
static SHUBNIKOV: Cache<MagneticPointGroup, Box<str>> = Cache::new();

impl SymbolFamily for MagneticPointGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &SYMBOLS
    }

    /// A white group has the symbols of its class; a grey group those of its class followed by
    /// `1'`; a black-and-white group those of its operations, by the conventions of its system.
    /// The default of a grey or black-and-white group has its key as short symbol.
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
                            short: if s.is_default() { &key } else { &rule }.as_str().into(),
                            full: format!("{} 1'", s.full_symbol()).into(),
                            rule: rule.into(),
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
                    &setting_positions(group.default_setting(), conventions),
                    conventions,
                );
                let settings = group
                    .settings()
                    .iter()
                    .map(|&s| {
                        let p = setting_positions(s, conventions);
                        let rule = short(&p, conventions);
                        SettingSymbols {
                            short: if s.is_default() { &key } else { &rule }.as_str().into(),
                            full: full(&p).into(),
                            rule: rule.into(),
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
    pub fn schoenflies(self) -> &'static str {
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
    pub fn shubnikov(self) -> &'static str {
        SHUBNIKOV.get(self, |group| match group {
            Self::White(c) => c.shubnikov().into(),
            Self::Grey(c) => format!("{}\u{b7}1\u{332}", c.shubnikov()).into(),
            Self::BlackWhite(_) => {
                shubnikov(&elements(group.default_setting().operations())).into()
            }
        })
    }
}

impl fmt::Display for MagneticPointGroup {
    /// The key: the crystal class for a white group, the class followed by `1'` for a grey group
    /// (`321'`), the short symbol of ITC Vol. D Table 1.5.2.3 for a black-and-white group
    /// (`4'/mmm'`, `32'`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&Self::symbols(*self).key)
    }
}

impl fmt::Display for BlackWhitePointGroup {
    /// The key, the short symbol of ITC Vol. D Table 1.5.2.3 (`4'/mmm'`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        MagneticPointGroup::BlackWhite(*self).fmt(f)
    }
}

/// The Schoenflies symbol of a magnetic point group, as [`MagneticPointGroup::schoenflies`]
/// describes it.
fn schoenflies(group: MagneticPointGroup) -> Box<str> {
    // ITC Vol. D writes S6 where ITA writes C3i.
    let name = |c: CrystalClass| c.schoenflies().replace("C3i", "S6");
    match group {
        MagneticPointGroup::White(c) => name(c).into(),
        MagneticPointGroup::Grey(c) => format!("{}R", name(c)).into(),
        MagneticPointGroup::BlackWhite(g) => {
            let unitary: Vec<_> = elements(group.default_setting().operations())
                .into_iter()
                .filter(|e| !e.reversed)
                .collect();
            let kinds = signature(&unitary);
            let subgroup = CrystalClass::ALL
                .iter()
                .copied()
                .find(|c| {
                    c.order() == kinds.len()
                        && signature(&elements(c.default_setting().operations())) == kinds
                })
                .expect("the operations without time reversal are a crystal class");
            format!("{}({})", name(g.crystal_class()), name(subgroup)).into()
        }
    }
}

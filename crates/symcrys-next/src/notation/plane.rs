//! The symbols of the plane groups and the plane point groups, written from their operations and
//! read back.
//!
//! A symbol of the plane is a sequence of positions of one character each: the lattice letter of a
//! plane group, the rotation, and one character per set of symmetry directions of ITA 2016 Table
//! 2.1.3.1 (p. 151). Reading is a pure normalisation of the spelling before the comparison, as for
//! the point groups (spaces and the other spellings of `compact` dropped); the lattice letter is
//! lower case, as ITA prints it, so that `P2mg` names no plane group.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use super::point::position;
use super::reading::compact;
use crate::analysis::classification::classify;
use crate::analysis::descriptions::describe_plane;
use crate::analysis::elements::{direction, elements};
use crate::catalogue::{
    Cache, CatalogueKey, PlaneCrystalSystem, PlaneGroup, PlanePointGroup, Setting,
};
use crate::error::{Error, Result};
use crate::group::translations::TranslationLattice;
use crate::lattice::Uvw;
use crate::math::{Matrix, Vector};
use crate::op::{AffineOp, SymOp};

/// The short and the full symbol of a setting.
struct SettingSymbols {
    short: Box<str>,
    full: Box<str>,
}

/// The symbols of a plane point group: those of each setting, in the order of the settings, and
/// the key.
struct PointSymbols {
    settings: Box<[SettingSymbols]>,
    key: Box<str>,
}

static GROUPS: Cache<PlaneGroup, SettingSymbols> = Cache::new();
static POINT_GROUPS: Cache<PlanePointGroup, PointSymbols> = Cache::new();

/// The operations of the catalogue have small entries.
const DATA: &str = "an operation of a plane group has small entries and translations";

impl PlaneGroup {
    fn symbols(self) -> &'static SettingSymbols {
        GROUPS.get(self, group_symbols)
    }
}

impl fmt::Display for PlaneGroup {
    /// The key, the short symbol (`p2mg`, `pm`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.symbols().short)
    }
}

impl Setting<PlaneGroup> {
    /// The short Hermann–Mauguin symbol, the key: the full symbol without spaces, the `1`s left out
    /// in the rectangular groups without a twofold rotation (`pm` for `p1m1`), as ITA 2016 Chapter
    /// 2.2 (pp. 176–192) prints it in the headlines.
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &self.key().symbols().short
    }

    /// The full Hermann–Mauguin symbol, its positions separated by single spaces: the lattice
    /// letter, the highest order of a rotation, and per set of symmetry directions of ITA 2016
    /// Table 2.1.3.1 (p. 151) `m` where a mirror line is normal to one of them, else `g` where a
    /// glide line is, else `1` (`p 1 m 1`, `p 2 m g`, `p 3 1 m`); in the square and hexagonal
    /// systems a symbol whose characters after the rotation are all `1` is its letter and rotation
    /// (`p 4`, `p 3`) (ITA 2016 § 2.1.3.4, pp. 151–152).
    #[must_use]
    pub fn full_symbol(self) -> &'static str {
        &self.key().symbols().full
    }
}

impl PlanePointGroup {
    fn symbols(self) -> &'static PointSymbols {
        POINT_GROUPS.get(self, point_symbols)
    }
}

impl fmt::Display for PlanePointGroup {
    /// The key: the symbol of the default setting without the `1` that fixes the orientation
    /// (`3m` for `3m1`), as ITA 2016 Table 3.2.1.1 (p. 720) writes the groups.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.symbols().key)
    }
}

impl Setting<PlanePointGroup> {
    /// The symbol, as the headlines of ITA 2016 Table 3.2.3.1 (pp. 742–744) write it: the short
    /// symbol of the symmorphic plane group of the setting without its lattice letter (`3m1`,
    /// `31m`, `2mm`, `m`). The setting of `m` with the reflection x, −y, which the table does not
    /// print, keeps its `1`s so as not to be read as `m`: `11m`, the symbol of the frieze group
    /// `p11m` without its lattice letter (ITC Vol. E, 2nd ed. (2010), p. 35).
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &self.key().symbols().settings[self.index() - 1].short
    }

    /// The symbol with its positions separated by single spaces (`3 m 1`, `2 m m`, `m`, `1 1 m`):
    /// ITA prints no other full symbol of a plane point group (ITA 2016 Chapter 3.2, p. 721; Table
    /// 3.2.3.1, pp. 742–744).
    #[must_use]
    pub fn full_symbol(self) -> &'static str {
        &self.key().symbols().settings[self.index() - 1].full
    }
}

fn group_symbols(group: PlaneGroup) -> SettingSymbols {
    let letter = if group.centring_translations().is_empty() {
        'p'
    } else {
        'c'
    };
    let p = positions(group.default_setting().operations(), group.crystal_system());
    let mut full = vec![letter];
    full.extend(&p);
    let mut short = vec![letter];
    short.extend(short_positions(&p, group.crystal_system()));
    SettingSymbols {
        short: short.into_iter().collect::<String>().into(),
        full: spaced(&full).into(),
    }
}

fn point_symbols(group: PlanePointGroup) -> PointSymbols {
    let system = group.crystal_system();
    let mut settings: Vec<SettingSymbols> = Vec::new();
    for s in group.settings() {
        let operations = s.operations();
        let elements = elements(operations);
        // The entry of a position of a plane point group is `m` or `1`: its rotations have no
        // axis in the plane, and they permute each set, so that its representative decides.
        let characters = system
            .symmetry_directions()
            .iter()
            .map(|set| {
                position(&elements, direction(set[0].0))
                    .chars()
                    .next()
                    .expect("a position has an entry")
            })
            .collect();
        let rotation = highest_rotation(operations.iter().map(SymOp::linear_part));
        let full = assembled(rotation, characters, system.omits_ones());
        let mut short = short_positions(&full, system);
        // A setting whose short symbol is that of an earlier one keeps its `1`s: `11m`, the one.
        if settings
            .iter()
            .any(|t| t.short.chars().eq(short.iter().copied()))
        {
            short = full;
        }
        settings.push(SettingSymbols {
            short: short.iter().collect::<String>().into(),
            full: spaced(&short).into(),
        });
    }
    let settings: Box<[SettingSymbols]> = settings.into();
    let default: Vec<char> = settings[0].short.chars().collect();
    let key: String = if default.len() > 1 {
        default.iter().filter(|&&c| c != '1').collect()
    } else {
        default.iter().collect()
    };
    PointSymbols {
        settings,
        key: key.into(),
    }
}

/// The positions separated by single spaces.
fn spaced(positions: &[char]) -> String {
    let mut out = String::with_capacity(2 * positions.len());
    for (i, c) in positions.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push(*c);
    }
    out
}

/// The positions of the short symbol: those of the full symbol, without the `1`s in the
/// rectangular system. These are the groups without a twofold rotation: one with a twofold
/// rotation and a reflection has a mirror or glide line normal to both directions, and so no `1`.
fn short_positions(positions: &[char], system: PlaneCrystalSystem) -> Vec<char> {
    if system == PlaneCrystalSystem::Rectangular {
        positions.iter().copied().filter(|&c| c != '1').collect()
    } else {
        positions.to_vec()
    }
}

/// The positions of the full symbol after the lattice letter: the highest order of a rotation,
/// then the character of each set of symmetry directions, left out in the square and hexagonal
/// systems where all are `1`.
fn positions(operations: &[AffineOp<2>], system: PlaneCrystalSystem) -> Vec<char> {
    let characters: Vec<char> = system
        .symmetry_directions()
        .iter()
        .map(|set| character(operations, set))
        .collect();
    let rotation = highest_rotation(operations.iter().map(SymOp::linear_part));
    assembled(rotation, characters, system.omits_ones())
}

/// The highest order of a rotation among the linear parts, 1 if there is none.
fn highest_rotation<'a, const N: usize>(linear: impl Iterator<Item = &'a Matrix<i64, N>>) -> u8 {
    linear
        .filter(|w| w.det() == Ok(1))
        .map(|w| {
            classify(w)
                .expect("a rotation of a group of the catalogue is crystallographic")
                .n
        })
        .max()
        .unwrap_or(1)
}

/// The positions of the full symbol from the highest order of a rotation and the characters of
/// the sets of symmetry directions, which are left out where `omit_ones` and all are `1`.
fn assembled(rotation: u8, characters: Vec<char>, omit_ones: bool) -> Vec<char> {
    let mut out = vec![char::from_digit(u32::from(rotation), 10).expect("an order below 10")];
    let omitted = omit_ones && characters.iter().all(|&c| c == '1');
    if !omitted {
        out.extend(characters);
    }
    out
}

/// The character of a set of symmetry directions: `m` where an operation is a reflection in a line
/// normal to one of them, modulo the integer translations, `g` where one is a glide reflection in
/// such a line, `1` otherwise. The normal of the line is the axis of the description of the
/// operation. It also serves the frieze groups, whose lattice is ℤa: their translations are (t, 0),
/// so that w + Ww lies in (I + W)ℤ² exactly where it lies in (I + W)ℤa.
pub(super) fn character(operations: &[AffineOp<2>], set: &[Uvw<2>]) -> char {
    let mut glide = false;
    for op in operations {
        let Some(normal) = describe_plane(op).expect(DATA).linear.axis else {
            continue;
        };
        let [u, v] = normal.0;
        if !set.iter().any(|d| u * d.0[1] - v * d.0[0] == 0) {
            continue;
        }
        if is_reflection(op) {
            return 'm';
        }
        glide = true;
    }
    if glide { 'g' } else { '1' }
}

/// Whether (W, w + t) is a reflection for an integer t: its glide vector (w + t + W(w + t))/2 is
/// zero, which holds where w + Ww lies in the lattice (I + W)ℤ².
fn is_reflection(op: &AffineOp<2>) -> bool {
    let w = op.linear_part();
    let t = op.translation_part();
    let image = w
        .to_rational()
        .and_then(|m| m.checked_apply(t))
        .expect(DATA);
    let twice = t.checked_add(&image).expect(DATA);
    let rows = w.rows();
    let columns = [
        Vector::new([rows[0][0] + 1, rows[1][0]]),
        Vector::new([rows[0][1], rows[1][1] + 1]),
    ];
    TranslationLattice::new(&columns)
        .and_then(|l| l.contains(&twice))
        .expect(DATA)
}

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

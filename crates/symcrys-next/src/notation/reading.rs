//! Reading the symbols of the point groups, tolerantly: a pure normalisation of the spelling before
//! the comparison, which changes how a symbol is written, never which symbol it is.
//!
//! A key reads every symbol that names its group: the key, the short or full symbol of a setting,
//! the short symbol by the rule (`32'1`), the Schoenflies symbol (`C3i` and `S6` alike), and the
//! spellings of print (`m3m`, `m'-3`, `21'/m`, `1'`). A setting reads the same symbols but the
//! Schoenflies one, which names no setting. The type decides the reading: the crystal classes
//! never read a symbol with time reversal, and `"32"` read as a magnetic point group is the white
//! group.

use std::borrow::Cow;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::OnceLock;

use crate::catalogue::{
    BlackWhitePointGroup, CatalogueKey, CrystalClass, MagneticPointGroup, Setting,
};
use crate::error::{Error, Result};
use crate::notation::symbols::SymbolFamily;

/// A symbol in the spelling of the crate, without spaces: the overbar as `-` before its digit (also
/// written as `−`, a hyphen, a combining overbar, macron or overline after the digit, `bar3`,
/// `\bar{3}`, `\overline{3}`), the prime as `'` (also `′`, `ʹ`, the Greek numeral sign U+0374 that looks like it, `’`),
/// Schoenflies subscripts as plain characters (also Unicode subscripts, `_{3v}`, `_3`); white space
/// and the byte order mark are dropped. It takes time linear in the length of the text.
pub(crate) fn compact(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    // First the overbars, primes, minus signs, Unicode subscripts and spaces.
    let mut spelled: Vec<char> = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // An overbar after its digit.
        if c.is_ascii_digit() && matches!(chars.get(i + 1), Some('\u{304}' | '\u{305}' | '\u{af}'))
        {
            spelled.extend(['-', c]);
            i += 2;
            continue;
        }
        // An overbar as a word before its digit: `bar3`, `bar{3}`, `\bar{3}`, `\overline 3`.
        if let Some((digit, used)) = bar_word(&chars[i..]) {
            spelled.extend(['-', digit]);
            i += used;
            continue;
        }
        match c {
            '\u{2032}' | '\u{2b9}' | '\u{374}' | '\u{2019}' => spelled.push('\''),
            '\u{2212}' | '\u{2010}' | '\u{2011}' => spelled.push('-'),
            '\u{2080}'..='\u{2089}' => spelled.push(
                char::from_digit(u32::from(c) - 0x2080, 10).expect("a subscript digit is a digit"),
            ),
            '\u{2095}' => spelled.push('h'),
            '\u{1d65}' => spelled.push('v'),
            '\u{1d62}' => spelled.push('i'),
            '\u{209b}' => spelled.push('s'),
            c if c.is_whitespace() || c == '\u{feff}' => {}
            c => spelled.push(c),
        }
        i += 1;
    }
    // Then the LaTeX subscripts: `_{3v}` is `3v` where the braces hold no brace, `_3` is `3`.
    // The next brace after each position, found once, keeps this linear in the length.
    let mut next_brace = vec![None; spelled.len() + 1];
    for i in (0..spelled.len()).rev() {
        next_brace[i] = if matches!(spelled[i], '{' | '}') {
            Some(i)
        } else {
            next_brace[i + 1]
        };
    }
    let mut closing = vec![false; spelled.len()];
    let mut out = String::with_capacity(spelled.len());
    let mut i = 0;
    while i < spelled.len() {
        match spelled[i] {
            _ if closing[i] => {}
            '_' => {
                if spelled.get(i + 1) == Some(&'{')
                    && let Some(end) = next_brace[i + 2].filter(|&e| spelled[e] == '}')
                {
                    closing[end] = true;
                    i += 1;
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// Whether `chars` starts with `word`.
fn starts_with(chars: &[char], word: &str) -> bool {
    chars.len() >= word.len() && chars.iter().zip(word.chars()).all(|(&a, b)| a == b)
}

/// An overbar written as a word at the start of `chars`: the digit it marks and the characters it
/// takes.
fn bar_word(chars: &[char]) -> Option<(char, usize)> {
    let mut i = usize::from(chars.first() == Some(&'\\'));
    let word = ["overline", "bar"]
        .into_iter()
        .find(|w| starts_with(&chars[i..], w))?;
    i += word.len();
    while chars.get(i).is_some_and(|c| c.is_whitespace()) {
        i += 1;
    }
    match chars.get(i) {
        Some(&d) if d.is_ascii_digit() => Some((d, i + 1)),
        Some('{') => {
            let mut j = i + 1;
            while chars.get(j).is_some_and(|c| c.is_whitespace()) {
                j += 1;
            }
            let d = *chars.get(j).filter(|d| d.is_ascii_digit())?;
            j += 1;
            while chars.get(j).is_some_and(|c| c.is_whitespace()) {
                j += 1;
            }
            (chars.get(j) == Some(&'}')).then_some((d, j + 1))
        }
        _ => None,
    }
}

/// Another printed spelling of a key, as the key: the cubic groups without the overbar on the 3 or
/// its prime, the 3 taking the prime of the mirror before it (Birss Tables 3 and 6: `m3m`, `m'3m`;
/// ITC Vol. D Table 1.2.6.12: `m'-3`, `m'-3m'`), a grey group with its `1'` after the first
/// position and `1'` alone for the grey group of 1 (Table 1.2.6.12: `21'/m`, `1'`). None of them
/// names another group.
fn key_spelling(compact: &str) -> Option<String> {
    if let Some(rest) = compact.strip_prefix('m') {
        let (prime, rest) = match rest.strip_prefix('\'') {
            Some(rest) => ("'", rest),
            None => ("", rest),
        };
        let rest = rest.strip_prefix('-').unwrap_or(rest);
        if let Some(rest) = rest.strip_prefix('3')
            && !rest.starts_with('\'')
        {
            return Some(format!("m{prime}-3{prime}{rest}"));
        }
    }
    if compact == "1'" {
        return Some("11'".to_string());
    }
    let (bar, rest) = match compact.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", compact),
    };
    let mut chars = rest.chars();
    let digit = chars.next().filter(char::is_ascii_digit)?;
    if let Some(after) = chars.as_str().strip_prefix("1'/").filter(|r| !r.is_empty()) {
        return Some(format!("{bar}{digit}/{after}1'"));
    }
    None
}

/// The symbols of a family of groups, indexed once: every short, full (without spaces) and rule
/// symbol of a setting and every key with the settings it names, the Schoenflies and the Shubnikov
/// symbols with their groups.
struct Index {
    settings: HashMap<String, Vec<(MagneticPointGroup, usize)>>,
    keys: HashMap<String, MagneticPointGroup>,
    schoenflies: HashMap<String, Vec<MagneticPointGroup>>,
    shubnikov: HashMap<String, MagneticPointGroup>,
}

impl Index {
    fn new(groups: &[MagneticPointGroup]) -> Self {
        let mut index = Self {
            settings: HashMap::new(),
            keys: HashMap::new(),
            schoenflies: HashMap::new(),
            shubnikov: HashMap::new(),
        };
        for &g in groups {
            let key = g.to_string();
            for (i, s) in SymbolFamily::symbols(g).settings.iter().enumerate() {
                let mut names: Vec<String> = [&s.short, &s.full, &s.rule]
                    .iter()
                    .map(|x| x.replace(' ', ""))
                    .collect();
                if i == 0 {
                    names.push(key.clone());
                }
                names.sort();
                names.dedup();
                for name in names {
                    index.settings.entry(name).or_default().push((g, i + 1));
                }
            }
            index.keys.insert(key, g);
            index
                .schoenflies
                .entry(g.schoenflies().to_string())
                .or_default()
                .push(g);
            index.shubnikov.insert(g.shubnikov().to_string(), g);
        }
        index
    }

    /// The settings `compact` names, by group: every setting it is a symbol of; a printed spelling
    /// of a key names what the key names, the default of that group and every setting whose symbol
    /// the key is.
    fn named(&self, compact: &str) -> Vec<(MagneticPointGroup, Vec<usize>)> {
        let mut found: Vec<(MagneticPointGroup, Vec<usize>)> = Vec::new();
        let spelled = key_spelling(compact).filter(|k| self.keys.contains_key(k));
        let by_key = spelled.as_ref().and_then(|k| self.keys.get(k).copied());
        let pairs = self
            .settings
            .get(compact)
            .into_iter()
            .flatten()
            .chain(
                spelled
                    .and_then(|k| self.settings.get(&k))
                    .into_iter()
                    .flatten(),
            )
            .copied()
            .chain(by_key.map(|g| (g, 1)));
        for (g, i) in pairs {
            match found.iter_mut().find(|(h, _)| *h == g) {
                Some((_, named)) if !named.contains(&i) => named.push(i),
                Some(_) => {}
                None => found.push((g, vec![i])),
            }
        }
        found
    }
}

static CLASS_INDEX: OnceLock<Index> = OnceLock::new();
static MAGNETIC_INDEX: OnceLock<Index> = OnceLock::new();

/// The index of the crystal classes, read through their white groups.
fn class_index() -> &'static Index {
    CLASS_INDEX.get_or_init(|| {
        let white: Vec<MagneticPointGroup> = CrystalClass::ALL
            .iter()
            .map(|&c| MagneticPointGroup::White(c))
            .collect();
        Index::new(&white)
    })
}

fn magnetic_index() -> &'static Index {
    MAGNETIC_INDEX.get_or_init(|| Index::new(MagneticPointGroup::ALL))
}

/// What a symbol names in a family.
enum Found {
    /// The symbol of one or more settings of a group, by their indices.
    Settings(MagneticPointGroup, Vec<usize>),
    /// The Schoenflies symbol of a group, which names no setting.
    Group(MagneticPointGroup),
}

/// The group a symbol names in a family, or none; an error where it names several, or where it is
/// a Shubnikov symbol.
fn find(text: &str, index: &Index) -> Result<Option<Found>> {
    // Shubnikov's notation is written but not read: its overbar is a rotoreflection, so a
    // character that only it writes is refused rather than read as something else.
    if text
        .chars()
        .any(|c| matches!(c, '\u{332}' | ':' | '\u{b7}' | '\u{22c5}' | '\u{2219}'))
    {
        return Err(Error::Parse {
            input: text.to_string(),
            expected: "a Hermann–Mauguin or Schoenflies symbol; Shubnikov symbols are not read"
                .into(),
        });
    }
    // A Shubnikov symbol written without the characters only Shubnikov writes is also a
    // Hermann–Mauguin spelling, of another group or of none (`6̅` is -3 there and -6 here, `3/4` is
    // 432); it is refused rather than read as either. `4̅` is -4 in both and is read.
    let raw: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{feff}')
        .map(|c| {
            if matches!(c, '\u{304}' | '\u{af}') {
                '\u{305}'
            } else {
                c
            }
        })
        .collect();
    let target = compact(text);
    if let Some(&written) = index.shubnikov.get(&raw) {
        let reading = find_in(text, &target, index)
            .ok()
            .flatten()
            .map(|f| match f {
                Found::Settings(g, _) | Found::Group(g) => g,
            });
        if reading != Some(written) {
            let readings = match reading {
                Some(r) => format!(
                    "it is {written} in Shubnikov's notation and {r} in Hermann–Mauguin's; write \
                     {written} or {r}"
                ),
                None => format!("it is {written} in Shubnikov's notation; write {written}"),
            };
            return Err(Error::Parse {
                input: text.to_string(),
                expected: Cow::Owned(format!("a symbol of one notation: {readings}")),
            });
        }
    }
    find_in(text, &target, index)
}

fn find_in(text: &str, target: &str, index: &Index) -> Result<Option<Found>> {
    let mut found: Vec<Found> = index
        .named(target)
        .into_iter()
        .map(|(g, named)| Found::Settings(g, named))
        .collect();
    if found.is_empty() {
        // ITA writes C3i, ITC Vol. D S6, the spelling of the magnetic symbols.
        found = index
            .schoenflies
            .get(&target.replace("C3i", "S6"))
            .into_iter()
            .flatten()
            .map(|&g| Found::Group(g))
            .collect();
    }
    match found.len() {
        0 => Ok(None),
        1 => Ok(found.pop()),
        _ => Err(Error::Ambiguous {
            input: text.to_string(),
            candidates: found
                .iter()
                .map(|f| match f {
                    Found::Settings(g, _) | Found::Group(g) => g.to_string(),
                })
                .collect(),
        }),
    }
}

/// The setting among the `named` ones: the only one, or the default where it is one of several.
fn choose(text: &str, group: MagneticPointGroup, named: &[usize]) -> Result<usize> {
    match named {
        [index] => Ok(*index),
        _ if named.contains(&1) => Ok(1),
        _ => Err(Error::Ambiguous {
            input: text.to_string(),
            candidates: named
                .iter()
                .map(|&i| {
                    let s = group.setting(i).expect("a named setting exists");
                    format!("{group} setting {i} ({})", s.full_symbol())
                })
                .collect(),
        }),
    }
}

fn not_found(text: &str, expected: &'static str) -> Error {
    Error::Parse {
        input: text.to_string(),
        expected: expected.into(),
    }
}

/// The family a symbol is read in: the crystal classes, through their white groups, or the
/// magnetic point groups.
#[derive(Clone, Copy)]
pub(crate) enum Family {
    Classes,
    Magnetic,
}

/// The indices of the settings of `group` that a symbol names, read as a symbol of `family`
/// (`group` a white group for a crystal class), each setting whose symbol it is.
///
/// # Errors
///
/// [`Error::Parse`] for a symbol of no setting, a Schoenflies symbol, a symbol of a setting of
/// another group, or a Shubnikov symbol that does not read as the same group in Hermann–Mauguin;
/// [`Error::Ambiguous`] for a symbol of settings of several groups, which no symbol of the crate
/// is.
pub(crate) fn settings_named(
    text: &str,
    group: MagneticPointGroup,
    family: Family,
) -> Result<Vec<usize>> {
    let (index, expected) = match family {
        Family::Classes => (class_index(), CLASS),
        Family::Magnetic => (magnetic_index(), MAGNETIC),
    };
    match find(text, index)? {
        Some(Found::Settings(g, named)) if g == group => Ok(named),
        Some(Found::Settings(..)) => Err(Error::Parse {
            input: text.to_string(),
            expected: format!("the symbol of a setting of {group}").into(),
        }),
        Some(Found::Group(_)) => Err(not_found(
            text,
            "the symbol of a setting; a Schoenflies symbol names no setting",
        )),
        None => Err(not_found(text, expected)),
    }
}

/// The setting a symbol names in a family.
fn setting(
    text: &str,
    index: &Index,
    expected: &'static str,
) -> Result<(MagneticPointGroup, usize)> {
    match find(text, index)? {
        Some(Found::Settings(g, named)) => Ok((g, choose(text, g, &named)?)),
        Some(Found::Group(_)) => Err(not_found(
            text,
            "the symbol of a setting; a Schoenflies symbol names no setting",
        )),
        None => Err(not_found(text, expected)),
    }
}

/// The group a symbol names in a family.
fn group(text: &str, index: &Index, expected: &'static str) -> Result<MagneticPointGroup> {
    match find(text, index)? {
        Some(Found::Settings(g, _) | Found::Group(g)) => Ok(g),
        None => Err(not_found(text, expected)),
    }
}

const CLASS: &str = "the symbol of a crystal class";
const MAGNETIC: &str = "the symbol of a magnetic point group";

impl FromStr for CrystalClass {
    type Err = Error;

    /// Reads every symbol that names a crystal class: the key, the short or full symbol of a
    /// setting, the Schoenflies symbol (`C3i` or `S6` for `-3`), Birss's cubic `m3m`; never a
    /// symbol with time reversal.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no class, or a Shubnikov symbol that does not read as the
    /// same group in Hermann–Mauguin; [`Error::Ambiguous`] for a
    /// symbol of several classes, which no symbol of the crate is.
    fn from_str(text: &str) -> Result<Self> {
        group(text, class_index(), CLASS).map(MagneticPointGroup::crystal_class)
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
    /// same group in Hermann–Mauguin; [`Error::Ambiguous`] for a
    /// symbol of several groups, which no symbol of the crate is.
    fn from_str(text: &str) -> Result<Self> {
        group(text, magnetic_index(), MAGNETIC)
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
        match text.parse::<MagneticPointGroup>()? {
            MagneticPointGroup::BlackWhite(g) => Ok(g),
            _ => Err(not_found(
                text,
                "the symbol of a black-and-white point group",
            )),
        }
    }
}

impl FromStr for Setting<CrystalClass> {
    type Err = Error;

    /// Reads the symbol of a setting of a crystal class (`312`, `1 1 2`, the key for the default);
    /// a symbol several settings share gives the default (`32`, also the symbol of the setting
    /// with rhombohedral axes; `2` for unique axis b, c and a), the others are chosen by
    /// [`CrystalClass::setting_with_axes`] and [`CrystalClass::setting_with_unique_axis`].
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no setting, a Schoenflies symbol, or a Shubnikov symbol
    /// that does not read as the same group in Hermann–Mauguin;
    /// [`Error::Ambiguous`] for a symbol of several settings without the default.
    fn from_str(text: &str) -> Result<Self> {
        let (g, index) = setting(text, class_index(), CLASS)?;
        g.crystal_class().setting(index)
    }
}

impl FromStr for Setting<MagneticPointGroup> {
    type Err = Error;

    /// Reads the symbol of a setting of a magnetic point group as [`Setting<CrystalClass>`] does,
    /// with the spellings [`MagneticPointGroup`] reads.
    ///
    /// # Errors
    ///
    /// As for [`Setting<CrystalClass>`].
    fn from_str(text: &str) -> Result<Self> {
        let (g, index) = setting(text, magnetic_index(), MAGNETIC)?;
        g.setting(index)
    }
}

#[cfg(test)]
mod tests;

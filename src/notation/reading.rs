//! Reading the symbols of the groups of every family, tolerantly: a pure normalisation of the
//! spelling before the comparison, which changes how a symbol is written, never which symbol it is.
//!
//! A key reads every symbol that names its group: the key, the short or full symbol of a setting
//! with or without spaces, the short symbol by the rule (`32'1`), and what its family adds: the
//! Schoenflies symbol of a point group of three dimensions (`C3i` and `S6` alike), the spellings
//! of print (`m3m`, `m'-3`, `21'/m`, `1'`; `pa2mg`), and names in common use that are not those of
//! ITC (GUIDE.md §2; `pmg` for the plane group `p2mg`, `p2` for the frieze group `p211`). A setting
//! reads the same symbols but the Schoenflies one, which names no setting, followed after a comma by a qualifier where its family has them
//! (`3 2, rhombohedral axes`). The type decides the reading: the crystal classes never read a symbol
//! with time reversal, `"32"` read as a magnetic point group is the white group, and a lattice
//! letter is lower case, as ITC prints it, so that `P2mg` names no plane group.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use crate::catalogue::sealed::{Choice, Choices};
use crate::catalogue::{Setting, chosen};
use crate::error::{Error, Result};
use crate::notation::symbols::SymbolFamily;

/// A symbol in the spelling of the crate, without spaces, read from the spellings of print and
/// typesetting (`docs/conventions.md`, "Symbols"): the overbar as `-` before its digit (also a
/// minus sign `−` or a hyphen `‐`, `‑`; a combining overline, a combining macron or a macron after
/// the digit; LaTeX `\bar{3}`, `\bar 3`, `\overline{3}`), the prime as `'` (also `′`, `’`, `ʹ`
/// and the Greek numeral sign canonically equivalent to `ʹ`), subscripts as plain characters
/// (also Unicode subscripts, `_{3v}`, `_3`) where print writes one ([`reads_as_subscript`]); white
/// space is dropped. It takes time linear in the length of the text.
pub(crate) fn compact(text: &str) -> String {
    spell(text, Overbar::Before)
}

/// Whether `c` is a minus sign `−` (U+2212) or a hyphen `‐`, `‑` (U+2010, U+2011), which
/// typesetting puts for `-`.
pub(crate) fn is_minus(c: char) -> bool {
    matches!(c, '\u{2212}' | '\u{2010}' | '\u{2011}')
}

/// Whether `c` is an overbar written after the character it marks: a combining overline, a
/// combining macron or a macron (U+0305, U+0304, U+00AF), as an overbar of print comes out of a PDF
/// or a word processor.
pub(crate) fn is_overbar_after(c: char) -> bool {
    matches!(c, '\u{304}' | '\u{305}' | '\u{af}')
}

/// Linear forms in letters in the spelling of the crate, read from the spellings of print and
/// typesetting (`docs/conventions.md`, "Text form of operations", "Text form of changes of
/// coordinates"): white space dropped, a minus sign or hyphen as `-`, an overbar over one of the
/// letters of `letters` (`x̄`, `c̄`, a mark after the letter, or a letter with a macron, `ā`, `ȳ`
/// and `ū`) as a minus sign before its term. `None` where white space stands between a digit and a
/// digit or a letter, which it would join into one number or one term (`1 2`, `1 y`), beside a
/// decimal point (`0. 5`), or before an overbar, which would mark the character before the space;
/// and where an overbar stands where it negates no term. It takes time linear in the length of the
/// text: a run of white space is passed once.
pub(crate) fn normalised(text: &str, letters: &[&str]) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        if c.is_whitespace() {
            // The run of white space, passed once, and the character after it.
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            let before = out.chars().last();
            let after = chars.get(i);
            let joins = before.is_some_and(|b| b.is_ascii_digit())
                && after.is_some_and(char::is_ascii_alphanumeric);
            let point = before == Some('.') || after == Some(&'.');
            if joins || point || after.is_some_and(|&a| is_overbar_after(a)) {
                return None;
            }
        } else if is_minus(c) {
            out.push('-');
        } else if is_overbar_after(c) {
            negate_last_term(&mut out, letters)?;
        } else if let Some(letter) = match c {
            // The letters with a macron, canonically equivalent to the letter followed by the
            // combining macron U+0304; only those of the reader, so that another one stays the
            // character it is and is refused as the reader refuses it.
            '\u{101}' => Some('a'),
            '\u{233}' => Some('y'),
            '\u{16b}' => Some('u'),
            _ => None,
        }
        .filter(|&l| letters.iter().any(|ls| ls.contains(l)))
        {
            out.push(letter);
            negate_last_term(&mut out, letters)?;
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// An overbar over the term that ends `out`, a letter of `letters` with its coefficient: the term
/// negated, `-` put before it where it has no sign, a `+` before it turned into `-`. `None` where
/// the overbar stands over no such term or over a term with a minus sign.
fn negate_last_term(out: &mut String, letters: &[&str]) -> Option<()> {
    let letter = out
        .chars()
        .last()
        .filter(|&c| letters.iter().any(|l| l.contains(c)))?;
    let coefficient = &out[..out.len() - letter.len_utf8()];
    let start = coefficient
        .trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '/' | '.'))
        .len();
    match out[..start].chars().last() {
        None | Some(',' | '[' | '(') => out.insert(start, '-'),
        Some('+') => out.replace_range(start - 1..start, "-"),
        Some(_) => return None,
    }
    Some(())
}

/// Where [`spell`] writes an overbar.
#[derive(Clone, Copy)]
enum Overbar {
    /// As `-` before its digit, the spelling of the crate.
    Before,
    /// As a combining overline after its digit, the spelling of print, in which Shubnikov symbols
    /// are written.
    After,
}

/// The plain character of a Unicode subscript.
fn subscript(c: char) -> Option<char> {
    match c {
        '\u{2080}'..='\u{2089}' => char::from_digit(u32::from(c) - 0x2080, 10),
        '\u{2090}' => Some('a'),
        '\u{2095}' => Some('h'),
        '\u{1d65}' => Some('v'),
        '\u{1d62}' => Some('i'),
        '\u{209b}' => Some('s'),
        _ => None,
    }
}

/// Whether a subscript that begins with `first` after `before` is read as plain characters: a
/// digit or an overbar after the upper-case letter of a Schoenflies symbol (`C_3`, `C_{\bar{3}}`),
/// a letter after a letter or a digit (`O_h`, `C3_v`, `p_a2mg`). A subscript digit after a digit
/// is the screw axis of a space group (`4_2`), and nothing else is a subscript of print.
fn reads_as_subscript(before: Option<char>, first: Option<char>) -> bool {
    match (before, first) {
        (Some(b), Some(f)) if f.is_ascii_digit() || f == '-' => b.is_ascii_uppercase(),
        (Some(b), Some(f)) if f.is_ascii_alphabetic() => b.is_ascii_alphanumeric(),
        _ => false,
    }
}

/// Whether `c` is a centred dot of Shubnikov's notation: U+00B7, the Greek ano teleia
/// canonically equivalent to it, and the dot and bullet operators of typesetting.
fn is_centred_dot(c: char) -> bool {
    matches!(c, '\u{b7}' | '\u{387}' | '\u{22c5}' | '\u{2219}')
}

/// A symbol read as [`compact`] reads it, with the overbar written where `overbar` says.
fn spell(text: &str, overbar: Overbar) -> String {
    let chars: Vec<char> = text.chars().collect();
    // The next character after each position that is not white space, found once.
    let mut next_shown = vec![chars.len(); chars.len() + 1];
    for i in (0..chars.len()).rev() {
        next_shown[i] = if chars[i].is_whitespace() {
            next_shown[i + 1]
        } else {
            i
        };
    }
    // First the overbars, primes, minus signs, Unicode subscripts and spaces.
    let mut spelled: Vec<char> = Vec::with_capacity(chars.len());
    let barred = |spelled: &mut Vec<char>, digit: char| match overbar {
        Overbar::Before => spelled.extend(['-', digit]),
        Overbar::After => spelled.extend([digit, '\u{305}']),
    };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // An overbar after its digit.
        let after = next_shown[i + 1];
        if c.is_ascii_digit() && chars.get(after).is_some_and(|&a| is_overbar_after(a)) {
            barred(&mut spelled, c);
            i = after + 1;
            continue;
        }
        // An overbar in LaTeX before its digit: `\bar{3}`, `\bar 3`, `\overline{3}`.
        if let Some((digit, used)) = bar_word(&chars[i..]) {
            barred(&mut spelled, digit);
            i += used;
            continue;
        }
        match c {
            '\u{2032}' | '\u{2019}' | '\u{2b9}' | '\u{374}' => spelled.push('\''),
            c if is_minus(c) => spelled.push('-'),
            c if c.is_whitespace() => {}
            c => match subscript(c) {
                Some(plain) if reads_as_subscript(spelled.last().copied(), Some(plain)) => {
                    spelled.push(plain);
                }
                _ => spelled.push(c),
            },
        }
        i += 1;
    }
    // Then the LaTeX subscripts where print writes one: `_{3v}` is `3v` where the braces hold no
    // brace, `_3` is `3`; any other `_` is kept (`4_2`). The next brace after each position, found
    // once, keeps this linear in the length.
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
                let braced = spelled.get(i + 1) == Some(&'{');
                let first = spelled.get(i + 1 + usize::from(braced)).copied();
                let end = next_brace
                    .get(i + 2)
                    .copied()
                    .flatten()
                    .filter(|&e| spelled[e] == '}');
                if !reads_as_subscript(out.chars().last(), first) || (braced && end.is_none()) {
                    out.push('_');
                } else if let (true, Some(end)) = (braced, end) {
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

/// A symbol in the spelling of print with its combining marks in canonical order and the centred
/// dot as U+00B7, the spelling in which the catalogue writes Shubnikov symbols.
fn shubnikov_spelling(text: &str) -> String {
    spell(text, Overbar::After)
        .chars()
        .map(|c| match c {
            '\u{304}' | '\u{af}' => '\u{305}',
            c if is_centred_dot(c) => '\u{b7}',
            c => c,
        })
        .collect::<String>()
        .replace("\u{305}\u{332}", "\u{332}\u{305}")
}

/// Whether `chars` starts with `word`.
fn starts_with(chars: &[char], word: &str) -> bool {
    chars.len() >= word.len() && chars.iter().zip(word.chars()).all(|(&a, b)| a == b)
}

/// An overbar written in LaTeX at the start of `chars`, the command with its backslash: the digit
/// it marks and the characters it takes.
fn bar_word(chars: &[char]) -> Option<(char, usize)> {
    if chars.first() != Some(&'\\') {
        return None;
    }
    let mut i = 1;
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

/// What a family gives the reading of the symbols of its groups, beside the symbols it writes:
/// implemented by the families of the catalogue (the module `symbols` of each family).
pub(crate) trait ReadingFamily: SymbolFamily + Choices + fmt::Display {
    /// What a symbol of the family is, for the message of an error: written for the family, no list
    /// of its keys built from them ([`one_of`](crate::error::one_of)), since a group is read by more
    /// than its key, and the text says how such a symbol is made or which other one names a group
    /// (`m`, which is also written `-1`).
    const EXPECTED: &'static str;

    /// The names in common use for a group that are not, or no longer, its symbols in ITC, by
    /// group, read as its standard setting and never written (GUIDE.md §2).
    const COMMON_NAMES: &'static [(Self, &'static [&'static str])] = &[];

    /// The index of the family, built once by [`Index::new`].
    fn index() -> &'static Index<Self>;

    /// Another printed spelling of a key, as the key, where the family has one.
    fn key_spelling(_compact: &str) -> Option<String> {
        None
    }

    /// Symbols that name a group but no setting, in every spelling read (the Schoenflies symbols).
    fn group_names(_group: Self) -> Vec<String> {
        Vec::new()
    }

    /// The Shubnikov symbol of a group, which is written but not read, where the family has one.
    fn shubnikov_of(_group: Self) -> Option<&'static str> {
        None
    }
}

/// The symbols of a family of groups, indexed once: every short, full (without spaces) and rule
/// symbol of a setting, every key and name in common use with the settings it names, the
/// symbols that name a group only, and the Shubnikov symbols with their groups.
pub(crate) struct Index<K> {
    settings: HashMap<String, Vec<(K, usize)>>,
    keys: HashMap<String, K>,
    groups: HashMap<String, Vec<K>>,
    shubnikov: HashMap<String, K>,
}

impl<K: ReadingFamily> Index<K> {
    /// The index of every group of the family.
    pub(crate) fn new() -> Self {
        let mut index = Self {
            settings: HashMap::new(),
            keys: HashMap::new(),
            groups: HashMap::new(),
            shubnikov: HashMap::new(),
        };
        for &g in K::ALL {
            let key = g.to_string();
            for (i, s) in K::symbols(g).settings.iter().enumerate() {
                let mut names: Vec<String> = [&s.short, &s.full, &s.rule]
                    .iter()
                    .map(|x| x.replace(' ', ""))
                    .collect();
                if i == 0 {
                    names.push(key.clone());
                    let common = K::COMMON_NAMES.iter().filter(|(h, _)| *h == g);
                    names.extend(
                        common
                            .flat_map(|(_, names)| *names)
                            .map(ToString::to_string),
                    );
                }
                names.sort();
                names.dedup();
                for name in names {
                    index.settings.entry(name).or_default().push((g, i + 1));
                }
            }
            index.keys.insert(key, g);
            let mut names = K::group_names(g);
            names.sort();
            names.dedup();
            for name in names {
                index.groups.entry(name).or_default().push(g);
            }
            if let Some(name) = K::shubnikov_of(g) {
                index.shubnikov.insert(name.to_string(), g);
            }
        }
        index
    }

    /// The settings `compact` names, by group: every setting it is a symbol of; a printed spelling
    /// of a key names what the key names, the standard setting of that group and every setting
    /// whose symbol the key is.
    fn named(&self, compact: &str) -> Vec<(K, Vec<usize>)> {
        let mut found: Vec<(K, Vec<usize>)> = Vec::new();
        let spelled = K::key_spelling(compact).filter(|k| self.keys.contains_key(k));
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

/// What a symbol names in a family.
enum Found<K> {
    /// The symbol of one or more settings of a group, by their indices.
    Settings(K, Vec<usize>),
    /// A symbol that names a group but no setting.
    Group(K),
}

impl<K: Copy> Found<K> {
    fn group(&self) -> K {
        match *self {
            Self::Settings(g, _) | Self::Group(g) => g,
        }
    }
}

/// The group a symbol names in a family, or none; an error where it names several, or where it is
/// a Shubnikov symbol of a family that has them.
fn find<K: ReadingFamily>(text: &str, index: &Index<K>) -> Result<Option<Found<K>>> {
    let target = compact(text);
    if index.shubnikov.is_empty() {
        return find_in(text, &target, index);
    }
    // Shubnikov's notation is written but not read: its overbar is a rotoreflection, so a symbol
    // of it is refused rather than read as something else (`6̅` is -3 there and -6 here, `3/4` is
    // 432 there and nothing here), unless it names the same group in both (`4̅`). A symbol with a
    // character that only Shubnikov writes is never read.
    let only_shubnikov = text
        .chars()
        .any(|c| matches!(c, '\u{332}' | ':') || is_centred_dot(c));
    let reading = if only_shubnikov {
        None
    } else {
        find_in(text, &target, index)
            .ok()
            .flatten()
            .map(|f| f.group())
    };
    match index.shubnikov.get(&shubnikov_spelling(text)) {
        Some(&written) if reading != Some(written) => {
            let expected = match reading {
                Some(r) => format!(
                    "a symbol of one group: it is {written} in Shubnikov's notation and {r} in \
                     Hermann–Mauguin's; write the symbol {written} or {r}"
                ),
                None => format!(
                    "a Hermann–Mauguin symbol: it is {written} in Shubnikov's notation, which is \
                     written but not read; write the symbol {written}"
                ),
            };
            return Err(Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: Cow::Owned(expected),
            });
        }
        None if only_shubnikov => {
            return Err(Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: Cow::Owned(format!(
                    "a Hermann–Mauguin symbol: an underline, a colon and a middle dot belong to \
                     Shubnikov's notation, which is written but not read; write {} in \
                     Hermann–Mauguin's",
                    K::EXPECTED
                )),
            });
        }
        _ => {}
    }
    find_in(text, &target, index)
}

fn find_in<K: ReadingFamily>(
    text: &str,
    target: &str,
    index: &Index<K>,
) -> Result<Option<Found<K>>> {
    let mut found: Vec<Found<K>> = index
        .named(target)
        .into_iter()
        .map(|(g, named)| Found::Settings(g, named))
        .collect();
    if found.is_empty() {
        found = index
            .groups
            .get(target)
            .into_iter()
            .flatten()
            .map(|&g| Found::Group(g))
            .collect();
    }
    match found.len() {
        0 => Ok(None),
        1 => Ok(found.pop()),
        _ => Err(Error::Ambiguous {
            operation: OPERATION,
            input: text.to_string(),
            candidates: found.iter().map(|f| f.group().to_string()).collect(),
        }),
    }
}

fn not_found(text: &str, expected: &'static str) -> Error {
    Error::Parse {
        operation: OPERATION,
        input: text.to_string(),
        expected: expected.into(),
    }
}

/// The operation of an error of reading a symbol, which the public method that reads it names
/// after itself.
const OPERATION: &str = "reading of a symbol";

const NO_SETTING: &str = "the symbol of a setting: a Schoenflies symbol names a group but none of \
                          its settings; write the Hermann–Mauguin symbol of the setting";

/// The indices of the settings of `group` that a symbol names, each setting whose symbol it is.
///
/// # Errors
///
/// [`Error::Parse`] for a symbol of no setting, a symbol that names a group only, a symbol of a
/// setting of another group, or a Shubnikov symbol that does not read as the same group in
/// Hermann–Mauguin; [`Error::Ambiguous`] for a symbol of settings of several groups, which no
/// symbol of the crate is.
pub(crate) fn settings_named<K: ReadingFamily>(text: &str, group: K) -> Result<Vec<usize>> {
    match find(text, K::index())? {
        Some(Found::Settings(g, named)) if g == group => Ok(named),
        Some(Found::Settings(..)) => Err(Error::Parse {
            operation: OPERATION,
            input: text.to_string(),
            expected: format!("the symbol of a setting of {group}").into(),
        }),
        Some(Found::Group(_)) => Err(not_found(text, NO_SETTING)),
        None => Err(not_found(text, K::EXPECTED)),
    }
}

/// The group a symbol names in its family: the group of every symbol of a setting, and of every
/// symbol that names a group only.
///
/// # Errors
///
/// [`Error::Parse`] for a symbol of no group of the family, or a Shubnikov symbol that does not
/// read as the same group in Hermann–Mauguin; [`Error::Ambiguous`] for a symbol of several groups,
/// which no symbol of the crate is.
pub(crate) fn read_group<K: ReadingFamily>(text: &str) -> Result<K> {
    match find(text, K::index())? {
        Some(found) => Ok(found.group()),
        None => Err(not_found(text, K::EXPECTED)),
    }
}

/// The setting a text names in its family: a symbol, followed after a comma by a qualifier where
/// the family has them (`3 2, rhombohedral axes`). Of the settings the symbol names, the only one
/// that meets the qualifier, or the standard setting where several do.
fn read_setting<K: ReadingFamily>(text: &str) -> Result<Setting<K>> {
    let (symbol, choice) = match text.split_once(',') {
        None => (text, K::Choice::default()),
        Some((symbol, qualifier)) => (
            symbol,
            K::Choice::read(qualifier).ok_or_else(|| Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: if K::Choice::qualified().next().is_some() {
                    crate::error::one_of(
                        "a symbol, and after a comma a qualifier of the family",
                        K::Choice::qualified().filter_map(Choice::qualifier),
                    )
                    .into()
                } else {
                    "the symbol of a setting without a qualifier: the family has none".into()
                },
            })?,
        ),
    };
    // An error of the symbol names the whole text the caller passed.
    let found = find(symbol, K::index()).map_err(|e| match e {
        Error::Parse {
            operation,
            expected,
            ..
        } => Error::Parse {
            operation,
            input: text.to_string(),
            expected,
        },
        Error::Ambiguous {
            operation,
            candidates,
            ..
        } => Error::Ambiguous {
            operation,
            input: text.to_string(),
            candidates,
        },
        e => e,
    })?;
    match found {
        Some(Found::Settings(g, named)) => chosen(g, text, &named, choice),
        Some(Found::Group(_)) => Err(not_found(text, NO_SETTING)),
        None => Err(not_found(text, K::EXPECTED)),
    }
}

/// The text of a setting: its full symbol, followed after a comma by the qualifier of its choice
/// where the full symbol alone names another setting.
fn setting_text<K: ReadingFamily>(setting: Setting<K>) -> String {
    let full = setting.full_symbol();
    match K::Choice::of(setting).qualifier() {
        Some(qualifier) if read_setting::<K>(full) != Ok(setting) => format!("{full}, {qualifier}"),
        _ => full.to_string(),
    }
}

pub(crate) mod family {
    use super::{ReadingFamily, read_setting, setting_text};
    use crate::catalogue::{CatalogueKey, Setting};
    use crate::error::Result;

    /// The families whose Hermann–Mauguin symbols are read: every family of the catalogue (the
    /// crystal classes, the magnetic point groups, the plane point groups, the plane groups, the
    /// frieze groups, and the point groups and line groups of one dimension).
    pub trait ReadsSymbols: CatalogueKey {
        /// The setting a symbol names.
        ///
        /// # Errors
        ///
        /// As [`FromStr`](std::str::FromStr) for a setting.
        fn setting_from_str(text: &str) -> Result<Setting<Self>>;

        /// The text of a setting.
        fn setting_text(setting: Setting<Self>) -> String;
    }

    impl<K: ReadingFamily> ReadsSymbols for K {
        fn setting_from_str(text: &str) -> Result<Setting<Self>> {
            read_setting(text)
        }

        fn setting_text(setting: Setting<Self>) -> String {
            setting_text(setting)
        }
    }
}

impl<K: family::ReadsSymbols> FromStr for Setting<K> {
    type Err = Error;

    /// Reads the text of a setting of a crystal class, a magnetic point group, a plane point
    /// group, a plane group, a frieze group, a point group or a line group of one dimension: its
    /// short or full symbol, with or without spaces, its short symbol by the rule (`32'1` for the
    /// standard setting of `32'`), or the key of the group for the standard setting (`312`,
    /// `1 1 2`, `32`; `3m1`, `31m`, `3m`; `p 1 m 1`, `pm`; `p2mg`), in the spellings the key reads
    /// (`m3m`, `m'-3`, `21'/m`, `pa2mg`) and by the names in common use that it reads (`pmg`, `p2`
    /// for `p211`); for a crystal class and a magnetic point group
    /// followed after a comma by a qualifier, `hexagonal axes`, `rhombohedral axes` or
    /// `unique axis` with `a`, `b` or `c`, its words separated by any white space, in any case
    /// (`docs/conventions.md`, "Settings"). Of the settings the symbol names, the text gives the
    /// only one that meets the qualifier, or the standard setting where several do: `32` gives the
    /// standard setting, also the symbol of the setting of a crystal class with rhombohedral axes,
    /// which `32, rhombohedral axes` gives. It reads what [`Display`](fmt::Display) writes back as
    /// the same setting.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for a symbol of no setting, a Schoenflies symbol, a Shubnikov symbol that
    /// does not read as the same group in Hermann–Mauguin, a qualifier the family does not read, or
    /// one no setting the symbol names meets; [`Error::Ambiguous`] for a symbol of several
    /// settings without the standard setting.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Setting::from_str", || K::setting_from_str(text))
    }
}

impl<K: family::ReadsSymbols> fmt::Display for Setting<K> {
    /// The full symbol of the setting, followed after a comma by a qualifier exactly where the
    /// full symbol alone names another setting (`3 2, rhombohedral axes`, since `3 2` names the
    /// standard setting `3 2 1`): the text that [`FromStr`] reads back as the same setting
    /// (`docs/conventions.md`, "Settings").
    ///
    /// ```
    /// use symcrys::Setting;
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let settings = CrystalClass::_32.settings();
    /// let texts: Vec<String> = settings.iter().map(ToString::to_string).collect();
    /// assert_eq!(texts, ["3 2 1", "3 1 2", "3 2, rhombohedral axes"]);
    /// assert_eq!(texts[2].parse::<Setting<CrystalClass>>()?, settings[2]);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&K::setting_text(*self))
    }
}

#[cfg(test)]
mod tests;

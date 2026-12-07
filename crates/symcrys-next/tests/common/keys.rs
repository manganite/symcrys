//! The keys of the point-group catalogues read from the symbols symcrys and ITC write: a key's name
//! follows from its short Hermann–Mauguin symbol by the naming rule of the keys.

use symcrys_next::CatalogueKey;
use symcrys_next::crystal_classes::CrystalClass;
use symcrys_next::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::plane_point_groups::PlanePointGroup;

/// The name of the key of a short Hermann–Mauguin symbol: an overbar is `Bar`, `/` is `Over`, a
/// prime is `P`, a name that would begin with a digit begins with `_`, and a letter is upper case
/// where it is the first letter of the symbol or the first letter after `Bar`, `Over` or `P`.
pub fn key_name(symbol: &str) -> String {
    let mut name = String::new();
    let mut upper = true;
    for c in symbol.chars() {
        match c {
            '-' => {
                name.push_str("Bar");
                upper = true;
            }
            '/' => {
                name.push_str("Over");
                upper = true;
            }
            '\'' => {
                name.push('P');
                upper = true;
            }
            'a'..='z' => {
                name.push(if upper { c.to_ascii_uppercase() } else { c });
                upper = false;
            }
            '0'..='9' => name.push(c),
            _ => panic!("a short symbol of digits, letters, -, / and ': {symbol}"),
        }
    }
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert(0, '_');
    }
    name
}

/// Whether a text is written as a short symbol: digits, `m`, `-`, `/` and `'`.
fn is_symbol(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| matches!(c, '0'..='9' | 'm' | '-' | '/' | '\''))
}

/// The crystal class of a key, or `None` for a text that is no key of a class.
pub fn class(symbol: &str) -> Option<CrystalClass> {
    if !is_symbol(symbol) {
        return None;
    }
    let name = key_name(symbol);
    CrystalClass::ALL
        .iter()
        .copied()
        .find(|c| format!("{c:?}") == name)
}

/// The magnetic point group of a key as ITC Vol. D writes it, a grey group as its class followed
/// by `1'`, or `None` for a symbol that is no key.
pub fn find_group(symbol: &str) -> Option<MagneticPointGroup> {
    if let Some(c) = class(symbol) {
        return Some(MagneticPointGroup::White(c));
    }
    if let Some(c) = symbol.strip_suffix("1'").and_then(class) {
        return Some(MagneticPointGroup::Grey(c));
    }
    if !is_symbol(symbol) {
        return None;
    }
    let name = key_name(symbol);
    BlackWhitePointGroup::ALL
        .iter()
        .copied()
        .find(|g| format!("{g:?}") == name)
        .map(MagneticPointGroup::BlackWhite)
}

/// The magnetic point group of a key, which must be one.
pub fn group(symbol: &str) -> MagneticPointGroup {
    find_group(symbol).unwrap_or_else(|| panic!("no group {symbol}"))
}

/// The key of a family whose `Debug` name the naming rule gives for `symbol`, or `None`.
fn named<K: CatalogueKey>(symbol: &str) -> Option<K> {
    let name = key_name(symbol);
    K::ALL.iter().copied().find(|k| format!("{k:?}") == name)
}

/// The plane group of a short symbol (`p2mg`), or `None` for a text that is no key of one: a
/// symbol of a plane group begins with its lattice letter, `p` or `c`.
pub fn plane_group(symbol: &str) -> Option<PlaneGroup> {
    let valid = symbol.starts_with(['p', 'c'])
        && symbol
            .chars()
            .all(|c| matches!(c, '0'..='9' | 'p' | 'c' | 'm' | 'g'));
    valid.then(|| named(symbol)).flatten()
}

/// The plane point group of a key (`2mm`), or `None` for a text that is no key of one.
pub fn plane_point_group(symbol: &str) -> Option<PlanePointGroup> {
    let valid = !symbol.is_empty() && symbol.chars().all(|c| matches!(c, '0'..='9' | 'm'));
    valid.then(|| named(symbol)).flatten()
}

/// The short symbols of the classes as symcrys writes their keys, in the order of
/// [`CrystalClass::ALL`].
const CLASS_SYMBOLS: [&str; 32] = [
    "1", "-1", "2", "m", "2/m", "222", "mm2", "mmm", "4", "-4", "4/m", "422", "4mm", "-42m",
    "4/mmm", "3", "-3", "32", "3m", "-3m", "6", "-6", "6/m", "622", "6mm", "-6m2", "6/mmm", "23",
    "m-3", "432", "-43m", "m-3m",
];

/// The key of a class as symcrys writes it: a table, whose entries the naming rule must map back
/// to the class.
pub fn class_symbol(c: CrystalClass) -> &'static str {
    let s = CLASS_SYMBOLS[c.ordinal()];
    assert_eq!(class(s), Some(c), "the naming rule gives {c:?} for {s}");
    s
}

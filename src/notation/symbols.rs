//! The Hermann–Mauguin symbols of the groups of every family, written from their operations by one
//! algorithm in every dimension (ITA 2016 § 2.1.3.4, pp. 151–152, and Chapter 3.2).
//!
//! A full symbol is a sequence of positions: the lattice letter of a group with translations; in
//! the plane and on the frieze the rotation point, the highest order of a rotation, where the
//! coordinate system has one ([`SymmetryDirections::ROTATION_POINT`]); then one entry per set of
//! symmetry directions of the setting (ITA 2016 Table 2.1.3.1, p. 151), read along its printed
//! representative. A symbol without a position is that of the origin, `1` or `-1`. Which
//! `1`s a symbol leaves out, which `n/m` its short symbol writes `m` and whether that one leaves
//! out its `1`s are the print conventions of each dimension and crystal system ([`Conventions`]),
//! data of the families.

use crate::analysis::classification::classify;
use crate::analysis::descriptions::DescriptionFamily;
use crate::analysis::elements::{Element, direction, elements};
use crate::basis::Uvw;
use crate::catalogue::{Cache, CatalogueKey, PointGroupKey, Setting, SymmetryDirections, sealed};
use crate::group::PointGroupMap;
use crate::group::translations::TranslationLattice;
use crate::math::{Matrix, Vector};
use crate::op::{AffineOp, PointOp, SymOp, TimeReversal};

/// The operations of the catalogue have small entries and translations.
const DATA: &str = "an operation of the catalogue has small entries and translations";

/// Which positions `1` a full symbol leaves out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OmittedOnes {
    /// None: the monoclinic symbols, which name the unique axis by its position (`1 2 1`), and the
    /// symbols of the oblique and rectangular systems of the plane (`p 1 m 1`).
    None,
    /// A last `1`: the cubic symbols (`2 3`).
    Last,
    /// The positions after the first where all are `1` (`4`, `-3`, `6/m`; `p4`, `p3`).
    AfterFirst,
    /// The positions after the first where every position is `1`: the frieze group `p1`.
    All,
}

/// The print conventions of the Hermann–Mauguin symbols of a crystal system of a dimension:
/// convention data of the families (ITA 2016 § 2.1.3.4, pp. 151–152).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Conventions {
    /// Which positions `1` the full symbol leaves out.
    pub(crate) omitted: OmittedOnes,
    /// The orders n of the entries `n/m` that the short symbol writes `m`: 2 (and 4 in the cubic
    /// system), none in the monoclinic system.
    pub(crate) short_mirrors: &'static [u8],
    /// Whether the short symbol leaves out its `1`s: the monoclinic system and the rectangular
    /// system of the plane.
    pub(crate) short_without_ones: bool,
}

/// The symbols of one setting: short and full symbol, the short symbol by the rule, which the
/// standard setting of a grey or black-and-white group replaces by its key (`32'1` for `32'`), and,
/// for a point group, the entry of its symbol along each set of symmetry directions, the `1`s that
/// fix the orientation included, none where the symbol leaves it out (`entries`); a group with
/// translations has no entries.
pub(crate) struct SettingSymbols {
    pub(crate) short: Box<str>,
    pub(crate) full: Box<str>,
    pub(crate) rule: Box<str>,
    pub(crate) entries: Box<[Option<Box<str>>]>,
}

/// The entries of the positions of a symbol along the sets of symmetry directions of the
/// coordinate system `system`: after its rotation point where it has one, none where the symbol
/// leaves them out (the positions a symbol keeps are the first ones).
pub(crate) fn entries<C: SymmetryDirections<N>, const N: usize>(
    positions: &[String],
    system: C,
) -> Box<[Option<Box<str>>]> {
    let offset = usize::from(C::ROTATION_POINT);
    (0..system.symmetry_directions().len())
        .map(|i| positions.get(i + offset).map(|p| p.as_str().into()))
        .collect()
}

/// The symbols of a group: those of each setting, in the order of the settings, and its key.
pub(crate) struct Symbols {
    pub(crate) settings: Box<[SettingSymbols]>,
    pub(crate) key: Box<str>,
}

/// What a family gives the Hermann–Mauguin symbols of its groups: implemented by the families of
/// the catalogue (the module `symbols` of each family in the catalogue).
pub(crate) trait SymbolFamily: CatalogueKey + sealed::Operations {
    /// The cache of the symbols of the groups of the family.
    fn cache() -> &'static Cache<Self, Symbols>;

    /// The symbols of a group, computed by the functions of this module with the conventions of
    /// the family.
    fn compute(key: Self) -> Symbols;

    /// The symbols of a group, computed once.
    fn symbols(key: Self) -> &'static Symbols {
        Self::cache().get(key, Self::compute)
    }
}

pub(crate) mod family {
    use super::SymbolFamily;
    use crate::catalogue::{CatalogueKey, Setting};

    /// The families whose groups have Hermann–Mauguin symbols: every family of the catalogue.
    pub trait HermannMauguin: CatalogueKey {
        /// The short symbol of a setting.
        fn symbol_of(setting: Setting<Self>) -> &'static str;
        /// The full symbol of a setting.
        fn full_symbol_of(setting: Setting<Self>) -> &'static str;
    }

    impl<K: SymbolFamily> HermannMauguin for K {
        fn symbol_of(setting: Setting<Self>) -> &'static str {
            &K::symbols(setting.key()).settings[setting.number() - 1].short
        }

        fn full_symbol_of(setting: Setting<Self>) -> &'static str {
            &K::symbols(setting.key()).settings[setting.number() - 1].full
        }
    }
}

impl<K: family::HermannMauguin> Setting<K> {
    /// The short Hermann–Mauguin symbol of the setting, as ITA prints it in the headlines (ITA
    /// 2016 § 2.1.3.4, pp. 151–152): the full symbol without spaces, its `n/m` written `m` for
    /// n = 2 (in the cubic system also 4) except in the monoclinic system, which keeps `2/m`, and,
    /// in the monoclinic system and the rectangular system of the plane, its `1`s left out, as
    /// "symmetry axes are suppressed as much as possible".
    ///
    /// - **A crystal class** keeps the `1` that fixes the orientation (`321`, `31m`, `-3m1`; `32`
    ///   with rhombohedral axes) and a monoclinic one its `2/m` (`2/m`, `m`), as the headlines of
    ///   ITA 2016 Table 3.2.3.2 (pp. 745–769) write it.
    /// - **A magnetic point group:** that of the setting of the class for a white group; for a
    ///   black-and-white group each element with a prime where the operation it names is combined
    ///   with time reversal (ITC Vol. D § 1.5.2.1, p. 111: `4'/mmm'`); for a grey group followed by
    ///   `1'` (`3121'`). The standard setting of a grey or black-and-white group has its key, without the `1`
    ///   that fixes the orientation (`321'`, `32'`); the other settings keep it (`31m'`). The
    ///   standard setting of a trigonal grey or black-and-white group and its setting with
    ///   rhombohedral axes therefore have the same short symbol (`32'`); a white group writes `321`
    ///   and `32`.
    /// - **A plane point group:** the short symbol of the symmorphic plane group of the setting
    ///   without its lattice letter (`3m1`, `31m`, `2mm`, `m`), as the headlines of ITA 2016 Table
    ///   3.2.3.1 (pp. 742–744) write it. The setting of `m` with the reflection x, −y, which the
    ///   table does not print, keeps its `1`s so as not to be read as `m`: `11m`, the symbol of the
    ///   frieze group `p11m` without its lattice letter (ITC Vol. E, 2nd ed. (2010), p. 35).
    /// - **A plane group:** the key (`pm` for `p1m1`, `p2mg`), as ITA 2016 Chapter 2.2
    ///   (pp. 176–192) prints it in the headlines.
    /// - **A frieze group:** the symbol ITC Vol. E prints in the setting (ab), its script lattice
    ///   letter written `p` (`p11g`, `p2mg`; Table 1.2.17.1, p. 22): one entry for each of the
    ///   directions \[10\] and \[01\], and `p1` for the group without symmetry.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// assert_eq!(CrystalClass::Bar3M.standard_setting().symbol(), "-3m1");
    /// assert_eq!(PlaneGroup::Pm.standard_setting().symbol(), "pm");
    /// assert_eq!(FriezeGroup::P2mg.standard_setting().symbol(), "p2mg");
    /// assert_eq!(FriezeGroup::P1.standard_setting().symbol(), "p1");
    /// ```
    #[must_use]
    pub fn symbol(self) -> &'static str {
        K::symbol_of(self)
    }

    /// The full Hermann–Mauguin symbol of the setting, its positions separated by single spaces
    /// (ITA 2016 § 2.1.3.4, pp. 151–152): the lattice letter of a group with translations; in the
    /// plane the highest order of a rotation; then one entry per set of symmetry directions of
    /// ITA 2016 Table 2.1.3.1 (p. 151), `1` for a set without symmetry.
    ///
    /// - **A crystal class or a magnetic point group:** an entry is `n/m` for an even axis n with a mirror normal to it, `-6`
    ///   for a threefold axis with a mirror normal to it, otherwise `m`, `-3`, `-4`, `n` or `1`
    ///   (`-3 2/m 1`, `1 2 1`, `4/m -3 2/m`); a symbol whose further entries are all `1` is its
    ///   first (`4`, `-3`, `6/m`), except in the monoclinic system, and a cubic symbol leaves out a
    ///   last `1` (`2 3`). A magnetic point group writes each element with a prime where the
    ///   operation it names is combined with time reversal (`4'/m 2/m 2'/m'`), a grey group
    ///   followed by ` 1'` (`3 2 1 1'`).
    /// - **A group with translations:** an entry is `m` where a mirror line is normal to one of
    ///   the directions of its set, else `g` where a glide line is, else `1` (`p 1 m 1`,
    ///   `p 2 m g`, `p 3 1 m`); in the square and hexagonal systems a symbol whose entries after
    ///   the rotation are all `1` is its letter and rotation (`p 4`, `p 3`).
    /// - **A plane point group or a frieze group**, of which ITC prints one symbol only: that
    ///   symbol with its positions separated by single spaces (`3 m 1`, `2 m m`, `m`, `1 1 m`;
    ///   `p 2 m g`, `p 1`).
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// assert_eq!(CrystalClass::Bar3M.standard_setting().full_symbol(), "-3 2/m 1");
    /// assert_eq!(PlaneGroup::Pm.standard_setting().full_symbol(), "p 1 m 1");
    /// assert_eq!(FriezeGroup::P2mg.standard_setting().full_symbol(), "p 2 m g");
    /// ```
    #[must_use]
    pub fn full_symbol(self) -> &'static str {
        K::full_symbol_of(self)
    }
}

/// The entry of one position of the full symbol of a point group: the elements along
/// `direction`, each with a prime where it is combined with time reversal. `n/m` for an even
/// rotation n with a mirror normal to it, `-6` for a threefold one with a mirror, otherwise `m`,
/// `-3`, `-4`, `n` or `1`.
pub(crate) fn position<const N: usize>(elements: &[Element<N>], direction: [i64; N]) -> String {
    let along = |proper: bool| {
        elements
            .iter()
            .filter(move |e| e.proper() == proper && e.axis() == Some(direction))
            .map(Element::order)
    };
    let rotation = along(true).max().unwrap_or(1);
    let rotoinversion = along(false).filter(|&n| n >= 3).max();
    let mirror = along(false).any(|n| n == 2);
    let r = |proper, n| prime(reversed(elements, direction, proper, n));
    match (rotation, rotoinversion, mirror) {
        (n, _, true) if n % 2 == 0 => format!("{n}{}/m{}", r(true, n), r(false, 2)),
        (3, _, true) => format!("-6{}", r(false, 6)),
        (_, _, true) => format!("m{}", r(false, 2)),
        (_, Some(n @ (3 | 4)), false) => format!("-{n}{}", r(false, n)),
        (1, _, false) => "1".to_string(),
        (n, _, false) => format!("{n}{}", r(true, n)),
    }
}

fn prime(reversed: bool) -> &'static str {
    if reversed { "'" } else { "" }
}

/// The time reversal of the element of a kind along `direction`.
fn reversed<const N: usize>(
    elements: &[Element<N>],
    direction: [i64; N],
    proper: bool,
    order: u8,
) -> bool {
    elements
        .iter()
        .find(|e| e.proper() == proper && e.order() == order && e.axis() == Some(direction))
        .expect("the element a symbol names is in the group")
        .reversed
}

/// The entry of the origin, the symbol of a group without another position: `-1` where the
/// inversion is an element (with its prime), `1` otherwise.
pub(crate) fn origin<const N: usize>(elements: &[Element<N>]) -> String {
    elements
        .iter()
        .find(|e| !e.proper() && e.order() == 1)
        .map_or("1".to_string(), |e| format!("-1{}", prime(e.reversed)))
}

/// The highest order of a rotation among the linear parts, 1 if there is none.
fn highest_rotation<'a, const N: usize>(linear: impl Iterator<Item = &'a Matrix<i64, N>>) -> u8 {
    linear
        .filter(|w| w.det() == Ok(1))
        .map(|w| classify(w).expect(DATA).n)
        .max()
        .unwrap_or(1)
}

/// The positions of the full symbol: the rotation point where the conventions have one, then
/// `entries`; `origin` where there is no position; the `1`s the conventions leave out, left out.
fn assembled(
    rotation: Option<String>,
    entries: Vec<String>,
    origin: impl FnOnce() -> String,
    omitted: OmittedOnes,
) -> Vec<String> {
    let mut positions: Vec<String> = rotation.into_iter().chain(entries).collect();
    if positions.is_empty() {
        return vec![origin()];
    }
    let one = |p: &String| p == "1";
    match omitted {
        OmittedOnes::None => {}
        OmittedOnes::Last => {
            if positions.last().is_some_and(one) {
                positions.pop();
            }
        }
        OmittedOnes::AfterFirst => {
            if positions[1..].iter().all(one) {
                positions.truncate(1);
            }
        }
        OmittedOnes::All => {
            if positions.iter().all(one) {
                positions.truncate(1);
            }
        }
    }
    positions
}

/// The positions of the full symbol of a setting of a point group, with primes for time
/// reversal, along the symmetry directions of its coordinate system `system`.
fn point_positions<C: SymmetryDirections<N>, const N: usize, T: TimeReversal>(
    operations: &[PointOp<N, T>],
    system: C,
    conventions: Conventions,
) -> Vec<String> {
    let elements = elements(operations);
    let rotation = C::ROTATION_POINT
        .then(|| highest_rotation(operations.iter().map(SymOp::linear_part)).to_string());
    let entries = system
        .symmetry_directions()
        .iter()
        .map(|set| position(&elements, direction(set[0].0)))
        .collect();
    assembled(rotation, entries, || origin(&elements), conventions.omitted)
}

/// The positions of the full symbol of a group with translations after its lattice letter, along
/// the symmetry directions of the coordinate system `system`, a glide reflection written `glide`:
/// the rotation point and the entry of the origin those of its point group, the entries along the
/// directions from the operations, each with the element of its linear part that the map onto the
/// point group gives.
fn affine_positions<C: SymmetryDirections<N>, const N: usize>(
    operations: &[AffineOp<N>],
    point: &PointGroupMap<N>,
    system: C,
    conventions: Conventions,
    glide: char,
) -> Vec<String> {
    let point_elements = elements(point.operations());
    let linear: Vec<Element<N>> = point
        .correspondence()
        .iter()
        .map(|&j| point_elements[j])
        .collect();
    let rotation = C::ROTATION_POINT
        .then(|| highest_rotation(point.operations().iter().map(SymOp::linear_part)).to_string());
    let entries = system
        .symmetry_directions()
        .iter()
        .map(|set| character(operations, &linear, set, glide).to_string())
        .collect();
    assembled(
        rotation,
        entries,
        || origin(&point_elements),
        conventions.omitted,
    )
}

/// The character of a set of symmetry directions of a group with translations: `m` where an
/// operation is a reflection whose normal is one of them, modulo the integer translations,
/// `glide` where one is a glide reflection with such a normal, `1` otherwise. The normal of a
/// reflection is the axis of its classification. It also serves the frieze groups, whose lattice
/// is ℤa: their translations are (t, 0), so that w + Ww lies in (I + W)ℤ² exactly where it lies in
/// (I + W)ℤa.
///
/// It is decided from the operations, not read from the symmetry elements of the setting, which
/// tell mirrors from glides as well: the symbols of every group of a family are computed to read
/// any one symbol (the index of `FromStr`), the elements of a setting only when they are asked
/// for, at several times the cost. A test holds the two equal over the catalogue.
fn character<const N: usize>(
    operations: &[AffineOp<N>],
    linear: &[Element<N>],
    set: &[Uvw<N>],
    glide: char,
) -> char {
    let normals: Vec<[i64; N]> = set.iter().map(|d| direction(d.0)).collect();
    let mut glides = false;
    for (op, e) in operations.iter().zip(linear) {
        let reflection = !e.proper() && e.order() == 2;
        if !reflection || !e.axis().is_some_and(|a| normals.contains(&a)) {
            continue;
        }
        if is_reflection(op) {
            return 'm';
        }
        glides = true;
    }
    if glides { glide } else { '1' }
}

/// Whether (W, w + t) is a reflection for an integer t: its glide vector (w + t + W(w + t))/2 is
/// zero, which holds where w + Ww lies in the lattice (I + W)ℤᴺ.
fn is_reflection<const N: usize>(op: &AffineOp<N>) -> bool {
    let w = op.linear_part();
    let t = op.translation_part();
    let image = w
        .to_rational()
        .and_then(|m| m.checked_apply(t))
        .expect(DATA);
    let twice = t.checked_add(&image).expect(DATA);
    let rows = w.rows();
    let columns: Vec<Vector<i64, N>> = (0..N)
        .map(|j| Vector::new(std::array::from_fn(|i| rows[i][j] + i64::from(i == j))))
        .collect();
    TranslationLattice::new(&columns)
        .and_then(|l| l.contains(&twice))
        .expect(DATA)
}

/// The positions of the short symbol: those of the full symbol, `n/m` written `m` for the orders
/// of the conventions, the prime of the mirror kept, the `1`s left out where the conventions say
/// so.
fn short_positions(positions: &[String], conventions: Conventions) -> Vec<String> {
    positions
        .iter()
        .filter(|p| !conventions.short_without_ones || *p != "1")
        .map(|p| match p.split_once("/m") {
            Some((axis, mirror))
                if conventions
                    .short_mirrors
                    .iter()
                    .any(|n| axis.trim_end_matches('\'') == n.to_string()) =>
            {
                format!("m{mirror}")
            }
            _ => p.clone(),
        })
        .collect()
}

/// The positions after a lattice letter, separated by single spaces.
fn spaced(letter: Option<char>, positions: &[String]) -> String {
    letter
        .map(String::from)
        .into_iter()
        .chain(positions.iter().cloned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The positions after a lattice letter, without spaces.
fn joined(letter: Option<char>, positions: &[String]) -> String {
    letter
        .map(String::from)
        .into_iter()
        .chain(positions.iter().cloned())
        .collect()
}

/// The short symbol of the positions of a full symbol.
pub(crate) fn short(positions: &[String], conventions: Conventions) -> String {
    joined(None, &short_positions(positions, conventions))
}

/// The full symbol of the positions: separated by single spaces.
pub(crate) fn full(positions: &[String]) -> String {
    spaced(None, positions)
}

/// The key of a point group from the positions of its standard setting: the short symbol without
/// the `1`s that fix the orientation (`32`, `3m`, `-3m` for `321`, `3m1`, `-3m1`).
pub(crate) fn key(positions: &[String], conventions: Conventions) -> String {
    let kept: Vec<String> = if positions.len() > 1 {
        positions.iter().filter(|p| *p != "1").cloned().collect()
    } else {
        positions.to_vec()
    };
    short(&kept, conventions)
}

/// How a family of point groups writes the symbols of its settings.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PointStyle {
    /// Whether ITC prints a full symbol of the family; where it does not, the full symbol is the
    /// short one with its positions separated by single spaces (the plane point groups).
    pub(crate) printed_full: bool,
    /// Whether a setting whose short symbol is that of an earlier one keeps its `1`s, so as not to
    /// be read as the earlier one (`11m` in the plane).
    pub(crate) distinct_short: bool,
}

/// The positions of the full symbol of a setting of a point group along the symmetry directions
/// of the setting.
pub(crate) fn setting_positions<K, const N: usize, T>(
    setting: Setting<K>,
    conventions: Conventions,
) -> Vec<String>
where
    K: DescriptionFamily<N> + PointGroupKey<Operation = PointOp<N, T>>,
    T: TimeReversal,
{
    point_positions(
        setting.operations(),
        setting.coordinate_system(),
        conventions,
    )
}

/// The symbols of a point group: those of each setting along its symmetry directions with the
/// conventions of its system, and the key from the standard setting.
pub(crate) fn point_symbols<K, const N: usize, T>(
    group: K,
    conventions: Conventions,
    style: PointStyle,
) -> Symbols
where
    K: DescriptionFamily<N> + PointGroupKey<Operation = PointOp<N, T>>,
    T: TimeReversal,
{
    let mut settings: Vec<SettingSymbols> = Vec::new();
    let mut standard_key = String::new();
    for &s in K::settings_of(group) {
        let p = setting_positions(s, conventions);
        if s.is_standard() {
            standard_key = key(&p, conventions);
        }
        let mut short_p = short_positions(&p, conventions);
        if style.distinct_short && settings.iter().any(|t| *t.short == joined(None, &short_p)) {
            short_p.clone_from(&p);
        }
        let short: Box<str> = joined(None, &short_p).into();
        let full = if style.printed_full {
            full(&p)
        } else {
            spaced(None, &short_p)
        };
        settings.push(SettingSymbols {
            rule: short.clone(),
            short,
            full: full.into(),
            entries: entries(&p, s.coordinate_system()),
        });
    }
    Symbols {
        settings: settings.into(),
        key: standard_key.into(),
    }
}

/// How a family of groups with translations writes its symbols.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AffineStyle {
    /// The lattice letter.
    pub(crate) letter: char,
    /// The letter of a glide reflection.
    pub(crate) glide: char,
    /// Whether ITC prints a full symbol of the family; where it does not, the full symbol is the
    /// short one with its positions separated by single spaces (the frieze groups).
    pub(crate) printed_full: bool,
}

/// The symbols of a group with translations in its one setting, of the operations `operations`
/// and their map `point` onto the point group: the lattice letter and the positions along the
/// symmetry directions of the coordinate system `system`; the key is its short symbol.
pub(crate) fn affine_symbols<C: SymmetryDirections<N>, const N: usize>(
    operations: &[AffineOp<N>],
    point: &PointGroupMap<N>,
    system: C,
    conventions: Conventions,
    style: AffineStyle,
) -> Symbols {
    let AffineStyle {
        letter,
        glide,
        printed_full,
    } = style;
    let p = affine_positions(operations, point, system, conventions, glide);
    let short_p = short_positions(&p, conventions);
    let short: Box<str> = joined(Some(letter), &short_p).into();
    let full = if printed_full {
        spaced(Some(letter), &p)
    } else {
        spaced(Some(letter), &short_p)
    };
    Symbols {
        settings: Box::new([SettingSymbols {
            short: short.clone(),
            full: full.into(),
            rule: short.clone(),
            entries: Box::new([]),
        }]),
        key: short,
    }
}

#[cfg(test)]
mod tests;

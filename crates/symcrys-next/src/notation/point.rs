//! The symbols of the point groups, written from their operations: the short and full
//! Hermann–Mauguin symbols of every setting, the key of every group, its Schoenflies and its
//! Shubnikov symbol. Each is computed once per group and handed out by reference.

use std::fmt;

use crate::analysis::elements::{Element, direction, elements, signature, symmetry_directions};
use crate::catalogue::{
    BlackWhitePointGroup, Cache, CatalogueKey, CrystalClass, CrystalSystem, LatticeAxes,
    MagneticPointGroup, Setting,
};
use crate::lattice::Uvw;
use crate::op::{PointOp, TimeReversal};

/// The symbols of one setting: short and full symbol, and the short symbol by the rule, which the
/// default of a grey or black-and-white group replaces by its key (`32'1` for `32'`).
pub(super) struct SettingSymbols {
    pub(super) short: Box<str>,
    pub(super) full: Box<str>,
    pub(super) rule: Box<str>,
}

/// The symbols of a group: those of each setting, in the order of the settings, the key and the
/// Shubnikov symbol.
pub(super) struct Symbols {
    pub(super) settings: Box<[SettingSymbols]>,
    pub(super) key: Box<str>,
    pub(super) shubnikov: Box<str>,
}

static CLASSES: Cache<CrystalClass, Symbols> = Cache::new();
static MAGNETIC: Cache<MagneticPointGroup, Symbols> = Cache::new();
static SCHOENFLIES: Cache<MagneticPointGroup, Box<str>> = Cache::new();

impl CrystalClass {
    pub(super) fn symbols(self) -> &'static Symbols {
        CLASSES.get(self, class_symbols)
    }

    /// The Schoenflies symbol, subscripts written inline (`C3v`, `D2d`, `Oh`), as ITA 2016 Table
    /// 3.2.3.2 (pp. 745–769) prints it: `C3i` for `-3`. It names no orientation.
    #[must_use]
    pub fn schoenflies(self) -> &'static str {
        self.schoenflies_name()
    }

    /// The Shubnikov symbol of ITC Vol. D Table 1.5.2.3 (pp. 111–112), as print shows it: the
    /// overbar, which marks a rotoreflection (`6̅` is 3̄), as the combining overbar U+0305 after
    /// its digit, `·` for the centred dot (`m·2:m` for `mmm`, `6̅/4` for `m-3m`). It names no
    /// orientation.
    #[must_use]
    pub fn shubnikov(self) -> &'static str {
        &self.symbols().shubnikov
    }
}

impl fmt::Display for CrystalClass {
    /// The key: the short symbol of the default setting without the `1` that fixes an orientation
    /// (`32`, `-3m`, `m-3m`), as ITC Vol. D Table 1.5.2.3 writes the classes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.symbols().key)
    }
}

impl Setting<CrystalClass> {
    /// The short Hermann–Mauguin symbol, as the headlines of ITA 2016 Table 3.2.3.2 write it, with
    /// the `1` that fixes the orientation (`321`, `31m`, `-3m1`; `32` with rhombohedral axes): the
    /// full symbol without spaces, `2/m` written `m` (in the cubic system also `4/m`); a
    /// monoclinic symbol keeps `2/m` and leaves out its `1`s (`2/m`, `m`), as "symmetry axes are
    /// suppressed as much as possible" (ITA 2016 § 2.1.3.4, p. 152).
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &self.key().symbols().settings[self.index() - 1].short
    }

    /// The full Hermann–Mauguin symbol: one entry per symmetry direction of ITA 2016 Table 2.1.3.1
    /// (p. 151), separated by single spaces, `1` for a direction without symmetry (`-3 2/m 1`,
    /// `1 2 1`, `4/m -3 2/m`). An entry is `n/m` for an even axis n with a mirror normal to it,
    /// `-6` for a threefold axis with a mirror normal to it, otherwise `m`, `-3`, `-4`, `n` or `1`;
    /// a symbol whose further entries are all `1` is its first (`4`, `-3`, `6/m`), except in the
    /// monoclinic system, and a cubic symbol leaves out a last `1` (`2 3`).
    #[must_use]
    pub fn full_symbol(self) -> &'static str {
        &self.key().symbols().settings[self.index() - 1].full
    }
}

impl MagneticPointGroup {
    pub(super) fn symbols(self) -> &'static Symbols {
        MAGNETIC.get(self, magnetic_symbols)
    }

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
        &self.symbols().shubnikov
    }
}

impl fmt::Display for MagneticPointGroup {
    /// The key: the crystal class for a white group, the class followed by `1'` for a grey group
    /// (`321'`), the short symbol of ITC Vol. D Table 1.5.2.3 for a black-and-white group
    /// (`4'/mmm'`, `32'`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.symbols().key)
    }
}

impl fmt::Display for BlackWhitePointGroup {
    /// The key, the short symbol of ITC Vol. D Table 1.5.2.3 (`4'/mmm'`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        MagneticPointGroup::BlackWhite(*self).fmt(f)
    }
}

impl Setting<MagneticPointGroup> {
    /// The short Hermann–Mauguin symbol: that of the setting of the class for a white group; for a
    /// black-and-white group each element with a prime where the operation it names is combined
    /// with time reversal (ITC Vol. D § 1.5.2.1, p. 111: `4'/mmm'`); for a grey group followed by
    /// `1'` (`3121'`). The default of a grey or black-and-white group has its key, without the `1`
    /// that fixes the orientation (`321'`, `32'`); the other settings keep it (`31m'`). The
    /// default of a trigonal grey or black-and-white group and its setting with rhombohedral axes
    /// therefore have the same short symbol (`32'`); a white group writes `321` and `32`.
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &self.key().symbols().settings[self.index() - 1].short
    }

    /// The full Hermann–Mauguin symbol: that of the setting of the class, each element with a
    /// prime where the operation it names is combined with time reversal (`4'/m 2/m 2'/m'`), for a
    /// grey group followed by ` 1'` (`3 2 1 1'`).
    #[must_use]
    pub fn full_symbol(self) -> &'static str {
        &self.key().symbols().settings[self.index() - 1].full
    }
}

fn class_symbols(class: CrystalClass) -> Symbols {
    let system = class.crystal_system();
    let settings = class
        .settings()
        .iter()
        .map(|&s| {
            let p = positions(s.operations(), system, s.axes());
            let short: Box<str> = short(&p, system).into();
            SettingSymbols {
                rule: short.clone(),
                short,
                full: full(&p).into(),
            }
        })
        .collect();
    let default = elements(class.default_setting().operations());
    Symbols {
        settings,
        key: key(
            &hermann_mauguin(&default, system, symmetry_directions(system, false)),
            system,
        )
        .into(),
        shubnikov: shubnikov(&default).into(),
    }
}

fn magnetic_symbols(group: MagneticPointGroup) -> Symbols {
    let class = group.crystal_class();
    let system = class.crystal_system();
    match group {
        MagneticPointGroup::White(c) => Symbols {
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
            shubnikov: c.shubnikov().into(),
        },
        MagneticPointGroup::Grey(c) => {
            let key = format!("{c}1'");
            let settings = c
                .settings()
                .iter()
                .map(|s| {
                    let rule = format!("{}1'", s.symbol());
                    SettingSymbols {
                        short: if s.is_default() {
                            key.clone()
                        } else {
                            rule.clone()
                        }
                        .into(),
                        full: format!("{} 1'", s.full_symbol()).into(),
                        rule: rule.into(),
                    }
                })
                .collect();
            Symbols {
                settings,
                key: key.into(),
                shubnikov: format!("{}\u{b7}1\u{332}", c.shubnikov()).into(),
            }
        }
        MagneticPointGroup::BlackWhite(_) => {
            let default = group.default_setting();
            let key = key(
                &positions(default.operations(), system, default.axes()),
                system,
            );
            let settings = group
                .settings()
                .iter()
                .map(|s| {
                    let p = positions(s.operations(), system, s.axes());
                    let rule = short(&p, system);
                    SettingSymbols {
                        short: if s.is_default() {
                            key.clone()
                        } else {
                            rule.clone()
                        }
                        .into(),
                        full: full(&p).into(),
                        rule: rule.into(),
                    }
                })
                .collect();
            Symbols {
                settings,
                key: key.into(),
                shubnikov: shubnikov(&elements(default.operations())).into(),
            }
        }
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

/// The positions of the full symbol of the operations of a setting.
fn positions<T: TimeReversal>(
    operations: &[PointOp<3, T>],
    system: CrystalSystem,
    axes: Option<LatticeAxes>,
) -> Vec<String> {
    let rhombohedral = axes == Some(LatticeAxes::Rhombohedral);
    hermann_mauguin(
        &elements(operations),
        system,
        symmetry_directions(system, rhombohedral),
    )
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

/// The entry of one position of the full symbol: the elements along `direction`, each with a
/// prime where it is combined with time reversal. `n/m` for an even rotation n with a mirror normal
/// to it, `-6` for a threefold one with a mirror, otherwise `m`, `-3`, `-4`, `n` or `1`.
pub(super) fn position<const N: usize>(elements: &[Element<N>], direction: [i64; N]) -> String {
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

/// The positions of the full Hermann–Mauguin symbol, with primes for time reversal: one per
/// position of the symmetry directions, read along the printed representative of each set; a
/// triclinic group `1` or `-1`; a symbol whose further positions are all `1` is its first
/// position, except in the monoclinic system, whose full symbol names the unique axis by its
/// position; a cubic symbol leaves out a last `1`.
fn hermann_mauguin<const N: usize>(
    elements: &[Element<N>],
    system: CrystalSystem,
    directions: &[&[Uvw<N>]],
) -> Vec<String> {
    if system == CrystalSystem::Triclinic {
        let inversion = elements.iter().find(|e| !e.proper() && e.order() == 1);
        return vec![inversion.map_or("1".to_string(), |e| format!("-1{}", prime(e.reversed)))];
    }
    let mut positions: Vec<String> = directions
        .iter()
        .map(|set| position(elements, direction(set[0].0)))
        .collect();
    if system == CrystalSystem::Cubic {
        if positions.last().is_some_and(|p| p == "1") {
            positions.pop();
        }
    } else if system != CrystalSystem::Monoclinic && positions[1..].iter().all(|p| p == "1") {
        positions.truncate(1);
    }
    positions
}

/// The full symbol: the positions separated by single spaces.
fn full(positions: &[String]) -> String {
    positions.join(" ")
}

/// The short symbol: the positions without spaces, `2/m` written `m` (in the cubic system also
/// `4/m`), the prime of the mirror kept; a monoclinic symbol keeps `2/m` and leaves out its `1`s.
fn short(positions: &[String], system: CrystalSystem) -> String {
    positions
        .iter()
        .filter(|p| system != CrystalSystem::Monoclinic || *p != "1")
        .map(|p| match p.split_once("/m") {
            Some((axis, mirror))
                if (axis.trim_end_matches('\'') == "2" && system != CrystalSystem::Monoclinic)
                    || (axis.trim_end_matches('\'') == "4" && system == CrystalSystem::Cubic) =>
            {
                format!("m{mirror}")
            }
            _ => p.clone(),
        })
        .collect()
}

/// The key of a group from the positions of its default setting: the short symbol without the
/// `1`s that fix the orientation (`32`, `3m`, `-3m` for `321`, `3m1`, `-3m1`).
fn key(positions: &[String], system: CrystalSystem) -> String {
    let kept: Vec<String> = if positions.len() > 1 {
        positions.iter().filter(|p| *p != "1").cloned().collect()
    } else {
        positions.to_vec()
    };
    short(&kept, system)
}

/// The Shubnikov symbol of a group of type I or III: a cubic group is its threefold axes (`3`, or
/// `6̅` for 3̄), `/`, and the element along the cube axes (`4`, `4̅` or `2`); any other group its
/// main axis, the axis of the highest order of a proper part (of several, that of a rotation
/// without time reversal, else of a rotation): `n`, `4̅` for 4̄, `6̅` for 3̄, `3` with `:m` for 6̄,
/// `2̅` for 1̄, `m` for one reflection; with `m·n:m` for mirrors normal to and containing the
/// axis, `n:m` for the first only, `n·m` for the second only, `n:2` for twofold axes normal to it.
/// An element is underlined where every operation of its role is combined with time reversal.
fn shubnikov<const N: usize>(elements: &[Element<N>]) -> String {
    let of = |proper: bool, n: u8| -> Vec<&Element<N>> {
        elements
            .iter()
            .filter(|e| e.proper() == proper && e.order() == n)
            .collect()
    };
    let inversion = of(false, 1);
    let mut threefold_axes: Vec<[i64; N]> = Vec::new();
    for e in of(true, 3) {
        let a = e.axis().expect("a threefold rotation has an axis");
        if !threefold_axes.contains(&a) {
            threefold_axes.push(a);
        }
    }
    let ascii = if threefold_axes.len() == 4 {
        let a = if inversion.is_empty() {
            format!("{}3", mark(&of(true, 3)))
        } else {
            format!("{}-6", mark(&of(false, 3)))
        };
        let b = if !of(true, 4).is_empty() {
            format!("{}4", mark(&of(true, 4)))
        } else if !of(false, 4).is_empty() {
            format!("{}-4", mark(&of(false, 4)))
        } else {
            format!("{}2", mark(&of(true, 2)))
        };
        format!("{a}/{b}")
    } else if !elements.iter().any(|e| e.proper() && e.order() > 1) {
        if !inversion.is_empty() {
            format!("{}-2", mark(&inversion))
        } else if of(false, 2).is_empty() {
            "1".to_string()
        } else {
            format!("{}m", mark(&of(false, 2)))
        }
    } else {
        axial(elements, &inversion)
    };
    unicode(&ascii)
}

/// The underline of a role: where every operation of it is combined with time reversal.
fn mark<const N: usize>(role: &[&Element<N>]) -> &'static str {
    if !role.is_empty() && role.iter().all(|e| e.reversed) {
        "_"
    } else {
        ""
    }
}

/// The Shubnikov symbol of a group with one main axis, in the ASCII form of [`unicode`].
fn axial<const N: usize>(elements: &[Element<N>], inversion: &[&Element<N>]) -> String {
    let top = elements.iter().map(Element::order).max().unwrap_or(1);
    let candidates: Vec<&Element<N>> = elements
        .iter()
        .filter(|e| e.order() == top && e.axis().is_some())
        .collect();
    let main = candidates
        .iter()
        .copied()
        .find(|e| e.proper() && !e.reversed)
        .or_else(|| candidates.iter().copied().find(|e| e.proper()))
        .unwrap_or(candidates[0]);
    let c = main.axis().expect("a candidate has an axis");
    let about = |proper: bool, n: u8| -> Vec<&Element<N>> {
        elements
            .iter()
            .filter(|e| e.proper() == proper && e.order() == n && e.axis() == Some(c))
            .collect()
    };
    let horizontal_mirror = about(false, 2);
    let vertical_mirrors: Vec<&Element<N>> = elements
        .iter()
        .filter(|e| !e.proper() && e.is_normal_to(c))
        .collect();
    let horizontal_twofold: Vec<&Element<N>> = elements
        .iter()
        .filter(|e| e.proper() && e.is_normal_to(c))
        .collect();
    let n = elements
        .iter()
        .filter(|e| e.proper() && e.axis() == Some(c))
        .map(Element::order)
        .max()
        .unwrap_or(1);
    let axis = if n == 3 && !about(false, 6).is_empty() {
        format!("{}3", mark(&about(true, 3)))
    } else if n == 3 && !inversion.is_empty() {
        format!("{}-6", mark(&about(false, 3)))
    } else if n == 2 && !about(false, 4).is_empty() {
        format!("{}-4", mark(&about(false, 4)))
    } else {
        format!("{}{n}", mark(&about(true, n)))
    };
    let vertical = (!vertical_mirrors.is_empty()).then(|| format!("{}m", mark(&vertical_mirrors)));
    let horizontal =
        (!horizontal_mirror.is_empty()).then(|| format!("{}m", mark(&horizontal_mirror)));
    match (vertical, horizontal) {
        (Some(v), Some(h)) => format!("{v}.{axis}:{h}"),
        (None, Some(h)) => format!("{axis}:{h}"),
        (Some(v), None) => format!("{axis}.{v}"),
        (None, None) if !horizontal_twofold.is_empty() => {
            format!("{axis}:{}2", mark(&horizontal_twofold))
        }
        (None, None) => axis,
    }
}

/// A Shubnikov symbol written in ASCII (`_` before an underlined character, `-` before one with an
/// overbar, `.` for the centred dot) in the characters print uses, the low line before the
/// overbar, Unicode's canonical order.
fn unicode(ascii: &str) -> String {
    const LOW_LINE: char = '\u{0332}';
    const OVERBAR: char = '\u{0305}';
    let mut out = String::new();
    let (mut underline, mut overbar) = (false, false);
    for c in ascii.chars() {
        match c {
            '_' => underline = true,
            '-' => overbar = true,
            '.' => out.push('·'),
            _ => {
                out.push(c);
                if underline {
                    out.push(LOW_LINE);
                }
                if overbar {
                    out.push(OVERBAR);
                }
                underline = false;
                overbar = false;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;

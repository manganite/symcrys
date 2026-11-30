//! The symbols of the point groups, written from their operations: the short and full
//! Hermann–Mauguin symbols of a setting from the elements along its symmetry directions, and the
//! Shubnikov symbol of a group.
//!
//! Everything is computed in the basis of the setting, exactly: the axis of an operation is the
//! lattice direction that its rotation part keeps, and an axis is normal to another where the
//! twofold rotation about it reverses the other.

use super::CrystalSystem;
use crate::op::{PointOp, TimeReversal};

/// An operation as its symbol sees it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Element {
    /// Whether it is a rotation (determinant 1).
    proper: bool,
    /// The order of its rotation part det(W)·W: n of n or n̄.
    order: u8,
    /// The rotation part det(W)·W.
    rotation: [[i64; 3]; 3],
    /// The direction of the axis (for a reflection its normal), with coprime components and the
    /// first non-zero one positive; none for the identity and the inversion.
    axis: Option<[i64; 3]>,
    /// Whether it is combined with time reversal.
    reversed: bool,
}

/// The elements of the operations of a group.
pub(super) fn elements<T: TimeReversal>(operations: &[PointOp<3, T>]) -> Vec<Element> {
    operations.iter().map(element).collect()
}

fn element<T: TimeReversal>(op: &PointOp<3, T>) -> Element {
    let w = op.linear_part();
    let det = w
        .det()
        .expect("an operation of a point group has determinant ±1");
    let rotation = *w.map(|x| det * x).rows();
    let order = match rotation[0][0] + rotation[1][1] + rotation[2][2] {
        3 => 1,
        -1 => 2,
        0 => 3,
        1 => 4,
        2 => 6,
        _ => unreachable!("a crystallographic rotation has trace -1, 0, 1, 2 or 3"),
    };
    Element {
        proper: det == 1,
        order,
        rotation,
        axis: (order > 1).then(|| axis(&rotation, order)),
        reversed: op.reverses_time(),
    }
}

fn product(a: &[[i64; 3]; 3], b: &[[i64; 3]; 3]) -> [[i64; 3]; 3] {
    let mut c = [[0; 3]; 3];
    for (i, row) in c.iter_mut().enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            *entry = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    c
}

/// The axis of a rotation of order `n` > 1: a non-zero column of the sum of its powers, which
/// projects onto the axis.
fn axis(rotation: &[[i64; 3]; 3], n: u8) -> [i64; 3] {
    let mut sum = [[0; 3]; 3];
    let mut power = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    for _ in 0..n {
        for (s, p) in sum.iter_mut().flatten().zip(power.iter().flatten()) {
            *s += p;
        }
        power = product(&power, rotation);
    }
    let column = (0..3)
        .map(|j| [sum[0][j], sum[1][j], sum[2][j]])
        .find(|c| c != &[0, 0, 0])
        .expect("a rotation of order above 1 has an axis");
    normalised(column)
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// The direction `v` with coprime components, the first non-zero one positive.
fn normalised(v: [i64; 3]) -> [i64; 3] {
    let g = v.iter().fold(0, |g, &x| gcd(g, x));
    let sign = v.iter().find(|&&x| x != 0).map_or(1, |x| x.signum());
    v.map(|x| sign * x / g)
}

// Convention data (GUIDE.md §3): the lattice symmetry directions of ITA 2016 Table 2.1.3.1
// (p. 151), grouped by position of the full symbol, in the printed order; which representative of a
// set and which order cannot be derived. The monoclinic full symbol reads along a, b, c (ITA 2016
// § 2.1.3.15, p. 171), the positions of the orthorhombic one.

const ORTHORHOMBIC: [&[[i64; 3]]; 3] = [&[[1, 0, 0]], &[[0, 1, 0]], &[[0, 0, 1]]];
const TETRAGONAL: [&[[i64; 3]]; 3] = [
    &[[0, 0, 1]],
    &[[1, 0, 0], [0, 1, 0]],
    &[[1, -1, 0], [1, 1, 0]],
];
const HEXAGONAL: [&[[i64; 3]]; 3] = [
    &[[0, 0, 1]],
    &[[1, 0, 0], [0, 1, 0], [-1, -1, 0]],
    &[[1, -1, 0], [1, 2, 0], [-2, -1, 0]],
];
const RHOMBOHEDRAL: [&[[i64; 3]]; 2] = [&[[1, 1, 1]], &[[1, -1, 0], [0, 1, -1], [-1, 0, 1]]];
const CUBIC: [&[[i64; 3]]; 3] = [
    &[[1, 0, 0], [0, 1, 0], [0, 0, 1]],
    &[[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]],
    &[
        [1, -1, 0],
        [1, 1, 0],
        [0, 1, -1],
        [0, 1, 1],
        [-1, 0, 1],
        [1, 0, 1],
    ],
];

/// The symmetry directions of a setting, by position of its full symbol.
fn directions(system: CrystalSystem, rhombohedral: bool) -> &'static [&'static [[i64; 3]]] {
    match system {
        CrystalSystem::Triclinic => &[],
        CrystalSystem::Monoclinic | CrystalSystem::Orthorhombic => &ORTHORHOMBIC,
        CrystalSystem::Tetragonal => &TETRAGONAL,
        CrystalSystem::Trigonal if rhombohedral => &RHOMBOHEDRAL,
        CrystalSystem::Trigonal | CrystalSystem::Hexagonal => &HEXAGONAL,
        CrystalSystem::Cubic => &CUBIC,
    }
}

fn prime(reversed: bool) -> &'static str {
    if reversed { "'" } else { "" }
}

/// The time reversal of the element of a kind along `direction`.
fn reversed(elements: &[Element], direction: [i64; 3], proper: bool, order: u8) -> bool {
    elements
        .iter()
        .find(|e| e.proper == proper && e.order == order && e.axis == Some(direction))
        .expect("the element a symbol names is in the group")
        .reversed
}

/// The entry of one position of the full symbol: the elements along `direction`, each with a
/// prime where it is combined with time reversal. `n/m` for an even rotation n with a mirror normal
/// to it, `-6` for a threefold one with a mirror, otherwise `m`, `-3`, `-4`, `n` or `1`.
fn position(elements: &[Element], direction: [i64; 3]) -> String {
    let along = |proper: bool| {
        elements
            .iter()
            .filter(move |e| e.proper == proper && e.axis == Some(direction))
            .map(|e| e.order)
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

/// The positions of the full Hermann–Mauguin symbol of a setting, with primes for time reversal:
/// one per position of its family, a triclinic group `1` or `-1`; a symbol whose further positions
/// are all `1` is its first position, except in the monoclinic system, whose full symbol names the
/// unique axis by its position; a cubic symbol leaves out a last `1`.
pub(super) fn positions(
    elements: &[Element],
    system: CrystalSystem,
    rhombohedral: bool,
) -> Vec<String> {
    if system == CrystalSystem::Triclinic {
        let inversion = elements.iter().find(|e| !e.proper && e.order == 1);
        return vec![inversion.map_or("1".to_string(), |e| format!("-1{}", prime(e.reversed)))];
    }
    let mut positions: Vec<String> = directions(system, rhombohedral)
        .iter()
        .map(|set| position(elements, normalised(set[0])))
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
pub(super) fn full(positions: &[String]) -> String {
    positions.join(" ")
}

/// The short symbol: the positions without spaces, `2/m` written `m` (in the cubic system also
/// `4/m`), the primes of the mirror kept; a monoclinic symbol keeps `2/m` and leaves out its `1`s
/// ("symmetry axes are suppressed as much as possible", ITA 2016 § 2.1.3.4, p. 152).
pub(super) fn short(positions: &[String], system: CrystalSystem) -> String {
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

/// The key symbol of a group from the positions of its default setting: the short symbol without
/// the `1`s that fix the orientation (`32`, `3m`, `-3m` for `321`, `3m1`, `-3m1`).
pub(super) fn key(positions: &[String], system: CrystalSystem) -> String {
    let kept: Vec<String> = if positions.len() > 1 {
        positions.iter().filter(|p| *p != "1").cloned().collect()
    } else {
        positions.to_vec()
    };
    short(&kept, system)
}

/// The Shubnikov symbol of a group of type I or III, as ITC Vol. D Table 1.5.2.3 (pp. 111–112)
/// prints it: the overbar, a rotoreflection, as the combining overbar U+0305 and the underline, an
/// element combined with time reversal, as the combining low line U+0332, each after its
/// character (the low line first), `·` for the centred dot.
///
/// A cubic group is its threefold axes (`3`, or `6̅` for 3̄), `/`, and the element along the cube
/// axes (`4`, `4̅` or `2`). Any other group is its main axis, the axis of the highest order of a
/// proper part (of several, that of a rotation without time reversal, else of a rotation): `n`,
/// `4̅` for 4̄, `6̅` for 3̄, `3` with `:m` for 6̄, `2̅` for 1̄, `m` for one reflection; with `m·n:m`
/// for mirrors normal to and containing the axis, `n:m` for the first only, `n·m` for the second
/// only, `n:2` for twofold axes normal to it. An element is underlined where every operation of
/// its role is combined with time reversal.
pub(super) fn shubnikov(elements: &[Element]) -> String {
    let mark = |role: &[&Element]| {
        if !role.is_empty() && role.iter().all(|e| e.reversed) {
            "_"
        } else {
            ""
        }
    };
    let of = |proper: bool, n: u8| -> Vec<&Element> {
        elements
            .iter()
            .filter(|e| e.proper == proper && e.order == n)
            .collect()
    };
    let inversion = of(false, 1);
    let rotations: Vec<&Element> = elements
        .iter()
        .filter(|e| e.proper && e.order > 1)
        .collect();
    let mut threefold_axes: Vec<[i64; 3]> = Vec::new();
    for e in of(true, 3) {
        let a = e.axis.expect("a threefold rotation has an axis");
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
    } else if rotations.is_empty() {
        if !inversion.is_empty() {
            format!("{}-2", mark(&inversion))
        } else if of(false, 2).is_empty() {
            "1".to_string()
        } else {
            format!("{}m", mark(&of(false, 2)))
        }
    } else {
        axial(elements, &inversion, mark)
    };
    unicode(&ascii)
}

/// The Shubnikov symbol of a group with one main axis, in the ASCII form of [`unicode`].
fn axial(
    elements: &[Element],
    inversion: &[&Element],
    mark: impl Fn(&[&Element]) -> &'static str,
) -> String {
    let top = elements.iter().map(|e| e.order).max().unwrap_or(1);
    let candidates: Vec<&Element> = elements
        .iter()
        .filter(|e| e.order == top && e.axis.is_some())
        .collect();
    let main = candidates
        .iter()
        .copied()
        .find(|e| e.proper && !e.reversed)
        .or_else(|| candidates.iter().copied().find(|e| e.proper))
        .unwrap_or(candidates[0]);
    let c = main.axis.expect("a candidate has an axis");
    // A twofold rotation, or the one about a mirror normal, is normal to c where it reverses c.
    let normal = |e: &Element| {
        e.order == 2 && {
            let image = [0, 1, 2].map(|i| (0..3).map(|k| e.rotation[i][k] * c[k]).sum::<i64>());
            image == c.map(|x| -x)
        }
    };
    let about = |proper: bool, n: u8| -> Vec<&Element> {
        elements
            .iter()
            .filter(|e| e.proper == proper && e.order == n && e.axis == Some(c))
            .collect()
    };
    let horizontal_mirror = about(false, 2);
    let vertical_mirrors: Vec<&Element> =
        elements.iter().filter(|e| !e.proper && normal(e)).collect();
    let horizontal_twofold: Vec<&Element> =
        elements.iter().filter(|e| e.proper && normal(e)).collect();
    let n = elements
        .iter()
        .filter(|e| e.proper && e.axis == Some(c))
        .map(|e| e.order)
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
/// overbar, `.` for the centred dot) in the characters print uses.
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

/// The kinds of the operations of a group, sorted: equal for two settings of one crystal class, and
/// different for two classes.
pub(super) fn signature(elements: &[Element]) -> Vec<(bool, u8)> {
    let mut kinds: Vec<(bool, u8)> = elements.iter().map(|e| (e.proper, e.order)).collect();
    kinds.sort_unstable();
    kinds
}

/// The elements without time reversal.
pub(super) fn unitary(elements: &[Element]) -> Vec<Element> {
    elements.iter().filter(|e| !e.reversed).copied().collect()
}

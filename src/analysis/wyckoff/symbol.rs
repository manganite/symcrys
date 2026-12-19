//! The oriented site-symmetry symbol of a site-symmetry group (ITA 2016 § 2.1.3.12, p. 163), in
//! every dimension: per set of symmetry directions of the conventional coordinate system the
//! entries of a full symbol along each orbit of its directions under the site-symmetry group,
//! after the rotation point in the plane.

use super::subspaces::{SMALL, Vectors, apply, key, orbit};
use crate::analysis::classification::classify;
use crate::analysis::elements::{Element, direction};
use crate::basis::Uvw;
use crate::catalogue::SymmetryDirections;
use crate::group::{Group, PointLaw};
use crate::math::Matrix;
use crate::notation::symbols::{origin, position};
use crate::op::{NonMagnetic, PointOp};

/// How the oriented site-symmetry symbol of a setting is written.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Symbol<const N: usize> {
    /// One position per set of symmetry directions, in their order (ITA 2016 Table 2.1.3.1,
    /// p. 151), after the rotation point where the coordinate system has one (in the plane); made
    /// by [`Symbol::oriented`] only.
    Oriented(Orientation<N>),
    /// The entry along the axis of the site-symmetry group alone (`2`, `m`, `2/m`), not oriented: a
    /// monoclinic group, whose site-symmetry symbols print writes so for either unique axis (ITA
    /// 2016 Table 3.2.3.2, pp. 745–747), not along the three positions of its full symbol.
    Unoriented,
}

/// The positions of an oriented symbol, those of a conventional coordinate system: whether it has
/// a rotation point, its sets of symmetry directions, and the order of the characters of a set.
/// Its fields are read in this module only, so that they are always those of one coordinate
/// system ([`Symbol::oriented`]).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Orientation<const N: usize> {
    rotation_point: bool,
    directions: &'static [&'static [Uvw<N>]],
    set_order: SetOrder,
}

impl<const N: usize> Symbol<N> {
    /// Oriented along the symmetry directions of the conventional coordinate system `system`,
    /// after its rotation point where it has one, the characters of a set in the order
    /// `set_order`.
    pub(crate) fn oriented<C: SymmetryDirections<N>>(system: C, set_order: SetOrder) -> Self {
        Self::Oriented(Orientation {
            rotation_point: C::ROTATION_POINT,
            directions: system.symmetry_directions(),
            set_order,
        })
    }
}

/// The order of the characters of a set of symmetry directions that holds more than one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetOrder {
    /// In the order of the directions of the set: the point groups, as ITA 2016 Table 3.2.3.2
    /// prints them (`m.m2` for the direction \[110\] of 4/mmm, p. 752).
    Directions,
    /// As a point-group symbol writes them, by [`entry_rank`]: the groups with translations, as
    /// the space-group tables print them (`m.2m` for both orientations of mm2 in 4/mmm, ITA 2016
    /// § 2.1.3.12, p. 163).
    Kind,
}

/// The elements of the operations of a site-symmetry group, each with its time reversal.
fn site_elements<const N: usize>(site: &[([[i64; N]; N], bool)]) -> Vec<Element<N>> {
    site.iter()
        .map(|&(w, reversed)| Element {
            class: classify(&Matrix::new(w)).expect(SMALL),
            reversed,
        })
        .collect()
}

/// An entry of a symbol without its primes.
fn unprimed(entry: &str) -> String {
    entry.replace('\'', "")
}

/// The order of the group the matrices of a site-symmetry group generate, at most `bound`, its
/// order.
fn generated_order<const N: usize>(generators: &[[[i64; N]; N]], bound: usize) -> usize {
    let generators: Vec<PointOp<N>> = generators
        .iter()
        .map(|w| PointOp::new(Matrix::new(*w), (), NonMagnetic).expect(SMALL))
        .collect();
    Group::from_generators(PointLaw::default(), &generators, bound)
        .expect("the elements of a site-symmetry group generate a subgroup of it")
        .order()
}

/// The n of the entries `n/m` that the short symbol of a site-symmetry group writes `m`: 2, and 4
/// where the site-symmetry group is cubic, with threefold rotations about more than one axis (ITA
/// 2016 § 2.1.3.4, pp. 151–152; `4/mm.m` but `m-3m`, ITA 2006 Pm3̄m 3c and 1a).
fn short_mirrors<const N: usize>(elements: &[Element<N>]) -> &'static [u32] {
    let threefold = elements
        .iter()
        .filter(|e| e.proper() && e.order() == 3)
        .count();
    if threefold > 2 { &[2, 4] } else { &[2] }
}

/// The symbol of a site-symmetry group that is not oriented, of a monoclinic group: the entry along
/// its axis (`2`, `m`, `2/m`), `-1` for the inversion alone.
fn unoriented<const N: usize>(elements: &[Element<N>]) -> String {
    elements
        .iter()
        .find_map(Element::axis)
        .map_or_else(|| origin(elements), |d| position(elements, d))
}

/// The order of the characters within a set of symmetry directions: by descending n (2 for `m`),
/// then a rotation `n`, `n/m`, a rotoinversion `-n`, a reflection `m`.
fn entry_rank(entry: &str) -> (std::cmp::Reverse<u32>, u8) {
    let entry = &unprimed(entry);
    let digits: String = entry.chars().filter(char::is_ascii_digit).take(1).collect();
    let n = digits.parse().unwrap_or(2);
    let kind = if entry == "m" {
        3
    } else if entry.starts_with('-') {
        2
    } else {
        u8::from(entry.contains('/'))
    };
    (std::cmp::Reverse(n), kind)
}

/// The oriented site-symmetry symbol of a site-symmetry group: in the plane its rotation first; per
/// set of symmetry directions the entries of a full symbol along each orbit of its directions under
/// the site-symmetry group (`m`, `2`, `-4`, `2/m`), `1`s left out, in the [`SetOrder`] of the
/// family, a dot for a set without one; an entry `n/m` written `m` where the short symbol of the
/// site-symmetry group writes it so ([`short_mirrors`]) and the elements the symbol then names
/// generate the site-symmetry group (`m.mm`, but `2/m..` and `4/mm.m`); `-1` for the inversion
/// alone.
pub(crate) fn oriented_symbol<const N: usize>(symbol: Symbol<N>, site: &[[[i64; N]; N]]) -> String {
    let site: Vec<([[i64; N]; N], bool)> = site.iter().map(|&w| (w, false)).collect();
    oriented(symbol, &site)
}

/// The oriented site-symmetry symbol of a magnetic site-symmetry group, its operations each with
/// its time reversal: each entry primed whose operation carries time reversal (`2'/m`, `m'm2'`,
/// `-4'`); a grey site-symmetry group, which holds time reversal itself, written as the symbol of
/// its operations without time reversal with `1'` appended, as the grey keys are (`m.m21'`, `11'`).
pub(crate) fn magnetic_oriented_symbol<const N: usize>(
    symbol: Symbol<N>,
    site: &[([[i64; N]; N], bool)],
) -> String {
    let identity = *Matrix::<i64, N>::identity().rows();
    if site.contains(&(identity, true)) {
        let unitary: Vec<([[i64; N]; N], bool)> =
            site.iter().copied().filter(|&(_, r)| !r).collect();
        return oriented(symbol, &unitary) + "1'";
    }
    oriented(symbol, site)
}

/// The oriented symbol of a site-symmetry group none of whose operations is time reversal alone,
/// each entry primed whose operation carries time reversal.
fn oriented<const N: usize>(symbol: Symbol<N>, site: &[([[i64; N]; N], bool)]) -> String {
    if site.len() == 1 {
        return "1".to_string();
    }
    let elements = site_elements(site);
    let matrices: Vec<[[i64; N]; N]> = site.iter().map(|&(w, _)| w).collect();
    let site = &matrices[..];
    let (rotation_point, directions, set_order) = match symbol {
        // Not oriented, as print writes the symbols of the monoclinic groups (`Symbol::Unoriented`).
        Symbol::Unoriented => return unoriented(&elements),
        Symbol::Oriented(Orientation {
            rotation_point,
            directions,
            set_order,
        }) => (rotation_point, directions, set_order),
    };
    // Per set, the entries other than `1` with their directions: one per orbit of the lines of
    // the set under the site-symmetry group.
    let mut sets: Vec<Vec<([i64; N], String)>> = Vec::new();
    for set in directions {
        let mut seen: Vec<Vectors<N>> = Vec::new();
        let mut entries = Vec::new();
        for d in set.iter().map(|d| d.0) {
            if seen.contains(&key(&[d])) {
                continue;
            }
            seen.extend(orbit(site, &[d], apply));
            let axis = direction(d);
            let entry = position(&elements, axis);
            if entry != "1" {
                entries.push((axis, entry));
            }
        }
        sets.push(entries);
    }
    let short_mirrors = short_mirrors(&elements);
    let shortened: Vec<Vec<([i64; N], String)>> = sets
        .iter()
        .map(|entries| {
            entries
                .iter()
                .map(|(d, e)| {
                    let short = short_mirrors
                        .iter()
                        .any(|n| unprimed(e) == format!("{n}/m"));
                    // The entry `m` keeps the prime of its reflection.
                    let mirror = e.split_once('/').map_or(e.as_str(), |(_, m)| m);
                    (*d, if short { mirror.to_string() } else { e.clone() })
                })
                .collect()
        })
        .collect();
    if shortened != sets {
        // The elements the short symbol names: along an entry `m` the reflections, along
        // another every element.
        let named: Vec<[[i64; N]; N]> = elements
            .iter()
            .zip(site)
            .filter(|(e, _)| {
                shortened.iter().flatten().any(|(d, entry)| {
                    e.axis() == Some(*d)
                        && (unprimed(entry) != "m" || (!e.proper() && e.order() == 2))
                })
            })
            .map(|(_, w)| *w)
            .collect();
        if generated_order(&named, site.len()) == site.len() {
            sets = shortened;
        }
    }
    let mut symbol = String::new();
    if rotation_point {
        // The rotations about the point: a rotation of the plane fixes no direction but the zero.
        let n = site.iter().filter(|w| det(w) == 1).count();
        if n >= 2 {
            symbol.push_str(&n.to_string());
            // The prime of the rotation through 2π/n, the element of order n.
            if elements
                .iter()
                .any(|e| e.proper() && usize::from(e.order()) == n && e.reversed)
            {
                symbol.push('\'');
            }
        } else {
            symbol.push('.');
        }
    }
    for entries in &mut sets {
        if entries.is_empty() {
            symbol.push('.');
        }
        if set_order == SetOrder::Kind {
            entries.sort_by_key(|(_, e)| entry_rank(e));
        }
        for (_, e) in entries.iter() {
            symbol.push_str(e);
        }
    }
    if symbol.chars().all(|c| c == '.') {
        return origin(&elements);
    }
    symbol
}

/// det W.
fn det<const N: usize>(w: &[[i64; N]; N]) -> i64 {
    Matrix::new(*w)
        .det()
        .expect("an operation of a point group has determinant ±1")
}

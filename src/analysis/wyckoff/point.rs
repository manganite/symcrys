//! The Wyckoff positions of the point groups (r = 0): positions of points, computed by the one
//! algorithm of every rank ([`positions`]) with the lattice {0}, a point operation moving x to
//! W·x: of the crystal classes as ITA 2016 Table 3.2.3.2 (pp. 745–769) prints them, of the plane
//! point groups as Table 3.2.3.1 (pp. 742–744) prints them, of the point groups of one dimension
//! by the same rule. The special positions are the orbits of the subspaces V through the origin
//! with V = Fix(Stab V); the origin, where it is the fixed space of the whole group, is the
//! position `o`. What a family decides, its symmetry directions and the choices of ITA that follow
//! no rule, the family gives as data ([`Family`]; `docs/process/conventions.md`, "Wyckoff
//! positions").

use super::{Conventions, Letters, WyckoffPosition, positions};
use crate::analysis::elements::fixed::{FixedSet, directions, flat};
use crate::basis::{CoordinateChange, Uvw};
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::math::Rational;
use crate::math::exact;
use crate::math::rational::over_common_denominator;
use crate::op::{NonMagnetic, PointOp};

pub(crate) use super::symbol::Symbol;

/// What a family of point groups without time reversal gives the computation of its Wyckoff
/// positions: implemented by the families of the catalogue, with their data.
pub(crate) trait Family<const N: usize>: PointGroupKey<Operation = PointOp<N>> {
    /// What the computation needs to know of a setting.
    fn frame(setting: Setting<Self>) -> Frame<Self, N>;

    /// The convention data of the family.
    fn conventions() -> PointConventions<Self>;

    /// The operations of a setting as a group.
    fn group(setting: Setting<Self>) -> &'static Group<PointLaw<N, NonMagnetic>>;

    /// The cache of the positions of the family.
    fn cache() -> &'static Cache<Self, Box<[Box<[WyckoffPosition<N>]>]>>;
}

/// What a family decides of a setting for the computation of its positions.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame<K, const N: usize> {
    /// How the site symmetry is written.
    pub(crate) symbol: Symbol<N>,
    /// The setting this one is derived from by a change of basis; none for a setting ITA prints.
    pub(crate) derived_from: Option<Setting<K>>,
}

/// A table of convention data: per setting (key and number) a list of symbols or patterns.
pub(crate) type Table<K> = Vec<(K, usize, Vec<&'static str>)>;

/// The convention data of the Wyckoff positions of a family of point groups, as the computation
/// takes them (GUIDE.md §3: where ITA's choice follows no rule); the tests check
/// that each entry is needed.
#[derive(Debug, Clone)]
pub(crate) struct PointConventions<K> {
    /// The order of the Wyckoff letters among positions of equal multiplicity and dimension where
    /// it is not that of the rule, for which print states none (ITA 2016 § 2.1.3.11 (ii), p. 162:
    /// the letter "is merely a coding scheme"; § 3.2.1.2.3, p. 727): the oriented site-symmetry
    /// symbols of those positions in letter order.
    pub(crate) letter_order: Table<K>,
    /// The first representatives of the positions where ITA prints another element of the orbit
    /// than the rule gives.
    pub(crate) first_points: Table<K>,
}

impl<K: Copy> PointConventions<K> {
    /// The tables from their data.
    pub(crate) fn new(
        letter_order: &[(K, usize, &[&'static str])],
        first_points: &[(K, usize, &[&'static str])],
    ) -> Self {
        let table = |t: &[(K, usize, &[&'static str])]| -> Table<K> {
            t.iter().map(|&(k, i, l)| (k, i, l.to_vec())).collect()
        };
        Self {
            letter_order: table(letter_order),
            first_points: table(first_points),
        }
    }
}

/// The entries of a table of convention data for a setting; none where the table has none.
pub(crate) fn listed<K: PointGroupKey, T>(table: &[(K, usize, Vec<T>)], s: Setting<K>) -> &[T] {
    table
        .iter()
        .find(|(k, i, _)| *k == s.key() && *i == s.number())
        .map_or(&[], |(_, _, l)| l)
}

/// The Wyckoff positions of a setting of a family of point groups, computed once per group.
pub(crate) fn positions_of<K: Family<N>, const N: usize>(
    setting: Setting<K>,
) -> &'static [WyckoffPosition<N>] {
    let all = K::cache().get(setting.key(), |key| {
        let conventions = K::conventions();
        K::settings_of(key)
            .iter()
            .map(|&s| computed(s, &conventions))
            .collect()
    });
    &all[setting.number() - 1]
}

/// The point groups compute from small exact data.
const SMALL: &str = "the operations and subspaces of a point group have small entries";

/// The Wyckoff positions of a setting, by the algorithm of every rank with the lattice {0}; a
/// setting ITA does not print takes the order of its letters from the setting it is derived from.
pub(crate) fn computed<K: Family<N>, const N: usize>(
    setting: Setting<K>,
    tables: &PointConventions<K>,
) -> Box<[WyckoffPosition<N>]> {
    let frame = K::frame(setting);
    let letters = match frame.derived_from {
        None => match listed(&tables.letter_order, setting) {
            [] => Letters::Rule,
            order => Letters::Symbols(order.to_vec()),
        },
        Some(from) => {
            let change = from
                .change_from_standard()
                .inverse()
                .and_then(|back| back.then(setting.change_from_standard()))
                .expect(SMALL);
            Letters::Sets(carried(&computed(from, tables), &change))
        }
    };
    let conventions = Conventions {
        symbol: frame.symbol,
        letters,
        first: listed(&tables.first_points, setting).to_vec(),
    };
    positions(
        K::group(setting),
        &[],
        TranslationLattice::ZERO,
        &conventions,
    )
}

/// The first representatives of the special positions of a setting in letter order, `a` first,
/// carried by the change from that setting into this one.
fn carried<const N: usize>(
    printed: &[WyckoffPosition<N>],
    change: &CoordinateChange<N>,
) -> Vec<FixedSet<N>> {
    printed
        .iter()
        .skip(1)
        .rev()
        .filter(|p| p.letter() != 'o')
        .map(|p| {
            let along: Vec<[Rational; N]> = directions(&p.coordinates()[0])
                .iter()
                .map(|&d| *change.direction(Uvw(d)).expect(SMALL).components())
                .collect();
            // The integer multiples of the directions span the same subspace.
            let (along, _) = over_common_denominator(&along).expect(SMALL);
            let origin = exact::components(&[Rational::ZERO; N]);
            FixedSet::new(
                &flat(&origin, &along, "a change of basis").expect(SMALL),
                TranslationLattice::ZERO,
            )
            .expect(SMALL)
        })
        .collect()
}

#[cfg(test)]
mod tests;

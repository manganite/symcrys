//! The Wyckoff positions of the point groups (r = 0): positions of points, computed by the one
//! algorithm of every rank ([`positions`]) with the lattice {0}, a point operation moving x to
//! W·x: of the crystal classes as ITA 2016 Table 3.2.3.2 (pp. 745–769) prints them, of the plane
//! point groups as Table 3.2.3.1 (pp. 742–744) prints them, of the point groups of one dimension
//! by the same rule. The special positions are the orbits of the subspaces V through the origin
//! with V = Fix(Stab V); the origin, where it is the fixed space of the whole group, is the
//! position `o`. What a family decides, its symmetry directions and the choices of ITA that follow
//! no rule, the family gives as data ([`Family`]; `docs/conventions.md`, "Wyckoff positions").

use super::faces::first_faces;
use super::{Conventions, Letters, WyckoffPosition, positions};
use crate::analysis::elements::fixed::{FixedSet, directions, flat};
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::math::exact;
use crate::math::{Matrix, Rational, Vector};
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

/// What a family decides of a setting for the computation of its positions and the first faces
/// of its crystal forms.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame<K, const N: usize> {
    /// How the site symmetry is written.
    pub(crate) symbol: Symbol<N>,
    /// Whether faces (edges) are written with Bravais–Miller indices: hexagonal axes.
    pub(crate) bravais_miller: bool,
    /// Whether the first face of a special position is chosen among the faces of its orbit by
    /// [`face_rank`](super::subspaces::face_rank) (the hexagonal family), rather than the one the
    /// site of the first point fixes.
    pub(crate) ranked_faces: bool,
    /// The setting this one is derived from by a change of basis, and the basis P of this one in
    /// that one (a vector x′ here is P·x′ there); none for a setting ITA prints.
    pub(crate) derivation: Option<(Setting<K>, Matrix<i64, N>)>,
}

/// A table of convention data: per setting (key and index) a list of symbols or patterns.
pub(crate) type Table<K> = Vec<(K, usize, Vec<&'static str>)>;

/// The convention data of the Wyckoff positions and first faces of a family of point groups, as
/// the computation takes them (GUIDE.md §3: where ITA's choice follows no rule); the tests check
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
    /// The first faces where ITA prints another face of the orbit than the rule gives.
    pub(crate) first_faces: Table<K>,
}

impl<K: Copy> PointConventions<K> {
    /// The tables from their data.
    pub(crate) fn new(
        letter_order: &[(K, usize, &[&'static str])],
        first_points: &[(K, usize, &[&'static str])],
        first_faces: &[(K, usize, &[&'static str])],
    ) -> Self {
        let table = |t: &[(K, usize, &[&'static str])]| -> Table<K> {
            t.iter().map(|&(k, i, l)| (k, i, l.to_vec())).collect()
        };
        Self {
            letter_order: table(letter_order),
            first_points: table(first_points),
            first_faces: table(first_faces),
        }
    }
}

/// The entries of a table for a setting; none where the table has none.
pub(crate) fn listed<K: PointGroupKey>(table: &Table<K>, s: Setting<K>) -> &[&'static str] {
    table
        .iter()
        .find(|(k, i, _)| *k == s.key() && *i == s.index())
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
            .map(|&s| with_faces(s, computed(s, &conventions), &conventions))
            .collect()
    });
    &all[setting.index() - 1]
}

/// The positions of a setting with the first face (edge) of each ([`first_faces`]).
fn with_faces<K: Family<N>, const N: usize>(
    setting: Setting<K>,
    mut positions: Box<[WyckoffPosition<N>]>,
    tables: &PointConventions<K>,
) -> Box<[WyckoffPosition<N>]> {
    let faces = first_faces(setting, &positions, tables);
    for (position, face) in positions.iter_mut().zip(faces) {
        position.face = face;
    }
    positions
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
    let letters = match frame.derivation {
        None => match listed(&tables.letter_order, setting) {
            [] => Letters::Rule,
            order => Letters::Symbols(order.to_vec()),
        },
        Some((from, basis)) => Letters::Sets(carried(&computed(from, tables), &basis)),
    };
    let conventions = Conventions {
        symbol: frame.symbol,
        letters,
        first: listed(&tables.first_points, setting).to_vec(),
    };
    positions(
        setting.operations(),
        &[],
        TranslationLattice::ZERO,
        &conventions,
    )
}

/// The first representatives of the special positions of a setting in letter order, `a` first,
/// carried into the setting whose basis in it is P: a vector x of that setting is P⁻¹·x here
/// (ITA 2016 eq. (1.5.1.4), p. 76).
fn carried<const N: usize>(
    printed: &[WyckoffPosition<N>],
    basis: &Matrix<i64, N>,
) -> Vec<FixedSet<N>> {
    let inverse = basis.unimodular_inverse().expect(SMALL);
    printed
        .iter()
        .skip(1)
        .rev()
        .filter(|p| p.letter() != 'o')
        .map(|p| {
            let along: Vec<[i64; N]> = directions(&p.coordinates()[0])
                .iter()
                .map(|d| {
                    *inverse
                        .checked_apply(&Vector::new(*d))
                        .expect(SMALL)
                        .components()
                })
                .collect();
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

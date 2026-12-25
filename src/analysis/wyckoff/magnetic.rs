//! The Wyckoff positions of a magnetic point group: those of its family group F, whose orbits of
//! points they are, since time reversal moves no point (ITA 2016 § 3.6.2.1, p. 852), each with the
//! site symmetry of the magnetic group and the magnetic moment at each of its coordinates, its
//! components along the basis vectors (`docs/process/conventions.md`, "Magnetic groups"). So are
//! those of a magnetic group with translations taken modulo the lattice of F, the lattice of its
//! conventional basis, modulo which a centring is an operation (`docs/process/conventions.md`,
//! "Groups with translations"): a white or grey group, a group F(D) whose subgroup D has the
//! translations of F, and one whose only anti-translations are centrings of F. A group with an
//! anti-translation that is a vector of the lattice of the conventional basis is taken modulo a
//! sublattice of index 2, whose orbits have other multiplicities, which these are not.

use super::symbol::{Symbol, magnetic_oriented_symbol};
use super::{DATA, WyckoffPosition, fixed_set};
use crate::analysis::elements::fixed::in_columns;
use crate::analysis::orbits::caller::fixes_every_point;
use crate::basis::Coordinates;
use crate::group::action;
use crate::group::translations::TranslationLattice;
use crate::math::Matrix;
use crate::math::normal_form::{nullspace, primitive_echelon};
use crate::op::{Magnetic, SymOp, TranslationPart};

/// A Wyckoff position of a magnetic point group: that of its family group, with the magnetic site
/// symmetry and the magnetic moment allowed at each of its points.
///
/// Time reversal moves no point, so that the letter, the multiplicity and the coordinates are those
/// of the family group. Given by [`Setting::wyckoff_positions`](crate::Setting::wyckoff_positions)
/// and [`Setting::wyckoff_position`](crate::Setting::wyckoff_position).
// ITA 2016 § 3.6.3.9 (p. 862) gives the positions of a magnetic group with their moments. Written
// by `serde` with the fields of a [`WyckoffPosition`], its operations those of the magnetic group,
// and its moments.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct MagneticWyckoffPosition<const N: usize> {
    position: &'static WyckoffPosition<N>,
    site_symmetry_symbol: Box<str>,
    site_symmetry_operations: Box<[usize]>,
    moments: Box<[Matrix<i64, N>]>,
}

impl<const N: usize> MagneticWyckoffPosition<N> {
    /// The Wyckoff letter, that of the position of the family group.
    #[must_use]
    pub fn letter(&self) -> char {
        self.position.letter()
    }

    /// The multiplicity: the number of equivalent points, that of the position of the family group.
    #[must_use]
    pub fn multiplicity(&self) -> usize {
        self.position.multiplicity()
    }

    /// The magnetic site symmetry as an oriented symbol, such as `4'..` or `m.m'2'`.
    ///
    /// It is that of the position of the family group ([`WyckoffPosition::site_symmetry_symbol`])
    /// with a prime on each element that is combined with time reversal. Where 1′ itself belongs to
    /// the site symmetry, as everywhere in a grey group, `1'` follows the symbol instead: `m.m21'`.
    #[must_use]
    pub fn site_symmetry_symbol(&self) -> &str {
        &self.site_symmetry_symbol
    }

    /// The coordinates of the points, those of the position of the family group.
    #[must_use]
    pub fn coordinates(&self) -> &[Coordinates<N>] {
        self.position.coordinates()
    }

    /// The operations of the site symmetry of the first coordinates: their indices in
    /// [`Setting::operations`](crate::Setting::operations), counted from 0 and ascending.
    ///
    /// They leave a point with these coordinates unchanged for every value of the parameters, with
    /// or without time reversal.
    #[must_use]
    pub fn site_symmetry_operations(&self) -> &[usize] {
        &self.site_symmetry_operations
    }

    /// The magnetic moment that the site symmetry allows at each of the
    /// [`coordinates`](Self::coordinates), in their order: a matrix M of integers for the moment
    /// M·(u, v, w), with free u, v, w.
    ///
    /// The rows are the components of the moment along the basis vectors a, b, c of the setting:
    /// the rows 1,0,0, 2,0,0 and 0,0,0 are the moment u,2u,0. The matrix is zero where no moment is
    /// allowed, as everywhere in a grey group. The moments at all coordinates belong together: that
    /// at a further one is the image of the first, with the same u, v, w.
    ///
    /// ```
    /// use symcrys::{Matrix, Setting};
    /// use symcrys::magnetic_point_groups::MagneticPointGroup;
    ///
    /// // In 6'm'm the mirror m through x,0,z keeps a moment normal to it, along a + 2b: u,2u,0.
    /// let setting: Setting<MagneticPointGroup> = "6'm'm".parse()?;
    /// let on_mirror = setting
    ///     .wyckoff_positions()
    ///     .iter()
    ///     .find(|p| p.coordinates()[0].to_string() == "x,0,z")
    ///     .expect("a position on the mirror");
    /// assert_eq!(on_mirror.moments()[0], Matrix::new([[1, 0, 0], [2, 0, 0], [0, 0, 0]]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    // At the first coordinates the moments m with θ·det(W)·W·m = m for each operation (W, θ) of the
    // site symmetry, θ = −1 with time reversal: an axial vector (ITC Vol. D § 1.5.1.1, p. 107) that
    // time inversion reverses (§ 1.5.2, p. 110). ITA 2016 § 3.6.3.9 (p. 862) gives the moments of
    // the positions of a magnetic group, and D. B. Litvin, _Magnetic Space Groups_ (2007), prints
    // them (`[u,2u,0]` at x,0,z in P6′m′m, No. 183.3.1417). Each parameter stands in the column of
    // its pivot (`docs/process/conventions.md`, "Magnetic groups").
    #[must_use]
    pub fn moments(&self) -> &[Matrix<i64, N>] {
        &self.moments
    }
}

/// The Wyckoff positions of a magnetic group of the catalogue taken modulo the lattice of the
/// conventional basis of its family group F (a point group, or a group whose only
/// anti-translations are centrings of F), in the order of those of F, `family`: its operations,
/// the first of them those of F in their order, each with its time reversal (as
/// [`FamilyGroupMap::correspondence`](crate::FamilyGroupMap::correspondence) maps them), the
/// lattice of F, and how the site symmetry of F is written.
///
/// # Panics
///
/// Where the first operations are not those of F in their order, so that one of them does not
/// carry the first coordinates of a position onto the coordinates it gave: a fault of the
/// crate's data.
pub(crate) fn magnetic_positions<const N: usize, W: TranslationPart<N>>(
    ops: &[SymOp<N, Magnetic, W>],
    lattice: &TranslationLattice<N>,
    family: &'static [WyckoffPosition<N>],
    symbol: Symbol<N>,
) -> Box<[MagneticWyckoffPosition<N>]> {
    family
        .iter()
        .map(|position| {
            let coordinates = position.coordinates();
            let site: Vec<usize> = if position.orbit().is_empty() {
                // The general position: the operations that fix every point.
                (0..ops.len())
                    .filter(|&i| fixes_every_point(&ops[i]))
                    .collect()
            } else {
                let set = fixed_set(&coordinates[0], lattice);
                action::stabiliser(ops, |op| set.is_fixed_by(op, lattice)).expect(DATA)
            };
            let first: Vec<([[i64; N]; N], bool)> = site
                .iter()
                .map(|&i| (*ops[i].linear_part().rows(), ops[i].has_time_reversal()))
                .collect();
            let moment = kept_moment(ops, &site);
            assert!(
                position
                    .carriers()
                    .iter()
                    .zip(coordinates)
                    .all(|(&i, c)| carries(&ops[i], &coordinates[0], c, lattice)),
                "the first operations of a magnetic group of the catalogue are those of its family \
                 group F in their order"
            );
            MagneticWyckoffPosition {
                position,
                site_symmetry_symbol: magnetic_oriented_symbol(symbol, &first).into(),
                // At each coordinate the image of the moment under the operation of F that
                // carries the first coordinates onto it, with its time reversal: any other that
                // does is the product with an operation of the site symmetry, which keeps it.
                moments: position
                    .carriers()
                    .iter()
                    .map(|&i| ops[i].moment_matrix().checked_mul(&moment).expect(DATA))
                    .collect(),
                site_symmetry_operations: site.into(),
            }
        })
        .collect()
}

/// Whether `op` carries the coordinates `first` onto `to`: W·L = L′ and W·c + w = c′ modulo the
/// lattice.
fn carries<const N: usize, W: TranslationPart<N>>(
    op: &SymOp<N, Magnetic, W>,
    first: &Coordinates<N>,
    to: &Coordinates<N>,
    lattice: &TranslationLattice<N>,
) -> bool {
    let reduce = |x| lattice.reduce(&x).expect(DATA);
    op.linear_part().checked_mul(&first.linear).expect(DATA) == to.linear
        && reduce(op.point(first.constant).expect(DATA)) == reduce(to.constant)
}

/// The moments that the operations `site` keep, θ·det(W)·W·m = m for each: the null space of
/// the rows of θ·det(W)·W − I, its basis in reduced echelon form, each vector in the column of its
/// pivot.
fn kept_moment<const N: usize, W: TranslationPart<N>>(
    ops: &[SymOp<N, Magnetic, W>],
    site: &[usize],
) -> Matrix<i64, N> {
    let equations: Vec<[i64; N]> = site
        .iter()
        .flat_map(|&i| {
            *ops[i]
                .moment_matrix()
                .checked_minus_identity()
                .expect(DATA)
                .rows()
        })
        .collect();
    in_columns(primitive_echelon(&nullspace(&equations)))
}

#[cfg(feature = "serde")]
impl<const N: usize> serde::Serialize for MagneticWyckoffPosition<N> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("MagneticWyckoffPosition", 6)?;
        s.serialize_field("letter", &self.letter())?;
        s.serialize_field("multiplicity", &self.multiplicity())?;
        s.serialize_field("site_symmetry_symbol", &self.site_symmetry_symbol)?;
        s.serialize_field("coordinates", self.coordinates())?;
        s.serialize_field("site_symmetry_operations", &self.site_symmetry_operations)?;
        s.serialize_field("moments", &self.moments)?;
        s.end()
    }
}

#[cfg(test)]
mod tests;

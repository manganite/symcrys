//! The Wyckoff positions of a magnetic point group: those of its family group F, whose orbits of
//! points they are, since time reversal moves no point (ITA 2016 § 3.6.2.1, p. 852), each with the
//! site symmetry of the magnetic group and the form of the magnetic moment at each of its
//! coordinates (`docs/conventions.md`, "Magnetic groups"). So are those of a magnetic group with
//! translations taken modulo the lattice of F, the lattice of its conventional basis, modulo which
//! a centring is an operation (`docs/conventions.md`, "Groups with translations"): a white or grey
//! group, a group F(D) whose subgroup D has the translations of F, and one whose only
//! anti-translations are centrings of F. A group with an anti-translation that is a vector of the
//! lattice of the conventional basis is taken modulo a sublattice of index 2, whose orbits have
//! other multiplicities, which these are not.

use super::symbol::{Symbol, magnetic_oriented_symbol};
use super::{DATA, WyckoffPosition, fixed_set};
use crate::analysis::orbits::caller::fixes_every_point;
use crate::cartesian::CartesianOp;
use crate::group::action;
use crate::group::translations::TranslationLattice;
use crate::lattice::Coordinates;
use crate::op::{Magnetic, SymOp, TranslationPart};
use crate::tensor::{TensorForm, moment_form};

/// One Wyckoff position of the points of a magnetic point group: a Wyckoff position of its family
/// group F, with its letter, multiplicity and coordinates, since time reversal moves no point; its
/// site symmetry is that of the magnetic group, the operations of F that fix the point with or
/// without time reversal, and at each coordinate the magnetic moment is the form of an axial
/// time-odd vector under the site symmetry there (ITC Vol. D § 1.5.2.4, p. 113). `N` is the
/// dimension. Written by `serde` with the fields of a [`WyckoffPosition`], its operations those of
/// the magnetic group, and its moments.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct MagneticWyckoffPosition<const N: usize> {
    position: &'static WyckoffPosition<N>,
    site_symmetry_symbol: Box<str>,
    site_symmetry_operations: Box<[usize]>,
    moments: Box<[TensorForm]>,
}

impl<const N: usize> MagneticWyckoffPosition<N> {
    /// The Wyckoff letter, that of the position of F.
    #[must_use]
    pub fn letter(&self) -> char {
        self.position.letter()
    }

    /// The number of equivalent points, that of the position of F: the site symmetry of the
    /// magnetic group is as many times larger than that of F as the group is.
    #[must_use]
    pub fn multiplicity(&self) -> usize {
        self.position.multiplicity()
    }

    /// The oriented site-symmetry symbol: that of the position of F
    /// ([`WyckoffPosition::site_symmetry_symbol`]) with a prime on each entry whose operation
    /// carries time reversal (`4'/m`, `m'.m'2`, `-1'`); a grey site group, which holds time
    /// reversal itself, written as the symbol of F with `1'` appended (`m.m21'`, `11'`).
    #[must_use]
    pub fn site_symmetry_symbol(&self) -> &str {
        &self.site_symmetry_symbol
    }

    /// The coordinates, those of the position of F ([`WyckoffPosition::coordinates`]).
    #[must_use]
    pub fn coordinates(&self) -> &[Coordinates<N>] {
        self.position.coordinates()
    }

    /// The 0-based indices into the operations of the setting of those that fix the first
    /// coordinates for every value of their parameters, with or without time reversal, ascending:
    /// the site symmetry of the position.
    #[must_use]
    pub fn site_symmetry_operations(&self) -> &[usize] {
        &self.site_symmetry_operations
    }

    /// The magnetic moments allowed at the coordinates, one form per coordinate in their order:
    /// the form of an axial time-odd vector under the site symmetry at that coordinate, in the
    /// Cartesian frame of the setting, as its tensor forms are given (a [`TensorForm`] of rank 1).
    /// A form with an empty basis where the moment vanishes: in a grey group, and where the site
    /// symmetry admits no moment.
    #[must_use]
    pub fn moments(&self) -> &[TensorForm] {
        &self.moments
    }
}

/// The Wyckoff positions of a magnetic group of the catalogue taken modulo the lattice of the
/// conventional basis of its family group F (a point group, or a group whose only
/// anti-translations are centrings of F), in
/// the order of those of F, `family`: its operations, their Cartesian operations, the lattice of
/// F, and how the site symmetry of F is written.
pub(crate) fn magnetic_positions<const N: usize, W: TranslationPart<N>>(
    ops: &[SymOp<N, Magnetic, W>],
    cartesian: &[CartesianOp<N, Magnetic>],
    lattice: &TranslationLattice<N>,
    family: &'static [WyckoffPosition<N>],
    symbol: Symbol<N>,
) -> Box<[MagneticWyckoffPosition<N>]> {
    family
        .iter()
        .map(|position| {
            let mut sites: Vec<Vec<usize>> = position
                .coordinates()
                .iter()
                .map(|c| {
                    if position.orbit().is_empty() {
                        // The general position: the operations that fix every point.
                        (0..ops.len())
                            .filter(|&i| fixes_every_point(&ops[i]))
                            .collect()
                    } else {
                        let set = fixed_set(c, lattice);
                        action::stabiliser(ops, |op| set.is_fixed_by(op, lattice)).expect(DATA)
                    }
                })
                .collect();
            let first: Vec<([[i64; N]; N], bool)> = sites[0]
                .iter()
                .map(|&i| (*ops[i].linear_part().rows(), ops[i].has_time_reversal()))
                .collect();
            MagneticWyckoffPosition {
                position,
                site_symmetry_symbol: magnetic_oriented_symbol(symbol, &first).into(),
                moments: sites.iter().map(|s| moment_form(cartesian, s)).collect(),
                site_symmetry_operations: sites.swap_remove(0).into(),
            }
        })
        .collect()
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

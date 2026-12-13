//! The magnetic superfamily of a crystallographic group F (ITA 2016 § 3.6.2.1, p. 852): F
//! itself, the grey group F1′ = F × 1′ and the black-and-white groups F(D) = D + (F − D)1′ for
//! the subgroups D of index 2 of F, each built from the generators of F by one construction, in
//! every dimension. The construction is written for operations with or without translations. A
//! group with translations has its lattice translations and centrings among the generators of F,
//! so that the assignment of F(D) gives each its time reversal: D has the translations of F, or
//! half of them, the others then anti-translations, combined with time reversal.

use crate::error::{Error, Result};
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group};
use crate::math::{Matrix, Vector};
use crate::op::{AffineOp, Magnetic, NonMagnetic, SymOp, TranslationPart};

/// A group of the magnetic superfamily of F, given by F and, for F(D), the time-reversal
/// assignment of the generators of F (`GUIDE.md` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Member<'a> {
    /// F itself: no operation is combined with time reversal.
    White,
    /// F1′: the generators of F, then time reversal 1′.
    Grey,
    /// F(D): for each generator of F, in their order, whether it is combined with time reversal.
    /// The generators combined with it lie outside D, the others in D, so that D is the kernel of
    /// the homomorphism of F onto {1, 1′} that the assignment defines.
    BlackWhite(&'a [bool]),
}

impl Member<'_> {
    /// The order of the group, that of F given: |F| for F and F(D), 2|F| for F1′.
    pub(crate) fn order(self, family: usize) -> usize {
        match self {
            Member::White | Member::BlackWhite(_) => family,
            Member::Grey => 2 * family,
        }
    }
}

/// The generators of the group `member` of the superfamily of F, from the generators of F in
/// their order: each with its time reversal, and for F1′ time reversal 1′ last.
///
/// # Panics
///
/// Where the time-reversal assignment of F(D) has not one entry per generator, a fault of the
/// crate's data.
pub(crate) fn generators<const N: usize, W: TranslationPart<N>>(
    family: &[SymOp<N, NonMagnetic, W>],
    member: Member<'_>,
) -> Box<[SymOp<N, Magnetic, W>]> {
    let with = |g: &SymOp<N, NonMagnetic, W>, reversed| g.with_time_reversal(Magnetic(reversed));
    match member {
        Member::White => family.iter().map(|g| with(g, false)).collect(),
        Member::Grey => family
            .iter()
            .map(|g| with(g, false))
            .chain([SymOp::<N, NonMagnetic, W>::identity().with_time_reversal(Magnetic(true))])
            .collect(),
        Member::BlackWhite(reversed) => {
            assert_eq!(
                reversed.len(),
                family.len(),
                "the time-reversal assignment of a black-and-white group has one entry per \
                 generator of its family group"
            );
            family
                .iter()
                .zip(reversed)
                .map(|(g, &reversed)| with(g, reversed))
                .collect()
        }
    }
}

/// The group `member` of the magnetic superfamily of a group F with translations, taken modulo
/// the lattice of its translations without time reversal: for F, F1′ and an F(D) whose D has the
/// translations of F their lattice L_F, for an F(D) whose D has half of them the sublattice L_D
/// of index 2, the other translations of F then anti-translations (ITA 2016 § 3.6.2.1, p. 852).
/// The generators of F are those of [`generators`], the lattice translations and centrings of F
/// among them, each with its time reversal.
///
/// Twice a translation of F is a translation without time reversal, so the group is first
/// closed modulo 2L_F, where it is finite; its translations without time reversal that lie in
/// L_F span L_D with 2L_F.
///
/// # Errors
///
/// [`Error::OrderExceeded`] where the group modulo 2L_F has more than `bound` operations;
/// [`Error::Overflow`] where a value does not fit; [`Error::InvalidInput`] where the linear part
/// of a generator does not keep the lattice.
// Not used outside the tests yet: no family with translations has magnetic groups.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn with_translations<const N: usize>(
    family: &[AffineOp<N>],
    lattice: &TranslationLattice<N>,
    member: Member<'_>,
    bound: usize,
) -> Result<Group<AffineLaw<N, Magnetic>>> {
    const OPERATION: &str = "magnetic group with translations";
    let generators = generators(family, member);
    let mut spanning: Vec<Vector<i64, N>> = lattice
        .basis()
        .iter()
        .map(|b| {
            let mut twice = [0; N];
            for (t, &x) in twice.iter_mut().zip(b.components()) {
                *t = x.checked_mul(2).ok_or(Error::Overflow {
                    operation: OPERATION,
                })?;
            }
            Ok(Vector::new(twice))
        })
        .collect::<Result<_>>()?;
    let coarse = Group::from_generators(
        AffineLaw::new(TranslationLattice::new(&spanning)?),
        &generators,
        bound,
    )?;
    for e in coarse.elements() {
        let t = e.translation_vector();
        if !e.has_time_reversal()
            && *e.linear_part() == Matrix::identity()
            && lattice.contains(&t)?
        {
            // A vector of the lattice of F has integer components.
            spanning.push(Vector::new(t.components().map(|x| x.numer())));
        }
    }
    Group::from_generators(
        AffineLaw::new(TranslationLattice::new(&spanning)?),
        &generators,
        bound,
    )
}

#[cfg(test)]
mod tests;

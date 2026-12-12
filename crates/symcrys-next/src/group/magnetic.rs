//! The magnetic superfamily of a crystallographic group F (ITA 2016 § 3.6.2.1, p. 852): F
//! itself, the grey group F1′ = F × 1′ and the black-and-white groups F(D) = D + (F − D)1′ for
//! the subgroups D of index 2 of F, each built from the generators of F by one construction, in
//! every dimension. The construction is written for operations with or without translations; it
//! builds the groups F(D) whose D has the translations of F, which are all of them for a point
//! group.

use crate::op::{Magnetic, NonMagnetic, SymOp, TranslationPart};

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

#[cfg(test)]
mod tests;

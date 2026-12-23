//! The symmetry elements of the operations of a point group and the symmetry directions of its
//! lattice, in the basis of a setting and exactly: the axis of an operation is the lattice direction
//! its rotation part keeps, and an axis is normal to another where the twofold rotation about it
//! reverses the other.

use super::classification::{PointClass, classify};
use crate::basis::indices::reduce_indices;
use crate::op::{PointOp, TimeReversal};

pub(crate) mod fixed;

/// An operation of a point group as a symmetry element: its classification and its time reversal.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Element<const N: usize> {
    /// The classification of the operation.
    pub(crate) class: PointClass<N>,
    /// Whether it is combined with time reversal.
    pub(crate) reversed: bool,
}

impl<const N: usize> Element<N> {
    /// Whether it is a rotation (determinant 1).
    pub(crate) fn proper(&self) -> bool {
        self.class.is_proper()
    }

    /// The n of n or n̄: the order of its rotation part, 2 for a reflection.
    pub(crate) fn order(&self) -> u8 {
        self.class.n
    }

    /// The direction of the axis (for a reflection its normal) as a lattice vector, with coprime
    /// components and the first non-zero one positive; none for the identity, the inversion and a
    /// rotation of the plane.
    pub(crate) fn axis(&self) -> Option<[i64; N]> {
        self.class.axis
    }

    /// Whether the element is a twofold rotation, or a reflection, whose axis is normal to `c`:
    /// its rotation part reverses `c`.
    pub(crate) fn is_normal_to(&self, c: [i64; N]) -> bool {
        self.order() == 2 && self.class.reverses(&c)
    }
}

/// The elements of the operations of a finite point group (catalogue data): each of finite order,
/// crystallographic, with small entries.
pub(crate) fn elements<const N: usize, T: TimeReversal>(
    operations: &[PointOp<N, T>],
) -> Vec<Element<N>> {
    operations
        .iter()
        .map(|op| {
            let class = classify(op.linear_part())
                .expect("an operation of a point group of the catalogue is crystallographic");
            Element {
                class,
                reversed: op.has_time_reversal(),
            }
        })
        .collect()
}

/// The symmetry elements along a direction, as [`direction`] gives it: the highest order of a
/// rotation, the highest order n ≥ 3 of a rotoinversion n̄, and whether a mirror is normal to it.
pub(crate) fn orders_along<const N: usize>(
    elements: &[Element<N>],
    direction: [i64; N],
) -> (Option<u8>, Option<u8>, bool) {
    let along = |proper: bool| {
        elements
            .iter()
            .filter(move |e| e.proper() == proper && e.axis() == Some(direction))
            .map(Element::order)
    };
    (
        along(true).max(),
        along(false).filter(|&n| n >= 3).max(),
        along(false).any(|n| n == 2),
    )
}

/// A lattice direction with coprime components, the first non-zero one positive.
pub(crate) fn direction<const N: usize>(v: [i64; N]) -> [i64; N] {
    let reduced =
        reduce_indices(v).expect("a direction of a point group is a small non-zero vector");
    let sign = reduced.iter().find(|&&x| x != 0).map_or(1, |x| x.signum());
    reduced.map(|x| sign * x)
}

#[cfg(test)]
mod tests;

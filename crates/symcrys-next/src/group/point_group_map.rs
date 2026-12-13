//! The point group of a group with translations as the map (W, w) ↦ W, in every dimension: the
//! image of the homomorphism onto the linear parts, with the correspondence between the operations
//! of the group and those of its point group, and with it the one-to-one correspondence between
//! the operations of the point group and the cosets of the translations (ITA 2016 § 1.3.3,
//! pp. 28–30).

use crate::op::{AffineOp, PointOp, TimeReversal};

/// The image of the operations of a group modulo its lattice under (W, w, θ) ↦ (W, θ): the
/// distinct linear parts with their time reversal, in the order in which the operations first
/// reach them, and for each operation the index of its image. Without time reversal the point
/// group (ITA 2016 § 1.3.3, pp. 28–30); with it the magnetic point group, grey for a group with
/// anti-translations (ITA 2016 § 3.6.2.1, p. 852).
pub(crate) fn linear_parts<const N: usize, T: TimeReversal>(
    elements: &[AffineOp<N, T>],
) -> (Vec<PointOp<N, T>>, Vec<usize>) {
    let mut operations: Vec<PointOp<N, T>> = Vec::new();
    let correspondence = elements
        .iter()
        .map(|op| {
            let w = op.linear_part();
            operations
                .iter()
                .position(|p| p.linear_part() == w && p.time_reversal() == op.time_reversal())
                .unwrap_or_else(|| {
                    operations.push(
                        PointOp::new(*w, (), op.time_reversal())
                            .expect("an element of a group has a unimodular linear part"),
                    );
                    operations.len() - 1
                })
        })
        .collect();
    (operations, correspondence)
}

/// The point group of a group with translations and the map onto it, (W, w) ↦ W: the operations
/// of the point group, the matrices W in the basis of the group, and for each operation of the
/// group the one it is mapped onto. The operations of the group with one linear part are a coset
/// of its translations; each operation of the point group has one coset.
///
/// The point group answers the questions of lattice directions and faces of the group
/// ([`site_symmetry`](Self::site_symmetry), [`orbit`](Self::orbit)): they depend on the linear
/// parts alone.
///
/// ```
/// use symcrys_next::Uvw;
/// use symcrys_next::plane_groups::PlaneGroup;
///
/// // c2mm: four linear parts, each the part of two operations modulo ℤ².
/// let c2mm = PlaneGroup::C2mm.default_setting();
/// let map = c2mm.point_group_map();
/// assert_eq!(map.operations().len(), 4);
/// assert_eq!(map.correspondence(), [0, 1, 2, 3, 0, 1, 2, 3]);
/// assert_eq!(map.coset(2).collect::<Vec<_>>(), [2, 6]);
/// // The direction [01] lies on the mirror line x = 0, the operation −x, y.
/// assert_eq!(map.site_symmetry(Uvw([0, 1]))?.operations, [0, 2]);
/// # Ok::<(), symcrys_next::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct PointGroupMap<const N: usize> {
    operations: Box<[PointOp<N>]>,
    correspondence: Box<[usize]>,
}

impl<const N: usize> PointGroupMap<N> {
    /// The map of the operations of a group modulo its lattice: the distinct linear parts in the
    /// order in which the operations first reach them.
    pub(crate) fn of(elements: &[AffineOp<N>]) -> Self {
        let (operations, correspondence) = linear_parts(elements);
        Self {
            operations: operations.into(),
            correspondence: correspondence.into(),
        }
    }

    /// The operations of the point group, the matrices W in the basis of the group, in the order
    /// in which the operations of the group first reach them. For a setting of the catalogue they
    /// are the operations of the setting of its point group, in their order.
    #[must_use]
    pub fn operations(&self) -> &[PointOp<N>] {
        &self.operations
    }

    /// For each operation of the group, in its order, the 0-based index into
    /// [`operations`](Self::operations) of its linear part.
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }

    /// The coset of the translations that the operation `index` of the point group corresponds
    /// to: the 0-based indices of the operations of the group with that linear part, in their
    /// order; none for an index that is no operation of the point group.
    pub fn coset(&self, index: usize) -> impl Iterator<Item = usize> + '_ {
        self.correspondence
            .iter()
            .enumerate()
            .filter(move |&(_, &i)| i == index)
            .map(|(g, _)| g)
    }
}

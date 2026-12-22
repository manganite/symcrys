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
pub(crate) fn point_images<const N: usize, T: TimeReversal>(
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

/// The point group of a group with translations, with the map of the operations onto it, (W, w) ↦
/// W.
///
/// Each operation of the group has an operation of the point group as its linear part. The
/// operations with the same linear part differ by a translation, in a centred cell by the centring
/// translations; they are a coset of the translations. The point group answers the questions on
/// lattice directions and faces, which depend on the linear parts alone
/// ([`site_symmetry`](Self::site_symmetry), [`orbit`](Self::orbit)). Given by
/// [`Setting::point_group_map`](crate::Setting::point_group_map) and
/// [`AffineGroup::point_group_map`](crate::AffineGroup::point_group_map).
///
/// ```
/// use symcrys::Uvw;
/// use symcrys::plane_groups::PlaneGroup;
///
/// // c2mm: four linear parts, each the part of two operations modulo ℤ².
/// let c2mm = PlaneGroup::C2mm.standard_setting();
/// let map = c2mm.point_group_map();
/// assert_eq!(map.operations().len(), 4);
/// assert_eq!(map.correspondence(), [0, 1, 2, 3, 0, 1, 2, 3]);
/// assert_eq!(map.coset(2).collect::<Vec<_>>(), [2, 6]);
/// // The direction [01] lies on the mirror line x = 0, the operation −x, y.
/// assert_eq!(map.site_symmetry(Uvw([0, 1]))?.operations, [0, 2]);
/// # Ok::<(), symcrys::Error>(())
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
        let (operations, correspondence) = point_images(elements);
        Self {
            operations: operations.into(),
            correspondence: correspondence.into(),
        }
    }

    /// The operations of the point group, in the basis of the group.
    ///
    /// They stand in the order in which the operations of the group first have them as linear
    /// parts; for a setting that is the order of the operations of its point group.
    #[must_use]
    pub fn operations(&self) -> &[PointOp<N>] {
        &self.operations
    }

    /// For each operation of the group, in its order, the index of its linear part in
    /// [`operations`](Self::operations).
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }

    /// The operations of the group whose linear part is the operation `index` of the point group,
    /// by their indices, ascending; none for an index beyond the point group.
    ///
    /// They are one coset of the translations: one operation in a primitive cell, two in the
    /// centred cell `c`.
    pub fn coset(&self, index: usize) -> impl Iterator<Item = usize> + '_ {
        self.correspondence
            .iter()
            .enumerate()
            .filter(move |&(_, &i)| i == index)
            .map(|(g, _)| g)
    }
}

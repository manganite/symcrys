//! A caller's exact operations of a group with the lattice of translations ℤᴺ, as a group: closed
//! modulo the lattice once, then asked for its site symmetry, orbits, descriptions and
//! identification (in [`analysis`](crate::analysis)).

use super::translations::TranslationLattice;
use super::{AffineLaw, Group, PointGroupMap};
use crate::analysis::elements::fixed::{FixedSet, special_sets};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::op::{AffineOp, NonMagnetic};
use crate::tolerances::CALLER_GROUP_ORDER;
use std::collections::HashSet;
use std::sync::OnceLock;

/// The operation of an error of a caller's group, which the public method that builds it names
/// after itself.
const OPERATION: &str = "group of a caller";

/// A group with translations made from a list of its operations, such as the operations of a
/// pattern, in a basis of its lattice.
///
/// The lattice is that of the basis: two operations whose translation parts differ by integers are
/// the same element. A centring is given by its translations, `x+1/2,y+1/2`. The translation parts
/// are fractions; those in floating point are read by [`AffineOp::read`](crate::SymOp::read).
/// Questions on lattice directions and faces are asked of its point group
/// ([`point_group_map`](Self::point_group_map)).
///
/// ```
/// use symcrys::{AffineGroup, AffineOp, Matrix, NonMagnetic, Rational, Vector};
///
/// // A glide reflection x+1/2,-y generates pg, two operations modulo ℤ².
/// let half = Rational::new(1, 2)?;
/// let glide = AffineOp::new(
///     Matrix::new([[1, 0], [0, -1]]),
///     Vector::new([half, Rational::ZERO]),
///     NonMagnetic,
/// )?;
/// let group = AffineGroup::new(&[glide])?;
/// assert_eq!(group.reduced_operations().len(), 2);
/// assert!(!group.is_complete());
/// # Ok::<(), symcrys::Error>(())
/// ```
///
/// Two groups are equal where they were made from the same list of operations.
#[derive(Clone)]
#[must_use]
pub struct AffineGroup<const N: usize> {
    operations: Box<[AffineOp<N>]>,
    group: Group<AffineLaw<N, NonMagnetic>>,
    point_group_map: PointGroupMap<N>,
    complete: bool,
    /// The fixed sets of the site-symmetry groups modulo ℤᴺ with the orders of the site-symmetry
    /// groups, computed on the first point in floating point.
    special: OnceLock<Box<[(FixedSet<N>, usize)]>>,
}

impl<const N: usize> std::fmt::Debug for AffineGroup<N> {
    /// The group without the fixed sets computed on demand.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AffineGroup")
            .field("operations", &self.operations)
            .field("group", &self.group)
            .field("point_group_map", &self.point_group_map)
            .field("complete", &self.complete)
            .finish_non_exhaustive()
    }
}

impl<const N: usize> PartialEq for AffineGroup<N> {
    /// Two groups are equal where the caller gave the same operations.
    fn eq(&self, other: &Self) -> bool {
        self.operations == other.operations
    }
}

impl<const N: usize> AffineGroup<N> {
    /// The group that the operations generate: from its generators, or from all of its operations.
    ///
    /// Where the list holds every element of the group once, the elements
    /// ([`reduced_operations`](Self::reduced_operations)) keep its order, and so do the indices of
    /// a site symmetry or an orbit. Otherwise the elements are the identity, the operations of the
    /// list that are new, and then their products. An empty list gives the group `1`.
    ///
    /// # Errors
    ///
    /// [`Error::OrderExceeded`] for a group of more than 240 elements ([`CALLER_GROUP_ORDER`]): an
    /// infinite group, as `x+y,y` generates it, a translation with a large denominator, or a group
    /// of high order in the basis of a supercell;
    /// [`Error::Overflow`] where an entry of a product does not fit.
    pub fn new(operations: &[AffineOp<N>]) -> Result<Self> {
        crate::error::named("AffineGroup::new", || {
            for op in operations {
                finite_order(op.linear_part())?;
            }
            let law = AffineLaw::new(TranslationLattice::full());
            match Group::from_elements(law.clone(), operations, CALLER_GROUP_ORDER) {
                Ok(group) => {
                    return Ok(Self {
                        operations: operations.into(),
                        point_group_map: PointGroupMap::of(group.elements()),
                        group,
                        complete: true,
                        special: OnceLock::new(),
                    });
                }
                Err(Error::NotGroup { .. } | Error::OrderExceeded { .. }) => {}
                Err(e) => return Err(e),
            }
            let elements = close(&law, operations)?;
            let group = Group::from_elements(law, &elements, CALLER_GROUP_ORDER)?;
            Ok(Self {
                operations: operations.into(),
                point_group_map: PointGroupMap::of(group.elements()),
                group,
                complete: false,
                special: OnceLock::new(),
            })
        })
    }

    /// The operations from which the group was made, as they were given.
    #[must_use]
    pub fn operations(&self) -> &[AffineOp<N>] {
        &self.operations
    }

    /// The elements of the group, each once, with the components of its translation part in \[0,
    /// 1).
    ///
    /// They stand in the order of the list from which the group was made where that is the whole
    /// group, and otherwise as [`new`](Self::new) states. The indices of a site symmetry or an
    /// orbit of a point refer to them.
    #[must_use]
    pub fn reduced_operations(&self) -> &[AffineOp<N>] {
        self.group.elements()
    }

    /// Whether the list from which the group was made holds every element of the group once, so
    /// that the elements keep its order.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// The point group and the map of the elements onto it, (W, w) ↦ W; the site symmetry and the
    /// orbit of a lattice direction or a face are asked of it.
    #[must_use]
    pub fn point_group_map(&self) -> &PointGroupMap<N> {
        &self.point_group_map
    }

    /// The group, for the analyses.
    pub(crate) fn group(&self) -> &Group<AffineLaw<N, NonMagnetic>> {
        &self.group
    }

    /// The fixed sets of the site-symmetry groups other than the identity modulo ℤᴺ, each with the
    /// order of its site-symmetry group, computed once.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a flat, an image or a lattice translation does not fit.
    pub(crate) fn special_sets(&self) -> Result<&[(FixedSet<N>, usize)]> {
        if let Some(sets) = self.special.get() {
            return Ok(sets);
        }
        let sets = special_sets(&self.group, self.group.law().lattice())?;
        Ok(self.special.get_or_init(|| sets.into()))
    }
}

/// Refuses a linear part of infinite order, whose powers grow without bound. One of the first six
/// powers is the identity for a matrix of finite order (its order is 1, 2, 3, 4 or 6 in every
/// dimension up to 3), and a power that does not fit is one of infinite order: the powers of a
/// matrix of finite order are among its first five, which fit where the group does.
fn finite_order<const N: usize>(w: &Matrix<i64, N>) -> Result<()> {
    let infinite = Error::OrderExceeded {
        operation: OPERATION,
        bound: CALLER_GROUP_ORDER,
    };
    let mut power = *w;
    for k in 1..=6 {
        if power == Matrix::identity() {
            return Ok(());
        }
        if k < 6 {
            power = power.checked_mul(w).map_err(|_| infinite.clone())?;
        }
    }
    Err(infinite)
}

/// The closure of the operations modulo the law's lattice: the identity, the operations that are
/// new, then the products of two elements in the order in which they are found.
///
/// A closure of its own beside [`Group::from_generators`], for two reasons. The order of the list,
/// which [`AffineGroup::new`] states: the operations of the caller that are new come before every
/// product, in their order, where that function lists the group coset by coset, ITA's order from
/// ITA's selected generators. And the refusal of an infinite group: each product is tested for a
/// linear part of infinite order ([`finite_order`]) before its powers grow, so that the group is
/// refused as [`Error::OrderExceeded`], where that function, whose generators are of the catalogue,
/// multiplies on until an entry overflows or the bound is reached.
fn close<const N: usize>(
    law: &AffineLaw<N, NonMagnetic>,
    operations: &[AffineOp<N>],
) -> Result<Vec<AffineOp<N>>> {
    use super::Law;
    let mut elements = vec![law.identity()];
    let mut seen: HashSet<AffineOp<N>> = elements.iter().copied().collect();
    for op in operations {
        law.admit(op)?;
        let op = law.canonical(op)?;
        if seen.insert(op) {
            // The bound before any product: a list of many distinct elements is refused at once.
            push_within_bound(&mut elements, op)?;
        }
    }
    // Every pair (a, b) with a or b new since the last pass.
    let mut done = 0;
    while done < elements.len() {
        let end = elements.len();
        for i in 0..end {
            for j in 0..end {
                if i < done && j < done {
                    continue;
                }
                let p = law.product(&elements[i], &elements[j])?;
                if seen.insert(p) {
                    // A product of operations of finite order can have infinite order.
                    finite_order(p.linear_part())?;
                    push_within_bound(&mut elements, p)?;
                }
            }
        }
        done = end;
    }
    Ok(elements)
}

/// Adds an element, or refuses a group of more than [`CALLER_GROUP_ORDER`] elements.
fn push_within_bound<const N: usize>(
    elements: &mut Vec<AffineOp<N>>,
    element: AffineOp<N>,
) -> Result<()> {
    if elements.len() >= CALLER_GROUP_ORDER {
        return Err(Error::OrderExceeded {
            operation: OPERATION,
            bound: CALLER_GROUP_ORDER,
        });
    }
    elements.push(element);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::AffineGroup;
    use crate::error::Error;
    use crate::math::{Matrix, Rational, Vector};
    use crate::op::{AffineOp, NonMagnetic};
    use crate::tolerances::CALLER_GROUP_ORDER;

    fn op(w: [[i64; 2]; 2], t: [(i64, i64); 2]) -> AffineOp<2> {
        AffineOp::new(
            Matrix::new(w),
            Vector::new(t.map(|(n, d)| Rational::new(n, d).unwrap())),
            NonMagnetic,
        )
        .unwrap()
    }

    const I: [[i64; 2]; 2] = [[1, 0], [0, 1]];

    #[test]
    fn a_complete_list_keeps_its_order_and_a_partial_one_is_closed() {
        let two = op([[-1, 0], [0, -1]], [(0, 1), (0, 1)]);
        let mirror = op([[-1, 0], [0, 1]], [(1, 2), (0, 1)]);
        let glide = op([[1, 0], [0, -1]], [(1, 2), (0, 1)]);
        let complete = [two, glide, op(I, [(0, 1), (0, 1)]), mirror];
        let group = AffineGroup::new(&complete).unwrap();
        assert!(group.is_complete());
        assert_eq!(group.reduced_operations(), &complete);
        // Generators: the identity first, the new operations, then their products.
        let group = AffineGroup::new(&[mirror, two]).unwrap();
        assert!(!group.is_complete());
        assert_eq!(
            group.reduced_operations()[..3],
            [op(I, [(0, 1), (0, 1)]), mirror, two]
        );
        assert_eq!(group.reduced_operations().len(), 4);
        // A translation by a lattice vector is reduced, so the list with it is complete.
        let shifted = op([[-1, 0], [0, -1]], [(2, 1), (-3, 1)]);
        let group = AffineGroup::new(&[op(I, [(0, 1), (0, 1)]), shifted]).unwrap();
        assert!(group.is_complete());
        assert_eq!(group.operations()[1], shifted);
        assert_eq!(group.reduced_operations()[1], two);
    }

    #[test]
    fn the_empty_list_is_the_group_one_and_a_duplicate_is_closed_away() {
        let group = AffineGroup::new(&[]).unwrap();
        assert_eq!(group.reduced_operations(), &[op(I, [(0, 1), (0, 1)])]);
        assert!(!group.is_complete());
        let twice = [op(I, [(0, 1), (0, 1)]), op(I, [(1, 1), (0, 1)])];
        let group = AffineGroup::new(&twice).unwrap();
        assert!(!group.is_complete());
        assert_eq!(group.reduced_operations().len(), 1);
    }

    #[test]
    fn translations_of_any_denominator_count_up_to_the_bound() {
        let third = op(I, [(1, 3), (0, 1)]);
        assert_eq!(
            AffineGroup::new(&[third])
                .unwrap()
                .reduced_operations()
                .len(),
            3
        );
        let fine = op(I, [(1, 241), (0, 1)]);
        assert_eq!(
            AffineGroup::new(&[fine]).map(|_| ()),
            Err(Error::OrderExceeded {
                operation: "AffineGroup::new",
                bound: CALLER_GROUP_ORDER
            })
        );
        // A shear of a large entry, whose square does not fit, is refused as infinite too.
        for infinite in [
            [[2, 1], [1, 1]],
            [[600, 1], [-1, 0]],
            [[3_037_000_500, 1], [-1, 0]],
            [[1, 1 << 62], [0, 1]],
            [[-1, 1 << 62], [0, -1]],
        ] {
            assert_eq!(
                AffineGroup::new(&[op(infinite, [(0, 1), (0, 1)])]).map(|_| ()),
                Err(Error::OrderExceeded {
                    operation: "AffineGroup::new",
                    bound: CALLER_GROUP_ORDER
                }),
                "{infinite:?}"
            );
        }
        // Two reflections whose product has infinite order.
        let reflections = [
            op([[0, 1], [1, 0]], [(0, 1), (0, 1)]),
            op([[-1, 0], [5, 1]], [(0, 1), (0, 1)]),
        ];
        assert_eq!(
            AffineGroup::new(&reflections).map(|_| ()),
            Err(Error::OrderExceeded {
                operation: "AffineGroup::new",
                bound: CALLER_GROUP_ORDER
            })
        );
        let shear = op([[1, 1], [0, 1]], [(0, 1), (0, 1)]);
        assert_eq!(
            AffineGroup::new(&[shear]).map(|_| ()),
            Err(Error::OrderExceeded {
                operation: "AffineGroup::new",
                bound: CALLER_GROUP_ORDER
            })
        );
    }

    #[test]
    fn a_space_group_fits_in_its_conventional_cell_but_not_in_every_supercell() {
        // The 48 operations of m-3m with the translations of a lattice cF, 4 modulo the
        // conventional cell, make the 192 of Fm-3m, the most of a space group. With 1/2 along x
        // the images under the threefold axes give 1/2 along y and z: 8 translations and 8 · 48 =
        // 384 operations, those of Pm-3m in the cell of twice the edges.
        use crate::catalogue::CrystalClass;
        let with = |centring: &[[(i64, i64); 3]]| {
            let point = CrystalClass::MBar3M.standard_setting().operations();
            let linear = point.iter().map(|o| (*o.linear_part(), [(0, 1); 3]));
            let translations = centring.iter().map(|&t| (Matrix::identity(), t));
            let list: Vec<AffineOp<3>> = linear
                .chain(translations)
                .map(|(w, t)| {
                    let t = Vector::new(t.map(|(n, d)| Rational::new(n, d).unwrap()));
                    AffineOp::new(w, t, NonMagnetic).unwrap()
                })
                .collect();
            AffineGroup::new(&list).map(|group| group.reduced_operations().len())
        };
        assert_eq!(
            with(&[[(0, 1), (1, 2), (1, 2)], [(1, 2), (0, 1), (1, 2)]]),
            Ok(192)
        );
        assert_eq!(
            with(&[[(1, 2), (0, 1), (0, 1)]]),
            Err(Error::OrderExceeded {
                operation: "AffineGroup::new",
                bound: CALLER_GROUP_ORDER
            })
        );
    }

    #[test]
    fn a_long_list_of_distinct_elements_is_refused_before_its_products() {
        // The 10⁴ translations k/10⁴ along x, a complete group far beyond the bound: refused
        // while the list is read, not after 10⁸ products.
        let n = 10_000;
        let list: Vec<_> = (0..n).map(|k| op(I, [(k, n), (0, 1)])).collect();
        let start = std::time::Instant::now();
        assert_eq!(
            AffineGroup::new(&list).map(|_| ()),
            Err(Error::OrderExceeded {
                operation: "AffineGroup::new",
                bound: CALLER_GROUP_ORDER
            })
        );
        assert!(start.elapsed().as_secs_f64() < 2.0, "{:?}", start.elapsed());
    }

    #[test]
    fn a_clone_is_the_same_group() {
        let group = AffineGroup::new(&[op([[0, -1], [1, 0]], [(0, 1), (0, 1)])]).unwrap();
        let clone = group.clone();
        assert_eq!(clone, group);
        assert_eq!(clone.reduced_operations(), group.reduced_operations());
    }
}

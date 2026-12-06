//! The construction of a group with translations of the catalogue, in any dimension: from its
//! lattice of translations, its centring translations and its selected generators (W, w), the
//! data of its family.

use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group, Law, PointGroupMap};
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};

/// The operations of the catalogue have small entries.
const DATA: &str = "the operations of a group of the catalogue have small entries";

/// The generators of a setting of a group with translations and the group they generate.
pub(crate) struct AffineSetting<const N: usize> {
    /// The centring translations as operations (I, t), then the selected generators.
    pub(crate) generators: Box<[AffineOp<N>]>,
    /// The operations modulo the lattice: the general position, in ITA's order, then for each
    /// centring translation, in its order, the general position shifted by it.
    pub(crate) group: Group<AffineLaw<N, NonMagnetic>>,
    /// The point group and the map of the operations onto it.
    pub(crate) point_group_map: PointGroupMap<N>,
}

impl<const N: usize> AffineSetting<N> {
    /// The group of the selected generators modulo `lattice`, with the copies of its general
    /// position shifted by each centring translation, of at most `bound` operations: the general
    /// position in the order of ITA's rule (ITA 2016 § 1.4.3, p. 60), then the copies, as ITA
    /// prints the sets "t +" of a centred group (for the plane groups ITA 2016 Chapter 2.2,
    /// pp. 176–192).
    ///
    /// # Panics
    ///
    /// Where the generators and centring translations generate no group of that bound modulo the
    /// lattice, a fault of the crate's data.
    pub(crate) fn generated(
        lattice: TranslationLattice<N>,
        centring: &[Vector<Rational, N>],
        selected: &[AffineOp<N>],
        bound: usize,
    ) -> Self {
        let law = AffineLaw::new(lattice);
        let general = Group::from_generators(law.clone(), selected, bound).expect(
            "the selected generators of a group of the catalogue generate it modulo its lattice",
        );
        if centring.is_empty() {
            // The group generated keeps the indices of its generators.
            return Self {
                generators: selected.into(),
                point_group_map: PointGroupMap::of(general.elements()),
                group: general,
            };
        }
        let shifts: Vec<_> = centring
            .iter()
            .map(|&t| AffineOp::new(Matrix::identity(), t, NonMagnetic).expect(DATA))
            .collect();
        let mut elements = general.elements().to_vec();
        for shift in &shifts {
            for op in general.elements() {
                elements.push(law.canonical(&shift.compose(op).expect(DATA)).expect(DATA));
            }
        }
        let group = Group::from_elements(law, &elements, bound)
            .expect("the general position with its centred copies is a group modulo the lattice");
        Self {
            generators: shifts.into_iter().chain(selected.iter().copied()).collect(),
            point_group_map: PointGroupMap::of(group.elements()),
            group,
        }
    }
}

//! The symmetry elements of the operations of a point group and the symmetry directions of its
//! lattice, in the basis of a setting and exactly: the axis of an operation is the lattice direction
//! its rotation part keeps, and an axis is normal to another where the twofold rotation about it
//! reverses the other.

use crate::catalogue::{CrystalSystem, PlaneCrystalSystem};
use crate::lattice::Uvw;
use crate::lattice::indices::reduce_indices;
use crate::math::{Matrix, Vector};
use crate::op::{PointOp, TimeReversal, rotation_order};

pub(crate) mod plane;

/// An operation of a point group as a symmetry element.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Element {
    /// Whether it is a rotation (determinant 1).
    pub(crate) proper: bool,
    /// The order of its rotation part det(W)·W: n of n or n̄.
    pub(crate) order: u8,
    /// The rotation part det(W)·W.
    pub(crate) rotation: Matrix<i64, 3>,
    /// The direction of the axis (for a reflection its normal) as a lattice vector, with coprime
    /// components and the first non-zero one positive; none for the identity and the inversion.
    pub(crate) axis: Option<[i64; 3]>,
    /// Whether it is combined with time reversal.
    pub(crate) reversed: bool,
}

impl Element {
    /// Whether the element is a twofold rotation, or a reflection, whose axis is normal to `c`:
    /// its rotation part reverses `c`.
    pub(crate) fn is_normal_to(&self, c: [i64; 3]) -> bool {
        self.order == 2
            && self
                .rotation
                .checked_apply(&Vector::new(c))
                .expect("a rotation of a point group keeps the lattice")
                .components()
                == &c.map(|x| -x)
    }
}

/// The elements of the operations of a finite point group (catalogue data): each of finite order,
/// with a crystallographic rotation part and small entries.
pub(crate) fn elements<T: TimeReversal>(operations: &[PointOp<3, T>]) -> Vec<Element> {
    operations
        .iter()
        .map(|op| {
            let rotation = op
                .rotation_part()
                .expect("an operation of a point group has small entries");
            let order = rotation_order(&rotation)
                .expect("an operation of a point group has a crystallographic rotation part");
            Element {
                proper: op.linear_part() == &rotation,
                order,
                axis: (order > 1).then(|| axis(&rotation, order)),
                rotation,
                reversed: op.reverses_time(),
            }
        })
        .collect()
}

/// The axis of a rotation of order `n` > 1: a non-zero sum v + Rv + … + Rⁿ⁻¹v over the basis
/// vectors v, which the sum of the powers of R projects onto the axis.
fn axis(rotation: &Matrix<i64, 3>, n: u8) -> [i64; 3] {
    const SMALL: &str = "the powers of a rotation of a point group have small entries";
    (0..3)
        .map(|j| {
            let mut v = Vector::new([0, 1, 2].map(|i| i64::from(i == j)));
            let mut sum = Vector::new([0; 3]);
            for _ in 0..n {
                sum = sum.checked_add(&v).expect(SMALL);
                v = rotation.checked_apply(&v).expect(SMALL);
            }
            *sum.components()
        })
        .find(|c| c != &[0, 0, 0])
        .map(direction)
        .expect("a rotation of order above 1 has an axis")
}

/// A lattice direction with coprime components, the first non-zero one positive.
pub(crate) fn direction(v: [i64; 3]) -> [i64; 3] {
    let reduced =
        reduce_indices(v).expect("a direction of a point group is a small non-zero vector");
    let sign = reduced.iter().find(|&&x| x != 0).map_or(1, |x| x.signum());
    reduced.map(|x| sign * x)
}

// Convention data (GUIDE.md §3): the lattice symmetry directions of ITA 2016 Table 2.1.3.1
// (p. 151), grouped by position of the full symbol, in the printed order; which representative of a
// set and which order cannot be derived. The monoclinic full symbol reads along a, b, c (ITA 2016
// § 2.1.3.15, p. 171), the positions of the orthorhombic one.

const ORTHORHOMBIC: [&[Uvw]; 3] = [&[Uvw([1, 0, 0])], &[Uvw([0, 1, 0])], &[Uvw([0, 0, 1])]];
const TETRAGONAL: [&[Uvw]; 3] = [
    &[Uvw([0, 0, 1])],
    &[Uvw([1, 0, 0]), Uvw([0, 1, 0])],
    &[Uvw([1, -1, 0]), Uvw([1, 1, 0])],
];
const HEXAGONAL: [&[Uvw]; 3] = [
    &[Uvw([0, 0, 1])],
    &[Uvw([1, 0, 0]), Uvw([0, 1, 0]), Uvw([-1, -1, 0])],
    &[Uvw([1, -1, 0]), Uvw([1, 2, 0]), Uvw([-2, -1, 0])],
];
const RHOMBOHEDRAL: [&[Uvw]; 2] = [
    &[Uvw([1, 1, 1])],
    &[Uvw([1, -1, 0]), Uvw([0, 1, -1]), Uvw([-1, 0, 1])],
];
const CUBIC: [&[Uvw]; 3] = [
    &[Uvw([1, 0, 0]), Uvw([0, 1, 0]), Uvw([0, 0, 1])],
    &[
        Uvw([1, 1, 1]),
        Uvw([1, -1, -1]),
        Uvw([-1, 1, -1]),
        Uvw([-1, -1, 1]),
    ],
    &[
        Uvw([1, -1, 0]),
        Uvw([1, 1, 0]),
        Uvw([0, 1, -1]),
        Uvw([0, 1, 1]),
        Uvw([-1, 0, 1]),
        Uvw([1, 0, 1]),
    ],
];

/// The lattice symmetry directions of a setting of a point group, by position of its full symbol:
/// each position a set of equivalent directions, the printed representative first; none for the
/// triclinic system.
pub(crate) fn symmetry_directions(
    system: CrystalSystem,
    rhombohedral: bool,
) -> &'static [&'static [Uvw]] {
    match system {
        CrystalSystem::Triclinic => &[],
        CrystalSystem::Monoclinic | CrystalSystem::Orthorhombic => &ORTHORHOMBIC,
        CrystalSystem::Tetragonal => &TETRAGONAL,
        CrystalSystem::Trigonal if rhombohedral => &RHOMBOHEDRAL,
        CrystalSystem::Trigonal | CrystalSystem::Hexagonal => &HEXAGONAL,
        CrystalSystem::Cubic => &CUBIC,
    }
}

/// The lattice symmetry directions of ITA 2016 Table 2.1.3.1 (p. 151) for the lattices of a crystal
/// system, by position of the full Hermann–Mauguin symbol, each position a set of equivalent
/// directions in printed order and with printed signs: primary, secondary, tertiary; the row
/// "Hexagonal" for the trigonal and hexagonal systems (hexagonal axes); the monoclinic positions
/// along a, b, c, of which only the unique axis carries an element; none for the triclinic system.
/// The directions of a setting with rhombohedral axes are given by the `symmetry_directions` of the
/// setting.
#[must_use]
pub fn lattice_symmetry_directions(system: CrystalSystem) -> &'static [&'static [Uvw]] {
    symmetry_directions(system, false)
}

// Convention data (GUIDE.md §3): the symmetry directions of the plane lattices after the rotation
// point, ITA 2016 Table 2.1.3.1 (p. 151, "Two dimensions"), grouped by position of the full symbol,
// in the printed order and with the printed signs.

const RECTANGULAR: [&[Uvw<2>]; 2] = [&[Uvw([1, 0])], &[Uvw([0, 1])]];
const SQUARE: [&[Uvw<2>]; 2] = [&[Uvw([1, 0]), Uvw([0, 1])], &[Uvw([1, -1]), Uvw([1, 1])]];
const HEXAGONAL_PLANE: [&[Uvw<2>]; 2] = [
    &[Uvw([1, 0]), Uvw([0, 1]), Uvw([-1, -1])],
    &[Uvw([1, -1]), Uvw([1, 2]), Uvw([-2, -1])],
];

/// The lattice symmetry directions of ITA 2016 Table 2.1.3.1 (p. 151, "Two dimensions") for the
/// lattice of a crystal system of the plane, by position of the full Hermann–Mauguin symbol after
/// the rotation point (secondary, tertiary), each position a set of equivalent directions \[uv\]
/// in printed order and with printed signs, the printed representative first; none for the oblique
/// system.
pub(crate) fn plane_lattice_symmetry_directions(
    system: PlaneCrystalSystem,
) -> &'static [&'static [Uvw<2>]] {
    match system {
        PlaneCrystalSystem::Oblique => &[],
        PlaneCrystalSystem::Rectangular => &RECTANGULAR,
        PlaneCrystalSystem::Square => &SQUARE,
        PlaneCrystalSystem::Hexagonal => &HEXAGONAL_PLANE,
    }
}

/// The kinds of the elements, sorted: the same for every setting of a crystal class, and different
/// for two classes.
pub(crate) fn signature(elements: &[Element]) -> Vec<(bool, u8)> {
    let mut kinds: Vec<(bool, u8)> = elements.iter().map(|e| (e.proper, e.order)).collect();
    kinds.sort_unstable();
    kinds
}

#[cfg(test)]
mod tests;

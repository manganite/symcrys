//! The lattice symmetry directions of the crystal systems of space, with their axes, of the
//! lattice systems of the plane, and of the rectangular frieze groups, data of their families: the
//! directions an oriented Hermann–Mauguin or site-symmetry symbol reads along.

use super::{CrystalSystem, PlaneLatticeSystem};
use crate::basis::Uvw;

// Convention data (GUIDE.md §3): the lattice symmetry directions of ITA 2016 Table 2.1.3.1
// (p. 151), grouped by position of the full symbol, in the printed order; which representative of a
// set and which order cannot be derived. The monoclinic full symbol reads along a, b, c (ITA 2016
// § 2.1.3.15, p. 171), the positions of the orthorhombic one.

const ORTHORHOMBIC: [&[Uvw<3>]; 3] = [&[Uvw([1, 0, 0])], &[Uvw([0, 1, 0])], &[Uvw([0, 0, 1])]];
const TETRAGONAL: [&[Uvw<3>]; 3] = [
    &[Uvw([0, 0, 1])],
    &[Uvw([1, 0, 0]), Uvw([0, 1, 0])],
    &[Uvw([1, -1, 0]), Uvw([1, 1, 0])],
];
const HEXAGONAL: [&[Uvw<3>]; 3] = [
    &[Uvw([0, 0, 1])],
    &[Uvw([1, 0, 0]), Uvw([0, 1, 0]), Uvw([-1, -1, 0])],
    &[Uvw([1, -1, 0]), Uvw([1, 2, 0]), Uvw([-2, -1, 0])],
];
const RHOMBOHEDRAL: [&[Uvw<3>]; 2] = [
    &[Uvw([1, 1, 1])],
    &[Uvw([1, -1, 0]), Uvw([0, 1, -1]), Uvw([-1, 0, 1])],
];
const CUBIC: [&[Uvw<3>]; 3] = [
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

impl CrystalSystem {
    /// The lattice symmetry directions of a setting of a class of the system, with rhombohedral
    /// axes where `rhombohedral`, by position of its full symbol: each position a set of
    /// equivalent directions, the printed representative first; none for the triclinic system.
    pub(crate) fn symmetry_directions(self, rhombohedral: bool) -> &'static [&'static [Uvw<3>]] {
        match self {
            Self::Triclinic => &[],
            Self::Monoclinic | Self::Orthorhombic => &ORTHORHOMBIC,
            Self::Tetragonal => &TETRAGONAL,
            Self::Trigonal if rhombohedral => &RHOMBOHEDRAL,
            Self::Trigonal | Self::Hexagonal => &HEXAGONAL,
            Self::Cubic => &CUBIC,
        }
    }
}

// Convention data (GUIDE.md §3): the symmetry directions of the plane lattices after the rotation
// point, ITA 2016 Table 2.1.3.1 (p. 151, "Two dimensions"), grouped by position of the full symbol,
// in the printed order and with the printed signs. Those of the rectangular lattices, [10] and
// [01], are also the symmetry directions of the frieze groups of the rectangular crystal system
// after the rotation point, those of their conventional basis (ab), ITC Vol. E (2010) Table
// 1.2.4.1(b) (p. 8), which gives the frieze groups of the oblique crystal system the rotation
// point alone.

pub(super) const RECTANGULAR: [&[Uvw<2>]; 2] = [&[Uvw([1, 0])], &[Uvw([0, 1])]];
const SQUARE: [&[Uvw<2>]; 2] = [&[Uvw([1, 0]), Uvw([0, 1])], &[Uvw([1, -1]), Uvw([1, 1])]];
const HEXAGONAL_PLANE: [&[Uvw<2>]; 2] = [
    &[Uvw([1, 0]), Uvw([0, 1]), Uvw([-1, -1])],
    &[Uvw([1, -1]), Uvw([1, 2]), Uvw([-2, -1])],
];

impl PlaneLatticeSystem {
    /// The lattice symmetry directions of ITA 2016 Table 2.1.3.1 (p. 151, "Two dimensions") for
    /// the lattices of the system, by position of the full Hermann–Mauguin symbol after the
    /// rotation point (secondary, tertiary), each position a set of equivalent directions \[uv\]
    /// in printed order and with printed signs, the printed representative first; none for the
    /// oblique system.
    pub(crate) fn symmetry_directions(self) -> &'static [&'static [Uvw<2>]] {
        match self {
            Self::Oblique => &[],
            Self::Rectangular => &RECTANGULAR,
            Self::Square => &SQUARE,
            Self::Hexagonal => &HEXAGONAL_PLANE,
        }
    }
}

#[cfg(test)]
mod tests;

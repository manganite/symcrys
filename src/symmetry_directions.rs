//! Lattice symmetry directions per crystal family (ITA Table 2.1.3.1).

use crate::lattice::CrystalFamily;
use crate::linalg::IntVec3;

/// A lattice direction `[uvw]` with integer coordinates in the conventional basis `a, b, c`.
pub type Uvw = IntVec3;

const MONOCLINIC_DIRS: [&[Uvw]; 3] = [&[[1, 0, 0]], &[[0, 1, 0]], &[[0, 0, 1]]];
const ORTHORHOMBIC_DIRS: [&[Uvw]; 3] = [&[[1, 0, 0]], &[[0, 1, 0]], &[[0, 0, 1]]];
const TETRAGONAL_DIRS: [&[Uvw]; 3] = [
    &[[0, 0, 1]],
    &[[1, 0, 0], [0, 1, 0]],
    &[[1, -1, 0], [1, 1, 0]],
];
const HEXAGONAL_DIRS: [&[Uvw]; 3] = [
    &[[0, 0, 1]],
    &[[1, 0, 0], [0, 1, 0], [-1, -1, 0]],
    &[[1, -1, 0], [1, 2, 0], [-2, -1, 0]],
];
const CUBIC_DIRS: [&[Uvw]; 3] = [
    &[[1, 0, 0], [0, 1, 0], [0, 0, 1]],
    &[[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]],
    &[
        [1, -1, 0],
        [1, 1, 0],
        [0, 1, -1],
        [0, 1, 1],
        [-1, 0, 1],
        [1, 0, 1],
    ],
];

/// Symmetry directions grouped by position in the full Hermann–Mauguin symbol for `family`
/// (ITA Table 2.1.3.1).
#[must_use]
pub const fn lattice_symmetry_directions(family: CrystalFamily) -> &'static [&'static [Uvw]] {
    match family {
        CrystalFamily::Triclinic => &[],
        CrystalFamily::Monoclinic => &MONOCLINIC_DIRS,
        CrystalFamily::Orthorhombic => &ORTHORHOMBIC_DIRS,
        CrystalFamily::Tetragonal => &TETRAGONAL_DIRS,
        CrystalFamily::Hexagonal => &HEXAGONAL_DIRS,
        CrystalFamily::Cubic => &CUBIC_DIRS,
    }
}

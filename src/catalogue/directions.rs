//! The symmetry directions of the conventional coordinate systems of space, of the plane and of the
//! line, data of their families: the directions an oriented Hermann–Mauguin or site-symmetry
//! symbol reads along, for point groups and groups with translations alike. Each kind of
//! coordinate system has them by the trait [`SymmetryDirections`].

use super::line::LineCoordinateSystem;
use super::plane::PlaneCoordinateSystem;
use super::point::CoordinateSystem;
use crate::basis::Uvw;

/// A kind of conventional coordinate system of N dimensions with its symmetry directions, the rows
/// of ITA 2016 Table 2.1.3.1 (p. 151): [`CoordinateSystem`] in space, [`PlaneCoordinateSystem`] in
/// the plane, [`LineCoordinateSystem`] on the line. An oriented Hermann–Mauguin or site-symmetry
/// symbol has one position per set of symmetry directions, after the rotation point where the
/// coordinate system has one.
pub(crate) trait SymmetryDirections<const N: usize>: Copy {
    /// Whether the first position of a symbol is the rotation point: the primary position of the
    /// table in two dimensions, the point of the plane a rotation leaves fixed, which is no
    /// direction of the plane.
    const ROTATION_POINT: bool;

    /// The symmetry directions by position of the full Hermann–Mauguin symbol, after the rotation
    /// point where there is one: each position a set of equivalent directions \[uvw\] in printed
    /// order and with printed signs, the printed representative first.
    fn symmetry_directions(self) -> &'static [&'static [Uvw<N>]];
}

// Convention data (GUIDE.md §3): the symmetry directions of ITA 2016 Table 2.1.3.1 (p. 151),
// grouped by position of the full symbol, in the printed order; which representative of a set and
// which order cannot be derived. The directions refer to the conventional coordinate system
// (D. Schwarzenbach, _Kristallographie_ (2001), p. 63 and Tab. 2.10, p. 64). Two rows of the
// table are read by their coordinate system (`docs/process/conventions.md`, "Symbols"): the
// monoclinic row prints the unique axis alone, and the monoclinic full symbol reads along a, b, c
// (ITA 2016 § 2.1.3.15, p. 171; Schwarzenbach Tab. 2.10), the positions of the orthorhombic one;
// the row "Rhombohedral (hexagonal axes)" prints no tertiary set, and the hexagonal coordinate
// system has the tertiary set of the row "Hexagonal", which `312` and `321` need.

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

impl SymmetryDirections<3> for CoordinateSystem {
    /// Space has no rotation point.
    const ROTATION_POINT: bool = false;

    /// By position of the full symbol (primary, secondary, tertiary): for the monoclinic
    /// coordinate system a, b and c; none for the triclinic one.
    fn symmetry_directions(self) -> &'static [&'static [Uvw<3>]] {
        match self {
            Self::Triclinic => &[],
            Self::Monoclinic | Self::Orthorhombic => &ORTHORHOMBIC,
            Self::Tetragonal => &TETRAGONAL,
            Self::Hexagonal => &HEXAGONAL,
            Self::Rhombohedral => &RHOMBOHEDRAL,
            Self::Cubic => &CUBIC,
        }
    }
}

// Convention data (GUIDE.md §3): the symmetry directions of the coordinate systems of the plane
// after the rotation point, ITA 2016 Table 2.1.3.1 (p. 151, "Two dimensions"), grouped by position
// of the full symbol, in the printed order and with the printed signs. Those of the oblique and
// the rectangular coordinate system, none and [10] and [01], are also those of the frieze groups
// of the oblique and the rectangular crystal system after the rotation point, ITC Vol. E (2010)
// Table 1.2.4.1(b) (p. 8); [10] and [01], the directions of the conventional basis (ab), are the
// positions of the symbol of every frieze group.

const RECTANGULAR: [&[Uvw<2>]; 2] = [&[Uvw([1, 0])], &[Uvw([0, 1])]];
const SQUARE: [&[Uvw<2>]; 2] = [&[Uvw([1, 0]), Uvw([0, 1])], &[Uvw([1, -1]), Uvw([1, 1])]];
const HEXAGONAL_PLANE: [&[Uvw<2>]; 2] = [
    &[Uvw([1, 0]), Uvw([0, 1]), Uvw([-1, -1])],
    &[Uvw([1, -1]), Uvw([1, 2]), Uvw([-2, -1])],
];

impl SymmetryDirections<2> for PlaneCoordinateSystem {
    /// The primary position of Table 2.1.3.1 in two dimensions is the rotation point.
    const ROTATION_POINT: bool = true;

    /// By position of the full symbol after the rotation point (secondary, tertiary), ITA 2016
    /// Table 2.1.3.1 (p. 151, "Two dimensions"); none for the oblique coordinate system.
    fn symmetry_directions(self) -> &'static [&'static [Uvw<2>]] {
        match self {
            Self::Oblique => &[],
            Self::Rectangular => &RECTANGULAR,
            Self::Square => &SQUARE,
            Self::Hexagonal => &HEXAGONAL_PLANE,
        }
    }
}

// Convention data (GUIDE.md §3): the one symmetry direction of a line, [1], the one position of a
// Hermann–Mauguin symbol of one dimension, which has no rotation point; a rule of the crate, as
// print names no symmetry direction on a line.
const LINE: [&[Uvw<1>]; 1] = [&[Uvw([1])]];

impl SymmetryDirections<1> for LineCoordinateSystem {
    /// A line has no rotation point.
    const ROTATION_POINT: bool = false;

    /// \[1\], the one position.
    fn symmetry_directions(self) -> &'static [&'static [Uvw<1>]] {
        &LINE
    }
}

#[cfg(test)]
mod tests;

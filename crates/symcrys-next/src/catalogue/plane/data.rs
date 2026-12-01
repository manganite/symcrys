//! The library data of the plane groups and the plane point groups: ITA's selected generators and
//! the centring of every plane group, and the symmorphic plane group whose linear parts each
//! setting of a plane point group is.
//!
//! The selected generators are those of the line "Generators selected" of ITA 2016 Chapter 2.2
//! (pp. 176–192, plane group n on p. 175 + n), in their order, without the identity and the
//! integer translations that begin the printed line; the centring translation, which the line
//! names first, is held apart as the centring. An operation is its matrix W and its translation w
//! in the basis of the conventional cell.

use super::{PlaneGroup, PlanePointGroup};
use crate::math::Matrix;

/// A fraction n/d of a translation, held as its numerator and denominator.
pub(super) type Fraction = (i64, i64);

const ZERO: Fraction = (0, 1);
const HALF: Fraction = (1, 2);

/// A selected generator (W, w).
#[derive(Debug, Clone, Copy)]
pub(super) struct Generator {
    pub(super) linear: Matrix<i64, 2>,
    pub(super) translation: [Fraction; 2],
}

/// The data of a plane group: its centring translations besides (0, 0), and its selected
/// generators after the centring.
#[derive(Debug, Clone, Copy)]
pub(super) struct PlaneGroupData {
    pub(super) centring: &'static [[Fraction; 2]],
    pub(super) generators: &'static [Generator],
}

const fn generator(linear: [[i64; 2]; 2], translation: [Fraction; 2]) -> Generator {
    Generator {
        linear: Matrix::new(linear),
        translation,
    }
}

const fn data(
    centring: &'static [[Fraction; 2]],
    generators: &'static [Generator],
) -> PlaneGroupData {
    PlaneGroupData {
        centring,
        generators,
    }
}

/// The centring (1/2, 1/2) of the centred rectangular lattice.
const CENTRED: &[[Fraction; 2]] = &[[HALF, HALF]];

/// −x, −y: the twofold rotation about the origin.
const TWOFOLD: Generator = generator([[-1, 0], [0, -1]], [ZERO, ZERO]);
/// −x, y: the reflection in the line x = 0.
const MIRROR_X: Generator = generator([[-1, 0], [0, 1]], [ZERO, ZERO]);
/// −x, y + 1/2: the glide reflection in the line x = 0.
const GLIDE_X: Generator = generator([[-1, 0], [0, 1]], [ZERO, HALF]);
/// −x + 1/2, y: the reflection in the line x = 1/4.
const MIRROR_QUARTER_X: Generator = generator([[-1, 0], [0, 1]], [HALF, ZERO]);
/// −x + 1/2, y + 1/2: the glide reflection in the line x = 1/4.
const GLIDE_QUARTER_X: Generator = generator([[-1, 0], [0, 1]], [HALF, HALF]);
/// −y, x: the fourfold rotation about the origin.
const FOURFOLD: Generator = generator([[0, -1], [1, 0]], [ZERO, ZERO]);
/// −y, x − y: the threefold rotation about the origin in hexagonal axes.
const THREEFOLD: Generator = generator([[0, -1], [1, -1]], [ZERO, ZERO]);
/// −y, −x: the reflection in the line x, −x.
const MIRROR_X_BAR_X: Generator = generator([[0, -1], [-1, 0]], [ZERO, ZERO]);
/// y, x: the reflection in the line x, x.
const MIRROR_X_X: Generator = generator([[0, 1], [1, 0]], [ZERO, ZERO]);

/// The data of a plane group.
pub(super) const fn plane_group(group: PlaneGroup) -> PlaneGroupData {
    use PlaneGroup as G;
    match group {
        G::P1 => data(&[], &[]),
        G::P2 => data(&[], &[TWOFOLD]),
        G::Pm => data(&[], &[MIRROR_X]),
        G::Pg => data(&[], &[GLIDE_X]),
        G::Cm => data(CENTRED, &[MIRROR_X]),
        G::P2mm => data(&[], &[TWOFOLD, MIRROR_X]),
        G::P2mg => data(&[], &[TWOFOLD, MIRROR_QUARTER_X]),
        G::P2gg => data(&[], &[TWOFOLD, GLIDE_QUARTER_X]),
        G::C2mm => data(CENTRED, &[TWOFOLD, MIRROR_X]),
        G::P4 => data(&[], &[TWOFOLD, FOURFOLD]),
        G::P4mm => data(&[], &[TWOFOLD, FOURFOLD, MIRROR_X]),
        G::P4gm => data(&[], &[TWOFOLD, FOURFOLD, GLIDE_QUARTER_X]),
        G::P3 => data(&[], &[THREEFOLD]),
        G::P3m1 => data(&[], &[THREEFOLD, MIRROR_X_BAR_X]),
        G::P31m => data(&[], &[THREEFOLD, MIRROR_X_X]),
        G::P6 => data(&[], &[THREEFOLD, TWOFOLD]),
        G::P6mm => data(&[], &[THREEFOLD, TWOFOLD, MIRROR_X_BAR_X]),
    }
}

// Convention data (GUIDE.md §3): a plane point group in a setting is the group of the linear parts
// of a symmorphic plane group with a primitive lattice, so that the point group of a plane group is
// the set of its linear parts; `3m` has the two orientations ITA prints, 3m1 (the linear parts of
// p3m1) and 31m (of p31m) (ITA 2016 Chapter 3.2, p. 721, item (d); Table 3.2.3.1, p. 744). Which
// orientation is the first cannot be derived.

/// The symmorphic plane group of each setting of a plane point group, in the order of the
/// settings.
pub(super) const fn symmorphic(group: PlanePointGroup) -> &'static [PlaneGroup] {
    use PlaneGroup as G;
    use PlanePointGroup as P;
    match group {
        P::_1 => &[G::P1],
        P::_2 => &[G::P2],
        P::M => &[G::Pm],
        P::_2Mm => &[G::P2mm],
        P::_4 => &[G::P4],
        P::_4Mm => &[G::P4mm],
        P::_3 => &[G::P3],
        P::_3M => &[G::P3m1, G::P31m],
        P::_6 => &[G::P6],
        P::_6Mm => &[G::P6mm],
    }
}

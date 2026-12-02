//! The library data of the plane groups: ITA's selected generators and the centring of every plane
//! group, and, as convention data, ITA's asymmetric unit.
//!
//! The selected generators are those of the line "Generators selected" of ITA 2016 Chapter 2.2
//! (pp. 176–192, plane group n on p. 175 + n), in their order, without the identity and the
//! integer translations that begin the printed line; the centring translation, which the line
//! names first, is held apart as the centring. An operation is its matrix W and its translation w
//! in the basis of the conventional cell.
//!
//! The asymmetric unit is convention data: ITA's choice of a region, which symmetry does not make
//! unique (ITA 2016 § 2.1.3.8, pp. 159–160). It is held as the inequalities of the block
//! "Asymmetric unit" of the same pages, in their printed order: a double inequality gives one per
//! bound (0 ≤ x ≤ 1/2: −x ≤ 0, then 2x ≤ 1), a bound by a `min` one per argument.

use super::PlaneGroup;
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

/// An inequality a·x + b·y ≤ c of an asymmetric unit, as `[a, b, c]`: integers without a common
/// factor.
pub(super) type Bound = [i64; 3];

/// The data of a plane group: its centring translations besides (0, 0), its selected generators
/// after the centring, and its asymmetric unit.
#[derive(Debug, Clone, Copy)]
pub(super) struct PlaneGroupData {
    pub(super) centring: &'static [[Fraction; 2]],
    pub(super) generators: &'static [Generator],
    pub(super) asymmetric_unit: &'static [Bound],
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
    asymmetric_unit: &'static [Bound],
) -> PlaneGroupData {
    PlaneGroupData {
        centring,
        generators,
        asymmetric_unit,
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

/// 0 ≤ x ≤ 1; 0 ≤ y ≤ 1
const CELL: &[Bound] = &[[-1, 0, 0], [1, 0, 1], [0, -1, 0], [0, 1, 1]];
/// 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1
const HALF_BY_ONE: &[Bound] = &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 1, 1]];
/// 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2
const HALF_BY_HALF: &[Bound] = &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]];
/// 0 ≤ x ≤ 1/4; 0 ≤ y ≤ 1
const QUARTER_BY_ONE: &[Bound] = &[[-1, 0, 0], [4, 0, 1], [0, -1, 0], [0, 1, 1]];
/// 0 ≤ x ≤ 1/4; 0 ≤ y ≤ 1/2
const QUARTER_BY_HALF: &[Bound] = &[[-1, 0, 0], [4, 0, 1], [0, -1, 0], [0, 2, 1]];
/// 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y
const P4MM: &[Bound] = &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1], [1, -1, 0]];
/// 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; y ≤ 1/2 − x
const P4GM: &[Bound] = &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1], [2, 2, 1]];
/// 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 2/3; x ≤ (1 + y)/2; y ≤ min(1 − x, (1 + x)/2)
const P3: &[Bound] = &[
    [-1, 0, 0],
    [3, 0, 2],
    [0, -1, 0],
    [0, 3, 2],
    [2, -1, 1],
    [1, 1, 1],
    [-1, 2, 1],
];
/// 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 2/3; x ≤ 2y; y ≤ min(1 − x, 2x)
const P3M1: &[Bound] = &[
    [-1, 0, 0],
    [3, 0, 2],
    [0, -1, 0],
    [0, 3, 2],
    [1, -2, 0],
    [1, 1, 1],
    [-2, 1, 0],
];
/// 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 1/2; x ≤ (1 + y)/2; y ≤ min(1 − x, x): `p31m` and `p6`.
const P31M: &[Bound] = &[
    [-1, 0, 0],
    [3, 0, 2],
    [0, -1, 0],
    [0, 2, 1],
    [2, -1, 1],
    [1, 1, 1],
    [-1, 1, 0],
];
/// 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 1/3; x ≤ (1 + y)/2; y ≤ x/2
const P6MM: &[Bound] = &[
    [-1, 0, 0],
    [3, 0, 2],
    [0, -1, 0],
    [0, 3, 1],
    [2, -1, 1],
    [-1, 2, 0],
];

/// The data of a plane group.
pub(super) const fn plane_group(group: PlaneGroup) -> PlaneGroupData {
    use PlaneGroup as G;
    match group {
        G::P1 => data(&[], &[], CELL),
        G::P2 => data(&[], &[TWOFOLD], HALF_BY_ONE),
        G::Pm => data(&[], &[MIRROR_X], HALF_BY_ONE),
        G::Pg => data(&[], &[GLIDE_X], HALF_BY_ONE),
        G::Cm => data(CENTRED, &[MIRROR_X], HALF_BY_HALF),
        G::P2mm => data(&[], &[TWOFOLD, MIRROR_X], HALF_BY_HALF),
        G::P2mg => data(&[], &[TWOFOLD, MIRROR_QUARTER_X], QUARTER_BY_ONE),
        G::P2gg => data(&[], &[TWOFOLD, GLIDE_QUARTER_X], HALF_BY_HALF),
        G::C2mm => data(CENTRED, &[TWOFOLD, MIRROR_X], QUARTER_BY_HALF),
        G::P4 => data(&[], &[TWOFOLD, FOURFOLD], HALF_BY_HALF),
        G::P4mm => data(&[], &[TWOFOLD, FOURFOLD, MIRROR_X], P4MM),
        G::P4gm => data(&[], &[TWOFOLD, FOURFOLD, GLIDE_QUARTER_X], P4GM),
        G::P3 => data(&[], &[THREEFOLD], P3),
        G::P3m1 => data(&[], &[THREEFOLD, MIRROR_X_BAR_X], P3M1),
        G::P31m => data(&[], &[THREEFOLD, MIRROR_X_X], P31M),
        G::P6 => data(&[], &[THREEFOLD, TWOFOLD], P31M),
        G::P6mm => data(&[], &[THREEFOLD, TWOFOLD, MIRROR_X_BAR_X], P6MM),
    }
}

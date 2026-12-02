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
    let (centring, generators): (&[[Fraction; 2]], &[Generator]) = match group {
        G::P1 => (&[], &[]),
        G::P2 => (&[], &[TWOFOLD]),
        G::Pm => (&[], &[MIRROR_X]),
        G::Pg => (&[], &[GLIDE_X]),
        G::Cm => (CENTRED, &[MIRROR_X]),
        G::P2mm => (&[], &[TWOFOLD, MIRROR_X]),
        G::P2mg => (&[], &[TWOFOLD, MIRROR_QUARTER_X]),
        G::P2gg => (&[], &[TWOFOLD, GLIDE_QUARTER_X]),
        G::C2mm => (CENTRED, &[TWOFOLD, MIRROR_X]),
        G::P4 => (&[], &[TWOFOLD, FOURFOLD]),
        G::P4mm => (&[], &[TWOFOLD, FOURFOLD, MIRROR_X]),
        G::P4gm => (&[], &[TWOFOLD, FOURFOLD, GLIDE_QUARTER_X]),
        G::P3 => (&[], &[THREEFOLD]),
        G::P3m1 => (&[], &[THREEFOLD, MIRROR_X_BAR_X]),
        G::P31m => (&[], &[THREEFOLD, MIRROR_X_X]),
        G::P6 => (&[], &[THREEFOLD, TWOFOLD]),
        G::P6mm => (&[], &[THREEFOLD, TWOFOLD, MIRROR_X_BAR_X]),
    };
    PlaneGroupData {
        centring,
        generators,
        asymmetric_unit: asymmetric_unit(group),
    }
}

/// The inequalities of the asymmetric unit of a plane group, each list after its printed line.
// Each group has its own list, as each has its own page, also where two lists are the same.
#[allow(clippy::match_same_arms)]
const fn asymmetric_unit(group: PlaneGroup) -> &'static [Bound] {
    use PlaneGroup as G;
    match group {
        // 0 ≤ x ≤ 1; 0 ≤ y ≤ 1
        G::P1 => &[[-1, 0, 0], [1, 0, 1], [0, -1, 0], [0, 1, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1
        G::P2 => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 1, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1
        G::Pm => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 1, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1
        G::Pg => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 1, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2
        G::Cm => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2
        G::P2mm => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        // 0 ≤ x ≤ 1/4; 0 ≤ y ≤ 1
        G::P2mg => &[[-1, 0, 0], [4, 0, 1], [0, -1, 0], [0, 1, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2
        G::P2gg => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        // 0 ≤ x ≤ 1/4; 0 ≤ y ≤ 1/2
        G::C2mm => &[[-1, 0, 0], [4, 0, 1], [0, -1, 0], [0, 2, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2
        G::P4 => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y
        G::P4mm => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1], [1, -1, 0]],
        // 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; y ≤ 1/2 − x
        G::P4gm => &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1], [2, 2, 1]],
        // 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 2/3; x ≤ (1 + y)/2; y ≤ min(1 − x, (1 + x)/2)
        G::P3 => &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 3, 2],
            [2, -1, 1],
            [1, 1, 1],
            [-1, 2, 1],
        ],
        // 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 2/3; x ≤ 2y; y ≤ min(1 − x, 2x)
        G::P3m1 => &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 3, 2],
            [1, -2, 0],
            [1, 1, 1],
            [-2, 1, 0],
        ],
        // 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 1/2; x ≤ (1 + y)/2; y ≤ min(1 − x, x)
        G::P31m => &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 2, 1],
            [2, -1, 1],
            [1, 1, 1],
            [-1, 1, 0],
        ],
        // 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 1/2; x ≤ (1 + y)/2; y ≤ min(1 − x, x)
        G::P6 => &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 2, 1],
            [2, -1, 1],
            [1, 1, 1],
            [-1, 1, 0],
        ],
        // 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 1/3; x ≤ (1 + y)/2; y ≤ x/2
        G::P6mm => &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 3, 1],
            [2, -1, 1],
            [-1, 2, 0],
        ],
    }
}

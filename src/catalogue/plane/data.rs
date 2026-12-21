//! The library data of the plane groups and the plane point groups: ITA's selected generators and
//! the centring of every plane group, the selected generators of every setting of a plane point
//! group, and, as convention data, ITA's asymmetric unit of every plane group.
//!
//! The selected generators are those of the line "Generators selected" of ITA 2016 Chapter 2.2
//! (pp. 176–192, plane group n on p. 175 + n), in their order, without the identity and the
//! integer translations that begin the printed line; the centring translation, which the line
//! names first, is held apart as the centring. An operation is its matrix W and its translation w
//! in the basis of the conventional cell.
//!
//! The selected generators of a setting of a plane point group are the matrices W of those of the
//! symmorphic plane group with a primitive lattice whose linear parts the setting is, in their
//! order: one setting per such plane group, in ITA's order of the plane groups, so that `3m` has
//! `3m1` (from `p3m1`, the standard setting) and `31m` (from `p31m`), the two orientations ITA
//! prints (ITA 2016 Chapter 3.2, p. 721, item (d)). `m` has a second setting, `11m`, whose
//! generator is the matrix W of the selected generator of the frieze group `p11m`, the reflection
//! x, −y (ITC Vol. E, 2nd ed. (2010), p. 35): no plane group has it.
//!
//! The asymmetric unit is convention data: ITA's choice of a region, which symmetry does not make
//! unique (ITA 2016 § 2.1.3.8, pp. 159–160). It is held as the inequalities of the block
//! "Asymmetric unit" of the same pages, in their printed order: a double inequality gives one per
//! bound (0 ≤ x ≤ 1/2: −x ≤ 0, then 2x ≤ 1), a bound by a `min` one per argument.

use super::{PlaneGroup, PlanePointGroup};
use crate::catalogue::point_group::SettingData;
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

const fn generator(linear: Matrix<i64, 2>, translation: [Fraction; 2]) -> Generator {
    Generator {
        linear,
        translation,
    }
}

/// The centring (1/2, 1/2) of the centred rectangular lattice.
const CENTRED: &[[Fraction; 2]] = &[[HALF, HALF]];

// The matrices W of the selected generators: the generators of the plane point groups, and with
// their translations those of the plane groups and of the frieze groups.

/// −x, −y: the twofold rotation.
pub(crate) const TWOFOLD: Matrix<i64, 2> = Matrix::new([[-1, 0], [0, -1]]);
/// −x, y: the reflection normal to a.
pub(crate) const MIRROR_X: Matrix<i64, 2> = Matrix::new([[-1, 0], [0, 1]]);
/// −y, x: the fourfold rotation.
pub(crate) const FOURFOLD: Matrix<i64, 2> = Matrix::new([[0, -1], [1, 0]]);
/// −y, x − y: the threefold rotation in hexagonal axes.
pub(crate) const THREEFOLD: Matrix<i64, 2> = Matrix::new([[0, -1], [1, -1]]);
/// −y, −x: the reflection in the line x, −x.
pub(crate) const MIRROR_X_BAR_X: Matrix<i64, 2> = Matrix::new([[0, -1], [-1, 0]]);
/// y, x: the reflection in the line x, x.
pub(crate) const MIRROR_X_X: Matrix<i64, 2> = Matrix::new([[0, 1], [1, 0]]);
/// x, −y: the reflection normal to b, the matrix of the selected generator of the frieze group
/// `p11m`.
pub(crate) const MIRROR_Y: Matrix<i64, 2> = Matrix::new([[1, 0], [0, -1]]);

/// The selected generators (W, w) of the plane groups, each a matrix W above with its translation.
mod selected {
    use super::{Generator, HALF, ZERO, generator};

    /// −x, −y: the twofold rotation about the origin.
    pub(super) const TWOFOLD: Generator = generator(super::TWOFOLD, [ZERO, ZERO]);
    /// −x, y: the reflection in the line x = 0.
    pub(super) const MIRROR_X: Generator = generator(super::MIRROR_X, [ZERO, ZERO]);
    /// −x, y + 1/2: the glide reflection in the line x = 0.
    pub(super) const GLIDE_X: Generator = generator(super::MIRROR_X, [ZERO, HALF]);
    /// −x + 1/2, y: the reflection in the line x = 1/4.
    pub(super) const MIRROR_QUARTER_X: Generator = generator(super::MIRROR_X, [HALF, ZERO]);
    /// −x + 1/2, y + 1/2: the glide reflection in the line x = 1/4.
    pub(super) const GLIDE_QUARTER_X: Generator = generator(super::MIRROR_X, [HALF, HALF]);
    /// −y, x: the fourfold rotation about the origin.
    pub(super) const FOURFOLD: Generator = generator(super::FOURFOLD, [ZERO, ZERO]);
    /// −y, x − y: the threefold rotation about the origin in hexagonal axes.
    pub(super) const THREEFOLD: Generator = generator(super::THREEFOLD, [ZERO, ZERO]);
    /// −y, −x: the reflection in the line x, −x.
    pub(super) const MIRROR_X_BAR_X: Generator = generator(super::MIRROR_X_BAR_X, [ZERO, ZERO]);
    /// y, x: the reflection in the line x, x.
    pub(super) const MIRROR_X_X: Generator = generator(super::MIRROR_X_X, [ZERO, ZERO]);
}

/// The data of a plane group.
pub(super) const fn plane_group(group: PlaneGroup) -> PlaneGroupData {
    use PlaneGroup as G;
    use selected::{
        FOURFOLD, GLIDE_QUARTER_X, GLIDE_X, MIRROR_QUARTER_X, MIRROR_X, MIRROR_X_BAR_X, MIRROR_X_X,
        THREEFOLD, TWOFOLD,
    };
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

/// The selected generators of each setting of a plane point group, the settings in the order of
/// their indices, each with its basis in the standard setting: convention data, as
/// `docs/conventions.md`, "Settings", states it. `31m` is `3m1` in the triple hexagonal cell H₁
/// of the plane, a′ = a − b, b′ = a + 2b (the cell of ITA 2016 Table 1.5.1.1, row 25, p. 79, whose
/// c is invariant); `11m` is `m` in the basis turned by a quarter turn, a′ = b, b′ = −a, as the
/// space group of a rectangular group with its axes exchanged is found
/// ([`AffineGroup::space_group`](crate::AffineGroup::space_group)).
pub(super) const fn plane_point_group(group: PlanePointGroup) -> &'static [SettingData<2>] {
    use PlanePointGroup as G;
    match group {
        G::_1 => const { &[SettingData::standard(&[])] },
        G::_2 => const { &[SettingData::standard(&[TWOFOLD])] },
        G::M => {
            const {
                &[
                    SettingData::standard(&[MIRROR_X]),
                    SettingData::standard(&[MIRROR_Y]).in_basis(Matrix::new([[0, -1], [1, 0]])),
                ]
            }
        }
        G::_2Mm => const { &[SettingData::standard(&[TWOFOLD, MIRROR_X])] },
        G::_4 => const { &[SettingData::standard(&[TWOFOLD, FOURFOLD])] },
        G::_4Mm => const { &[SettingData::standard(&[TWOFOLD, FOURFOLD, MIRROR_X])] },
        G::_3 => const { &[SettingData::standard(&[THREEFOLD])] },
        G::_3M => {
            const {
                &[
                    SettingData::standard(&[THREEFOLD, MIRROR_X_BAR_X]),
                    SettingData::standard(&[THREEFOLD, MIRROR_X_X])
                        .in_basis(Matrix::new([[1, 1], [-1, 2]])),
                ]
            }
        }
        G::_6 => const { &[SettingData::standard(&[THREEFOLD, TWOFOLD])] },
        G::_6Mm => const { &[SettingData::standard(&[THREEFOLD, TWOFOLD, MIRROR_X_BAR_X])] },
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

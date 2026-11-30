//! The library data of the crystal classes: ITA's selected generators of every setting ITA prints,
//! and the change of basis that leads to each further setting.
//!
//! The selected generators are those of the line "Generators selected" of the symmorphic space
//! group of each class in ITA 5th ed. (2006) Part 7 (P1 to Pm-3m; R3, R-3, R32, R3m and R-3m for
//! rhombohedral axes, pp. 496, 502, 518, 530, 547), in their order, as matrices W in the basis of
//! the conventional coordinate system.

use super::{CrystalClass, LatticeAxes};
use crate::lattice::{OrthorhombicSetting, UniqueAxis};
use crate::math::Matrix;

const INVERSION: Matrix<i64, 3> = Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, -1]]);
const TWOFOLD_Z: Matrix<i64, 3> = Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
const TWOFOLD_Y: Matrix<i64, 3> = Matrix::new([[-1, 0, 0], [0, 1, 0], [0, 0, -1]]);
const MIRROR_Y: Matrix<i64, 3> = Matrix::new([[1, 0, 0], [0, -1, 0], [0, 0, 1]]);
const MIRROR_Z: Matrix<i64, 3> = Matrix::new([[1, 0, 0], [0, 1, 0], [0, 0, -1]]);
const FOURFOLD_Z: Matrix<i64, 3> = Matrix::new([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
const ROTOINVERSION_4_Z: Matrix<i64, 3> = Matrix::new([[0, 1, 0], [-1, 0, 0], [0, 0, -1]]);
/// The threefold rotation about c in hexagonal axes.
const THREEFOLD_C: Matrix<i64, 3> = Matrix::new([[0, -1, 0], [1, -1, 0], [0, 0, 1]]);
/// The twofold rotation about \[110\] in hexagonal and cubic axes.
const TWOFOLD_110: Matrix<i64, 3> = Matrix::new([[0, 1, 0], [1, 0, 0], [0, 0, -1]]);
/// The twofold rotation about \[1-10\] in hexagonal axes.
const TWOFOLD_1_10: Matrix<i64, 3> = Matrix::new([[0, -1, 0], [-1, 0, 0], [0, 0, -1]]);
/// The reflection in the plane normal to \[110\] in hexagonal axes.
const MIRROR_110: Matrix<i64, 3> = Matrix::new([[0, -1, 0], [-1, 0, 0], [0, 0, 1]]);
/// The reflection in the plane normal to \[1-10\] in hexagonal and cubic axes.
const MIRROR_1_10: Matrix<i64, 3> = Matrix::new([[0, 1, 0], [1, 0, 0], [0, 0, 1]]);
/// The threefold rotation about \[111\] in cubic and rhombohedral axes.
const THREEFOLD_111: Matrix<i64, 3> = Matrix::new([[0, 0, 1], [1, 0, 0], [0, 1, 0]]);
/// The twofold rotation about \[-101\] in rhombohedral axes.
const TWOFOLD_RHOMBOHEDRAL: Matrix<i64, 3> = Matrix::new([[0, 0, -1], [0, -1, 0], [-1, 0, 0]]);
/// The reflection in the plane normal to \[-101\] in rhombohedral axes.
const MIRROR_RHOMBOHEDRAL: Matrix<i64, 3> = Matrix::new([[0, 0, 1], [0, 1, 0], [1, 0, 0]]);

/// Where the generators of a setting come from.
pub(super) enum Source {
    /// ITA's selected generators.
    Printed(&'static [Matrix<i64, 3>]),
    /// The generators of the setting with the 1-based index `from`, in the basis of the
    /// orthorhombic setting `basis` of it (ITA 2016 Table 1.5.4.4, p. 98).
    Changed {
        from: usize,
        basis: OrthorhombicSetting,
    },
}

/// One setting of a class.
pub(super) struct SettingData {
    pub(super) unique_axis: Option<UniqueAxis>,
    pub(super) axes: Option<LatticeAxes>,
    pub(super) source: Source,
}

const fn printed(generators: &'static [Matrix<i64, 3>]) -> SettingData {
    SettingData {
        unique_axis: None,
        axes: None,
        source: Source::Printed(generators),
    }
}

const fn hexagonal(generators: &'static [Matrix<i64, 3>]) -> SettingData {
    SettingData {
        unique_axis: None,
        axes: Some(LatticeAxes::Hexagonal),
        source: Source::Printed(generators),
    }
}

const fn rhombohedral(generators: &'static [Matrix<i64, 3>]) -> SettingData {
    SettingData {
        unique_axis: None,
        axes: Some(LatticeAxes::Rhombohedral),
        source: Source::Printed(generators),
    }
}

const fn changed(from: usize, basis: OrthorhombicSetting) -> SettingData {
    SettingData {
        unique_axis: None,
        axes: None,
        source: Source::Changed { from, basis },
    }
}

/// Unique axis b and c from ITA's generators; unique axis a from b by a′ = b, b′ = c, c′ = a.
const fn monoclinic(
    b: &'static [Matrix<i64, 3>],
    c: &'static [Matrix<i64, 3>],
) -> [SettingData; 3] {
    [
        SettingData {
            unique_axis: Some(UniqueAxis::B),
            axes: None,
            source: Source::Printed(b),
        },
        SettingData {
            unique_axis: Some(UniqueAxis::C),
            axes: None,
            source: Source::Printed(c),
        },
        SettingData {
            unique_axis: Some(UniqueAxis::A),
            axes: None,
            source: Source::Changed {
                from: 1,
                basis: OrthorhombicSetting::Bca,
            },
        },
    ]
}

const TWO: [SettingData; 3] = monoclinic(&[TWOFOLD_Y], &[TWOFOLD_Z]);
const M: [SettingData; 3] = monoclinic(&[MIRROR_Y], &[MIRROR_Z]);
const TWO_OVER_M: [SettingData; 3] = monoclinic(&[TWOFOLD_Y, INVERSION], &[TWOFOLD_Z, INVERSION]);
/// `mm2`, then `2mm` and `m2m`: the settings cab and bca of it.
const MM2: [SettingData; 3] = [
    printed(&[TWOFOLD_Z, MIRROR_Y]),
    changed(1, OrthorhombicSetting::Cab),
    changed(1, OrthorhombicSetting::Bca),
];

/// The settings of a class, setting 1 the ITC default, in the order of their indices.
pub(super) fn settings(class: CrystalClass) -> &'static [SettingData] {
    use CrystalClass as C;
    match class {
        C::_1 => const { &[printed(&[])] },
        C::Bar1 => const { &[printed(&[INVERSION])] },
        C::_2 => &TWO,
        C::M => &M,
        C::_2OverM => &TWO_OVER_M,
        C::_222 => const { &[printed(&[TWOFOLD_Z, TWOFOLD_Y])] },
        C::Mm2 => &MM2,
        C::Mmm => const { &[printed(&[TWOFOLD_Z, TWOFOLD_Y, INVERSION])] },
        C::_4 => const { &[printed(&[TWOFOLD_Z, FOURFOLD_Z])] },
        C::Bar4 => const { &[printed(&[TWOFOLD_Z, ROTOINVERSION_4_Z])] },
        C::_4OverM => const { &[printed(&[TWOFOLD_Z, FOURFOLD_Z, INVERSION])] },
        C::_422 => const { &[printed(&[TWOFOLD_Z, FOURFOLD_Z, TWOFOLD_Y])] },
        C::_4Mm => const { &[printed(&[TWOFOLD_Z, FOURFOLD_Z, MIRROR_Y])] },
        C::Bar42M => {
            const {
                &[
                    printed(&[TWOFOLD_Z, ROTOINVERSION_4_Z, TWOFOLD_Y]),
                    printed(&[TWOFOLD_Z, ROTOINVERSION_4_Z, MIRROR_Y]),
                ]
            }
        }
        C::_4OverMmm => const { &[printed(&[TWOFOLD_Z, FOURFOLD_Z, TWOFOLD_Y, INVERSION])] },
        C::_3 => const { &[hexagonal(&[THREEFOLD_C]), rhombohedral(&[THREEFOLD_111])] },
        C::Bar3 => {
            const {
                &[
                    hexagonal(&[THREEFOLD_C, INVERSION]),
                    rhombohedral(&[THREEFOLD_111, INVERSION]),
                ]
            }
        }
        C::_32 => {
            const {
                &[
                    hexagonal(&[THREEFOLD_C, TWOFOLD_110]),
                    hexagonal(&[THREEFOLD_C, TWOFOLD_1_10]),
                    rhombohedral(&[THREEFOLD_111, TWOFOLD_RHOMBOHEDRAL]),
                ]
            }
        }
        C::_3M => {
            const {
                &[
                    hexagonal(&[THREEFOLD_C, MIRROR_110]),
                    hexagonal(&[THREEFOLD_C, MIRROR_1_10]),
                    rhombohedral(&[THREEFOLD_111, MIRROR_RHOMBOHEDRAL]),
                ]
            }
        }
        C::Bar3M => {
            const {
                &[
                    hexagonal(&[THREEFOLD_C, TWOFOLD_110, INVERSION]),
                    hexagonal(&[THREEFOLD_C, TWOFOLD_1_10, INVERSION]),
                    rhombohedral(&[THREEFOLD_111, TWOFOLD_RHOMBOHEDRAL, INVERSION]),
                ]
            }
        }
        C::_6 => const { &[printed(&[THREEFOLD_C, TWOFOLD_Z])] },
        C::Bar6 => const { &[printed(&[THREEFOLD_C, MIRROR_Z])] },
        C::_6OverM => const { &[printed(&[THREEFOLD_C, TWOFOLD_Z, INVERSION])] },
        C::_622 => const { &[printed(&[THREEFOLD_C, TWOFOLD_Z, TWOFOLD_110])] },
        C::_6Mm => const { &[printed(&[THREEFOLD_C, TWOFOLD_Z, MIRROR_110])] },
        C::Bar6M2 => {
            const {
                &[
                    printed(&[THREEFOLD_C, MIRROR_Z, MIRROR_110]),
                    printed(&[THREEFOLD_C, MIRROR_Z, TWOFOLD_110]),
                ]
            }
        }
        C::_6OverMmm => const { &[printed(&[THREEFOLD_C, TWOFOLD_Z, TWOFOLD_110, INVERSION])] },
        C::_23 => const { &[printed(&[TWOFOLD_Z, TWOFOLD_Y, THREEFOLD_111])] },
        C::MBar3 => const { &[printed(&[TWOFOLD_Z, TWOFOLD_Y, THREEFOLD_111, INVERSION])] },
        C::_432 => const { &[printed(&[TWOFOLD_Z, TWOFOLD_Y, THREEFOLD_111, TWOFOLD_110])] },
        C::Bar43M => const { &[printed(&[TWOFOLD_Z, TWOFOLD_Y, THREEFOLD_111, MIRROR_1_10])] },
        C::MBar3M => {
            const {
                &[printed(&[
                    TWOFOLD_Z,
                    TWOFOLD_Y,
                    THREEFOLD_111,
                    TWOFOLD_110,
                    INVERSION,
                ])]
            }
        }
    }
}

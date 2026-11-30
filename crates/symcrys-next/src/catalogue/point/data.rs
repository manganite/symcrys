//! The library data of the crystal classes: ITA's selected generators of every setting ITA prints,
//! and the change of basis that leads to each further setting.
//!
//! The selected generators are those of the line "Generators selected" of the symmorphic space
//! group of each class in ITA 5th ed. (2006) Part 7 (P1 to Pm-3m; R3, R-3, R32, R3m and R-3m for
//! rhombohedral axes, pp. 496, 502, 518, 530, 547), in their order, as matrices W in the basis of
//! the conventional coordinate system.

use super::CrystalClass;
use crate::lattice::OrthorhombicSetting;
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
    /// setting `basis` of it (ITA 2016 Table 1.5.4.4, pp. 97–98).
    Changed {
        from: usize,
        basis: OrthorhombicSetting,
    },
}

const fn printed(generators: &'static [Matrix<i64, 3>]) -> Source {
    Source::Printed(generators)
}

const fn changed(from: usize, basis: OrthorhombicSetting) -> Source {
    Source::Changed { from, basis }
}

/// Unique axis b and c from ITA's generators; unique axis a from b by a′ = b, b′ = c, c′ = a,
/// whose column abc in the monoclinic part of ITA 2016 Table 1.5.4.4 (p. 97) is that of unique
/// axis b.
const fn monoclinic(b: &'static [Matrix<i64, 3>], c: &'static [Matrix<i64, 3>]) -> [Source; 3] {
    [printed(b), printed(c), changed(1, OrthorhombicSetting::Bca)]
}

const TWO: [Source; 3] = monoclinic(&[TWOFOLD_Y], &[TWOFOLD_Z]);
const M: [Source; 3] = monoclinic(&[MIRROR_Y], &[MIRROR_Z]);
const TWO_OVER_M: [Source; 3] = monoclinic(&[TWOFOLD_Y, INVERSION], &[TWOFOLD_Z, INVERSION]);
/// `mm2`, then `2mm` and `m2m`: the settings cab and bca of it.
const MM2: [Source; 3] = [
    printed(&[TWOFOLD_Z, MIRROR_Y]),
    changed(1, OrthorhombicSetting::Cab),
    changed(1, OrthorhombicSetting::Bca),
];

/// The settings of a class, setting 1 the ITC default, in the order of their indices: for a
/// trigonal class those with hexagonal axes, then the one with rhombohedral axes.
pub(super) fn settings(class: CrystalClass) -> &'static [Source] {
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
        C::_3 => const { &[printed(&[THREEFOLD_C]), printed(&[THREEFOLD_111])] },
        C::Bar3 => {
            const {
                &[
                    printed(&[THREEFOLD_C, INVERSION]),
                    printed(&[THREEFOLD_111, INVERSION]),
                ]
            }
        }
        C::_32 => {
            const {
                &[
                    printed(&[THREEFOLD_C, TWOFOLD_110]),
                    printed(&[THREEFOLD_C, TWOFOLD_1_10]),
                    printed(&[THREEFOLD_111, TWOFOLD_RHOMBOHEDRAL]),
                ]
            }
        }
        C::_3M => {
            const {
                &[
                    printed(&[THREEFOLD_C, MIRROR_110]),
                    printed(&[THREEFOLD_C, MIRROR_1_10]),
                    printed(&[THREEFOLD_111, MIRROR_RHOMBOHEDRAL]),
                ]
            }
        }
        C::Bar3M => {
            const {
                &[
                    printed(&[THREEFOLD_C, TWOFOLD_110, INVERSION]),
                    printed(&[THREEFOLD_C, TWOFOLD_1_10, INVERSION]),
                    printed(&[THREEFOLD_111, TWOFOLD_RHOMBOHEDRAL, INVERSION]),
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

/// The Schoenflies symbol of a class, subscripts inline, as ITA 2016 Table 3.2.3.2 (pp. 745–769)
/// prints it: vocabulary, one name per class.
pub(super) const fn schoenflies(class: CrystalClass) -> &'static str {
    use CrystalClass as C;
    match class {
        C::_1 => "C1",
        C::Bar1 => "Ci",
        C::_2 => "C2",
        C::M => "Cs",
        C::_2OverM => "C2h",
        C::_222 => "D2",
        C::Mm2 => "C2v",
        C::Mmm => "D2h",
        C::_4 => "C4",
        C::Bar4 => "S4",
        C::_4OverM => "C4h",
        C::_422 => "D4",
        C::_4Mm => "C4v",
        C::Bar42M => "D2d",
        C::_4OverMmm => "D4h",
        C::_3 => "C3",
        C::Bar3 => "C3i",
        C::_32 => "D3",
        C::_3M => "C3v",
        C::Bar3M => "D3d",
        C::_6 => "C6",
        C::Bar6 => "C3h",
        C::_6OverM => "C6h",
        C::_622 => "D6",
        C::_6Mm => "C6v",
        C::Bar6M2 => "D3h",
        C::_6OverMmm => "D6h",
        C::_23 => "T",
        C::MBar3 => "Th",
        C::_432 => "O",
        C::Bar43M => "Td",
        C::MBar3M => "Oh",
    }
}

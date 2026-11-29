//! ITA's selected generators of every printed point-group setting (ITA 5th ed. Part 7 / 6th ed.
//! Table 3.2.3.2).

use crate::linalg::IntMat3;
use crate::point_groups::keys::PointGroupKey;

const INV: IntMat3 = [[-1, 0, 0], [0, -1, 0], [0, 0, -1]];
const ROT2_Z: IntMat3 = [[-1, 0, 0], [0, -1, 0], [0, 0, 1]];
const ROT2_Y: IntMat3 = [[-1, 0, 0], [0, 1, 0], [0, 0, -1]];
const MIR_Y: IntMat3 = [[1, 0, 0], [0, -1, 0], [0, 0, 1]];
const MIR_Z: IntMat3 = [[1, 0, 0], [0, 1, 0], [0, 0, -1]];
const ROT4_Z: IntMat3 = [[0, -1, 0], [1, 0, 0], [0, 0, 1]];
const ROTO4_Z: IntMat3 = [[0, 1, 0], [-1, 0, 0], [0, 0, -1]];
const ROT3_HEX: IntMat3 = [[0, -1, 0], [1, -1, 0], [0, 0, 1]];
const ROT2_HEX_2: IntMat3 = [[0, -1, 0], [-1, 0, 0], [0, 0, -1]];
const ROT2_HEX_1: IntMat3 = [[0, 1, 0], [1, 0, 0], [0, 0, -1]];
const MIR_HEX_1: IntMat3 = [[0, -1, 0], [-1, 0, 0], [0, 0, 1]];
const MIR_HEX_2: IntMat3 = [[0, 1, 0], [1, 0, 0], [0, 0, 1]];
const ROT3_CUB: IntMat3 = [[0, 0, 1], [1, 0, 0], [0, 1, 0]];
const ROT2_RHOMB: IntMat3 = [[0, 0, -1], [0, -1, 0], [-1, 0, 0]];
const MIR_RHOMB: IntMat3 = [[0, 0, 1], [0, 1, 0], [1, 0, 0]];

/// Returns ITA's selected generators for a printed `(key, setting_index)` (1-based), or `None` if
/// the setting is derived from another printed setting via a basis change.
#[must_use]
pub(crate) fn printed_generators(key: PointGroupKey, index: usize) -> Option<&'static [IntMat3]> {
    match (key, index) {
        (PointGroupKey::Pg1, 1) => Some(&[]),
        (PointGroupKey::PgBar1, 1) => Some(&[INV]),
        (PointGroupKey::Pg2, 1) => Some(&[ROT2_Y]),
        (PointGroupKey::Pg2, 2) => Some(&[ROT2_Z]),
        (PointGroupKey::PgM, 1) => Some(&[MIR_Y]),
        (PointGroupKey::PgM, 2) => Some(&[MIR_Z]),
        (PointGroupKey::Pg2OverM, 1) => Some(&[ROT2_Y, INV]),
        (PointGroupKey::Pg2OverM, 2) => Some(&[ROT2_Z, INV]),
        (PointGroupKey::Pg222, 1) => Some(&[ROT2_Z, ROT2_Y]),
        (PointGroupKey::PgMm2, 1) => Some(&[ROT2_Z, MIR_Y]),
        (PointGroupKey::PgMmm, 1) => Some(&[ROT2_Z, ROT2_Y, INV]),
        (PointGroupKey::Pg4, 1) => Some(&[ROT2_Z, ROT4_Z]),
        (PointGroupKey::PgBar4, 1) => Some(&[ROT2_Z, ROTO4_Z]),
        (PointGroupKey::Pg4OverM, 1) => Some(&[ROT2_Z, ROT4_Z, INV]),
        (PointGroupKey::Pg422, 1) => Some(&[ROT2_Z, ROT4_Z, ROT2_Y]),
        (PointGroupKey::Pg4Mm, 1) => Some(&[ROT2_Z, ROT4_Z, MIR_Y]),
        (PointGroupKey::PgBar42M, 1) => Some(&[ROT2_Z, ROTO4_Z, ROT2_Y]),
        (PointGroupKey::PgBar42M, 2) => Some(&[ROT2_Z, ROTO4_Z, MIR_Y]),
        (PointGroupKey::Pg4OverMmm, 1) => Some(&[ROT2_Z, ROT4_Z, ROT2_Y, INV]),
        (PointGroupKey::Pg3, 1) => Some(&[ROT3_HEX]),
        (PointGroupKey::Pg3, 2) => Some(&[ROT3_CUB]),
        (PointGroupKey::PgBar3, 1) => Some(&[ROT3_HEX, INV]),
        (PointGroupKey::PgBar3, 2) => Some(&[ROT3_CUB, INV]),
        (PointGroupKey::Pg32, 1) => Some(&[ROT3_HEX, ROT2_HEX_1]),
        (PointGroupKey::Pg32, 2) => Some(&[ROT3_HEX, ROT2_HEX_2]),
        (PointGroupKey::Pg32, 3) => Some(&[ROT3_CUB, ROT2_RHOMB]),
        (PointGroupKey::Pg3M, 1) => Some(&[ROT3_HEX, MIR_HEX_1]),
        (PointGroupKey::Pg3M, 2) => Some(&[ROT3_HEX, MIR_HEX_2]),
        (PointGroupKey::Pg3M, 3) => Some(&[ROT3_CUB, MIR_RHOMB]),
        (PointGroupKey::PgBar3M, 1) => Some(&[ROT3_HEX, ROT2_HEX_1, INV]),
        (PointGroupKey::PgBar3M, 2) => Some(&[ROT3_HEX, ROT2_HEX_2, INV]),
        (PointGroupKey::PgBar3M, 3) => Some(&[ROT3_CUB, ROT2_RHOMB, INV]),
        (PointGroupKey::Pg6, 1) => Some(&[ROT3_HEX, ROT2_Z]),
        (PointGroupKey::PgBar6, 1) => Some(&[ROT3_HEX, MIR_Z]),
        (PointGroupKey::Pg6OverM, 1) => Some(&[ROT3_HEX, ROT2_Z, INV]),
        (PointGroupKey::Pg622, 1) => Some(&[ROT3_HEX, ROT2_Z, ROT2_HEX_1]),
        (PointGroupKey::Pg6Mm, 1) => Some(&[ROT3_HEX, ROT2_Z, MIR_HEX_1]),
        (PointGroupKey::PgBar6M2, 1) => Some(&[ROT3_HEX, MIR_Z, MIR_HEX_1]),
        (PointGroupKey::PgBar6M2, 2) => Some(&[ROT3_HEX, MIR_Z, ROT2_HEX_1]),
        (PointGroupKey::Pg6OverMmm, 1) => Some(&[ROT3_HEX, ROT2_Z, ROT2_HEX_1, INV]),
        (PointGroupKey::Pg23, 1) => Some(&[ROT2_Z, ROT2_Y, ROT3_CUB]),
        (PointGroupKey::PgMBar3, 1) => Some(&[ROT2_Z, ROT2_Y, ROT3_CUB, INV]),
        (PointGroupKey::Pg432, 1) => Some(&[ROT2_Z, ROT2_Y, ROT3_CUB, ROT2_HEX_1]),
        (PointGroupKey::PgBar43M, 1) => Some(&[ROT2_Z, ROT2_Y, ROT3_CUB, MIR_HEX_2]),
        (PointGroupKey::PgMBar3M, 1) => Some(&[ROT2_Z, ROT2_Y, ROT3_CUB, ROT2_HEX_1, INV]),
        _ => None,
    }
}

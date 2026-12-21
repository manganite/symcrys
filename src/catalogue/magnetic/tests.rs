//! The maps onto the family group and the unitary subgroup in one, two and three dimensions, on
//! the magnetic superfamilies of the point groups of each, built as test data by the construction
//! of `group::magnetic`: each operation is mapped onto its operation of F, and D, the operations
//! without time reversal, is identified with a change that carries the standard setting of its
//! class onto it operation by operation.

use super::*;
use crate::catalogue::point_group::PointGroupKey;
use crate::catalogue::point_group::family::PointGroups;
use crate::catalogue::{CrystalClass, LinePointGroup, PlanePointGroup};
use crate::group::magnetic::{Member, generators};
use crate::group::{Group, PointLaw};
use crate::op::PointOp;

/// The operations of the group `member` of the superfamily of the group of `setting`.
fn magnetic<const N: usize, K>(setting: Setting<K>, member: Member<'_>) -> Vec<PointOp<N, Magnetic>>
where
    K: PointGroupKey<Operation = PointOp<N>>,
{
    let bound = 2 * setting.operations().len();
    Group::from_generators(
        PointLaw::default(),
        &generators(setting.generators(), member),
        bound,
    )
    .unwrap()
    .elements()
    .to_vec()
}

/// The unitary subgroup of a magnetic group, identified, after checking that it is the
/// operations without time reversal and that the change carries the standard setting of its key
/// onto them operation by operation.
fn unitary<const N: usize, K>(operations: &[PointOp<N, Magnetic>]) -> K
where
    K: PointGroupKey<Operation = PointOp<N>>,
    NonMagnetic: PointGroups<N, Key = K>,
{
    let d: Vec<PointOp<N>> = operations
        .iter()
        .filter(|op| !op.has_time_reversal())
        .map(|op| op.with_time_reversal(NonMagnetic))
        .collect();
    let found = unitary_subgroup(operations).unwrap();
    let standard = K::operations_of(K::settings_of(found.key())[0]);
    assert_eq!(found.correspondence().len(), d.len());
    for (op, &k) in d.iter().zip(found.correspondence()) {
        assert_eq!(
            standard[k]
                .transformed(found.change_from_standard())
                .unwrap(),
            *op
        );
    }
    found.key()
}

/// Checks the maps onto the family group and the unitary subgroup of each member of the
/// superfamily of each group F of the family `K`: F, F1′ and every F(D).
fn check_maps<const N: usize, K>()
where
    K: PointGroupKey<Operation = PointOp<N>>,
    NonMagnetic: PointGroups<N, Key = K>,
{
    for &key in K::ALL {
        let setting = K::settings_of(key)[0];
        let order = setting.operations().len();
        let generator_count = setting.generators().len();
        let identity: Vec<usize> = (0..order).collect();

        let white = magnetic(setting, Member::White);
        assert_eq!(
            FamilyGroupMap::new(setting, &white).correspondence(),
            identity
        );
        assert_eq!(unitary(&white), key, "{setting:?}: D of F is F");

        let grey = magnetic(setting, Member::Grey);
        let twice: Vec<usize> = identity.iter().chain(&identity).copied().collect();
        assert_eq!(FamilyGroupMap::new(setting, &grey).correspondence(), twice);
        assert_eq!(unitary(&grey), key, "{setting:?}: D of F1′ is F");

        for flags in 1_u32..(1 << generator_count) {
            let reversed: Vec<bool> = (0..generator_count).map(|i| flags >> i & 1 == 1).collect();
            let group = magnetic(setting, Member::BlackWhite(&reversed));
            if group.len() != order {
                continue;
            }
            assert_eq!(
                FamilyGroupMap::new(setting, &group).correspondence(),
                identity
            );
            let d: K = unitary(&group);
            assert_eq!(
                2 * K::operations_of(K::settings_of(d)[0]).len(),
                order,
                "{setting:?}: D has index 2"
            );
        }
    }
}

#[test]
fn the_maps_onto_the_family_group_and_the_unitary_subgroup_hold_in_one_dimension() {
    check_maps::<1, LinePointGroup>();
}

#[test]
fn the_maps_onto_the_family_group_and_the_unitary_subgroup_hold_in_two_dimensions() {
    check_maps::<2, PlanePointGroup>();
}

#[test]
fn the_maps_onto_the_family_group_and_the_unitary_subgroup_hold_in_three_dimensions() {
    check_maps::<3, CrystalClass>();
}

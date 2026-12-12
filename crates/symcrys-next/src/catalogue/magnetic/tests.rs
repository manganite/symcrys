//! The maps onto the family group and the unitary subgroup in one, two and three dimensions, on
//! the magnetic superfamilies of the point groups of each built as test data: the classes of the
//! unitary subgroups tell the types of groups F(D) apart in the numbers that ITA 2016
//! Table 3.6.2.1 (p. 853) prints.

use super::*;
use crate::catalogue::point_group::PointGroupKey;
use crate::catalogue::point_group::family::PointGroups;
use crate::catalogue::{CrystalClass, LinePointGroup, PlanePointGroup};
use crate::group::magnetic::{Member, generators};
use crate::group::{Group, PointLaw};
use crate::op::PointOp;
use std::collections::BTreeSet;

const TABLE: &str = include_str!("../../../../../references/itc/vol-a-2016-table-3.6.2.1.md");

/// The printed number of types of groups F(D) of a row of the table.
fn printed_black_white(row: &str) -> usize {
    let line = TABLE
        .lines()
        .find(|l| l.starts_with(&format!("| {row} ")))
        .unwrap_or_else(|| panic!("the table has the row {row}"));
    line.split('|')
        .nth(4)
        .and_then(|c| c.trim().parse().ok())
        .unwrap_or_else(|| panic!("the row {row} has a number of groups F(D)"))
}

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
/// operations without time reversal and that the change carries the default setting of its key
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
    let default = K::operations_of(K::settings_of(found.key())[0]);
    assert_eq!(found.correspondence().len(), d.len());
    for (op, &k) in d.iter().zip(found.correspondence()) {
        assert_eq!(default[k].transformed(found.change()).unwrap(), *op);
    }
    found.key()
}

/// Checks the maps onto the family group and the unitary subgroup of each member of the
/// superfamily of each group F of the family `K`, and counts the types of groups F(D) by F and the
/// class of D.
fn black_white_types<const N: usize, K>() -> usize
where
    K: PointGroupKey<Operation = PointOp<N>>,
    NonMagnetic: PointGroups<N, Key = K>,
{
    let mut types = 0;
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

        let mut classes = BTreeSet::new();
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
            classes.insert(d.ordinal());
        }
        types += classes.len();
    }
    types
}

#[test]
fn the_classes_of_the_unitary_subgroups_give_the_printed_types_in_one_dimension() {
    assert_eq!(
        black_white_types::<1, LinePointGroup>(),
        printed_black_white("One-dimensional magnetic point groups")
    );
}

#[test]
fn the_classes_of_the_unitary_subgroups_give_the_printed_types_in_two_dimensions() {
    assert_eq!(
        black_white_types::<2, PlanePointGroup>(),
        printed_black_white("Two-dimensional magnetic point groups")
    );
}

#[test]
fn the_classes_of_the_unitary_subgroups_give_the_printed_types_in_three_dimensions() {
    assert_eq!(
        black_white_types::<3, CrystalClass>(),
        printed_black_white("Three-dimensional magnetic point groups")
    );
}

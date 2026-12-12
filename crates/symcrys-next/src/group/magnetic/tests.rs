//! The construction gives the magnetic superfamilies of the point groups of one, two and three
//! dimensions with the numbers of types that ITA 2016 Table 3.6.2.1 (p. 853) prints.

use super::*;
use crate::catalogue::Setting;
use crate::catalogue::line::LinePointGroup;
use crate::catalogue::plane::PlanePointGroup;
use crate::catalogue::point::CrystalClass;
use crate::catalogue::point_group::PointGroupKey;
use crate::group::{Group, PointLaw};
use crate::math::Matrix;
use crate::op::PointOp;
use std::collections::BTreeSet;

const TABLE: &str = include_str!("../../../../../references/itc/vol-a-2016-table-3.6.2.1.md");

/// The printed numbers of types of groups F, F1′ and F(D) of a row of the table.
fn printed(row: &str) -> [usize; 3] {
    let line = TABLE
        .lines()
        .find(|l| l.starts_with(&format!("| {row} ")))
        .unwrap_or_else(|| panic!("the table has the row {row}"));
    let cells: Vec<usize> = line
        .split('|')
        .skip(2)
        .filter_map(|c| c.trim().parse().ok())
        .collect();
    let [f, grey, black_white, total] = cells[..] else {
        panic!("the row {row} has four numbers");
    };
    assert_eq!(f + grey + black_white, total, "the row {row} adds up");
    [f, grey, black_white]
}

/// The group of `member` of the superfamily of F, closed from the constructed generators.
fn closed<const N: usize>(
    family: &[PointOp<N>],
    member: Member<'_>,
    bound: usize,
) -> Group<PointLaw<N, Magnetic>> {
    Group::from_generators(PointLaw::default(), &generators(family, member), bound).unwrap()
}

/// The determinant and trace of the linear part of each operation, sorted: invariant under every
/// change of basis.
fn signature<const N: usize, T: crate::op::TimeReversal>(ops: &[PointOp<N, T>]) -> Vec<(i64, i64)> {
    let mut s: Vec<(i64, i64)> = ops
        .iter()
        .map(|op| {
            (
                op.linear_part().det().unwrap(),
                op.linear_part().trace().unwrap(),
            )
        })
        .collect();
    s.sort_unstable();
    s
}

/// The numbers of types of groups F, F1′ and F(D) of the superfamilies of the default settings of
/// the family `K`, one group F of each type.
///
/// For each F, every assignment of time reversal to its generators is closed: it gives a group
/// F(D) where the group it generates has the order of F, and otherwise F1′, since then time
/// reversal itself is a product of the generators. The pairs (F, D) are told apart by the
/// signature of D, which an equivalence of pairs keeps, so that the count can only merge types;
/// that it meets the printed number shows that it merges none.
fn counted<const N: usize, K>() -> [usize; 3]
where
    K: PointGroupKey<Operation = PointOp<N>>,
{
    let mut types = [0; 3];
    for &key in K::ALL {
        let setting: Setting<K> = K::settings_of(key)[0];
        let family = setting.generators();
        let order = setting.operations().len();
        let bound = 2 * order;

        let white = closed(family, Member::White, bound);
        assert_eq!(white.order(), order, "{setting:?}: F has the order of F");
        assert!(white.elements().iter().all(|e| !e.has_time_reversal()));
        types[0] += 1;

        let grey = closed(family, Member::Grey, bound);
        assert_eq!(
            grey.order(),
            2 * order,
            "{setting:?}: F1′ has twice the order of F"
        );
        let reversal = PointOp::<N, Magnetic>::new(Matrix::identity(), (), Magnetic(true)).unwrap();
        assert!(
            grey.find(&reversal).unwrap().is_some(),
            "{setting:?}: 1′ lies in F1′"
        );
        types[1] += 1;

        let mut subgroups = BTreeSet::new();
        let mut classes = BTreeSet::new();
        for flags in 1_u32..(1 << family.len()) {
            let reversed: Vec<bool> = (0..family.len()).map(|i| flags >> i & 1 == 1).collect();
            let group = closed(family, Member::BlackWhite(&reversed), bound);
            if group.order() != order {
                assert_eq!(group.order(), 2 * order, "{setting:?} {reversed:?}: F1′");
                continue;
            }
            let unitary: Vec<PointOp<N>> = group
                .elements()
                .iter()
                .filter(|e| !e.has_time_reversal())
                .map(|e| e.with_time_reversal(crate::op::NonMagnetic))
                .collect();
            assert_eq!(
                2 * unitary.len(),
                order,
                "{setting:?} {reversed:?}: D has index 2"
            );
            // The family group F: time reversal dropped, the operations of the setting.
            let mut dropped: Vec<_> = group
                .elements()
                .iter()
                .map(|e| *e.linear_part().rows())
                .collect();
            let mut expected: Vec<_> = setting
                .operations()
                .iter()
                .map(|e| *e.linear_part().rows())
                .collect();
            dropped.sort_unstable();
            expected.sort_unstable();
            assert_eq!(
                dropped, expected,
                "{setting:?} {reversed:?}: the family group is F"
            );
            let mut members: Vec<_> = unitary.iter().map(|e| *e.linear_part().rows()).collect();
            members.sort_unstable();
            assert!(
                subgroups.insert(members),
                "{setting:?} {reversed:?}: one assignment per D"
            );
            classes.insert(signature(&unitary));
        }
        types[2] += classes.len();
    }
    types
}

#[test]
fn one_dimensional_point_groups_have_the_printed_magnetic_types() {
    assert_eq!(
        counted::<1, LinePointGroup>(),
        printed("One-dimensional magnetic point groups")
    );
}

#[test]
fn two_dimensional_point_groups_have_the_printed_magnetic_types() {
    assert_eq!(
        counted::<2, PlanePointGroup>(),
        printed("Two-dimensional magnetic point groups")
    );
}

#[test]
fn three_dimensional_point_groups_have_the_printed_magnetic_types() {
    assert_eq!(
        counted::<3, CrystalClass>(),
        printed("Three-dimensional magnetic point groups")
    );
}

#[test]
fn the_reflection_of_the_line_gives_its_superfamily() {
    // m = {1, m}: m1′ adds 1′ and m′; m(1) = {1, m′}.
    let reflection = [PointOp::<1>::new(Matrix::new([[-1]]), (), crate::op::NonMagnetic).unwrap()];
    let primed = |g: &Group<PointLaw<1, Magnetic>>| {
        let mut p: Vec<(i64, bool)> = g
            .elements()
            .iter()
            .map(|e| (e.linear_part().rows()[0][0], e.has_time_reversal()))
            .collect();
        p.sort_unstable();
        p
    };
    assert_eq!(
        primed(&closed(&reflection, Member::White, 4)),
        [(-1, false), (1, false)]
    );
    assert_eq!(
        primed(&closed(&reflection, Member::Grey, 4)),
        [(-1, false), (-1, true), (1, false), (1, true)]
    );
    assert_eq!(
        primed(&closed(&reflection, Member::BlackWhite(&[true]), 4)),
        [(-1, true), (1, false)]
    );
    assert_eq!(Member::Grey.order(2), 4);
    assert_eq!(Member::BlackWhite(&[true]).order(2), 2);
}

#[test]
#[should_panic(expected = "one entry per generator")]
fn an_assignment_of_the_wrong_length_is_a_fault_of_the_data() {
    let reflection = [PointOp::<1>::new(Matrix::new([[-1]]), (), crate::op::NonMagnetic).unwrap()];
    let _ = generators(&reflection, Member::BlackWhite(&[true, false]));
}

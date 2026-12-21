//! Every setting of every magnetic point group: operations that form a group with their generators,
//! the operations of the setting of the class in the same order, and the maps onto the family
//! group and the unitary subgroup.

mod common;

use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::{CatalogueKey, NonMagnetic, PointOp};

#[test]
fn every_setting_is_a_group_with_the_operations_of_its_family_group_map() {
    for &group in MagneticPointGroup::ALL {
        let class = group.crystal_class();
        for setting in group.settings() {
            let ops = setting.operations();
            let class_ops = setting.family_group_map().setting().operations();
            assert_eq!(
                setting.family_group_map().setting().key(),
                class,
                "{group:?}"
            );
            assert_eq!(ops.len(), group.order(), "{group:?}");
            assert_eq!(ops[0], PointOp::identity(), "{group:?}");
            for a in ops {
                assert!(ops.contains(&a.inverse().unwrap()), "{group:?}");
                for b in ops {
                    assert!(ops.contains(&a.compose(b).unwrap()), "{group:?}");
                }
            }
            for g in setting.generators() {
                assert!(ops.contains(g), "{group:?}");
            }
            for (i, a) in ops.iter().enumerate() {
                assert!(!ops[..i].contains(a), "{group:?}");
            }
            let reversed = ops.iter().filter(|op| op.has_time_reversal()).count();
            match group {
                MagneticPointGroup::White(_) => {
                    assert_eq!(reversed, 0);
                    assert_eq!(ops.len(), class_ops.len());
                }
                MagneticPointGroup::Grey(_) => {
                    assert_eq!(2 * reversed, ops.len());
                    assert_eq!(ops.len(), 2 * class_ops.len());
                }
                MagneticPointGroup::BlackWhite(_) => {
                    assert_eq!(2 * reversed, ops.len(), "{group:?}");
                    assert_eq!(ops.len(), class_ops.len());
                }
            }
            // Operation k is operation k of the class, then (grey) the same combined with time
            // reversal.
            for (k, op) in ops.iter().enumerate() {
                let class_op = class_ops[k % class_ops.len()];
                assert_eq!(op.linear_part(), class_op.linear_part(), "{group:?} {k}");
                if !matches!(group, MagneticPointGroup::BlackWhite(_)) {
                    assert_eq!(
                        op.has_time_reversal(),
                        k >= class_ops.len(),
                        "{group:?} {k}"
                    );
                }
            }
        }
    }
}

#[test]
fn every_setting_maps_onto_its_family_group_and_its_unitary_subgroup() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let ops = setting.operations();
            let family = setting.family_group_map();
            let f = family.setting().operations();
            assert_eq!(family.correspondence().len(), ops.len(), "{setting:?}");
            for (op, &k) in ops.iter().zip(family.correspondence()) {
                assert_eq!(op.linear_part(), f[k].linear_part(), "{setting:?}");
            }
            // D: the operations without time reversal, carried from the standard setting of its
            // class by the change, operation by operation.
            let unitary: Vec<PointOp<3>> = ops
                .iter()
                .filter(|op| !op.has_time_reversal())
                .map(|op| PointOp::new(*op.linear_part(), (), NonMagnetic).unwrap())
                .collect();
            let d = setting.unitary_subgroup();
            let standard = d.key().standard_setting().operations();
            assert_eq!(d.correspondence().len(), unitary.len(), "{setting:?}");
            for (op, &k) in unitary.iter().zip(d.correspondence()) {
                assert_eq!(
                    standard[k].transformed(d.change_from_standard()).unwrap(),
                    *op,
                    "{setting:?}"
                );
            }
            // The setting of D is the one of its class with its matrices, where there is one.
            let found = d.key().settings().iter().find(|s| {
                s.operations().len() == unitary.len()
                    && s.operations().iter().all(|op| unitary.contains(op))
            });
            assert_eq!(d.setting(), found.copied(), "{setting:?}");
            // Where there is one, D has its change from the standard setting of its class.
            if let Some(found) = found {
                assert_eq!(
                    d.change_from_standard(),
                    found.change_from_standard(),
                    "{setting:?}"
                );
            }
            match group {
                MagneticPointGroup::White(c) | MagneticPointGroup::Grey(c) => {
                    assert_eq!(d.key(), c, "{setting:?}");
                    assert_eq!(d.setting(), Some(family.setting()), "{setting:?}");
                }
                MagneticPointGroup::BlackWhite(_) => {
                    assert_eq!(2 * d.key().order(), group.order(), "{setting:?}");
                }
            }
            // D is of one class in every setting of the group.
            assert_eq!(
                d.key(),
                group.standard_setting().unitary_subgroup().key(),
                "{setting:?}"
            );
        }
    }
}

#[test]
fn the_keys_convert_into_magnetic_point_groups() {
    assert_eq!(
        MagneticPointGroup::from(CrystalClass::_32),
        MagneticPointGroup::White(CrystalClass::_32)
    );
    let group = BlackWhitePointGroup::_4POverMmmP;
    assert_eq!(
        MagneticPointGroup::from(group),
        MagneticPointGroup::BlackWhite(group)
    );
    assert_eq!(group.crystal_class(), CrystalClass::_4OverMmm);
    assert_eq!(
        MagneticPointGroup::from(group).crystal_class(),
        CrystalClass::_4OverMmm
    );
}

/// A magnetic point group is black-and-white (type III) where it has as many operations as its
/// crystal class and reverses time in some of them; white (type I) where it reverses time in none,
/// and grey (type II) where it has twice the operations of its class (ITA 2016 § 3.6.2.1, p. 852).
/// ITC Vol. D Table 1.5.2.3 (pp. 111–112) prints the groups of type III, `G(H)`, beside the
/// classes, `G`; the grey groups are one for each class (eq. (1.5.2.1)).
#[test]
fn the_black_white_point_group_is_given_exactly_for_the_groups_of_type_iii() {
    let mut black_white = Vec::new();
    let (mut white, mut grey) = (0, 0);
    for &group in MagneticPointGroup::ALL {
        let ops = group.standard_setting().operations();
        let reverses = ops.iter().any(PointOp::has_time_reversal);
        let class_order = group.crystal_class().order();
        match group.black_white_point_group() {
            Some(key) => {
                assert!(reverses && ops.len() == class_order, "{group:?}");
                assert_eq!(MagneticPointGroup::from(key), group);
                assert_eq!(key.crystal_class(), group.crystal_class(), "{group:?}");
                black_white.push(key);
            }
            None if !reverses => white += 1,
            None => {
                assert_eq!(ops.len(), 2 * class_order, "{group:?}");
                grey += 1;
            }
        }
    }
    let table = common::magnetic::table_1_5_2_3();
    let schoenflies = table.column_cells("Schoenflies").unwrap();
    let printed_black_white = schoenflies
        .iter()
        .filter(|s| common::magnetic::is_black_white(s))
        .count();
    let classes = schoenflies.len() - printed_black_white;
    assert_eq!(
        (white, grey, black_white.len()),
        (classes, classes, printed_black_white)
    );
    assert_eq!(black_white, BlackWhitePointGroup::ALL);
}

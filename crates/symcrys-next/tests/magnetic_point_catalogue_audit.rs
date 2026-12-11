//! Every setting of every magnetic point group: operations that form a group with their generators,
//! and the operations of the setting of the class in the same order.

use symcrys_next::crystal_classes::CrystalClass;
use symcrys_next::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys_next::{CatalogueKey, PointOp};

#[test]
fn every_setting_is_a_group_with_the_operations_of_its_class_setting() {
    for &group in MagneticPointGroup::ALL {
        let class = group.crystal_class();
        for setting in group.settings() {
            let ops = setting.operations();
            let class_ops = setting.class_setting().operations();
            assert_eq!(setting.class_setting().key(), class, "{group:?}");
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

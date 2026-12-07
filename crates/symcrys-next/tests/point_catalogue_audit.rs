//! Every setting of every crystal class: operations that form a group of the order of the class,
//! with their generators among them.

use symcrys_next::crystal_classes::CrystalClass;
use symcrys_next::{CatalogueKey, PointOp};

#[test]
fn every_setting_is_a_group_of_the_order_of_its_class() {
    for &class in CrystalClass::ALL {
        for setting in class.settings() {
            let ops = setting.operations();
            assert_eq!(ops.len(), class.order(), "{class:?}");
            assert_eq!(ops[0], PointOp::identity(), "{class:?}");
            for a in ops {
                assert!(ops.contains(&a.inverse().unwrap()), "{class:?}");
                for b in ops {
                    assert!(ops.contains(&a.compose(b).unwrap()), "{class:?}");
                }
            }
            for g in setting.generators() {
                assert!(ops.contains(g), "{class:?}");
            }
            // The order is a divisor of 48 and the class has no repeated operation.
            assert_eq!(48 % ops.len(), 0);
            for (i, a) in ops.iter().enumerate() {
                assert!(!ops[..i].contains(a), "{class:?}");
            }
        }
    }
}

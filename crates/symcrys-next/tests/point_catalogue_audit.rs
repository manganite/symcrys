//! Every setting of every crystal class: the same operations, generators and properties as the
//! current crate, and operations that form a group with their generators as listed.

use symcrys::{PointGroupKey, SettingOptions};
use symcrys_next::catalogue::{CatalogueKey, CrystalClass, CrystalSystem, LatticeAxes};
use symcrys_next::lattice::UniqueAxis;
use symcrys_next::op::PointOp;

fn old_key(class: CrystalClass) -> PointGroupKey {
    symcrys::POINT_GROUP_KEYS[class.ordinal()]
}

fn old_system(s: symcrys::CrystalSystem) -> CrystalSystem {
    match s {
        symcrys::CrystalSystem::Triclinic => CrystalSystem::Triclinic,
        symcrys::CrystalSystem::Monoclinic => CrystalSystem::Monoclinic,
        symcrys::CrystalSystem::Orthorhombic => CrystalSystem::Orthorhombic,
        symcrys::CrystalSystem::Tetragonal => CrystalSystem::Tetragonal,
        symcrys::CrystalSystem::Trigonal => CrystalSystem::Trigonal,
        symcrys::CrystalSystem::Hexagonal => CrystalSystem::Hexagonal,
        symcrys::CrystalSystem::Cubic => CrystalSystem::Cubic,
    }
}

fn matrices(ops: &[PointOp<3>]) -> Vec<[[i64; 3]; 3]> {
    ops.iter().map(|op| *op.linear_part().rows()).collect()
}

#[test]
fn every_setting_agrees_with_the_current_crate() {
    for &class in CrystalClass::ALL {
        let key = old_key(class);
        let old_settings = symcrys::settings(key);
        assert_eq!(class.settings().len(), old_settings.len(), "{class:?}");
        for (setting, old) in class.settings().iter().zip(&old_settings) {
            assert_eq!(setting.index(), old.index, "{class:?}");
            assert_eq!(setting.is_default(), old.is_default, "{class:?}");
            let unique_axis = old.unique_axis.map(|a| match a {
                symcrys::UniqueAxis::A => UniqueAxis::A,
                symcrys::UniqueAxis::B => UniqueAxis::B,
                symcrys::UniqueAxis::C => UniqueAxis::C,
            });
            assert_eq!(setting.unique_axis(), unique_axis, "{class:?}");
            let axes = old.axes.map(|a| match a {
                symcrys::LatticeAxes::Hexagonal => LatticeAxes::Hexagonal,
                symcrys::LatticeAxes::Rhombohedral => LatticeAxes::Rhombohedral,
            });
            assert_eq!(setting.axes(), axes, "{class:?}");
            let options = SettingOptions::new().with_index(old.index);
            let old_ops: Vec<_> = symcrys::operations_with(key, &options)
                .unwrap()
                .iter()
                .map(|op| op.matrix)
                .collect();
            assert_eq!(
                matrices(setting.operations()),
                old_ops,
                "{class:?} {}",
                old.index
            );
            let old_generators: Vec<_> = symcrys::generators_with(key, &options)
                .unwrap()
                .iter()
                .map(|op| op.matrix)
                .collect();
            assert_eq!(
                matrices(setting.generators()),
                old_generators,
                "{class:?} {}",
                old.index
            );
        }
        let old = symcrys::point_group(key);
        assert_eq!(class.order(), old.order, "{class:?}");
        assert_eq!(class.crystal_system(), old_system(old.crystal_system));
        assert_eq!(class.is_centrosymmetric(), old.centrosymmetric, "{class:?}");
        assert_eq!(class.is_polar(), old.polar, "{class:?}");
        assert_eq!(class.is_enantiomorphic(), old.enantiomorphic, "{class:?}");
        assert_eq!(old_key(class.laue_class()), old.laue_class, "{class:?}");
    }
}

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
